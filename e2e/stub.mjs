// four-keys と castlist の代わり（ブラウザの試験だけが使う）。1 つの server が、両方の代わりをする。
// 今の段の four-keys-view は、まだ呼ぶ先に聞かないので、答えるのは GET の /healthz だけ（ほかのパスは 404）。
// 画面が Four Keys の数を読むようになったら、定義（model/four-keys/・model/castlist/）の restJson1 の形の答えを、ここに足す。
//   STUB_LISTEN  待ち受ける所（既定は 127.0.0.1:0。取れた port を、起きた行 `listen=127.0.0.1:<port>` に出す）
import { createServer } from 'node:http';

function send(response, status, body, headers = {}) {
  response.writeHead(status, { 'content-type': 'application/json', ...headers });
  response.end(JSON.stringify(body));
}
const error = (response, status, kind, message) => send(response, status, { message }, { 'x-amzn-errortype': kind });

const server = createServer((request, response) => {
  const url = new URL(request.url ?? '/', 'http://127.0.0.1');
  if (request.method !== 'GET') return error(response, 405, 'MethodNotAllowed', 'GET だけ');
  if (url.pathname === '/healthz') {
    return send(response, 200, { status: 'ok', version: '0.0.0', now: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z') });
  }
  return error(response, 404, 'NotFound', '無いパス');
});

const [host, port] = (process.env.STUB_LISTEN || '127.0.0.1:0').split(':');
server.listen(Number(port), host, () => {
  const address = server.address();
  // 起きた行（playwright.config.ts が port を読む）。port の後に空白を置く。
  console.log(`stub listen=${address.address}:${address.port} ready`);
});
