use clap::{Args, ValueEnum};

use super::parse_positive_usize;

#[derive(Debug, Args)]
pub struct BytesArgs {
    /// Cantidad de bytes aleatorios a generar
    #[arg(default_value_t = 32, value_parser = parse_positive_usize)]
    pub length: usize,

    /// Formato de salida de los bytes
    #[arg(short, long, value_enum, default_value_t = BytesFormat::Hex)]
    pub format: BytesFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum BytesFormat {
    /// Hexadecimal en minúsculas
    Hex,
    /// Hexadecimal en mayúsculas
    HexUpper,
    /// Base64 estándar (con padding)
    Base64,
    /// Base64 URL-safe (sin padding)
    Base64Url,
    /// Bytes crudos directamente a stdout
    Raw,
}
