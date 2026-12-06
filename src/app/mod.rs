pub mod handlers;

use std::io::{self, Write};

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::error::AppError;

pub fn run() -> Result<(), AppError> {
    let cli = Cli::parse();
    let mut stdout = io::stdout().lock();
    dispatch(cli, &mut stdout)
}

pub fn dispatch<W: Write>(cli: Cli, writer: &mut W) -> Result<(), AppError> {
    match cli.command {
        Command::Bytes(args) => handlers::bytes::execute(&args, cli.count, writer)?,
        Command::Int(args) => handlers::int::execute(&args, cli.count, writer)?,
        Command::Uuid(args) => handlers::uuid::execute(&args, cli.count, writer)?,
    }

    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::bytes::{BytesArgs, BytesFormat};
    use crate::cli::int::IntArgs;
    use crate::cli::uuid::{UuidArgs, UuidFormat, UuidVersion};

    #[test]
    fn dispatches_bytes_command_to_writer() {
        let cli = Cli {
            count: 2,
            command: Command::Bytes(BytesArgs {
                length: 16,
                format: BytesFormat::Hex,
            }),
        };
        let mut out = Vec::new();
        dispatch(cli, &mut out).unwrap();

        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|line| line.len() == 32));
    }

    #[test]
    fn dispatches_raw_bytes_without_extra_newlines() {
        let cli = Cli {
            count: 3,
            command: Command::Bytes(BytesArgs {
                length: 8,
                format: BytesFormat::Raw,
            }),
        };
        let mut out = Vec::new();
        dispatch(cli, &mut out).unwrap();

        assert_eq!(out.len(), 24);
    }

    #[test]
    fn dispatches_int_command_to_writer() {
        let cli = Cli {
            count: 3,
            command: Command::Int(IntArgs {
                int_type: None,
                min: Some("5".to_string()),
                max: Some("5".to_string()),
            }),
        };
        let mut out = Vec::new();
        dispatch(cli, &mut out).unwrap();

        assert_eq!(String::from_utf8(out).unwrap(), "5\n5\n5\n");
    }

    #[test]
    fn dispatches_uuid_command_to_writer() {
        let cli = Cli {
            count: 2,
            command: Command::Uuid(UuidArgs {
                version: UuidVersion::V7,
                format: UuidFormat::Hyphenated,
                upper: false,
            }),
        };
        let mut out = Vec::new();
        dispatch(cli, &mut out).unwrap();

        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|line| uuid::Uuid::parse_str(line).is_ok()));
    }
}
