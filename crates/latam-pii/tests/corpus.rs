//! Mide fugas y falsos positivos sobre un corpus de textos realistas y ficticios.
//! Ver `tests/corpus/LEEME.md`.

include!("corpus/medir.rs");

#[test]
fn corpus_sin_fugas_ni_falsos_positivos() {
    let d = latam_pii::Detector::new();
    let medidas: Vec<(&str, Medida)> = CORPUS.iter().map(|(n, c)| (*n, medir(n, c, &d))).collect();
    let detalles: Vec<&String> = medidas.iter().flat_map(|(_, m)| &m.detalles).collect();
    println!("{}", tabla(&medidas));
    for d in &detalles {
        println!("{d}");
    }
    let fugas: usize = medidas
        .iter()
        .map(|(_, m)| m.esperados - m.detectados)
        .sum();
    let falsos: usize = medidas.iter().map(|(_, m)| m.falsos_positivos).sum();
    assert_eq!(fugas, 0, "hay números que quedaron visibles");
    assert_eq!(falsos, 0, "hay texto ocultado que no era un documento");
}

#[test]
fn las_marcas_se_quitan_bien() {
    let (t, e) = quitar_marcas("DNI {{PE_DNI:12345678}} y RUC {{PE_RUC:20123456786}}.");
    assert_eq!(t, "DNI 12345678 y RUC 20123456786.");
    assert_eq!(&t[e[0].inicio..e[0].fin], "12345678");
    assert_eq!(e[1].codigo, "PE_RUC");
}
