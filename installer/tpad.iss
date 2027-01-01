; tPad's installer (Inno Setup 6). For this user only, so Windows asks for no administrator password.
;   iscc /DAppVersion=0.1.0 /DExe=..\tpad.exe installer\tpad.iss
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Exe
  #define Exe "..\rune\target\release\tpad.exe"
#endif

[Setup]
AppId={{2C0B7C52-5B0E-4F0B-9E38-7A1D6C0F7A11}
AppName=tPad
AppVersion={#AppVersion}
AppVerName=tPad {#AppVersion}
AppPublisher=tPad
AppPublisherURL=https://github.com/TriptoAfsin/tPad
AppSupportURL=https://github.com/TriptoAfsin/tPad/issues
AppUpdatesURL=https://github.com/TriptoAfsin/tPad/releases
DefaultDirName={localappdata}\Programs\tPad
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\out
OutputBaseFilename=tPad_{#AppVersion}_x64_setup
SetupIconFile=..\assets\tpad.ico
UninstallDisplayIcon={app}\tpad.exe
UninstallDisplayName=tPad
LicenseFile=..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Closing tPad saves every note first.
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "filetypes"; Description: "Add tPad to ""Open with"" for text, Markdown, JSON, settings, log and code files"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "tpad.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\tPad"; Filename: "{app}\tpad.exe"
Name: "{autodesktop}\tPad"; Filename: "{app}\tpad.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\tpad.exe"; Parameters: "--register"; Flags: runhidden waituntilterminated; Tasks: filetypes
Filename: "{app}\tpad.exe"; Description: "{cm:LaunchProgram,tPad}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; Your notes stay in %LOCALAPPDATA%\tPad: uninstalling removes only the program and its file types.
Filename: "{app}\tpad.exe"; Parameters: "--unregister"; Flags: runhidden waituntilterminated; RunOnceId: "FileTypes"
