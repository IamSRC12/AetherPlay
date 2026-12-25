#define MyAppName "AetherPlay"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "AetherPlay"
#define MyAppExeName "aetherplay.exe"

[Setup]
AppId={{8E9A7B2C-4F1D-4A9E-9B83-AE74E801A100}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
OutputDir=..\dist-installer
OutputBaseFilename=AetherPlay-Setup-{#MyAppVersion}
SetupIconFile=..\src-tauri\icons\icon.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "associatevideo"; Description: "Associate common video & audio formats (.mp4, .mkv, .webm, .mov, .avi, .mp3, .flac, .wav, .m4a, .ogg, .opus)"; GroupDescription: "File Associations"

[Files]
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src-tauri\resources\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.opus\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\AetherPlay.Media\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Flags: uninsdeletekey; Tasks: associatevideo

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
