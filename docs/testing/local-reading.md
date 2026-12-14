# Local reading and tab lifecycle

## Brave reference

Git checkouts of [brave-browser](https://github.com/brave/brave-browser/tree/9a51201f8a71f3f2bd377322aaa09c9742588cdd)
and [brave-core](https://github.com/brave/brave-core/tree/bd6d26d1bced03c17a98baa86d2cd3425d543d1b)
at v1.100.58 matched BASELINE.md. The browser repository points to Core for
implementation. Core customizes Chromium. These changes implement behavior in
Rust without importing native code, service integrations or browser binaries.

- [Tab ordering](https://github.com/brave/brave-core/blob/bd6d26d1bced03c17a98baa86d2cd3425d543d1b/browser/ui/tabs/brave_tab_strip_model.cc#L127-L182)
  and [its browser tests](https://github.com/brave/brave-core/blob/bd6d26d1bced03c17a98baa86d2cd3425d543d1b/browser/ui/tabs/test/brave_tab_strip_model_browsertest.cc#L47-L139)
  informed the default strip order, optional frozen recent order, reverse
  cycling and restart after closing a tab. OpenSequoia tracks stable IDs and
  stores its preference in memory. A Ctrl release or app deactivation ends a cycle.
- [Restore menu](https://github.com/brave/brave-core/blob/bd6d26d1bced03c17a98baa86d2cd3425d543d1b/browser/ui/tabs/brave_tab_menu_model.cc#L63-L79)
  and [session tests](https://github.com/brave/brave-core/blob/bd6d26d1bced03c17a98baa86d2cd3425d543d1b/browser/sessions/brave_session_restore_browsertest.cc#L526-L558)
  informed reopening by prior position and history. The stack holds eight
  address histories, excluding a lone Welcome entry. No DOM, page bytes, handles
  or old request tokens enter the stack. A new ID cannot accept a late reply.
  Restoring a file revalidates and rereads it, so deleted files may fail and
  edited files may change. No disk sessions, windows or tree restoration yet.
- [Background tab discard](https://github.com/brave/brave-core/blob/bd6d26d1bced03c17a98baa86d2cd3425d543d1b/browser/ui/tabs/test/brave_tab_features_discard_browsertest.cc)
  informed the discard and return flow. OpenSequoia evicts decoded layouts by
  recency and reflows an open tab from its bounded HTML snapshot. The active
  display is protected. The 8 MiB target is a local cache policy, independent
  of any performance comparison. It does not cover undrained controller replies,
  snapshots, temporary IPC, history, renderer or native allocations.

## Reproduce

Run the locked workspace checks and release build from README.md. Then run
`--process-smoke`, `--session-smoke` and on Windows `--app-smoke`. The last
uses real buttons and native painting, including invalid Go, final-tab reset,
Reopen and restored Back/Forward. It cannot prove physical keyboard or assistive
technology operation. The cross-platform session probe exercises the scheduler,
IPC, cancellation, source identity and actual child results at 64, 320 and 960 px.

For the layout stress case run the following from the repository root.
Use the .exe suffix on Windows if required.

```sh
python -c 'from pathlib import Path; Path("target/reading.html").write_text("<!doctype html><p>"+"oak "*60000+"</p>")'
target/release/opensequoia --measure-tabs target/reading.html
```

On macOS arm64, 32 renders produced 97,920,000 bytes of summed display capacities.
Two displays stayed resident at 6,120,000 bytes before returning to the first
tab. The first was rebuilt. These values count reserved item and UTF-8 buffers
from the same run, not OS memory or a measurement against Brave. The existing
Brave comparison and release gates in BENCHMARKS.md remain open.

On Windows, `python scripts/check_payload.py` after packaging checks archive and
executable hashes, member names, CLI failures, process restart, navigation,
discard and recovery, native paint and button actions from the extracted ZIP.
Use only synthetic local data. Job membership and exact quota denial are separate
from the unresolved AppContainer loopback denial in S03c. Network access stays off.
