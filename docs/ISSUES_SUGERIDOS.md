# Issues sugeridos para contribuidores

Ideas de contribución que no son países nuevos, para abrir como issues cuando el repositorio sea público.

---

## Países pendientes

Cada país tiene su issue lista en [docs/issues](issues/README.md): Uruguay, Paraguay, Bolivia, Guatemala, Costa Rica, República Dominicana, El Salvador, Cuba, Honduras, Nicaragua y Panamá. `scripts/crear_issues.sh` las crea en GitHub.

---

## Otros documentos de países ya soportados

- **Perú:** pasaporte; refinar el carné de extranjería (hoy se aceptan 8 a 12 caracteres alfanuméricos con contexto) con la fuente oficial de Migraciones y Cancillería.
- **Brasil:** RG, CNH y PIS/PASEP.
- **México:** NSS (número de seguridad social del IMSS).
- **Argentina:** CBU (python-stdnum tiene `stdnum.ar.cbu`).

## Mejoras del núcleo

- Detectar números partidos en varias líneas o con espacios en lugar de puntos.
- Aceptar dígitos de ancho completo (`１２３４５６７８`) normalizándolos antes de buscar.
- Medir el rendimiento con `criterion` y publicar los resultados.
