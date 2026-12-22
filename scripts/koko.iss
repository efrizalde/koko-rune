; Koko Rune installer: a different app from koko v1 (own
; AppId, install dir, shortcuts, data dir %LOCALAPPDATA%\
; KokoRune). Ships koko-rune.exe (kokod payload embedded)
; plus a sibling kokod.exe sidecar, which the app prefers
; when present. Per-user, no admin. Unsigned: SmartScreen
; may warn (More info -> Run anyway).
[Setup]
AppId={{8F4C2A61-3D7E-4B9A-A5C1-6E2D9B0F47A3}
AppName=Koko Rune
AppVersion=0.1.0
DefaultDirName={localappdata}\Programs\KokoRune
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=koko-rune-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "..\dist\koko-rune.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\kokod.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Koko Rune"; Filename: "{app}\koko-rune.exe"
Name: "{autodesktop}\Koko Rune"; Filename: "{app}\koko-rune.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
