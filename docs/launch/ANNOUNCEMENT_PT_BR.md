# Anúncio — Nexus alpha pública (PT-BR)

**Nexus `v0.1.0-alpha.1` — um runtime experimental em Rust para mundos persistentes**

A maioria dos mundos de jogo pausa, reinicia ou gira em torno do jogador. O Nexus testa outra tese: um host autoritativo que continua, evolui e lembra por meio de Events — mesmo sem Client conectado.

## O que esta alpha demonstra

- Host Living World (`living-world`) como autoridade única da Reality
- Clients de terminal (`nexus-cli`) que observam via Lens e submetem intenções
- Journal durável (SQLite), World Time causal, reconnect com credenciais de sessão
- Crafting, mercado de troca, criaturas e Controllers determinísticos no host — todos Clients do mesmo protocolo
- Certificação local-workspace: testes, clippy, docs, replay, property tests e Living World Test

## Arquitetura (resumo)

Entity → Action → Resolution → State → Time (EARST). Client nunca muta State diretamente. IA não vive dentro do host; seria só mais um Client atrás de flags explícitas.

## Como experimentar

Quickstart no README e o cenário [`docs/demo/SCENARIO_ALPHA_1.md`](../demo/SCENARIO_ALPHA_1.md). GIF: [`assets/demo/nexus-alpha.gif`](../../assets/demo/nexus-alpha.gif).

## Limitações honestas

Só TCP local. Sem TLS / auth de produção. Sem GUI. Sem servidor público multijogador. Extração Kernel × Living World incompleta. Não é “World Certified” de produção — a evidência é **local-workspace**.

## Feedback desejado

Clareza do EARST, correção de event sourcing/replay, atrito do quickstart, desenho do protocolo, fronteira Kernel/Living World, ideias de Clients — não pedidos aleatórios de gameplay.

## Contribuir

Issues `good first issue` no GitHub. Leia `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` e `SECURITY.md`.
