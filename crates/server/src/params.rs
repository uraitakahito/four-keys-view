//! API の URL の引数を読む所。
//!
//! 引数の名は、画面の URL と同じ（画面は、自分の URL の引数を、そのまま API に渡す）。知らない名・1 つだけの名の重なり・
//! 読めない値は、名を書いた 400。空の値は、付けなかったのと同じに扱う。
use axum::http::{StatusCode, Uri};
use four_keys_view_core::query::{self, Pairs};
use four_keys_view_core::text::Text;

use crate::errors::Refusal;

/// 引数の誤り（400）。
fn invalid(why: Text) -> Refusal {
    Refusal {
        status: StatusCode::BAD_REQUEST,
        kind: "ValidationException",
        why,
    }
}

/// 引数（名と値の並び）。知らない名と、1 つだけの名の重なりは、読む時に断る。
pub struct Params(Pairs);

impl Params {
    /// `once` は 1 つだけ付けられる名。
    pub fn read(uri: &Uri, once: &[&str]) -> Result<Self, Refusal> {
        let pairs = query::parse(uri.query().unwrap_or_default());
        for (i, (name, _)) in pairs.iter().enumerate() {
            let name = name.as_str();
            if !once.contains(&name) {
                return Err(invalid(
                    Text::new("params-unknown")
                        .with("name", name)
                        .with("known", once),
                ));
            }
            if query::one(&pairs[..i], name).is_some() {
                return Err(invalid(Text::new("params-once").with("name", name)));
            }
        }
        Ok(Self(pairs))
    }

    /// `true` だけを受ける引数。無ければ `false`。
    pub fn flag(&self, name: &str) -> Result<bool, Refusal> {
        match query::one(&self.0, name) {
            None => Ok(false),
            Some("true") => Ok(true),
            Some(_) => Err(invalid(Text::new("params-true").with("name", name))),
        }
    }
}
