# Preferências persistentes — Robô OBR 2026 V2

Registre aqui decisões duradouras do projeto, não estado temporário nem
resultados de validação.

## Arquitetura e build

- Escreva a aplicação do Raspberry Pi em Rust, edição 2024, com o pacote Cargo
  na raiz deste repositório.
- Mantenha a configuração AVR restrita ao futuro pacote
  `firmware/mega-pcb/` para preservar a compilação e os testes no desktop.
- Use `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --locked` e `cargo build --locked` para verificar mudanças.

## Ferramentas de PCB

- Use KiCad e o KiCAD-MCP-Server para o futuro redesenho da PCB.
- Mantenha o servidor restrito ao projeto V2 e em modo somente leitura até uma
  tarefa autorizar alterações de projeto.

## Delegação

- Resolva diretamente dúvidas e tarefas simples quando possível. Para trabalho
  curto que precise de delegação, escolha um perfil rápido adequado; não use
  Kimi ou GLM para tarefas rápidas.
- Distribua o trabalho entre NVIDIA, GitHub Copilot e OpenCode. Use OpenAI
  somente para tarefas complexas.
- Use modelos reserva de outro provedor somente após indisponibilidade explícita
  antes do início do trabalho.
