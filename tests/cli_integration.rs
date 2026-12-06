use std::collections::HashSet;
use std::process::{Command, Output};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use uuid::Uuid;

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rust-cripto"))
        .args(args)
        .output()
        .expect("falló al ejecutar el binario rust-cripto")
}

#[test]
fn help_and_version_succeed() {
    let help = run_cli(&["--help"]);
    assert!(help.status.success());
    let stdout = String::from_utf8(help.stdout).unwrap();
    assert!(stdout.contains("bytes"));
    assert!(stdout.contains("int"));
    assert!(stdout.contains("uuid"));

    let version = run_cli(&["--version"]);
    assert!(version.status.success());
    let version_out = String::from_utf8(version.stdout).unwrap();
    assert!(version_out.contains("rust-cripto"));
}

#[test]
fn bytes_default_and_formats() {
    // Por defecto: 32 bytes en hex minúsculas (64 caracteres)
    let default_out = run_cli(&["bytes"]);
    assert!(default_out.status.success());
    let hex_str = String::from_utf8(default_out.stdout).unwrap();
    let hex_line = hex_str.trim();
    assert_eq!(hex_line.len(), 64);
    assert!(
        hex_line
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );

    // hex-upper con longitud personalizada y count
    let upper_out = run_cli(&["bytes", "16", "-f", "hex-upper", "-c", "3"]);
    assert!(upper_out.status.success());
    let lines: Vec<String> = String::from_utf8(upper_out.stdout)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(lines.len(), 3);
    for line in &lines {
        assert_eq!(line.len(), 32);
        assert!(
            line.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())
        );
    }

    // base64 estándar
    let b64_out = run_cli(&["bytes", "24", "--format", "base64"]);
    assert!(b64_out.status.success());
    let decoded = STANDARD
        .decode(String::from_utf8(b64_out.stdout).unwrap().trim())
        .unwrap();
    assert_eq!(decoded.len(), 24);

    // base64-url sin padding
    let b64url_out = run_cli(&["bytes", "20", "--format", "base64-url"]);
    assert!(b64url_out.status.success());
    let raw_str = String::from_utf8(b64url_out.stdout).unwrap();
    let trimmed = raw_str.trim();
    assert!(!trimmed.contains('='));
    assert_eq!(URL_SAFE_NO_PAD.decode(trimmed).unwrap().len(), 20);

    // raw: exactamente count * length bytes sin saltos de línea adicionales
    let raw_out = run_cli(&["bytes", "12", "-f", "raw", "-c", "2"]);
    assert!(raw_out.status.success());
    assert_eq!(raw_out.stdout.len(), 24);
}

#[test]
fn int_ranges_negative_bounds_and_types() {
    let range_out = run_cli(&["int", "--min", "1", "--max", "100", "-c", "10"]);
    assert!(range_out.status.success());
    let stdout = String::from_utf8(range_out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 10);
    for line in lines {
        let value: u64 = line.parse().unwrap();
        assert!((1..=100).contains(&value));
    }

    // Límites negativos sin --type (debe inferir i64)
    let neg_out = run_cli(&["int", "--min", "-25", "--max", "-5", "-c", "5"]);
    assert!(neg_out.status.success());
    for line in String::from_utf8(neg_out.stdout).unwrap().lines() {
        let value: i64 = line.parse().unwrap();
        assert!((-25..=-5).contains(&value));
    }

    // Tipo explícito u8
    let u8_out = run_cli(&["int", "-t", "u8"]);
    assert!(u8_out.status.success());
    let parsed_u8: Result<u8, _> = String::from_utf8(u8_out.stdout).unwrap().trim().parse();
    assert!(parsed_u8.is_ok());
}

#[test]
fn uuid_v4_v7_and_formats() {
    // Por defecto: v4 hyphenated minúsculas
    let v4_out = run_cli(&["uuid", "-c", "5"]);
    assert!(v4_out.status.success());
    let stdout = String::from_utf8(v4_out.stdout).unwrap();
    let mut seen = HashSet::new();
    for line in stdout.lines() {
        assert_eq!(line.len(), 36);
        let parsed = Uuid::parse_str(line).unwrap();
        assert_eq!(parsed.get_version_num(), 4);
        assert!(seen.insert(parsed));
    }
    assert_eq!(seen.len(), 5);

    // v7 simple en mayúsculas
    let v7_out = run_cli(&["uuid", "-v", "v7", "-f", "simple", "--upper"]);
    assert!(v7_out.status.success());
    let v7_str = String::from_utf8(v7_out.stdout).unwrap();
    let v7_line = v7_str.trim();
    assert_eq!(v7_line.len(), 32);
    assert!(!v7_line.contains('-'));
    assert!(v7_line.chars().all(|c| !c.is_ascii_lowercase()));
    assert_eq!(Uuid::parse_str(v7_line).unwrap().get_version_num(), 7);

    // Formato URN
    let urn_out = run_cli(&["uuid", "-f", "urn"]);
    assert!(urn_out.status.success());
    let urn_str = String::from_utf8(urn_out.stdout).unwrap();
    let urn_line = urn_str.trim();
    assert!(urn_line.starts_with("urn:uuid:"));
    assert!(Uuid::parse_str(urn_line).is_ok());
}

#[test]
fn invalid_arguments_return_non_zero_exit_code() {
    // min > max
    let inverted = run_cli(&["int", "--min", "100", "--max", "10"]);
    assert!(!inverted.status.success());
    let stderr = String::from_utf8(inverted.stderr).unwrap();
    assert!(stderr.contains("Error:"));

    // Fuera de rango para u8
    let overflow = run_cli(&["int", "-t", "u8", "--max", "300"]);
    assert!(!overflow.status.success());
    let stderr = String::from_utf8(overflow.stderr).unwrap();
    assert!(stderr.contains("u8"));

    // bytes 0 rechazado por clap
    let zero_bytes = run_cli(&["bytes", "0"]);
    assert!(!zero_bytes.status.success());

    // count 0 rechazado por clap
    let zero_count = run_cli(&["-c", "0", "uuid"]);
    assert!(!zero_count.status.success());
}
