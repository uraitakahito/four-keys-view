//! castlist の使用量の行を読むのを、途中で止めた訳（Four Keys の週の額に使う）。
use serde::{Deserialize, Serialize};

/// 行を読むのを、途中で止めた訳。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cut {
    /// 行が多すぎた。
    Rows,
    /// 時間内に読み切れなかった。
    Time,
}
