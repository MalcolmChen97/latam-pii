// Lógica compartida por `tests/corpus.rs` y `examples/corpus.rs` (se incluye con `include!`).

/// Un número que debe ocultarse: su tipo esperado y su posición en el texto limpio.
struct Esperado {
    codigo: String,
    inicio: usize,
    fin: usize,
}

/// Quita las marcas `{{TIPO:valor}}` y devuelve el texto limpio con lo esperado.
fn quitar_marcas(marcado: &str) -> (String, Vec<Esperado>) {
    let mut limpio = String::new();
    let mut esperados = Vec::new();
    let mut resto = marcado;
    while let Some(i) = resto.find("{{") {
        limpio.push_str(&resto[..i]);
        let despues = &resto[i + 2..];
        let fin = despues.find("}}").expect("marca sin cerrar");
        let (codigo, valor) = despues[..fin].split_once(':').expect("marca sin ':'");
        let inicio = limpio.len();
        limpio.push_str(valor);
        esperados.push(Esperado {
            codigo: codigo.to_string(),
            inicio,
            fin: limpio.len(),
        });
        resto = &despues[fin + 2..];
    }
    limpio.push_str(resto);
    (limpio, esperados)
}

#[derive(Default)]
struct Medida {
    documentos: usize,
    esperados: usize,
    detectados: usize,
    tipo_distinto: usize,
    falsos_positivos: usize,
    detalles: Vec<String>,
}

fn medir(nombre: &str, contenido: &str, detector: &latam_pii::Detector) -> Medida {
    let mut m = Medida::default();
    // En Windows git puede dejar los archivos con CRLF, y no se separarían.
    let contenido = contenido.replace("\r\n", "\n");
    for doc in contenido.split("\n---\n") {
        m.documentos += 1;
        let (texto, esperados) = quitar_marcas(doc);
        let hallados = detector.detect(&texto);
        let oculto = detector.redact(&texto).text;
        m.esperados += esperados.len();
        for e in &esperados {
            let valor = &texto[e.inicio..e.fin];
            let cubre = hallados
                .iter()
                .find(|f| f.start <= e.inicio && f.end >= e.fin);
            // Una fuga es que el valor siga visible en el texto oculto.
            let digitos: String = valor.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            let visible = oculto
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
                .contains(&digitos);
            match cubre {
                Some(f) if !visible => {
                    m.detectados += 1;
                    if f.kind.code() != e.codigo {
                        m.tipo_distinto += 1;
                        m.detalles.push(format!(
                            "{nombre}: {valor:?} esperado {} y salió {}",
                            e.codigo,
                            f.kind.code()
                        ));
                    }
                }
                _ => m.detalles.push(format!("{nombre}: FUGA {} {valor:?}", e.codigo)),
            }
        }
        for f in &hallados {
            let marcado = esperados
                .iter()
                .any(|e| f.start < e.fin && e.inicio < f.end);
            if !marcado {
                m.falsos_positivos += 1;
                m.detalles.push(format!(
                    "{nombre}: FALSO POSITIVO {} {:?}",
                    f.kind.code(),
                    f.text
                ));
            }
        }
    }
    m
}

const CORPUS: &[(&str, &str)] = &[
    ("correos", include_str!("correos.txt")),
    ("chats", include_str!("chats.txt")),
    ("formularios", include_str!("formularios.txt")),
    ("voz", include_str!("voz.txt")),
    ("ocr", include_str!("ocr.txt")),
    ("erratas", include_str!("erratas.txt")),
    ("negativos", include_str!("negativos.txt")),
];

fn tabla(medidas: &[(&str, Medida)]) -> String {
    let mut s = String::from(
        "tipo          docs  números  ocultados  fugas  tipo distinto  falsos positivos\n",
    );
    for (n, m) in medidas {
        s.push_str(&format!(
            "{:<12} {:>5} {:>8} {:>10} {:>6} {:>14} {:>17}\n",
            n,
            m.documentos,
            m.esperados,
            m.detectados,
            m.esperados - m.detectados,
            m.tipo_distinto,
            m.falsos_positivos
        ));
    }
    s
}
