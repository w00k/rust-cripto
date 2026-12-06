use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidKind {
    V4,
    V7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidStyle {
    Hyphenated,
    Simple,
    Urn,
}

#[derive(Debug, Clone, Copy)]
pub struct UuidSpec {
    pub kind: UuidKind,
    pub style: UuidStyle,
    pub upper: bool,
}

pub fn generate_uuid(spec: &UuidSpec) -> String {
    let uuid = match spec.kind {
        UuidKind::V4 => Uuid::new_v4(),
        UuidKind::V7 => Uuid::now_v7(),
    };

    let formatted = match spec.style {
        UuidStyle::Hyphenated => uuid.hyphenated().to_string(),
        UuidStyle::Simple => uuid.simple().to_string(),
        UuidStyle::Urn => uuid.urn().to_string(),
    };

    if spec.upper {
        match spec.style {
            UuidStyle::Urn => {
                let prefix = "urn:uuid:";
                let rest = formatted.strip_prefix(prefix).unwrap_or(&formatted);
                format!("{prefix}{}", rest.to_uppercase())
            }
            _ => formatted.to_uppercase(),
        }
    } else {
        formatted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_v4_and_v7_in_all_styles() {
        let v4 = generate_uuid(&UuidSpec {
            kind: UuidKind::V4,
            style: UuidStyle::Hyphenated,
            upper: false,
        });
        assert_eq!(Uuid::parse_str(&v4).unwrap().get_version_num(), 4);

        let v7 = generate_uuid(&UuidSpec {
            kind: UuidKind::V7,
            style: UuidStyle::Simple,
            upper: true,
        });
        assert_eq!(v7.len(), 32);
        assert!(!v7.contains('-'));
        assert!(v7.chars().all(|c| !c.is_ascii_lowercase()));
        assert_eq!(Uuid::parse_str(&v7).unwrap().get_version_num(), 7);

        let urn_upper = generate_uuid(&UuidSpec {
            kind: UuidKind::V4,
            style: UuidStyle::Urn,
            upper: true,
        });
        assert!(urn_upper.starts_with("urn:uuid:"));
        let parsed_urn = Uuid::parse_str(&urn_upper).unwrap();
        assert_eq!(parsed_urn.get_variant(), uuid::Variant::RFC4122);

        let urn_lower = generate_uuid(&UuidSpec {
            kind: UuidKind::V7,
            style: UuidStyle::Urn,
            upper: false,
        });
        assert!(urn_lower.starts_with("urn:uuid:"));
        assert!(urn_lower.chars().all(|c| !c.is_ascii_uppercase()));
        assert_eq!(Uuid::parse_str(&urn_lower).unwrap().get_version_num(), 7);
    }
}
