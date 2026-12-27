#define MyAppName "AetherPlay"
#ifndef MyAppVersion
#define MyAppVersion "1.0.0"
#endif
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
Name: "associatevideo"; Description: "Associate all supported video, audio & media formats"; GroupDescription: "File Associations"

[Files]
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src-tauri\resources\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\.3g2\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.3gp\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.3gpp\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.amv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.apng\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.asf\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.avc\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.bik\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dat\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dif\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.divx\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.drc\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dvr-ms\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.f4p\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.f4v\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.flv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.gifv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.h264\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.h265\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.hevc\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ifo\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ivf\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m1v\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m2p\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m2t\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m2ts\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m2v\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4p\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4v\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mj2\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mjpeg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mjpg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mk3d\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mng\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mod\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mp2\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mpe\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mpeg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mpg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mpv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mts\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mxf\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.nsv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ogv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.qt\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.rm\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.rmvb\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.roq\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.svi\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.swf\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.tod\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.tp\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.trp\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ts\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.vc1\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.viv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.vob\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.wmv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.wtv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.xvid\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.yuv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.yuv10\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.aac\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ac3\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.aif\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.aiff\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.alac\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.amr\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ape\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.au\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.awb\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.caf\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dss\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dts\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.gsm\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4b\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4p\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.m4r\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mid\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.midi\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mka\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mp2\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mpa\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.mpc\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.oga\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.opus\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ra\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.ram\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.raw\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.rf64\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.sln\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.tta\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.voc\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.vox\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.wma\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.wv\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\.dsf\OpenWithProgids"; ValueType: string; ValueName: "AetherPlay.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associatevideo
Root: HKCU; Subkey: "Software\Classes\AetherPlay.Media\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Flags: uninsdeletekey; Tasks: associatevideo

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

