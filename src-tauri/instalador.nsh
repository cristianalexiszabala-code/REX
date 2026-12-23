; El fondo del escritorio (rex-fondo.exe) sigue abierto sin REX: se cierra antes de cambiar sus archivos,
; se vuelve a poner al terminar de actualizar, y al desinstalar se quita del todo.
!macro NSIS_HOOK_PREINSTALL
  IfFileExists "$INSTDIR\rex-fondo.exe" 0 +2
    ExecWait '"$INSTDIR\rex-fondo.exe" --parar'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  IfFileExists "$APPDATA\com.cazu.rex\fondo-escritorio\config.json" 0 +2
    Exec '"$INSTDIR\rex-fondo.exe"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    IfFileExists "$INSTDIR\rex-fondo.exe" 0 +2
      ExecWait '"$INSTDIR\rex-fondo.exe" --quitar'
  ${EndIf}
!macroend
