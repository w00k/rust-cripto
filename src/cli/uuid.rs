use clap::{Args, ValueEnum};

#[derive(Debug, Args)]
pub struct UuidArgs {
    /// Versión del UUID
    #[arg(short = 'v', long, value_enum, default_value_t = UuidVersion::V4)]
    pub version: UuidVersion,

    /// Formato de salida del UUID
    #[arg(short, long, value_enum, default_value_t = UuidFormat::Hyphenated)]
    pub format: UuidFormat,

    /// Mostrar el UUID en mayúsculas
    #[arg(short, long, default_value_t = false)]
    pub upper: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum UuidVersion {
    /// UUID v4 (aleatorio)
    V4,
    /// UUID v7 (ordenable por marca de tiempo + entropía aleatoria)
    V7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum UuidFormat {
    /// Formato estándar con guiones (xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx)
    Hyphenated,
    /// 32 caracteres hexadecimales sin guiones
    Simple,
    /// Formato URN (urn:uuid:...)
    Urn,
}
