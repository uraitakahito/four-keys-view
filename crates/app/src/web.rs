//! ブラウザの入口（wasm の時だけ）。JavaScript（`boot.js`）が [`WebHandle`] を作り、canvas を渡して起こす。
//!
//! 画面（[`App`]）を canvas に出す。ここは薄い層:
//! - ブラウザの言葉（`navigator.language`）を渡す。
//! - 画面の今の状態を、`document.body` の `data-` の欄に書く（`data-state`・`data-lang`。ブラウザの試験が読む）。
//! - 起こしたら canvas に focus を置く（egui は canvas の key だけを聞く）。
use wasm_bindgen::prelude::*;

use crate::i18n::Lang;
use crate::{App, Status, theme};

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
                    Ok(Box::new(Shell {
                        app: App::new(lang),
                        written: None,
                    }))
                }),
            )
            .await?;
        if let Err(error) = focused.focus() {
            log::warn!("canvas に focus を置けない: {error:?}");
        }
        Ok(())
    }
}

/// 画面と、`data-` の欄に書いてある状態。
struct Shell {
    app: App,
    written: Option<Status>,
}

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.ui(ui);
        let status = self.app.status();
        if self.written.as_ref() != Some(&status) {
            write(&status);
            self.written = Some(status);
        }
    }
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
    for (name, value) in [("state", status.state), ("lang", status.lang)] {
        if let Err(error) = data.set(name, value) {
            log::warn!("data-{name} を書けない: {error:?}");
        }
    }
}
