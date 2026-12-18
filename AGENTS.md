# Instruções do projeto

Leia `PROJECT_PREFERENCES.md`, `CURRENT_STATUS.md` e `START_HERE.md` no início
de cada sessão, nessa ordem. Abra apenas o contexto necessário em `docs/`.

## Segurança e revisão

- Diagnostique o ambiente e confirme o alvo antes de alterar arquivos.
- Use leitura como padrão; peça autorização antes de operações de escrita fora
  do trabalho explicitamente solicitado.
- Testes usam somente fixtures, mocks e diretórios temporários; nunca operam
  dispositivos físicos nem dados de produção.
- Exija revisão humana para mudanças em `src/main.rs`, `src/vision/`,
  `src/control/`, `src/hardware/`, `Cargo.toml` e `Cargo.lock`.
- Não configure o alvo AVR globalmente. Mantenha a configuração e o firmware do
  Mega no futuro pacote `firmware/mega-pcb/`.

## Verificação

Execute na raiz do repositório:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --locked
```

Relate somente verificações que realmente foram executadas.
