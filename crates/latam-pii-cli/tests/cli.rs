//! Pruebas del comando de consola. Todos los números son inventados.

use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &str) -> (String, String, i32) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_latam-pii"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("no se pudo ejecutar latam-pii");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn redact_desde_la_entrada_estandar() {
    let (out, _, code) = run(&["redact"], "Mi DNI es 12345678\n");
    assert_eq!(code, 0);
    assert_eq!(out, "Mi DNI es [PE_DNI_1]\n");
}

#[test]
fn redact_y_restore_con_vault() {
    let dir = std::env::temp_dir().join(format!("latam-pii-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.json");
    let vault = vault.to_str().unwrap();
    let original = "RUC 20123456786 y DNI 12345678";
    let (oculto, _, code) = run(&["redact", "--vault-out", vault], original);
    assert_eq!(code, 0);
    assert_eq!(oculto, "RUC [PE_RUC_1] y DNI [PE_DNI_1]");
    let (restaurado, _, code) = run(&["restore", "--vault", vault], &oculto);
    assert_eq!(code, 0);
    assert_eq!(restaurado, original);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn detect_en_json() {
    let (out, _, code) = run(
        &["detect", "--json", "--countries", "pe"],
        "RUC 20123456786",
    );
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v[0]["kind"], "PE_RUC");
    assert_eq!(v[0]["checksum_valid"], true);
}

#[test]
fn estilos_y_errores() {
    let (out, _, _) = run(&["redact", "--style", "mask"], "RUC 20123456786");
    assert_eq!(out, "RUC ***********");
    let (_, err, code) = run(&["redact", "--countries", "xx"], "");
    assert_eq!(code, 2);
    assert!(err.contains("país no soportado"));
    let (_, err, code) = run(&["restore"], "");
    assert_eq!(code, 2);
    assert!(err.contains("--vault"));
}

#[test]
fn kinds_lista_los_tipos() {
    let (out, _, code) = run(&["kinds", "--countries", "pe"], "");
    assert_eq!(code, 0);
    assert!(out.contains("PE_RUC") && out.contains("PE_DNI") && out.contains("PE_CE"));
}

#[test]
fn restore_avisa_marcadores_desconocidos() {
    let dir = std::env::temp_dir().join(format!("latam-pii-cli-av-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.json");
    let vault = vault.to_str().unwrap();
    run(&["redact", "--vault-out", vault], "DNI 12345678");
    let (out, err, code) = run(&["restore", "--vault", vault], "[ pe_dni_1 ] y [PE_DNI_9]");
    assert_eq!(code, 0);
    assert_eq!(out, "12345678 y [PE_DNI_9]");
    assert!(err.contains("[PE_DNI_9]"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
