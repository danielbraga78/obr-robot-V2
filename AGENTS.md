# Instruções do projeto

Leia PROJECT_PREFERENCES.md, CURRENT_STATUS.md e START_HERE.md no início
de cada sessão, nessa ordem. Abra apenas o contexto necessário em `docs/`.

## Estrutura após reorganização (wow.sh)

- **Cargo**: `obr-robot-V2/workspace/src/` (Cargo.toml, Cargo.lock, src/, tests/). Observação: PROJECT_PREFERENCES.md ainda diz "raiz de obr-robot-V2/", mas o disco tem em workspace/src/.
- **Builds compilados**: `obr-robot-V2/workspace/builds/target`
- **Documentação**: `obr-robot-V2/workspace/docs/raiz/` (state files) e `obr-robot-V2/workspace/docs/v2/` (FASE-1-*.md, PLANO-10-FASES.md, REESTRUTURACAO.md, SEGUIMENTO-DESKTOP-VALIDACAO.md)
- **PCB KiCad**: `obr-robot-V2/workspace/pcb/`
- **Snapshot histórico**: `obr-robot-V2/archive/2026-12-19-pre-reinicio/`
- **Legado Python**: `obr-robot-legacy/` — NÃO é o fluxo da V2. Use apenas para entender hardware/ comunicação existente.

## Segurança e revisão

- Diagnostique o ambiente e confirme o alvo antes de alterar arquivos.
- Use leitura como padrão; peça autorização antes de operações de escrita fora do trabalho explicitamente solicitado.
- Testes usam somente fixtures, mocks e diretórios temporários; nunca operam dispositivos físicos nem dados de produção.
- Exija revisão humana para mudanças em `src/main.rs`, `src/vision/`, `src/control/`, `src/hardware/`, `Cargo.toml` e `Cargo.lock`.
- Não configure o alvo AVR globalmente. Mantenha a configuração e o firmware do Mega no futuro pacote `firmware/mega-pcb/`.

## Verificação

Execute em `obr-robot-V2/workspace/src/`:
```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --locked
```
> Ambiente desktop: Rust 1.99.1, sem câmera CSI/hardware físico. Valide câmera e hardware no Raspberry Pi.

## Restrição AVR/firmware

- Configuração AVR do Mega 2560 fica restrita ao futuro pacote `firmware/mega-pcb/`.
- Não configure AVR globalmente. Mantenha a configuração e o firmware do Mega no futuro pacote `firmware/mega-pcb/`.

## Legado Python

- `obr-robot-legacy/` NÃO é o fluxo da V2. Use apenas para entender hardware/ comunicação existente.

## Fase do projeto

- Fases 1-9: desktop (compilação cruzada, simulação, imagens).
- Fase 10: primeira a usar robô real.

## Concluído (Done Means)

- Comandos de verificação (fmt, lint, test, build) passam na versão estável.
- Mudança de comportamento requer teste focado que falha sem a correção.
- Ao concluir: atualize `obr-robot-V2/workspace/docs/` e `CURRENT_STATUS.md`.

Relate somente verificações que realmente foram executadas.