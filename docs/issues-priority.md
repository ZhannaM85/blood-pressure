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

## Tier 8 — 15 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#15](https://github.com/ZhannaM85/blood-pressure/issues/15) | 🔍 Pending validation | Time input size does not match other fields | Wider/shorter than Systolic, Diastolic, Pulse; should match grid. |
| [#16](https://github.com/ZhannaM85/blood-pressure/issues/16) | 🔍 Pending validation | Combine View and Edit into one page with per-slot actions | One Today page; pencil / save / trash per slot; keep laconic. |

## Tier 9 — 16 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#17](https://github.com/ZhannaM85/blood-pressure/issues/17) | 🔍 Pending validation | Next-day button on Today shows raw code instead of an arrow | › should match the previous-day button. Disabled when the shown day is today. |
| [#18](https://github.com/ZhannaM85/blood-pressure/issues/18) | 🔍 Pending validation | Make slot action icons monochrome and consistent | Pencil, save, and trash match. No colored emoji. |
| [#19](https://github.com/ZhannaM85/blood-pressure/issues/19) | 🔍 Pending validation | Disable save on a slot until something changes | Muted until the fields differ from what is saved. No error on an untouched slot. |
| [#20](https://github.com/ZhannaM85/blood-pressure/issues/20) | 🔍 Pending validation | Add a changelog like turtle-steps and my-money | Export → Release notes, EN/RU, shared date format. |
| [#21](https://github.com/ZhannaM85/blood-pressure/issues/21) | 🔍 Pending validation | Show a banner when a new version is available | Poll version.json; Reload keeps local readings. |

## Tier 10 — 17 Dec 2026

_Live feedback. One day, one tier._

| # | Status | Issue | Notes |
|---|--------|-------|-------|
| [#22](https://github.com/ZhannaM85/blood-pressure/issues/22) | 🔍 Pending validation | Center the Time value vertically in the slot form | Matches Systolic / Diastolic / Pulse centering. Related: #15. |
| [#23](https://github.com/ZhannaM85/blood-pressure/issues/23) | 🔍 Pending validation | Pick a past date from a calendar on Today | Jump to any past day; no future. Builds on #13 arrow navigation. |
