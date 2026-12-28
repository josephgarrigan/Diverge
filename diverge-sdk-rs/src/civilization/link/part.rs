//! One part of a link, written and read: rule 5 of [`link`](super).

use std::fmt::{self, Write as _};

use super::LinkError;

/// Whether the byte is written as itself.
fn unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

/// Write the part, percent-encoded.
pub fn write(f: &mut fmt::Formatter<'_>, part: &str) -> fmt::Result {
    for byte in part.bytes() {
        if unreserved(byte) {
            f.write_char(char::from(byte))?;
        } else {
            write!(f, "%{byte:02X}")?;
        }
    }
    Ok(())
}

/// The part a written one is: never empty, every byte unreserved or
/// one of a `%` and two hexadecimal digits, and UTF-8 once read.
pub fn read(written: &str) -> Result<String, LinkError> {
    let refused = || LinkError::Part(written.to_string());
    let bytes = written.as_bytes();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if unreserved(byte) {
            read.push(byte);
            at += 1;
            continue;
        }
        if byte != b'%' {
            return Err(refused());
        }
        let digits = written.get(at + 1..at + 3).ok_or_else(refused)?;
        if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return Err(refused());
        }
        read.push(u8::from_str_radix(digits, 16).map_err(|_| refused())?);
        at += 3;
    }
    if read.is_empty() {
        return Err(refused());
    }
    String::from_utf8(read).map_err(|_| refused())
}

/// The index a written one is: decimal digits alone, with no leading
/// zero but for `0` itself.
pub fn index(written: &str) -> Result<u64, LinkError> {
    let refused = || LinkError::Index(written.to_string());
    if written.is_empty() || !written.bytes().all(|digit| digit.is_ascii_digit()) {
        return Err(refused());
    }
    if written.len() > 1 && written.starts_with('0') {
        return Err(refused());
    }
    written.parse().map_err(|_| refused())
}
