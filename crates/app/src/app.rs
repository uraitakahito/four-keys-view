//! 画面の全部の状態と、描く所（移す前の画面の状態から、Four Keys の画面が使う所を写した物）。
//!
//! HTTP・URL・ブラウザには触れない。頼みたいことは [`Effect`] で出し、外（ブラウザの入口 `web.rs` か、試験）が行う。
use egui::{CentralPanel, Panel, RichText, Ui};
use four_keys_view_core::four_keys::{API, FourKeys, PATH};
use four_keys_view_core::links::Links;
use four_keys_view_core::query::{self, Pairs};
use four_keys_view_core::{NAME, VERSION};

use crate::four_keys;
use crate::i18n::{self, Lang, t_with};
use crate::link::Follow;
use crate::parts::remote;
use crate::remote::{Failure, Fetch, Remote};
use crate::theme::colors;

/// 画面の外に頼むこと。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// server から読む。答えは [`App::answered`] に渡す。
    Fetch(Fetch),
    /// 今の URL をこの path に替え、履歴に 1 つ積む。
    Push(String),
    /// 新しいタブで開く（`http://`・`https://` の URL か、`/` で始まる path だけ）。
    Open(String),
    /// この URL を写す（path なら、頭に今の origin を足す）。
    CopyUrl(String),
}

/// 画面の今の状態（ブラウザでは `document.body` の `data-` の欄に書く。ブラウザの試験が読む）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// `ready`（描けた）。
    pub state: &'static str,
    /// 今の言葉（`ja`・`en`）。
    pub lang: &'static str,
    /// `/api/four-keys` の読み（`loading`・`ready`・`failed`）。
    pub four_keys: &'static str,
}

/// 画面の全部。
pub struct App {
    lang: Lang,
    /// 今の URL の引数（画面の path は [`PATH`] だけ）。
    query: Pairs,
    links: Remote<Links>,
    four_keys: Remote<FourKeys>,
    effects: Vec<Effect>,
    /// 次の読みの頼みの番号。
    next_id: u64,
}

impl App {
    /// 言語 `lang` で、URL の引数 `search`（`?…`）の画面を開く。
    pub fn new(lang: Lang, search: &str) -> Self {
        let mut app = Self {
            lang,
            query: Pairs::new(),
            links: Remote::default(),
            four_keys: Remote::default(),
            effects: Vec::new(),
            next_id: 0,
        };
        app.moved(search);
        app
    }

    /// 今の言葉。
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// 頼みたいことを取り出す。
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    /// 読みの答えを受ける。
    pub fn answered(&mut self, id: u64, answer: Result<Vec<u8>, Failure>) {
        self.links.answered(id, &answer);
        self.four_keys.answered(id, &answer);
    }

    /// URL の引数が替わった（開いた・移った・ブラウザの戻ると進む）。
    pub fn moved(&mut self, search: &str) {
        self.query = query::parse(search);
        self.reload();
    }

    /// 読み直す（外の画面の URL も、まだ読めていなければ読む）。引数は、そのまま server に渡す（確かめるのは server）。
    pub fn reload(&mut self) {
        if self.links.data().is_none() {
            self.fetch("/api/links", |app| &mut app.links);
        }
        let url = query::url(API, &self.query);
        self.fetch(&url, |app| &mut app.four_keys);
    }

    fn fetch<T: serde::de::DeserializeOwned>(
        &mut self,
        url: &str,
        which: impl Fn(&mut Self) -> &mut Remote<T>,
    ) {
        let id = self.next_id;
        self.next_id += 1;
        let fetch = which(self).fetch(id, url);
        self.effects.push(Effect::Fetch(fetch));
    }

    /// 画面の今の状態。
    pub fn status(&self) -> Status {
        Status {
            state: "ready",
            lang: self.lang.id(),
            four_keys: self.four_keys.state(),
        }
    }

    /// 描く: 上の帯に製品の名と版、その下に Four Keys の画面。
    pub fn ui(&mut self, ui: &mut Ui) {
        i18n::set(self.lang);
        let mut follow = Vec::new();
        Panel::top("bar").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(NAME).size(17.0));
                let version = t_with("version", [("version", VERSION.into())]);
                ui.label(RichText::new(version).small().color(colors(ui).mute));
            });
        });
        let mut reload = false;
        CentralPanel::default().show(ui, |ui| {
            reload = remote(ui, &self.four_keys, |ui, data| {
                four_keys::show(ui, data, self.links.data(), &mut follow);
            });
        });
        if reload {
            self.reload();
        }
        for follow in follow {
            self.follow(follow);
        }
    }

    fn follow(&mut self, follow: Follow) {
        match follow {
            Follow::Go(href) => self.go(href),
            Follow::Open(href) => self.open(href),
            Follow::Copy(href) => self.effects.push(Effect::CopyUrl(href)),
        }
    }

    /// 移る。この画面の path（[`PATH`]）だけを、この画面の中で移り、ほかは新しいタブで開く。
    fn go(&mut self, href: String) {
        let (path, search) = href.split_once('?').unwrap_or((&href, ""));
        if path != PATH {
            self.open(href);
            return;
        }
        // 引数は、いつも同じ形に組み直す（ブラウザが返す URL とは、% で包む字が違うことが在る）。
        let query = query::parse(search);
        if query == self.query {
            // 今と同じ URL は、ブラウザの link と同じく、履歴に積まずに読み直す。
            self.reload();
        } else {
            let url = query::url(PATH, &query);
            self.moved(url.split_once('?').map_or("", |(_, search)| search));
            self.effects.insert(0, Effect::Push(url));
        }
    }

    /// 新しいタブで開く。開くのは `http://`・`https://` の URL と、`/` で始まる path だけ（答えの中の `javascript:` などの
    /// 字を開かない）。
    fn open(&mut self, href: String) {
        if ["http://", "https://", "/"]
            .iter()
            .any(|head| href.starts_with(head))
        {
            self.effects.push(Effect::Open(href));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 開くのは_http_の_url_と_この_server_の_path_だけ() {
        let mut app = App::new(Lang::Ja, "");
        app.take_effects();
        for href in ["javascript:alert(1)", "data:text/html,x", "file:///etc", ""] {
            app.follow(Follow::Go(href.to_owned()));
            app.follow(Follow::Open(href.to_owned()));
        }
        assert_eq!(app.take_effects(), []);
        for href in [
            "https://example.com/",
            "http://127.0.0.1:8804/",
            "/licenses/",
        ] {
            app.follow(Follow::Open(href.to_owned()));
            assert_eq!(app.take_effects(), [Effect::Open(href.to_owned())]);
        }
    }
}
