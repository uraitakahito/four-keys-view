# 変えたこと

バージョンごとに、画面と、読む先（four-keys・castlist）の要るバージョンと、動かし方（設定・image）が変わったかを書きます。release の workflow は、tag のバージョンの節（`## <バージョン>`）が無いと何も出しません（`ci/check-release-version.sh`）。

## 0.2.0

画面から、要らなくなった 2 つの機能を消した版です（2026-12-27）。

- **画面**: 表の見出しの横の「TSV で写す」と、升の右クリックの menu の「TSV で写す」を消しました（升の右クリックの「この升を写す」は残ります）。上の行の「heptascope で課題ごとに調べる ↗」の link を消しました（[画面](https://uraitakahito.github.io/four-keys-view/screen.html)）。
- **server**: `/api/links` を消しました（404 を返します。[画面が読む API](https://uraitakahito.github.io/four-keys-view/api.html)）。
- **読む先**: 変わりません（four-keys 0.3.0 以上・castlist 6.4.0 以上）。
- **動かし方**: image は `ghcr.io/uraitakahito/four-keys-view:v0.2.0`。設定 `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL` を読まなくなりました（渡しても使いません。起きた時の記録の行の `heptascope_link=` も出ません）。ほかの設定・container の名・口は変わりません（[動かす](https://uraitakahito.github.io/four-keys-view/run.html)）。

## 0.1.0

初めの版です（2026-12-26）。開発の Four Keys（デプロイの頻度・変更のリードタイム・変更障害率・復元時間）を見せる画面です。別の画面のサーバーが `/four-keys/` に出している Four Keys の画面を、見た目と中身を変えずに `/` へ移しました。データは four-keys の API と castlist の API から読むだけで、データも鍵も token も持ちません。

- **画面**: `/` の 1 枚。窓は UTC の月曜 0 時からの 4 週で、週ごとの棒の図と表（すべての repo の合計と、castlist の AI の使用の額の列）・repo ごとの表（DORA 2023 の段を添える）・今の状態（開いた障害・記し忘れの候補・取り込み）を出します。「記した物だけ／すべて」を `/?recorded=true` と `/` で切り替え、「heptascope で課題ごとに調べる ↗」で heptascope を新しいタブで開きます。聞けなかった所にだけ訳を出し、ほかの数は出します。字は日本語と英語（ブラウザの言葉で決める）で、明暗は OS の設定に合わせます（[画面](https://uraitakahito.github.io/four-keys-view/screen.html)）。
- **server**: 画面の file を配り、読むだけの API を持ちます: `GET /healthz`（版と、埋め込んだ画面が build した物か）・`/api/four-keys`（引数 `recorded` は前の画面と同じ）・`/api/links`（[画面が読む API](https://uraitakahito.github.io/four-keys-view/api.html)）。答えは控えません。`Host` が `127.0.0.1`・`localhost` でない要求と、`GET`・`HEAD` のほかの要求は断ります。
- **読む先**: four-keys 0.3.0 以上（`GetMetrics`・`ListChanges`・`ListIncidents`・`ListGaps`・`ListRepos`・`GetSyncState`）と castlist 6.4.0 以上（`ListUsage`）。どちらにも `Host: 127.0.0.1` を付けて聞きます。時間切れは、1 つの問い合わせで 5 秒、呼ぶ先に 1 度聞くのは 4 秒までです。
- **動かし方**: image は `ghcr.io/uraitakahito/four-keys-view:v0.1.0`（と `:latest`。arm64）。container の名は `four-keys-view`、口は host の `127.0.0.1:8821` → 中の 8821 で、host の `127.0.0.1` だけに出します。設定は `FOUR_KEYS_VIEW_FOUR_KEYS_URL`・`FOUR_KEYS_VIEW_CASTLIST_URL`（聞く先）と `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL`（heptascope への link の頭。既定 `http://127.0.0.1:8804`）。起こし方は本の「[動かす](https://uraitakahito.github.io/four-keys-view/run.html)」。許しの文は image の `/licenses` に入っています。
