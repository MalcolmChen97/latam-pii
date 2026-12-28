//! Pruebas de los documentos de México. Todos los números son inventados.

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

fn detect(text: &str) -> Vec<latam_pii::Finding> {
    Detector::builder()
        .countries([Country::MX])
        .build()
        .detect(text)
}

fn kinds(text: &str) -> Vec<(IdKind, String)> {
    detect(text).into_iter().map(|f| (f.kind, f.text)).collect()
}

// ---------- CURP ----------

#[test]
fn curp_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("mx_curp.csv") {
        assert_eq!(checksum::mx_curp_check(&n), expected, "CURP {n}");
    }
}

#[test]
fn curp_valida_se_detecta_sin_contexto() {
    assert_eq!(
        kinds("Registro de PEGJ800101HDFRRN03 en el sistema"),
        vec![(IdKind::MxCurp, "PEGJ800101HDFRRN03".into())]
    );
}

#[test]
fn curp_en_minusculas_tambien() {
    assert_eq!(kinds("curp: pegj800101hdfrrn03").len(), 1);
}

#[test]
fn curp_con_digito_incorrecto_solo_con_su_palabra_clave() {
    let f = Detector::new().detect("CURP PEGJ800101HDFRRN04");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(!f[0].checksum_valid);
    assert!(kinds("clave PEGJ800101HDFRRN04").is_empty());
}

#[test]
fn curp_con_fecha_o_estado_invalidos_no_se_detecta() {
    // 31 de febrero, y entidad «XX» que no existe.
    assert!(kinds("PEGJ800231HDFRRN00").is_empty());
    assert!(kinds("PEGJ800101HXXRRN00").is_empty());
}

// ---------- RFC ----------

#[test]
fn rfc_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("mx_rfc.csv") {
        assert_eq!(checksum::mx_rfc_check(&n), expected, "RFC {n}");
    }
}

#[test]
fn rfc_de_persona_y_de_empresa() {
    let f = detect("RFC persona PEGJ800101AB6, empresa ABC990101K29.");
    assert_eq!(f.len(), 2);
    assert!(f
        .iter()
        .all(|x| x.kind == IdKind::MxRfc && x.checksum_valid));
}

#[test]
fn rfc_con_verificador_incorrecto_se_oculta_con_menos_confianza() {
    // El SAT tiene RFC antiguos con verificador que no cuadra: se ocultan igual.
    let f = detect("RFC PEGJ800101AB7");
    assert_eq!(f.len(), 1);
    assert!(!f[0].checksum_valid);
    assert!(f[0].confidence < 0.8);
}

#[test]
fn rfc_con_verificador_incorrecto_y_sin_contexto_no_se_detecta() {
    // Un código de lote con forma de RFC y verificador que no cuadra.
    assert!(kinds("Lote ABCD800101XY9 enviado").is_empty());
    assert!(kinds("PEGJ800101AB7").is_empty());
    // Con verificador correcto sí se detecta aunque no haya contexto.
    assert_eq!(
        kinds("PEGJ800101AB6"),
        vec![(IdKind::MxRfc, "PEGJ800101AB6".to_string())]
    );
}

#[test]
fn rfc_con_fecha_invalida_no_se_detecta() {
    assert!(kinds("PEGJ801301AB6").is_empty());
}

#[test]
fn rfc_dentro_de_la_curp_no_se_detecta_aparte() {
    assert_eq!(
        kinds("PEGJ800101HDFRRN03"),
        vec![(IdKind::MxCurp, "PEGJ800101HDFRRN03".into())]
    );
}

// ---------- Ocultar y restaurar ----------

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Trabajador con CURP PEGJ800101HDFRRN03 y RFC PEGJ800101AB6.";
    let r = Detector::new().redact(original);
    assert_eq!(r.text, "Trabajador con CURP [MX_CURP_1] y RFC [MX_RFC_1].");
    assert_eq!(r.vault.restore(&r.text), original);
}
