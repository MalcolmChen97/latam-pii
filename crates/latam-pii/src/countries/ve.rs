//! Venezuela: RIF y cédula de identidad.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const RIF_CONTEXT: &[&str] = &["rif", "r.i.f", "registro de informacion fiscal"];
const CI_CONTEXT: &[&str] = &["cedula", "cedula de identidad", "c.i", "CI"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::VeRif,
            r"(?i)[VEJPG]-?[0-9]{8}-?[0-9]",
            RIF_CONTEXT,
            |raw, c| {
                Some(
                    Check {
                        checksum: true,
                        formatted: raw.matches('-').count() == 2,
                        needs_context: false,
                        own_context: false,
                    }
                    .or_typo(checksum::ve_rif(c)),
                )
            },
        ),
        // La cédula no tiene dígito verificador. Escrita como V-12.345.678
        // es bastante distintiva; sin ese formato se pide contexto.
        Recognizer::new(
            IdKind::VeCi,
            r"(?i)[VE]-?(?:[0-9]{1,2}\.[0-9]{3}\.[0-9]{3}|[0-9]{6,8})",
            CI_CONTEXT,
            |raw, _| {
                let formatted = raw.contains('-') && raw.contains('.');
                Some(Check {
                    checksum: false,
                    formatted,
                    needs_context: !formatted,
                    own_context: false,
                })
            },
        ),
    ]
}
