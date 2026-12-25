//! link。ブラウザの link と同じ手で動かす: クリックで移り、中クリックと修飾つきのクリックで新しいタブに開き、右クリックの
//! menu から URL を写せる。
use egui::{Response, RichText, Ui};

use crate::i18n::t;
use crate::theme::colors;

/// link を使って、したいこと。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Follow {
    /// 移る（この画面の path でなければ、新しいタブで開く）。
    Go(String),
    /// 新しいタブで開く。
    Open(String),
    /// URL を写す。
    Copy(String),
}

/// 字の link。
pub fn link(ui: &mut Ui, label: &str, href: &str, follow: &mut Vec<Follow>) -> Response {
    let label = RichText::new(label).color(colors(ui).accent);
    let response = ui.link(label);
    press(&response, href, follow);
    menu(&response, href, follow);
    response
}

/// 押したら `href` へ移る（Ctrl か Cmd を押していれば、新しいタブで開く）。
fn press(response: &Response, href: &str, follow: &mut Vec<Follow>) {
    if response.clicked_with_open_in_background() {
        follow.push(Follow::Open(href.to_owned()));
    } else if response.clicked() {
        follow.push(Follow::Go(href.to_owned()));
    }
}

/// 右のボタンのメニュー（新しいタブで開く・URL を写す）。出している間は、毎回呼ぶ。
fn menu(response: &Response, href: &str, follow: &mut Vec<Follow>) {
    response.context_menu(|ui| {
        if ui.button(t("link-open")).clicked() {
            follow.push(Follow::Open(href.to_owned()));
            ui.close();
        }
        if ui.button(t("link-copy")).clicked() {
            follow.push(Follow::Copy(href.to_owned()));
            ui.close();
        }
    });
}
