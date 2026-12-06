use std::io::Write;

use crate::cli::uuid::{UuidArgs, UuidFormat, UuidVersion};
use crate::domain::uuid::{UuidKind, UuidSpec, UuidStyle, generate_uuid};
use crate::error::AppError;

pub fn execute<W: Write>(args: &UuidArgs, count: usize, writer: &mut W) -> Result<(), AppError> {
    let spec = UuidSpec {
        kind: map_version(args.version),
        style: map_format(args.format),
        upper: args.upper,
    };

    for _ in 0..count {
        let value = generate_uuid(&spec);
        writeln!(writer, "{value}")?;
    }

    Ok(())
}

fn map_version(version: UuidVersion) -> UuidKind {
    match version {
        UuidVersion::V4 => UuidKind::V4,
        UuidVersion::V7 => UuidKind::V7,
    }
}

fn map_format(format: UuidFormat) -> UuidStyle {
    match format {
        UuidFormat::Hyphenated => UuidStyle::Hyphenated,
        UuidFormat::Simple => UuidStyle::Simple,
        UuidFormat::Urn => UuidStyle::Urn,
    }
}
