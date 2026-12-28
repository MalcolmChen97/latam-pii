//! México: CURP y RFC.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const CURP_CONTEXT: &[&str] = &["curp", "clave unica de registro de poblacion"];
const RFC_CONTEXT: &[&str] = &["rfc", "r.f.c", "registro federal de contribuyentes"];

const STATES: &[&str] = &[
    "AS", "BC", "BS", "CC", "CH", "CL", "CM", "CS", "DF", "DG", "GR", "GT", "HG", "JC", "MC", "MN",
    "MS", "NE", "NL", "NT", "OC", "PL", "QR", "QT", "SL", "SP", "SR", "TC", "TL", "TS", "VZ", "YN",
    "ZS",
];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::MxCurp,
            r"(?i)[A-Z]{4}[0-9]{6}[A-Z]{6}[0-9A-Z][0-9]",
            CURP_CONTEXT,
            |_, c| {
                // Con (?i) algunas letras Unicode (como el signo Kelvin) coinciden
                // con [A-Z]; una CURP real es siempre ASCII.
                if !c.is_ascii() {
                    return None;
                }
                let century = if c.as_bytes()[16].is_ascii_digit() {
                    1900
                } else {
                    2000
                };
                let shape = checksum::valid_yymmdd(&c[4..10], century)
                    && matches!(&c[10..11], "H" | "M")
                    && STATES.contains(&&c[11..13]);
                if !shape {
                    return None;
                }
                Some(
                    Check {
                        checksum: true,
                        formatted: true,
                        needs_context: false,
                        own_context: false,
                    }
                    .or_typo(checksum::mx_curp_check(c)),
                )
            },
        ),
        Recognizer::new(
            IdKind::MxRfc,
            r"(?i)[A-ZÑ&]{3,4}[0-9]{6}[A-Z0-9]{3}",
            RFC_CONTEXT,
            |_, c| {
                let letters = c.chars().take_while(|ch| !ch.is_ascii_digit()).count();
                let date: String = c.chars().skip(letters).take(6).collect();
                if !checksum::valid_yymmdd(&date, 2000) {
                    return None;
                }
                // El SAT no siempre emitió homoclaves con dígito verificador
                // correcto, así que un dígito incorrecto no descarta el RFC:
                // baja la confianza y pide su propia palabra clave cerca, para no
                // tomar por RFC cualquier código de producto o de lote con
                // letras y una fecha. Ver python-stdnum (mx.rfc).
                let ok = checksum::mx_rfc_check(c);
                Some(
                    Check {
                        checksum: true,
                        formatted: true,
                        needs_context: false,
                        own_context: false,
                    }
                    .or_typo(ok),
                )
            },
        ),
    ]
}
