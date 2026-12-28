<!-- título: [República Dominicana] Agregar Cédula de identidad y electoral y RNC -->
<!-- etiquetas: nuevo país, good first issue -->

## Qué falta

`latam-pii` todavía no reconoce estos documentos de **República Dominicana** (código de país `DO`):

- `DO_CEDULA`: Cédula de identidad y electoral
- `DO_RNC`: RNC

## Qué se sabe

- **Cédula de identidad y electoral:** python-stdnum tiene `stdnum.do.cedula`.
- **RNC:** python-stdnum tiene `stdnum.do.rnc`.

Antes de escribir el algoritmo, confirma el formato y el dígito verificador con una fuente oficial o una implementación reconocida, y cítala en un comentario del código.

## Cómo hacerlo

Sigue la guía de [CONTRIBUTING.md](../../CONTRIBUTING.md#agregar-un-país). En resumen:

1. En `crates/latam-pii/src/kind.rs`, agrega `Country::DO` (también en `Country::ALL` y en la prueba `all_incluye_cada_pais_y_sus_tipos`) y los tipos `DO_CEDULA`, `DO_RNC`.
2. Si el documento tiene dígito verificador, escribe la función en `crates/latam-pii/src/checksum.rs`.
3. Crea `crates/latam-pii/src/countries/do.rs` con un reconocedor por documento y regístralo en `countries/mod.rs`. Si no hay dígito verificador, marca `needs_context: true`.
4. Si python-stdnum cubre el documento, agrega un generador en `scripts/gen_fixtures.py` y compara contra esos casos.
5. Escribe `crates/latam-pii/tests/do.rs`: números válidos, dígito incorrecto, sin contexto, pegado a otros dígitos y una ida y vuelta de ocultar y restaurar.
6. Agrega los documentos a la tabla del README y a `CHANGELOG.md`.

## Listo cuando

- [ ] `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace` pasan.
- [ ] Cada algoritmo cita su fuente.
- [ ] Todos los números de pruebas son inventados o generados.
- [ ] El README menciona los documentos nuevos.

¿Dudas? Comenta aquí y te ayudamos. / Questions? Comment here and we will help.
