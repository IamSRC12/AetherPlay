param(
    [string]$ExpectedMpvSha256 = "",
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$Root = $PSScriptRoot
Set-Location $Root
if (-not $Version) {
    $pkg = Get-Content (Join-Path $Root "package.json") -Raw | ConvertFrom-Json
    $Version = if ($pkg.version) { $pkg.version } else { "1.0.0" }
}

Write-Host "[1/4] Checking Rust & MSVC Build Tools..."
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust (cargo) is not installed. Run in an elevated PowerShell: winget install Rustlang.Rustup"
}
$hasCl = Get-Command cl.exe -ErrorAction SilentlyContinue
if (-not $hasCl) {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere) -or -not (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)) {
        throw "Visual Studio 2022 C++ Build Tools (VCTools + Windows SDK) are not installed. Run in an elevated PowerShell: winget install Microsoft.VisualStudio.2022.BuildTools --override '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'"
    }
}

Write-Host "[2/4] Ensuring libmpv-2.dll in src-tauri\resources\..."
$ResDir = Join-Path $Root "src-tauri\resources"
$MpvDll = Join-Path $ResDir "libmpv-2.dll"
New-Item -ItemType Directory -Force -Path $ResDir | Out-Null
if (-not (Test-Path $MpvDll)) {
    $7zCmd = Get-Command 7z.exe -ErrorAction SilentlyContinue
    $7z = if ($7zCmd) { $7zCmd.Source } else { "$env:LOCALAPPDATA\Programs\7-Zip\7z.exe" }
    if (-not (Test-Path $7z)) { throw "7z.exe not found on PATH or at $7z" }
    $ApiUrl = "https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest"
    $Release = Invoke-RestMethod -Uri $ApiUrl -Headers @{ "User-Agent" = "AetherPlay-Builder" }
    $Asset = $Release.assets | Where-Object { $_.name -match "^mpv-dev-x86_64-\d+.*\.7z$" -and $_.name -notmatch "v3" } | Select-Object -First 1
    if (-not $Asset) { throw "Could not find mpv-dev-x86_64 release asset on GitHub" }
    $Archive = Join-Path $env:TEMP $Asset.name
    Write-Host "Downloading $($Asset.name)..."
    Invoke-WebRequest -Uri $Asset.browser_download_url -OutFile $Archive
    $actualHash = (Get-FileHash -Path $Archive -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($ExpectedMpvSha256) {
        if ($actualHash -ne $ExpectedMpvSha256.Trim().ToLowerInvariant()) {
            Remove-Item -Force -ErrorAction SilentlyContinue $Archive
            throw "SHA-256 mismatch for $($Asset.name). Expected $ExpectedMpvSha256, got $actualHash"
        }
        Write-Host "Verified SHA-256 for $($Asset.name): $actualHash"
    } else {
        Write-Warning "No -ExpectedMpvSha256 supplied; unverified libmpv archive SHA-256: $actualHash"
    }
    $ExtractDir = Join-Path $env:TEMP "mpv-dev-extract"
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $ExtractDir
    & $7z x $Archive "-o$ExtractDir" -y | Out-Null
    $FoundDll = Get-ChildItem -Path $ExtractDir -Filter "libmpv-2.dll" -Recurse | Select-Object -First 1
    if (-not $FoundDll) { throw "libmpv-2.dll not found inside $($Asset.name)" }
    Copy-Item $FoundDll.FullName $MpvDll -Force
}
$dllHash = (Get-FileHash -Path $MpvDll -Algorithm SHA256).Hash.ToLowerInvariant()
Write-Host "Bundled libmpv-2.dll SHA-256: $dllHash"

Write-Host "[3/4] Building Frontend + Tauri Release Binary..."
npm run build
npx tauri build --no-bundle

Write-Host "[4/4] Compiling Windows Setup Installer via Inno Setup 6..."
$IsccCmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
$Iscc = if ($IsccCmd) { $IsccCmd.Source } else { "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" }
if (-not (Test-Path $Iscc)) { throw "Inno Setup 6 ISCC.exe not found on PATH or at $Iscc" }
& $Iscc "/DMyAppVersion=$Version" (Join-Path $Root "installer\AetherPlay.iss")

$SetupExe = Join-Path $Root "dist-installer\AetherPlay-Setup-$Version.exe"
Write-Host "Build complete! Setup EXE: $SetupExe"
Write-Host "To install manually, run: Start-Process -FilePath '$SetupExe'"
