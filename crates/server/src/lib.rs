//! four-keys-view の server: 開発の Four Keys を見せる画面を配る所。
//!
//! 今あるのは: 設定（[`config`]）・アクセス制御の層（`guard.rs`）・`/healthz`・画面を配るパス（`/` と、その script・style・wasm・
//! tab の印。`web.rs`）・画面と一緒に配る物の許しの文（`/licenses/<名>`。`licenses.rs`）・画面が読むパス（`/api/four-keys`。
//! `four_keys.rs`。four-keys と castlist の API を読んで、画面の形にして返す。呼ぶ所は `upstream.rs`。引数は `params.rs`）と、
//! 画面が開く外の URL の頭（`/api/links`）。
//! data は持たない（読んだ答えも控えない）。鍵も token も持たない。
pub mod config;
mod errors;
mod four_keys;
mod guard;
mod licenses;
mod params;
mod upstream;
mod web;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::Path;
use axum::http::{HeaderMap, header};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use four_keys_view_core::links::Links;
use tower_http::compression::CompressionLayer;

use crate::upstream::Upstreams;

pub use crate::licenses::{DEFAULT_DIR as DEFAULT_LICENSES_DIR, HTML_CSP as LICENSES_HTML_CSP};

/// 画面の応答に付ける Content-Security-Policy。script と style は、four-keys-view 自身が配る file だけを許す。
/// 画面は WebAssembly で配るので、`'wasm-unsafe-eval'` で wasm を組んで動かすことだけを許す。
/// JavaScript の `eval`（`'unsafe-eval'`）と inline の script・`<style>` は許さない。
/// 要素の `style` 属性だけは `style-src-attr 'unsafe-inline'` で許す。egui の Web 版（eframe 0.38）は、文字の入力を受ける
/// 見えない要素などの位置を `style` 属性に書くため（断ると console に CSP の違反が出る）。
pub const CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

/// 1 つの問い合わせにかけてよい長さ。過ぎれば 503 `Unavailable` で返す（前の画面のサーバーと同じ 5 秒。呼ぶ先を待つのは、1 度に
/// [`upstream::TIMEOUT`] の 4 秒まで）。
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// 本文の上限（axum の既定と同じ 2 MiB）。超えれば 413 `PayloadTooLarge` で返す。
pub const BODY_LIMIT: usize = 2 * 1024 * 1024;

/// アクセス制御の層・許しの文のパス・画面が読むパスの設定（既定は、それぞれの定数。試験は短くする・folder や聞く先を替える）。
#[derive(Clone, Debug)]
pub struct Config {
    /// 1 つの問い合わせにかけてよい長さ（既定は [`REQUEST_TIMEOUT`]）。
    pub timeout: Duration,
    /// `/licenses/<名>` が読む folder（既定は [`DEFAULT_LICENSES_DIR`]。image の `/licenses`）。
    pub licenses_dir: PathBuf,
    /// four-keys の API の聞く先（`http://<host>:<port>`。既定は [`config::DEFAULT_FOUR_KEYS_URL`]）。
    pub four_keys: String,
    /// castlist の API の聞く先（`http://<host>:<port>`。既定は [`config::DEFAULT_CASTLIST_URL`]）。
    pub castlist: String,
    /// 画面が heptascope を開く URL の頭（`http://<host>:<port>`。既定は [`config::DEFAULT_HEPTASCOPE_LINK_URL`]）。
    pub heptascope_link: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: REQUEST_TIMEOUT,
            licenses_dir: PathBuf::from(DEFAULT_LICENSES_DIR),
            four_keys: config::DEFAULT_FOUR_KEYS_URL.to_owned(),
            castlist: config::DEFAULT_CASTLIST_URL.to_owned(),
            heptascope_link: config::DEFAULT_HEPTASCOPE_LINK_URL.to_owned(),
        }
    }
}

impl Config {
    /// 読んだ設定（環境変数）の聞く先と URL の頭を使う設定。ほかは既定。
    pub fn from_settings(settings: &config::Settings) -> Self {
        Self {
            four_keys: settings.four_keys.url(),
            castlist: settings.castlist.url(),
            heptascope_link: settings.heptascope_link.clone(),
            ..Self::default()
        }
    }
}

/// 動かす Router。
pub fn app() -> Router {
    app_with(Config::default())
}

/// 動かす Router（設定を渡す）。
pub fn app_with(config: Config) -> Router {
    let upstreams = Arc::new(Upstreams::new(&config.four_keys, &config.castlist));
    let links = Links {
        heptascope: config.heptascope_link,
    };
    let licenses_dir = Arc::new(config.licenses_dir);
    let mut router = Router::new()
        .route("/healthz", get(healthz))
        .route(
            licenses::PATH,
            get(move |Path(name): Path<String>| async move {
                licenses::serve(&licenses_dir, &name).await
            }),
        )
        .route(
            four_keys_view_core::four_keys::API,
            get(four_keys::four_keys).with_state(upstreams),
        )
        .route("/api/links", get(move || async move { Json(links) }));
    for (n, asset) in web::ASSETS.iter().enumerate() {
        router = router.route(
            asset.path,
            get(move |headers: HeaderMap| web::serve(n, headers)),
        );
    }
    router
        // 一番内に置く: パスの答え（画面の file・`/healthz`・`/api/…` の JSON など）だけを、`Accept-Encoding: gzip` の問いに gzip で返す。
        // アクセス制御の層が断る答えは縮めない。`HEAD` の本文を捨てる層（guard）より内なので、`HEAD` の header は `GET` と同じ。
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(guard::limit))
        .layer(middleware::from_fn_with_state(
            config.timeout,
            guard::timeout,
        ))
        .layer(middleware::from_fn(guard::guard))
        // 一番外に置く。guard が断った答えにも付く。
        .layer(middleware::from_fn(guard::stamp))
}

/// `GET /healthz`: four-keys-view 自身が生きているか。four-keys・castlist には依らない。
async fn healthz() -> Response {
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();
    let body = serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "now": now,
        // 埋め込んだ画面が、build した物（built）か、代わりの物（placeholder）か。
        "web": web::KIND,
    });
    (
        [(header::CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
        .into_response()
}
