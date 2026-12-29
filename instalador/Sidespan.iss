; Instalador do Sidespan (Inno Setup 6). Gerado pelo GitHub Actions:
;   iscc /DAppVersion=1.0.0 instalador\Sidespan.iss
; Usa os arquivos de pronto\Sidespan, criados por montar.ps1.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{7C1E4B52-3A0D-4E8B-9C57-51D2A6F0B9E4}
AppName=Sidespan
AppVersion={#AppVersion}
AppVerName=Sidespan {#AppVersion}
AppPublisher=Nyxz
AppPublisherURL=https://nyxz.vip/sidespan/
AppSupportURL=https://github.com/ryuudevoper/Sidespan
AppCopyright=Copyright © 2026 RyuuDev
DefaultDirName={autopf}\Sidespan
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19044
OutputDir=..\dist
OutputBaseFilename=Sidespan-{#AppVersion}-setup
SetupIconFile=..\pc\recursos\sidespan.ico
UninstallDisplayIcon={app}\Sidespan.exe
UninstallDisplayName=Sidespan
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
LicenseFile=..\LICENSE

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
ptbr.ApagarDados=Apagar também os ajustes e a lista de aparelhos já usados?
en.ApagarDados=Also delete the settings and the list of devices already used?
es.ApagarDados=¿Borrar también los ajustes y la lista de dispositivos ya usados?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\pronto\Sidespan\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Sidespan"; Filename: "{app}\Sidespan.exe"
Name: "{autodesktop}\Sidespan"; Filename: "{app}\Sidespan.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Sidespan.exe"; Description: "{cm:LaunchProgram,Sidespan}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  // Na desinstalação silenciosa não pergunta e mantém os dados.
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    if MsgBox(CustomMessage('ApagarDados'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      DelTree(ExpandConstant('{userappdata}\Sidespan'), True, True, True);
end;
