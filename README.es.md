# ARA 1163 — Apoyo a Embarazadas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Una lista al amanecer para cada semana.

## Qué hace

Convierte semana, sueño y tareas de apoyo hechas en puntuación de preparación, trimestre, progreso hasta la semana 40 y próximos pasos amables (descanso, documentos, bolso, red de apoyo).

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (fija, sin conexión)

```text
$ ./bin/ara1163 demo
week=24 trimester=2 progress=60% readiness=78 remaining_weeks=16
```

Example input (`exemplo/perfil.json`): `{"week": 24, "sleep": 7.5, "tasks": 6}`

## Cómo ejecutar

```sh
./bin/ara1163 demo
./bin/ara1163 support exemplo/perfil.json
./bin/ara1163 grafico assets/grafico.svg
./bin/ara1163 serve   # http://127.0.0.1:11630
```

## API

GET /api/health, GET /api/demo, POST /api/support con el JSON de ejemplo. La interfaz web es completa en inglés, portugués y español (selector EN/PT/ES, preferencia guardada en localStorage, inglés por defecto).

## Pruebas

```sh
make check  # pruebas + diff del gráfico determinístico + demo + ejemplo
```

## Privacidad

Local y privado: escucha solo en 127.0.0.1:11630, solo biblioteca estándar, cero dependencias, sin nube, sin telemetría, sin red externa.

## Límites honestos

Límite honesto: esta herramienta local ofrece solo organización general e información en lenguaje sencillo. No sustituye a un profesional de salud, diagnóstico ni tratamiento. Busque atención cualificada ante síntomas, dolor, sangrado, fiebre o urgencia.

## Licencia

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
