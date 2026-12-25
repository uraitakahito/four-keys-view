// 入口（/）を、本物の four-keys-view-server を相手に、本物のブラウザで開く。画面は canvas 1 枚（egui）で DOM を持たないので、
// 見るのは `document.body` の `data-` の欄と、題と、console。
import { expect, test } from '@playwright/test';
import { body, collectProblems, openReady } from './helpers';

test('入口を開くと、画面が起き、題が出る（console の誤りと CSP の違反は 0）', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page);
  await expect(page).toHaveTitle('four-keys-view');
  await expect(page.locator('canvas#screen')).toBeVisible();
  // ブラウザの言葉（playwright.config.ts の locale は ja-JP）で起きる。
  await expect(body(page)).toHaveAttribute('data-lang', 'ja');
  expect(problems).toEqual([]);
});
