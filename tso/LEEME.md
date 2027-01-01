# TuServerOnline Asistencia

Programa de asistencia remota de Codeso Servicios Informáticos S.L., basado en
[RustDesk](https://github.com/rustdesk/rustdesk) 1.5.5 (Purslane Tech Pte. Ltd.).
No es un producto oficial de RustDesk ni está avalado por sus autores.
Se distribuye con la misma licencia, **AGPL-3.0** (archivo `LICENCE`).

Cambios respecto a RustDesk (diciembre de 2026):
- nombre, iconos y logotipos;
- servidor propio (`asistencia.tuserveronline.com`) y su clave pública;
- configuración firmada con una clave de Codeso (`tso/*.json` y `tso/*.txt`);
- enlace a este código en «Acerca de»;
- sin impresora remota (su componente es cerrado y exclusivo de los clientes de pago de RustDesk);
- compilación de Windows x64, Mac (Intel y Apple Silicon), Android y, como técnico, iPhone y iPad (`.github/workflows/asistencia-*.yml`);
- versión propia por fecha (`tso/version.txt`), visible en el programa, el instalador y las propiedades del archivo;
- actualizaciones propias en Windows (`src/updater/tso.rs`): aviso firmado con Ed25519 en tuserveronline.com, casilla para desactivarlas y versión mínima obligatoria;
- aceleración de vídeo desactivada de serie (`enable-hwcodec`): al abrirse, la comprobación de la tarjeta gráfica podía bloquear algún equipo;
- aviso «Cargando…» con el logo al abrir el programa en Windows y textos de conexión propios;
- identificadores propios en Mac y Android (`es.codeso.tuserveronline.*`).

Versiones: `cliente` (asistencia puntual, sin instalar), `instalable` (equipos con
mantenimiento) y `tecnico`.

Para compilar tu propia versión, cambia en `src/common.rs` la clave pública de
`read_custom_client` por la tuya y firma con ella los `tso/*.json`.
