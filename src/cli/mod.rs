pub mod bytes;
pub mod int;
pub mod uuid;

use clap::{Parser, Subcommand};

use self::bytes::BytesArgs;
use self::int::IntArgs;
use self::uuid::UuidArgs;

#[derive(Debug, Parser)]
#[command(
    name = "rust-cripto",
    version,
    about = "Generador CLI de valores criptográficamente seguros (bytes, int, uuid)"
)]
pub struct Cli {
    /// Cantidad de valores a generar
    #[arg(short, long, default_value_t = 1, global = true, value_parser = parse_positive_usize)]
    pub count: usize,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Genera bytes aleatorios criptográficamente seguros
    Bytes(BytesArgs),

    /// Genera números enteros aleatorios criptográficamente seguros
    Int(IntArgs),

    /// Genera identificadores UUID criptográficamente seguros (v4 o v7)
    Uuid(UuidArgs),
}

pub(crate) fn parse_positive_usize(value: &str) -> Result<usize, String> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| format!("'{value}' no es un entero positivo válido"))?;
    if parsed == 0 {
        return Err("el valor debe ser mayor o igual a 1".to_string());
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::bytes::BytesFormat;
    use crate::cli::int::IntType;
    use crate::cli::uuid::{UuidFormat, UuidVersion};

    #[test]
    fn parses_bytes_defaults_and_custom_options() {
        let cli = Cli::try_parse_from(["rust-cripto", "bytes"]).unwrap();
        assert_eq!(cli.count, 1);
        match cli.command {
            Command::Bytes(args) => {
                assert_eq!(args.length, 32);
                assert_eq!(args.format, BytesFormat::Hex);
            }
            _ => panic!("esperaba Command::Bytes"),
        }

        let cli = Cli::try_parse_from([
            "rust-cripto",
            "bytes",
            "64",
            "--format",
            "base64-url",
            "--count",
            "4",
        ])
        .unwrap();
        assert_eq!(cli.count, 4);
        match cli.command {
            Command::Bytes(args) => {
                assert_eq!(args.length, 64);
                assert_eq!(args.format, BytesFormat::Base64Url);
            }
            _ => panic!("esperaba Command::Bytes"),
        }
    }

    #[test]
    fn parses_int_with_negative_bounds_and_explicit_type() {
        let cli = Cli::try_parse_from([
            "rust-cripto",
            "int",
            "-t",
            "i16",
            "--min",
            "-100",
            "--max",
            "-1",
        ])
        .unwrap();
        match cli.command {
            Command::Int(args) => {
                assert_eq!(args.int_type, Some(IntType::I16));
                assert_eq!(args.min.as_deref(), Some("-100"));
                assert_eq!(args.max.as_deref(), Some("-1"));
            }
            _ => panic!("esperaba Command::Int"),
        }
    }

    #[test]
    fn parses_uuid_options() {
        let cli = Cli::try_parse_from([
            "rust-cripto",
            "-c",
            "3",
            "uuid",
            "-v",
            "v7",
            "-f",
            "urn",
            "--upper",
        ])
        .unwrap();
        assert_eq!(cli.count, 3);
        match cli.command {
            Command::Uuid(args) => {
                assert_eq!(args.version, UuidVersion::V7);
                assert_eq!(args.format, UuidFormat::Urn);
                assert!(args.upper);
            }
            _ => panic!("esperaba Command::Uuid"),
        }
    }

    #[test]
    fn rejects_zero_count_and_zero_length() {
        assert!(Cli::try_parse_from(["rust-cripto", "-c", "0", "uuid"]).is_err());
        assert!(Cli::try_parse_from(["rust-cripto", "bytes", "0"]).is_err());
    }
}

