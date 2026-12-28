# Cómo contribuir / Contributing

Gracias por ayudar. El aporte más útil es **agregar un país o un documento**. Cada país pendiente tiene su issue lista en [docs/issues](docs/issues/README.md); otras ideas están en [docs/ISSUES_SUGERIDOS.md](docs/ISSUES_SUGERIDOS.md).

## Antes de empezar

```bash
git clone https://github.com/roimerbautista/latam-pii
cd latam-pii
cargo test --workspace        # debe pasar todo antes de tocar nada
```

Necesitas Rust estable. Para regenerar los casos de prueba también necesitas Python con `pip install python-stdnum==2.2`.

## Ramas

- `main`: versiones que funcionan.
- `qa`: versiones en prueba antes de pasar a `main`.
- `develop`: integración del trabajo diario.

Crea tu rama desde `develop` (`feature/pais-uy`, `fix/ruc-prefijo`…) y abre el PR hacia `develop`.

## Agregar un país

Usaremos Uruguay (`UY`) como ejemplo. Los nombres y números son ilustrativos.

### 1. Registrar el país y sus documentos

En `crates/latam-pii/src/kind.rs`:

- Agrega `UY` al enum `Country`, a `Country::ALL`, a `code()` y a `kinds()`.
- Agrega cada documento a `IdKind` (por ejemplo `UyRut`, con `#[cfg_attr(feature = "serde", serde(rename = "UY_RUT"))]`) y complétalo en `code()`, `country()` y `name_es()`.
- Suma `"UY"` a la lista de la prueba `all_incluye_cada_pais_y_sus_tipos` y actualiza el total.
- Si el documento **no** tiene dígito verificador, agrégalo a `IdKind::has_check_digit` en `src/validate.rs`.

### 2. Escribir el dígito verificador

En `crates/latam-pii/src/checksum.rs`, una función pública que recibe el número compactado (solo dígitos y letras, en mayúsculas) y devuelve `bool`. Cita la fuente en el comentario:

```rust
/// RUT de Uruguay. Fuente: <enlace a la fuente oficial o a python-stdnum>.
pub fn uy_rut(n: &str) -> bool {
    if n.len() != 12 {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    // ... cálculo del verificador ...
    true
}
```

### 3. Crear el reconocedor

Crea `crates/latam-pii/src/countries/uy.rs`:

```rust
//! Uruguay: RUT.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

// Palabras clave en minúsculas y sin tildes.
const RUT_CONTEXT: &[&str] = &["rut", "registro unico tributario"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![Recognizer::new(
        IdKind::UyRut,
        r"[0-9]{12}", // usa [0-9], no \d (que acepta dígitos Unicode)
        RUT_CONTEXT,
        |_raw, compact| {
            checksum::uy_rut(compact).then_some(Check {
                checksum: true,       // el verificador se comprobó
                formatted: false,     // true si trae los separadores oficiales
                needs_context: false, // true si no hay verificador o es fácil acertar por azar
            })
        },
    )]
}
```

Y regístralo en `crates/latam-pii/src/countries/mod.rs` (`mod uy;` y `Country::UY => uy::recognizers()`).

Cómo elegir `needs_context`:

- **Sin dígito verificador** (como el DNI de Perú): siempre `true`.
- **Con verificador de un solo dígito** y sin formato distintivo: un número cualquiera pasa por azar alrededor de 1 de cada 10 veces, así que conviene `true` salvo que venga con su formato oficial (guion, puntos).
- **Con dos dígitos verificadores o un formato muy distintivo** (CPF, CURP): `false`.

### 4. Generar casos de prueba

Si python-stdnum cubre el documento, agrega una función a `scripts/gen_fixtures.py` que escriba `crates/latam-pii/tests/fixtures/uy_rut.csv` con números válidos e inválidos, y corre `python3 scripts/gen_fixtures.py`. Los demás archivos de casos no deben cambiar.

### 5. Escribir las pruebas

Crea `crates/latam-pii/tests/uy.rs`. Usa como modelo `tests/peru.rs` o `tests/chile.rs`. Como mínimo:

- El algoritmo coincide con los casos de python-stdnum (si existen).
- Un número válido se detecta (con y sin formato).
- Un número con el dígito equivocado no se detecta.
- Sin contexto no se detecta, si el documento lo exige.
- Pegado a otros dígitos no se detecta.
- Ida y vuelta: `redact` y luego `vault.restore` devuelven el texto original.

Si agregas un país, actualiza también la lista de países esperados en `bindings/python/tests/test_latam_pii.py` y `bindings/js/test/latam_pii.test.mjs`.

### 6. Documentar

Agrega los documentos a la tabla del README (en español y en inglés) y a `CHANGELOG.md`.

## Antes del PR

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Reglas

- **Nunca uses documentos reales** de personas o empresas, ni en pruebas, ni en ejemplos, ni en issues. Inventa los números o genéralos.
- Cita una fuente oficial o una implementación reconocida para cada algoritmo.
- Prefiere ocultar de más a dejar pasar un documento, pero sin convertir cualquier número en un falso positivo: para eso está el contexto.

---

**English:** branch from `develop` and open the PR against `develop`. To add a country: register it in `kind.rs`, write the check digit in `checksum.rs`, add a recognizer file under `countries/` and register it, generate fixtures with python-stdnum when available, add tests modelled on `tests/peru.rs`, and update the README and CHANGELOG. Never use real people's or companies' ID numbers; cite a source for every algorithm; run fmt, clippy and tests before opening the PR.
