# Messages.exe: repairs the Bluetooth transport component if any of its files were deleted, then opens Messages
Unicode true
!include FileFunc.nsh
Name "Messages"
OutFile "dist\Messages.exe"
Icon "assets\messages.ico"
RequestExecutionLevel user
SilentInstall silent

Section
  ${GetParameters} $1
  IfFileExists "$PROFILE\iPhoneBridge\app\launch.pyw" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\server.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\phone.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\obex.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\calls.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\toast.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\drop.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\appicon.py" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\static\index.html" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\static\icon-default.ico" 0 repair
  IfFileExists "$PROFILE\iPhoneBridge\app\static\icon-default.png" 0 repair
  ReadRegStr $2 HKCU "Software\Python\PythonCore\3.14\InstallPath" "WindowedExecutablePath"
  StrCmp $2 "" 0 start
  ReadRegStr $2 HKCU "Software\Python\PythonCore\3.13\InstallPath" "WindowedExecutablePath"
  StrCmp $2 "" repair start
repair:
  ExecWait 'powershell -NoProfile -ExecutionPolicy Bypass -File "$EXEDIR\install-bridge.ps1"' $0
  StrCmp $0 0 start
  MessageBox MB_ICONSTOP "The Bluetooth transport component could not be repaired. See MessagesSetup.log in your user folder."
  Quit
start:
  Exec '"$EXEDIR\MessagesBridge.exe" $1'
SectionEnd
