<p align="center"><img src="assets/logo.svg" width="120" alt="ara1675 logo"></p>

# ara1675 — Laboratorio de Ciencia del Compostaje

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Laboratorio de proporciones, temperatura y descomposición del compostaje — local, private, trilingual.

## Qué hace

Laboratorio de proporciones, temperatura y descomposición del compostaje local y privado. Panel oscuro premium con héroe «compost pile layers», interfaz trilingüe EN/PT/ES (inglés por defecto, elección guardada), cero dependencias, solo biblioteca estándar.

- Records: **Pile temp (°C)** × **Days active**, with totals, average, top record and share.
- Built-in calculator: **Estimated C:N ratio** (C:N).
- Deterministic offline demo (fictional data, reference date 2026-12-18).

![print](assets/print.png)

![chart](assets/grafico.svg)

## Cómo ejecutarlo

```sh
make check
make demo
make serve
```

Abre http://127.0.0.1:16750 tras `make serve`. CLI: `demo`, `analyze exemplo/items.json`, `grafico [ruta]`, `serve`, `--version`, `--lang en|pt|es`.

## Ejemplo (salida real de la demo)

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

`GET /api/health`, `GET /api/demo`, `POST /api/analyze` con `{"items":[{"name":"x","value":1,"secondary":2}]}`.

## Pruebas

`make check` ejecuta todas las pruebas (incluidas las trilingües), regenera el gráfico y verifica el diff, y corre demo + analyze en el ejemplo.

## Privacidad

Funciona solo en 127.0.0.1. Sin nube, sin telemetría, sin peticiones externas; tus datos no salen de esta máquina.

## Límites honestos

Las proporciones son reglas prácticas; vigila temperatura, humedad y olor, y evita carne/lácteos en pilas caseras.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
