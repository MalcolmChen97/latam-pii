//! Pruebas de los documentos de Perú. Todos los números son inventados.

use latam_pii::{checksum, Country, Detector, IdKind, Style};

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
    Detector::new()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

// ---------- RUC ----------

#[test]
fn ruc_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("pe_ruc.csv") {
        assert_eq!(checksum::pe_ruc(&n), expected, "RUC {n}");
    }
}

#[test]
fn ruc_valido_se_detecta_sin_contexto() {
    assert_eq!(
        kinds("Facturar a 20123456786 por favor"),
        vec![(IdKind::PeRuc, "20123456786".into())]
    );
}

#[test]
fn ruc_de_persona_natural_y_otros_prefijos() {
    // 10 + DNI + dígito, y los prefijos 15 y 17.
    for ruc in ["10123456781", "15123456782", "17123456785"] {
        assert!(checksum::pe_ruc(ruc), "{ruc} debería ser válido");
        assert_eq!(
            kinds(&format!("RUC: {ruc}")),
            vec![(IdKind::PeRuc, ruc.into())]
        );
    }
}

#[test]
fn ruc_con_digito_incorrecto_no_se_detecta() {
    assert!(kinds("Facturar a 20123456787 por favor").is_empty());
}

#[test]
fn ruc_con_prefijo_invalido_no_se_detecta() {
    // Dígito correcto para el algoritmo, pero el prefijo 30 no existe en Perú.
    assert!(!checksum::pe_ruc("30123456785"));
    assert!(kinds("código 30123456785").is_empty());
}

#[test]
fn ruc_pegado_a_otros_digitos_no_se_detecta() {
    assert!(kinds("serie 120123456786").is_empty());
    assert!(kinds("serie 201234567861").is_empty());
}

#[test]
fn ruc_contiene_dni_y_gana_el_ruc() {
    // El RUC 10 incluye el DNI 12345678; debe ocultarse el RUC entero.
    let found = kinds("DNI y RUC 10123456781");
    assert_eq!(found, vec![(IdKind::PeRuc, "10123456781".into())]);
}

// ---------- DNI ----------

#[test]
fn dni_digito_verificador_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("pe_dni.csv") {
        let (num, letter) = checksum::pe_dni_check_chars(&n[..8]).unwrap();
        let dv = n.chars().nth(8).unwrap();
        assert_eq!(dv == num || dv == letter, expected, "DNI {n}");
    }
}

#[test]
fn dni_con_contexto_se_detecta() {
    for text in [
        "Mi DNI es 12345678.",
        "dni: 12345678",
        "D.N.I. 12345678",
        "Documento Nacional de Identidad N.° 12345678",
        "identificado con documento de identidad 12345678",
        "12345678 (DNI)",
    ] {
        assert_eq!(
            kinds(text),
            vec![(IdKind::PeDni, "12345678".into())],
            "{text}"
        );
    }
}

#[test]
fn dni_sin_contexto_no_se_detecta() {
    // 8 dígitos sueltos pueden ser un pedido, un teléfono fijo o un monto.
    assert!(kinds("Pedido 12345678 entregado").is_empty());
}

#[test]
fn dni_con_caracter_verificador() {
    // Para 12345678 el carácter verificador es 1 (numérico) o E (letra).
    for text in [
        "DNI 12345678-1",
        "DNI 12345678 - 1",
        "DNI 12345678-E",
        "DNI 12345678-e",
    ] {
        let f = Detector::new().detect(text);
        assert_eq!(f.len(), 1, "{text}");
        assert_eq!(f[0].kind, IdKind::PeDni);
        assert!(f[0].checksum_valid, "{text}");
    }
}

#[test]
fn dni_con_caracter_verificador_incorrecto_igual_se_oculta() {
    // El carácter 7 no corresponde: no se valida, pero con contexto se oculta igual,
    // porque es preferible ocultar de más que dejar pasar un DNI mal escrito.
    let f = Detector::new().detect("DNI 12345678-7");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].text, "12345678-7");
    assert!(!f[0].checksum_valid);
}

#[test]
fn palabra_que_contiene_dni_no_cuenta_como_contexto() {
    assert!(kinds("administrador 12345678").is_empty());
}

// ---------- Carné de extranjería ----------

#[test]
fn carne_de_extranjeria_con_contexto() {
    assert_eq!(
        kinds("Carné de extranjería N° 001234567"),
        vec![(IdKind::PeCe, "001234567".into())]
    );
    assert_eq!(
        kinds("carnet de extranjeria: 001234567"),
        vec![(IdKind::PeCe, "001234567".into())]
    );
}

#[test]
fn carne_de_extranjeria_alfanumerico_y_con_sigla_ce() {
    assert_eq!(
        kinds("CE N° X12345678"),
        vec![(IdKind::PeCe, "X12345678".into())]
    );
    // 13 caracteres: demasiado largo.
    assert!(kinds("carné de extranjería 001234567890A").is_empty());
    assert_eq!(
        kinds("carné de extranjería 0012345678A"),
        vec![(IdKind::PeCe, "0012345678A".into())]
    );
}

#[test]
fn carne_de_extranjeria_necesita_algun_digito() {
    // Una palabra de 8 letras después de «CE» no es un carné.
    assert!(kinds("CE pendiente de revisión").is_empty());
}

#[test]
fn carne_de_extranjeria_sin_contexto_no_se_detecta() {
    assert!(kinds("número 001234567").is_empty());
}

// ---------- Ocultar y restaurar ----------

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let d = Detector::builder().countries([Country::PE]).build();
    let original = "El cliente (DNI 12345678) pidió factura al RUC 20123456786 y su hermano tiene DNI 87654321.";
    let r = d.redact(original);
    assert_eq!(
        r.text,
        "El cliente (DNI [PE_DNI_1]) pidió factura al RUC [PE_RUC_1] y su hermano tiene DNI [PE_DNI_2]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn el_mismo_numero_recibe_el_mismo_marcador() {
    let r = Detector::new().redact("DNI 12345678 y otra vez DNI 12345678");
    assert_eq!(r.text, "DNI [PE_DNI_1] y otra vez DNI [PE_DNI_1]");
    assert_eq!(r.vault.len(), 1);
}

#[test]
fn restaurar_con_diez_o_mas_marcadores() {
    let text: String = (10..22).map(|i| format!("DNI 123456{i} ")).collect();
    let r = Detector::new().redact(&text);
    assert_eq!(r.vault.len(), 12);
    assert!(r.text.contains("[PE_DNI_10]"));
    assert_eq!(r.vault.restore(&r.text), text);
}

#[test]
fn restaurar_respuesta_del_modelo() {
    let r = Detector::new().redact("Emitir boleta al DNI 12345678");
    let respuesta = "Listo, la boleta para [PE_DNI_1] está emitida. [Nota: revisar]";
    assert_eq!(
        r.vault.restore(respuesta),
        "Listo, la boleta para 12345678 está emitida. [Nota: revisar]"
    );
}

#[test]
fn estilos_etiqueta_y_mascara() {
    let d = Detector::new();
    assert_eq!(
        d.redact_with("RUC 20123456786", Style::Label).text,
        "RUC [PE_RUC]"
    );
    assert_eq!(
        d.redact_with("DNI 12345678-1", Style::Mask).text,
        "DNI ********-*"
    );
    assert!(d
        .redact_with("RUC 20123456786", Style::Mask)
        .vault
        .is_empty());
}

#[test]
fn texto_sin_documentos_queda_igual() {
    let t = "Hola, el pedido llega el 28/12/2026 a las 9:00. Tel. 976 543 210. Total S/ 1.234,50";
    let r = Detector::new().redact(t);
    assert_eq!(r.text, t);
    assert!(r.findings.is_empty());
}

#[test]
fn posiciones_en_bytes_con_tildes() {
    let t = "Señor Núñez, su DNI es 12345678.";
    let f = &Detector::new().detect(t)[0];
    assert_eq!(&t[f.start..f.end], "12345678");
}

#[test]
fn filtrar_por_tipo_de_documento() {
    let d = Detector::builder().kinds([IdKind::PeRuc]).build();
    assert_eq!(
        d.detect("DNI 12345678 y RUC 20123456786")
            .iter()
            .map(|f| f.kind)
            .collect::<Vec<_>>(),
        vec![IdKind::PeRuc]
    );
}

#[test]
fn confianza_minima() {
    let d = Detector::builder().min_confidence(0.9).build();
    // DNI sin carácter verificador: 0,5 + 0,15 de contexto = 0,65.
    assert!(d.detect("DNI 12345678").is_empty());
    // RUC con contexto: 0,5 + 0,3 + 0,15 = 0,95.
    assert_eq!(d.detect("RUC 20123456786").len(), 1);
}

#[test]
fn dni_seguido_de_guion_y_nombre() {
    // La parte opcional del carácter verificador no debe comerse la «J» de Juan.
    let d = Detector::builder().countries([Country::PE]).build();
    for t in [
        "DNI 12345678 - Juan",
        "DNI 12345678-Juan",
        "DNI 12345678 -Ana",
    ] {
        let f = d.detect(t);
        assert_eq!(f.len(), 1, "{t}");
        assert_eq!(f[0].kind, IdKind::PeDni, "{t}");
        assert_eq!(f[0].text, "12345678", "{t}");
    }
}
