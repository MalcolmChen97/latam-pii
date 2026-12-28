//! # latam-pii
//!
//! Detecta y oculta documentos de identidad latinoamericanos en un texto antes de
//! enviarlo a un modelo de IA. Cada número se valida con su dígito verificador
//! cuando el documento lo tiene; los que no lo tienen solo se aceptan si hay una
//! palabra clave cerca (por ejemplo «DNI»).
//!
//! Detects and redacts Latin American ID numbers in text before it is sent to an
//! AI model. Numbers are validated with their check digit when the document has
//! one; documents without one are only accepted next to a keyword.
//!
//! ```
//! use latam_pii::Detector;
//!
//! let detector = Detector::new();
//! let texto = "Cliente con DNI 12345678, RUC 20123456786.";
//! let r = detector.redact(texto);
//! assert_eq!(r.text, "Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1].");
//!
//! // Después de llamar al modelo, se restauran los valores en su respuesta.
//! let respuesta = "Registré el RUC [PE_RUC_1].";
//! assert_eq!(r.vault.restore(respuesta), "Registré el RUC 20123456786.");
//! ```
//!
//! Los números de los ejemplos y las pruebas son inventados.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod checksum;
mod countries;
mod detector;
mod kind;
mod redact;
mod text;
mod validate;

pub use detector::{Detector, DetectorBuilder, Finding};
pub use kind::{Country, IdKind};
pub use redact::{Redaction, Style, Vault};
pub use validate::is_valid;

// Los ejemplos de Rust del README se compilan y ejecutan como pruebas.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct ReadmeDoctests;
