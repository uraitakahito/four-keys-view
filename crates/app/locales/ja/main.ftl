# 画面の字（日本語）。英語の字は ../en/main.ftl に、同じ鍵で置く（tests/locales.rs が、鍵と変数の名を突き合わせる）。
# 引数（{ $名 }）は画面が埋める。鍵のうち、params-・upstream- で始まる物は、server が答えに書く訳の鍵。
# Four Keys の画面の字は、移す前の画面の訳の file から写した物。

# 画面の頭
version = 版 { $version }

# 読む・読み直す
list-separator = ・
loading = 読み込み中…
reload = 読み直す
no-record = 記録なし

# 表と link
copy-cell = この升を写す
copy-table = TSV で写す
link-open = 新しいタブで開く
link-copy = URL を写す

# four-keys-view の server を読めない
server-unreachable = four-keys-view に届きません
server-returned = four-keys-view が { $status } を返しました
server-unreadable = 答えを読めません。画面を読み直してください

# URL の引数の誤り（server が答えに書く訳）
params-unknown = 知らない引数: { $name }（使えるのは { $known }）
params-once = { $name } は 1 つだけ付けます
params-true = { $name } に付けられるのは true だけです

# 呼ぶ先を読めない（server が答えに書く訳）
upstream-slow = 時間内に答えがありません
upstream-unreachable = つながりません
upstream-unreadable = 答えを読めません
upstream-returned = { $status } が返りました
upstream-next-page = 続きを断られました（{ $detail }）
upstream-rejected = { $service } が断りました: { $detail }
upstream-failed = { $service } に聞けません（{ $why }）。少し待ってから読み直してください

# Four Keys
usage-cost = 額
four-keys-window = { $first }〜{ $last }: { $from } から { $to } まで（日本時間。UTC の月曜 0 時から 4 週。今の週は途中）
four-keys-mode-all = 推し量りも含めて出しています。
four-keys-mode-recorded = 記した物だけを出しています。
four-keys-to-all = 推し量りも含めて出す
four-keys-to-recorded = 記した物だけを出す
four-keys-to-heptascope = heptascope で課題ごとに調べる
four-keys-weeks = 週ごと（すべての repo の合計）
four-keys-repos = repo ごと
four-keys-incidents = 開いた障害
four-keys-gaps = 記し忘れの候補
four-keys-synced = 取り込み
four-keys-none = ありません
four-keys-chart = 週ごとのデプロイの数。いちばん多いのは { $week } の { $deployments }
four-keys-key-recorded = 記したデプロイ
four-keys-key-inferred = 推し量りのデプロイ
four-keys-key-all = デプロイ（推し量りの分は分けられません）
four-keys-week = 週
four-keys-week-current = { $week } 途中
four-keys-week-from = { $week }（{ $monday } から）
four-keys-repo = repo
four-keys-deployments = デプロイ
four-keys-deployments-of = デプロイ { $deployments }
four-keys-failure-rate = 変更障害率
four-keys-lead-time = リードタイム（中央）
four-keys-recovery = 復元（中央）
four-keys-title = 題
four-keys-started = 始まり
four-keys-gap = 種類
four-keys-version = 版か digest
four-keys-at = 時刻
four-keys-inferred = { $count }（推し量り { $inferred }）
four-keys-inferred-short = { $count }（推 { $inferred }）
four-keys-elite = エリート
four-keys-high = 高
four-keys-medium = 中
four-keys-low = 低
four-keys-gap-fix = 直しの版のデプロイで、障害の記録が無い
four-keys-gap-open = 7 日を過ぎても閉じていない障害
four-keys-gap-version = 版の読めないデプロイ
four-keys-synced-at = { $at }（{ $repo }）
four-keys-never = 取り込みの記録の無い repo: { $repos }
four-keys-inferred-unread = 推し量りの分を出せません: { $why }
four-keys-lead-time-unread = 週のリードタイムを出せません: { $why }
four-keys-cost-unread = 週の額を出せません: { $why }
four-keys-cost-rows = 使用量の行が多すぎて、全部を読めませんでした（読んだ { $read } 行の額です）
four-keys-cost-time = 時間内に、使用量の行を全部読めませんでした（読んだ { $read } 行の額です）
four-keys-note-sum = 週の数は repo の和です。変更障害率は、足した障害を足したデプロイで割り直した値です。復元時間は中央を足せないので、repo ごとの表だけに出します。
four-keys-note-lead-time = 週のリードタイムは、その週にデプロイした変更（bot を除く）のリードタイムの中央です。
four-keys-note-cost = 額は、使用量の行の額（使った量を API の値段に直した目安）を、行の終わりの時刻の週（UTC）に足した物です。
four-keys-note-inferred = 推し量り: 起こし直しの記録が無い release のデプロイと、記し始める前の直しの版の障害です。推し量りのデプロイは、既定の数と記した物だけの数の差です。
four-keys-note-levels = repo ごとの数の下は、窓の全体の段（DORA 2023）です。
four-keys-note-synced = 取り込みは、repo ごとの変更の取り込みの終わりの時刻のうち、いちばん古い物です（数は、この時刻までの物です）。

# 長さ
under-minute = 1 分未満
minutes = { $n } 分
hours = { $n } 時間
days = { $n } 日
