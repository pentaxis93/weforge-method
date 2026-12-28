//! The short digest that a mail's key and a hook's key end in.

use sha2::{Digest, Sha256};

/// The first twelve hex digits of the SHA-256 of `data`.
pub fn short(data: &[u8]) -> String {
    Sha256::digest(data)[..6]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_begins_the_one_sha256sum_prints() {
        assert_eq!(short(b"abc"), "ba7816bf8f01");
    }
}
