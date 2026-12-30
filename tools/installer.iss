[Setup]
AppId=satyrlord.doom-resort
AppName=Doom Resort
AppVersion={#GameVersion}
AppPublisher=satyrlord
AppPublisherURL=https://github.com/satyrlord/doom-resort
VersionInfoVersion={#CargoVersion}.0
VersionInfoTextVersion={#GameVersion}
VersionInfoProductTextVersion={#GameVersion}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\Doom Resort
DisableProgramGroupPage=yes
AllowNoIcons=yes
UninstallDisplayIcon={app}\doom-resort.exe
OutputBaseFilename=Doom-Resort-v{#GameVersion}-windows-x64-setup
SolidCompression=yes

[Files]
Source: "{#Payload}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Doom Resort"; Filename: "{app}\doom-resort.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\doom-resort.exe"; WorkingDir: "{app}"; Description: "Play Doom Resort"; Flags: postinstall nowait skipifsilent
