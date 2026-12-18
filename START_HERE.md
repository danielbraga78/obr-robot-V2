# Comece aqui — Robô OBR 2026 V2

Este repositório contém a reescrita em Rust do robô OBR 2026. A primeira
entrega é seguir linha com a câmera do Raspberry Pi e o Mega 2560 com PCB,
comunicando-se por USB serial.

## Início de sessão

Leia estes arquivos nesta ordem:

1. `PROJECT_PREFERENCES.md` — decisões persistentes.
2. `CURRENT_STATUS.md` — estado verificado.
3. `START_HERE.md` — visão geral e comandos.

Consulte `docs/` apenas para o contexto necessário à tarefa. Comece por
`docs/REESTRUTURACAO.md` para arquitetura e `docs/PLANO-10-FASES.md` para
escopo e dependências.

## Verifique as mudanças

Execute os comandos na raiz deste repositório:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --locked
```

Mantenha os testes restritos a fixtures, mocks e diretórios temporários. Não
use dispositivos físicos em testes automatizados.
