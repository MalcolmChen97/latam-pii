//! Pruebas de los documentos de Chile. Todos los números son inventados.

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
        .countries([Country::CL])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn rut_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("cl_rut.csv") {
        assert_eq!(checksum::cl_rut(&n), expected, "RUT {n}");
    }
}

#[test]
fn rut_con_formato_se_detecta_sin_contexto() {
    for t in [
        "Cliente 12.345.678-5",
        "Cliente 12345678-5",
        "Cliente 7.654.321-6",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::ClRut, "{t}");
    }
}

#[test]
fn rut_con_k() {
    for t in ["RUT 10.000.013-K", "rut: 10000013-k", "RUN 10000013K"] {
        assert_eq!(kinds(t).len(), 1, "{t}");
    }
}

#[test]
fn rut_sin_guion_necesita_contexto() {
    assert!(kinds("Pedido 123456785").is_empty());
    assert_eq!(
        kinds("RUT 123456785"),
        vec![(IdKind::ClRut, "123456785".into())]
    );
}

#[test]
fn rut_con_digito_incorrecto_no_se_detecta() {
    assert!(kinds("Cliente 12.345.678-9").is_empty());
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Boleta para RUT 12.345.678-5 y RUN 7654321-6.";
    let r = Detector::builder()
        .countries([Country::CL])
        .build()
        .redact(original);
    assert_eq!(r.text, "Boleta para RUT [CL_RUT_1] y RUN [CL_RUT_2].");
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn todos_los_paises_juntos() {
    let original = "Perú DNI 12345678; Brasil CPF 123.456.789-09; México CURP PEGJ800101HDFRRN03; Colombia NIT 900.123.456-8; Argentina CUIT 27-12345678-0; Chile RUT 12.345.678-5.";
    let r = Detector::new().redact(original);
    assert_eq!(
        r.text,
        "Perú DNI [PE_DNI_1]; Brasil CPF [BR_CPF_1]; México CURP [MX_CURP_1]; Colombia NIT [CO_NIT_1]; Argentina CUIT [AR_CUIT_1]; Chile RUT [CL_RUT_1]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn rut_que_empieza_con_cero_no_se_detecta() {
    // 00098765-4 pasaría el dígito verificador, pero un RUT no empieza con cero.
    assert!(Detector::new().detect("RUT 000987654").is_empty());
}

#[test]
fn run_con_mayuscula_inicial_en_un_formulario() {
    let f = Detector::new().detect("Run: 123456785");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].kind, IdKind::ClRut);
}
