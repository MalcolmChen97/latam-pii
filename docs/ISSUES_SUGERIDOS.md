# Issues sugeridos para contribuidores

Textos listos para copiar como issues cuando el repositorio sea público. Cada país nuevo es una primera contribución pequeña: sigue los pasos de [CONTRIBUTING.md](../CONTRIBUTING.md) y usa la plantilla «Agregar un país o documento».

Donde dice «python-stdnum» hay una implementación independiente que sirve para generar casos de prueba con `scripts/gen_fixtures.py`. Donde no existe, el issue pide primero una fuente oficial. Los detalles de cada documento deben confirmarse con esa fuente antes de escribir código.

Etiquetas sugeridas: `nuevo país` y `good first issue`.

---

## Uruguay: RUT y cédula de identidad

- **RUT:** tiene módulo en python-stdnum (`stdnum.uy.rut`).
- **Cédula de identidad:** tiene dígito verificador; python-stdnum no la cubre, así que hace falta una fuente oficial (Dirección Nacional de Identificación Civil) para el algoritmo.
- Palabras de contexto posibles: «RUT», «C.I.», «cédula».

## Paraguay: RUC y cédula de identidad

- **RUC:** tiene módulo en python-stdnum (`stdnum.py.ruc`).
- **Cédula de identidad:** buscar si tiene dígito verificador; si no, detectarla solo con contexto («C.I.», «cédula»).

## Bolivia: cédula de identidad y NIT

- python-stdnum no cubre Bolivia. Hace falta una fuente oficial (SEGIP para la cédula, Servicio de Impuestos Nacionales para el NIT).
- Si no tienen dígito verificador, se detectan solo con contexto.

## Guatemala: NIT y DPI (CUI)

- **NIT:** tiene módulo en python-stdnum (`stdnum.gt.nit`); el verificador puede ser un dígito o K.
- **DPI / CUI:** buscar fuente oficial (RENAP) para su formato y verificador.

## Costa Rica: cédula física y jurídica

- python-stdnum tiene `stdnum.cr.cpf` (física), `stdnum.cr.cpj` (jurídica) y `stdnum.cr.cr` (residentes).
- Revisar los formatos con guiones habituales (por ejemplo, con ceros a la izquierda).

## República Dominicana: cédula y RNC

- python-stdnum tiene `stdnum.do.cedula` y `stdnum.do.rnc`.

## El Salvador: NIT y DUI

- **NIT:** tiene módulo en python-stdnum (`stdnum.sv.nit`).
- **DUI:** buscar fuente oficial (Registro Nacional de las Personas Naturales) para su verificador.

## Cuba: número de identidad

- python-stdnum tiene `stdnum.cu.ni`.

## Honduras, Nicaragua y Panamá

- python-stdnum no los cubre. Buscar fuentes oficiales para la cédula o DNI de cada país y, si no hay verificador, detectarlos con contexto.

---

## Otros documentos de países ya soportados

- **Perú:** pasaporte; confirmar la longitud del carné de extranjería (hoy se aceptan 8 a 12 dígitos con contexto).
- **Brasil:** RG, CNH y PIS/PASEP.
- **México:** NSS (número de seguridad social del IMSS).
- **Argentina:** CBU (python-stdnum tiene `stdnum.ar.cbu`).

## Mejoras del núcleo

- Detectar números partidos en varias líneas o con espacios en lugar de puntos.
- Aceptar dígitos de ancho completo (`１２３４５６７８`) normalizándolos antes de buscar.
- Medir el rendimiento con `criterion` y publicar los resultados.
