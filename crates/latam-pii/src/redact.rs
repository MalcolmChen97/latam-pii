//! Ocultar y restaurar documentos. / Redact and restore documents.

use std::collections::HashMap;

use crate::detector::{Detector, Finding};
use crate::kind::IdKind;

/// Cómo se reemplaza cada documento. / How each document is replaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Style {
    /// Marcador reversible y numerado, por ejemplo `[PE_RUC_1]`. El mismo número
    /// recibe siempre el mismo marcador. Se puede deshacer con [`Vault::restore`].
    /// Numbered reversible placeholder such as `[PE_RUC_1]`.
    #[default]
    Placeholder,
    /// Solo el tipo, por ejemplo `[PE_RUC]`. No es reversible.
    /// Kind only, such as `[PE_RUC]`. Not reversible.
    Label,
    /// Reemplaza letras y dígitos por `*`, manteniendo separadores. No es reversible.
    /// Replaces letters and digits with `*`, keeping separators. Not reversible.
    Mask,
}

/// Resultado de ocultar un texto. / Result of redacting a text.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Redaction {
    /// Texto con los documentos ocultos. / Text with documents hidden.
    pub text: String,
    /// Lo que se encontró, con posiciones del texto original.
    /// What was found, with offsets into the original text.
    pub findings: Vec<Finding>,
    /// Correspondencia entre marcadores y valores (vacía si el estilo no es reversible).
    /// Placeholder to value mapping (empty when the style is not reversible).
    pub vault: Vault,
}

/// Guarda los valores originales para restaurarlos después.
/// Keeps the original values so they can be restored later.
///
/// Contiene datos personales: guárdalo solo donde guardarías el texto original.
/// It holds personal data: store it only where you would store the original text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Vault {
    /// Pares (marcador, texto original). / (placeholder, original text) pairs.
    pub entries: Vec<(String, String)>,
}

impl Vault {
    /// Vuelve a poner los valores originales donde aparezcan sus marcadores.
    /// Puts the original values back wherever their placeholders appear.
    pub fn restore(&self, text: &str) -> String {
        if self.entries.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        'outer: while let Some(pos) = rest.find('[') {
            out.push_str(&rest[..pos]);
            let tail = &rest[pos..];
            for (tag, original) in &self.entries {
                if tail.starts_with(tag.as_str()) {
                    out.push_str(original);
                    rest = &tail[tag.len()..];
                    continue 'outer;
                }
            }
            out.push('[');
            rest = &tail[1..];
        }
        out.push_str(rest);
        out
    }

    /// Cantidad de valores guardados. / Number of stored values.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// No hay valores guardados. / No stored values.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Detector {
    /// Oculta los documentos con marcadores reversibles ([`Style::Placeholder`]).
    /// Redacts documents with reversible placeholders.
    pub fn redact(&self, input: &str) -> Redaction {
        self.redact_with(input, Style::Placeholder)
    }

    /// Oculta los documentos con el estilo indicado. / Redacts with the given style.
    pub fn redact_with(&self, input: &str, style: Style) -> Redaction {
        let findings = self.detect(input);
        let mut out = String::with_capacity(input.len());
        let mut vault = Vault::default();
        let mut by_value: HashMap<(IdKind, String), String> = HashMap::new();
        let mut counters: HashMap<IdKind, usize> = HashMap::new();
        let mut last = 0;
        for f in &findings {
            out.push_str(&input[last..f.start]);
            match style {
                Style::Placeholder => {
                    let key = (f.kind, f.normalized.clone());
                    let tag = by_value
                        .entry(key)
                        .or_insert_with(|| {
                            let n = counters.entry(f.kind).or_insert(0);
                            // Si el texto ya trae algo como `[PE_DNI_1]`, se salta ese
                            // número para que restaurar no lo confunda.
                            let tag = loop {
                                *n += 1;
                                let tag = format!("[{}_{}]", f.kind.code(), n);
                                if !input.contains(&tag) {
                                    break tag;
                                }
                            };
                            vault.entries.push((tag.clone(), f.text.clone()));
                            tag
                        })
                        .clone();
                    out.push_str(&tag);
                }
                Style::Label => {
                    out.push('[');
                    out.push_str(f.kind.code());
                    out.push(']');
                }
                Style::Mask => {
                    out.extend(
                        f.text
                            .chars()
                            .map(|c| if c.is_alphanumeric() { '*' } else { c }),
                    );
                }
            }
            last = f.end;
        }
        out.push_str(&input[last..]);
        // Los marcadores más largos primero, para que `[PE_DNI_10]` no se confunda con `[PE_DNI_1]`.
        vault
            .entries
            .sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
        Redaction {
            text: out,
            findings,
            vault,
        }
    }
}
