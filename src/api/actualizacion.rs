//! Aviso de nuevas versiones: compara la versión instalada con la última
//! publicada en GitHub Releases. Solo en escritorio; la web siempre está al día.

use nojalo_core::es_mas_nueva;
use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use super::{en_tauri, error, navegador, tauri};

const ULTIMA: &str = "https://api.github.com/repos/JosephAnderson234/nojalo/releases/latest";
/// Versión que el usuario pidió no volver a recordar.
const CLAVE_OMITIDA: &str = "nojalo.version_omitida";

/// Versión publicada más nueva que la instalada.
#[derive(Clone, Debug, PartialEq)]
pub struct Actualizacion {
    pub instalada: String,
    /// Tag publicado, por ejemplo `v0.5.0`.
    pub version: String,
    /// Página de la versión en GitHub (instaladores y notas).
    pub url: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
}

async fn ultima_publicada() -> Result<Release, String> {
    let ventana = web_sys::window().ok_or("sin ventana")?;
    let respuesta: web_sys::Response = JsFuture::from(ventana.fetch_with_str(ULTIMA))
        .await
        .map_err(error)?
        .dyn_into()
        .map_err(error)?;
    if !respuesta.ok() {
        return Err(format!("GitHub respondió {}", respuesta.status()));
    }
    let json = JsFuture::from(respuesta.json().map_err(error)?).await.map_err(error)?;
    serde_wasm_bindgen::from_value(json).map_err(|e| e.to_string())
}

/// `Some` si hay una versión más nueva que el usuario no omitió. Cualquier
/// fallo (sin internet, límite de la API) se trata como «no hay novedades».
pub async fn buscar() -> Option<Actualizacion> {
    if !en_tauri() {
        return None;
    }
    let instalada = tauri::version_app().await.ok()?;
    let r = ultima_publicada().await.ok()?;
    let omitida = navegador::leer(CLAVE_OMITIDA);
    (es_mas_nueva(&r.tag_name, &instalada) && omitida.as_deref() != Some(r.tag_name.as_str()))
        .then_some(Actualizacion { instalada, version: r.tag_name, url: r.html_url })
}

/// No volver a avisar de esta versión (sí de las siguientes).
pub fn omitir(version: &str) {
    navegador::escribir_texto(CLAVE_OMITIDA, version);
}

/// Abre la página de descarga en el navegador del sistema.
pub async fn descargar(a: &Actualizacion) -> Result<(), String> {
    tauri::abrir_descarga(&a.url).await
}
