; Modivi-Setup.exe: the installer for Windows (Inno Setup 6.7). The release is built with it by .github/workflows/build.yml:
;   ISCC /DExe=<Modivi.exe> /DPictures=<folder> /O<folder> installer\modivi.iss
; The pictures are painted by the test `installer_pictures` (src/ui/app_icon.rs).
;
; It installs for this user only, without an administrator. The id, the folder, the name of the exe and of the shortcut
; stay as they are for ever: by them the next installer and the uninstaller find what this one made.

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
; Always the same place, so that there are never two of them.
DefaultDirName={userpf}\Modivi
DisableDirPage=yes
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
Source: "{#Exe}"; DestDir: "{app}"; DestName: "Modivi.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Modivi"; Filename: "{app}\Modivi.exe"
Name: "{userdesktop}\Modivi"; Filename: "{app}\Modivi.exe"; Check: DesktopToo

[Run]
Filename: "{app}\Modivi.exe"; Description: "{cm:LaunchProgram,Modivi}"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
; What an update cut off may leave beside the exe (`net::update`). Nothing of the player's is in this folder.
Type: files; Name: "{app}\Modivi.exe.new"
Type: files; Name: "{app}\Modivi.exe.download"
Type: files; Name: "{app}\Modivi.exe.old"
Type: files; Name: "{app}\Modivi.exe.del"
; The folder too, if it was there before the installer.
Type: dirifempty; Name: "{app}"

[Code]
var
  DesktopBox: TNewCheckBox;

{ A newer Modivi is there already: it is replaced only when the player says so. }
function InitializeSetup: Boolean;
var
  Major, Minor, Patch, Build: Word;
  Installed, Mine: Int64;
begin
  Result := True;
  if not GetVersionComponents(ExpandConstant('{userpf}\Modivi\Modivi.exe'), Major, Minor, Patch, Build) then
    Exit;
  Installed := PackVersionComponents(Major, Minor, Patch, 0);
  Mine := PackVersionComponents({#Major}, {#Minor}, {#Patch}, 0);
  if ComparePackedVersion(Installed, Mine) > 0 then
    Result := SuppressibleMsgBox(FmtMessage(CustomMessage('NewerInstalled'), [Format('%d.%d.%d', [Major, Minor, Patch]), '{#Words}']),
      mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES;
end;

{ The few lines of the page fit: wrapped, without scroll bars. Under them the box for a shortcut on the desktop: not
  ticked, unless there is one already: so the next installer knows what was chosen, and one the player has deleted does
  not come back. Or the command line asks for it (/DESKTOP=1, for an installation without windows). }
procedure InitializeWizard;
var
  Memo: TNewMemo;
begin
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

function DesktopToo: Boolean;
begin
  Result := DesktopBox.Checked;
end;

{ What is about to happen, on the only page before the installation. }
function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  Result := SetupMessage(msgReadyMemoDir) + NewLine + Space + WizardDirValue + NewLine + NewLine + CustomMessage('StartMenu') + NewLine + NewLine + CustomMessage('NothingLost');
end;
