//! Pruebas de los documentos de Argentina. Todos los números son inventados.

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
        .countries([Country::AR])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn cuit_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("ar_cuit.csv") {
        assert_eq!(checksum::ar_cuit(&n), expected, "CUIT {n}");
    }
}

#[test]
fn cuit_con_y_sin_guiones() {
    for t in [
        "CUIT 27-12345678-0",
        "cuil: 27123456780",
        "factura a 27-12345678-0",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::ArCuit, "{t}");
    }
}

#[test]
fn cuit_con_digito_incorrecto_solo_con_su_palabra_clave() {
    // Un error al tipear el verificador: se oculta si «CUIT» va antes.
    let f = Detector::new().detect("CUIT 27-12345678-1");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].kind, IdKind::ArCuit);
    assert!(!f[0].checksum_valid);
    assert!(kinds("pedido 27-12345678-1").is_empty());
    assert!(kinds("documento 27-12345678-1").is_empty());
}

#[test]
fn dni_con_contexto() {
    for t in ["DNI 12.345.678", "D.N.I. 12345678", "dni nro 1234567"] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::ArDni, "{t}");
    }
}

#[test]
fn dni_sin_contexto_no_se_detecta() {
    assert!(kinds("Expediente 12.345.678").is_empty());
}

#[test]
fn el_contexto_decide_entre_ruc_peruano_y_cuit_argentino() {
    // 20123456786 es válido como RUC de Perú y como CUIT de Argentina.
    let d = Detector::builder()
        .countries([Country::PE, Country::AR])
        .build();
    assert_eq!(d.detect("RUC 20123456786")[0].kind, IdKind::PeRuc);
    assert_eq!(d.detect("CUIT 20123456786")[0].kind, IdKind::ArCuit);
    // Sin contexto gana el país que va primero en la lista.
    assert_eq!(d.detect("número 20123456786")[0].kind, IdKind::PeRuc);
    let d = Detector::builder()
        .countries([Country::AR, Country::PE])
        .build();
    assert_eq!(d.detect("número 20123456786")[0].kind, IdKind::ArCuit);
}

#[test]
fn ruc_peruano_con_guiones_y_su_palabra_clave_sale_como_ruc() {
    let d = Detector::new();
    let f = d.detect("RUC: 20-12345678-6");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].kind, IdKind::PeRuc);
    assert_eq!(f[0].text, "20-12345678-6");
    // Con «CUIT» cerca, el mismo número sale como CUIT.
    assert_eq!(d.detect("CUIT: 20-12345678-6")[0].kind, IdKind::ArCuit);
    // Solo con Perú activo, con guiones y sin contexto, también se oculta.
    let pe = Detector::builder().countries([Country::PE]).build();
    assert_eq!(pe.detect("número 20-12345678-6")[0].kind, IdKind::PeRuc);
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Empleada CUIL 27-12345678-0, DNI 12.345.678.";
    let r = Detector::builder()
        .countries([Country::AR])
        .build()
        .redact(original);
    assert_eq!(r.text, "Empleada CUIL [AR_CUIT_1], DNI [AR_DNI_1].");
    assert_eq!(r.vault.restore(&r.text), original);
}
