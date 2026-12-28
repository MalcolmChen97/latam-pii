//! `latam-pii`: detecta, oculta y restaura documentos de identidad en archivos de texto.

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use latam_pii::{Country, Detector, IdKind, Style, Vault};

const HELP: &str = "\
latam-pii — detecta y oculta documentos de identidad latinoamericanos
           detect and redact Latin American ID numbers

USO / USAGE:
  latam-pii detect  [ARCHIVO] [--countries pe] [--json]
  latam-pii redact  [ARCHIVO] [--countries pe] [--style placeholder|label|mask] [--vault-out VAULT.json] [--json]
  latam-pii restore [ARCHIVO] --vault VAULT.json
  latam-pii kinds

Sin ARCHIVO (o con -) lee de la entrada estándar. / Without FILE (or with -) reads stdin.

OPCIONES / OPTIONS:
  --countries LISTA   Países separados por coma, en orden de prioridad (por defecto, todos).
  --style ESTILO      placeholder: [PE_DNI_1], reversible (por defecto)
                      label:       [PE_DNI], no reversible
                      mask:        ********, no reversible
  --vault-out RUTA    Guarda los valores originales para restaurarlos luego.
                      Ese archivo contiene datos personales: trátalo como el texto original.
  --vault RUTA        Archivo creado con --vault-out.
  --min-confidence N  Confianza mínima entre 0 y 1 (por defecto 0.5).
  --json              Salida en JSON.
  -h, --help          Muestra esta ayuda.
";

struct Args {
    command: String,
    input: Option<String>,
    countries: Option<Vec<Country>>,
    style: Style,
    vault_out: Option<String>,
    vault: Option<String>,
    min_confidence: Option<f32>,
    json: bool,
}

fn parse(mut raw: impl Iterator<Item = String>) -> Result<Args, String> {
    let command = raw.next().ok_or_else(|| HELP.to_string())?;
    if command == "-h" || command == "--help" {
        return Err(HELP.to_string());
    }
    let mut args = Args {
        command,
        input: None,
        countries: None,
        style: Style::Placeholder,
        vault_out: None,
        vault: None,
        min_confidence: None,
        json: false,
    };
    while let Some(a) = raw.next() {
        let mut value = |name: &str| raw.next().ok_or(format!("falta el valor de {name}"));
        match a.as_str() {
            "-h" | "--help" => return Err(HELP.to_string()),
            "--json" => args.json = true,
            "--countries" => {
                let list = value("--countries")?;
                let mut out = Vec::new();
                for code in list.split(',').filter(|c| !c.trim().is_empty()) {
                    out.push(Country::from_code(code).ok_or(format!("país no soportado: {code}"))?);
                }
                args.countries = Some(out);
            }
            "--style" => {
                args.style = match value("--style")?.as_str() {
                    "placeholder" => Style::Placeholder,
                    "label" => Style::Label,
                    "mask" => Style::Mask,
                    other => return Err(format!("estilo desconocido: {other}")),
                }
            }
            "--vault-out" => args.vault_out = Some(value("--vault-out")?),
            "--vault" => args.vault = Some(value("--vault")?),
            "--min-confidence" => {
                let v = value("--min-confidence")?;
                args.min_confidence = Some(v.parse().map_err(|_| format!("número inválido: {v}"))?);
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("opción desconocida: {other}\n\n{HELP}"))
            }
            other => {
                if args.input.replace(other.to_string()).is_some() {
                    return Err("solo se acepta un archivo de entrada".into());
                }
            }
        }
    }
    Ok(args)
}

fn read_input(path: &Option<String>) -> Result<String, String> {
    match path.as_deref() {
        None | Some("-") => {
            let mut s = String::new();
            io::stdin()
                .read_to_string(&mut s)
                .map_err(|e| format!("no se pudo leer la entrada estándar: {e}"))?;
            Ok(s)
        }
        Some(p) => fs::read_to_string(p).map_err(|e| format!("no se pudo leer {p}: {e}")),
    }
}

fn run(args: Args) -> Result<(), String> {
    let mut builder = Detector::builder();
    if let Some(c) = args.countries.clone() {
        builder = builder.countries(c);
    }
    if let Some(m) = args.min_confidence {
        builder = builder.min_confidence(m);
    }
    let detector = builder.build();
    let mut out = io::stdout().lock();
    let write_err = |e: io::Error| format!("no se pudo escribir la salida: {e}");

    match args.command.as_str() {
        "detect" => {
            let text = read_input(&args.input)?;
            let findings = detector.detect(&text);
            if args.json {
                let json = serde_json::to_string_pretty(&findings).map_err(|e| e.to_string())?;
                writeln!(out, "{json}").map_err(write_err)?;
            } else {
                for f in &findings {
                    let (line, col) = line_col(&text, f.start);
                    writeln!(
                        out,
                        "{line}:{col}\t{}\t{}\tconfianza={:.2}\tverificado={}",
                        f.kind,
                        f.text,
                        f.confidence,
                        if f.checksum_valid { "sí" } else { "no" }
                    )
                    .map_err(write_err)?;
                }
                eprintln!("{} documento(s) encontrado(s).", findings.len());
            }
        }
        "redact" => {
            let text = read_input(&args.input)?;
            let r = detector.redact_with(&text, args.style);
            if let Some(path) = &args.vault_out {
                if args.style != Style::Placeholder {
                    return Err("--vault-out solo sirve con --style placeholder".into());
                }
                let json = serde_json::to_string_pretty(&r.vault).map_err(|e| e.to_string())?;
                fs::write(path, json).map_err(|e| format!("no se pudo escribir {path}: {e}"))?;
            }
            if args.json {
                let json = serde_json::to_string_pretty(&serde_json::json!({
                    "text": r.text,
                    "findings": r.findings,
                }))
                .map_err(|e| e.to_string())?;
                writeln!(out, "{json}").map_err(write_err)?;
            } else {
                write!(out, "{}", r.text).map_err(write_err)?;
            }
        }
        "restore" => {
            let path = args
                .vault
                .as_ref()
                .ok_or("restore necesita --vault ARCHIVO")?;
            let raw =
                fs::read_to_string(path).map_err(|e| format!("no se pudo leer {path}: {e}"))?;
            let vault: Vault = serde_json::from_str(&raw)
                .map_err(|e| format!("{path} no es un vault válido: {e}"))?;
            let text = read_input(&args.input)?;
            write!(out, "{}", vault.restore(&text)).map_err(write_err)?;
            let unknown = vault.unknown_placeholders(&text);
            if !unknown.is_empty() {
                eprintln!(
                    "Aviso: {} marcador(es) sin valor en el vault: {}",
                    unknown.len(),
                    unknown.join(", ")
                );
            }
        }
        "kinds" => {
            for kind in detector.kinds() {
                writeln!(out, "{}\t{}", kind, kind_name(kind)).map_err(write_err)?;
            }
        }
        other => return Err(format!("comando desconocido: {other}\n\n{HELP}")),
    }
    Ok(())
}

fn kind_name(kind: IdKind) -> &'static str {
    kind.name_es()
}

fn line_col(text: &str, byte: usize) -> (usize, usize) {
    let before = &text[..byte];
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, col)
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1)).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            let help = msg == HELP;
            eprintln!("{msg}");
            if help {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
    }
}
