<p align="center"><img src="assets/demo.gif" alt="ARA 1591 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1591 logo" width="120"></p>

# ARA 1591 — Mediation Session Planner

**Planeje uma sessão de mediação ou conciliação tema a tema: prioridades, minutos por assunto, pontos sensíveis e lacunas de preparo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1591/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1591 é um agente local e privado (two-chair dialogue). Você fornece uma lista JSON de itens — cada um com valor (min), peso/prioridade, estado (position prepared / not prepared), sinal de atenção (sensitive topic), deslocamento em dias e grupo — e ele calcula pontuação ponderada, totais, sinalizados, atrasados e observações concretas, como lacunas de alta prioridade. Tudo roda na sua máquina; a demo usa dados fictícios fixos (data de referência 2026-12-18).

- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interface

![ARA 1591](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

```bash
./bin/ara1591 demo
./bin/ara1591 plan exemplo/sessao.json
./bin/ara1591 grafico assets/grafico.svg
./bin/ara1591 serve   # http://127.0.0.1:15910
make check
```

## Demo determinística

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

## Entrada de exemplo

`exemplo/sessao.json` — fictional, fixed data, fully offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1591","porta":15910}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | analyze a JSON body in the example format |

## Testes

Os testes cobrem a pontuação central, o gráfico determinístico, a demo e a interface trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor de idioma e os três READMEs linkados).

```bash
make check
```

## Privacidade

Escuta somente em 127.0.0.1, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão, zero dependências. Seus dados nunca saem da máquina.

## Limites honestos

Limites honestos: esta ferramenta só organiza as informações que você fornece. Não é aconselhamento jurídico e não substitui advogado, defensor público, tribunal, mediador, árbitro, órgão de defesa do consumidor, regulador funerário ou de cemitérios, nem qualquer outro profissional qualificado ou órgão oficial. Regras, taxas, direitos e prazos variam por lugar e mudam com o tempo — confirme tudo com a autoridade competente ou um profissional qualificado antes de agir.

## Licença

MIT © 2026 allyxzs
