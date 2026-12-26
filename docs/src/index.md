# はじめに

four-keys-view は、開発の Four Keys（デプロイの頻度・変更のリードタイム・変更障害率・復元時間）を見せる画面です。データは four-keys の API（読むだけ）と castlist の API から読みます。

今は骨の段です。画面を配るサーバーと、題と「作りかけです」を出す 1 枚の画面と、four-keys・castlist を呼ぶ側の crate（定義から作った物）があります。4 つの数の画面は、次の段で足します。起こし方は [動かす](run.md)、版の出し方は [release を出す](release.md)、作り方は [開発](development.md) にあります。

- 画面は egui で書き、WebAssembly にしてブラウザで動かします。
- サーバー（`four-keys-view-server`）は、画面の file を配り、`/healthz` に答えます。既定では `127.0.0.1` で待ち受け、host の中からだけ届きます。
- データは持ちません。鍵も token も持ちません。
- license は MIT です。
