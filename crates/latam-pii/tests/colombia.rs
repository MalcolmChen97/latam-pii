//! Pruebas de los documentos de Colombia. Todos los números son inventados.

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
        .countries([Country::CO])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn nit_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("co_nit.csv") {
        assert_eq!(checksum::co_nit(&n), expected, "NIT {n}");
    }
}

#[test]
fn nit_con_guion_se_detecta_sin_contexto() {
    assert_eq!(
        kinds("Proveedor 900.123.456-8 al día"),
        vec![(IdKind::CoNit, "900.123.456-8".into())]
    );
    assert_eq!(
        kinds("Proveedor 900123456-8"),
        vec![(IdKind::CoNit, "900123456-8".into())]
    );
}

#[test]
fn nit_sin_guion_necesita_contexto() {
    assert!(kinds("Pedido 9001234568").is_empty());
    assert_eq!(
        kinds("NIT 9001234568"),
        vec![(IdKind::CoNit, "9001234568".into())]
    );
}

#[test]
fn nit_con_digito_incorrecto_no_se_detecta() {
    assert!(kinds("Proveedor 900.123.456-7").is_empty());
}

#[test]
fn cedula_con_contexto() {
    for t in [
        "Cédula de ciudadanía 1.023.456.789",
        "identificado con C.C. 80123456",
        "cedula 52.345.678",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::CoCc, "{t}");
    }
}

#[test]
fn cedula_sin_contexto_no_se_detecta() {
    assert!(kinds("Factura 1.023.456.789").is_empty());
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Contrato entre 900.123.456-8 y la persona con cédula 80123456.";
    let r = Detector::new().redact(original);
    assert_eq!(
        r.text,
        "Contrato entre [CO_NIT_1] y la persona con cédula [CO_CC_1]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}
