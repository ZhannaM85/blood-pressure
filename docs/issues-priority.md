# Issues Priority List

Active work queue only (open, pending validation, not started, partial). Closed history lives in [`docs/issues-priority-archive/`](./issues-priority-archive/README.md).

Work top-to-bottom within each tier; dependencies are noted where order matters. When an issue is confirmed done, move its row to the archive.

The **initial backlog (Tiers 1–6)** is the planned implementation sequence from `PROJECT_BRIEF.md`, filed at project start — same shape as My Money’s original tiers, not a same-day live-feedback split. Later live-feedback filings on a given calendar day append to that day’s tier (see `docs/AGENT_WORKFLOW.md`).

---

## Tier 1 — Foundation

_Empty shell and the reading model. No screens yet._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#1](https://github.com/ZhannaM85/blood-pressure/issues/1) | 🔍 Pending validation | Epic 0 — Scaffold the Leptos client-side app | Stable Rust, Trunk, Leptos 0.8 CSR. Empty page only. |
| [#2](https://github.com/ZhannaM85/blood-pressure/issues/2) | 🔍 Pending validation | Epic 1 — Reading model and on-device storage | One reading per slot per day in `localStorage`. |

## Tier 2 — Language

_Every later screen takes its copy from this dictionary._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#3](https://github.com/ZhannaM85/blood-pressure/issues/3) | 🔍 Pending validation | Epic 2 — English and Russian | Phone-language default. EN / RU in the header. |

## Tier 3 — Today

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#4](https://github.com/ZhannaM85/blood-pressure/issues/4) | 🔍 Pending validation | Epic 3 — Mobile shell with View and Edit | One column, three panels, no deep links. |
| [#5](https://github.com/ZhannaM85/blood-pressure/issues/5) | 🔍 Pending validation | Epic 4 — Four daily slots | Type, correct, clear. “2 of 4 today”. |

## Tier 4 — Review

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#6](https://github.com/ZhannaM85/blood-pressure/issues/6) | 🔍 Pending validation | Epic 5 — History grouped by day | Newest first. Empty slot is a dash. |
| [#7](https://github.com/ZhannaM85/blood-pressure/issues/7) | 🔍 Pending validation | Epic 6 — Seven-day average, home target, and status | Default target under 130 and under 80. Disclaimer in both languages. |

## Tier 5 — Handoff

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#8](https://github.com/ZhannaM85/blood-pressure/issues/8) | 🔍 Pending validation | Epic 7 — PDF export in the active language | 7, 14, or 30 days. Embedded Cyrillic font. |
| [#9](https://github.com/ZhannaM85/blood-pressure/issues/9) | 🔍 Pending validation | Epic 8 — JSON backup and restore | Safety copy. Pages never stores readings. |

## Tier 6 — Publish

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#10](https://github.com/ZhannaM85/blood-pressure/issues/10) | 🔍 Pending validation | Epic 9 — Add to Home Screen | Manifest, standalone, light and dark. |
| [#11](https://github.com/ZhannaM85/blood-pressure/issues/11) | 🔍 Pending validation | Epic 10 — GitHub Pages deploy | `trunk build --release --public-url /blood-pressure/`. |

## Tier 7 — 13 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#12](https://github.com/ZhannaM85/blood-pressure/issues/12) | 🔍 Pending validation | Add an All choice to PDF export | Fourth button beside 7, 14, and 30 days. Every stored reading. |
| [#13](https://github.com/ZhannaM85/blood-pressure/issues/13) | 🔍 Pending validation | Log a reading for a past day | Today starts on the phone's date. The date can move backward. No future days. |

## Tier 8 — 20 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#24](https://github.com/ZhannaM85/blood-pressure/issues/24) | 🔍 Pending validation | Read a reading from a photo of the monitor | On-device read of SYS, DIA, and pulse from the A&D UA-780 screen. Fills a draft; the user confirms before saving. |
| [#25](https://github.com/ZhannaM85/blood-pressure/issues/25) | 🔍 Pending validation | Alert zone: when to contact a doctor | Very high reading, repeated highs, rising weekly trend, average over 135 / 85, low with symptoms. Most urgent wins. |
| [#26](https://github.com/ZhannaM85/blood-pressure/issues/26) | 🔍 Pending validation | Charts: pressure and pulse on one screen, with tooltips | Systolic, diastolic, and pulse on one date axis. Tooltips behave like My Money and Turtle Steps. |
| [#27](https://github.com/ZhannaM85/blood-pressure/issues/27) | 🔍 Pending validation | Page zooms and shifts when typing in a field on iPhone | Inputs are about 14.5px; iOS zooms under 16px. Keep pinch zoom. |
| [#28](https://github.com/ZhannaM85/blood-pressure/issues/28) | 🔍 Pending validation | Blank page with VPN on; app never starts and shows no error | Boot placeholder never cleared. Find the failing load; show a timeout message with Reload. |
| [#29](https://github.com/ZhannaM85/blood-pressure/issues/29) | 🔍 Pending validation | Edit mode on a slot has no close button | Add × next to Save. Discards unsaved typing; saves nothing. |

## Tier 9 — 23 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#30](https://github.com/ZhannaM85/blood-pressure/issues/30) | 🔍 Pending validation | Boot failure screen: copy diagnostic logs | Copy logs on the boot failure screen. Inline diagnostics; stylesheet 404 lead was a mistyped hash. |

## Tier 10 — 25 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#31](https://github.com/ZhannaM85/blood-pressure/issues/31) | 🔲 Open | Photo of the UA-780 screen could not be read | Follow-up to #24. A readable 94/63/76 photo failed; the reader needs to work on real monitor shots. |
| [#32](https://github.com/ZhannaM85/blood-pressure/issues/32) | 🔲 Open | Blank start: cache the app shell like Turtle Steps and My Money | Follow-up to #28/#30. Hashed CSS/JS/WASM 404’d and the page stayed blank. Cache the shell so opening the app does not depend on a fresh network load. |
| [#33](https://github.com/ZhannaM85/blood-pressure/issues/33) | 🔲 Open | Move the photo icon to the edit screen | Camera sits on every Today card next to the pencil. Show it only while the slot is open for editing. |
| [#34](https://github.com/ZhannaM85/blood-pressure/issues/34) | 🔲 Open | Charts: more y-scale ticks, labeled as pressure and pulse | Follow-up to #26. Each axis shows only min and max, with no name. Add ticks and mark pressure vs pulse. |
| [#35](https://github.com/ZhannaM85/blood-pressure/issues/35) | 🔲 Open | Charts: toggle systolic, diastolic, and pulse on the plot | Follow-up to #26. Legend labels are not controls. Let the user include or exclude each line. |
| [#36](https://github.com/ZhannaM85/blood-pressure/issues/36) | 🔍 Pending validation | Charts: one daily average per day, with dates on the x-scale | Follow-up to #26. Plot the day's average, not each slot. Label the x-axis with dates. |
| [#37](https://github.com/ZhannaM85/blood-pressure/issues/37) | 🔲 Open | Charts: add a dashed grid, 5 to 7 horizontal lines and vertical lines | Follow-up to #26. Only the two target lines are dashed today. Add a fuller dashed grid. |

## Tier 11 — 27 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#38](https://github.com/ZhannaM85/blood-pressure/issues/38) | 🔍 Pending validation | App still does not start with VPN on | Follow-up to #28/#30/#32. Load WASM as bytes, fall back to a `.bin` copy, and cache the shell for the next open. |

## Tier 12 — 28 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#39](https://github.com/ZhannaM85/blood-pressure/issues/39) | 🔲 Open | Add typical pressure so low alerts are not always shown | Follow-up to #25. Low alert uses systolic below 90 or diastolic below 60. A usual 98/56 keeps the banner on. Let the user set typical SYS/DIA. Keep high alerts on the clinical cutoffs. |
