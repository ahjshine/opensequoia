# Local reading wave, 2026-12-14

Base a3b42a37a86ed2e9bcfae282711e7891ef053616. See TASKS.md for ownership
and docs/testing/local-reading.md for the pinned Brave sources, choices,
reproduction commands and limits. No manifest or lockfile changes.

- S02e covers the renderer controller and worker. Real child cancellation
  now interrupts pipe and exit waits. Late and closed generations lose
  authority. A synthetic file edit verifies cached reflow versus disk reload.
- S02f covers the model, frames, session probe, UI, input, Win32 process
  test, fixtures and package checks. Windows run 45788790513 timed out on
  PowerShell descendant startup. The existing Rust helper creates an actual
  sleeping child, kills and waits in the positive control and still requires
  exact denial 1816 with quota one. Timeout and both control paths remain.
  Unix tests canonicalize only their temporary root and exercise file and
  ancestor symlink rejection. Mixed slash share prefixes fail validation.
- S04c covers CSS, its new tests and documentation. The independent R05
  review caught an unbounded comma-list cost. A 4,096 selector budget now
  spans sheets, alongside the existing 4,096 rule limit.
- R05 reviewed the cancellation and native handle boundaries, process control,
  tab restoration, cycling, memory and smoke checks. Follow-ups included
  restored position assertions, separating fill and text counts and retaining
  address drafts on non-navigation actions. Existing Windows CI remains the
  release-build host. The default package script now tests the extracted ZIP.
  An explicit --executable input is packaged without running it.

Observed on macOS arm64 with Rust 1.98.1 and locked dependencies:

- cargo fmt --all -- --check and cargo clippy --workspace --all-targets
  --locked -- -D warnings passed, also Clippy for x86_64-pc-windows-gnu.
- cargo test --workspace --locked passed 109 tests, zero ignored.
- cargo build --release --locked, --inspect (74 text runs, two fills),
  --process-smoke and --session-smoke passed. The 32-tab measurement
  retained 6,120,000 bytes of display capacities and rebuilt the first tab.
- python3.12 evidence/verification/tree3-acceptance.py with the pinned
  html5ever checkout in CRLF mode passed 3,515 outcomes with four scripted
  cases unsupported, no other outcomes, and eight negative controls.

Next check the Windows MSVC job and native package gates on the candidate.
No inference of full accessibility, AppContainer denial, modern web support,
comparable process RAM, signed distribution or production readiness.
