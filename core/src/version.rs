//! Comparación de versiones de la app (`0.4.0`, `v0.5.1`) para avisar de
//! actualizaciones publicadas en GitHub Releases.

/// `"v1.2.3"` → `[1, 2, 3]`. Ignora un sufijo como `-beta` y completa con ceros.
pub fn leer_version(texto: &str) -> Option<[u64; 3]> {
    let t = texto.trim().trim_start_matches(['v', 'V']);
    let t = t.split(['-', '+']).next()?;
    let mut v = [0; 3];
    let mut partes = t.split('.');
    for (i, slot) in v.iter_mut().enumerate() {
        match partes.next() {
            Some(p) => *slot = p.parse().ok()?,
            None if i > 0 => break,
            None => return None,
        }
    }
    partes.next().is_none().then_some(v)
}

/// Si `publicada` es más nueva que `instalada`. Si alguna no se entiende, `false`.
pub fn es_mas_nueva(publicada: &str, instalada: &str) -> bool {
    match (leer_version(publicada), leer_version(instalada)) {
        (Some(p), Some(i)) => p > i,
        _ => false,
    }
}
