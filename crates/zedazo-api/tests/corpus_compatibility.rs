//! W3-T2: corpus sintéticos y compatibilidad vCard (Proton/Google/Apple, 3.0/4.0).
//!
//! Corpus generado de forma determinista en runtime (semilla fija), sin
//! ficheros grandes ni PII real en el repositorio.

use std::fmt::Write as _;
use std::path::Path;

use tempfile::tempdir;
use zedazo_core::application::cribar;

#[derive(Clone, Copy, Debug)]
enum Source {
    Proton,
    Google,
    Apple,
}

impl Source {
    fn prodid(self) -> &'static str {
        match self {
            Source::Proton => "PRODID:-//Proton AG//Proton Contacts//ES",
            Source::Google => "PRODID:-//Google Inc//Google Contacts 1.0//EN",
            Source::Apple => "PRODID:-//Apple Inc.//macOS 14.0//EN",
        }
    }

    fn uid_prefix(self) -> &'static str {
        match self {
            Source::Proton => "proton-",
            Source::Google => "google-",
            Source::Apple => "apple-",
        }
    }
}

/// Genera un VCF determinista con `n` contactos únicos y `dups` duplicados.
fn generate_vcf(n: usize, dups: usize, source: Source, version: &str) -> String {
    let mut out = String::with_capacity(n * 220);

    for i in 0..n {
        let uid = format!("{}{:07}", source.uid_prefix(), i);
        let fnv = format!("Contacto {:05} Apellido{}", i, i % 100);
        let email = format!("user{i:07}@example.test");
        let tel = format!("+34600{:06}", i % 1_000_000);
        let _ = writeln!(out, "BEGIN:VCARD");
        let _ = writeln!(out, "VERSION:{version}");
        let _ = writeln!(out, "{}", source.prodid());
        let _ = writeln!(out, "UID:{uid}");
        let _ = writeln!(out, "FN:{fnv}");
        let _ = writeln!(out, "N:Apellido{};Contacto {:05};;;", i % 100, i);
        let _ = writeln!(out, "EMAIL;TYPE=INTERNET:{email}");
        let _ = writeln!(out, "TEL;TYPE=CELL:{tel}");
        let _ = writeln!(out, "ORG:Empresa {};", i % 25);
        let _ = writeln!(out, "END:VCARD");
    }

    // Duplicados: mismo FN+EMAIL que un contacto ya existente, UID distinto y
    // sufijo para forzar detección por identidad (D2: misma FN+email/tel).
    for d in 0..dups {
        let i = d % n.max(1);
        let uid = format!("{}{:07}-dup", source.uid_prefix(), i);
        let fnv = format!("Contacto {:05} Apellido{}", i, i % 100);
        let email = format!("user{i:07}@example.test");
        let _ = writeln!(out, "BEGIN:VCARD");
        let _ = writeln!(out, "VERSION:{version}");
        let _ = writeln!(out, "UID:{uid}");
        let _ = writeln!(out, "FN:{fnv}");
        let _ = writeln!(out, "EMAIL;TYPE=INTERNET:{email}");
        let _ = writeln!(out, "END:VCARD");
    }

    out
}

fn run_pipeline(input: &Path, out_dir: &Path) -> (usize, String) {
    let out_vcf = out_dir.join("output.vcf");
    let audit = out_dir.join("audit.tsv");
    let (stats, _contacts) = cribar::execute(
        input,
        Some(&out_vcf),
        Some(&audit),
        None,
        "auto",
        false,
        false,
        true,
    )
    .expect("pipeline");
    let total = stats.total_entrada;
    let out = std::fs::read_to_string(&out_vcf).expect("output.vcf");
    (total, out)
}

#[test]
fn corpus_10k_three_sources_vcard4() {
    let dir = tempdir().unwrap();
    let total_contacts = 10_000;
    let per_source = total_contacts / 3;
    let dups = 200;

    let mut combined = String::new();
    for source in [Source::Proton, Source::Google, Source::Apple] {
        combined.push_str(&generate_vcf(per_source, dups / 3, source, "4.0"));
    }

    let input = dir.path().join("corpus10k.vcf");
    std::fs::write(&input, combined.as_bytes()).unwrap();

    let (parsed, out_vcf) = run_pipeline(&input, dir.path());
    assert_eq!(
        parsed,
        per_source * 3 + (dups / 3) * 3,
        "total_entrada debe incluir duplicados"
    );
    assert!(out_vcf.contains("BEGIN:VCARD"));
    assert!(out_vcf.contains("VERSION:4.0"));

    // Roundtrip: el VCF exportado vuelve a parsear sin error (desplegar pliegues).
    let unfolded = zedazo_core::infrastructure::parser::unfold(&out_vcf);
    let reparsed = zedazo_core::infrastructure::parser::parse_vcards(&unfolded).unwrap();
    assert!(!reparsed.is_empty(), "export debe contener contactos");
}

#[test]
fn corpus_vcard3_is_adapted() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("corpus3.vcf");
    std::fs::write(
        &input,
        generate_vcf(2_000, 50, Source::Google, "3.0").as_bytes(),
    )
    .unwrap();

    let (parsed, out_vcf) = run_pipeline(&input, dir.path());
    assert_eq!(parsed, 2_050);
    // v3 se adapta a salida v4 canónica.
    assert!(out_vcf.contains("VERSION:4.0"));
}

#[test]
fn corpus_iso_8859_1_is_transcoded_to_utf8() {
    let dir = tempdir().unwrap();
    let body = "BEGIN:VCARD\nVERSION:4.0\nUID:iso-1\nFN:Jose Muñoz\nN:Muñoz;Jose;;;\nEMAIL:jose@example.test\nEND:VCARD\n";
    // Codificar "Muñoz" en ISO-8859-1 (0xF1 = ñ).
    let latin1: Vec<u8> = body
        .chars()
        .flat_map(|c| {
            if c == 'ñ' {
                vec![0xF1u8]
            } else {
                c.to_string().into_bytes()
            }
        })
        .collect();
    let input = dir.path().join("latin1.vcf");
    std::fs::write(&input, latin1).unwrap();

    let (parsed, out_vcf) = run_pipeline(&input, dir.path());
    assert_eq!(parsed, 1);
    assert!(
        out_vcf.contains("Muñoz"),
        "salida debe ser UTF-8 con ñ: {}",
        &out_vcf[..out_vcf.len().min(200)]
    );
}

#[test]
fn corpus_windows_1252_euro_sign() {
    let dir = tempdir().unwrap();
    let body =
        "BEGIN:VCARD\nVERSION:4.0\nUID:cp1252-1\nFN:Precio 10€\nEMAIL:precio@example.test\nEND:VCARD\n";
    // 0x80 = € en Windows-1252.
    let cp1252: Vec<u8> = body
        .chars()
        .flat_map(|c| {
            if c == '€' {
                vec![0x80u8]
            } else {
                c.to_string().into_bytes()
            }
        })
        .collect();
    let input = dir.path().join("cp1252.vcf");
    std::fs::write(&input, cp1252).unwrap();

    let (parsed, out_vcf) = run_pipeline(&input, dir.path());
    assert_eq!(parsed, 1);
    assert!(out_vcf.contains('€'), "salida debe contener € UTF-8");
}

/// Corpus 40k (coste alto en debug): ejecutar en release.
#[test]
#[ignore = "corpus 40k: ejecutar con --release (verde en release-build)"]
fn corpus_40k_parse_and_export() {
    let dir = tempdir().unwrap();
    let per_source = 13_333;
    let dups = 400;
    let mut combined = String::new();
    for source in [Source::Proton, Source::Google, Source::Apple] {
        combined.push_str(&generate_vcf(per_source, dups / 3, source, "4.0"));
    }
    let input = dir.path().join("corpus40k.vcf");
    std::fs::write(&input, combined.as_bytes()).unwrap();

    let (parsed, out_vcf) = run_pipeline(&input, dir.path());
    assert_eq!(parsed, per_source * 3 + (dups / 3) * 3);
    let unfolded = zedazo_core::infrastructure::parser::unfold(&out_vcf);
    let reparsed = zedazo_core::infrastructure::parser::parse_vcards(&unfolded).unwrap();
    assert!(!reparsed.is_empty());
}
