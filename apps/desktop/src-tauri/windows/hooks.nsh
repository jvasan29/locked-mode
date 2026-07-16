!macro NSIS_HOOK_PREINSTALL
  ${If} ${FileExists} "$INSTDIR\resources\locked-mode-service.exe"
    ExecWait '"$SYSDIR\sc.exe" query LockedModeEngine' $0
    ${If} $0 == 0
      DetailPrint "Preparing the existing Locked Mode service for update..."
      ExecWait '"$INSTDIR\resources\locked-mode-service.exe" uninstall' $0
      ${If} $0 != 0
        MessageBox MB_ICONSTOP|MB_OK "Locked Mode cannot be updated while a strict session is active, or the existing service could not be stopped."
        Abort
      ${EndIf}
      ; The service reconciles on a short timer. Give the old process time to
      ; release its executable after Service Control Manager marks it for deletion.
      Sleep 5000
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Preparing Locked Mode local data directory..."
  CreateDirectory "$APPDATA\LockedMode"
  ExecWait '"$SYSDIR\icacls.exe" "$APPDATA\LockedMode" /inheritance:r /grant:r "*S-1-5-18:(OI)(CI)F" "*S-1-5-32-544:(OI)(CI)F" "*S-1-5-32-545:(OI)(CI)M"' $0
  ${If} $0 != 0
    MessageBox MB_ICONSTOP|MB_OK "Locked Mode could not secure its local data directory. Setup cannot continue."
    Abort
  ${EndIf}

  DetailPrint "Installing Locked Mode enforcement service..."
  ExecWait '"$INSTDIR\resources\locked-mode-service.exe" install' $0
  ${If} $0 != 0
    MessageBox MB_ICONSTOP|MB_OK "Locked Mode could not install its enforcement service. If a strict session is active, wait for it to expire before updating."
    Abort
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} ${FileExists} "$INSTDIR\resources\locked-mode-service.exe"
    DetailPrint "Removing Locked Mode enforcement service..."
    ExecWait '"$INSTDIR\resources\locked-mode-service.exe" uninstall' $0
    ${If} $0 != 0
      MessageBox MB_ICONSTOP|MB_OK "Locked Mode cannot be uninstalled while a strict session is active. Wait for the session to expire and try again."
      Abort
    ${EndIf}
  ${EndIf}
!macroend
