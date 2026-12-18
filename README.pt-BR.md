# ARA 1607 · Caderno de Termodinâmica

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Toda máquina se curva a Carnot.

## O que faz

Calcula eficiência de Carnot, trabalho máximo, calor rejeitado e limites de COP de refrigeradores e bombas de calor. Limite reversível de Carnot: máquinas reais sempre fazem pior (atrito, transferência finita).

Interface: heat engine cycle loop · accent `#38bdf8` · Rust · trilingual EN/PT/ES (English default, selector + saved preference).

## Demo (determinística, offline)

Input: `hot_k=600`, `cold_k=300`, `heat_in_j=1000`

| | |
|---|---|
| Eficiência de Carnot (%) | 50 |
| Trabalho máximo (J) | 500 |
| Calor rejeitado Qc (J) | 500 |
| COP de refrigerador (máx.) | 1 |
| COP de bomba de calor (máx.) | 2 |

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

`make check` roda a suíte completa (incluindo checagens trilíngues), regenera o gráfico e faz diff, e roda a demo e o comando principal no exemplo.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:16070`, sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão).

## Limites honestos

Simulador educacional com as simplificações declaradas na interface. Não substitui professor, roteiro de laboratório nem julgamento profissional. Limite reversível de Carnot: máquinas reais sempre fazem pior (atrito, transferência finita).

## Licença

MIT © 2026 allyxzs
