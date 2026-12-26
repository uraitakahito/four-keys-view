//! 画面（[`App`]）の試験。egui_kittest で部品を名で引いて見る（絵の比べはしない）。
//!
//! 日本語の字は、試験の font に無いので、描けない字を許す（部品は名で引くので、字が描けなくても見られる）。
#![cfg(not(target_arch = "wasm32"))]

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use four_keys_view_app::App;
use four_keys_view_app::i18n::Lang;
use four_keys_view_core::VERSION;

fn harness(app: App) -> Harness<'static, App> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .allow_missing_glyphs()
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    harness.run();
    harness
}

#[test]
fn 題と_作りかけの字と_版を出す() {
    for (lang, building, version) in [
        (Lang::Ja, "作りかけです", format!("版 {VERSION}")),
        (Lang::En, "Under construction", format!("Version {VERSION}")),
    ] {
        let harness = harness(App::new(lang));
        harness.get_by_label("four-keys-view");
        harness.get_by_label(building);
        harness.get_by_label(&version);
    }
}
