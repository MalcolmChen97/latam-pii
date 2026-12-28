//! Imprime la tabla de fugas y falsos positivos del corpus de prueba.
//! `cargo run -p latam-pii --example corpus`

include!("../tests/corpus/medir.rs");

fn main() {
    let d = latam_pii::Detector::new();
    let medidas: Vec<(&str, Medida)> = CORPUS.iter().map(|(n, c)| (*n, medir(n, c, &d))).collect();
    print!("{}", tabla(&medidas));
    for (_, m) in &medidas {
        for linea in &m.detalles {
            println!("{linea}");
        }
    }
}
