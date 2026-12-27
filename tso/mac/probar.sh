#!/usr/bin/env bash
# Instala y abre la versión de cliente y la de técnico; comprueba que siguen abiertas y conectan.
set -uo pipefail
mkdir -p prueba; mal=0
for n in TuServerOnline-Asistencia TuServerOnline-Tecnico; do
  hdiutil attach -nobrowse -mountpoint "/tmp/m-$n" "$(ls salida/$n-x86_64.dmg salida/$n-aarch64.dmg 2>/dev/null | head -1)" >/dev/null
  ditto "/tmp/m-$n/$n.app" "/Applications/$n.app"; hdiutil detach "/tmp/m-$n" >/dev/null
  codesign --verify --deep --strict "/Applications/$n.app" || mal=1
  open "/Applications/$n.app"; sleep 30
  screencapture -x "prueba/$n.png" || true
  if pgrep -x "$n" >/dev/null; then echo "$n: abierta"; else echo "$n: SE HA CERRADO"; mal=1; fi
  ls -R ~/Library/Preferences/com.carriez.$n > "prueba/$n-config.txt" 2>&1 || true
  cp -R ~/Library/Logs/$n "prueba/$n-logs" 2>/dev/null || true
  cp ~/Library/Logs/DiagnosticReports/*"$n"* prueba/ 2>/dev/null || true
  if grep -rq "asistencia.tuserveronline.com" "prueba/$n-logs"; then echo "$n: usa nuestro servidor"; else echo "$n: sin rastro de nuestro servidor"; mal=1; fi
  if grep -rq "rustdesk\.com" "prueba/$n-logs"; then echo "$n: AVISO, aparece rustdesk.com"; grep -rh "rustdesk\.com" "prueba/$n-logs" | head -5; fi
  pkill -x "$n" || true; sleep 3
done
exit $mal
