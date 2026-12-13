# Blood pressure log

A private, local-first log for four blood-pressure readings a day, in English
and Russian. Bring a PDF to your doctor.

No accounts. Readings stay on this phone. GitHub Pages hosts the app and never
sees the log. Changing phones without a JSON backup loses the readings.

> **Four readings a day. A PDF when you need it.**

**Live app:** [zhannam85.github.io/blood-pressure](https://zhannam85.github.io/blood-pressure/)

## On your phone

Open the site, then add it to the Home Screen. It follows the phone language
(`ru` opens in Russian) and the phone light or dark setting. The EN/RU switch
is remembered on the device.

## On this computer

```sh
trunk serve
```

Then open [http://127.0.0.1:8080/](http://127.0.0.1:8080/).

The published site is built with:

```sh
trunk build --release --public-url /blood-pressure/
```

The original scope is [`PROJECT_BRIEF.md`](PROJECT_BRIEF.md). What is still
waiting for a look on the phone is [`docs/issues-priority.md`](docs/issues-priority.md).
