//! four-keys-view の芯。
//!
//! 今は、画面の名と版だけを置く。画面を持たず、async でもなく、外にも触らない。server と画面（`crates/app`）の両方が使う。

/// 製品の名（画面の題・記録の行に出す字）。
pub const NAME: &str = "four-keys-view";

/// 版（workspace の `Cargo.toml` の `version`）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 名と版() {
        assert_eq!(NAME, "four-keys-view");
        // 版は `<数>.<数>.<数>` の形。
        let parts: Vec<&str> = VERSION.split('.').collect();
        assert_eq!(parts.len(), 3, "{VERSION}");
        assert!(
            parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())),
            "{VERSION}"
        );
    }
}
