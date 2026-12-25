# The screen's text in English. The Japanese text is in ../ja/main.ftl under the same keys (tests/locales.rs checks that
# both files have the same keys and variables). The screen fills in the arguments ({ $name }). Keys starting with params- and
# upstream- are written by the server in its answers. The Four Keys screen's text is copied from the translation files of the screen it came from.

# The header
version = Version { $version }

# Reading
list-separator = { ", " }
loading = Loading…
reload = Reload
no-record = No record

# Tables and links
copy-cell = Copy this cell
copy-table = Copy as TSV
link-open = Open in a new tab
link-copy = Copy the URL

# Cannot read the four-keys-view server
server-unreachable = Cannot reach four-keys-view
server-returned = four-keys-view returned { $status }
server-unreadable = Cannot read the answer. Reload the page

# URL parameter errors (written by the server)
params-unknown = Unknown parameter: { $name } (use { $known })
params-once = Give { $name } only once
params-true = { $name } can only be true

# Cannot read the services (written by the server)
upstream-slow = no answer in time
upstream-unreachable = cannot connect
upstream-unreadable = unreadable answer
upstream-returned = returned { $status }
upstream-next-page = refused the next page ({ $detail })
upstream-rejected = { $service } refused: { $detail }
upstream-failed = Cannot ask { $service } ({ $why }). Wait a little and reload

# Four Keys
usage-cost = Cost
four-keys-window = { $first }–{ $last }: { $from } to { $to } (Japan time; 4 weeks from Monday 00:00 UTC; the current week is in progress)
four-keys-mode-all = Including inferred records.
four-keys-mode-recorded = Showing recorded records only.
four-keys-to-all = Include inferred
four-keys-to-recorded = Show recorded only
four-keys-to-heptascope = Explore by issue in heptascope
four-keys-weeks = Weekly (all repos combined)
four-keys-repos = By repo
four-keys-incidents = Open incidents
four-keys-gaps = Possibly unrecorded
four-keys-synced = Last sync
four-keys-none = None
four-keys-chart = Deployments per week. The largest is { $deployments }, in { $week }
four-keys-key-recorded = Recorded deployments
four-keys-key-inferred = Inferred deployments
four-keys-key-all = Deployments (the inferred part cannot be told apart)
four-keys-week = Week
four-keys-week-current = { $week } (in progress)
four-keys-week-from = { $week } (from { $monday })
four-keys-repo = Repo
four-keys-deployments = Deployments
four-keys-deployments-of = { $deployments } deployments
four-keys-failure-rate = Change failure rate
four-keys-lead-time = Lead time (median)
four-keys-recovery = Time to restore (median)
four-keys-title = Title
four-keys-started = Started
four-keys-gap = Kind
four-keys-version = Version or digest
four-keys-at = Time
four-keys-inferred = { $count } (inferred { $inferred })
four-keys-inferred-short = { $count } (inf. { $inferred })
four-keys-elite = Elite
four-keys-high = High
four-keys-medium = Medium
four-keys-low = Low
four-keys-gap-fix = Fix release deployed without a recorded incident
four-keys-gap-open = Incident open for more than 7 days
four-keys-gap-version = Deployment with an unreadable version
four-keys-synced-at = { $at } ({ $repo })
four-keys-never = Never synced: { $repos }
four-keys-inferred-unread = Cannot show the inferred part: { $why }
four-keys-lead-time-unread = Cannot show the weekly lead time: { $why }
four-keys-cost-unread = Cannot show the weekly cost: { $why }
four-keys-cost-rows = Too many usage rows to read them all (cost of the { $read } rows read)
four-keys-cost-time = Could not read all usage rows in time (cost of the { $read } rows read)
four-keys-note-sum = Weekly numbers are summed over repos. The change failure rate is recomputed as summed failures divided by summed deployments. Time to restore is shown only per repo, because medians cannot be summed.
four-keys-note-lead-time = The weekly lead time is the median lead time of the changes deployed that week (excluding bots).
four-keys-note-cost = Cost is the cost of the usage rows (an estimate at API prices), added to the UTC week of each row’s end time.
four-keys-note-inferred = Inferred: deployments of releases without a restart record, and incidents of fix releases from before recording started. Inferred deployments are the default count minus the recorded-only count.
four-keys-note-levels = Below each per-repo number is the level over the whole window (DORA 2023).
four-keys-note-synced = Last sync is the oldest end time of each repo’s latest change sync (the numbers cover up to this time).

# Durations
under-minute = under 1 min
minutes = { $n } min
hours = { $n } h
days = { $n } d
