; Inno Setup script for HighRes (HighRes by Karan)

[Setup]
AppId={{D6F48B83-FB1F-4421-BE38-B81B93E940ED}
AppName=HighRes
AppVerName=HighRes by Karan
AppVersion=1.0.0
AppPublisher=Explained by Karan
AppPublisherURL=https://github.com/Explained-by-Karan/HighRes-Cam
OutputDir=Output
OutputBaseFilename=HighRes-Setup
DefaultDirName={autopf}\HighRes
DefaultGroupName=HighRes
PrivilegesRequired=admin
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\crates\app\assets\viewfinder.ico
UninstallDisplayIcon={app}\viewfinder.exe
LicenseFile=..\LICENSE

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\viewfinder.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\viewfinder_vcam.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\HighRes"; Filename: "{app}\viewfinder.exe"; Comment: "HighRes by Karan - High-Resolution Virtual Camera"
Name: "{autodesktop}\HighRes"; Filename: "{app}\viewfinder.exe"; Tasks: desktopicon; Comment: "HighRes by Karan - High-Resolution Virtual Camera"

[Registry]
; Registers the Media Foundation virtual camera COM class (matches scripts/install.ps1).
Root: HKLM; Subkey: "SOFTWARE\Classes\CLSID\{{D6F48B83-FB1F-4421-BE38-B81B93E940ED}"; ValueType: string; ValueName: ""; ValueData: "Viewfinder"; Flags: uninsdeletekey
Root: HKLM; Subkey: "SOFTWARE\Classes\CLSID\{{D6F48B83-FB1F-4421-BE38-B81B93E940ED}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\viewfinder_vcam.dll"
Root: HKLM; Subkey: "SOFTWARE\Classes\CLSID\{{D6F48B83-FB1F-4421-BE38-B81B93E940ED}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Both"

[Run]
Filename: "{sys}\sc.exe"; Parameters: "start FrameServer"; Flags: runhidden
Filename: "{app}\viewfinder.exe"; Description: "{cm:LaunchProgram,HighRes}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{app}\viewfinder.exe"; Parameters: "--remove-camera"; Flags: runhidden; RunOnceId: "RemoveVirtualCamera"
Filename: "{sys}\sc.exe"; Parameters: "stop FrameServer"; Flags: runhidden; RunOnceId: "StopFrameServer"

[Code]
procedure StopAppAndFrameServer();
var
  ResultCode: Integer;
  ExePath: String;
begin
  ExePath := ExpandConstant('{app}\viewfinder.exe');
  if FileExists(ExePath) then
    Exec(ExePath, '--quit', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{sys}\sc.exe'), 'stop FrameServer', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopAppAndFrameServer();
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopAppAndFrameServer();
  Result := True;
end;
