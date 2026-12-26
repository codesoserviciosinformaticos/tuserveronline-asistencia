#!/usr/bin/env bash
# Abre el APK en un emulador y comprueba que sigue abierto. Uso: probar.sh <apk>
set -uo pipefail
APK=$1; P=es.codeso.tuserveronline.asistencia; mkdir -p prueba; mal=0
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
export ANDROID_AVD_HOME="$HOME/.android/avd"; mkdir -p "$ANDROID_AVD_HOME"
sudo chmod 666 /dev/kvm
IMG="system-images;android-34;google_apis;x86_64"
yes | sdkmanager --install emulator "$IMG" >/dev/null
echo no | avdmanager create avd -n prueba -k "$IMG" -d pixel_6 --force
emulator -avd prueba -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect -memory 4096 > prueba/emulador.log 2>&1 &
timeout 300 adb wait-for-device
timeout 420 bash -c 'until [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d "\r")" = 1 ]; do sleep 3; done' || { echo "El emulador no arranca"; exit 1; }
sleep 15
adb shell cmd locale set-app-locales $P --locales es-ES 2>/dev/null || true
adb install -r "$APK" || exit 1
adb shell cmd locale set-app-locales $P --locales es-ES || true
adb logcat -c
adb shell monkey -p $P -c android.intent.category.LAUNCHER 1; sleep 30
adb exec-out screencap -p > prueba/1-inicio.png
adb shell uiautomator dump /sdcard/v.xml >/dev/null 2>&1 && adb pull /sdcard/v.xml prueba/1-inicio.xml >/dev/null
# Lo mismo que hará el cliente: iniciar el servicio y aceptar los permisos
pulsar() { # texto o descripción (expresión regular)
  adb shell uiautomator dump /sdcard/v.xml >/dev/null 2>&1; adb pull /sdcard/v.xml /tmp/v.xml >/dev/null 2>&1
  python3 - "$1" <<'PY'
import re,sys
import xml.etree.ElementTree as T
for n in T.parse('/tmp/v.xml').iter('node'):
    if re.search(sys.argv[1],n.get('text','')+'|'+n.get('content-desc',''),re.I):
        a,b,c,d=map(int,re.findall(r'\d+',n.get('bounds'))); print((a+c)//2,(b+d)//2); break
PY
}
i=2; vistos=""
for vuelta in 1 2 3 4 5 6 7 8 9; do
  hecho=""
  for t in "\\|(detener|parar|stop) (el )?(servicio|service)$" "estoy de acuerdo|i agree" "^(permitir|allow|while using the app)\\|" "^(start now|start|start recording|share screen|iniciar ahora|comenzar)\\|" "\\|(iniciar|start) (servicio|service)$" "^aceptar|^ok\||\|ok$|\|aceptar$"; do
    xy=$(pulsar "$t"); [ -z "$xy" ] && continue
    echo "vuelta $vuelta: «$t» en $xy"
    if [[ "$t" == *detener* ]]; then compartiendo=1; break 2; fi
    adb shell input tap $xy; hecho=1; sleep 4
    adb exec-out screencap -p > "prueba/$i.png"; i=$((i+1)); break
  done
  [ -z "$hecho" ] && sleep 2
done
if [ -n "${compartiendo:-}" ]; then echo "Compartiendo pantalla"; else echo "NO LLEGA A COMPARTIR"; mal=1; fi
adb shell uiautomator dump /sdcard/v.xml >/dev/null 2>&1; adb pull /sdcard/v.xml prueba/final.xml >/dev/null 2>&1
adb shell dumpsys media_projection > prueba/captura.txt
adb shell cat /proc/net/udp /proc/net/udp6 > prueba/udp.txt 2>&1
sleep 10; adb exec-out screencap -p > prueba/$i-final.png
adb logcat -d > prueba/logcat.txt
if adb shell pidof $P >/dev/null; then echo "Sigue abierta"; else echo "SE HA CERRADO"; mal=1; fi
grep -nE "FATAL EXCEPTION|UnsatisfiedLinkError|signal 11" prueba/logcat.txt | head && true
grep -q "FATAL EXCEPTION" prueba/logcat.txt && mal=1
grep -c "asistencia.tuserveronline.com" prueba/logcat.txt
adb emu kill || true
exit $mal
