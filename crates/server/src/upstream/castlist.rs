//! castlist を呼ぶ所（決まりは [`super`]）。使うのは、使用量の行（`ListUsage`）だけ。
use std::time::Duration;

use aws_smithy_types::DateTime;
use castlist_client::Client;
use castlist_client::operation::list_usage::ListUsageOutput;
use castlist_client::types::Usage;
use four_keys_view_core::period::Window;
use four_keys_view_core::text::Text;
use four_keys_view_core::usage::Cut;
use tokio::time::{Instant, timeout_at};

use super::{Failure, TIMEOUT, Upstream, ask, slow};

/// ページをみな引く期限を、問い 1 つの時間切れ（[`TIMEOUT`]）より前に置く幅。同じ時刻だと、2 ページ目より後の問いの時間切れが
/// 先に来て、読めた行を捨てる。
const DEADLINE_MARGIN: Duration = Duration::from_millis(250);

/// ListUsage の 1 ページの行の数（castlist の上限）と、引くページの上限。
const USAGE_PAGE_SIZE: i32 = 1000;
const USAGE_MAX_PAGES: usize = 50;

/// 期間の内の、使用量の行（ListUsage のページを、みな引いた物）。
pub struct UsageRows {
    pub rows: Vec<Usage>,
    /// 途中で止めた訳（`rows` は、そこまでの分）。
    pub cut: Option<Cut>,
}

impl Upstream<Client> {
    /// 期間の内の、使用量の行。次のページの印をたどって、みな引く（[`USAGE_MAX_PAGES`] ページまで）。
    ///
    /// 待つのは、全部のページで [`TIMEOUT`] まで。初めのページが間に合わなければ誤り、2 ページ目より後なら、読めた分を返す。
    pub async fn usage(&self, window: Window) -> Result<UsageRows, Failure> {
        let deadline = Instant::now() + TIMEOUT - DEADLINE_MARGIN;
        let Ok(first) = timeout_at(deadline, self.usage_page(window, None)).await else {
            self.log("ListUsage", "timeout");
            return Err(Failure::Unavailable(slow()));
        };
        let mut page = first?;
        let mut out = UsageRows {
            rows: Vec::new(),
            cut: None,
        };
        for asked in 1.. {
            // 生成した client は、答えに無い欄を空の並びと空の字で埋める。行が在るのにセッションが空・id が空なら、
            // 読めない答えとする。
            let sessions = page.sessions.unwrap_or_default();
            if sessions.is_empty() && !page.usage.is_empty() {
                return Err(Failure::Unavailable(self.unreadable("ListUsage")));
            }
            for row in page.usage {
                if row.session_id.as_deref().is_none_or(str::is_empty) {
                    return Err(Failure::Unavailable(self.unreadable("ListUsage")));
                }
                out.rows.push(row);
            }
            let Some(token) = page.next_token else { break };
            if asked == USAGE_MAX_PAGES {
                out.cut = Some(Cut::Rows);
                break;
            }
            let next = self.usage_page(window, Some(token));
            page = match timeout_at(deadline, next).await {
                Ok(Ok(next)) => next,
                // 次のページの印を断られた: 人の打った問いの誤りではない。
                Ok(Err(Failure::Rejected(detail))) => {
                    let why = Text::new("upstream-next-page").with("detail", detail);
                    return Err(Failure::Unavailable(why));
                }
                Ok(Err(e)) => return Err(e),
                Err(_) => {
                    self.log("ListUsage", "timeout");
                    out.cut = Some(Cut::Time);
                    break;
                }
            };
        }
        Ok(out)
    }

    /// ListUsage の 1 ページ。
    async fn usage_page(
        &self,
        window: Window,
        token: Option<String>,
    ) -> Result<ListUsageOutput, Failure> {
        self.client
            .list_usage()
            .from(DateTime::from_millis(window.from))
            .to(DateTime::from_millis(window.to))
            .max_results(USAGE_PAGE_SIZE)
            .set_next_token(token)
            .customize()
            .mutate_request(ask())
            .send()
            .await
            .map_err(|e| self.failure(&e))
    }
}
