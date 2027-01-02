use std::fmt::Write as _;

use memchr::memmem::Finder;
use sha2::{Digest, Sha256};

/// Length of the hex checksum prefix embedded in `[[[end]]] (sum: ...)`.
pub const CHECKSUM_HEX_LEN: usize = 10;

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
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(output, "{byte:02x}").unwrap();
    }
    output
}
