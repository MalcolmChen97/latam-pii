//! Detección de documentos en un texto.

use std::collections::BTreeMap;

use crate::countries::{recognizers_for, Generic, Recognizer};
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
            let mut pos = 0;
            while pos < input.len() {
                let Some(m) = rec.pattern.find_at(input, pos) else {
                    break;
                };
                match self.evaluate_longest(rec, input, m.start(), m.end()) {
                    Some(f) => {
                        pos = f.end;
                        candidates.push((f, priority));
                    }
                    // Si nada sirve desde aquí, se sigue buscando desde el carácter
                    // siguiente: puede haber otro candidato que empiece dentro.
                    None => pos = m.start() + next_char_len(input, m.start()),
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

    /// Evalúa la coincidencia y, si falla, prueba versiones más cortas que empiecen
    /// en el mismo lugar. Así una parte opcional al final del patrón (como el
    /// carácter verificador del DNI) no hace perder el número cuando se come una
    /// letra que no le corresponde, por ejemplo en `DNI 12345678 - Juan`.
    fn evaluate_longest(
        &self,
        rec: &Recognizer,
        input: &str,
        start: usize,
        mut end: usize,
    ) -> Option<Finding> {
        loop {
            if let Some(f) = self.evaluate(rec, input, start, end) {
                return Some(f);
            }
            let shorter_haystack = &input[..end - prev_char_len(input, end)];
            match rec.pattern.find_at(shorter_haystack, start) {
                Some(m) if m.start() == start && m.end() > start && m.end() < end => end = m.end(),
                _ => return None,
            }
        }
    }

    fn evaluate(&self, rec: &Recognizer, input: &str, start: usize, end: usize) -> Option<Finding> {
        if !text::boundary_after(input, end) {
            return None;
        }
        // Pegado a la izquierda solo se acepta si lo que tiene pegado es una de sus
        // palabras clave, como en `DNI12345678`; en ese caso cuenta como contexto.
        let glued = !text::boundary_before(input, start);
        if glued && !text::glued_keyword(input, start, rec.context) {
            return None;
        }
        let raw = &input[start..end];
        let phrase =
            rec.generic == Generic::Phrase && text::generic_phrase_right_before(input, start);
        // Un número escrito con espacios no puede ser un trozo de otro más largo
        // (un teléfono o una tarjeta): «+51 987 654 321» no tiene un DNI dentro.
        // Pero si su propia palabra clave está justo antes, el número empieza ahí y lo
        // que sigue es otra cosa: «DNI 45 678 912 987 654 321».
        if raw.contains(' ')
            && (text::spaced_group_before(input, start)
                || (text::spaced_group_after(input, end)
                    && !glued
                    && !phrase
                    && !text::keyword_right_before(input, start, rec.context)))
        {
            return None;
        }
        let normalized = text::compact(raw);
        let check = (rec.check)(raw, &normalized)?;
        let own_context = glued || text::has_context(input, start, end, rec.context);
        let has_context = own_context
            || phrase
            || (rec.generic == Generic::Word && text::generic_right_before(input, start));
        if check.needs_context && !has_context {
            return None;
        }
        // Con el verificador mal escrito solo vale su propia palabra clave, y antes
        // del número: «RUC 20123456785», no «… 1023456789 y el NIT de …».
        if check.own_context && !(glued || text::has_context_before(input, start, rec.context)) {
            return None;
        }
        let mut confidence: f32 = 0.5;
        if check.checksum {
            confidence += 0.3;
        }
        if has_context {
            // La frase genérica pesa menos: sirve a varios países, y así un número
            // de 8 dígitos sigue saliendo como DNI peruano si se buscan todos.
            confidence += if phrase && !own_context { 0.1 } else { 0.15 };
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

fn next_char_len(s: &str, at: usize) -> usize {
    s[at..].chars().next().map_or(1, char::len_utf8)
}

fn prev_char_len(s: &str, at: usize) -> usize {
    s[..at].chars().next_back().map_or(1, char::len_utf8)
}
