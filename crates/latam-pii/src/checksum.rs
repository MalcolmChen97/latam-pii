//! Algoritmos de dígito verificador de cada documento.
//!
//! Cada función recibe el número ya compactado (sin puntos, guiones ni espacios,
//! en mayúsculas). Los algoritmos se contrastaron con `python-stdnum` 2.2.

fn digits(s: &str) -> Option<Vec<u32>> {
    s.chars().map(|c| c.to_digit(10)).collect()
}

fn all_same(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(first) => it.all(|c| c == first),
        None => true,
    }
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

/// CPF de Brasil (11 dígitos).
pub fn br_cpf(n: &str) -> bool {
    if n.len() != 11 || all_same(n) {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let d1 = (11 - weighted(&d[..9], &[10, 9, 8, 7, 6, 5, 4, 3, 2]) % 11) % 11 % 10;
    let d2 = (11 - (weighted(&d[..9], &[11, 10, 9, 8, 7, 6, 5, 4, 3]) + 2 * d1) % 11) % 11 % 10;
    d[9] == d1 && d[10] == d2
}

/// CNPJ de Brasil (14 caracteres). Acepta el formato alfanumérico, donde cada
/// carácter vale su código ASCII menos 48; los dos últimos siguen siendo dígitos.
pub fn br_cnpj(n: &str) -> bool {
    if n.len() != 14 || all_same(n) {
        return false;
    }
    let bytes = n.as_bytes();
    if !bytes[..12]
        .iter()
        .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
        || !bytes[12..].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let mut values: Vec<u32> = bytes[..12].iter().map(|b| u32::from(*b) - 48).collect();
    let w1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let d1 = (11 - weighted(&values, &w1) % 11) % 11 % 10;
    values.push(d1);
    let w2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let d2 = (11 - weighted(&values, &w2) % 11) % 11 % 10;
    u32::from(bytes[12] - b'0') == d1 && u32::from(bytes[13] - b'0') == d2
}
