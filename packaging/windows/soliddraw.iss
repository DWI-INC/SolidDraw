; Inno Setup script for the SolidDraw installer on Windows, built by the release workflow:
;   iscc /DVersion=1.0.0 /DArch=x64 /DSourceDir=<folder with soliddraw.exe> /DOutputDir=dist packaging\windows\soliddraw.iss
; Arch is x64 or arm64.

[Setup]
AppId={{7C0E5C5B-3B0B-4E0A-9C39-5A1D0C2F6D21}
AppName=SolidDraw
AppVersion={#Version}
AppVerName=SolidDraw {#Version}
AppPublisher=DWI-INC
AppPublisherURL=https://github.com/DWI-INC/SolidDraw
AppSupportURL=https://github.com/DWI-INC/SolidDraw/issues
AppUpdatesURL=https://github.com/DWI-INC/SolidDraw/releases
DefaultDirName={autopf}\SolidDraw
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=SolidDraw-{#Version}-windows-{#Arch}-setup
SetupIconFile=soliddraw.ico
UninstallDisplayIcon={app}\soliddraw.exe
UninstallDisplayName=SolidDraw {#Version}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; installs for all users with admin rights, or just for the current user without them
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ChangesAssociations=yes
CloseApplications=yes
#if Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Languages]
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "assoc"; Description: "DXF-Zeichnungen (.dxf) mit SolidDraw öffnen"; GroupDescription: "Dateizuordnungen:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\soliddraw.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\vendor\cadcraft\NOTICE"; DestDir: "{app}\CADCraft"; Flags: ignoreversion
Source: "..\..\vendor\cadcraft\LICENSE-MIT"; DestDir: "{app}\CADCraft"; Flags: ignoreversion
Source: "..\..\vendor\cadcraft\LICENSE-APACHE"; DestDir: "{app}\CADCraft"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\SolidDraw"; Filename: "{app}\soliddraw.exe"
Name: "{autodesktop}\SolidDraw"; Filename: "{app}\soliddraw.exe"; Tasks: desktopicon

[Registry]
; offered under "Öffnen mit" always; the default program for .dxf only when chosen
Root: HKA; Subkey: "Software\Classes\SolidDraw.Drawing"; ValueType: string; ValueData: "DXF-Zeichnung"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SolidDraw.Drawing\DefaultIcon"; ValueType: string; ValueData: "{app}\soliddraw.exe,0"
Root: HKA; Subkey: "Software\Classes\SolidDraw.Drawing\shell\open\command"; ValueType: string; ValueData: """{app}\soliddraw.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.dxf\OpenWithProgids"; ValueType: string; ValueName: "SolidDraw.Drawing"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.dxf"; ValueType: string; ValueData: "SolidDraw.Drawing"; Flags: uninsdeletevalue; Tasks: assoc

[Run]
Filename: "{app}\soliddraw.exe"; Description: "{cm:LaunchProgram,SolidDraw}"; Flags: nowait postinstall skipifsilent
