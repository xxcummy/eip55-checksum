use std::fmt;

use crate::keccak::keccak256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    InvalidLength(usize),
    InvalidHex(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::Empty => write!(f, "address is empty"),
            AddressError::InvalidLength(len) => {
                write!(f, "address body must be 40 hex characters, got {len}")
            }
            AddressError::InvalidHex(ch) => write!(f, "invalid hex character: {ch}"),
        }
    }
}

impl std::error::Error for AddressError {}

pub fn normalize_address(input: &str) -> Result<String, AddressError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AddressError::Empty);
    }
    let body = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if body.len() != 40 {
        return Err(AddressError::InvalidLength(body.len()));
    }
    for ch in body.chars() {
        if !ch.is_ascii_hexdigit() {
            return Err(AddressError::InvalidHex(ch));
        }
    }
    Ok(body.to_ascii_lowercase())
}

pub fn checksum_address(input: &str) -> Result<String, AddressError> {
    let lower = normalize_address(input)?;
    let digest = keccak256(lower.as_bytes());
    let mut output = String::with_capacity(42);
    output.push_str("0x");
    for (index, ch) in lower.chars().enumerate() {
        if ch.is_ascii_alphabetic() {
            let nibble = if index % 2 == 0 {
                digest[index / 2] >> 4
            } else {
                digest[index / 2] & 0x0f
            };
            if nibble >= 8 {
                output.push(ch.to_ascii_uppercase());
            } else {
                output.push(ch);
            }
        } else {
            output.push(ch);
        }
    }
    Ok(output)
}
