//! Rust runtime: transport per (protocol, language).
pub fn version() -> &'static str {
    "0.0.0"
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::version().is_empty());
    }
}
