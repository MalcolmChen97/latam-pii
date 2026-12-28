//! Pruebas de los documentos de Venezuela. Todos los números son inventados.

use latam_pii::{checksum, Country, Detector, IdKind};

fn fixtures(name: &str) -> Vec<(String, bool)> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .expect("falta el archivo de casos; corre scripts/gen_fixtures.py")
        .lines()
        .map(|l| {
            let (n, v) = l.split_once(',').unwrap();
            (n.to_string(), v == "1")
        })
        .collect()
}

fn kinds(text: &str) -> Vec<(IdKind, String)> {
    Detector::builder()
        .countries([Country::VE])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn rif_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("ve_rif.csv") {
        assert_eq!(checksum::ve_rif(&n), expected, "RIF {n}");
    }
}

#[test]
fn rif_con_y_sin_guiones() {
    for (t, rif) in [
        ("Empresa J-12345678-4 registrada", "J-12345678-4"),
        ("rif: V123456781", "V123456781"),
        ("RIF E-87654321-7", "E-87654321-7"),
    ] {
        assert_eq!(kinds(t), vec![(IdKind::VeRif, rif.into())], "{t}");
    }
}

#[test]
fn rif_con_digito_incorrecto_no_se_detecta() {
    assert!(kinds("Empresa J-12345678-5").is_empty());
}

#[test]
fn cedula_con_formato_o_contexto() {
    assert_eq!(
        kinds("V-12.345.678"),
        vec![(IdKind::VeCi, "V-12.345.678".into())]
    );
    assert_eq!(
        kinds("C.I. V12345678"),
        vec![(IdKind::VeCi, "V12345678".into())]
    );
    assert_eq!(
        kinds("cédula E-8765432"),
        vec![(IdKind::VeCi, "E-8765432".into())]
    );
}

#[test]
fn cedula_sin_formato_ni_contexto_no_se_detecta() {
    assert!(kinds("modelo V12345678").is_empty());
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Proveedor J-12345678-4, representante C.I. V-12.345.678.";
    let r = Detector::builder()
        .countries([Country::VE])
        .build()
        .redact(original);
    assert_eq!(
        r.text,
        "Proveedor [VE_RIF_1], representante C.I. [VE_CI_1]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}
