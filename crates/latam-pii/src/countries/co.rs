//! Colombia: NIT y cédula de ciudadanía.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const NIT_CONTEXT: &[&str] = &["nit", "n.i.t", "numero de identificacion tributaria"];
const CC_CONTEXT: &[&str] = &["cedula", "cedula de ciudadania", "c.c", "CC"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::CoNit,
            r"(?:[0-9]{1,3}[. ]?)?[0-9]{3}[. ]?[0-9]{3}\s?-\s?[0-9]|[0-9]{8,10}",
            NIT_CONTEXT,
            |raw, c| {
                let ok = checksum::co_nit(c);
                let formatted = raw.contains('-') && !raw.contains(' ');
                Some(
                    Check {
                        checksum: true,
                        formatted,
                        needs_context: !formatted,
                        own_context: false,
                    }
                    .or_typo(ok),
                )
            },
        ),
        // La cédula no tiene dígito verificador: exige contexto.
        Recognizer::new(
            IdKind::CoCc,
            r"[0-9]{1,3}(?:[. ][0-9]{3}){1,3}|[0-9]{6,10}",
            CC_CONTEXT,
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
