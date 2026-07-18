[Setup]
AppId={{A3B5E8F2-1C4D-4E6A-9F2B-7D8E3C5A1B9F}
AppName=OpenCode CLI
AppVersion=0.1.0
AppPublisher=Gopartner
AppPublisherURL=https://github.com/Gopartner/opencode-cli
DefaultDirName={autopf}\opencode-cli
DefaultGroupName=OpenCode CLI
OutputDir=..\dist
OutputBaseFilename=opencode-cli-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName=OpenCode CLI
UninstallDisplayIcon={app}\ocli.exe
DisableProgramGroupPage=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "..\target\release\ocli.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\OpenCode CLI"; Filename: "{app}\ocli.exe"
Name: "{group}\Uninstall"; Filename: "{uninstallexe}"

[Code]
const
  WM_SETTINGCHANGE = $001A;

var
  ResultCode: Integer;

procedure AddToPath;
var
  OldPath: String;
begin
  RegQueryStringValue(HKCU, 'Environment', 'Path', OldPath);
  if Pos(ExpandConstant('{app}'), OldPath) = 0 then
  begin
    if OldPath <> '' then
      OldPath := OldPath + ';';
    RegWriteStringValue(HKCU, 'Environment', 'Path', OldPath + ExpandConstant('{app}'));
  end;
end;

procedure RemoveFromPath;
var
  OldPath, NewPath: String;
  P: Integer;
begin
  RegQueryStringValue(HKCU, 'Environment', 'Path', OldPath);
  P := Pos(ExpandConstant('{app}'), OldPath);
  if P > 0 then
  begin
    NewPath := Copy(OldPath, 1, P - 1) + Copy(OldPath, P + Length(ExpandConstant('{app}')) + 1, Length(OldPath));
    if (Length(NewPath) > 0) and (NewPath[Length(NewPath)] = ';') then
      SetLength(NewPath, Length(NewPath) - 1);
    RegWriteStringValue(HKCU, 'Environment', 'Path', NewPath);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    AddToPath;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromPath;
end;
