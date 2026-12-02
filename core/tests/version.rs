//! Comparación de versiones para el aviso de actualización.

use nojalo_core::*;

#[test]
fn lee_versiones() {
    assert_eq!(leer_version("v0.4.0"), Some([0, 4, 0]));
    assert_eq!(leer_version("1.2"), Some([1, 2, 0]));
    assert_eq!(leer_version(" V2.0.1-beta "), Some([2, 0, 1]));
    assert_eq!(leer_version("nojalo"), None);
    assert_eq!(leer_version("1.2.3.4"), None);
    assert_eq!(leer_version(""), None);
}

#[test]
fn compara_versiones() {
    assert!(es_mas_nueva("v0.5.0", "0.4.0"));
    assert!(es_mas_nueva("v0.10.0", "0.9.9"));
    assert!(es_mas_nueva("v1.0.0", "0.99.0"));
    assert!(!es_mas_nueva("v0.4.0", "0.4.0"));
    assert!(!es_mas_nueva("v0.3.9", "0.4.0"));
    assert!(!es_mas_nueva("latest", "0.4.0"));
}
