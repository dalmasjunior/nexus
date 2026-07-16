# AGENTS.md

## Visão geral

Nexus é um runtime para mundos persistentes e emergentes. O produto é a Reality autoritativa.

Clients observam e submetem intenções. O World host decide.

Living World (`apps/living-world`) é o processo host. `nexus-cli` é um Client de terminal.

## Stack

- Rust (edition 2024)
- Cargo workspace
- `tracing` / `thiserror` / `serde_json`
- Protocolo `nexus-wire` v3 (TCP, JSON por linha; Observer/Lens/subscription; Player bind)
- Documentação em `docs/`
- EARST canônico em `docs/adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`

## Estrutura do projeto

```text
crates/nexus-core
crates/nexus-events
crates/nexus-domain
crates/nexus-runtime
crates/nexus-protocol     # mensagens Client ↔ host
crates/nexus-persistence  # journal durável (SQLite local)
crates/nexus-testing
crates/nexus-cli          # Client (não possui State)
apps/living-world         # host autoritativo
docs/
```

## Como instalar

```bash
rustup toolchain install stable
rustup component add rustfmt clippy
```

## Como executar localmente

Terminal 1 (host):

```bash
cargo run -p living-world
# mundo novo: rm -rf data/living-world && cargo run -p living-world
```

Terminal 2 (Client = `traveler`):

```bash
cargo run -p nexus-cli
```

Terminal 3 opcional (segundo Client = `trader`, para teach/market):

```bash
cargo run -p nexus-cli
```

No boot o host garante pelo menos 2 Trees colhíveis (`FOREST_TREE_TARGET`), Creature `forest_wolf`, política Builders Guild e Entity `trader`.

Variável `NEXUS_BIND` controla o endereço do host (padrão `127.0.0.1:7420`).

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

- `RUST_LOG` — filtro do tracing
- `NEXUS_BIND` — endereço listen do World host
- `NEXUS_TICK_MS` — intervalo do ticker de World Time no host (`0` desliga)
- `NEXUS_DATA_DIR` — diretório do journal durável (padrão `data/living-world`)
- `NEXUS_CATCH_UP` — `0`/`none` desliga catch-up de downtime; padrão usa wall-clock com `NEXUS_TICK_MS`
- `NEXUS_SNAPSHOT_EVERY` — commits entre Snapshots periódicos no ticker (padrão `50`; `0` desliga)

## Banco de dados

SQLite local via `nexus-persistence` (`$NEXUS_DATA_DIR/events.sqlite`).

- Events: histórico autoritativo (`EventJournal`)
- Snapshots: materialização de State para acelerar rebuild (nunca são Events)
- Schedules: repositório durável com status (`pending`/`completed`/`voided`/`cancelled`)
- World Time anchor: base do catch-up após downtime

A arquitetura não depende de um produto de banco específico; PostgreSQL pode substituir o adapter depois.

## Integrações externas

Nenhuma no slice atual.

## Padrões de arquitetura

- EARST: Entity → Action → Resolution → State → Time
- Runtime Authority absoluta
- Client nunca muta State diretamente
- Projeções autorizadas via Lens (Observer), não Reality crua
- Observer identity sobrevive reconnect; Action outcomes são resolvíveis
- Player ≠ Entity; Move de Client exige control grant (`initiated_by`)
- Session close não apaga Entity nem revoga control automaticamente; Lens marca Travelers de Players offline
- Após `TreeHarvested`, floresta agenda regrowth (`FOREST_REGROWTH_DELAY` ticks) → Sapling → maturação
- Crafting M9: Tree → WoodBatch → timed Process → Shelter; cancel não restaura material
- Skills M10: qualidade de Shelter deriva de prática (contagem de completes); Teach/Observe concedem Knowledge sem mastery
- Reputation M11: Builders Guild projeta stance a partir de Events (Unknown ≠ neutro); notas privadas fora da Lens pública
- Market M12: Offer barter WoodBatch↔WoodBatch no village; Debt diferido + `DebtDefaulted` como evidência de reputação; sem moeda
- Creatures C0/C1: Controller host propõe Actions (`initiated_by: None`); combate com alcance = mesma Boundary; morte → loot → respawn (atalho de gameplay)
- Direção futura (não no slice atual): criaturas sem respawn automático; serviços separados para inteligência/fauna e para biomas/populações, propondo spawns via Actions ordinárias — mundo vivo, não slot de monstro
- Sem dependências gráficas no runtime

## Padrões de código

- `unsafe` proibido
- Erros compartilhados via `nexus_core::NexusError`
- Novas dependências estruturais exigem justificativa/ADR

## Padrões de teste

- Unitários nos crates
- Teste de conexão Client→host em `apps/living-world/tests`

## Segurança

- Sem secrets no repositório
- Protocolo local por padrão; não expor State interno

## Observabilidade

- Logs via `tracing` em stdout

## Deploy

Não aplicável no slice atual.

## Restrições para agentes de IA

- Não dar ao Client acesso direto ao `Runtime` / State
- Não adicionar engine gráfica ao runtime
- Seguir `docs/000_PHILOSOPHY.md`, ADR-0001 e `docs/019_ROADMAP.md`
- Preferir fatias verticais pequenas e testáveis
- Rejeição comum = Action Result; não Event automático
