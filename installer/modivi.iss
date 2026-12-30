; Modivi-Setup.exe: the installer for Windows (Inno Setup 6.7). The release is built with it by .github/workflows/build.yml:
;   ISCC /DExe=<Modivi.exe> /DPictures=<folder> /O<folder> installer\modivi.iss
; The pictures are painted by the test `installer_pictures` (src/ui/app_icon.rs).
;
; It installs for this user only, without an administrator. The id, the folder offered first, the name of the exe and of
; the shortcut stay as they are for ever: by them the next installer, the uninstaller and Modivi itself (`src/place`) find
; what this one made.

#ifndef Exe
  #define Exe "..\dist\Modivi.exe"
#endif
#ifndef Pictures
  #define Pictures "..\target\installer"
#endif
#define Major
#define Minor
#define Patch
#define Build
#expr GetVersionComponents(Exe, Major, Minor, Patch, Build)
#define Numbers Str(Major) + "." + Str(Minor) + "." + Str(Patch)
; In words: 0.1.1-beta.1, where the numbers are only 0.1.1.
#define Words GetStringFileInfo(Exe, "ProductVersion")

[Setup]
AppId=Reoptima.Modivi
AppName=Modivi
; No version here, so none in the system's list of programs: Modivi updates itself, and the list would keep the old one.
AppVerName=Modivi
AppPublisher=Reoptima
AppPublisherURL=https://github.com/Reoptima/modivi
AppSupportURL=https://github.com/Reoptima/modivi/issues
VersionInfoVersion={#Numbers}
VersionInfoTextVersion={#Words}
VersionInfoProductTextVersion={#Words}
VersionInfoDescription=Modivi Setup
VersionInfoCopyright=Copyright (C) 2026 Reoptima. License: GPL-3.0-or-later

PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
; The player chooses the folder once. After that it is always the same one, so that there are never two of them: the code
; below finds it, rather than Inno Setup, which would keep to a folder that is gone (a disk taken out) and not ask.
DefaultDirName={userpf}\Modivi
DisableDirPage=no
UsePreviousAppDir=no
DisableProgramGroupPage=yes
; The mutex an open Modivi has (`os::mark_open`): both the installer and the uninstaller ask to close it and wait. They
; do not close it themselves, as it may be in the middle of changing the player's files.
AppMutex=ModiviIsOpen
CloseApplications=no

OutputBaseFilename=Modivi-Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dynamic
SetupIconFile={#Pictures}\Modivi.ico
WizardSmallImageFile={#Pictures}\small.png
WizardSmallImageFileDynamicDark={#Pictures}\small.png
WizardImageFile={#Pictures}\tall.png
WizardImageFileDynamicDark={#Pictures}\tall.png
UninstallDisplayIcon={app}\Modivi.exe
ShowLanguageDialog=auto

[Languages]
Name: en; MessagesFile: "compiler:Default.isl,en.isl"
Name: de; MessagesFile: "compiler:Languages\German.isl,de.isl"
Name: es; MessagesFile: "compiler:Languages\Spanish.isl,es.isl"
Name: fr; MessagesFile: "compiler:Languages\French.isl,fr.isl"
Name: ja; MessagesFile: "compiler:Languages\Japanese.isl,ja.isl"
Name: ko; MessagesFile: "compiler:Languages\Korean.isl,ko.isl"
Name: pl; MessagesFile: "compiler:Languages\Polish.isl,pl.isl"
Name: ptBR; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl,pt-BR.isl"
Name: ru; MessagesFile: "compiler:Languages\Russian.isl,ru.isl"
Name: tr; MessagesFile: "compiler:Languages\Turkish.isl,tr.isl"
Name: uk; MessagesFile: "compiler:Languages\Ukrainian.isl,uk.isl"
; Inno Setup 6 has no Chinese: what is not in our file is shown in English.
Name: zhCN; MessagesFile: "compiler:Default.isl,zh-CN.isl"

[Files]
; Always replaced: a beta and the release after it have the same number, and Inno Setup would keep the beta.
Source: "{#Exe}"; DestDir: "{app}"; DestName: "Modivi.exe"; Flags: ignoreversion; BeforeInstall: PutAside

[Icons]
Name: "{userprograms}\Modivi"; Filename: "{app}\Modivi.exe"
Name: "{userdesktop}\Modivi"; Filename: "{app}\Modivi.exe"; Check: DesktopToo

[Run]
Filename: "{app}\Modivi.exe"; Description: "{cm:LaunchProgram,Modivi}"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
; What an update cut off may leave beside the exe (`net::update`). By name: the folder is one the player chose, and may
; have other files in it.
Type: files; Name: "{app}\Modivi.exe.new"
Type: files; Name: "{app}\Modivi.exe.download"
Type: files; Name: "{app}\Modivi.exe.old"
Type: files; Name: "{app}\Modivi.exe.del"
Type: files; Name: "{app}\Modivi.exe.del?"
; The folder too, if it was there before the installer.
Type: dirifempty; Name: "{app}"

[Code]
var
  DesktopBox: TNewCheckBox;
  InstalledIn: String; { the folder of the Modivi installed already, or nothing }

{ Where the installer before this one put it, or else where Modivi's own button does. }
function FindInstalled: String;
begin
  if RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#SetupSetting("AppId")}_is1', 'Inno Setup: App Path', Result) then
    if FileExists(AddBackslash(Result) + 'Modivi.exe') then
      Exit;
  Result := ExpandConstant('{#SetupSetting("DefaultDirName")}');
  if not FileExists(Result + '\Modivi.exe') then
    Result := '';
end;

{ A newer Modivi is in that folder already: it is replaced only when the player says so. }
function MayReplace(Dir: String): Boolean;
var
  Major, Minor, Patch, Build: Word;
  Installed, Mine: Int64;
begin
  Result := True;
  if not GetVersionComponents(AddBackslash(Dir) + 'Modivi.exe', Major, Minor, Patch, Build) then
    Exit;
  Installed := PackVersionComponents(Major, Minor, Patch, 0);
  Mine := PackVersionComponents({#Major}, {#Minor}, {#Patch}, 0);
  if ComparePackedVersion(Installed, Mine) > 0 then
    Result := SuppressibleMsgBox(FmtMessage(CustomMessage('NewerInstalled'), [Format('%d.%d.%d', [Major, Minor, Patch]), '{#Words}']),
      mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES;
end;

function InitializeSetup: Boolean;
begin
  InstalledIn := FindInstalled;
  Result := (InstalledIn = '') or MayReplace(InstalledIn);
end;

{ Whether files can be put into that folder without an administrator. Tried for real, as rights cannot be told from a name,
  and what was made for it is taken away again. Of a path that cannot be a folder Inno Setup speaks itself. }
function CanWrite(Dir: String): Boolean;
var
  Up, Top, Trial: String;
  I: Integer;
begin
  Result := True;
  if (Copy(Dir, 2, 2) <> ':\') and (Copy(Dir, 1, 2) <> '\\') then
    Exit;
  for I := 3 to Length(Dir) do
    if Pos(Dir[I], '/:*?"<>|') > 0 then
      Exit;
  Up := Dir;
  while not DirExists(Up) do
  begin
    Top := Up; { the topmost folder that has to be made }
    Up := ExtractFileDir(Up);
    if (Up = '') or (Up = Top) then
      Exit; { there is no such disk }
  end;
  Trial := AddBackslash(Dir) + 'Modivi.exe.new';
  Result := ForceDirectories(Dir) and SaveStringToFile(Trial, 'x', False);
  DeleteFile(Trial);
  Up := Dir;
  while (Top <> '') and (Length(Up) >= Length(Top)) do
  begin
    RemoveDir(Up);
    Up := ExtractFileDir(Up);
  end;
end;

{ Installed already: it goes to the same folder. }
function ShouldSkipPage(Page: Integer): Boolean;
begin
  Result := (Page = wpSelectDir) and (InstalledIn <> '');
end;

function NextButtonClick(Page: Integer): Boolean;
var
  Dir: String;
begin
  Result := True;
  if (Page <> wpSelectDir) or (InstalledIn <> '') then
    Exit;
  Dir := RemoveBackslashUnlessRoot(Trim(WizardDirValue));
  if CanWrite(Dir) then
    Result := MayReplace(Dir)
  else
  begin
    SuppressibleMsgBox(FmtMessage(CustomMessage('CannotWrite'), [Dir]), mbError, MB_OK, IDOK);
    Result := False;
  end;
end;

{ The few lines of the page fit: wrapped, without scroll bars. Under them the box for a shortcut on the desktop: not
  ticked, unless there is one already: so the next installer knows what was chosen, and one the player has deleted does
  not come back. Or the command line asks for it (/DESKTOP=1, for an installation without windows). }
procedure InitializeWizard;
var
  Memo: TNewMemo;
begin
  if InstalledIn <> '' then
    WizardForm.DirEdit.Text := InstalledIn; { whatever /DIR= says }
  Memo := WizardForm.ReadyMemo;
  Memo.ScrollBars := ssNone;
  Memo.WordWrap := True;
  DesktopBox := TNewCheckBox.Create(WizardForm);
  DesktopBox.Parent := Memo.Parent;
  DesktopBox.Caption := CustomMessage('CreateDesktopIcon');
  DesktopBox.Checked := FileExists(ExpandConstant('{userdesktop}\Modivi.lnk')) or (ExpandConstant('{param:desktop|0}') = '1');
  DesktopBox.Height := ScaleY(20);
  DesktopBox.SetBounds(Memo.Left, Memo.Top + Memo.Height - DesktopBox.Height, Memo.Width, DesktopBox.Height);
  DesktopBox.Anchors := [akLeft, akRight, akBottom];
  Memo.Height := Memo.Height - DesktopBox.Height - ScaleY(8);
end;

{ An AI app may keep Modivi open without a window (Modivi.exe --mcp), for days. `AppMutex` does not tell of it, and there
  is nothing for the player to close. Windows does not let such a program be replaced, only renamed: it goes on under one
  of the names an update gives it, and the next Modivi that starts deletes it (`net::update::sweep`). }
function Runs(Exe: String): Boolean;
begin
  Result := FileExists(Exe) and not SaveStringToFile(Exe, '', True);
end;

procedure PutAside;
var
  Exe, Gone: String;
  I: Integer;
begin
  Exe := ExpandConstant('{app}\Modivi.exe');
  if not Runs(Exe) then
    Exit;
  for I := 1 to 9 do
  begin
    Gone := Exe + '.del';
    if I > 1 then
      Gone := Gone + IntToStr(I);
    DeleteFile(Gone);
    if RenameFile(Exe, Gone) then
      Exit;
  end;
end;

{ Before the uninstallation they are told to close (`os::Bell::to_leave`): one closes after the question it works at. }
function CreateEvent(Rights: LongWord; All, Rung: Integer; Name: String): LongWord;
external 'CreateEventW@kernel32.dll stdcall uninstallonly';
function SetEvent(Event: LongWord): Integer;
external 'SetEvent@kernel32.dll stdcall uninstallonly';

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  I: Integer;
begin
  if Step <> usUninstall then
    Exit;
  SetEvent(CreateEvent(0, 1, 0, 'ModiviLeave'));
  for I := 1 to 100 do
    if Runs(ExpandConstant('{app}\Modivi.exe')) or Runs(ExpandConstant('{app}\Modivi.exe.del')) then
      Sleep(200);
end;

function DesktopToo: Boolean;
begin
  Result := DesktopBox.Checked;
end;

{ What is about to happen, on the last page before the installation. }
function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  Result := SetupMessage(msgReadyMemoDir) + NewLine + Space + WizardDirValue + NewLine + NewLine + CustomMessage('StartMenu') + NewLine + NewLine + CustomMessage('NothingLost');
end;
