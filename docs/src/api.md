# 画面が読む API

画面は、ブラウザから同じ源の `/api/…` だけを読みます（CSP の `connect-src 'self'`）。four-keys・castlist には server が聞き、画面の形にして返します。どの道も `GET` だけで、アクセス制御の層（`Host` が `127.0.0.1`・`localhost` でない要求を断る・時間切れは 5 秒、など）を通ります。

| 道 | 中身 | 聞く先 |
|---|---|---|
| `GET /api/four-keys` | 窓・記した物だけか・読んだ物（週ごと・repo ごと・今の状態） | four-keys の `GetMetrics`・`ListChanges`・`ListIncidents`・`ListGaps`・`ListRepos`・`GetSyncState` と、castlist の `ListUsage` |
| `GET /api/links` | 画面が開く外の画面の URL の頭（`{"heptascope":"http://127.0.0.1:8804"}`） | 聞かない（設定 `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL` の値） |

道と引数の名は、前の画面のサーバーの `/api/four-keys` と同じです。

## `GET /api/four-keys`

| 引数 | 中身 |
|---|---|
| `recorded=true` | 記した物だけを数える（推し量りを含めない）。無ければ、推し量りも含める |

- ほかの引数・2 度書いた引数・`true` でない値は、400（`ValidationException`）で断ります。空の値は、付けなかったのと同じです。
- 窓は、今の週（ISO の週。UTC の月曜 0 時から）を含む直近 4 週で、1 度だけ決め、どの問いにも同じ窓を渡します。変更（`ListChanges`）だけは、窓の 4 週前から聞きます（窓の前に merge して、初めの週にデプロイした物も読むため）。推し量りも含める時は、差を取る相手として、記した物だけの `GetMetrics` も聞きます。
- 呼ぶ先のどこかに聞けなくても 200 で返し、聞けなかった所にだけ訳を入れます（`report.metrics`・`incidents`・`gaps`・`synced` は `{"state":"ready","data":…}` か `{"state":"failed","data":<訳>}`、`inferredUnread`・`leadTimeUnread`・`costGap` は訳か `null`）。
- 呼ぶ先を待つのは 1 度に 4 秒です（取り込みの回は repo ごとに並べて聞き、合わせて 4 秒）。castlist の使用量の行は、1,000 行のページを 50 ページまで引き、そこで止めた時と、時間内に引き切れなかった時は、読んだ分の額と、止めた訳（`costGap`）を返します。
- 答えは控えません（聞かれるたびに聞き直します）。

```json
{
  "window": { "from": 1795996800000, "to": 1798416000000 },
  "recorded": false,
  "report": {
    "metrics": { "state": "ready", "data": { "weeks": [ … ], "repos": [ … ] } },
    "inferredUnread": null,
    "leadTimeUnread": null,
    "costGap": null,
    "incidents": { "state": "ready", "data": [] },
    "gaps": { "state": "ready", "data": [] },
    "synced": { "state": "ready", "data": { "oldest": [1798238827664, "e2e/demo"], "never": [] } }
  }
}
```

時刻は UNIX のミリ秒、額は 100 万分の 1 ドル、長さは時間です。

## 誤りの答え

画面が読む道が断る時は、header `X-Amzn-Errortype` に型の名を付け、本文を `{"message":…,"why":…}` にします（前の画面のサーバーの API と同じ形）。`why` は訳の鍵と値で、画面が選んだ言語で組みます。`message` は `curl` や記録で読むための字（鍵と値を並べた物）です。

```json
{"message":"params-unknown (known: recorded; name: week)","why":{"key":"params-unknown","values":{"known":{"list":["recorded"]},"name":"week"}}}
```

アクセス制御の層が断る答え（`Host` が違う・時間切れ など）は、`{"message":…,"code":…,"values":{…}}` の形です。画面は、この形の訳は組まず、状態の数（「four-keys-view が 503 を返しました」）だけを出します。
