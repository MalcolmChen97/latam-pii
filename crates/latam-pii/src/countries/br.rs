//! Brasil: CPF y CNPJ (incluido el CNPJ alfanumérico).

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const CPF_CONTEXT: &[&str] = &["cpf", "c.p.f", "cadastro de pessoas fisicas"];
const CNPJ_CONTEXT: &[&str] = &["cnpj", "c.n.p.j", "cadastro nacional da pessoa juridica"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::BrCnpj,
            r"[0-9A-Z]{2}\.?[0-9A-Z]{3}\.?[0-9A-Z]{3}/?[0-9A-Z]{4}-?[0-9]{2}",
            CNPJ_CONTEXT,
            |raw, c| {
                let ok = checksum::br_cnpj(c);
                let formatted = raw.contains('/') && raw.contains('-');
                let numeric = c.chars().all(|ch| ch.is_ascii_digit());
                Some(
                    Check {
                        checksum: true,
                        formatted,
                        // Un código alfanumérico sin formato puede ser cualquier token.
                        needs_context: !numeric && !formatted,
                        own_context: false,
                    }
                    .or_typo(ok),
                )
            },
        ),
        Recognizer::new(
            IdKind::BrCpf,
            r"[0-9]{3}[. ]?[0-9]{3}[. ]?[0-9]{3}[- ]?[0-9]{2}",
            CPF_CONTEXT,
            |raw, c| {
                Some(
                    Check {
                        checksum: true,
                        formatted: raw.contains('.') && raw.contains('-'),
                        // Con espacios puede ser un teléfono o un código: se pide contexto.
                        needs_context: raw.contains(' '),
                        own_context: false,
                    }
                    .or_typo(checksum::br_cpf(c)),
                )
            },
        ),
    ]
}
