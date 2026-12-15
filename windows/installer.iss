; Nimbra's Windows installer (Inno Setup 6). CI builds it after the release build:
;
;   ISCC /DAppVersion=0.1.26 /DSourceDir=<folder with nimbra.exe and the WebView2 setup> windows\installer.iss
;
; It installs for the signed-in user only, in %LOCALAPPDATA%\Programs\Nimbra: no
; administrator password, and an update can run it again quietly (/VERYSILENT, and
; /RELAUNCH=1 to open Nimbra after). Mail and settings live elsewhere (%APPDATA%\Nimbra)
; and stay when Nimbra is uninstalled.

#ifndef AppVersion
  #error Pass the version: /DAppVersion=x.y.z
#endif
#ifndef SourceDir
  #error Pass the folder with nimbra.exe: /DSourceDir=...
#endif

[Setup]
; Never change: Windows knows the installed Nimbra by it (updates, uninstall).
AppId={{EA2C3455-42BF-4AAB-B57E-AB229B114049}
AppName=Nimbra
AppVersion={#AppVersion}
AppVerName=Nimbra {#AppVersion}
AppPublisher=Nimbra
AppPublisherURL=https://nimbra.me
AppSupportURL=https://nimbra.me
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Nimbra
VersionInfoDescription=Nimbra Setup
; This user only: no UAC prompt, installed under %LOCALAPPDATA%\Programs.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Nimbra
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
SetupIconFile=..\assets\windows\nimbra.ico
UninstallDisplayIcon={app}\nimbra.exe
UninstallDisplayName=Nimbra
OutputDir=..\target\installer
OutputBaseFilename=Nimbra-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
; A running Nimbra is asked to quit before its files are replaced (it quits on close).
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\nimbra.exe"; DestDir: "{app}"; Flags: ignoreversion
; The assistants' helper (src/bin/nimbra-mcp.rs), started by assistants from here.
Source: "{#SourceDir}\nimbra-mcp.exe"; DestDir: "{app}"; Flags: ignoreversion
; Microsoft's WebView2 installer, run only on a PC without WebView2 (a few Windows 10s).
Source: "{#SourceDir}\MicrosoftEdgeWebview2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: NeedsWebView2

[Icons]
; The id Windows knows Nimbra's toasts and taskbar button by (src/notify_windows.rs).
Name: "{autoprograms}\Nimbra"; Filename: "{app}\nimbra.exe"; AppUserModelID: "com.riangle.nimbra"
Name: "{autodesktop}\Nimbra"; Filename: "{app}\nimbra.exe"; AppUserModelID: "com.riangle.nimbra"; Tasks: desktopicon

[Registry]
; Nimbra writes these itself at start (its toasts' name and icon, and the nimbra: link a
; toast opens); listed here so uninstalling takes them away.
Root: HKCU; Subkey: "Software\Classes\nimbra"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\com.riangle.nimbra"; Flags: uninsdeletekey

[Run]
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "Installing Microsoft Edge WebView2..."; Check: NeedsWebView2; Flags: waituntilterminated
Filename: "{app}\nimbra.exe"; Description: "Open Nimbra"; Flags: nowait postinstall skipifsilent
; An update Nimbra runs quietly once it has quit (src/update_windows.rs): /RELAUNCH=1 when
; the person asked to restart into the new version.
Filename: "{app}\nimbra.exe"; Flags: nowait; Check: RelaunchAsked

[Code]
// Emails and the message editor are drawn by WebView2. Windows 11 has it; it is looked
// up where its installer records it, for the machine and for this user.
const
  WebView2Key = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function HasWebView2(Root: Integer; Key: String): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root, Key, 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function RelaunchAsked: Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;

function NeedsWebView2: Boolean;
begin
  Result := not (HasWebView2(HKLM, 'SOFTWARE\WOW6432Node\' + WebView2Key)
    or HasWebView2(HKLM, 'SOFTWARE\' + WebView2Key)
    or HasWebView2(HKCU, 'Software\' + WebView2Key));
end;

// Open at login (Settings › General) is Nimbra's own value in the user's Run key
// (src/system.rs): uninstalling takes it away, so Windows doesn't try to start a Nimbra
// that is gone.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Nimbra');
end;
