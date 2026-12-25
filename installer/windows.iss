#ifndef AppVersion
  #error AppVersion must be supplied by package.ps1
#endif
#ifndef AppBinary
  #define AppBinary AddBackslash(SourcePath) + "..\target\release\clip.exe"
#endif

[Setup]
AppId=devDocs404.Clip
AppName=Clip
AppVersion={#AppVersion}
AppVerName=Clip {#AppVersion}
AppPublisher=devDocs404
AppPublisherURL=https://github.com/devDocs404/Clip
AppUpdatesURL=https://github.com/devDocs404/Clip/releases
AppSupportURL=https://github.com/devDocs404/Clip/issues
DefaultDirName={localappdata}\Programs\Clip
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE
SetupIconFile=..\assets\clip.ico
UninstallDisplayIcon={app}\clip.exe
UninstallDisplayName=Clip
OutputDir=..\dist
OutputBaseFilename=Clip-v{#AppVersion}-windows-x86_64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Clip
VersionInfoProductVersion={#AppVersion}
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#AppBinary}"; DestDir: "{app}"; DestName: "clip.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Clip"; Filename: "{app}\clip.exe"; WorkingDir: "{app}"; Comment: "Ultra-fast native Windows clipboard optimizer"
Name: "{userdesktop}\Clip"; Filename: "{app}\clip.exe"; WorkingDir: "{app}"; Comment: "Ultra-fast native Windows clipboard optimizer"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\clip.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\clip.exe"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\clip.exe"; ValueType: string; ValueName: "Path"; ValueData: "{app}"

[Run]
Filename: "{app}\clip.exe"; Description: "{cm:LaunchProgram,Clip}"; Flags: nowait postinstall skipifsilent

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM clip.exe /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(150);
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ResultCode: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM clip.exe /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Clip');
  end;
end;
