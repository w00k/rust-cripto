use std::fmt;
use std::io;

#[derive(Debug)]
pub enum AppError {
    Entropy(String),
    InvalidArgument(String),
    Io(io::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Entropy(msg) => write!(f, "No se pudo obtener entropía del sistema operativo: {msg}"),
            Self::InvalidArgument(msg) => write!(f, "{msg}"),
            Self::Io(err) => write!(f, "Error de entrada/salida: {err}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
