# ARA 1607 · Thermodynamics Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Every engine bows to Carnot.

## What it does

Computes Carnot efficiency, maximum work, rejected heat and the COP limits for refrigerators and heat pumps. Reversible Carnot limit: real engines always do worse (friction, finite heat transfer).

Interface: heat engine cycle loop · accent `#38bdf8` · Rust · trilingual EN/PT/ES (English default, selector + saved preference).

## Demo (deterministic, offline)

Input: `hot_k=600`, `cold_k=300`, `heat_in_j=1000`

| | |
|---|---|
| Carnot efficiency (%) | 50 |
| Maximum work (J) | 500 |
| Heat rejected Qc (J) | 500 |
| Refrigerator COP (max) | 1 |
| Heat-pump COP (max) | 2 |

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run

```sh
./bin/ara1607 demo
./bin/ara1607 analyze exemplo/entrada.json
./bin/ara1607 grafico assets/grafico.svg
./bin/ara1607 serve   # http://127.0.0.1:16070
./bin/ara1607 --version
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1607","porta":16070}`
- `GET /api/demo`
- `POST /api/analyze` with a JSON body like `exemplo/entrada.json`

## Tests

`make check` runs the full test suite (including trilingual checks), regenerates the chart and diffs it, and runs the demo and the main command on the example.

## Privacy

Local and private: the server binds only to `127.0.0.1:16070`, no external network, no CDN, no telemetry, zero dependencies (standard library only).

## Honest limits

Educational simulator with the simplifications stated in the interface. It does not replace a teacher, laboratory manual or professional judgement. Reversible Carnot limit: real engines always do worse (friction, finite heat transfer).

## License

MIT © 2026 allyxzs
