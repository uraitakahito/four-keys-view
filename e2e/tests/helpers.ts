// 試験の道具。
import { expect, type Page } from '@playwright/test';

/** 試験する four-keys-view（baseURL と同じ）。 */
export const SERVER = `http://127.0.0.1:${process.env.FOUR_KEYS_VIEW_E2E_PORT}`;

/** four-keys・castlist の代わり（e2e/stub.mjs）。 */
export const STUB = `http://127.0.0.1:${process.env.FOUR_KEYS_VIEW_E2E_STUB_PORT}`;

/** console の誤り・script の例外・CSP の違反を集める。警告は数えない。 */
export function collectProblems(page: Page): string[] {
  const problems: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'error') problems.push(`console: ${message.text()}`);
  });
  page.on('pageerror', (error) => problems.push(`pageerror: ${error.message}`));
  void page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (e) => console.error(`csp: ${e.violatedDirective} ${e.blockedURI}`));
  });
  return problems;
}

/** `document.body` の `data-` の欄（画面が書く今の状態。crates/app/src/web.rs の write）。 */
export const body = (page: Page) => page.locator('body');

/** 入口（`url`）を開き、画面が描ける（`data-state` が `ready`）まで待つ。 */
export async function openReady(page: Page, url = '/'): Promise<void> {
  await page.goto(url);
  await expect(body(page)).toHaveAttribute('data-state', 'ready');
}
