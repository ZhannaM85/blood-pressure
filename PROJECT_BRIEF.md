# Blood pressure log — Project Brief

**App:** Blood pressure log
**Repo:** `blood-pressure`
**Live (once deployed):** https://zhannam85.github.io/blood-pressure/

The work queue lives in `docs/issues-priority.md`. Implementation is sequenced as GitHub issues, not as a single-pass build.

## Product

A mobile-first log for four blood-pressure readings a day. The person brings a PDF to their doctor. The app is in English and Russian.

Rust compiles to WebAssembly. GitHub Pages serves the static files. Readings stay in the browser on that phone. There is no account and no server. A lost phone means a lost log unless a JSON backup was downloaded.

## What it does

- **Today.** Four slots: morning, afternoon, evening, night. Each reading is systolic, diastolic, pulse, clock time, and an optional short note. One reading per slot per day.
- **View and Edit.** One switch. View shows numbers only. Edit is where a reading is typed, corrected, or cleared.
- **Status.** Numbers are colored against a home target (default under 130 and under 80). A reading over 180 or over 120 is marked so it stands out. The screen and the PDF say this is a log for a doctor, not a diagnosis.
- **7-day average** of systolic, diastolic, and pulse.
- **History,** grouped by day, newest first.
- **PDF** for the last 7, 14, or 30 days, in the active language. The file embeds an open-licensed font with Latin and Cyrillic. Standard PDF fonts cannot print Russian.
- **JSON backup** download and restore.
- **Add to Home Screen.** The app follows the phone’s light or dark setting.
- A count such as “2 of 4 today” so a missed slot is obvious. No push alarms.

Left for later, on purpose: charts, medications, more than one person, cloud sync, CSV.

## Language

English and Russian from the first screen. If the phone language starts with `ru`, open in Russian; otherwise English. An EN / RU control in the header remembers the choice on the device.

Copy lives in one dictionary. Slot ids stay `morning`, `afternoon`, `evening`, `night`. The screen and the PDF show the labels for the active language. Dates follow the active language. Readings themselves are not translated.

## Rules for a reading

Systolic 70–250, diastolic 40–150, systolic greater than diastolic, pulse 30–220 when entered.

## Shape

One column, large type, large tap targets, system font. Three panels on one page: Today, History, Export. GitHub Pages does not route deep links.

Dates are stored as `YYYY-MM-DD`. “Today” comes from the phone clock.
