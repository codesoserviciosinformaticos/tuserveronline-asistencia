#!/usr/bin/env bash
# Prepara los .dmg de Mac a partir de la app compilada. Uso: preparar.sh <arquitectura>
# IDENTIDAD="Developer ID Application: ..." firma de verdad; sin ella, firma provisional.
set -euo pipefail
ARCH=$1; IDENTIDAD=${IDENTIDAD:--}
APP=flutter/build/macos/Build/Products/Release/TuServerOnline-Asistencia.app
PB=/usr/libexec/PlistBuddy
mkdir -p salida
hacer() { # versión, nombre de la app, identificador, nombre del .dmg
  local d="montaje/$1" a; a="$d/$2.app"; mkdir -p "$d"; ditto "$APP" "$a"
  if [ "$2" != TuServerOnline-Asistencia ]; then
    mv "$a/Contents/MacOS/TuServerOnline-Asistencia" "$a/Contents/MacOS/$2"
    $PB -c "Set :CFBundleExecutable $2" -c "Set :CFBundleName $2" -c "Set :CFBundleIdentifier $3" \
        -c "Set :CFBundleURLTypes:0:CFBundleURLName $3" \
        -c "Set :CFBundleURLTypes:0:CFBundleURLSchemes:0 $(echo "$2" | tr 'A-Z' 'a-z')" "$a/Contents/Info.plist"
  fi
  cp "tso/$1.txt" "$a/Contents/Resources/custom.txt"
  bash .github/scripts/sign-macos-app.sh "$a" "$IDENTIDAD" flutter/macos/Runner/Release.entitlements
  ln -s /Applications "$d/Applications"
  for i in 1 2 3 4 5; do
    hdiutil create -volname "$2" -srcfolder "$d" -ov -format UDZO "salida/$4-$ARCH.dmg" && break
    [ "$i" = 5 ] && exit 1; sleep 5
  done
}
hacer cliente    TuServerOnline-Asistencia es.codeso.tuserveronline.asistencia TuServerOnline-Asistencia
hacer instalable TuServerOnline-Asistencia es.codeso.tuserveronline.asistencia TuServerOnline-Asistencia-Instalable
hacer tecnico    TuServerOnline-Tecnico    es.codeso.tuserveronline.tecnico    TuServerOnline-Tecnico
ls -l salida
