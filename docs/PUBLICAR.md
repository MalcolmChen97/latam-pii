# Cómo publicar una versión

Guía para quien mantiene el proyecto. Cada paso que publica algo es manual a propósito.

## 1. Probar y subir por las ramas

1. Revisa `develop` y ábrele un PR hacia `qa`.
2. Prueba esa versión (pruebas, ejemplos y tus propios textos con números inventados).
3. Si todo va bien, fusiona `qa` en `main` con otro PR.
4. Crea la etiqueta en `main`: `git tag v0.1.0 && git push origin v0.1.0`.

## 2. Hacer público el repositorio (una sola vez)

1. **Settings > General > Danger Zone > Change visibility > Public.**
2. **Settings > Code security**: activa *Private vulnerability reporting*, que es el canal que indica `SECURITY.md`.
3. Crea las etiquetas que usan las plantillas de issues: `nuevo país`, `good first issue` y `error`.
4. Revisa el historial antes: todo lo que está en el repo se vuelve visible.

## 3. Publicar los paquetes

Los tres nombres (`latam-pii` en crates.io, PyPI y npm) estaban libres el 28 de diciembre de 2026.

### Rust (crates.io)

```bash
cargo login            # con tu token de crates.io
cargo publish -p latam-pii
cargo publish -p latam-pii-cli
```

### Python (PyPI)

```bash
cd bindings/python
pip install maturin
maturin publish        # te pide el token de PyPI
```

`maturin publish` sube la rueda de tu sistema operativo. Para Windows, macOS y Linux a la vez conviene un flujo de GitHub Actions con `PyO3/maturin-action` (pendiente).

### JavaScript (npm)

```bash
cd bindings/js
wasm-pack build --target bundler --out-dir pkg --out-name latam_pii
# wasm-pack usa el nombre del crate; cámbialo a "latam-pii" en pkg/package.json
npm publish ./pkg --access public
```

## 4. Después de publicar

- Actualiza `CHANGELOG.md` (mueve «Sin publicar» a `0.1.0` con la fecha).
- Cambia en el README la instalación desde git por `cargo add latam-pii`, `pip install latam-pii` y `npm install latam-pii`.
