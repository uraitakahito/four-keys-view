# four-keys-view

開発の Four Keys（デプロイの頻度・変更のリードタイム・変更障害率・復元時間）を見せる画面。データは four-keys の API と castlist の API から読む。画面は `/` の 1 枚で、週ごとの棒の図と表・repo ごとの表・今の状態と、castlist の AI の使用の額を出す（別の画面のサーバーが `/four-keys/` に出している Four Keys の画面を移した物）。

A screen that shows the four keys of software delivery (deployment frequency, lead time for changes, change failure rate and time to restore). It reads its data from the four-keys and castlist APIs. The single screen at `/` shows weekly bar charts and tables, a per-repo table, the current state, and the AI usage cost from castlist (moved from the Four Keys screen that another screen server shows at `/four-keys/`).

## ドキュメント

<https://uraitakahito.github.io/four-keys-view/>

- [画面](https://uraitakahito.github.io/four-keys-view/screen.html)・[画面が読む API](https://uraitakahito.github.io/four-keys-view/api.html)
- [動かす](https://uraitakahito.github.io/four-keys-view/run.html)（release の image を Apple Container で、host の `127.0.0.1:8821` だけに出して動かす）
- [release を出す](https://uraitakahito.github.io/four-keys-view/release.html)
- [開発](https://uraitakahito.github.io/four-keys-view/development.html)

バージョンごとに変えたことは [CHANGELOG.md](CHANGELOG.md)。

## License

[MIT](LICENSE)。release の image には、第三者の crate・Rust の std・musl libc の許しの文を `/licenses` に入れてある（画面と一緒に配る物の一覧は、server が `/licenses/` のパスでも返す）。
