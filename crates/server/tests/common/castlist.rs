//! 偽の castlist の、使用量の行（ListUsage）。前の画面のサーバーの試験の見本から写した（作り物の data）。
use axum::http::{HeaderName, StatusCode, header};
use axum::response::{IntoResponse, Response};
use four_keys_view_core::query::parse;
use serde_json::{Value, json};

use super::Fake;

pub const SE1: &str = "019a0000-0000-7000-8000-000000000003";

/// 使用量の行。`counts` は、リクエストの数・額・最大の total input tokens。
pub fn row(session: &str, at: &str, (requests, cost, peak): (i64, i64, i64)) -> Value {
    json!({
        "id": "u-1", "sessionId": session, "model": "claude-opus-5-5", "speed": "standard", "serviceTier": "standard",
        "fromAt": at, "toAt": at, "apiRequestCount": requests,
        "inputTokens": 10, "outputTokens": 20, "cacheReadTokens": 30, "cacheWrite5mTokens": 0, "cacheWrite1hTokens": 40,
        "webSearchRequests": 0, "webFetchRequests": 0, "costMicroUsd": cost, "peakTotalInputTokens": peak,
        "buckets": [], "sentAt": at, "receivedAt": at, "clockSkew": false,
    })
}

/// 行に出てきたセッション。
pub fn sessions() -> Vec<Value> {
    vec![json!({"id": SE1, "name": "se.1", "labels": {"tpm.role": "software-engineer"}})]
}

/// ListUsage の答えの 1 ページ。`next` が在れば、次のページの印を付ける。
pub fn page(rows: Vec<Value>, sessions: Vec<Value>, next: Option<&str>) -> Value {
    let mut page = json!({"asOf": "2026-11-22T06:00:00Z", "usage": rows, "sessions": sessions});
    if let Some(next) = next {
        page["nextToken"] = json!(next);
    }
    page
}

/// 呼ぶ先の誤りの答え。
pub fn refusal(status: StatusCode, kind: &'static str, message: &str) -> Response {
    let body = json!({"message": message}).to_string();
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (HeaderName::from_static("x-amzn-errortype"), kind),
        ],
        body,
    )
        .into_response()
}

/// `path` が受けた問いの引数を、問いごとに。
pub fn asked(fake: &Fake, path: &str) -> Vec<Vec<(String, String)>> {
    fake.seen()
        .iter()
        .filter_map(|seen| {
            let (at, query) = seen.uri.split_once('?').unwrap_or((&seen.uri, ""));
            (at == path).then(|| parse(query))
        })
        .collect()
}
