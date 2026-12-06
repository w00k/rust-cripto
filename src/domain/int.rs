use std::fmt::Display;
use std::str::FromStr;

use rand::distr::uniform::SampleUniform;
use rand::rngs::OsRng;
use rand::{Rng, TryRngCore};

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntKind {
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

#[derive(Debug, Clone)]
pub struct IntSpec<'a> {
    pub kind: Option<IntKind>,
    pub min: Option<&'a str>,
    pub max: Option<&'a str>,
}

pub fn generate_random_int(spec: &IntSpec<'_>) -> Result<String, AppError> {
    let kind = resolve_int_kind(spec);

    match kind {
        IntKind::U8 => generate_typed::<u8>(spec.min, spec.max, u8::MIN, u8::MAX, "u8"),
        IntKind::U16 => generate_typed::<u16>(spec.min, spec.max, u16::MIN, u16::MAX, "u16"),
        IntKind::U32 => generate_typed::<u32>(spec.min, spec.max, u32::MIN, u32::MAX, "u32"),
        IntKind::U64 => generate_typed::<u64>(spec.min, spec.max, u64::MIN, u64::MAX, "u64"),
        IntKind::U128 => generate_typed::<u128>(spec.min, spec.max, u128::MIN, u128::MAX, "u128"),
        IntKind::I8 => generate_typed::<i8>(spec.min, spec.max, i8::MIN, i8::MAX, "i8"),
        IntKind::I16 => generate_typed::<i16>(spec.min, spec.max, i16::MIN, i16::MAX, "i16"),
        IntKind::I32 => generate_typed::<i32>(spec.min, spec.max, i32::MIN, i32::MAX, "i32"),
        IntKind::I64 => generate_typed::<i64>(spec.min, spec.max, i64::MIN, i64::MAX, "i64"),
        IntKind::I128 => generate_typed::<i128>(spec.min, spec.max, i128::MIN, i128::MAX, "i128"),
    }
}

fn resolve_int_kind(spec: &IntSpec<'_>) -> IntKind {
    if let Some(kind) = spec.kind {
        return kind;
    }

    let has_negative_bound = [spec.min, spec.max]
        .into_iter()
        .flatten()
        .any(|bound| bound.trim().starts_with('-'));

    if has_negative_bound {
        IntKind::I64
    } else {
        IntKind::U64
    }
}

fn generate_typed<T>(
    min_str: Option<&str>,
    max_str: Option<&str>,
    default_min: T,
    default_max: T,
    type_name: &str,
) -> Result<String, AppError>
where
    T: Copy + Ord + FromStr + Display + SampleUniform,
{
    let min = match min_str {
        Some(raw) => raw.trim().parse::<T>().map_err(|_| {
            AppError::InvalidArgument(format!(
                "Valor '--min {raw}' inválido o fuera de rango para {type_name}"
            ))
        })?,
        None => default_min,
    };

    let max = match max_str {
        Some(raw) => raw.trim().parse::<T>().map_err(|_| {
            AppError::InvalidArgument(format!(
                "Valor '--max {raw}' inválido o fuera de rango para {type_name}"
            ))
        })?,
        None => default_max,
    };

    if min > max {
        return Err(AppError::InvalidArgument(format!(
            "El límite mínimo ({min}) no puede ser mayor que el máximo ({max})"
        )));
    }

    let mut rng = OsRng.unwrap_err();
    let value = rng.random_range(min..=max);
    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_int_within_inclusive_bounds() {
        let spec = IntSpec {
            kind: None,
            min: Some("10"),
            max: Some("20"),
        };

        for _ in 0..50 {
            let value: u64 = generate_random_int(&spec).unwrap().parse().unwrap();
            assert!((10..=20).contains(&value));
        }
    }

    #[test]
    fn infers_signed_int_when_bounds_are_negative() {
        let spec = IntSpec {
            kind: None,
            min: Some("-50"),
            max: Some("-10"),
        };

        for _ in 0..50 {
            let value: i64 = generate_random_int(&spec).unwrap().parse().unwrap();
            assert!((-50..=-10).contains(&value));
        }
    }

    #[test]
    fn supports_single_value_and_all_integer_kinds() {
        let exact = IntSpec {
            kind: Some(IntKind::I32),
            min: Some("-42"),
            max: Some("-42"),
        };
        assert_eq!(generate_random_int(&exact).unwrap(), "-42");

        for kind in [
            IntKind::U8,
            IntKind::U16,
            IntKind::U32,
            IntKind::U64,
            IntKind::U128,
            IntKind::I8,
            IntKind::I16,
            IntKind::I32,
            IntKind::I64,
            IntKind::I128,
        ] {
            let spec = IntSpec {
                kind: Some(kind),
                min: None,
                max: None,
            };
            assert!(generate_random_int(&spec).is_ok());
        }
    }

    #[test]
    fn supports_partial_bounds() {
        let only_max = IntSpec {
            kind: Some(IntKind::U8),
            min: None,
            max: Some("5"),
        };
        for _ in 0..30 {
            let value: u8 = generate_random_int(&only_max).unwrap().parse().unwrap();
            assert!(value <= 5);
        }

        let only_min_negative = IntSpec {
            kind: None,
            min: Some("-10"),
            max: Some("10"),
        };
        for _ in 0..30 {
            let value: i64 = generate_random_int(&only_min_negative)
                .unwrap()
                .parse()
                .unwrap();
            assert!((-10..=10).contains(&value));
        }
    }

    #[test]
    fn rejects_invalid_bounds() {
        let inverted = IntSpec {
            kind: Some(IntKind::U32),
            min: Some("100"),
            max: Some("50"),
        };
        assert!(generate_random_int(&inverted).is_err());

        let overflow = IntSpec {
            kind: Some(IntKind::U8),
            min: Some("0"),
            max: Some("300"),
        };
        assert!(generate_random_int(&overflow).is_err());
    }
}
