//! Utilidades de texto: normalización, límites de palabra y contexto.

/// Pasa a minúsculas y quita tildes comunes del español y portugués.
pub(crate) fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Deja solo letras y dígitos, en mayúsculas.
pub(crate) fn compact(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || *c == '&')
        .flat_map(|c| c.to_uppercase())
        .collect()
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '&'
}

/// Comprueba que el tramo `start..end` no esté pegado a otras letras o dígitos,
/// ni sea parte de un número más largo con separadores (por ejemplo `1.234.567.890`).
pub(crate) fn has_boundaries(text: &str, start: usize, end: usize) -> bool {
    let mut before = text[..start].chars().rev();
    match before.next() {
        Some(c) if is_word(c) => return false,
        Some('.' | '-' | '/' | ',') if before.next().is_some_and(|d| d.is_ascii_digit()) => {
            return false
        }
        _ => {}
    }
    let mut after = text[end..].chars();
    match after.next() {
        Some(c) if is_word(c) => return false,
        Some('.' | '-' | '/' | ',') if after.next().is_some_and(|d| d.is_ascii_digit()) => {
            return false
        }
        _ => {}
    }
    true
}

/// Tamaño de la ventana de contexto antes del número, en caracteres.
const BEFORE: usize = 48;
/// Tamaño de la ventana de contexto después del número, en caracteres.
const AFTER: usize = 24;

/// Busca alguna palabra clave cerca del tramo `start..end`.
/// Las palabras clave deben venir ya normalizadas con [`fold`].
pub(crate) fn has_context(text: &str, start: usize, end: usize, keywords: &[&str]) -> bool {
    if keywords.is_empty() {
        return false;
    }
    let before: String = {
        let rev: Vec<char> = text[..start].chars().rev().take(BEFORE).collect();
        rev.into_iter().rev().collect()
    };
    let after: String = text[end..].chars().take(AFTER).collect();
    let window = fold(&format!("{before} {after}"));
    keywords.iter().any(|k| contains_word(&window, k))
}

/// `haystack` contiene `needle` como palabra completa.
fn contains_word(haystack: &str, needle: &str) -> bool {
    let mut from = 0;
    while let Some(pos) = haystack[from..].find(needle) {
        let s = from + pos;
        let e = s + needle.len();
        let ok_before = haystack[..s]
            .chars()
            .next_back()
            .map_or(true, |c| !c.is_alphanumeric());
        let ok_after = haystack[e..]
            .chars()
            .next()
            .map_or(true, |c| !c.is_alphanumeric());
        if ok_before && ok_after {
            return true;
        }
        from = s + haystack[s..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_quita_tildes() {
        assert_eq!(fold("CÉDULA Ñandú"), "cedula nandu");
    }

    #[test]
    fn palabra_completa() {
        assert!(contains_word("mi dni es", "dni"));
        assert!(!contains_word("admnistrador", "dni"));
        assert!(contains_word("cpf:", "cpf"));
    }

    #[test]
    fn limites() {
        let t = "x 12345678 y";
        assert!(has_boundaries(t, 2, 10));
        let t = "112345678";
        assert!(!has_boundaries(t, 1, 9));
        let t = "1.12.345.678";
        assert!(!has_boundaries(t, 2, 12));
    }
}
