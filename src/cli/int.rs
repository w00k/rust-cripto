use clap::{Args, ValueEnum};

#[derive(Debug, Args)]
pub struct IntArgs {
    /// Tipo numérico (por defecto: u64, o i64 si se indican límites negativos)
    #[arg(short = 't', long = "type", value_enum)]
    pub int_type: Option<IntType>,

    /// Límite inferior inclusivo
    #[arg(long, allow_hyphen_values = true)]
    pub min: Option<String>,

    /// Límite superior inclusivo
    #[arg(long, allow_hyphen_values = true)]
    pub max: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum IntType {
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
}
