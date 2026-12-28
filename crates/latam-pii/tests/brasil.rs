//! Pruebas de los documentos de Brasil. Todos los números son inventados.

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
        .countries([Country::BR])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

// ---------- CPF ----------

#[test]
fn cpf_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("br_cpf.csv") {
        assert_eq!(checksum::br_cpf(&n), expected, "CPF {n}");
    }
}

#[test]
fn cpf_con_y_sin_formato() {
    for t in [
        "CPF 123.456.789-09",
        "cpf: 12345678909",
        "o número 123.456.789-09 é meu",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::BrCpf);
    }
}

#[test]
fn cpf_con_digitos_incorrectos_solo_con_su_palabra_clave() {
    let f = Detector::new().detect("CPF 123.456.789-00");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(!f[0].checksum_valid);
    assert!(kinds("código 123.456.789-00").is_empty());
    // La palabra clave tiene que ir antes del número.
    assert!(kinds("123.456.789-00 y el CPF").is_empty());
}

#[test]
fn cpf_con_todos_los_digitos_iguales_no_es_valido() {
    // 111.111.111-11 pasa la cuenta, pero la Receita no lo emite.
    assert!(!checksum::br_cpf("11111111111"));
    assert!(!latam_pii::is_valid(IdKind::BrCpf, "111.111.111-11"));
    assert!(kinds("111.111.111-11").is_empty());
}

// ---------- CNPJ ----------

#[test]
fn cnpj_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("br_cnpj.csv") {
        assert_eq!(checksum::br_cnpj(&n), expected, "CNPJ {n}");
    }
}

#[test]
fn cnpj_numerico() {
    assert_eq!(
        kinds("CNPJ 12.345.678/0001-95"),
        vec![(IdKind::BrCnpj, "12.345.678/0001-95".into())]
    );
    assert_eq!(
        kinds("fornecedor 12345678000195"),
        vec![(IdKind::BrCnpj, "12345678000195".into())]
    );
}

#[test]
fn cnpj_alfanumerico_ejemplo_de_la_receita() {
    // Ejemplo publicado por la Receita Federal en sus preguntas frecuentes.
    assert!(checksum::br_cnpj("12ABC34501DE35"));
    assert_eq!(
        kinds("Empresa nova, CNPJ 12.ABC.345/01DE-35."),
        vec![(IdKind::BrCnpj, "12.ABC.345/01DE-35".into())]
    );
}

#[test]
fn cnpj_alfanumerico_sin_formato_necesita_contexto() {
    assert!(kinds("token ABCDEFGH000195 enviado").is_empty());
    assert_eq!(kinds("CNPJ ABCDEFGH000195").len(), 1);
}

#[test]
fn cnpj_con_digitos_incorrectos_solo_con_su_palabra_clave() {
    let f = Detector::new().detect("CNPJ 12.345.678/0001-96");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(!f[0].checksum_valid);
    assert!(kinds("lote 12.345.678/0001-96").is_empty());
}

// ---------- Ocultar y restaurar ----------

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Cliente CPF 123.456.789-09, empresa CNPJ 12.345.678/0001-95.";
    let r = Detector::new().redact(original);
    assert_eq!(r.text, "Cliente CPF [BR_CPF_1], empresa CNPJ [BR_CNPJ_1].");
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn mismo_cpf_con_y_sin_formato_recibe_el_mismo_marcador() {
    let r = Detector::new().redact("CPF 123.456.789-09 o 12345678909");
    assert_eq!(r.text, "CPF [BR_CPF_1] o [BR_CPF_1]");
}
