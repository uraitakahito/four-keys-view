//! 期間。時刻は UNIX のミリ秒。
use serde::{Deserialize, Serialize};

/// 期間（`from <= 時刻 < to`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    pub from: i64,
    pub to: i64,
}
