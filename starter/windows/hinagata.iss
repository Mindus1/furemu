; 中文注入：中文 血 龍 火 山 水 金 木 土 屎
; The installer for Windows. windows/build.sh says the version and where the result goes.

[Setup]
AppId=io.github.mindus1.hinagata
AppName=Hinagata
AppVersion={#Version}
AppPublisher=Mindus1
AppPublisherURL=https://github.com/Mindus1/hinagata
UninstallDisplayName=Hinagata
UninstallDisplayIcon={app}\Hinagata.exe
OutputBaseFilename=Hinagata-v{#Version}-windows-x64-setup
SetupIconFile=..\assets\app.ico
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Into the user's own folder, so nobody needs an administrator.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Hinagata
DisableProgramGroupPage=yes
; The language of Windows, like the app itself.
ShowLanguageDialog=no

[Languages]
Name: en; MessagesFile: compiler:Default.isl
Name: de; MessagesFile: compiler:Languages\German.isl

[Files]
Source: ..\target\release\Hinagata.exe; DestDir: {app}; Flags: ignoreversion
Source: ..\LICENSE; DestDir: {app}; Flags: ignoreversion
Source: ..\THIRD-PARTY.md; DestDir: {app}; Flags: ignoreversion

[Icons]
Name: {autoprograms}\Hinagata; Filename: {app}\Hinagata.exe

[Run]
Filename: {app}\Hinagata.exe; Description: {cm:LaunchProgram,Hinagata}; Flags: nowait postinstall skipifsilent

[Code]
function IsRunning(Name: String): Boolean;
begin
  Result := False;
  if FileExists(Name) then
    try
      TFileStream.Create(Name, fmOpenReadWrite).Free;
    except
      Result := True;
    end;
end;

{ Windows keeps the file of a running program, so the uninstaller would leave it behind. }
function InitializeUninstall: Boolean;
begin
  Result := True;
  while Result and IsRunning(ExpandConstant('{app}\Hinagata.exe')) do
    Result := SuppressibleMsgBox(FmtMessage(SetupMessage(msgUninstallAppRunningError), ['Hinagata']), mbError, MB_OKCANCEL, IDCANCEL) = IDOK;
end;
