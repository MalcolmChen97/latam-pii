# Corpus de prueba

Textos realistas pero **ficticios**: los nombres son inventados y los números
salen de `scripts/gen_fixtures.py` (semilla fija), no de personas reales.

Cada archivo es un tipo de documento. Los documentos se separan con una línea
`---`. Cada número que debe ocultarse está marcado así:

    {{PE_DNI:50690972}}

El test `tests/corpus.rs` quita las marcas, pasa el texto por el detector y mide,
por tipo de documento:

- **fugas**: números marcados que quedaron visibles después de ocultar (debe ser 0);
- **falsos positivos**: cosas ocultadas que no estaban marcadas (debe ser 0);
- **tipo distinto**: números ocultados con otro tipo de documento (se informa).

`erratas.txt` trae documentos con el dígito verificador mal escrito junto a su palabra clave: también deben ocultarse.

`negativos.txt` no tiene marcas: es texto con muchos números que no son
documentos (teléfonos, montos, pedidos, fechas).

Para ver la tabla: `cargo run -p latam-pii --example corpus`.
