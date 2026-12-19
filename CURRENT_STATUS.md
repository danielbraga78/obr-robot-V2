# Estado verificado — Robô OBR 2026 V2

Fonte única da verdade para o estado do projeto.

## Estado ativo após arquivamento (19/12/2026)

- Implementação de visão/biblioteca, testes, fixtures e planos/desenho aprovados para arquivamento foram preservados em [snapshot histórico](archive/2026-12-19-pre-reinicio/README.md): 26 movimentos, 11 cópias e backup adicional do status da raiz. SHA-256, bytes e permissões das 38 origens/cópias foram conferidos antes de remover as 26 origens.
- O código Rust ativo contém apenas `src/main.rs`, ainda mínimo; `Cargo.toml`, `Cargo.lock`, configurações locais e demais arquivos foram preservados. Ativo: `fmt/clippy/test/build` exit 0, 0 testes validados; zero testes não demonstram funcionalidade
- O snapshot passou novamente em 186 testes após o arquivamento; 3A e 2C permanecem parciais, sem demonstração de runtime ou hardware. A revisão humana do diff crítico permanece pendente
- Os registros abaixo descrevem estados anteriores, não o pacote ativo. Caminhos dos 26 arquivos retirados devem ser consultados no snapshot; referências frágeis estão registradas no README dele.

## Validação Pós-Arquivamento (19/12/2026)

- Snapshot A confirmado: `obr-robot-V2/archive/2026-12-19-pre-reinicio` — sha256sum --check 38/38 exit0
- Validação de ferramentas offline no snapshot:
  - `cargo fmt --check` — exit 0 (sem erros de formatação)
  - `cargo clippy --offline --locked --all-targets --all-features -- -D warnings` — exit 0 (sem warnings)
  - `cargo test --offline --locked` — 186 testes (1+22+12+12+31+53+13+4+8+15+5+10); contagem histórica preservada
  - `cargo build --offline --locked` — exit 0
  - CARGO_TARGET_DIR=/tmp/opencode/obr-archive-snapshot-verify
- Alvo ativo obr-robot-V2, target /tmp/opencode/obr-archive-active-verify: `fmt/clippy/test/build` exit 0, 0 testes; zero testes não demonstram funcionalidade
- Revisão humana do diff ainda pendente; sem stage/commit/push; hardware não validado

## Histórico anterior ao arquivamento (registro iniciado em 18/12/2026)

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
- Em rodada documental anterior: não foram executados testes de software ou hardware; verificação se limitou a conferência de documentos e índices. Toolchain Rust 1.99.1 instalada neste ambiente desktop. Na rodada atual (18/12/2026), desktop Rust 1.99.1: `cargo fmt --check`, `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`, `cargo test --offline --locked` (18 testes: 10 visão, 8 protocolo) e `cargo build --offline --locked` todos aprovados exit 0. Histórico preservado: rodada anterior declarava zero testes; esta rodada incorpora 18 testes usando fixtures e verificador de referência, sem atribuir o status anterior aos testes atuais.
- Neste desktop, KiCad 10.0.9, as bibliotecas de símbolos/footprints e os modelos
  3D estão instalados. KiCAD-MCP-Server 2.10.0 está registrado localmente no
  OpenCode da V2 em modo somente leitura; a verificação de dependências passou e
  o servidor aparece conectado. O build e os 210 testes TypeScript passaram.
- A auditoria npm ainda aponta uma vulnerabilidade alta em Zod 3, sem correção
  compatível; não apliquei a atualização major para Zod 4.
- Nenhum arquivo de projeto de placa foi alterado.
- Contratos 1A–1D integrados documentalmente; revisão independente realizada; usuário informou revisão do diff documental da Fase 1, mas não declarou aprovação expressa; diffs novos de 2B/2D ainda aguardam revisão obrigatória; fechamento formal e alinhamento documental continuam pendentes; **somente** revisão documental da Fase 1 foi realizada; novos diffs de 2B/2D (incluindo tests/fixtures/vision_2b.rs, tests/vision_2b.rs, tests/fixtures/protocol_2d.rs, tests/protocol_2d.rs, docs/superpowers/plans/2026-12-18-fase-2b-2d.md e docs/FASE-1-CONTRATOS.md) aguardam revisão humana; nenhum deles tem aprovação humana ainda; não verifica/valida a implementação de produção ou testes físicos.
- não houve implementação de produção (runtime do robô) nem testes físicos/de hardware nesta rodada; os testes executados foram os 18 de fixtures/verificador no desktop.
- Revisão humana informada pelo usuário: revisão do diff documental da Fase 1 registrada; diffs novos de 2B/2D ainda aguardam revisão obrigatória; nenhuma aprovação foi atribuída a eles; não verifica/valida a implementação de produção ou testes físicos.
- Revisão automatizada: revisão documental independente e git diff --check nos arquivos rastreados; git diff --check cobre apenas rastreados. quatro arquivos de testes, índice e plano estão não rastreados; índice tinha sido conferido separadamente na rodada documental anterior, conforme relato histórico. Em 18/12/2026: 18 testes executados offline (10 visão, 8 protocolo) após correções; CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-validation-target `cargo fmt --check`, `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`, `cargo test --offline --locked` e `cargo build --offline --locked` todos exit 0. Na rodada documental anterior não foram executados testes de software ou hardware (apenas conferência de documentos e índices); nesta rodada de 18/12/2026 foram executados 18 testes (10 visão, 8 protocolo) usando fixtures e verificador de referência, todos exit 0.
- **Nova rodada (19/12/2026): validação de ferramenta com CARGO_TARGET_DIR=/tmp/opencode/obr-c8-final-verify:**
  - `cargo fmt --check` — exit 0 (sem erros de formatação)
  - `cargo clippy --offline --locked --all-targets --all-features -- -D warnings` — exit 0 (sem warnings)
  - `cargo test --offline --locked` — 168 testes (22+12+12+31+53+8+15+5+10); contagem inicial relatada 150 corrigida
  - `cargo build --offline --locked` — exit 0

- **C7 status**: relato anterior sobre mudança de classificação de `CorteLocal` posterior a `StopAceite` foi corrigido na rodada posterior; revisão independente estática final não encontrou achados acionáveis nos pontos revistos; corte anterior a zero segue proteção conservadora; corte após zero não retroage sobre cadeia nominal demonstrada; validação global atual passou.

- **C8 — escopo confirmado**: somente prefixo simulado até zero, não valida cadência MOVE, retomada, causalidade independente, handshake completo, runtime nem hardware; 2C/fase 2 não completa, ARM/AVR/CSI/USB físico não demonstrados. Necessita revisão humana para diffs críticos.

- Recurso parcial 3A — preparação de imagem: validação com 186 testes (1+22+12+12+31+53+13+4+8+15+5+10) usando target /tmp/opencode/obr-3a-last, cargo/rustc 1.99.1. fmt/check, clippy/test/build exit 0. 13 preparacao_3a, 4 preparacao_3a_fixtures. Anterior rodada 184 foi intermediária antes dos dois testes extras. GRAY8, orientação antes ROI, referências, vista, envelope; nenhuma normalização, detector/runtime/controle/hardware. Mutação teste panic fora de limites não comprova detecção de orientação. Revisão humana do diff crítico pendente.

- Raiz é diretório pai não repositório git; estado da V2 identificado em `obr-robot-V2/`.

- Nenhum falso positivo detectado: todos os 20 testes existentes continuam passando sem alteração de comportamento.
