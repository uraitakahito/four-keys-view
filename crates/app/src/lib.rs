//! four-keys-view の画面（egui）。WebAssembly にして、server が配る。
//!
//! 開発の Four Keys の画面（前に別の画面のサーバーが `/four-keys/` に出していた物（1.14.0）を写した物）を、`/` に 1 枚だけ出す。
//! - [`App`]: 画面の状態。HTTP を持たない（ブラウザの言葉と URL の引数も外から渡し、読みは [`Effect`] で頼む）。だから native の
//!   試験が、画面を見られる。
//! - `four_keys`: Four Keys の画面。`chart`（棒の図）・`table`（表）・`parts`（小さい部品）・`link`（link）を使う。
//! - `remote`: server から読む物 1 つの、頼みと答え。
//! - [`theme`] は、色と、egui の見た目の決まり。[`i18n`] は、字の言葉（日本語と英語。`locales/*/main.ftl`）。
//! - `web`（wasm の時だけ）: ブラウザの入口。JavaScript（`boot.js`）が呼ぶ `WebHandle`。
mod app;
mod chart;
mod four_keys;
pub mod i18n;
mod link;
mod parts;
mod remote;
mod table;
pub mod theme;
#[cfg(target_arch = "wasm32")]
mod web;

pub use app::{App, Effect, Status};
pub use i18n::Lang;
pub use remote::{Failure, Fetch};
