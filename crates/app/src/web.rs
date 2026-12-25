//! ブラウザの入口（wasm の時だけ）。JavaScript（`boot.js`）が [`WebHandle`] を作り、canvas を渡して起こす。
//!
//! 画面（[`App`]）を canvas に出す。ここは薄い層:
//! - ブラウザの言葉（`navigator.language`）と、開いた URL の引数（`location.search`）を渡す。戻る・進む（`popstate`）でも渡し直す。
//! - 画面の頼み（[`Effect`]）を行う: 同じ源の server の `/api/…` を読む（ehttp。ブラウザの fetch。CSP の `connect-src 'self'`）・
//!   URL を替えて履歴に積む・新しいタブで開く・URL を写す。
//! - 画面の今の状態を、`document.body` の `data-` の欄に書く（`data-state`・`data-lang`・`data-four-keys`。ブラウザの試験が読む）。
//! - 起こしたら canvas に focus を置く（egui は canvas の key だけを聞く）。
use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::i18n::Lang;
use crate::{App, Effect, Failure, Fetch, Status, theme};

/// 新しいタブで開く時の決まり（開いた先から、この画面に触れさせない）。
const OPEN_FEATURES: &str = "noopener,noreferrer";

/// JavaScript から起こす取っ手。
#[wasm_bindgen]
pub struct WebHandle {
    runner: eframe::WebRunner,
}

#[wasm_bindgen]
impl WebHandle {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        // 誤りを、ブラウザの console に出す（2 度目の初めは、何もしない）。
        eframe::WebLogger::init(log::LevelFilter::Info).ok();
        Self {
            runner: eframe::WebRunner::new(),
        }
    }

    /// canvas に画面を出す。
    #[wasm_bindgen]
    pub async fn start(&self, canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let lang = Lang::from_browser(&window.navigator().language().unwrap_or_default());
        let focused = canvas.clone();
        self.runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    theme::apply(&cc.egui_ctx);
                    Ok(Box::new(Shell::new(&cc.egui_ctx, lang)))
                }),
            )
            .await?;
        if let Err(error) = focused.focus() {
            log::warn!("canvas に focus を置けない: {error:?}");
        }
        Ok(())
    }
}

/// 読みの答え（頼みの番号と、答え）。
type Answer = (u64, Result<Vec<u8>, Failure>);

/// 画面と、ブラウザとのつなぎ。
struct Shell {
    app: App,
    /// 読みの答えを、描く糸に渡す。
    answers: (Sender<Answer>, Receiver<Answer>),
    /// 戻る・進むで、URL が替わった。
    popped: Rc<Cell<bool>>,
    /// `popstate` の聞き手（落とすと外れるので、持っておく）。
    _popstate: Closure<dyn FnMut()>,
    /// `data-` の欄に書いてある状態。
    written: Option<Status>,
}

impl Shell {
    fn new(ctx: &egui::Context, lang: Lang) -> Self {
        let popped = Rc::new(Cell::new(false));
        let popstate = Closure::new({
            let (popped, ctx) = (popped.clone(), ctx.clone());
            move || {
                popped.set(true);
                ctx.request_repaint();
            }
        });
        if let Some(window) = web_sys::window() {
            let listener = popstate.as_ref().unchecked_ref();
            if let Err(error) = window.add_event_listener_with_callback("popstate", listener) {
                log::error!("戻る・進むを聞けない: {error:?}");
            }
        }
        Self {
            app: App::new(lang, &search()),
            answers: channel(),
            popped,
            _popstate: popstate,
            written: None,
        }
    }

    fn perform(&self, effect: Effect, ctx: &egui::Context) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let done = match effect {
            Effect::Fetch(Fetch { id, url }) => {
                self.request(id, ehttp::Request::get(url), ctx);
                Ok(())
            }
            Effect::Push(url) => window
                .history()
                .and_then(|history| history.push_state_with_url(&JsValue::NULL, "", Some(&url))),
            Effect::Open(url) => window
                .open_with_url_and_target_and_features(&url, "_blank", OPEN_FEATURES)
                .map(|_| ()),
            Effect::CopyUrl(url) => {
                let origin = if url.starts_with('/') {
                    window.location().origin().unwrap_or_default()
                } else {
                    String::new()
                };
                ctx.copy_text(format!("{origin}{url}"));
                Ok(())
            }
        };
        if let Err(error) = done {
            log::error!("ブラウザに頼めない: {error:?}");
        }
    }

    /// server に送り、答えを画面に渡す。
    fn request(&self, id: u64, request: ehttp::Request, ctx: &egui::Context) {
        let (answers, ctx) = (self.answers.0.clone(), ctx.clone());
        let url = request.url.clone();
        ehttp::fetch(request, move |response| {
            let answer = match response {
                Ok(response) if response.ok => Ok(response.bytes),
                Ok(response) => Err(Failure::Answered {
                    status: response.status,
                    body: response.bytes,
                }),
                Err(error) => {
                    log::warn!("{url} が答えない: {error}");
                    Err(Failure::Unreachable)
                }
            };
            // 画面が無くなった後の答えは、捨てる。
            answers.send((id, answer)).ok();
            ctx.request_repaint();
        });
    }
}

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok((id, answer)) = self.answers.1.try_recv() {
            self.app.answered(id, answer);
        }
        if self.popped.take() {
            self.app.moved(&search());
        }
        self.app.ui(ui);
        let ctx = ui.ctx().clone();
        for effect in self.app.take_effects() {
            self.perform(effect, &ctx);
        }
        let status = self.app.status();
        if self.written.as_ref() != Some(&status) {
            write(&status);
            self.written = Some(status);
        }
    }
}

/// 今の URL の引数（`?…`）。
fn search() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// 今の状態を、`document.body` の `data-` の欄に書く。
fn write(status: &Status) {
    let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    else {
        return;
    };
    let data = body.dataset();
    for (name, value) in [
        ("state", status.state),
        ("lang", status.lang),
        ("fourKeys", status.four_keys),
    ] {
        if let Err(error) = data.set(name, value) {
            log::warn!("data-{name} を書けない: {error:?}");
        }
    }
}
