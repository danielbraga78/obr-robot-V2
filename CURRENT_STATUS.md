# Estado verificado — Robô OBR 2026 V2

Fonte única da verdade para o estado do projeto.

## Última verificação (18/12/2026)

- O pacote Cargo `obr-robot` usa Rust edição 2024. `src/main.rs` ainda é um
  ponto de entrada mínimo; não há dependências no `Cargo.toml`.
- `src/vision/`, `src/control/` e `src/hardware/` estão reservados para os
  módulos da aplicação do Raspberry Pi.
- `docs/` contém as decisões de reestruturação, o plano de 10 fases e os
  contratos e referências da Fase 1.
- O repositório GitHub público da V2 é
  `https://github.com/danielbraga78/obr-robot-V2`.
- O pacote de firmware AVR/Mega ainda não foi criado; a configuração AVR deve
  permanecer isolada em `firmware/mega-pcb/`.
- A toolchain Rust 1.99.1 está instalada neste ambiente. `cargo fmt --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --locked` e `cargo build --locked` passaram; a suíte contém
  zero testes.
- Nenhuma implementação da Fase 1 foi iniciada.
