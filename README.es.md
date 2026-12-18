# ARA 1607 · Cuaderno de Termodinámica

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Toda máquina se inclina ante Carnot.

## Qué hace

Calcula la eficiencia de Carnot, el trabajo máximo, el calor rechazado y los límites de COP de refrigeradores y bombas de calor. Límite reversible de Carnot: las máquinas reales siempre rinden menos (fricción, transferencia finita).

Interface: heat engine cycle loop · accent `#38bdf8` · Rust · trilingual EN/PT/ES (English default, selector + saved preference).

## Demo (determinista, sin conexión)

Input: `hot_k=600`, `cold_k=300`, `heat_in_j=1000`

| | |
|---|---|
| Eficiencia de Carnot (%) | 50 |
| Trabajo máximo (J) | 500 |
| Calor rechazado Qc (J) | 500 |
| COP de refrigerador (máx.) | 1 |
| COP de bomba de calor (máx.) | 2 |

## Captura de la interfaz

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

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

## Pruebas

`make check` ejecuta la suite completa (incluidas comprobaciones trilingües), regenera el gráfico y lo compara, y ejecuta la demo y el comando principal con el ejemplo.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:16070`, sin red externa, sin CDN, sin telemetría, cero dependencias (solo biblioteca estándar).

## Límites honestos

Simulador educativo con las simplificaciones declaradas en la interfaz. No sustituye a un docente, un manual de laboratorio ni el juicio profesional. Límite reversible de Carnot: las máquinas reales siempre rinden menos (fricción, transferencia finita).

## Licencia

MIT © 2026 allyxzs
