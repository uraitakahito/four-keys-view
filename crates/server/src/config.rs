//! 設定（環境変数）。起きる時に 1 度読み、形が違えば起きない。
//!
//! | 名 | 中身 | 既定 |
//! |---|---|---|
//! | `FOUR_KEYS_VIEW_LISTEN` | 待ち受ける所 | `127.0.0.1:8821` |
//! | `FOUR_KEYS_VIEW_FOUR_KEYS_URL` | four-keys の API の聞く先。`http://<host>:<port>` の形 | `http://127.0.0.1:8807` |
//! | `FOUR_KEYS_VIEW_CASTLIST_URL` | castlist の API の聞く先。`http://<host>:<port>` の形 | `http://127.0.0.1:8802` |
//! | `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL` | 画面から heptascope を開く URL の頭。`http://<host>:<port>` の形 | `http://127.0.0.1:8804` |
//!
//! ここに無い名は読まない。空の値は、無いのと同じ。
//! 聞く先は、server だけが読む先（画面は読まず、CSP にも書かない）。heptascope の URL の頭は、ブラウザが link で開く先
//! （server は聞かない。画面には `/api/links` で渡す）。

/// 待ち受ける所の既定。host の中からだけ届く所。
pub const DEFAULT_LISTEN: &str = "127.0.0.1:8821";

/// four-keys の API の聞く先の既定。
pub const DEFAULT_FOUR_KEYS_URL: &str = "http://127.0.0.1:8807";

/// castlist の API の聞く先の既定。
pub const DEFAULT_CASTLIST_URL: &str = "http://127.0.0.1:8802";

/// heptascope を開く URL の頭の既定。
pub const DEFAULT_HEPTASCOPE_LINK_URL: &str = "http://127.0.0.1:8804";

/// 読んだ設定。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// 待ち受ける所（`FOUR_KEYS_VIEW_LISTEN`）。
    pub listen: String,
    /// four-keys の API の聞く先（`FOUR_KEYS_VIEW_FOUR_KEYS_URL`）。
    pub four_keys: Upstream,
    /// castlist の API の聞く先（`FOUR_KEYS_VIEW_CASTLIST_URL`）。
    pub castlist: Upstream,
    /// 画面から heptascope を開く URL の頭（`FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL`。`http://<host>:<port>`。後ろの `/` は無い）。
    pub heptascope_link: String,
}

/// 呼ぶ先の API の聞く先。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upstream {
    /// つなぐ先（`<host>:<port>`）。
    pub authority: String,
}

impl Upstream {
    /// 聞く先の URL（記録に書く字）。
    pub fn url(&self) -> String {
        format!("http://{}", self.authority)
    }
}

impl Settings {
    /// 環境変数から読む。形が違えば、その訳。
    pub fn from_env() -> Result<Self, String> {
        Self::read(|name| std::env::var(name).ok())
    }

    /// 名から値を引く関数で読む（試験は環境変数を使わずに呼ぶ）。空の値は、無いのと同じ。
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let get = |name: &str| get(name).filter(|v| !v.is_empty());
        let upstream = |name: &str, default: &str| {
            let url = get(name).unwrap_or_else(|| default.to_owned());
            let authority = parse_upstream(&url).ok_or_else(|| {
                format!(
                    "{name} は http://<host>:<port> の形で、host は英数字と . - だけ、port は 1〜65535（{url}）"
                )
            })?;
            Ok::<_, String>(Upstream { authority })
        };
        Ok(Self {
            listen: get("FOUR_KEYS_VIEW_LISTEN").unwrap_or_else(|| DEFAULT_LISTEN.to_owned()),
            four_keys: upstream("FOUR_KEYS_VIEW_FOUR_KEYS_URL", DEFAULT_FOUR_KEYS_URL)?,
            castlist: upstream("FOUR_KEYS_VIEW_CASTLIST_URL", DEFAULT_CASTLIST_URL)?,
            // 開く先も、聞く先と同じ形だけを受ける。
            heptascope_link: upstream(
                "FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL",
                DEFAULT_HEPTASCOPE_LINK_URL,
            )?
            .url(),
        })
    }
}

/// 聞く先 `http://<host>:<port>` から、つなぐ先（`<host>:<port>`）を取り出す。後ろの `/` 1 つは受ける。
/// パス・`?`・`#`・利用者の名（`user@`）・`https://` は受けない。
fn parse_upstream(url: &str) -> Option<String> {
    let rest = url.strip_prefix("http://")?;
    let authority = rest.strip_suffix('/').unwrap_or(rest);
    host_port(authority).then(|| authority.to_owned())
}

/// `<host>:<port>` の形か（host は英数字と `.`・`-`、port は 1〜65535）。
fn host_port(authority: &str) -> bool {
    let Some((host, port)) = authority.rsplit_once(':') else {
        return false;
    };
    let host_ok = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    let port_ok =
        port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|p| p > 0);
    host_ok && port_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pairs: &[(&str, &str)]) -> Result<Settings, String> {
        Settings::read(|name| {
            pairs
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| (*v).to_owned())
        })
    }

    #[test]
    fn 何も書かなければ既定() {
        let settings = read(&[]).unwrap();
        assert_eq!(settings.listen, "127.0.0.1:8821");
        assert_eq!(settings.four_keys.authority, "127.0.0.1:8807");
        assert_eq!(settings.four_keys.url(), "http://127.0.0.1:8807");
        assert_eq!(settings.castlist.authority, "127.0.0.1:8802");
        assert_eq!(settings.castlist.url(), "http://127.0.0.1:8802");
        assert_eq!(settings.heptascope_link, "http://127.0.0.1:8804");
        assert_eq!(DEFAULT_HEPTASCOPE_LINK_URL, "http://127.0.0.1:8804");
        assert_eq!(DEFAULT_LISTEN, "127.0.0.1:8821");
        assert_eq!(DEFAULT_FOUR_KEYS_URL, "http://127.0.0.1:8807");
        assert_eq!(DEFAULT_CASTLIST_URL, "http://127.0.0.1:8802");
    }

    #[test]
    fn 書いた値を使い_空の値は無いのと同じ() {
        let settings = read(&[
            ("FOUR_KEYS_VIEW_LISTEN", "127.0.0.1:18821"),
            ("FOUR_KEYS_VIEW_FOUR_KEYS_URL", "http://four-keys.box:8080"),
            ("FOUR_KEYS_VIEW_CASTLIST_URL", "http://castlist.box:8080"),
            (
                "FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL",
                "http://127.0.0.1:18804/",
            ),
        ])
        .unwrap();
        assert_eq!(settings.listen, "127.0.0.1:18821");
        assert_eq!(settings.four_keys.authority, "four-keys.box:8080");
        assert_eq!(settings.castlist.authority, "castlist.box:8080");
        assert_eq!(settings.heptascope_link, "http://127.0.0.1:18804");
        let empty = read(&[
            ("FOUR_KEYS_VIEW_LISTEN", ""),
            ("FOUR_KEYS_VIEW_FOUR_KEYS_URL", ""),
            ("FOUR_KEYS_VIEW_CASTLIST_URL", ""),
            ("FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL", ""),
        ])
        .unwrap();
        assert_eq!(empty, read(&[]).unwrap());
    }

    #[test]
    fn 聞く先の後ろの_slash_は_1_つだけ受ける() {
        let settings = read(&[
            ("FOUR_KEYS_VIEW_FOUR_KEYS_URL", "http://127.0.0.1:8807/"),
            ("FOUR_KEYS_VIEW_CASTLIST_URL", "http://127.0.0.1:8802/"),
        ])
        .unwrap();
        assert_eq!(settings.four_keys.authority, "127.0.0.1:8807");
        assert_eq!(settings.castlist.authority, "127.0.0.1:8802");
    }

    #[test]
    fn 聞く先の形が違えば_名と字を添えて断る() {
        for name in [
            "FOUR_KEYS_VIEW_FOUR_KEYS_URL",
            "FOUR_KEYS_VIEW_CASTLIST_URL",
            "FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL",
        ] {
            for url in [
                "127.0.0.1:8807",
                "https://127.0.0.1:8807",
                "http://127.0.0.1",
                "http://127.0.0.1:",
                "http://:8807",
                "http://127.0.0.1:0",
                "http://127.0.0.1:65536",
                "http://127.0.0.1:+80",
                "http://127.0.0.1:8807//",
                "http://127.0.0.1:8807/api",
                "http://127.0.0.1:8807?x=1",
                "http://127.0.0.1:8807#x",
                "http://user@127.0.0.1:8807",
                "http://[::1]:8807",
                "http://a b:8807",
            ] {
                assert_eq!(
                    read(&[(name, url)]).unwrap_err(),
                    format!(
                        "{name} は http://<host>:<port> の形で、host は英数字と . - だけ、port は 1〜65535（{url}）"
                    ),
                    "{name} {url}"
                );
            }
        }
    }
}
