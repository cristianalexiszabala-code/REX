#!/usr/bin/env bash
# Sube un motor (lo baja REX solo, la gente no lo toca) a la Release fija «motores».
# Uso: subir_motor.sh archivo.zip "nombre que se ve"
set -eu
archivo="$1"; nombre="$2"
if ! gh release view motores > /dev/null 2>&1; then
  notas="Aquí no hay nada que instalar. REX baja estos motores solo, cuando un juego los necesita. Para instalar REX entra a la [última versión](https://github.com/$GITHUB_REPOSITORY/releases/latest)."
  # Sobre la primera versión, para que quede de última en la lista. Si GitHub no deja, sobre la de ahora.
  # (Varios trabajos llegan a la vez: si otro ya la creó, sigue.)
  for donde in 7c839d197aa09772c373b65d8a5357079b39181d "$GITHUB_SHA"; do
    gh release create motores --target "$donde" --prerelease --latest=false --title "Motores de REX (se bajan solos)" --notes "$notas" && break
    sleep 5; gh release view motores > /dev/null 2>&1 && break
  done
fi
gh release upload motores "$archivo#$nombre" --clobber
# Puente: REX 0.50 y anteriores los busca en la última versión. Solo la v0.51 los lleva también;
# desde la v0.52 la página de cada versión queda solo con los instaladores.
case "$GITHUB_REF_NAME" in
  v0.51.*) gh release upload "$GITHUB_REF_NAME" "$archivo#$nombre" --clobber ;;
esac
