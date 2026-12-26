// Four Keys の画面（/）が、偽の four-keys・castlist（e2e/stub.mjs）から読んで、本物のブラウザで起きる。前の画面の e2e の
// `/four-keys/` の確かめに当たる。画面は canvas 1 枚なので、見るのは `data-` の欄と、画面が読んだ API の答え。
// 前の画面の URL `/four-keys/?<引数>` は `/?<引数>` へ 308 で送られるので、引数つきの URL でも同じ画面になることを見る。
import { expect, test } from '@playwright/test';
import { body, collectProblems, openReady } from './helpers';

const API = '/api/four-keys';

/** 週ごとの数の節の様子と、デプロイの数の和（stub.mjs は今の週に 2 つ）。 */
const saw = ({ recorded, report }: any) => [
  recorded,
  report.metrics.state,
  report.metrics.data?.weeks.reduce((sum: number, week: any) => sum + week.deployments, 0),
  report.costGap,
];

for (const { url, asked, want } of [
  { url: '/', asked: API, want: [false, 'ready', 2, null] },
  { url: '/?recorded=true', asked: `${API}?recorded=true`, want: [true, 'ready', 2, null] },
]) {
  test(`${url} を開くと、${asked} を読んで Four Keys の画面が起きる（console の誤りと CSP の違反は 0）`, async ({ page }) => {
    const problems = collectProblems(page);
    const answer = page.waitForResponse((r) => {
      const at = new URL(r.url());
      return at.pathname + at.search === asked;
    });
    await openReady(page, url);
    expect(saw(await (await answer).json()), `${asked} の中身`).toEqual(want);
    await expect(body(page)).toHaveAttribute('data-four-keys', 'ready');
    // 描けている（一色のままでない）。
    const picture = await page.screenshot();
    expect(picture.length, '画面の絵の大きさ').toBeGreaterThan(10_000);
    expect(problems).toEqual([]);
  });
}

test('知らない引数は、server が断り、画面はその訳を出す', async ({ page }) => {
  const answer = page.waitForResponse((r) => new URL(r.url()).pathname === API);
  await openReady(page, '/?week=1');
  const refused = await answer;
  expect(refused.status()).toBe(400);
  expect((await refused.json()).why).toEqual({ key: 'params-unknown', values: { known: { list: ['recorded'] }, name: 'week' } });
  await expect(body(page)).toHaveAttribute('data-four-keys', 'failed');
});
