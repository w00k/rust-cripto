use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use rand::TryRngCore;
use rand::rngs::OsRng;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BytesEncoding {
    Hex,
    HexUpper,
    Base64,
    Base64Url,
    Raw,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BytesOutput {
    Text(String),
    Raw(Vec<u8>),
}

pub fn generate_random_bytes(length: usize) -> Result<Vec<u8>, AppError> {
    if length == 0 {
        return Err(AppError::InvalidArgument(
            "La cantidad de bytes debe ser mayor o igual a 1".to_string(),
        ));
    }

    let mut buf = vec![0u8; length];
    OsRng
        .try_fill_bytes(&mut buf)
        .map_err(|err| AppError::Entropy(err.to_string()))?;
    Ok(buf)
}

pub fn format_bytes(bytes: Vec<u8>, encoding: BytesEncoding) -> BytesOutput {
    match encoding {
        BytesEncoding::Hex => BytesOutput::Text(hex::encode(&bytes)),
        BytesEncoding::HexUpper => BytesOutput::Text(hex::encode_upper(&bytes)),
        BytesEncoding::Base64 => BytesOutput::Text(STANDARD.encode(&bytes)),
        BytesEncoding::Base64Url => BytesOutput::Text(URL_SAFE_NO_PAD.encode(&bytes)),
        BytesEncoding::Raw => BytesOutput::Raw(bytes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_requested_length_and_formats() {
        let bytes = generate_random_bytes(32).expect("debe generar bytes");
        assert_eq!(bytes.len(), 32);

        let BytesOutput::Text(hex_lower) = format_bytes(bytes.clone(), BytesEncoding::Hex) else {
            panic!("esperaba texto");
        };
        assert_eq!(hex_lower.len(), 64);
        assert!(hex_lower.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));

        let BytesOutput::Text(hex_upper) = format_bytes(bytes.clone(), BytesEncoding::HexUpper) else {
            panic!("esperaba texto");
        };
        assert_eq!(hex_upper, hex_lower.to_uppercase());

        let BytesOutput::Text(b64) = format_bytes(bytes.clone(), BytesEncoding::Base64) else {
            panic!("esperaba texto");
        };
        assert_eq!(STANDARD.decode(&b64).unwrap(), bytes);

        let BytesOutput::Text(b64_url) = format_bytes(bytes.clone(), BytesEncoding::Base64Url) else {
            panic!("esperaba texto");
        };
        assert!(!b64_url.contains('='));
        assert_eq!(URL_SAFE_NO_PAD.decode(&b64_url).unwrap(), bytes);

        let BytesOutput::Raw(raw) = format_bytes(bytes.clone(), BytesEncoding::Raw) else {
            panic!("esperaba bytes crudos");
        };
        assert_eq!(raw, bytes);
    }

    #[test]
    fn rejects_zero_length() {
        assert!(generate_random_bytes(0).is_err());
    }
}
