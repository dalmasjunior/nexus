# AGENTS.md

## Visão geral

Nexus é um runtime para mundos persistentes e emergentes. O produto é a Reality autoritativa; clientes e jogos são observadores.

Living World é a primeira aplicação em `apps/living-world`, não o núcleo do runtime.

## Stack

- Rust (edition 2024)
- Cargo workspace
- `tracing` / `thiserror`
- Documentação normativa em `docs/`
- EARST canônico em `docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`

## Estrutura do projeto

```text
crates/nexus-core       identidades, erros, convenções
crates/nexus-events     scaffolding de Events
crates/nexus-domain     conceitos de domínio
crates/nexus-runtime    orquestração autoritativa
crates/nexus-testing    helpers de teste
crates/nexus-cli        binário headless `nexus`
apps/living-world       aplicação Living World
docs/                   constituição e modelos
```

## Como instalar

```bash
rustup toolchain install stable
rustup component add rustfmt clippy
```

## Como executar localmente

```bash
cargo run -p nexus-cli
cargo run -p living-world
```

## Como rodar testes

```bash
cargo test --workspace
```

## Como rodar lint

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
./scripts/check-docs.sh
```

## Como buildar

```bash
cargo build --workspace
```

## Variáveis de ambiente

- `RUST_LOG` — filtro do `tracing-subscriber` (padrão `info` nos binários)

## Banco de dados

Nenhum no Milestone 0. Persistência chega em milestones posteriores.

## Integrações externas

Nenhuma no Milestone 0.

## Padrões de arquitetura

- EARST: Entity → Action → Resolution → State → Time
- Runtime Authority absoluta
- Sem dependências gráficas no runtime
- Applications sob `apps/` não invertam autoridade

## Padrões de código

- `unsafe` proibido
- Erros compartilhados via `nexus_core::NexusError`
- Novas dependências estruturais exigem justificativa/ADR

## Padrões de teste

- Testes unitários nos crates
- Helpers em `nexus-testing`
- Reality Invariants entram a partir do Milestone 1+

## Segurança

- Sem secrets no repositório
- Clients nunca são autoritativos

## Observabilidade

- Logs via `tracing` em stdout

## Deploy

Não aplicável no Milestone 0.

## Restrições para agentes de IA

- Não implementar EARST completo antes do Milestone 2
- Não adicionar engine gráfica, física ou gameplay scriptado ao runtime
- Seguir `docs/000_PHILOSOPHY.md`, `docs/adrs/ADR-0001_*.md` e `docs/019_ROADMAP.md`
- Preferir fatias verticais pequenas e testáveis
