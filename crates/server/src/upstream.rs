//! 呼ぶ先（four-keys・castlist）。どれも、その定義（Smithy）から作った client で呼ぶ（`crates/four-keys-client/`・
//! `crates/castlist-client/`）。前の画面のサーバーの、呼ぶ先を呼ぶ所の作りを写した物。
//!
//! - 呼ぶのは読む操作だけ: four-keys の `GetMetrics`・`ListChanges`・`ListIncidents`・`ListGaps`・`ListRepos`・`GetSyncState`
//!   と、castlist の `ListUsage`（`upstream/four_keys.rs`・`upstream/castlist.rs`）。
//! - HTTP の client は、TLS の無い HTTP/1.1。呼ぶ先は同じ host の中の `http://` だけなので、TLS を話す crate は build しない。
//!   接続は使い回さない（1 度ごとにつなぐ。古い接続で落ちて送り直す、が起きない）。
//! - 待つのは 1 度に [`TIMEOUT`]（つなぐ・送る・答えを読み終えるまでの全部）。送り直さない。
//! - 呼ぶ先は、`Host` が 127.0.0.1・localhost でない要求を断る。だから、つなぐ先がどこでも `Host: 127.0.0.1` で送る（[`ask`]）。
//!   ブラウザの header は渡さない。
//! - 聞けなかった時は、どの呼ぶ先か・聞く先・誤りの訳を記録（stdout）に 1 行残す。答えの本文の字は、記録に出さない。
//!   画面には、決まった訳だけを返す（聞く先の URL と、中の誤りの字は出さない）。
pub mod castlist;
pub mod four_keys;

use std::time::Duration;

use aws_smithy_http_client::Builder;
use aws_smithy_runtime_api::client::http::SharedHttpClient;
use aws_smithy_runtime_api::client::orchestrator::{HttpRequest, HttpResponse};
use aws_smithy_runtime_api::client::result::SdkError;
use aws_smithy_types::DateTime;
use aws_smithy_types::error::metadata::ProvideErrorMetadata;
use axum::http::StatusCode;
use four_keys_view_core::text::Text;

use crate::errors::Refusal;

/// 1 度に待つ長さ。server 自身の時間切れ（[`crate::REQUEST_TIMEOUT`]）より短くする（呼ぶ先が答えない時に、守りの層の
/// 時間切れより先に、どこが答えないかを返すため）。
pub const TIMEOUT: Duration = Duration::from_secs(4);

/// 呼ぶ先に聞けなかった訳。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// 引数を断られた（中は、呼ぶ先の訳の字）。
    Rejected(String),
    /// 聞けなかった。
    Unavailable(Text),
}

impl Failure {
    /// 誤りの答えにする。`service` は、呼ぶ先の名。
    pub fn refusal(self, service: &str) -> Refusal {
        match self {
            Self::Rejected(detail) => Refusal {
                status: StatusCode::BAD_REQUEST,
                kind: "ValidationException",
                why: Text::new("upstream-rejected")
                    .with("service", service)
                    .with("detail", detail),
            },
            Self::Unavailable(why) => Refusal {
                status: StatusCode::SERVICE_UNAVAILABLE,
                kind: "Unavailable",
                why: Text::new("upstream-failed")
                    .with("service", service)
                    .with("why", why),
            },
        }
    }
}

/// 呼ぶ先 1 つの、名・聞く先・client。
#[derive(Clone, Debug)]
pub struct Upstream<C> {
    /// 名（記録と、画面の訳に書く）。
    pub name: &'static str,
    /// 聞く先（`http://<host>:<port>`）。
    pub api: String,
    pub client: C,
}

/// 呼ぶ先の全部。
#[derive(Clone, Debug)]
pub struct Upstreams {
    pub four_keys: Upstream<four_keys_client::Client>,
    pub castlist: Upstream<castlist_client::Client>,
}

/// 生成した crate の client を作る。設定の型は crate ごとに別なので、関数でなく macro にする。
macro_rules! connect {
    ($krate:ident, $name:literal, $api:expr) => {{
        let api: &str = $api;
        let config = $krate::Config::builder()
            .behavior_version($krate::config::BehaviorVersion::latest())
            .endpoint_url(api)
            .http_client(http_client())
            .retry_config($krate::config::retry::RetryConfig::disabled())
            .timeout_config(
                $krate::config::timeout::TimeoutConfig::builder()
                    .operation_timeout(TIMEOUT)
                    .build(),
            )
            .build();
        Upstream {
            name: $name,
            api: api.to_owned(),
            client: $krate::Client::from_conf(config),
        }
    }};
}

impl Upstreams {
    /// `four_keys`・`castlist` は、聞く先（`http://<host>:<port>`）。
    pub fn new(four_keys: &str, castlist: &str) -> Self {
        Self {
            four_keys: connect!(four_keys_client, "four-keys", four_keys),
            castlist: connect!(castlist_client, "castlist", castlist),
        }
    }
}

/// 呼ぶ先に渡す HTTP の client。
fn http_client() -> SharedHttpClient {
    Builder::new().pool_max_idle_per_host(0).build_http()
}

/// 頼みに付ける header（`.customize().mutate_request(ask())`）: `Host: 127.0.0.1`（上の決まり）。
pub(crate) fn ask() -> impl Fn(&mut HttpRequest) + Send + Sync + 'static {
    |request| {
        request.headers_mut().insert("host", "127.0.0.1");
    }
}

impl<C> Upstream<C> {
    /// 聞けなかった訳。引数を断られたのなら（400 の `ValidationException`）、呼ぶ先の訳の字を持たせる。
    pub(crate) fn failure<E>(&self, e: &SdkError<E, HttpResponse>) -> Failure
    where
        E: std::error::Error + ProvideErrorMetadata + 'static,
    {
        let why = self.reason(e);
        match e.as_service_error() {
            Some(e) if e.code() == Some("ValidationException") => {
                Failure::Rejected(e.message().unwrap_or_default().to_owned())
            }
            _ => Failure::Unavailable(why),
        }
    }

    /// 聞けなかった訳（画面に出す、決まった訳）。詳しい字は、ここで記録に書く。
    pub(crate) fn reason<E>(&self, e: &SdkError<E, HttpResponse>) -> Text
    where
        E: std::error::Error + ProvideErrorMetadata + 'static,
    {
        self.log(operation::<E>(), cause(e));
        let returned = e.raw_response().map(|r| r.status().as_u16());
        match e {
            SdkError::TimeoutError(_) => slow(),
            SdkError::DispatchFailure(e) if e.is_timeout() => slow(),
            SdkError::DispatchFailure(_) => Text::new("upstream-unreachable"),
            _ => match returned {
                Some(status) if !(200..300).contains(&status) => {
                    Text::new("upstream-returned").with("status", status)
                }
                _ => Text::new("upstream-unreadable"),
            },
        }
    }

    /// 読めない答え（JSON の形は合うが、要る欄が無い・値が違う）の訳。
    pub(crate) fn unreadable(&self, operation: &str) -> Text {
        self.log(operation, "unreadable answer");
        Text::new("upstream-unreadable")
    }

    fn log(&self, operation: &str, error: impl std::fmt::Display) {
        tracing::warn!(upstream = self.name, api = self.api, operation, %error, "呼ぶ先に聞けない");
    }
}

/// 操作の名（`ListUsage`）。生成した client の、操作ごとの誤りの型の名（`…::ListUsageError`）から引く。
fn operation<E>() -> &'static str {
    let name = std::any::type_name::<E>();
    let name = name.rsplit("::").next().unwrap_or(name);
    name.strip_suffix("Error").unwrap_or(name)
}

/// 記録に書く字。
///
/// - 誤りの答え（2xx でない）は、HTTP の状態と、誤りの型の名まで。呼ぶ先の誤りの `message` は本文の字なので、書かない。
/// - 読めない答え（2xx）は、状態と、訳の鎖（合わない所の位置と種類）。
/// - 答えが無ければ（つながらない・時間切れ）、訳の鎖。
///
/// `DisplayErrorContext` は、答えの本文まで書くので使わない。
fn cause<E>(e: &SdkError<E, HttpResponse>) -> String
where
    E: std::error::Error + ProvideErrorMetadata + 'static,
{
    let mut out = String::new();
    if let Some(response) = e.raw_response() {
        let status = response.status();
        out = format!("{} ", status.as_u16());
        if !status.is_success() {
            let code = e.as_service_error().and_then(|e| e.code());
            return out + code.unwrap_or("（型の名が無い）");
        }
    }
    out + &chain(e)
}

/// 誤りと、その訳の鎖（`client error (Connect): tcp connect error: …`）。
fn chain(e: &dyn std::error::Error) -> String {
    let mut out = e.to_string();
    let mut source = e.source();
    while let Some(e) = source {
        out.push_str(": ");
        out.push_str(&e.to_string());
        source = e.source();
    }
    out
}

/// 呼ぶ先の時刻を、UNIX のミリ秒にする。
pub fn millis(at: DateTime) -> i64 {
    at.to_millis().unwrap_or_default()
}

pub(crate) fn slow() -> Text {
    Text::new("upstream-slow")
}
