//! Promedio ponderado por créditos y orden de ciclos.

mod comun;

use comun::cerca;
use nojalo_core::*;

fn con_nota(id: &str, ciclo: &str, creditos: f64, nota: f64) -> Curso {
    let mut c = Curso::nuevo(id, id, ciclo);
    c.creditos = creditos;
    c.raiz = Nodo::grupo(ID_RAIZ, "Nota final", Peso::Auto, vec![Nodo::nota(1, "única", Peso::Auto, Some(nota))]);
    c.siguiente_id = 2;
    c
}

#[test]
fn ponderado_clasico_por_creditos() {
    // (14·4 + 11·3 + 17·2) / (4 + 3 + 2) = 123 / 9
    let v = [con_nota("a", "c", 4.0, 14.0), con_nota("b", "c", 3.0, 11.0), con_nota("d", "c", 2.0, 17.0)];
    let r = resumen_ciclo(&v);
    assert!(cerca(r.puntos, 123.0));
    assert!(cerca(r.creditos, 9.0));
    assert!(cerca(r.ponderado.unwrap(), 123.0 / 9.0));
    assert!(cerca(r.creditos_aprobados, 9.0));
    assert_eq!(ponderado(&v), r.ponderado);
}

#[test]
fn ponderado_ignora_cursos_sin_nota_y_sin_creditos() {
    let mut sin_nota = Curso::nuevo("s", "s", "c");
    sin_nota.creditos = 5.0;
    sin_nota.agregar(ID_RAIZ, false);
    let v = [con_nota("a", "c", 3.0, 16.0), sin_nota, con_nota("z", "c", 0.0, 2.0)];
    let r = resumen_ciclo(&v);
    assert_eq!(r.cursos.len(), 3);
    assert!(cerca(r.creditos_con_nota, 3.0));
    assert!(cerca(r.ponderado.unwrap(), 16.0));
    // Proyección: el curso sin notas va de 0 a 20.
    assert!(cerca(r.ponderado_minimo.unwrap(), 16.0 * 3.0 / 8.0));
    assert!(cerca(r.ponderado_maximo.unwrap(), (16.0 * 3.0 + 20.0 * 5.0) / 8.0));
    assert_eq!(resumen_ciclo(&[] as &[Curso]).ponderado, None);
}

#[test]
fn ciclos_ordenados_del_mas_reciente() {
    let v = [
        con_nota("a", "2025-2", 1.0, 1.0),
        con_nota("b", "", 1.0, 1.0),
        con_nota("c", "2026-1", 1.0, 1.0),
        con_nota("d", "2025-2", 1.0, 1.0),
    ];
    assert_eq!(ciclos(&v), ["2026-1", "2025-2", ""]);
    assert_eq!(cursos_del_ciclo(&v, "2025-2").count(), 2);
}

#[test]
fn sugiere_el_ciclo_siguiente() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(ciclo_siguiente(&s(&["2026-1"]), "x"), "2026-2");
    assert_eq!(ciclo_siguiente(&s(&["2025-1", "2026-2"]), "x"), "2027-1");
    assert_eq!(ciclo_siguiente(&s(&[]), "2026-2"), "2026-2");
    assert_eq!(ciclo_siguiente(&s(&["Verano"]), "2026-2"), "2026-2");
    assert_eq!(ciclo_siguiente(&s(&["Verano", "2026-2"]), "2026-2"), "2027-1");
    assert_eq!(ciclo_siguiente(&s(&["Verano"]), "Verano"), "Verano (2)");
}

// ───────── redondeo de la nota oficial ─────────

#[test]
fn redondeo_sube_desde_punto_cinco() {
    assert_eq!(redondear_nota(19.5), 20.0);
    assert_eq!(redondear_nota(10.5), 11.0);
    assert_eq!(redondear_nota(10.49), 10.0);
    assert_eq!(redondear_nota(0.0), 0.0);
    // Un promedio que en coma flotante queda apenas bajo .5 también sube.
    assert_eq!(redondear_nota(0.1 * 195.0), 20.0);
    assert_eq!(redondear_nota(19.5 - 1e-12), 20.0);
}

#[test]
fn ponderado_usa_la_nota_redondeada() {
    // 19.5 → 20 y 12.4 → 12: (20·3 + 12·2) / 5 = 16.8
    let v = [con_nota("a", "c", 3.0, 19.5), con_nota("b", "c", 2.0, 12.4)];
    let r = resumen_ciclo(&v);
    assert_eq!(r.cursos[0].nota, Some(20.0));
    assert_eq!(r.cursos[0].nota_exacta, Some(19.5));
    assert!(r.cursos[0].redondeada);
    assert!(cerca(r.puntos, 84.0));
    assert!(cerca(r.ponderado.unwrap(), 16.8));
}

#[test]
fn curso_sin_redondeo_entra_con_su_nota_exacta() {
    let mut a = con_nota("a", "c", 3.0, 19.5);
    a.redondear = false;
    let r = resumen_ciclo(&[a, con_nota("b", "c", 2.0, 12.4)]);
    assert_eq!(r.cursos[0].nota, Some(19.5));
    assert!(cerca(r.ponderado.unwrap(), (19.5 * 3.0 + 12.0 * 2.0) / 5.0));
}

#[test]
fn proyeccion_tambien_se_redondea() {
    // Un curso a medias: la mitad rendida con 15 → rango 7.5 – 17.5 → 8 – 18.
    let mut c = Curso::nuevo("a", "a", "c");
    c.creditos = 2.0;
    c.raiz = Nodo::grupo(
        ID_RAIZ,
        "Nota final",
        Peso::Auto,
        vec![Nodo::nota(1, "x", Peso::Auto, Some(15.0)), Nodo::nota(2, "y", Peso::Auto, None)],
    );
    c.siguiente_id = 3;
    let r = resumen_ciclo(&[c]);
    assert_eq!((r.cursos[0].minimo, r.cursos[0].maximo), (8.0, 18.0));
    assert!(cerca(r.ponderado_minimo.unwrap(), 8.0));
    assert!(cerca(r.ponderado_maximo.unwrap(), 18.0));
}

#[test]
fn cursos_guardados_sin_el_campo_se_redondean() {
    let mut json: serde_json::Value = serde_json::to_value(Curso::nuevo("a", "a", "c")).unwrap();
    json.as_object_mut().unwrap().remove("redondear");
    let c: Curso = serde_json::from_value(json).unwrap();
    assert!(c.redondear);
}
