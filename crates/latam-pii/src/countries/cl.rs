//! Chile: RUT/RUN.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const RUT_CONTEXT: &[&str] = &[
    "rut",
    "RUN",
    "r.u.t",
    "rol unico tributario",
    "rol unico nacional",
];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![Recognizer::new(
        IdKind::ClRut,
        r"[0-9]{1,2}[. ][0-9]{3}[. ][0-9]{3}\s?-\s?[0-9Kk]|[0-9]{7,8}-[0-9Kk]|[0-9]{7,8}[Kk]|[0-9]{8,9}",
        RUT_CONTEXT,
        |raw, c| {
            // Un RUT nunca empieza con cero: «000987654» es otra cosa (por
            // ejemplo, un carné de extranjería peruano con ceros a la izquierda).
            if c.starts_with('0') {
                return None;
            }
            let ok = checksum::cl_rut(c);
            // Sin guion, un número de 8 o 9 dígitos pasa por azar 1 de cada 11
            // veces: en ese caso se pide contexto.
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
    )]
}
