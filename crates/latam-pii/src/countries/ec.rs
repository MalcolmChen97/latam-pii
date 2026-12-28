//! Ecuador: cédula de identidad y RUC.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const CI_CONTEXT: &[&str] = &[
    "cedula",
    "cedula de identidad",
    "c.i",
    "CI",
    "identificacion",
    "numero de identificacion",
];
const RUC_CONTEXT: &[&str] = &["ruc", "r.u.c", "registro unico de contribuyentes"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(IdKind::EcRuc, r"[0-9]{13}", RUC_CONTEXT, |_, c| {
            checksum::ec_ruc(c).then_some(Check {
                checksum: true,
                formatted: false,
                needs_context: false,
            })
        }),
        Recognizer::new(IdKind::EcCi, r"[0-9]{9}[- ]?[0-9]", CI_CONTEXT, |raw, c| {
            if !checksum::ec_ci(c) {
                return None;
            }
            // Sin guion, un número de 10 dígitos pasa la cuenta con cierta
            // frecuencia (alrededor de 1 en 50), así que se pide contexto.
            let formatted = raw.contains('-');
            Some(Check {
                checksum: true,
                formatted,
                needs_context: !formatted,
            })
        }),
    ]
}
