[Setup]
AppName=Motio
AppVersion={#Version}
DefaultDirName={autopf}\Motio
; A per-user install keeps the folder writable, and the app saves next to itself.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\icon\icon.ico
UninstallDisplayIcon={app}\motio.exe
LicenseFile=..\LICENSE
OutputDir=..
OutputBaseFilename=motio-setup

[Files]
Source: "..\target\release\motio.exe"; DestDir: "{app}"
Source: "..\README.md"; DestDir: "{app}"
Source: "..\LICENSE"; DestDir: "{app}"

[Icons]
Name: "{autoprograms}\Motio"; Filename: "{app}\motio.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\motio.exe"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent
