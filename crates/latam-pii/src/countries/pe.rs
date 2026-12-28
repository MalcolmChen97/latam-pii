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
    "cpp",
    "ptp",
];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::PeRuc,
            r"(?:10|15|17|20)[0-9]{9}",
            RUC_CONTEXT,
            |_, c| {
                checksum::pe_ruc(c).then_some(Check {
                    checksum: true,
                    formatted: false,
                    needs_context: false,
                })
            },
        ),
        // El DNI son 8 dígitos; el carné trae además un carácter verificador
        // (número o letra) que no siempre se escribe. Sin él no hay forma de
        // validarlo, así que siempre exige contexto.
        Recognizer::new(
            IdKind::PeDni,
            r"[0-9]{8}(?:\s?-\s?[0-9A-Ka-k])?",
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
                })
            },
        ),
        // No encontramos una fuente oficial con la longitud exacta del número,
        // así que se acepta de 8 a 12 dígitos, siempre con contexto.
        Recognizer::new(IdKind::PeCe, r"[0-9]{8,12}", CE_CONTEXT, |_, _| {
            Some(Check {
                checksum: false,
                formatted: false,
                needs_context: true,
            })
        }),
    ]
}
