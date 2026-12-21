# Visão geral e comandos — Robô OBR 2026

## Projeto

OBR 2026: reescrever em Rust a aplicação do Raspberry Pi e o firmware do Arduino Mega 2560 (PCB), ligados por USB serial. Primeira entrega: seguimento de linha com a Camera Module 2 (CSI).

## Pastas

- `obr-robot-V2/` — aplicação Rust do Pi (`src/main.rs` é a entrada). Módulos reservados: `src/vision/`, `src/control/`, `src/hardware/`.
- `obr-robot-legacy/` — legado Python (não é o fluxo iniciado pelo serviço na V2). Consulte seu `AGENTS.md` para Graphify.
- `obr-robot-V2/docs/` — `REESTRUTURACAO.md` e `PLANO-10-FASES.md`.

## Comandos de verificação (executar em `obr-robot-V2/`)

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --locked
```

> Nota: este ambiente desktop tem Rust 1.99.1. Use o Raspberry Pi para validar acesso à câmera CSI e ao hardware físico.

## Início de sessão (obrigatório)

1. Leia `PROJECT_PREFERENCES.md` — preferências persistentes do usuário.
2. Leia `CURRENT_STATUS.md` — estado verificado (fonte única da verdade).
3. Leia `START_HERE.md` — visão geral e comandos (este arquivo).

Use `DOCUMENTATION_MAP.md` (ou `obr-robot-V2/docs/`) para abrir apenas o contexto necessário à tarefa.

## Sistema de subagentes

A orquestração local fica em `.opencode/opencode.json` com `default_agent: orquestrador`. Os subagentes (`subagent-diagnostico`, `subagent-arquitetura`, `subagent-implementacao`, `subagent-testes`, `subagent-documentacao`, `subagent-revisao`, `subagent-seguranca`, `subagent-validacao`) usam `mode: subagent` e não podem delegar a outros subagentes.

## Regras de segurança (resumo)

- Diagnostique antes de reparar; nunca presuma ambiente.
- Leitura é padrão; escrita exige autorização explícita.
- Identifique o alvo antes de alterar; preserve cópias/backups antes de alterar arquivos críticos.
- Testes usam somente fixtures, mocks e diretórios temporários — nunca discos reais nem dados de produção.
- Nunca mescle sem revisão humana dos diffs críticos.
