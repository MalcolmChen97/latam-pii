//! Enlace de latam-pii para Python. Las posiciones se entregan en caracteres,
//! como las usa Python, no en bytes.

use latam_pii as core;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Convierte posiciones en bytes a posiciones en caracteres.
fn char_offsets(text: &str, byte_start: usize, byte_end: usize) -> (usize, usize) {
    let start = text[..byte_start].chars().count();
    let end = start + text[byte_start..byte_end].chars().count();
    (start, end)
}

/// Un documento encontrado en el texto.
#[pyclass(name = "Finding", module = "latam_pii", frozen, get_all)]
#[derive(Clone)]
struct PyFinding {
    /// Código del tipo de documento, por ejemplo "PE_RUC".
    kind: String,
    /// Código del país, por ejemplo "PE".
    country: String,
    /// Posición de inicio, en caracteres.
    start: usize,
    /// Posición de fin (exclusiva), en caracteres.
    end: usize,
    text: String,
    normalized: String,
    confidence: f32,
    checksum_valid: bool,
    has_context: bool,
}

#[pymethods]
impl PyFinding {
    fn __repr__(&self) -> String {
        format!(
            "Finding(kind={:?}, text={:?}, start={}, end={}, confidence={:.2})",
            self.kind, self.text, self.start, self.end, self.confidence
        )
    }

    /// Devuelve el hallazgo como diccionario.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyDict>> {
        let d = pyo3::types::PyDict::new(py);
        d.set_item("kind", &self.kind)?;
        d.set_item("country", &self.country)?;
        d.set_item("start", self.start)?;
        d.set_item("end", self.end)?;
        d.set_item("text", &self.text)?;
        d.set_item("normalized", &self.normalized)?;
        d.set_item("confidence", self.confidence)?;
        d.set_item("checksum_valid", self.checksum_valid)?;
        d.set_item("has_context", self.has_context)?;
        Ok(d)
    }
}

fn to_py_finding(text: &str, f: &core::Finding) -> PyFinding {
    let (start, end) = char_offsets(text, f.start, f.end);
    PyFinding {
        kind: f.kind.code().to_string(),
        country: f.kind.country().code().to_string(),
        start,
        end,
        text: f.text.clone(),
        normalized: f.normalized.clone(),
        confidence: f.confidence,
        checksum_valid: f.checksum_valid,
        has_context: f.has_context,
    }
}

/// Guarda los valores originales para restaurarlos. Contiene datos personales.
#[pyclass(name = "Vault", module = "latam_pii", frozen)]
struct PyVault {
    inner: core::Vault,
}

#[pymethods]
impl PyVault {
    /// Pone los valores originales donde aparezcan sus marcadores.
    fn restore(&self, text: &str) -> String {
        self.inner.restore(text)
    }

    /// Marcadores del texto que este vault no conoce (por ejemplo, inventados por el modelo).
    fn unknown_placeholders(&self, text: &str) -> Vec<String> {
        self.inner.unknown_placeholders(text)
    }

    /// Pares (marcador, valor original).
    fn entries(&self) -> Vec<(String, String)> {
        self.inner.entries.clone()
    }

    /// Serializa a JSON para guardarlo y restaurar más tarde.
    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string(&self.inner).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Crea un vault desde el JSON que produjo `to_json`.
    #[staticmethod]
    fn from_json(data: &str) -> PyResult<PyVault> {
        let inner = serde_json::from_str(data)
            .map_err(|e| PyValueError::new_err(format!("vault inválido: {e}")))?;
        Ok(PyVault { inner })
    }

    fn __len__(&self) -> usize {
        self.inner.len()
    }

    fn __repr__(&self) -> String {
        // No muestra los valores para que no terminen en registros por accidente.
        format!("Vault({} valores)", self.inner.len())
    }
}

/// Resultado de ocultar un texto.
#[pyclass(name = "Redaction", module = "latam_pii", frozen, get_all)]
struct PyRedaction {
    /// Texto con los documentos ocultos.
    text: String,
    /// Lo que se encontró, con posiciones del texto original.
    findings: Vec<PyFinding>,
    /// Valores originales para restaurar.
    vault: Py<PyVault>,
}

#[pymethods]
impl PyRedaction {
    fn __repr__(&self) -> String {
        format!(
            "Redaction(text={:?}, findings={})",
            self.text,
            self.findings.len()
        )
    }
}

fn parse_style(style: &str) -> PyResult<core::Style> {
    match style {
        "placeholder" => Ok(core::Style::Placeholder),
        "label" => Ok(core::Style::Label),
        "mask" => Ok(core::Style::Mask),
        other => Err(PyValueError::new_err(format!(
            "estilo desconocido: {other} (usa placeholder, label o mask)"
        ))),
    }
}

/// Detector configurable. Créalo una vez y reutilízalo.
#[pyclass(name = "Detector", module = "latam_pii", frozen)]
struct PyDetector {
    inner: core::Detector,
}

#[pymethods]
impl PyDetector {
    #[new]
    #[pyo3(signature = (countries=None, kinds=None, min_confidence=0.5))]
    fn new(
        countries: Option<Vec<String>>,
        kinds: Option<Vec<String>>,
        min_confidence: f32,
    ) -> PyResult<PyDetector> {
        let mut b = core::Detector::builder().min_confidence(min_confidence);
        if let Some(list) = countries {
            let mut out = Vec::new();
            for c in list {
                out.push(
                    core::Country::from_code(&c)
                        .ok_or_else(|| PyValueError::new_err(format!("país no soportado: {c}")))?,
                );
            }
            b = b.countries(out);
        }
        if let Some(list) = kinds {
            let mut out = Vec::new();
            for k in list {
                out.push(
                    core::IdKind::from_code(&k)
                        .ok_or_else(|| PyValueError::new_err(format!("tipo no soportado: {k}")))?,
                );
            }
            b = b.kinds(out);
        }
        Ok(PyDetector { inner: b.build() })
    }

    /// Busca documentos en el texto.
    fn detect(&self, py: Python<'_>, text: &str) -> Vec<PyFinding> {
        let found = py.detach(|| self.inner.detect(text));
        found.iter().map(|f| to_py_finding(text, f)).collect()
    }

    /// Oculta los documentos. `style` puede ser "placeholder" (reversible), "label" o "mask".
    #[pyo3(signature = (text, style="placeholder"))]
    fn redact(&self, py: Python<'_>, text: &str, style: &str) -> PyResult<PyRedaction> {
        let style = parse_style(style)?;
        let r = py.detach(|| self.inner.redact_with(text, style));
        Ok(PyRedaction {
            findings: r.findings.iter().map(|f| to_py_finding(text, f)).collect(),
            text: r.text,
            vault: Py::new(py, PyVault { inner: r.vault })?,
        })
    }

    /// Códigos de los tipos de documento que busca.
    fn kinds(&self) -> Vec<String> {
        self.inner
            .kinds()
            .iter()
            .map(|k| k.code().to_string())
            .collect()
    }

    fn __repr__(&self) -> String {
        format!("Detector(kinds={:?})", self.kinds())
    }
}

/// Comprueba si `value` es un número válido del tipo `kind` (por ejemplo "PE_RUC").
#[pyfunction]
fn is_valid(kind: &str, value: &str) -> PyResult<bool> {
    let kind = core::IdKind::from_code(kind)
        .ok_or_else(|| PyValueError::new_err(format!("tipo no soportado: {kind}")))?;
    Ok(core::is_valid(kind, value))
}

/// Códigos de todos los países soportados.
#[pyfunction]
fn countries() -> Vec<String> {
    core::Country::ALL
        .iter()
        .map(|c| c.code().to_string())
        .collect()
}

#[pymodule]
fn _latam_pii(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyDetector>()?;
    m.add_class::<PyFinding>()?;
    m.add_class::<PyRedaction>()?;
    m.add_class::<PyVault>()?;
    m.add_function(wrap_pyfunction!(countries, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
