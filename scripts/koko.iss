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

; Prompt links: register the koko:// protocol handler
; per-user (no admin), pointing at the installed exe with
; the link as argv ("%1"). The app prefills a draft and
; never sends. Uninstall removes the key only while it
; still points at this install (see [Code]), so a handler
; another app registered afterwards is left alone.
[Registry]
Root: HKCU; Subkey: "Software\Classes\koko"; ValueType: string; ValueName: ""; ValueData: "URL:Koko Protocol"
Root: HKCU; Subkey: "Software\Classes\koko"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\koko\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\koko-rune.exe,0"
Root: HKCU; Subkey: "Software\Classes\koko\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\koko-rune.exe"" ""%1"""

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command: string;
begin
  if CurUninstallStep = usUninstall then
  begin
    if RegQueryStringValue(HKCU, 'Software\Classes\koko\shell\open\command', '', Command) then
    begin
      if Pos(ExpandConstant('{app}\koko-rune.exe'), Command) > 0 then
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\koko');
    end;
  end;
end;
