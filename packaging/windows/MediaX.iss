; Inno Setup script for MediaX (Windows 10/11, x64).
; Compiled by CI (build.yml) with Inno Setup 6.

#define MyAppName "MediaX"
#define MyAppVersion "0.1.0-alpha.4"
#define MyAppPublisher "PrivMITLab"
#define MyAppURL "https://github.com/PrivMITLab/MediaX"
#define MyAppExeName "MediaX.exe"

[Setup]
AppId={{A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
DefaultDirName={autopf}\MediaX
DefaultGroupName={#MyAppName}
SetupIconFile=..\..\assets\MediaX.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
OutputDir=Output
OutputBaseFilename=MediaX-Setup
Compression=lzma2/max
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional icons:"

[Files]
; Portable exe produced by the release build, renamed to the installed name.
Source: "..\..\dist\MediaX-Portable.exe"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; AppUserModelID: "PrivMITLab.MediaX"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon; AppUserModelID: "PrivMITLab.MediaX"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Remove app-managed engine binaries on uninstall (user downloads are NOT touched).
Type: filesandordirs; Name: "{userappdata}\MediaX\bin"
Type: filesandordirs; Name: "{app}"
