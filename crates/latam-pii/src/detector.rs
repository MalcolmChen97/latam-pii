//! Detección de documentos en un texto.

use std::collections::BTreeMap;

use crate::countries::{recognizers_for, Recognizer};
use crate::kind::{Country, IdKind};
use crate::text;

/// Un documento encontrado en el texto. / A document found in the text.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Finding {
    /// Tipo de documento. / Document kind.
    pub kind: IdKind,
    /// Posición de inicio en bytes. / Start byte offset.
    pub start: usize,
    /// Posición de fin en bytes (exclusiva). / End byte offset (exclusive).
    pub end: usize,
    /// Texto tal como aparece. / Text as it appears.
    pub text: String,
    /// Solo letras y dígitos, en mayúsculas. / Letters and digits only, uppercase.
    pub normalized: String,
    /// Confianza entre 0 y 1. / Confidence between 0 and 1.
    pub confidence: f32,
    /// El dígito verificador se comprobó y es correcto. / The check digit was verified.
    pub checksum_valid: bool,
    /// Había una palabra clave cerca. / A keyword was found nearby.
    pub has_context: bool,
}

/// Detector configurable. Créalo una vez y reutilízalo: compila sus patrones al crearse.
/// Configurable detector. Build it once and reuse it: patterns are compiled on creation.
pub struct Detector {
    recognizers: Vec<Recognizer>,
    min_confidence: f32,
}

impl Default for Detector {
    fn default() -> Self {
        Detector::new()
    }
}

impl std::fmt::Debug for Detector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Detector")
            .field("kinds", &self.kinds())
            .field("min_confidence", &self.min_confidence)
            .finish()
    }
}

impl Detector {
    /// Detector con todos los países soportados. / Detector with every supported country.
    pub fn new() -> Detector {
        DetectorBuilder::default().build()
    }

    /// Empieza a configurar un detector. / Starts configuring a detector.
    pub fn builder() -> DetectorBuilder {
        DetectorBuilder::default()
    }

    /// Tipos de documento que busca este detector. / Kinds this detector looks for.
    pub fn kinds(&self) -> Vec<IdKind> {
        self.recognizers.iter().map(|r| r.kind).collect()
    }

    /// Busca documentos en `input`, ordenados por posición y sin solaparse.
    /// Finds documents in `input`, sorted by position and without overlaps.
    pub fn detect(&self, input: &str) -> Vec<Finding> {
        let mut candidates: Vec<(Finding, usize)> = Vec::new();
        for (priority, rec) in self.recognizers.iter().enumerate() {
            for m in rec.pattern.find_iter(input) {
                if let Some(f) = self.evaluate(rec, input, m.start(), m.end()) {
                    candidates.push((f, priority));
                }
            }
        }
        // Gana la más confiable; a igual confianza, la más larga y luego la de mayor prioridad.
        candidates.sort_by(|(a, pa), (b, pb)| {
            b.confidence
                .total_cmp(&a.confidence)
                .then((b.end - b.start).cmp(&(a.end - a.start)))
                .then(pa.cmp(pb))
        });
        // Intervalos elegidos, por inicio. Como no se solapan entre sí, basta mirar
        // el último que empieza antes del fin del candidato.
        let mut taken: BTreeMap<usize, Finding> = BTreeMap::new();
        for (f, _) in candidates {
            let overlaps = taken
                .range(..f.end)
                .next_back()
                .is_some_and(|(_, c)| c.end > f.start);
            if !overlaps {
                taken.insert(f.start, f);
            }
        }
        taken.into_values().collect()
    }

    fn evaluate(&self, rec: &Recognizer, input: &str, start: usize, end: usize) -> Option<Finding> {
        if !text::has_boundaries(input, start, end) {
            return None;
        }
        let raw = &input[start..end];
        let normalized = text::compact(raw);
        let check = (rec.check)(raw, &normalized)?;
        let has_context = text::has_context(input, start, end, rec.context);
        if check.needs_context && !has_context {
            return None;
        }
        let mut confidence: f32 = 0.5;
        if check.checksum {
            confidence += 0.3;
        }
        if has_context {
            confidence += 0.15;
        }
        if check.formatted {
            confidence += 0.05;
        }
        let confidence = confidence.min(1.0);
        if confidence < self.min_confidence {
            return None;
        }
        Some(Finding {
            kind: rec.kind,
            start,
            end,
            text: raw.to_string(),
            normalized,
            confidence,
            checksum_valid: check.checksum,
            has_context,
        })
    }
}

/// Configuración de un [`Detector`]. / Configuration for a [`Detector`].
#[derive(Debug, Clone)]
pub struct DetectorBuilder {
    countries: Vec<Country>,
    kinds: Option<Vec<IdKind>>,
    min_confidence: f32,
}

impl Default for DetectorBuilder {
    fn default() -> Self {
        DetectorBuilder {
            countries: Country::ALL.to_vec(),
            kinds: None,
            min_confidence: 0.5,
        }
    }
}

impl DetectorBuilder {
    /// Países a buscar; el orden define la prioridad ante empates.
    /// Countries to look for; the order breaks ties.
    pub fn countries(mut self, countries: impl IntoIterator<Item = Country>) -> Self {
        self.countries = countries.into_iter().collect();
        self
    }

    /// Limita la búsqueda a estos tipos de documento. / Restricts the search to these kinds.
    pub fn kinds(mut self, kinds: impl IntoIterator<Item = IdKind>) -> Self {
        self.kinds = Some(kinds.into_iter().collect());
        self
    }

    /// Confianza mínima para reportar un hallazgo (por defecto 0,5).
    /// Minimum confidence to report a finding (default 0.5).
    pub fn min_confidence(mut self, value: f32) -> Self {
        self.min_confidence = value.clamp(0.0, 1.0);
        self
    }

    /// Crea el detector. / Builds the detector.
    pub fn build(self) -> Detector {
        let mut recognizers = Vec::new();
        let mut seen = Vec::new();
        for country in self.countries {
            if seen.contains(&country) {
                continue;
            }
            seen.push(country);
            for rec in recognizers_for(country) {
                if self.kinds.as_ref().map_or(true, |k| k.contains(&rec.kind)) {
                    recognizers.push(rec);
                }
            }
        }
        Detector {
            recognizers,
            min_confidence: self.min_confidence,
        }
    }
}
