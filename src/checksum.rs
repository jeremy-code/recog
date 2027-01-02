use std::fmt::Write as _;

use memchr::memmem::Finder;
use sha2::{Digest, Sha256};

/// Length of the hex checksum prefix embedded in `[[[end]]] (sum: ...)`.
const CHECKSUM_HEX_LEN: usize = 10;

/// Computes a deterministic 10-hex-character SHA-256 checksum over `content`, normalizing CRLF
/// (`\r\n`) to LF (`\n`), so checksums remain stable across platforms.
#[must_use]
pub fn compute_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    let bytes = content.as_bytes();
    let mut start = 0;

    while let Some(rel) = Finder::new(b"\r\n").find(&bytes[start..]) {
        let crlf_pos = start + rel;
        hasher.update(&bytes[start..crlf_pos]);
        hasher.update(b"\n");
        start = crlf_pos + 2;
    }
    hasher.update(&bytes[start..]);

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(CHECKSUM_HEX_LEN);
    for &byte in &digest[..CHECKSUM_HEX_LEN / 2] {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::{CHECKSUM_HEX_LEN, compute_hash};

    #[test]
    fn test_compute_hash_normalizes_crlf_and_lf() {
        let lf = "alpha\nbeta\n";
        let crlf = "alpha\r\nbeta\r\n";
        assert_eq!(compute_hash(lf), compute_hash(crlf));
        assert_eq!(compute_hash(lf).len(), CHECKSUM_HEX_LEN);
    }
}
