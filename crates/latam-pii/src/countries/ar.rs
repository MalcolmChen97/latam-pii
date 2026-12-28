//! Argentina: CUIT/CUIL y DNI.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const CUIT_CONTEXT: &[&str] = &["cuit", "cuil", "CDI", "c.u.i.t", "c.u.i.l"];
const DNI_CONTEXT: &[&str] = &["dni", "d.n.i", "documento nacional de identidad"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::ArCuit,
            r"(?:20|23|24|27|30|33|34|50|51|55)[-\s]?[0-9]{8}[-\s]?[0-9]",
            CUIT_CONTEXT,
            |raw, c| {
                Some(
                    Check {
                        checksum: true,
                        formatted: raw.matches('-').count() == 2,
                        needs_context: false,
                        own_context: false,
                    }
                    .or_typo(checksum::ar_cuit(c)),
                )
            },
        ),
        // El DNI argentino no tiene dígito verificador: exige contexto.
        Recognizer::new(
            IdKind::ArDni,
            r"[0-9]{1,2}[. ][0-9]{3}[. ][0-9]{3}|[0-9]{7,8}",
            DNI_CONTEXT,
            |raw, _| {
                Some(Check {
                    checksum: false,
                    formatted: raw.contains('.'),
                    needs_context: true,
                    own_context: false,
                })
            },
        ),
    ]
}
