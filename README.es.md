# ARA 1767 — Planificador de Entrenamiento de Ajedrez

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Táctica, aperturas y finales divididos por tu distancia de rating.**

## Qué hace

Planificador de táctica, aperturas y entrenamiento de rating en ajedrez — local y privado. Ingresa los números en la interfaz web o en un archivo JSON; el núcleo calcula el resumen, una recomendación y el gráfico — todo localmente, solo biblioteca estándar, cero dependencias.

## Demo (determinista, offline)

```text
weekly_min 225 min | accuracy 65% | gap 250 | weeks_est 12
tactics 99 min | openings 45 min | endgames 45 min | games 36 min
recommendation: tactics_first
```

## Captura de la interfaz

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

```sh
./bin/ara1767 demo
./bin/ara1767 plan exemplo/treino.json
./bin/ara1767 grafico assets/grafico.svg
./bin/ara1767 serve   # http://127.0.0.1:17670
```

La interfaz es trilingüe (EN/PT/ES) con selector visible; el inglés es el predeterminado y la elección se guarda en localStorage.

## API

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe |
| `GET /api/health` | `{"ok":true,"agente":"ara1767","porta":17670}` |
| `GET /api/demo` | Resultado de la demo determinista |
| `POST /api/plan` | JSON de entrada (ver `exemplo/treino.json`) → JSON de resumen |

## Pruebas

```sh
make check   # pruebas + diff del gráfico determinista + demo + ejemplo
```

## Privacidad

El servidor escucha solo en `127.0.0.1:17670`. Sin red externa, sin CDN, sin telemetría; tus números nunca salen de esta máquina.

## Límites honestos

El progreso de rating depende de rivales, ritmos de juego y calidad de revisión; ningún planificador garantiza rating ni fecha.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
