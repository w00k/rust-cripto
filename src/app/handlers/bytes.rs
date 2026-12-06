use std::io::Write;

use crate::cli::bytes::{BytesArgs, BytesFormat};
use crate::domain::bytes::{BytesEncoding, BytesOutput, format_bytes, generate_random_bytes};
use crate::error::AppError;

pub fn execute<W: Write>(args: &BytesArgs, count: usize, writer: &mut W) -> Result<(), AppError> {
    let encoding = map_encoding(args.format);

    for _ in 0..count {
        let raw = generate_random_bytes(args.length)?;
        match format_bytes(raw, encoding) {
            BytesOutput::Raw(bytes) => writer.write_all(&bytes)?,
            BytesOutput::Text(encoded) => writeln!(writer, "{encoded}")?,
        }
    }

    Ok(())
}

fn map_encoding(format: BytesFormat) -> BytesEncoding {
    match format {
        BytesFormat::Hex => BytesEncoding::Hex,
        BytesFormat::HexUpper => BytesEncoding::HexUpper,
        BytesFormat::Base64 => BytesEncoding::Base64,
        BytesFormat::Base64Url => BytesEncoding::Base64Url,
        BytesFormat::Raw => BytesEncoding::Raw,
    }
}
