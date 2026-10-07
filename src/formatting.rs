use std::fmt::Display;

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
}
