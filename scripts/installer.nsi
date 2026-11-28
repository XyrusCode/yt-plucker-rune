; NSIS installer for the Rune build of Video Plucker Rune.
; Invoked with: makensis /DVERSION=x.y.z /DBIN=<staging dir> /DOUT=<setup.exe> /DICON=<icon.ico> scripts/installer.nsi

!ifndef ICON
  !define ICON "..\src-tauri\icons\icon.ico"
!endif

Name "Video Plucker Rune"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Video Plucker Rune"
InstallDirRegKey HKCU "Software\Video Plucker Rune" "InstallDir"
RequestExecutionLevel user
ShowInstDetails show
Icon "${ICON}"
UninstallIcon "${ICON}"

Section "Install"
  SetOutPath "$INSTDIR"
  File /r "${BIN}\*.*"


  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Video Plucker Rune" "DisplayName" "Video Plucker Rune"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Video Plucker Rune" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Video Plucker Rune" "DisplayVersion" "${VERSION}"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Video Plucker Rune" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Video Plucker Rune" "NoRepair" 1
  WriteUninstaller "$INSTDIR\uninstall.exe"
SectionEnd

Section "Uninstall"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Video Plucker Rune"
  RMDir /r "$INSTDIR"
SectionEnd
