# ARA 1767 — Chess Training Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Tactics, openings and endgames split by your rating gap.**

## What it does

Chess tactics, openings and rating training planner — local and private. Enter the numbers in the web UI or a JSON file; the core computes the summary, a recommendation and the chart — all locally, standard library only, zero dependencies.

## Demo (deterministic, offline)

```text
weekly_min 225 min | accuracy 65% | gap 250 | weeks_est 12
tactics 99 min | openings 45 min | endgames 45 min | games 36 min
recommendation: tactics_first
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run

```sh
./bin/ara1767 demo
./bin/ara1767 plan exemplo/treino.json
./bin/ara1767 grafico assets/grafico.svg
./bin/ara1767 serve   # http://127.0.0.1:17670
```

The interface is trilingual (EN/PT/ES) with a visible selector; English is the default and the choice is saved in localStorage.

## API

| Route | Description |
|---|---|
| `GET /` | Trilingual web UI |
| `GET /api/health` | `{"ok":true,"agente":"ara1767","porta":17670}` |
| `GET /api/demo` | Deterministic demo result |
| `POST /api/plan` | JSON input (see `exemplo/treino.json`) → summary JSON |

## Tests

```sh
make check   # tests + deterministic chart diff + demo + example
```

## Privacy

The server binds only to `127.0.0.1:17670`. No external network, no CDN, no telemetry; your numbers never leave this machine.

## Honest limits

Rating progress depends on opponents, time controls and review quality; no planner can guarantee a target rating or date.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
