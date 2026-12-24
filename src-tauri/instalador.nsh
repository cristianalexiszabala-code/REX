; Instalador y desinstalador de REX: lo que se suma a la plantilla de Tauri (NSIS).
; Solo ASCII aqui: los textos van en instalador\<idioma>.nsh.
; El fondo del escritorio (rex-fondo.exe) sigue abierto sin REX: se cierra antes de cambiar sus archivos,
; se vuelve a poner al terminar de actualizar, y al desinstalar se quita del todo.

; ---------- pantallas de instalar ----------
!define MUI_WELCOMEPAGE_TITLE "$(rexHola)"
!define MUI_WELCOMEPAGE_TEXT "$(rexHolaTexto)"
!define MUI_DIRECTORYPAGE_TEXT_TOP "$(rexCarpeta)"
!define MUI_FINISHPAGE_TITLE "$(rexListo)"
!define MUI_FINISHPAGE_TEXT "$(rexListoTexto)"
!define MUI_FINISHPAGE_RUN_TEXT "$(rexAbrir)"
!define MUI_CUSTOMFUNCTION_GUIINIT RexAlAbrir
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${TAURIDIR}\instalador\sidebar_desinstalar.bmp"
!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(rexQueBorrar)"

; ---------- idioma ----------
; Igual que el de MUI, pero: no pregunta al actualizar (/P o /UPDATE), pregunta siempre al instalar
; a mano, y guarda en «Idioma» solo lo que se eligio de verdad (REX lo lee: desinstalar.rs).
!macroundef MUI_LANGDLL_DISPLAY
!macro MUI_LANGDLL_DISPLAY
  !ifndef __UNINSTALL__
    Push $0
    ReadRegStr $0 HKCU "${MANUPRODUCTKEY}" "Idioma"
    ${If} $0 != ""
      StrCpy $LANGUAGE $0
    ${EndIf}
    ${IfNot} ${Silent}
    ${AndIf} $PassiveMode <> 1
    ${AndIf} $UpdateMode <> 1
      LangDLL::LangDialog "REX" "Elige tu idioma$\nChoose your language" AC ${MUI_LANGDLL_LANGUAGES_CP} ""
      Pop $LANGUAGE
      ${If} $LANGUAGE == "cancel"
        Abort
      ${EndIf}
      WriteRegStr HKCU "${MANUPRODUCTKEY}" "Idioma" $LANGUAGE
    ${EndIf}
    Pop $0
  !endif
!macroend

; ---------- paginas propias ----------
; Tauri mete este gancho justo antes de la pagina final, cuando sus variables ya existen.
!macro NSIS_HOOK_PREFINISHPAGE
  ; Primera pantalla del desinstalador: «Quieres desinstalar REX?» con Si / No.
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
  !define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW un.RexPregunta
  !define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.RexPreguntaSi
  !define MUI_WELCOMEPAGE_TITLE "$(rexDesTitulo)"
  !define MUI_WELCOMEPAGE_TEXT "$(rexDes)"
  !insertmacro MUI_UNPAGE_WELCOME
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive

  Var RexBoton
  Var RexCancelar
  Var RexPartidas ; 1 = conservar las copias de partidas al borrar los datos

  Function un.RexPregunta
    GetDlgItem $RexBoton $HWNDPARENT 1
    SendMessage $RexBoton ${WM_SETTEXT} 0 "STR:$(rexSi)"
    GetDlgItem $RexBoton $HWNDPARENT 2
    System::Call 'user32::GetWindowTextW(p $RexBoton, w .s, i 64)'
    Pop $RexCancelar
    SendMessage $RexBoton ${WM_SETTEXT} 0 "STR:$(rexNo)"
  FunctionEnd

  Function un.RexPreguntaSi
    SendMessage $RexBoton ${WM_SETTEXT} 0 "STR:$RexCancelar"
  FunctionEnd

  ; Con otra version ya instalada, lo marcado de entrada es instalar encima (no «desinstalar primero»).
  Function RexAlAbrir
    ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $ExistingVersion != ""
    ${AndIf} $ExistingVersion != "${VERSION}"
      StrCpy $ReinstallPageCheck 2
    ${EndIf}
  FunctionEnd
!macroend

; ---------- instalar ----------
!macro NSIS_HOOK_PREINSTALL
  IfFileExists "$INSTDIR\rex-fondo.exe" 0 +2
    ExecWait '"$INSTDIR\rex-fondo.exe" --parar'
  !insertmacro CheckIfAppIsRunning "$INSTDIR\rex-consola.exe" "REX Consola"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  IfFileExists "$APPDATA\com.cazu.rex\fondo-escritorio\config.json" 0 +2
    Exec '"$INSTDIR\rex-fondo.exe"'
!macroend

; ---------- desinstalar ----------
!macro NSIS_HOOK_PREUNINSTALL
  ; Antes de tocar nada: REX cerrado (si se cancela aqui, todo queda como estaba).
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  !insertmacro CheckIfAppIsRunning "$INSTDIR\rex-consola.exe" "REX Consola"

  ${If} $UpdateMode <> 1
    ${If} $DeleteAppDataCheckboxState = 1
    ${AndIf} $PassiveMode <> 1
      MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "$(rexBorrar)" /SD IDYES IDYES +2
        StrCpy $DeleteAppDataCheckboxState 0
    ${EndIf}
    ; Las copias de partidas (Partidas con nombre y Cofre) no se borran sin preguntar aparte: se apartan
    ; aqui y vuelven a su sitio en POSTUNINSTALL, cuando Tauri ya borro el resto.
    ${If} $DeleteAppDataCheckboxState = 1
      StrCpy $RexPartidas 0
      ${If} ${FileExists} "$APPDATA\${BUNDLEID}\partidas\*.*"
      ${OrIf} ${FileExists} "$APPDATA\${BUNDLEID}\cofre\*.*"
        StrCpy $RexPartidas 1
        ${If} $PassiveMode <> 1
          MessageBox MB_YESNO|MB_ICONQUESTION "$(rexPartidas)" /SD IDYES IDYES +2
            StrCpy $RexPartidas 0
        ${EndIf}
      ${EndIf}
      ${If} $RexPartidas = 1
        CreateDirectory "$APPDATA\${BUNDLEID}.partidas"
        Rename "$APPDATA\${BUNDLEID}\partidas" "$APPDATA\${BUNDLEID}.partidas\partidas"
        Rename "$APPDATA\${BUNDLEID}\cofre" "$APPDATA\${BUNDLEID}.partidas\cofre"
      ${EndIf}
    ${EndIf}
    IfFileExists "$INSTDIR\rex-fondo.exe" 0 +2
      ExecWait '"$INSTDIR\rex-fondo.exe" --quitar'
    DetailPrint "$(rexVolver)"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --rex-desinstalar'
    ; Instaladores que REX bajo para actualizarse.
    RMDir /r "$TEMP\REX-actualizacion"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} ${FileExists} "$APPDATA\${BUNDLEID}.partidas\*.*"
    CreateDirectory "$APPDATA\${BUNDLEID}"
    Rename "$APPDATA\${BUNDLEID}.partidas\partidas" "$APPDATA\${BUNDLEID}\partidas"
    Rename "$APPDATA\${BUNDLEID}.partidas\cofre" "$APPDATA\${BUNDLEID}\cofre"
    RMDir "$APPDATA\${BUNDLEID}.partidas" ; solo si quedo vacia
  ${EndIf}
!macroend
