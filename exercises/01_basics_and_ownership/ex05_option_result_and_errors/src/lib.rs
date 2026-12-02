//! Exercise 05: `Option`, `Result`, `?` Operator & Custom Error Types

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingKey(String),
    InvalidPort(ParseIntError),
    PortOutOfRange(u16),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: format each ConfigError variant readably
        let _ = f;
        todo!()
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // TODO: return Some(err) for InvalidPort(err), None otherwise
        todo!()
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        ConfigError::InvalidPort(err)
    }
}

/// Parse `"port=<num>"` lines from `lines`:
/// - Look up `"port=..."` (return `ConfigError::MissingKey("port".into())` if absent).
/// - Parse as `u16` using `?` (which converts `ParseIntError` via `From`).
/// - Reject `port == 0` with `ConfigError::PortOutOfRange(0)`.
pub fn parse_port(lines: &[&str]) -> Result<u16, ConfigError> {
    // TODO: find "port=" line, parse::<u16>()?, validate > 0
    let _ = lines;
    todo!()
}
