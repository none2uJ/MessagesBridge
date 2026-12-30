Unicode true
!include LogicLib.nsh
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Messages"
Name "Messages"
OutFile "MessagesSetup.exe"
Icon "assets\messages.ico"
UninstallIcon "assets\messages.ico"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Messages"
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section
  nsExec::Exec 'taskkill /F /IM MessagesBridge.exe'
  Sleep 500
  SetOutPath "$INSTDIR"
  File "dist\MessagesBridge.exe"
  File "dist\WebView2Loader.dll"
  File "dist\Messages.exe"
  File "assets\install-bridge.ps1"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Messages.lnk" "$INSTDIR\Messages.exe"
  CreateShortcut "$DESKTOP\Messages.lnk" "$INSTDIR\Messages.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Messages"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\MessagesBridge.exe"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Messages" '"$INSTDIR\MessagesBridge.exe" --background'
  DetailPrint "Installing Bluetooth transport component..."
  ExecWait 'powershell -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\install-bridge.ps1"' $0
  ${If} $0 != 0
    Abort "The Bluetooth transport component was not installed. See MessagesSetup.log in your user folder."
  ${EndIf}
  Exec '"$INSTDIR\Messages.exe"'
SectionEnd

# The Bluetooth transport component and your saved messages are left in place
Section Uninstall
  nsExec::Exec 'taskkill /F /IM MessagesBridge.exe'
  Sleep 500
  ExecWait '"$INSTDIR\MessagesBridge.exe" --stop'
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Messages"
  Delete "$INSTDIR\MessagesBridge.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\Messages.exe"
  Delete "$INSTDIR\install-bridge.ps1"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Messages.lnk"
  Delete "$DESKTOP\Messages.lnk"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
