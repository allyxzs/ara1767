# ARA 1767 — Planejador de Treino de Xadrez

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Tática, aberturas e finais divididos pela sua distância de rating.**

## O que faz

Planejador de tática, aberturas e treino de rating no xadrez — local e privado. Informe os números na interface web ou num arquivo JSON; o núcleo calcula o resumo, uma recomendação e o gráfico — tudo localmente, só biblioteca padrão, zero dependências.

## Demo (determinística, offline)

```text
weekly_min 225 min | accuracy 65% | gap 250 | weeks_est 12
tactics 99 min | openings 45 min | endgames 45 min | games 36 min
recommendation: tactics_first
```

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1767 demo
./bin/ara1767 plan exemplo/treino.json
./bin/ara1767 grafico assets/grafico.svg
./bin/ara1767 serve   # http://127.0.0.1:17670
```

A interface é trilíngue (EN/PT/ES) com seletor visível; inglês é o padrão e a escolha fica salva em localStorage.

## API

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue |
| `GET /api/health` | `{"ok":true,"agente":"ara1767","porta":17670}` |
| `GET /api/demo` | Resultado da demo determinística |
| `POST /api/plan` | JSON de entrada (veja `exemplo/treino.json`) → JSON de resumo |

## Testes

```sh
make check   # testes + diff do gráfico determinístico + demo + exemplo
```

## Privacidade

O servidor escuta só em `127.0.0.1:17670`. Sem rede externa, sem CDN, sem telemetria; seus números nunca saem desta máquina.

## Limites honestos

O progresso de rating depende de adversários, ritmos de jogo e qualidade da revisão; nenhum planejador garante rating ou data.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
