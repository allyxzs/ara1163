# ARA 1163 — Pregnancy Support

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> A sunrise checklist for every week.

## What it does

Turns week, sleep and completed support tasks into a readiness score, trimester, progress toward week 40 and gentle next steps (rest, documents, bag, support network).

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (fixed, offline)

```text
$ ./bin/ara1163 demo
week=24 trimester=2 progress=60% readiness=78 remaining_weeks=16
```

Example input (`exemplo/perfil.json`): `{"week": 24, "sleep": 7.5, "tasks": 6}`

## Run

```sh
./bin/ara1163 demo
./bin/ara1163 support exemplo/perfil.json
./bin/ara1163 grafico assets/grafico.svg
./bin/ara1163 serve   # http://127.0.0.1:11630
```

## API

GET /api/health, GET /api/demo, POST /api/support with the example JSON. The web UI is complete in English, Portuguese and Spanish (EN/PT/ES selector, preference saved in localStorage, English by default).

## Tests

```sh
make check  # tests + deterministic chart diff + demo + example
```

## Privacy

Local and private: binds only to 127.0.0.1:11630, standard library only, zero dependencies, no cloud, no telemetry, no external network.

## Honest limits

Honest limit: this local tool offers general organization and plain-language information only. It does not replace a health professional, diagnosis, or treatment. Seek qualified care for symptoms, pain, bleeding, fever, or urgent concerns.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
