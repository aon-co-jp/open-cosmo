; open-cosmo-router Windows installer (Inno Setup, per user, no administrator rights).
; Keep AppId unchanged: installing a newer version then replaces the older one in place.
; Build: put the built files in a folder and run  ISCC /DMyAppVersion=1.2.3 /DSrcDir=<folder> this.iss
#define MyAppName "open-cosmo-router"
#ifndef MyAppVersion
  #define MyAppVersion "0.0.0"
#endif
#ifndef SrcDir
  #define SrcDir "..\..\target\release"
#endif

[Setup]
#ifdef IsArm64
ArchitecturesAllowed=arm64
#endif
AppId={{75191EF2-D799-54FC-93EE-80E841F91860}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher=aon-co-jp
AppPublisherURL=https://github.com/aon-co-jp/open-cosmo
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
Compression=lzma2
SolidCompression=yes
OutputDir=dist
OutputBaseFilename={#MyAppName}-setup
UninstallDisplayIcon={app}\open-runo-router.exe

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "{#SrcDir}\open-runo-router.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName} folder"; Filename: "{app}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
