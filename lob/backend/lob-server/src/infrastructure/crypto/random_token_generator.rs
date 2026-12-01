//! Cryptographically random adapter for [`TokenGenerator`].

use argon2::password_hash::rand_core::{OsRng, RngCore};

use crate::auth::ports::TokenGenerator;

/// 32 random bytes from the OS entropy pool, hex-encoded (64 chars).
#[derive(Debug, Clone, Default)]
pub struct RandomTokenGenerator;

impl RandomTokenGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl TokenGenerator for RandomTokenGenerator {
    fn generate(&self) -> String {
        let mut bytes = [0u8; 32];
        OsRng.fill_bytes(&mut bytes);
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_64_hex_chars() {
        let value = RandomTokenGenerator::new().generate();
        assert_eq!(value.len(), 64);
        assert!(value.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
