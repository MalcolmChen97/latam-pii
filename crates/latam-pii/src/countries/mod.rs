//! Reconocedores por país. Cada reconocedor tiene un patrón, una validación y
//! palabras de contexto. Para agregar un país nuevo, crea un archivo aquí y
//! regístralo en [`recognizers_for`].

use regex::Regex;

use crate::kind::{Country, IdKind};

mod ar;
mod br;
mod cl;
mod co;
mod ec;
mod mx;
mod pe;
mod ve;

/// Resultado de validar un candidato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Check {
    /// El dígito verificador se comprobó y es correcto.
    pub checksum: bool,
    /// El número aparece con los separadores de su formato oficial.
    pub formatted: bool,
    /// Solo se acepta si hay una palabra clave cerca.
    pub needs_context: bool,
}

/// Palabras que sirven de contexto para cualquier documento: «Nro. de documento:»,
/// «Mi documento es», «identificación». A diferencia de las de cada reconocedor,
/// solo cuentan si están justo antes del número (ver `text::generic_right_before`),
/// para que «el documento factura F0012345» no oculte la factura.
pub(crate) const GENERIC_CONTEXT: &[&str] =
    &["documento", "identificacion", "identidad", "identidade"];

/// Un reconocedor de un tipo de documento.
pub(crate) struct Recognizer {
    pub kind: IdKind,
    pub pattern: Regex,
    /// Palabras clave propias, ya normalizadas (minúsculas, sin tildes).
    pub context: &'static [&'static str],
    /// Si las palabras genéricas («documento», «identidad») le sirven de contexto.
    pub generic: bool,
    /// Recibe el texto encontrado y su versión compacta; `None` si no es válido.
    pub check: fn(raw: &str, compact: &str) -> Option<Check>,
}

impl Recognizer {
    pub(crate) fn new(
        kind: IdKind,
        pattern: &str,
        context: &'static [&'static str],
        check: fn(&str, &str) -> Option<Check>,
    ) -> Recognizer {
        Recognizer {
            kind,
            pattern: Regex::new(pattern).expect("patrón inválido en un reconocedor"),
            context,
            // El carné de extranjería acepta cualquier código de 8 a 12 caracteres, y
            // la cédula colombiana y el DNI argentino cualquier número de 6 a 10 dígitos:
            // con una palabra genérica bastaría para tapar facturas y expedientes.
            generic: !matches!(kind, IdKind::PeCe | IdKind::CoCc | IdKind::ArDni),
            check,
        }
    }
}

/// Reconocedores de un país, en orden de prioridad.
pub(crate) fn recognizers_for(country: Country) -> Vec<Recognizer> {
    match country {
        Country::AR => ar::recognizers(),
        Country::BR => br::recognizers(),
        Country::CL => cl::recognizers(),
        Country::CO => co::recognizers(),
        Country::EC => ec::recognizers(),
        Country::MX => mx::recognizers(),
        Country::PE => pe::recognizers(),
        Country::VE => ve::recognizers(),
    }
}
