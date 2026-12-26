// four-keys と castlist の代わり（ブラウザの試験だけが使う。作り物の data）。1 つの server が、両方の代わりをする。
// 答えは、定義（model/four-keys/・model/castlist/）の restJson1 の形で、four-keys-view が読む操作だけに答える（ほかのパスは 404）:
//   GET /healthz                                 どちらの代わりとしても ok
//   GET /api/metrics?from=&to=&recordedOnly=     four-keys の GetMetrics: repo 1 つ（e2e/demo）・今の週にデプロイ 2 つ
//   GET /api/changes                             four-keys の ListChanges: 無い
//   GET /api/incidents?open=true                 four-keys の ListIncidents: 無い
//   GET /api/gaps                                four-keys の ListGaps: 無い
//   GET /api/repos                               four-keys の ListRepos: e2e/demo
//   GET /api/repos/e2e/demo/sync-state           four-keys の GetSyncState: 変更の取り込みの回 1 つ（1 分前）
//   GET /api/usage?from=&to=                     castlist の ListUsage: 今の週の行 1 つ（$1.50）
// 窓は four-keys-view が今の時刻から決めるので、答えの時刻は、どれも問いの引数（from・to）から作る。
//   STUB_LISTEN  待ち受ける所（既定は 127.0.0.1:0。取れた port を、起きた行 `listen=127.0.0.1:<port>` に出す）
import { createServer } from 'node:http';

const WEEK = 7 * 24 * 3_600_000;
const REPO = 'e2e/demo';
const SESSION = '019a0000-0000-7000-8000-000000000001';

function send(response, status, body, headers = {}) {
  response.writeHead(status, { 'content-type': 'application/json', ...headers });
  response.end(JSON.stringify(body));
}
const error = (response, status, kind, message) => send(response, status, { message }, { 'x-amzn-errortype': kind });
const iso = (millis) => new Date(millis).toISOString();

/** ISO の週の名（`2026-W49`）。 */
function weekName(monday) {
  const day = new Date(monday);
  // その週の木曜の年が、ISO の年。
  const thursday = new Date(day.getTime() + 3 * 24 * 3_600_000);
  const year = thursday.getUTCFullYear();
  const first = Date.UTC(year, 0, 4);
  const firstMonday = first - ((new Date(first).getUTCDay() + 6) % 7) * 24 * 3_600_000;
  const week = Math.floor((monday - firstMonday) / WEEK) + 1;
  return `${year}-W${String(week).padStart(2, '0')}`;
}

function numbers(deployments) {
  return { deployments, failedDeployments: 0, inferredFailedDeployments: 0, changes: 0, recoveries: 0 };
}

/** GetMetrics: 窓の 4 週のうち、今の週（いちばん後）にだけデプロイ 2 つ。記した物だけでも同じ。 */
function metrics(from, to) {
  const weeks = [0, 1, 2, 3].map((n) => {
    const monday = from + n * WEEK;
    return { week: weekName(monday), monday: iso(monday).slice(0, 10), numbers: numbers(n === 3 ? 2 : 0) };
  });
  return {
    from: iso(from),
    to: iso(to),
    repos: [
      {
        repo: REPO,
        deployFrom: 'container',
        weeks,
        total: numbers(2),
        levels: { deploymentFrequency: 'medium', leadTime: 'high', changeFailureRate: 'elite' },
      },
    ],
  };
}

/** ListUsage: 今の週の行 1 つ。 */
function usage(to) {
  const at = iso(to - WEEK + 3_600_000);
  const row = {
    id: 'u-e2e', sessionId: SESSION, model: 'claude-opus-5-5', speed: 'standard', serviceTier: 'standard',
    fromAt: at, toAt: at, apiRequestCount: 2,
    inputTokens: 10, outputTokens: 20, cacheReadTokens: 30, cacheWrite5mTokens: 0, cacheWrite1hTokens: 40,
    webSearchRequests: 0, webFetchRequests: 0, costMicroUsd: 1_500_000, peakTotalInputTokens: 30_000,
    buckets: [], sentAt: at, receivedAt: at, clockSkew: false,
  };
  return { asOf: iso(Date.now()), usage: [row], sessions: [{ id: SESSION, name: 'ea-1-swe', labels: {} }] };
}

const server = createServer((request, response) => {
  const url = new URL(request.url ?? '/', 'http://127.0.0.1');
  if (request.method !== 'GET') return error(response, 405, 'MethodNotAllowed', 'GET だけ');
  const time = (name) => Date.parse(url.searchParams.get(name) ?? '');
  switch (url.pathname) {
    case '/healthz':
      return send(response, 200, { status: 'ok', version: '0.0.0', now: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z') });
    case '/api/metrics':
      return send(response, 200, metrics(time('from'), time('to')));
    case '/api/changes':
      return send(response, 200, { changes: [] });
    case '/api/incidents':
      return send(response, 200, { incidents: [] });
    case '/api/gaps':
      return send(response, 200, { gaps: [] });
    case '/api/repos':
      return send(response, 200, { repos: [{ name: REPO, deployFrom: 'container', updatedAt: iso(Date.now() - 3_600_000) }] });
    case `/api/repos/${REPO}/sync-state`: {
      const finished = Date.now() - 60_000;
      return send(response, 200, {
        runs: [{ kind: 'changes', startedAt: iso(finished - 1_000), finishedAt: iso(finished), summary: '0 件' }],
      });
    }
    case '/api/usage':
      return send(response, 200, usage(time('to')));
    default:
      return error(response, 404, 'NotFound', '無いパス');
  }
});

const [host, port] = (process.env.STUB_LISTEN || '127.0.0.1:0').split(':');
server.listen(Number(port), host, () => {
  const address = server.address();
  // 起きた行（playwright.config.ts が port を読む）。port の後に空白を置く。
  console.log(`stub listen=${address.address}:${address.port} ready`);
});
