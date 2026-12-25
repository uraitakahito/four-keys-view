# 動かす

Apple Container（`container` CLI）で、release の image を動かします。host（four-keys-view を動かす環境）の `127.0.0.1` だけに出し、LAN にもインターネットにも開きません。

| 物 | 値 |
|---|---|
| image | `ghcr.io/uraitakahito/four-keys-view:latest`（いちばん新しい版。版ごとの名 `ghcr.io/uraitakahito/four-keys-view:v<version>` も在り、release に digest があります。arm64） |
| container | `four-keys-view`（`127.0.0.1:8821` → 中の 8821。メモリは Apple Container の下限の 200 MiB、CPU は 1） |
| URL | host のブラウザから `http://127.0.0.1:8821/`（画面） |
| data | 無い（DB も volume も持たない。鍵も token も持たない） |
| 記録 | `container logs four-keys-view`（起きた時の行・止める合図・断った要求の行） |

## 設定

設定は環境変数 4 つです。起きる時に 1 度読み、形が違えば、訳を出して起きません。空の値は、書かないのと同じです。

| 名 | 中身 | 既定 |
|---|---|---|
| `FOUR_KEYS_VIEW_LISTEN` | 待ち受ける所。port を `0` にすると、空いた port を OS が選び、起きた時の記録の行に出る | `127.0.0.1:8821`（image の中では `0.0.0.0:8821`。image の既定のままでよい） |
| `FOUR_KEYS_VIEW_FOUR_KEYS_URL` | four-keys の API の聞く先。`http://<host>:<port>` の形（host は英数字と `.`・`-`、port は 1〜65535。後ろの `/` 1 つは受ける。パス・`https://`・利用者の名は受けない）。画面が `/api/four-keys` を読む時に聞く | `http://127.0.0.1:8807`（container の外で動かす時だけ届く） |
| `FOUR_KEYS_VIEW_CASTLIST_URL` | castlist の API の聞く先（週ごとの AI の使用の額）。形は上と同じ。画面が `/api/four-keys` を読む時に聞く | `http://127.0.0.1:8802`（container の外で動かす時だけ届く） |
| `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL` | 画面の「heptascope で課題ごとに調べる ↗」が開く URL の頭。形は上と同じ。ブラウザが開く先で、server は聞かない（画面には `/api/links` で渡す） | `http://127.0.0.1:8804` |

- container の中の `127.0.0.1` は container 自身で、host の port には届きません。container で動かす時は、呼ぶ先の container の名で `FOUR_KEYS_VIEW_FOUR_KEYS_URL=http://four-keys.box:8080`・`FOUR_KEYS_VIEW_CASTLIST_URL=http://castlist.box:8080` と書きます（既定の network では、Apple Container の DNS が domain `box` の名を答えます。domain の付かない名では届きません）。

## 起こす

初めて作る時の 2 行です。もう `four-keys-view` の container が在る時は打ちません（名と口がぶつかって止まります）。止まっているだけなら下の「止める・起こし直す」の `container start`、版を替えるなら「版を上げる」です。`container system start` の後に打ちます。

```sh
container image pull ghcr.io/uraitakahito/four-keys-view:latest
container run -d --name four-keys-view -p 127.0.0.1:8821:8821 -m 200M -c 1 -e FOUR_KEYS_VIEW_FOUR_KEYS_URL=http://four-keys.box:8080 -e FOUR_KEYS_VIEW_CASTLIST_URL=http://castlist.box:8080 ghcr.io/uraitakahito/four-keys-view:latest
```

`latest` は、いちばん新しい版（rc でない）を指す名で、版を出すたびに、release の workflow が終わった時に替わります。版を決めて起こすなら、`latest` を `v<version>`（例 `v0.1.0`）に替えて打ちます。起こした版は「確かめる」の 2 の `version` で見ます。

- four-keys・castlist より先に起こしてもかまいません（起きる時には聞きません。画面が読む時に聞き、聞けなかった所にだけ訳を出します）。

> [!WARNING]
> `-p` には必ず `127.0.0.1:` を書きます。`-p 8821:8821` と書くと LAN に開きます。

## 止める・起こし直す

```sh
container stop four-keys-view
container start four-keys-view
```

- host を起こし直すと止まったままになります。`container system start` の後に `container start four-keys-view` を打ち、「確かめる」をします。

## 版を上げる

新しい版は、GitHub の [release](https://github.com/uraitakahito/four-keys-view/releases) に出ます。data を持たないので、写しも移行も要りません。止めてから起こすまでの間は、画面が開けません。

1. 今の版を見る: `curl -fsS http://127.0.0.1:8821/healthz` の `version`。
2. [CHANGELOG.md](https://github.com/uraitakahito/four-keys-view/blob/main/CHANGELOG.md) の、今の版より後から上げる版までの節を読みます。各節の「動かし方」の行に、その版に上げる時に替える物（image・設定・container の名・口）を書いてあります。替える物があれば、5 の命令をそれに合わせます。
3. image を取り、digest を見ます:

   ```sh
   container image pull ghcr.io/uraitakahito/four-keys-view:latest
   container image inspect ghcr.io/uraitakahito/four-keys-view:latest | grep -o '"digest" *: *"sha256:[0-9a-f]*"'   # release の digest がこの中にあるか
   ```

   上げる版を決めて取るなら、`latest` を `v<version>` に替えます（5 も同じ字にします）。release の digest は、`container image inspect` の `variants` の中の `digest` に出ます（`container image list` に出る digest は、Apple Container が付ける別の値です）。無ければ、起こしません。
4. 止めて消します:

   ```sh
   container stop four-keys-view
   container delete four-keys-view
   ```

5. 新しい版で、「起こす」の `container run` を打ちます（3 で `v<version>` を取ったなら、末尾の `latest` も同じ字に替えます）。
6. 「確かめる」の 1〜4 をします。2 の `version` が上げた版なら、上がっています。
7. 開いたままのブラウザの画面を読み込み直します。

## 戻す

前の版で、「版を上げる」の 3〜7 をします（data を持たないので、戻す物はありません）。3 と 5 の `latest` は戻す先の版 `v<version>` に替えます（`latest` はいちばん新しい版を指すので、前の版になりません）。

## 確かめる

1. `container list` で `four-keys-view` が `running`。
2. `curl -fsS http://127.0.0.1:8821/healthz` が `{"now":"…","status":"ok","version":"<version>","web":"built"}` の中身を返す（`version` が起こした版。**`web` が `built`**: 埋め込んだ画面が build した物。`placeholder` なら、画面の入っていない image）。これは four-keys-view 自身が生きているかで、four-keys・castlist には聞きません。
3. `lsof -nP -iTCP:8821 -sTCP:LISTEN` が `127.0.0.1:8821` だけを出す（`*:` で始まる行があれば LAN に開いている）。
4. ブラウザで `http://127.0.0.1:8821/` を開き、上の帯に「four-keys-view」と版、その下に週ごと・repo ごとの数が出る（four-keys・castlist に聞けなければ、その所に訳が出る）。出ない時は、`container logs four-keys-view` を読みます。頭の行は `four-keys-view <version> listen=0.0.0.0:8821 four_keys=http://four-keys.box:8080 castlist=http://castlist.box:8080 heptascope_link=http://127.0.0.1:8804` です。

## 決まり

- **出すのは host の `127.0.0.1` だけ**: `-p` には必ず `127.0.0.1:` を書きます（上の「起こす」の注意）。container の中では `0.0.0.0:8821` で待ち受けますが、外へ出すのは host の `127.0.0.1:8821` だけです。
- **公開する写しは、作り物のデータから**: 本・README・PR に載せる画面の写しは、ブラウザの試験の偽の four-keys・castlist（`e2e/stub.mjs`）に向けた画面から撮ります。動かしている four-keys に向けた画面は、測っている repo の名が出るので、公開する所に載せません。偽の相手は `cd e2e && STUB_LISTEN=127.0.0.1:18807 node stub.mjs` で起こし、下の「手元で試す」の命令に `FOUR_KEYS_VIEW_FOUR_KEYS_URL=http://127.0.0.1:18807 FOUR_KEYS_VIEW_CASTLIST_URL=http://127.0.0.1:18807` を足して向けます。

## 手元で試す

手元で試す時は、port `18821` で起こします（`8821` は、動かしているサービスの port）。

```sh
ci/build-web.sh   # 画面を WebAssembly にして、サーバーが埋め込む置き場（crates/server/web/）に置く
FOUR_KEYS_VIEW_LISTEN=127.0.0.1:18821 cargo run --bin four-keys-view-server
```

ブラウザで `http://127.0.0.1:18821/` を開くと、Four Keys の画面が出ます（既定の聞く先は、動かしている four-keys・castlist の port です。公開する写しを撮る時は、上の「決まり」のとおり偽の相手に向けます）。止めるのは Ctrl-C です。

`ci/build-web.sh` を流さずに起こすと、画面の代わりの物が埋め込まれ、ブラウザには「画面を起こせません」の字が出ます。`/healthz` の `web` の欄で、どちらかが分かります（`built` か `placeholder`）。

```sh
curl -s http://127.0.0.1:18821/healthz
# {"now":"…","status":"ok","version":"0.1.0","web":"built"}
```

起きた時の記録の行には、版・待ち受ける所・聞く先・heptascope の URL の頭が出ます。

```text
four-keys-view 0.1.0 listen=127.0.0.1:18821 four_keys=http://127.0.0.1:8807 castlist=http://127.0.0.1:8802 heptascope_link=http://127.0.0.1:8804
```
