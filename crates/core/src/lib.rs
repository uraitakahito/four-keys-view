//! four-keys-view の芯: 答えの型と、純な計算。server と画面（`crates/app`）の両方が使う。
//!
//! ここには、native でも WebAssembly でも build できる物だけを置く（HTTP・時計・file には触れない。今の時刻は、呼ぶ側が渡す）。
//!
//! - [`four_keys`]: `GET /api/four-keys` の答えと、その計算（窓・週ごと・repo ごと・取り込みの今）。
//! - [`links`]: `GET /api/links` の答え（ブラウザが開く、外の画面の URL の頭）。
//! - [`section`]・[`text`]・[`problem`]: 節ごとの成否・画面に出す字（訳の鍵と値）・誤りの答えの本文。
//! - [`clock`]・[`number`]・[`period`]・[`query`]・[`usage`]: 時刻・数の字・期間・URL の引数・使用量の行を読むのを止めた訳。

pub mod clock;
pub mod four_keys;
pub mod links;
pub mod number;
pub mod period;
pub mod problem;
pub mod query;
pub mod section;
pub mod text;
pub mod usage;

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
