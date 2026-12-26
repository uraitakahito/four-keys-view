# four-keys-view

開発の Four Keys（デプロイの頻度・変更のリードタイム・変更障害率・復元時間）を見せる画面。データは four-keys の API と castlist の API から読む。今は骨の段で、画面は題と「作りかけです」だけを出す。

A screen that shows the four keys of software delivery (deployment frequency, lead time for changes, change failure rate and time to restore). It reads its data from the four-keys and castlist APIs. It is only a skeleton for now: the screen shows the title and "Under construction".

## ドキュメント

<https://uraitakahito.github.io/four-keys-view/>

- [動かす](https://uraitakahito.github.io/four-keys-view/run.html)（release の image を Apple Container で、host の `127.0.0.1:8821` だけに出して動かす）
- [release を出す](https://uraitakahito.github.io/four-keys-view/release.html)
- [開発](https://uraitakahito.github.io/four-keys-view/development.html)

版ごとに変えたことは [CHANGELOG.md](CHANGELOG.md)。

## License

[MIT](LICENSE)。release の image には、第三者の crate・Rust の std・musl libc の許しの文を `/licenses` に入れてある（画面と一緒に配る物の一覧は、server が `/licenses/` のパスでも返す）。
