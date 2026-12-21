# Preferências persistentes — Robô OBR 2026

Registra decisões e direção do usuário. Não registre estado temporário nem validações aqui.

## Stack e build

- Linguagem da V2 (Raspberry Pi): Rust, edição 2024, pacote Cargo em `obr-robot-V2/workspace/src/`.
- Comando de formatação: `cargo fmt --check` (em `obr-robot-V2/workspace/src/`).
- Comando de testes: `cargo test --locked` (em `obr-robot-V2/workspace/src/`).
- Comando de build: `cargo build --locked` (em `obr-robot-V2/workspace/src/`).
- A configuração AVR/firmware do Mega 2560 fica restrita ao futuro pacote `firmware/mega-pcb/` para preservar compilação e testes no desktop.

## Ferramentas de PCB

- Use KiCad e o KiCAD-MCP-Server no futuro redesenho da PCB da V2.
- Mantenha o MCP limitado ao projeto V2 e em modo somente leitura até uma tarefa autorizar alterações de projeto.

## Subagentes

- Prefixo dos subagentes: `subagent-` (consistente entre `AGENTS.md`, `.opencode/opencode.json` e permissões do orquestrador).
- Roteamento principal: diagnóstico, documentação e validação em `opencode/nemotron-3.5-lightning-free`; arquitetura e testes em `nvidia/nvidia/nemotron-3.5-lightning-30b-a3b`; implementação e revisão em `github-copilot/auto`; segurança em `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b`.
- OpenAI somente em `subagent-complexo`, com `openai/gpt-6.1-sol`, para tarefas complexas, transversais, de múltiplas etapas ou de alto risco. A reserva usa `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b`.
- As reservas usam provedores alternativos e são tentadas uma vez após erro explícito de indisponibilidade antes do início do trabalho; a configuração exata dos pares fica em `.opencode/opencode.json`.
- Preferência de eficiência: não delegar tarefas simples quando o orquestrador puder resolvê-las diretamente; ao delegar trabalho curto, usar apenas um perfil rápido adequado. Não usar Kimi ou GLM para tarefas rápidas; escalar somente quando a complexidade ou o risco exigir.
- `default_agent`: `orquestrador` (`mode: primary`), sem edição/shell diretos, delega somente a `subagent-*`.

## Diretório de documentação

- `obr-robot-V2/docs/` (REESTRUTURACAO.md, PLANO-10-FASES.md).

## Equivalente a relatório de estado

- `CURRENT_STATUS.md` (não existe `.html` de relatório neste projeto).

## Caminhos críticos

- `obr-robot-V2/src/main.rs`
- `obr-robot-V2/src/vision/`
- `obr-robot-V2/src/control/`
- `obr-robot-V2/src/hardware/`
- `obr-robot-V2/Cargo.toml`
- `obr-robot-V2/Cargo.lock`
