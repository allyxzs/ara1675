<p align="center"><img src="assets/logo.svg" width="120" alt="ara1675 logo"></p>

# ara1675 — Compost Science Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Compost ratios, temperature and decomposition lab — local, private, trilingual.

## What it does

Local-first compost ratios, temperature and decomposition lab. Dark premium dashboard with a compost pile layers hero, trilingual EN/PT/ES interface (English by default, choice saved), zero dependencies, standard library only.

- Records: **Pile temp (°C)** × **Days active**, with totals, average, top record and share.
- Built-in calculator: **Estimated C:N ratio** (C:N).
- Deterministic offline demo (fictional data, reference date 2026-12-18).

![print](assets/print.png)

![chart](assets/grafico.svg)

## Quick start

```sh
make check
make demo
make serve
```

Open http://127.0.0.1:16750 after `make serve`. CLI: `demo`, `analyze exemplo/items.json`, `grafico [path]`, `serve`, `--version`, `--lang en|pt|es`.

## Example (real demo output)

```json
{
  "agent": "ara1675",
  "name": "Compost Science Lab",
  "reference_date": "2026-12-18",
  "items": [
    {
      "name": "Thermophilic pile",
      "value": 62,
      "secondary": 9
    },
    {
      "name": "Mesophilic pile",
      "value": 38,
      "secondary": 21
    },
    {
      "name": "Curing pile",
      "value": 29,
      "secondary": 45
    },
    {
      "name": "Leaf mold",
      "value": 24,
      "secondary": 90
    },
    {
      "name": "Bokashi bucket",
      "value": 33,
      "secondary": 14
    },
    {
      "name": "Vermicompost bin",
      "value": 26,
      "secondary": 60
    }
  ],
  "summary": {
    "agent": "ara1675",
    "count": 6,
    "total": 212,
    "average": 35.33,
    "top": "Thermophilic pile",
    "top_value": 62,
    "top_share_pct": 29.2,
    "secondary_average": 39.83,
    "reference_date": "2026-12-18"
  }
}
```

## API

`GET /api/health`, `GET /api/demo`, `POST /api/analyze` with `{"items":[{"name":"x","value":1,"secondary":2}]}`.

## Tests

`make check` runs the full test suite (including trilingual checks), regenerates the chart and diffs it, and runs demo + analyze on the example.

## Privacy

Runs only on 127.0.0.1. No cloud, no telemetry, no external requests; your data never leaves this machine.

## Honest limits

Ratios are rules of thumb; monitor temperature, moisture and smell, and keep meat/dairy out of home piles.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
