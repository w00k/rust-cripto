use std::io::Write;

use crate::cli::int::{IntArgs, IntType};
use crate::domain::int::{IntKind, IntSpec, generate_random_int};
use crate::error::AppError;

pub fn execute<W: Write>(args: &IntArgs, count: usize, writer: &mut W) -> Result<(), AppError> {
    let spec = IntSpec {
        kind: args.int_type.map(map_kind),
        min: args.min.as_deref(),
        max: args.max.as_deref(),
    };

    for _ in 0..count {
        let value = generate_random_int(&spec)?;
        writeln!(writer, "{value}")?;
    }

    Ok(())
}

fn map_kind(int_type: IntType) -> IntKind {
    match int_type {
        IntType::U8 => IntKind::U8,
        IntType::U16 => IntKind::U16,
        IntType::U32 => IntKind::U32,
        IntType::U64 => IntKind::U64,
        IntType::U128 => IntKind::U128,
        IntType::I8 => IntKind::I8,
        IntType::I16 => IntKind::I16,
        IntType::I32 => IntKind::I32,
        IntType::I64 => IntKind::I64,
        IntType::I128 => IntKind::I128,
    }
}
