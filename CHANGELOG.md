# Cambios / Changelog

## [Sin publicar]

### Agregado
- Núcleo de detección con validación de dígito verificador, palabras de contexto y confianza.
- Ocultar con marcadores reversibles (`[PE_DNI_1]`), etiqueta o máscara, y restaurar la respuesta del modelo.
- Documentos: Perú (RUC, DNI, carné de extranjería), Brasil (CPF, CNPJ también alfanumérico), México (CURP, RFC), Colombia (NIT, cédula), Argentina (CUIT/CUIL, DNI), Chile (RUT/RUN), Ecuador (cédula, RUC) y Venezuela (RIF, cédula).
- `is_valid(tipo, valor)` para validar un número suelto (también en Python y JavaScript).
- Comando de consola `latam-pii` (detect, redact, restore, kinds).
- Paquete de Python (PyO3) y de JavaScript (WebAssembly).
- Reconocedor para Microsoft Presidio (`latam_pii.presidio.LatamPiiRecognizer`).
- Un RFC cuyo verificador no cuadra solo se detecta con una palabra clave cerca (evita confundirlo con códigos de lote).
- `restore` acepta marcadores en minúsculas o con espacios (`[ pe_dni_1 ]`), y `unknown_placeholders` lista los que no tienen valor; la consola avisa de ellos.
