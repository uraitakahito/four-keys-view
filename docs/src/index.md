# はじめに

four-keys-view は、開発の Four Keys（デプロイの頻度・変更のリードタイム・変更障害率・復元時間）を見せる画面です。データは four-keys の API（読むだけ）と castlist の API から読みます。

画面は `/` の 1 枚で、週ごとの棒の図と表・repo ごとの表・今の状態と、castlist の AI の使用の額を出します（別の画面のサーバーが `/four-keys/` に出している Four Keys の画面を移した物。[画面](screen.md)）。起こし方は [動かす](run.md)、バージョンの出し方は [release を出す](release.md)、作り方は [開発](development.md) にあります。

- 画面は egui で書き、WebAssembly にしてブラウザで動かします。
- サーバー（`four-keys-view-server`）は、画面の file を配り、`/healthz` に答え、four-keys・castlist に聞いて画面の形にした物を `/api/four-keys` で返します（[画面が読む API](api.md)）。画面は、同じ源の `/api/…` だけを読みます。既定では `127.0.0.1` で待ち受け、host の中からだけ届きます。
- データは持ちません。鍵も token も持ちません。
- license は MIT です。
