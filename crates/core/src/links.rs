//! ブラウザが開く、four-keys-view の外の URL の頭（`GET /api/links`）。
use serde::{Deserialize, Serialize};

/// どれも `http://<host>:<port>`（後ろの `/` は無い）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    /// heptascope（課題ごとに調べる画面）。設定 `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL`。
    pub heptascope: String,
}
