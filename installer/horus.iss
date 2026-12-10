[Setup]
AppId={{7B2E6E89-93E2-48C6-9A25-88D3E1C8A101}
AppName=Horus
AppVersion=1.0.0
AppVerName=Horus 1.0.0
AppPublisher=voidwalker-0x
AppPublisherURL=https://github.com/voidwalker-0x/horus-clock
AppSupportURL=https://github.com/voidwalker-0x/horus-clock/issues
AppUpdatesURL=https://github.com/voidwalker-0x/horus-clock/releases
LicenseFile=..\LICENSE
DefaultDirName={autopf}\Horus
DefaultGroupName=Horus
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=HorusSetup-1.0.0
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\horus.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\horus.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\app.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\sounds\*"; DestDir: "{app}\sounds"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\Horus"; Filename: "{app}\horus.exe"; IconFilename: "{app}\app.ico"
Name: "{autodesktop}\Horus"; Filename: "{app}\horus.exe"; IconFilename: "{app}\app.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Horus"; ValueType: string; ValueName: "InstallLanguage"; ValueData: "{language}"; Flags: uninsdeletekey

[Run]
Filename: "{app}\horus.exe"; Parameters: "--install-lang={language}"; Description: "{cm:LaunchProgram,Horus}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -WindowStyle Hidden -Command ""Get-ScheduledTask -TaskPath '\Horus\' -ErrorAction SilentlyContinue | Unregister-ScheduledTask -Confirm:$false; Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'Horus' -ErrorAction SilentlyContinue"""; Flags: runhidden; RunOnceId: "HorusCleanupTasks"
