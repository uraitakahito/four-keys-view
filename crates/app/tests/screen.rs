//! 画面（[`App`]）の頭の試験。egui_kittest で部品を名で引いて見る（絵の比べはしない）。Four Keys の中身は `tests/four_keys.rs`。
//!
//! 日本語の字は、試験の font に無いので、描けない字を許す（部品は名で引くので、字が描けなくても見られる）。
#![cfg(not(target_arch = "wasm32"))]

mod common;

use egui_kittest::kittest::Queryable as _;
use four_keys_view_app::{App, Effect, Lang, Status};
use four_keys_view_core::VERSION;

#[test]
fn 上の帯に題と版を出し_読む間は読み込み中() {
    for (lang, loading, version) in [
        (Lang::Ja, "読み込み中…", format!("版 {VERSION}")),
        (Lang::En, "Loading…", format!("Version {VERSION}")),
    ] {
        let harness = common::harness(App::new(lang, ""));
        harness.get_by_label("four-keys-view");
        harness.get_by_label(&version);
        harness.get_by_label(loading);
        assert_eq!(
            harness.state().status(),
            Status {
                state: "ready",
                lang: lang.id(),
                four_keys: "loading"
            }
        );
    }
}

#[test]
fn 開くと_外の画面の頭と_four_keys_を読む() {
    let mut app = App::new(Lang::Ja, "?recorded=true");
    let urls: Vec<String> = app
        .take_effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::Fetch(fetch) => Some(fetch.url),
            _ => None,
        })
        .collect();
    assert_eq!(urls, ["/api/links", "/api/four-keys?recorded=true"]);
    assert_eq!(app.lang(), Lang::Ja);
}

#[test]
fn server_に届かなければ_訳と読み直すを出す() {
    let harness = common::opened(
        "",
        "/api/four-keys",
        Err(four_keys_view_app::Failure::Unreachable),
    );
    let mut harness = harness;
    harness.get_by_label("four-keys-view に届きません");
    harness.get_by_label("読み直す").click();
    harness.run();
    let effects = harness.state_mut().take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Fetch(f) if f.url == "/api/four-keys")),
        "{effects:?}"
    );
}
