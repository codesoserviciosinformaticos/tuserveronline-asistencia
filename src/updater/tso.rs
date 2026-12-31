//! Actualizaciones propias de TuServerOnline Asistencia (Windows).
//!
//! Cada programa tiene en la web un aviso firmado, `<programa>.json`:
//! `{"datos": "<JSON en texto>", "firma": "<Ed25519 en base64>"}`. La firma se hace en el equipo de
//! Codeso con una clave que no está en el servidor, así que quien controle la web no puede colar
//! otro programa. Solo se acepta una versión más nueva que la instalada.
use crate::{
    hbbs_http::create_http_client_with_url_strict, update_hash::verify_sha256_reader,
    update_metadata::VerifiedUpdateArtifact,
};
use hbb_common::{
    anyhow::anyhow,
    bail,
    base64::{engine::general_purpose::STANDARD, Engine as _},
    config::{self, Config},
    log,
    sodiumoxide::{
        self,
        crypto::sign::{verify_detached, PublicKey, Signature},
    },
    ResultType,
};
use serde_derive::Deserialize;
use std::{
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const BASE: &str = "https://tuserveronline.com/descargas/actualizacion/";
const CONTEXTO: &[u8] = b"TuServerOnline actualizacion v1\n";
const CLAVE: [u8; 32] = [
    235, 95, 238, 113, 8, 52, 179, 66, 118, 232, 41, 31, 206, 70, 20, 82, 67, 65, 45, 14, 203, 198,
    50, 19, 225, 214, 205, 90, 186, 113, 228, 199,
];
const AVISO_MAX: u64 = 64 * 1024;
const PROGRAMA_MAX: u64 = 300 * 1024 * 1024;
const OPCION_INTENTO: &str = "tso-actualizacion-intento";
const ESPERA_REINTENTO: Duration = Duration::from_secs(20 * 60 * 60);
/// Los pone y los lee el paquete que se descarga (libs/portable/src/main.rs).
const ENV_ORIGINAL: &str = "TSO_EJECUTABLE_ORIGINAL";
const ENV_ESPERAR: &str = "TSO_ESPERAR_PID";

#[derive(Deserialize)]
struct Aviso {
    datos: String,
    firma: String,
}

#[derive(Deserialize, Clone)]
struct Datos {
    programa: String,
    version: String,
    /// Las versiones anteriores a esta tienen que actualizarse para seguir usándose.
    #[serde(default)]
    minima: String,
    archivo: String,
    tamano: u64,
    sha256: String,
}

pub struct Novedad {
    pub url: String,
    pub version: String,
    pub obligatoria: bool,
}

fn programa() -> &'static str {
    if crate::get_app_name().ends_with("-Tecnico") {
        "tecnico"
    } else if config::is_disable_installation() {
        "cliente"
    } else {
        "instalable"
    }
}

/// El cliente puntual no se instala nunca, aunque en el equipo esté también el instalable.
pub fn es_portatil() -> bool {
    config::is_disable_installation() || !crate::platform::is_installed()
}

/// Año.mes.día, con un número de compilación opcional.
fn numeros(version: &str) -> Option<[u32; 4]> {
    let mut salida = [0; 4];
    let partes = version.split('.').collect::<Vec<_>>();
    if !(3..=4).contains(&partes.len()) {
        return None;
    }
    for (i, parte) in partes.iter().enumerate() {
        if parte.is_empty() || parte.len() > 5 || !parte.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        salida[i] = parte.parse().ok()?;
    }
    Some(salida)
}

fn anterior(una: &str, otra: &str) -> bool {
    matches!((numeros(una), numeros(otra)), (Some(a), Some(b)) if a < b)
}

fn verificar(aviso: &[u8], programa: &str, clave: &[u8; 32]) -> ResultType<Datos> {
    let aviso: Aviso = serde_json::from_slice(aviso)?;
    let firma = STANDARD.decode(&aviso.firma)?;
    let firma = Signature::from_bytes(&firma).map_err(|_| anyhow!("firma no válida"))?;
    sodiumoxide::init().map_err(|_| anyhow!("sodiumoxide"))?;
    let firmado = [CONTEXTO, aviso.datos.as_bytes()].concat();
    if !verify_detached(&firma, &firmado, &PublicKey(*clave)) {
        bail!("la firma del aviso de actualización no es correcta");
    }
    let datos: Datos = serde_json::from_str(&aviso.datos)?;
    if datos.programa != programa {
        bail!("el aviso de actualización es de otro programa");
    }
    if numeros(&datos.version).is_none()
        || !(datos.minima.is_empty() || numeros(&datos.minima).is_some())
        || archivo_de(&format!("{BASE}{}", datos.archivo)).is_none()
        || datos.tamano == 0
        || datos.tamano > PROGRAMA_MAX
    {
        bail!("el aviso de actualización no es válido");
    }
    Ok(datos)
}

fn consultar() -> ResultType<Option<Datos>> {
    let programa = programa();
    let url = format!("{BASE}{programa}.json");
    let respuesta = create_http_client_with_url_strict(&url)?
        .get(&url)
        .header("Cache-Control", "no-cache")
        .timeout(Duration::from_secs(30))
        .send()?;
    if !respuesta.status().is_success() {
        bail!("aviso de actualización: {}", respuesta.status());
    }
    let mut bytes = Vec::new();
    respuesta.take(AVISO_MAX).read_to_end(&mut bytes)?;
    let datos = verificar(&bytes, programa, &CLAVE)?;
    Ok(Some(datos).filter(|d| anterior(crate::common::tso_version(), &d.version)))
}

/// Consulta si hay versión nueva y la deja anotada en `SOFTWARE_UPDATE_URL`.
pub fn comprobar() -> ResultType<Option<Novedad>> {
    let resultado = consultar();
    let novedad = match &resultado {
        Ok(Some(d)) => Some(Novedad {
            url: format!("{BASE}{}", d.version),
            version: d.version.clone(),
            obligatoria: anterior(crate::common::tso_version(), &d.minima),
        }),
        _ => None,
    };
    *crate::common::SOFTWARE_UPDATE_URL.lock().unwrap() =
        novedad.as_ref().map(|n| n.url.clone()).unwrap_or_default();
    resultado.map(|_| novedad)
}

pub fn artefacto() -> ResultType<VerifiedUpdateArtifact> {
    let d = consultar()?.ok_or_else(|| anyhow!("ya tienes la última versión"))?;
    Ok(VerifiedUpdateArtifact {
        url: format!("{BASE}{}", d.archivo),
        version: d.version,
        size: d.tamano,
        sha256: d.sha256,
    })
}

pub fn archivo_de(url: &str) -> Option<PathBuf> {
    let nombre = url.strip_prefix(BASE)?;
    let valido = nombre.starts_with("TuServerOnline-")
        && nombre.ends_with(".exe")
        && nombre
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    valido.then(|| std::env::temp_dir().join(nombre))
}

fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// Si instalar una versión no sirvió, el servicio arranca con la de antes y volvería a intentarlo
/// cada minuto, cerrando el programa una y otra vez: se deja casi un día entre intentos.
pub fn intento_reciente(version: &str) -> bool {
    let guardado = Config::get_option(OPCION_INTENTO);
    let Some((v, cuando)) = guardado.split_once('|') else {
        return false;
    };
    v == version
        && ahora().saturating_sub(cuando.parse().unwrap_or_default()) < ESPERA_REINTENTO.as_secs()
}

pub fn anotar_intento(version: &str) {
    Config::set_option(OPCION_INTENTO.to_owned(), format!("{version}|{}", ahora()));
}

/// Versión sin instalar: deja el programa nuevo en el sitio del que se abrió, lo abre y cierra este.
/// Un antivirus puede retener la apertura un buen rato; mientras tanto no se admite otra.
pub fn reabrir(descargado: &Path, tamano: u64, sha256: &str) -> ResultType<()> {
    static EN_MARCHA: AtomicBool = AtomicBool::new(false);
    if EN_MARCHA.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let hecho = reabrir_(descargado, tamano, sha256);
    if hecho.is_err() {
        EN_MARCHA.store(false, Ordering::SeqCst);
    }
    hecho
}

fn reabrir_(descargado: &Path, tamano: u64, sha256: &str) -> ResultType<()> {
    if !super::has_no_active_conns() {
        bail!("hay una conexión abierta");
    }
    // Se comprueba en memoria lo mismo que se va a escribir.
    let bytes = std::fs::read(descargado)?;
    if bytes.len() as u64 != tamano || verify_sha256_reader(&mut Cursor::new(&bytes), sha256).is_err()
    {
        bail!("el programa descargado no coincide con el publicado");
    }
    let original = std::env::var_os(ENV_ORIGINAL)
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    let nuevo = match original.as_deref().map(|p| sustituir(p, &bytes)) {
        Some(Ok(())) => original.unwrap_or_default(),
        otro => {
            if let Some(Err(e)) = otro {
                log::warn!("No se ha podido sustituir el programa original: {}", e);
            }
            std::fs::write(descargado, &bytes)?;
            descargado.to_owned()
        }
    };
    // Antes de abrir: el programa nuevo cierra este si tarda en irse.
    if nuevo != descargado {
        super::remove_update_file(descargado);
    }
    std::process::Command::new(&nuevo)
        .env(ENV_ESPERAR, std::process::id().to_string())
        .spawn()?;
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        std::process::exit(0);
    });
    Ok(())
}

/// Un programa en uso no se puede sobrescribir, pero sí cambiar de nombre. El apartado lo borra el
/// paquete nuevo al abrirse (libs/portable/src/main.rs).
fn sustituir(original: &Path, bytes: &[u8]) -> ResultType<()> {
    let provisional = original.with_extension("nuevo");
    let apartado = original.with_extension("anterior");
    std::fs::remove_file(&apartado).ok();
    let hecho = std::fs::write(&provisional, bytes).and_then(|_| {
        std::fs::rename(&provisional, original).or_else(|_| {
            std::fs::rename(original, &apartado)?;
            std::fs::rename(&provisional, original).map_err(|e| {
                std::fs::rename(&apartado, original).ok();
                e
            })
        })
    });
    if hecho.is_err() {
        std::fs::remove_file(&provisional).ok();
    }
    Ok(hecho?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_fechas_como_numeros() {
        assert!(anterior("2026.12.31", "2027.1.5"));
        assert!(anterior("2027.1.5", "2027.1.5.1"));
        assert!(anterior("2027.1.9", "2027.1.10"));
        assert!(!anterior("2027.1.5", "2027.1.5"));
        assert!(!anterior("2027.1.5", "2026.12.31"));
        assert!(!anterior("2027.1.5", ""));
        assert!(!anterior("2027.1.5", "2027.1.x"));
    }

    #[test]
    fn sustituye_aunque_este_en_uso() {
        let carpeta = std::env::temp_dir().join(format!("tso-prueba-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let exe = carpeta.join("programa.exe");
        std::fs::copy("C:\\Windows\\System32\\PING.EXE", &exe).unwrap();
        let mut en_uso = std::process::Command::new(&exe)
            .args(["-n", "30", "127.0.0.1"])
            .spawn()
            .unwrap();
        let hecho = sustituir(&exe, b"nuevo");
        en_uso.kill().ok();
        en_uso.wait().ok();
        assert!(hecho.is_ok());
        assert_eq!(std::fs::read(&exe).unwrap(), b"nuevo");
        std::fs::remove_dir_all(&carpeta).ok();
    }

    #[test]
    fn solo_admite_archivos_propios() {
        assert!(archivo_de(&format!("{BASE}TuServerOnline-Tecnico-2027.1.5.exe")).is_some());
        assert!(archivo_de(&format!("{BASE}../TuServerOnline-Tecnico.exe")).is_none());
        assert!(archivo_de(&format!("{BASE}otro.exe")).is_none());
        assert!(archivo_de("https://example.com/TuServerOnline-Tecnico.exe").is_none());
    }

    #[test]
    fn exige_la_firma_y_el_programa() {
        use sodiumoxide::crypto::sign::{gen_keypair, sign_detached};
        sodiumoxide::init().unwrap();
        let (publica, secreta) = gen_keypair();
        let datos = r#"{"programa":"tecnico","version":"2027.1.5","minima":"","archivo":"TuServerOnline-Tecnico-2027.1.5.exe","tamano":1,"sha256":""}"#;
        let firma = sign_detached(&[CONTEXTO, datos.as_bytes()].concat(), &secreta);
        let aviso = |datos: &str| {
            serde_json::json!({"datos": datos, "firma": STANDARD.encode(firma.to_bytes())})
                .to_string()
                .into_bytes()
        };
        let bueno = aviso(datos);
        assert_eq!(verificar(&bueno, "tecnico", &publica.0).unwrap().version, "2027.1.5");
        assert!(verificar(&bueno, "cliente", &publica.0).is_err());
        assert!(verificar(&bueno, "tecnico", &CLAVE).is_err());
        let cambiado = aviso(&datos.replace("2027.1.5", "2027.1.6"));
        assert!(verificar(&cambiado, "tecnico", &publica.0).is_err());
    }
}
