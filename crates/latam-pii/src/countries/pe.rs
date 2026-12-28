//! Perú: RUC, DNI y carné de extranjería.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const RUC_CONTEXT: &[&str] = &["ruc", "r.u.c", "registro unico de contribuyentes"];
const DNI_CONTEXT: &[&str] = &[
    "dni",
    "d.n.i",
    "documento nacional de identidad",
    "documento de identidad",
    "doc. identidad",
];
const CE_CONTEXT: &[&str] = &[
    "carne de extranjeria",
    "carnet de extranjeria",
    "carne de identidad de extranjero",
    "carne de permiso temporal de permanencia",
    "c.e",
    "CE",
    "CPP",
    "PTP",
];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::PeRuc,
            r"(?:10|15|17|20)(?:[0-9]{9}|-?[0-9]{8}-[0-9]| ?[0-9]{4} [0-9]{4} [0-9]| [0-9]{8} [0-9])",
            RUC_CONTEXT,
            |raw, c| {
                // Acepta guiones (20-12345678-6). Con espacios, como se dicta o se
                // escribe en un chat, se pide contexto.
                Some(
                    Check {
                        checksum: true,
                        formatted: false,
                        needs_context: raw.contains(' '),
                        own_context: false,
                    }
                    .or_typo(checksum::pe_ruc(c)),
                )
            },
        ),
        // El DNI son 8 dígitos; el carné trae además un carácter verificador
        // (número o letra) que no siempre se escribe. Sin él no hay forma de
        // validarlo, así que siempre exige contexto.
        Recognizer::new(
            IdKind::PeDni,
            r"(?:[0-9]{8}|[0-9]{2} [0-9]{3} [0-9]{3}|[0-9]{4} [0-9]{4})(?:\s?-\s?[0-9A-Ka-k])?",
            DNI_CONTEXT,
            |_, c| {
                let body = &c[..8];
                let checksum = match c.chars().nth(8) {
                    None => false,
                    Some(dv) => {
                        // Un carácter que no corresponde no descarta el DNI (puede
                        // estar mal escrito); solo no cuenta como verificado.
                        let (num, letter) = checksum::pe_dni_check_chars(body)?;
                        dv == num || dv == letter
                    }
                };
                Some(Check {
                    checksum,
                    formatted: false,
                    needs_context: true,
                    own_context: false,
                })
            },
        ),
        // Carné de extranjería: no hay un largo único ni un dígito verificador
        // estándar. Lo habitual son 8 o 9 dígitos, pero según la información que
        // reunió el mantenedor (pendiente de confirmar con la fuente oficial),
        // la tabla de tipos de documento de SUNAT lo lista como alfanumérico de
        // hasta 12 caracteres, otros registros del Estado aceptan más, y el carné
        // de identidad de extranjero de Cancillería tiene su propia estructura.
        // Por eso se aceptan de 8 a 12 caracteres alfanuméricos con al menos un
        // dígito, siempre con una palabra clave cerca, y no se valida verificador.
        Recognizer::new(IdKind::PeCe, r"[0-9A-Za-z]{8,12}", CE_CONTEXT, |_, c| {
            if !c.chars().any(|ch| ch.is_ascii_digit()) {
                return None;
            }
            Some(Check {
                checksum: false,
                formatted: false,
                needs_context: true,
                own_context: false,
            })
        }),
    ]
}
