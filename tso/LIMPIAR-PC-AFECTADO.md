# Limpiar un PC donde la versión 2026.12.31 «Instalable» dejó cuelgues

La versión **2026.12.31** de la variante **Instalable** dejaba activada de serie la
aceleración de vídeo por hardware (`enable-hwcodec`). Al instalarse crea un **servicio**
que arranca el programa en cada inicio de Windows, y esa comprobación de la tarjeta
gráfica al arrancar es la causa más probable de los cuelgues vistos en un equipo (no está
demostrada: también tenía dos antivirus activos a la vez). La versión **2027.1.1** lo
desactiva de serie. Estos pasos sirven para dejar limpio un equipo ya afectado.

> **Importante:** esto se refiere **solo** a nuestra app de marca
> **`TuServerOnline-Asistencia`**. **No** toques el **RustDesk oficial** que el cliente
> pueda tener instalado aparte (servicio «RustDesk Service», carpeta
> `C:\Program Files\RustDesk`). Son programas distintos.

## Cómo distinguir lo nuestro del RustDesk oficial

| | Nuestra app (marca) | RustDesk oficial (del cliente) |
|---|---|---|
| Servicio | `TuServerOnline-Asistencia` | `RustDesk Service` |
| Carpeta | `C:\Program Files\TuServerOnline-Asistencia` | `C:\Program Files\RustDesk` |
| Datos | `%AppData%\TuServerOnline-Asistencia` y `%LocalAppData%\tuserveronline-asistencia` | `%AppData%\RustDesk` y `%LocalAppData%\rustdesk` |
| En «Aplicaciones» | TuServerOnline-Asistencia | RustDesk |

El **driver de pantalla virtual «USB Mobile Monitor Virtual Display» (usbmmidd / Amyuni)**
que aparezca en el equipo es del **RustDesk oficial** (se instala solo cuando un técnico
activa la pantalla virtual o el modo privacidad en una sesión). **Nuestra app no lo
instala.** No lo quites salvo que el cliente quiera desinstalar también el RustDesk
oficial, y en ese caso hazlo con permiso suyo.

## Camino normal (recomendado)

1. **Configuración → Aplicaciones → Aplicaciones instaladas.**
2. Busca **TuServerOnline-Asistencia** y pulsa **Desinstalar**.
3. Reinicia. Con eso se quita el servicio y la carpeta de `Program Files`.

Si el equipo va tan lento que no deja abrir Configuración, entra en **Modo seguro**
(mantener Mayús al reiniciar → Solución de problemas → Opciones avanzadas → Configuración
de inicio → Modo seguro) y desinstala desde ahí, o usa los pasos manuales.

## Camino manual (si la desinstalación no termina)

Abre **PowerShell como administrador** y ejecuta, una a una:

```powershell
sc.exe stop TuServerOnline-Asistencia
sc.exe delete TuServerOnline-Asistencia
```

```powershell
Get-Process TuServerOnline-Asistencia -ErrorAction SilentlyContinue | Stop-Process -Force
```

```powershell
Remove-Item "C:\Program Files\TuServerOnline-Asistencia" -Recurse -Force -ErrorAction SilentlyContinue
```

```powershell
netsh advfirewall firewall delete rule name="TuServerOnline-Asistencia Service"
```

Datos de configuración (opcional; borra el ID y los ajustes guardados de ESTE equipo):

```powershell
Remove-Item "$env:AppData\TuServerOnline-Asistencia","$env:LocalAppData\tuserveronline-asistencia" -Recurse -Force -ErrorAction SilentlyContinue
```

Entrada de «Aplicaciones» que pueda quedar suelta (solo si sigue apareciendo en la lista):

```powershell
Remove-Item "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\TuServerOnline-Asistencia" -Recurse -Force -ErrorAction SilentlyContinue
```

Reinicia al terminar.

## Comprobar que ha quedado limpio

```powershell
sc.exe query TuServerOnline-Asistencia
```

Debe responder que el servicio **no existe**. El servicio `RustDesk Service`, si lo había,
debe **seguir** ahí: es del RustDesk oficial y no se toca.

## Volver a instalar

Cuando esté publicada la **2027.1.1**, el cliente puede descargar de nuevo desde
`https://tuserveronline.com/remoto/`. Para asistencia puntual basta la variante normal
(sin instalar); la **Instalable** solo hace falta en equipos con mantenimiento desatendido.
