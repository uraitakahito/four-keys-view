//! 画面の試験に共通の道具。
// 試験の file ごとに、使う物が違う。
#![allow(dead_code)]

use egui_kittest::Harness;
use four_keys_view_app::{App, Effect, Failure, Lang};

const LINKS: &str = r#"{"heptascope": "http://127.0.0.1:8804"}"#;

/// 画面を、試験の枠に載せる。日本語の字は試験の font に無いので、幅は見ない。
pub fn harness(app: App) -> Harness<'static, App> {
    sized(app, egui::vec2(1280.0, 800.0))
}

/// 画面を、大きさ `size` の枠に載せる。
pub fn sized(app: App, size: egui::Vec2) -> Harness<'static, App> {
    let mut harness = Harness::builder()
        .with_size(size)
        .allow_missing_glyphs()
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    harness.run();
    harness
}

/// 引数 `search` の画面を開き、初めの読み（`url`）に `answer` を渡した画面。
pub fn opened(search: &str, url: &str, answer: Result<Vec<u8>, Failure>) -> Harness<'static, App> {
    let mut app = App::new(Lang::Ja, search);
    answer_fetch(&mut app, url, answer);
    harness(app)
}

/// 頼まれた読みのうち、`url` の物に答える（外の画面の URL の読みにも、在れば答える）。
pub fn answer_fetch(app: &mut App, url: &str, answer: Result<Vec<u8>, Failure>) {
    let effects = app.take_effects();
    for effect in &effects {
        if let Effect::Fetch(fetch) = effect
            && fetch.url == "/api/links"
        {
            app.answered(fetch.id, Ok(LINKS.as_bytes().to_vec()));
        }
    }
    let id = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Fetch(fetch) if fetch.url == url => Some(fetch.id),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{url} を読んでいない: {effects:?}"));
    app.answered(id, answer);
}
