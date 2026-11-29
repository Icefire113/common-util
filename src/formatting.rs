use std::fmt::Display;
use std::str::FromStr;

use crate::errors::ParseFileSizeError;

pub struct LowerCaseHexSlice<T>(pub T);
impl<T: AsRef<[u8]>> Display for LowerCaseHexSlice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in self.0.as_ref() {
            write!(f, "{:02x}", b)?;
        }
        Ok(())
    }
}

pub struct UpperCaseHexSlice<T>(pub T);
impl<T: AsRef<[u8]>> Display for UpperCaseHexSlice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in self.0.as_ref() {
            write!(f, "{:02X}", b)?;
        }
        Ok(())
    }
}

pub struct BinarySlice<T>(pub T);
impl<T: AsRef<[u8]>> Display for BinarySlice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in self.0.as_ref() {
            write!(f, "{:08b}", b)?;
        }
        Ok(())
    }
}

const KIB: u64 = 1 << 10;
const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;
const TIB: u64 = 1 << 40;

/// A byte size that can be parsed from a human-readable string such as `"1k"`, `"1M"`,
/// `"1024KiB"`, `"1 GiB"` or `"2t"`.
///
/// Only binary (IEC, powers of 1024) units are supported: `b`, `k`/`kib`, `m`/`mib`,
/// `g`/`gib` and `t`/`tib`, case-insensitive. A bare number is bytes.
///
/// [`Display`] prints the largest unit that divides the size exactly (e.g. `"1GiB"`,
/// `"1536KiB"`, `"1000B"`), and the output parses back to the same value.
///
/// With the `serde` feature, it deserializes from either a number (bytes) or a string, and
/// serializes as the human-readable string.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileSize(pub u64);

impl FileSize {
    pub const fn from_bytes(bytes: u64) -> Self {
        Self(bytes)
    }

    pub const fn bytes(&self) -> u64 {
        self.0
    }
}

impl From<u64> for FileSize {
    fn from(bytes: u64) -> Self {
        Self(bytes)
    }
}

impl From<FileSize> for u64 {
    fn from(size: FileSize) -> Self {
        size.0
    }
}

impl FromStr for FileSize {
    type Err = ParseFileSizeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err(ParseFileSizeError::Empty);
        }

        // Suffix is the trailing run of letters, everything before it is the number
        let split = s.trim_end_matches(|c: char| c.is_ascii_alphabetic()).len();
        let (num_part, suffix) = s.split_at(split);
        let num_part = num_part.trim_end();
        let mult = match suffix.to_ascii_lowercase().as_str() {
            "" | "b" => 1,
            "k" | "kib" => KIB,
            "m" | "mib" => MIB,
            "g" | "gib" => GIB,
            "t" | "tib" => TIB,
            _ => return Err(ParseFileSizeError::InvalidSuffix(suffix.to_string())),
        };

        let num: u64 = num_part
            .parse()
            .map_err(|_| ParseFileSizeError::InvalidNumber(num_part.to_string()))?;
        num.checked_mul(mult)
            .map(Self)
            .ok_or_else(|| ParseFileSizeError::Overflow(s.to_string()))
    }
}

impl Display for FileSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = self.0;
        for (unit, suffix) in [(TIB, "TiB"), (GIB, "GiB"), (MIB, "MiB"), (KIB, "KiB")] {
            if v != 0 && v.is_multiple_of(unit) {
                return write!(f, "{}{}", v / unit, suffix);
            }
        }
        write!(f, "{}B", v)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for FileSize {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for FileSize {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FileSizeVisitor;

        impl serde::de::Visitor<'_> for FileSizeVisitor {
            type Value = FileSize;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a number of bytes or a size string such as \"1k\", \"4MiB\" or \"2t\"")
            }

            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<FileSize, E> {
                Ok(FileSize(v))
            }

            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<FileSize, E> {
                u64::try_from(v)
                    .map(FileSize)
                    .map_err(|_| E::invalid_value(serde::de::Unexpected::Signed(v), &self))
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<FileSize, E> {
                v.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_any(FileSizeVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lowercase_hex() {
        let slice = [0xFF, 0xAA, 0x0A, 0x40, 5];
        let hex = LowerCaseHexSlice(slice);
        assert_eq!(hex.to_string(), "ffaa0a4005");
    }

    #[test]
    fn test_uppercase_hex() {
        let slice = [0xFF, 0xAA, 0x0A, 0x40, 5];
        let hex = UpperCaseHexSlice(slice);
        assert_eq!(hex.to_string(), "FFAA0A4005");
    }

    #[test]
    fn test_binary_hex() {
        let slice = [1, 2, 3, 4, 5];
        let hex = BinarySlice(slice);
        assert_eq!(hex.to_string(), "0000000100000010000000110000010000000101");
    }

    #[test]
    fn test_empty() {
        let slice = [];
        assert_eq!(BinarySlice(slice).to_string(), "");
        assert_eq!(UpperCaseHexSlice(slice).to_string(), "");
        assert_eq!(LowerCaseHexSlice(slice).to_string(), "");
    }

    #[test]
    fn test_file_size_parse() {
        let cases = [
            ("0", 0),
            ("512", 512),
            ("512b", 512),
            ("1k", KIB),
            ("1K", KIB),
            ("1KiB", KIB),
            ("1024k", MIB),
            ("1M", MIB),
            ("3 mib", 3 * MIB),
            ("1g", GIB),
            ("1GiB", GIB),
            ("2t", 2 * TIB),
            ("2 TiB", 2 * TIB),
            ("  7k  ", 7 * KIB),
        ];
        for (s, expected) in cases {
            assert_eq!(s.parse::<FileSize>(), Ok(FileSize(expected)), "{s:?}");
        }
    }

    #[test]
    fn test_file_size_parse_errors() {
        assert_eq!("".parse::<FileSize>(), Err(ParseFileSizeError::Empty));
        assert_eq!("   ".parse::<FileSize>(), Err(ParseFileSizeError::Empty));
        assert!(matches!(
            "1x".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidSuffix(_))
        ));
        assert!(matches!(
            "1pb".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidSuffix(_))
        ));
        assert!(matches!(
            "1.5g".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidNumber(_))
        ));
        assert!(matches!(
            "1 2k".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidNumber(_))
        ));
        assert!(matches!(
            "k".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidNumber(_))
        ));
        assert!(matches!(
            "-1k".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidNumber(_))
        ));
        assert!(matches!(
            "99999999999999999999".parse::<FileSize>(),
            Err(ParseFileSizeError::InvalidNumber(_))
        ));
        assert!(matches!(
            "16777216t".parse::<FileSize>(),
            Err(ParseFileSizeError::Overflow(_))
        ));
    }

    #[test]
    fn test_file_size_display() {
        assert_eq!(FileSize(0).to_string(), "0B");
        assert_eq!(FileSize(1000).to_string(), "1000B");
        assert_eq!(FileSize(KIB).to_string(), "1KiB");
        assert_eq!(FileSize(1536 * KIB).to_string(), "1536KiB");
        assert_eq!(FileSize(MIB).to_string(), "1MiB");
        assert_eq!(FileSize(GIB).to_string(), "1GiB");
        assert_eq!(FileSize(3 * TIB).to_string(), "3TiB");
        assert_eq!(FileSize(1024 * TIB).to_string(), "1024TiB");
    }

    #[test]
    fn test_file_size_round_trip() {
        for v in [0, 1, 1023, KIB, 1536 * KIB, MIB + 1, GIB, 5 * TIB, u64::MAX] {
            let size = FileSize(v);
            assert_eq!(size.to_string().parse::<FileSize>(), Ok(size));
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_file_size_serde() {
        assert_eq!(
            serde_json::from_str::<FileSize>("4096").unwrap(),
            FileSize(4 * KIB)
        );
        assert_eq!(
            serde_json::from_str::<FileSize>("\"4k\"").unwrap(),
            FileSize(4 * KIB)
        );
        assert_eq!(
            serde_json::from_str::<FileSize>("\"1TiB\"").unwrap(),
            FileSize(TIB)
        );
        assert!(serde_json::from_str::<FileSize>("-1").is_err());
        assert!(serde_json::from_str::<FileSize>("\"1q\"").is_err());
        assert_eq!(
            serde_json::to_string(&FileSize(2 * GIB)).unwrap(),
            "\"2GiB\""
        );
    }
}
