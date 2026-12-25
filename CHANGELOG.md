# 変えたこと

版ごとに、画面と、読む先（four-keys・castlist）の要る版と、動かし方（設定・image）が変わったかを書きます。release の workflow は、tag の版の節（`## <版>`）が無いと何も出しません（`ci/check-release-version.sh`）。

## Unreleased

- 骨
- 画面: 前に別の画面のサーバー（1.14.0）が `/four-keys/` に出していた Four Keys の画面を、見た目と中身を変えずに `/` へ移した（数・週ごとの棒の図と表・repo ごとの表・今の状態・castlist の AI の使用の額の列・「記した物だけ／すべて」の切り替え・heptascope への link）。画面が読む道 `/api/four-keys` と、その引数（`recorded=true`）は前の画面と同じ。外の画面の URL の頭は `/api/links`。
- 読む先: four-keys（`GetMetrics`・`ListChanges`・`ListIncidents`・`ListGaps`・`ListRepos`・`GetSyncState`）と castlist（`ListUsage`）を、`FOUR_KEYS_VIEW_FOUR_KEYS_URL`・`FOUR_KEYS_VIEW_CASTLIST_URL` の先に聞く。版は `ci/upstream.env` のとおり。
- 動かし方: 設定 `FOUR_KEYS_VIEW_HEPTASCOPE_LINK_URL`（既定 `http://127.0.0.1:8804`。画面の heptascope への link の頭）を足した。
