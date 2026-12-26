//! four-keys-view の画面（egui）。WebAssembly にして、server が配る。
//!
//! 今は骨だけ: 題（製品の名）と「作りかけです」と版を出す 1 枚。開発の Four Keys の画面は、次の段で足す。
//! - [`App`]: 画面の状態。HTTP を持たない（ブラウザの言葉も外から渡す。[`App::new`]）。だから native の試験が、画面を見られる。
//! - [`theme`] は、色と、egui の見た目の決まり。
//! - [`i18n`] は、字の言葉（日本語と英語。`locales/*/main.ftl`）。
//! - `web`（wasm の時だけ）: ブラウザの入口。JavaScript（`boot.js`）が呼ぶ `WebHandle`。
pub mod i18n;
pub mod theme;
#[cfg(target_arch = "wasm32")]
mod web;

use egui::RichText;
use four_keys_view_core::{NAME, VERSION};
use i18n::Lang;

/// 画面の今の状態（ブラウザでは `document.body` の `data-` の欄に書く。ブラウザの試験が読む）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// `ready`（描けた）。
    pub state: &'static str,
    /// 今の言葉（`ja`・`en`）。
    pub lang: &'static str,
}

/// 画面の状態。
#[derive(Debug, Default)]
pub struct App {
    lang: Lang,
}

impl App {
    /// 言葉 `lang`（ブラウザの言葉。[`Lang::from_browser`]）で起こす。
    pub fn new(lang: Lang) -> Self {
        Self { lang }
    }

    /// 今の言葉。
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// 画面を描く: 真ん中に、題と「作りかけです」と版。
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() / 3.0);
                ui.heading(RichText::new(NAME).size(32.0).color(theme::FG));
                ui.label(RichText::new(self.lang.t("building")).color(theme::FG));
                ui.label(
                    RichText::new(self.lang.f("version", &[("version", VERSION.into())]))
                        .color(theme::MUTE),
                );
            });
        });
    }

    /// 画面の今の状態。
    pub fn status(&self) -> Status {
        Status {
            state: "ready",
            lang: self.lang.code(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 状態は描けた印と言葉() {
        assert_eq!(
            App::new(Lang::En).status(),
            Status {
                state: "ready",
                lang: "en"
            }
        );
        assert_eq!(App::default().lang(), Lang::Ja);
    }
}
