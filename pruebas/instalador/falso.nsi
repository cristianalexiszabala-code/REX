; REX.exe de mentira para probar el instalador: solo apunta con que argumentos lo abrieron.
Unicode true
SilentInstall silent
OutFile "${SALIDA}"
RequestExecutionLevel user
!include FileFunc.nsh
Section
${GetParameters} $0
FileOpen $1 "$TEMP\rex-instalador.log" a
FileSeek $1 0 END
FileWrite $1 "$EXEFILE $0$\r$\n"
FileClose $1
SectionEnd
