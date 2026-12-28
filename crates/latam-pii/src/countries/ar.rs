//! Argentina: CUIT/CUIL y DNI.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const CUIT_CONTEXT: &[&str] = &["cuit", "cuil", "cdi", "c.u.i.t", "c.u.i.l"];
const DNI_CONTEXT: &[&str] = &["dni", "d.n.i", "documento nacional de identidad"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::ArCuit,
            r"(?:20|23|24|27|30|33|34|50|51|55)[-\s]?\d{8}[-\s]?\d",
            CUIT_CONTEXT,
            |raw, c| {
                checksum::ar_cuit(c).then_some(Check {
                    checksum: true,
                    formatted: raw.matches('-').count() == 2,
                    needs_context: false,
                })
            },
        ),
        // El DNI argentino no tiene dígito verificador: exige contexto.
        Recognizer::new(
            IdKind::ArDni,
            r"\d{1,2}\.\d{3}\.\d{3}|\d{7,8}",
            DNI_CONTEXT,
            |raw, _| {
                Some(Check {
                    checksum: false,
                    formatted: raw.contains('.'),
                    needs_context: true,
                })
            },
        ),
    ]
}
