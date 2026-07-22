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
crates/nexus-testing      # helpers + Invariant Registry loader + nexus-cert-report
crates/nexus-cli          # Client (não possui State)
apps/living-world         # host autoritativo
apps/nexus-ai-observer    # Client externo stub (query-only; flag host)
apps/nexus-ai-controller  # Client externo stub (Actions allowlisted; flag host)
docs/
docs/invariants/registry.toml  # Reality Invariant Registry (M18)
```

## Como instalar

O arquivo `rust-toolchain.toml` fixa o MSRV do workspace (`1.85.1`). Com rustup, o clone já seleciona essa toolchain (inclui `rustfmt` e `clippy` via components).

```bash
rustup show
# se necessário: rustup toolchain install 1.85.1 --profile minimal -c rustfmt -c clippy
```

MSRV declarado em `Cargo.toml`: `rust-version = "1.85"`.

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

No boot o host garante pelo menos 2 Trees colhíveis (`FOREST_TREE_TARGET`), Creature `forest_wolf`, política Builders Guild e Entities `trader`, `gatherer`, `builder`.

Com `NEXUS_AGENTS=1` (padrão), Controllers determinísticos no host propõem Actions para `gatherer`/`builder` (`initiated_by: None`). Se um Player humano controla o body, o agent pula essa Entity. AI **nunca** roda dentro do Living World — só Clients externos atrás de flags (default off).

Variável `NEXUS_BIND` controla o endereço do host (padrão `127.0.0.1:7420`). Bind fora de loopback exige `NEXUS_ALLOW_INSECURE_REMOTE=1` e emite aviso — não é perímetro de produção.

Limites locais: `NEXUS_MAX_SESSIONS` (padrão 32), `NEXUS_MAX_FRAME_BYTES` (padrão 65536).

## Como rodar testes

```bash
cargo test --workspace --locked
```

## Como rodar lint

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
./scripts/check-docs.sh
```

## Como certificar (Horizon V / local-workspace)

```bash
./scripts/certify.sh
# artefato: target/certification/report.json
# registry: docs/invariants/registry.toml
# waivers:  docs/certification/waivers.toml
```

O report inclui replay hashes, migration identity, `artifact_hash` e stages waived (property/perf/chaos). Invariante fundacional `untested`/`partial` sem waiver de invariant falha a cert.

## Living World Test (M20 deepen)

```bash
cargo run -p nexus-testing --bin nexus-lwt -- run --count 80
# data:   $NEXUS_LWT_DATA_DIR (default data/living-world-test)
# report: $NEXUS_LWT_REPORT (default target/living-world-test/lab-report.json)
```

Comandos: `seed`, `tick [--count N]`, `verify`, `run [--profile smoke|alpha|soak]`. O `run` faz seed → ticks → controlled close/reopen → crash kill do host → ticks → verify. Perfis: `smoke` (50, PR), `alpha` (≥1000, release), `soak` (longo). Seed inclui Trees extras, Creature, `trader`/`laborer-*`, gatherer/builder. O report traz `profile`, `entity_count`, `schedule_count`, `journal_bytes`, `tick_ms`/`verify_ms`, `controlled_reopen`, `crash_recovery`, `crash_method`, `recovery`.

M21 (partitioning) permanece bloqueado: sem bottleneck medido, fencing, nem failover de writer.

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
- `NEXUS_AGENTS` — Controllers determinísticos gatherer/builder no host (padrão `1`; `0` desliga)
- `NEXUS_EXTERNAL_AI_OBSERVER` — aceita Session `ai-observer:*` query-only (padrão `0`)
- `NEXUS_EXTERNAL_AI_CONTROLLER` — aceita Session `ai-controller:*` com allowlist de Actions (padrão `0`)
- `NEXUS_LWT_DATA_DIR` — journal do Living World Test (padrão `data/living-world-test`)
- `NEXUS_LWT_REPORT` — path do `lab-report.json` (padrão `target/living-world-test/lab-report.json`)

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
- Horizon IV: Agent Controllers determinísticos (M13); deferred Accept rejeita stance `Negative` da Builders Guild + notas `guild_record` (M14); loop social gather/trade/build/teach/fail/recover (M17); AI só como Client externo (M15/M16)
- Creatures C0/C1: Controller host propõe Actions (`initiated_by: None`); combate com alcance = mesma Boundary; morte → loot → respawn (atalho de gameplay)
- Direção futura (não no slice atual): criaturas sem respawn automático; serviços separados para inteligência/fauna e para biomas/populações, propondo spawns via Actions ordinárias — mundo vivo, não slot de monstro
- Sem dependências gráficas no runtime
- Sem LLM/provider no processo host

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
- Não embutir LLM/provider/agente IA no Living World; AI = Client externo
- Seguir `docs/000_PHILOSOPHY.md`, ADR-0001 e `docs/019_ROADMAP.md`
- Preferir fatias verticais pequenas e testáveis
- Rejeição comum = Action Result; não Event automático
