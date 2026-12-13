# Issues Priority List

Active work queue only (open, pending validation, not started, partial). Closed history lives in [`docs/issues-priority-archive/`](./issues-priority-archive/README.md).

Work top-to-bottom within each tier; dependencies are noted where order matters. When an issue is confirmed done, move its row to the archive.

The **initial backlog (Tiers 1–6)** is the planned implementation sequence from `PROJECT_BRIEF.md`, filed at project start — same shape as My Money’s original tiers, not a same-day live-feedback split. Later live-feedback filings on a given calendar day append to that day’s tier (see `docs/AGENT_WORKFLOW.md`).

---

## Tier 1 — Foundation

_Empty shell and the reading model. No screens yet._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| | 🔲 Open | Epic 0 — Scaffold the Leptos client-side app | Stable Rust, Trunk, Leptos 0.8 CSR. Empty page only. |
| | 🔲 Open | Epic 1 — Reading model and on-device storage | One reading per slot per day in `localStorage`. |

## Tier 2 — Language

_Every later screen takes its copy from this dictionary._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| | 🔲 Open | Epic 2 — English and Russian | Phone-language default. EN / RU in the header. |

## Tier 3 — Today

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| | 🔲 Open | Epic 3 — Mobile shell with View and Edit | One column, three panels, no deep links. |
| | 🔲 Open | Epic 4 — Four daily slots | Type, correct, clear. “2 of 4 today”. |

## Tier 4 — Review

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| | 🔲 Open | Epic 5 — History grouped by day | Newest first. Empty slot is a dash. |
| | 🔲 Open | Epic 6 — Seven-day average, home target, and status | Default target under 130 and under 80. Disclaimer in both languages. |

## Tier 5 — Handoff

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| | 🔲 Open | Epic 7 — PDF export in the active language | 7, 14, or 30 days. Embedded Cyrillic font. |
| | 🔲 Open | Epic 8 — JSON backup and restore | Safety copy. Pages never stores readings. |

## Tier 6 — Publish

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| | 🔲 Open | Epic 9 — Add to Home Screen | Manifest, standalone, light and dark. |
| | 🔲 Open | Epic 10 — GitHub Pages deploy | `trunk build --release --public-url /blood-pressure/`. |
