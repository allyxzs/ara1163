# ARA 1163 — Apoio de Gestantes

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Uma lista ao nascer do sol para cada semana.

## O que faz

Transforma semana, sono e tarefas de apoio feitas em pontuação de preparo, trimestre, progresso até a semana 40 e próximos passos gentis (descanso, documentos, bolsa, rede de apoio).

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (fixa, offline)

```text
$ ./bin/ara1163 demo
week=24 trimester=2 progress=60% readiness=78 remaining_weeks=16
```

Example input (`exemplo/perfil.json`): `{"week": 24, "sleep": 7.5, "tasks": 6}`

## Como rodar

```sh
./bin/ara1163 demo
./bin/ara1163 support exemplo/perfil.json
./bin/ara1163 grafico assets/grafico.svg
./bin/ara1163 serve   # http://127.0.0.1:11630
```

## API

GET /api/health, GET /api/demo, POST /api/support com o JSON de exemplo. A interface web é completa em inglês, português e espanhol (seletor EN/PT/ES, preferência salva em localStorage, inglês padrão).

## Testes

```sh
make check  # testes + diff do gráfico determinístico + demo + exemplo
```

## Privacidade

Local e privado: escuta só em 127.0.0.1:11630, só biblioteca padrão, zero dependências, sem nuvem, sem telemetria, sem rede externa.

## Limites honestos

Limite honesto: esta ferramenta local oferece apenas organização geral e informação em linguagem simples. Não substitui profissional de saúde, diagnóstico ou tratamento. Procure atendimento qualificado em caso de sintomas, dor, sangramento, febre ou urgência.

## Licença

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
