//! Algoritmos de dígito verificador de cada documento.
//!
//! Cada función recibe el número ya compactado (sin puntos, guiones ni espacios,
//! en mayúsculas). Los algoritmos se contrastaron con `python-stdnum` 2.2.

fn digits(s: &str) -> Option<Vec<u32>> {
    s.chars().map(|c| c.to_digit(10)).collect()
}

fn weighted(values: &[u32], weights: &[u32]) -> u32 {
    values.iter().zip(weights).map(|(v, w)| v * w).sum()
}

/// RUC de Perú (11 dígitos, prefijo 10, 15, 17 o 20).
pub fn pe_ruc(n: &str) -> bool {
    if n.len() != 11 || !matches!(&n[..2], "10" | "15" | "17" | "20") {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let s = weighted(&d[..10], &[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]);
    (11 - s % 11) % 10 == d[10]
}

/// Dígitos verificadores posibles del DNI peruano (CUI): uno numérico y una letra.
pub fn pe_dni_check_chars(body: &str) -> Option<(char, char)> {
    if body.len() != 8 {
        return None;
    }
    let d = digits(body)?;
    let c = (weighted(&d, &[3, 2, 7, 6, 5, 4, 3, 2]) % 11) as usize;
    let num = b"65432110987"[c] as char;
    let letter = b"KJIHGFEDCBA"[c] as char;
    Some((num, letter))
}
