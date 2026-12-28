//! Ejemplo: ocultar documentos antes de llamar a un modelo y restaurarlos después.
//!
//! cargo run -p latam-pii --example prompt

use latam_pii::{Country, Detector};

fn main() {
    let detector = Detector::builder().countries([Country::PE]).build();

    let mensaje =
        "Hola, soy cliente con DNI 12345678. Necesito la factura a nombre del RUC 20123456786.";
    let oculto = detector.redact(mensaje);
    println!("Al modelo:      {}", oculto.text);

    // Aquí llamarías a tu modelo con `oculto.text`. Simulamos su respuesta:
    let respuesta_del_modelo = "Listo, emití la factura al RUC [PE_RUC_1] para el DNI [PE_DNI_1].";
    println!("Del modelo:     {respuesta_del_modelo}");
    println!(
        "Para el usuario: {}",
        oculto.vault.restore(respuesta_del_modelo)
    );
}
