<p align="center"><img src="assets/demo.gif" alt="ARA 1591 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1591 logo" width="120"></p>

# ARA 1591 — Mediation Session Planner

**Planifique una sesión de mediación o conciliación tema por tema: prioridades, minutos por asunto, puntos sensibles y lagunas de preparación.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1591/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1591 es un agente local y privado (two-chair dialogue). Usted proporciona una lista JSON de elementos — cada uno con importe (min), peso/prioridad, estado (position prepared / not prepared), marca de atención (sensitive topic), desplazamiento en días y grupo — y calcula una puntuación ponderada, totales, marcados, vencidos y observaciones concretas, como lagunas de alta prioridad. Todo se ejecuta en su máquina; la demo usa datos ficticios fijos (fecha de referencia 2026-12-18).

- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interfaz

![ARA 1591](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

```bash
./bin/ara1591 demo
./bin/ara1591 plan exemplo/sessao.json
./bin/ara1591 grafico assets/grafico.svg
./bin/ara1591 serve   # http://127.0.0.1:15910
make check
```

## Demo determinista

```text
ARA 1591 — Mediation Session Planner (demo, 2026-12-18)
score 52/100 · items 6 · total 175.00 min · done 3/6 · flagged 2 · overdue 0
- Payment schedule 45.00 min position prepared
- Delivery deadlines 30.00 min position prepared
- Warranty repairs 25.00 min not prepared · sensitive topic
- Public apology wording 15.00 min not prepared · sensitive topic
- Future contract terms 40.00 min not prepared
- Confidentiality of the agreement 20.00 min position prepared
insight: High-priority gap: Warranty repairs (not prepared).
insight: High-priority gap: Future contract terms (not prepared).
insight: Sensitive topic items: 2 of 6, 23% of the total min.
insight: Partly ready; close the high-priority gaps first.
```

## Entrada de ejemplo

`exemplo/sessao.json` — fictional, fixed data, fully offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1591","porta":15910}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | analyze a JSON body in the example format |

## Pruebas

Las pruebas cubren la puntuación central, el gráfico determinista, la demo y la interfaz trilingüe (diccionarios EN/PT/ES con las mismas claves, selector de idioma y los tres README enlazados).

```bash
make check
```

## Privacidad

Escucha solo en 127.0.0.1, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias. Sus datos nunca salen de la máquina.

## Límites honestos

Límites honestos: esta herramienta solo organiza la información que usted proporciona. No es asesoramiento legal y no sustituye a un abogado, defensor público, tribunal, mediador, árbitro, organismo de protección al consumidor, regulador funerario o de cementerios, ni a ningún otro profesional cualificado u organismo oficial. Las reglas, tarifas, derechos y plazos varían según el lugar y cambian con el tiempo: confirme todo con la autoridad competente o un profesional cualificado antes de actuar.

## Licencia

MIT © 2026 allyxzs
