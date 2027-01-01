//! 画面の字（日本語と英語）。訳の file（`locales/<言語>/main.ftl`。Fluent の書き方）を build の時に埋め込み、鍵で引く。
//!
//! - 言語は、ブラウザの言葉で決める（[`Lang::from_browser`]。`ja` で始まれば日本語、ほかは英語）。
//!
//! - 画面の code が引くのは [`t`]（差し込みの無い字）と [`t_with`]（差し込みの有る字）。**鍵は、いつも字（`"nav-home"`）で書く**。
//!   試験（`tests/locales.rs`）が、code の鍵と渡す変数の名を拾い、訳の file と突き合わせる。
//! - server が答えに書いた訳（[`Text`]）は [`text`] で組む。server の code の鍵も、同じ試験が突き合わせる。
//! - 引けない鍵は、`t`・`t_with` なら試験と手元で panic する（作りの誤り）。`text` では、鍵と値をそのまま出す（開いたままの画面が、
//!   バージョンの新しい server の、知らない訳を受けることが在る）。
//! - 今の言語は、糸ごとに 1 つ持つ（画面は 1 本の糸で描く）。引いた字を画面の状態に持ち越さない（言語を替えても残るため）。
use std::cell::Cell;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use four_keys_view_core::text::{Arg, Text};

/// 画面の言語。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Ja,
    En,
}

impl Lang {
    /// どの言語も。
    pub const ALL: [Self; 2] = [Self::Ja, Self::En];

    /// id（`ja`・`en`。`data-lang` に書く）。
    pub fn id(self) -> &'static str {
        match self {
            Self::Ja => "ja",
            Self::En => "en",
        }
    }

    /// ブラウザの言葉（`navigator.language`）: `ja` で始まれば日本語、ほかは英語。
    pub fn from_browser(tag: &str) -> Self {
        if tag.to_ascii_lowercase().starts_with("ja") {
            Self::Ja
        } else {
            Self::En
        }
    }

    fn source(self) -> &'static str {
        match self {
            Self::Ja => include_str!("../locales/ja/main.ftl"),
            Self::En => include_str!("../locales/en/main.ftl"),
        }
    }
}

thread_local! {
    static LANG: Cell<Lang> = const { Cell::new(Lang::Ja) };
    /// 字を引く束（[`Lang::ALL`] の順）。
    static BUNDLES: [FluentBundle<FluentResource>; 2] = Lang::ALL.map(bundle);
}

/// 訳の file を読む。字は埋め込んだ物なので、読めなければ作りの誤り（panic）。
fn bundle(lang: Lang) -> FluentBundle<FluentResource> {
    let mut bundle = FluentBundle::new(vec![lang.id().parse().expect("言語の名")]);
    // 差し込んだ値の前後に、向きを隔てる印（U+2068・U+2069）を入れない（font に無い字で、四角に描かれうる）。
    bundle.set_use_isolating(false);
    let resource = FluentResource::try_new(lang.source().to_owned())
        .unwrap_or_else(|(_, errors)| panic!("{}.ftl を読めない: {errors:?}", lang.id()));
    bundle
        .add_resource(resource)
        .unwrap_or_else(|errors| panic!("{}.ftl の鍵が重なる: {errors:?}", lang.id()));
    bundle
}

/// 今の言語。
pub fn lang() -> Lang {
    LANG.with(Cell::get)
}

/// 今の言語を置く。
pub fn set(lang: Lang) {
    LANG.with(|now| now.set(lang));
}

/// 鍵 `key` の字（差し込みの無い字）。
pub fn t(key: &str) -> String {
    must(key, &FluentArgs::new())
}

/// 鍵 `key` の字に、`args`（変数の名と値）を差し込んだ物。
pub fn t_with<'a>(key: &str, args: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>) -> String {
    must(key, &args.into_iter().collect())
}

fn must(key: &str, args: &FluentArgs<'_>) -> String {
    format(key, args).unwrap_or_else(|why| {
        debug_assert!(false, "{} の {key}: {why}", lang().id());
        key.to_owned()
    })
}

/// server が書いた訳。
pub fn text(text: &Text) -> String {
    match text {
        Text::Plain(text) => text.clone(),
        Text::Keyed { key, values } => {
            let args = values
                .iter()
                .map(|(name, value)| (name.as_str(), arg(value)))
                .collect();
            format(key, &args).unwrap_or_else(|_| text.to_string())
        }
    }
}

fn arg(value: &Arg) -> FluentValue<'static> {
    match value {
        Arg::Num(n) => FluentValue::from(*n),
        Arg::Str(text) => FluentValue::from(text.clone()),
        Arg::List { list } => FluentValue::from(list.join(&t("list-separator"))),
        Arg::Text(inner) => FluentValue::from(text(inner)),
    }
}

fn format(key: &str, args: &FluentArgs<'_>) -> Result<String, String> {
    BUNDLES.with(|bundles| {
        let bundle = &bundles[lang() as usize];
        let pattern = bundle
            .get_message(key)
            .and_then(|message| message.value())
            .ok_or("鍵が無い")?;
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(args), &mut errors);
        if errors.is_empty() {
            Ok(text.into_owned())
        } else {
            Err(format!("{errors:?}"))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 言葉はブラウザの言葉から決める() {
        assert_eq!(Lang::from_browser("ja-JP"), Lang::Ja);
        assert_eq!(Lang::from_browser("JA"), Lang::Ja);
        assert_eq!(Lang::from_browser("en-US"), Lang::En);
        assert_eq!(Lang::from_browser("fr"), Lang::En);
        assert_eq!(Lang::from_browser(""), Lang::En);
        assert_eq!(Lang::Ja.id(), "ja");
        assert_eq!(Lang::En.id(), "en");
    }

    #[test]
    fn 差し込みを埋め_向きの印を入れず_server_の訳の中の訳と並びも組む() {
        set(Lang::Ja);
        assert_eq!(
            t_with("version", [("version", "1.2.3".into())]),
            "バージョン 1.2.3"
        );
        let why = Text::new("params-unknown")
            .with("name", "week")
            .with("known", ["recorded", "x"]);
        assert_eq!(text(&why), "知らない引数: week（使えるのは recorded・x）");
        let nested = Text::new("upstream-failed")
            .with("service", "four-keys")
            .with("why", Text::new("upstream-slow"));
        set(Lang::En);
        assert!(
            text(&nested).starts_with("Cannot ask four-keys (no answer in time)"),
            "{}",
            text(&nested)
        );
        // 鍵の無い字は、そのまま出す。
        assert_eq!(text(&Text::plain("断った訳")), "断った訳");
        set(Lang::Ja);
    }
}
