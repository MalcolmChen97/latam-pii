# Cómo contribuir / Contributing

Gracias por ayudar. El aporte más útil es **agregar un país o un documento**. En [docs/ISSUES_SUGERIDOS.md](docs/ISSUES_SUGERIDOS.md) hay una lista de países y documentos pendientes.

## Ramas

- `main`: versiones que funcionan.
- `qa`: versiones en prueba antes de pasar a `main`.
- `develop`: integración del trabajo diario.

Crea tu rama desde `develop` (`feature/pais-ec`, `fix/ruc-prefijo`…) y abre el PR hacia `develop`.

## Agregar un país

1. Agrega el país y sus documentos en `crates/latam-pii/src/kind.rs` (`Country`, `Country::ALL`, `IdKind`, códigos y nombres) y súmalo a la prueba `all_incluye_cada_pais_y_sus_tipos`.
2. Escribe el algoritmo del dígito verificador en `crates/latam-pii/src/checksum.rs`, con un comentario que cite la fuente.
3. Crea `crates/latam-pii/src/countries/<codigo>.rs` con sus reconocedores: patrón, palabras de contexto (en minúsculas y sin tildes) y validación. Si el documento no tiene dígito verificador, marca `needs_context: true`.
4. Regístralo en `crates/latam-pii/src/countries/mod.rs`.
5. Agrega casos generados con python-stdnum en `scripts/gen_fixtures.py`, si stdnum cubre ese documento.
6. Escribe pruebas en `crates/latam-pii/tests/<pais>.rs`: válidos, dígito incorrecto, sin contexto, pegado a otros dígitos y una ida y vuelta de ocultar y restaurar.
7. Actualiza la tabla del README.

## Reglas

- **Nunca uses documentos reales** de personas o empresas, ni en pruebas ni en ejemplos. Inventa los números o genéralos.
- Cita una fuente oficial o una implementación reconocida para cada algoritmo.
- Antes del PR: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace`.

---

**English:** branch from `develop`, open the PR against `develop`. To add a country, follow the steps above (kind, checksum, recognizer file, registration, fixtures, tests, README). Never use real people's or companies' ID numbers; cite a source for every algorithm; run fmt, clippy and tests before opening the PR.
