//! Pruebas de los documentos de Ecuador. Todos los números son inventados.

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
        .countries([Country::EC])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn cedula_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("ec_ci.csv") {
        assert_eq!(checksum::ec_ci(&n), expected, "CI {n}");
    }
}

#[test]
fn ruc_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("ec_ruc.csv") {
        assert_eq!(checksum::ec_ruc(&n), expected, "RUC {n}");
    }
}

#[test]
fn cedula_con_contexto_o_con_guion() {
    assert_eq!(
        kinds("Cédula 1712345675"),
        vec![(IdKind::EcCi, "1712345675".into())]
    );
    assert_eq!(
        kinds("C.I. 0923456784"),
        vec![(IdKind::EcCi, "0923456784".into())]
    );
    assert_eq!(
        kinds("cliente 171234567-5"),
        vec![(IdKind::EcCi, "171234567-5".into())]
    );
}

#[test]
fn cedula_sin_contexto_no_se_detecta() {
    assert!(kinds("pedido 1712345675").is_empty());
}

#[test]
fn celular_no_es_cedula() {
    // Los celulares empiezan con 09 y un tercer dígito mayor que 6.
    assert!(kinds("cédula o celular 0991234567").is_empty());
}

#[test]
fn ruc_natural_juridico_y_publico() {
    for ruc in ["1712345675001", "1791234561001", "1760001200001"] {
        assert!(checksum::ec_ruc(ruc), "{ruc}");
        assert_eq!(
            kinds(&format!("RUC {ruc}")),
            vec![(IdKind::EcRuc, ruc.into())]
        );
    }
}

#[test]
fn ruc_con_establecimiento_000_no_es_valido() {
    assert!(!checksum::ec_ruc("1712345675000"));
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Factura a RUC 1791234561001 para la cédula 1712345675.";
    let r = Detector::builder()
        .countries([Country::EC])
        .build()
        .redact(original);
    assert_eq!(r.text, "Factura a RUC [EC_RUC_1] para la cédula [EC_CI_1].");
    assert_eq!(r.vault.restore(&r.text), original);
}
