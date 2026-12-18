<p align="center"><img src="assets/logo.svg" width="120" alt="ara1675 logo"></p>

# ara1675 — Laboratório de Ciência da Compostagem

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Laboratório de proporções, temperatura e decomposição da compostagem — local, private, trilingual.

## O que faz

Laboratório de proporções, temperatura e decomposição da compostagem local e privado. Dashboard escuro premium com herói “compost pile layers”, interface trilíngue EN/PT/ES (inglês padrão, escolha salva), zero dependências, só biblioteca padrão.

- Records: **Pile temp (°C)** × **Days active**, with totals, average, top record and share.
- Built-in calculator: **Estimated C:N ratio** (C:N).
- Deterministic offline demo (fictional data, reference date 2026-12-18).

![print](assets/print.png)

![chart](assets/grafico.svg)

## Como rodar

```sh
make check
make demo
make serve
```

Abra http://127.0.0.1:16750 após `make serve`. CLI: `demo`, `analyze exemplo/items.json`, `grafico [caminho]`, `serve`, `--version`, `--lang en|pt|es`.

## Exemplo (saída real da demo)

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

`GET /api/health`, `GET /api/demo`, `POST /api/analyze` com `{"items":[{"name":"x","value":1,"secondary":2}]}`.

## Testes

`make check` roda todos os testes (incluindo os trilíngues), regenera o gráfico e confere o diff, e executa demo + analyze no exemplo.

## Privacidade

Roda só em 127.0.0.1. Sem nuvem, sem telemetria, sem requisições externas; seus dados não saem desta máquina.

## Limites honestos

Proporções são regras práticas; monitore temperatura, umidade e cheiro, e evite carne/laticínios em pilhas caseiras.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
