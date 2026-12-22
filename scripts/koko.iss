[Setup]
AppName=Koko
AppVersion=0.1.0
DefaultDirName={localappdata}\Programs\Koko
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=koko-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "..\dist\koko.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Koko"; Filename: "{app}\koko.exe"
Name: "{autodesktop}\Koko"; Filename: "{app}\koko.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
