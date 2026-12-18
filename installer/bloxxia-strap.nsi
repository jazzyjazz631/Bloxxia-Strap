Unicode true
!define SOURCE_ROOT "${__FILEDIR__}\.."
Name "Bloxxia Strap"
OutFile "${SOURCE_ROOT}\outputs\bloxxia-strap-setup.exe"
Icon "${SOURCE_ROOT}\ui\BloxxiaStrap.UI\bloxxia-strap.ico"
UninstallIcon "${SOURCE_ROOT}\ui\BloxxiaStrap.UI\bloxxia-strap.ico"
InstallDir "$LOCALAPPDATA\Programs\Bloxxia Strap"
RequestExecutionLevel user
ShowInstDetails show
ShowUninstDetails show

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "${SOURCE_ROOT}\outputs\bloxxia-strap.exe"
  File "${SOURCE_ROOT}\outputs\BloxxiaStrap.UI.exe"
  File /oname=config.example.json "${SOURCE_ROOT}\config.example.json"
  CreateDirectory "$SMPROGRAMS\Bloxxia Strap"
  CreateShortcut "$SMPROGRAMS\Bloxxia Strap\Settings.lnk" "$INSTDIR\BloxxiaStrap.UI.exe"
  CreateShortcut "$DESKTOP\Bloxxia Strap.lnk" "$INSTDIR\BloxxiaStrap.UI.exe"
  CreateShortcut "$SMPROGRAMS\Bloxxia Strap\Uninstall.lnk" "$INSTDIR\Uninstall.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BloxxiaStrap" "DisplayName" "Bloxxia Strap"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BloxxiaStrap" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BloxxiaStrap" "InstallLocation" "$INSTDIR"
SectionEnd

Section "Uninstall"
  IfFileExists "$INSTDIR\bloxxia-strap.exe" 0 +2
    ExecWait '"$INSTDIR\bloxxia-strap.exe" --unregister'
  Delete "$SMPROGRAMS\Bloxxia Strap\Settings.lnk"
  Delete "$DESKTOP\Bloxxia Strap.lnk"
  Delete "$SMPROGRAMS\Bloxxia Strap\Uninstall.lnk"
  RMDir "$SMPROGRAMS\Bloxxia Strap"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BloxxiaStrap"
  Delete "$INSTDIR\bloxxia-strap.exe"
  Delete "$INSTDIR\BloxxiaStrap.UI.exe"
  Delete "$INSTDIR\config.example.json"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd

