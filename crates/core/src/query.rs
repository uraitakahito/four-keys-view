//! URL の引数（`?名=値&…`）を、名と値の並びで読み書きする。

pub type Pairs = Vec<(String, String)>;

/// 引数の字（頭の `?` は、在っても無くてもよい）を読む。空の値は、付けなかったのと同じに扱う。
pub fn parse(search: &str) -> Pairs {
    let search = search.strip_prefix('?').unwrap_or(search);
    form_urlencoded::parse(search.as_bytes())
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect()
}

/// 名 `name` の初めの値。
pub fn one<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, value)| value.as_str())
}

/// `path` に引数を付けた URL（引数が無ければ `path` だけ）。
pub fn url(path: &str, pairs: &[(String, String)]) -> String {
    if pairs.is_empty() {
        return path.to_owned();
    }
    let query: Vec<String> = pairs
        .iter()
        .map(|(name, value)| format!("{}={}", encode(name), encode(value)))
        .collect();
    format!("{path}?{}", query.join("&"))
}

/// 値を % で包む（英数字と `-._~:` の外）。
pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~:".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 読んで_同じ形に書き直す() {
        let pairs = parse("?recorded=true&empty=&a%20b=c%2Fd");
        assert_eq!(
            pairs,
            [
                ("recorded".to_owned(), "true".to_owned()),
                ("a b".to_owned(), "c/d".to_owned())
            ]
        );
        assert_eq!(one(&pairs, "recorded"), Some("true"));
        assert_eq!(one(&pairs, "empty"), None);
        assert_eq!(
            url("/api/four-keys", &pairs),
            "/api/four-keys?recorded=true&a%20b=c%2Fd"
        );
        assert_eq!(url("/api/four-keys", &[]), "/api/four-keys");
    }
}
