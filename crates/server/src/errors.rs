//! 画面でない答えの誤りの形。2 つある:
//!
//! - アクセス制御の層が断る答え（[`reply`]。`{"message":…,"code":…,"values":{…}}`）。
//! - 画面が読む道（`/api/…`）が断る答え（[`Refusal`]。`{"message":…,"why":…}`。前の画面のサーバーの API の誤りと同じ形）。
//!   `why` は訳の鍵と値（[`Why`]）で、画面が選んだ言語で組む。`message` は、`curl` や log で読むための字（鍵と値を並べた物）。
use axum::http::{HeaderName, StatusCode, header};
use axum::response::{IntoResponse, Response};
use four_keys_view_core::problem::Problem;
use four_keys_view_core::text::Text as Why;

/// 断る訳の字（鍵と、差し込む数）。日本語の字は、鍵の字（[`ja`]）の `{{n}}` に数を入れた物。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    key: &'static str,
    n: Option<u64>,
}

impl Text {
    pub const fn new(key: &'static str) -> Self {
        Self { key, n: None }
    }

    /// 字の `{{n}}` に入れる数を付ける。
    pub const fn with_n(mut self, n: u64) -> Self {
        self.n = Some(n);
        self
    }
}

impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = ja(self.key);
        match self.n {
            Some(n) => f.write_str(&text.replace("{{n}}", &n.to_string())),
            None => f.write_str(text),
        }
    }
}

/// 鍵の日本語の字（アクセス制御の層の鍵）。
fn ja(key: &'static str) -> &'static str {
    match key {
        "errors.host" => "Host は 127.0.0.1 か localhost だけを受ける",
        "errors.origin" => "browser の中のページからは書けない",
        "errors.method" => "GET と HEAD だけを受ける",
        "errors.tooSlow.seconds" => "時間がかかりすぎた（{{n}} 秒）。少し待ってから送り直す",
        "errors.tooSlow.ms" => "時間がかかりすぎた（{{n}} ms）。少し待ってから送り直す",
        "errors.tooLarge" => "本文は {{n}} MiB まで",
        "errors.unreadableBody" => "本文を読めない",
        _ => key,
    }
}

/// アクセス制御の層が返す誤りの答え。restJson1 の形にする:
/// header `X-Amzn-Errortype` に型の名（`kind`）、本文は JSON の `{"message":…,"code":…,"values":{…}}`。
/// `message` は日本語の字、`code` はその字の鍵、`values` は差し込む値。
pub fn reply(status: StatusCode, kind: &'static str, message: &Text) -> Response {
    let values = match message.n {
        Some(n) => serde_json::json!({ "n": n }),
        None => serde_json::json!({}),
    };
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (HeaderName::from_static("x-amzn-errortype"), kind),
        ],
        serde_json::json!({
            "message": message.to_string(),
            "code": message.key,
            "values": values,
        })
        .to_string(),
    )
        .into_response()
}

/// 画面が読む道の誤りの答え（道が `Err` で返す物）。
#[derive(Debug)]
pub struct Refusal {
    pub status: StatusCode,
    /// 型の名（header `X-Amzn-Errortype`）。
    pub kind: &'static str,
    pub why: Why,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let body = serde_json::to_string(&Problem::new(self.why)).unwrap_or_default();
        (
            self.status,
            [
                (header::CONTENT_TYPE, "application/json"),
                (HeaderName::from_static("x-amzn-errortype"), self.kind),
            ],
            body,
        )
            .into_response()
    }
}
