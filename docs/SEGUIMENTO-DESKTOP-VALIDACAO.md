# Seguimento de Validação Desktop — Robô OBR 2026 V2

**Data:** 19/12/2026  
**Validador independente:** cargo offline --locked, Rust 1.99.1  
**Objetivo:** permitir aos responsáveis pelo projeto distinguir resultados desktop, falhas e pendências por tarefa e fase. Não comprova runtime, integração Pi+Mega ou hardware.

**Fonte:** logs e resumos em `/tmp/opencode/obr-independent-final-audit/`. Esta correção documental confere evidências existentes; não repete Cargo nem executa hardware.

---

## Resultados da Validação

- `cargo fmt --check` — exit 0 (sem erros de formatação)
- `cargo clippy --offline --locked --all-targets --all-features -- -D warnings` — exit 0 (sem warnings)
- `cargo test --offline --locked` — exit 101: **60 passaram, 1 falhou** até fail-fast; o restante dos alvos e os doctests não foram executados nesse comando.
- `cargo build --offline --locked` — exit 0

**Execução adicional:** `cargo test --offline --locked --no-fail-fast` — exit 101: **169 testes não-doc passaram + 1 falha**, mais **4 doctests aprovados** = **173 aprovados de 174 executados**. Os doctests já estão incluídos nesse total.

**Ambiente registrado:** Rust/Cargo 1.99.1, `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-independent-final`. Não demonstra MSRV nem build ARM/AVR.

**Integridade:** `sha256sum-check.log` registra **38/38** entradas aprovadas do snapshot `archive/2026-12-19-pre-reinicio/`. É evidência da rodada independente, não uma nova execução nesta edição.

### Falha reportada

**tests/geometria_desktop.rs `linha_real_sob_sombra_baixo_contraste_fica_registrada`**

- **Status:** falha funcional aberta e violação do requisito visual, não aprovação conservadora.
- **Motivo:** o resultado `Ambigua` bloqueia uma linha genuína sob sombra/baixo contraste; a comparação com a verdade falha em `tests/geometria_desktop.rs:220`. Não comprova correção visual ou cumprimento do requisito, mesmo quando evita movimento.
- **Receitas:** as 20 receitas/amostras relatadas como `Ambigua` não constituem a matriz 1D nem uma janela aprovada. Não há avaliador T9 para fixar janelas, denominadores e critérios; não converter essa quantidade em cobertura integral.
- **Limites:** T5 ausente; T3/T4 parciais; T6/T7 e controle de T8 observados somente de forma isolada/simulada. Não se afirma completude de 3B–4D, C7/C8/C9 integrais ou seguimento desktop completo.
- **Contexto:** desenho aprovado em conversa; o rótulo “não aprovado” na spec está desatualizado. A aprovação do desenho não substitui revisão humana do diff crítico, ainda pendente. Sem rede, commit, integração ao runtime, hardware, câmera/serial real, ARM/AVR ou benchmarks nesta rodada.

### Registros git antes desta documentação

- **34 arquivos não rastreados** no registro histórico anterior à documentação (`git-status.log`, 34 linhas `??`): docs/superpowers/plans/2026-12-19-seguimento-desktop.md, docs/superpowers/specs/2026-12-19-seguimento-desktop-design.md, src/control/fila.rs, src/control/mod.rs, src/control/seguimento.rs, src/control/temporal.rs, src/lib.rs, src/vision/geometria.rs, src/vision/mod.rs, src/vision/observacao.rs, src/vision/preparacao.rs, src/vision/quadro.rs, src/vision/segmentacao.rs, tests/cenarios_desktop.rs, tests/clock_2c.rs, tests/fixtures/clock_2c.rs, tests/fixtures/frames_2c.rs, tests/fixtures/transport_2c.rs, tests/fixtures/vision_2b.rs, tests/frames_2c.rs, tests/geometria_desktop.rs, tests/integration_2c.rs, tests/observacao_desktop.rs, tests/preparacao_3a.rs, tests/preparacao_3a_fixtures.rs, tests/segmentacao_desktop.rs, tests/seguimento_desktop.rs, tests/seguimento_integrado.rs, tests/support/cenarios.rs, tests/support/mod.rs, tests/support/simulacao.rs, tests/temporal_desktop.rs, tests/transport_2c.rs, tests/vision_2b.rs.
- `main` é a **branch**, não o 35º arquivo. A contagem 34 não descreve o estado após as edições documentais.
- O diretório raiz `/run/media/daniel/share/Projetos/obr-2026-robot` não é um repositório Git; o estado da V2 está em `obr-robot-V2/`.

### Enumeração de arquivos por função

Os caminhos são relativos à V2; existência de arquivo não implica conclusão de fase:

| Função | Arquivos | Evidência e limite |
| --- | --- | --- |
| Biblioteca e preparação | `src/lib.rs`, `src/vision/{mod,quadro,preparacao}.rs`; `tests/preparacao_3a.rs`, `tests/preparacao_3a_fixtures.rs` | Base restaurada; 3A permanece parcial. |
| Receitas e dublês | `tests/fixtures/{vision_2b,clock_2c,frames_2c,transport_2c}.rs`; `tests/{vision_2b,clock_2c,frames_2c,transport_2c,integration_2c}.rs` | T1: 15 arquivos no conjunto com a linha anterior, 78 testes (10+22+12+5+12+13+4). Não são adaptadores de produção. |
| Observação e cenários | `src/vision/observacao.rs`; `tests/observacao_desktop.rs`, `tests/cenarios_desktop.rs`, `tests/support/{mod,cenarios}.rs` | T2 parcial; tipos e cenários não demonstram matriz visual 1D. |
| Segmentação e geometria | `src/vision/{segmentacao,geometria}.rs`; `tests/{segmentacao_desktop,geometria_desktop}.rs` | T3/T4 parciais; 7 testes de segmentação aprovados e geometria com 8 aprovados/1 falha. |
| Controle lógico | `src/control/{mod,fila,temporal,seguimento}.rs`; `tests/{temporal_desktop,seguimento_desktop}.rs` | T6/T7 isolados: 27 e 7 testes de integração Rust, mais unitários nos módulos de controle, executados pelo alvo de biblioteca `src/lib.rs`; não são firmware, drivers ou atuação. |
| Composição simulada | `tests/support/simulacao.rs`, `tests/seguimento_integrado.rs` | T8 parcial: 19 testes, observações sintéticas/coletor em memória; não percorre imagem → pipeline → rodas. |
| Entrada e manifestos | `src/main.rs`, `Cargo.toml`, `Cargo.lock` | Entrada mínima, sem integração do runtime; ferramentas aprovadas só no alvo desktop. |
| Planejamento | `docs/superpowers/plans/2026-12-19-seguimento-desktop.md`, `docs/superpowers/specs/2026-12-19-seguimento-desktop-design.md` | Não são evidência de implementação; desenho aprovado em conversa. |

Não há diretório `tests/controle/`: os testes estão diretamente em `tests/`. `clock_2c` e `frames_2c` caracterizam relógio/fonte falsos; não devem ser enumerados como lógica de controle de produção ou percepção implementada. `integration_2c` integra dublês, não os dois programas.

### Situação das tarefas do plano desktop

As tarefas T1–T10 não são as fases 1–10 do plano geral:

| Tarefa | Estado sustentado |
| --- | --- |
| T1 | Subconjunto de 15 arquivos restaurado e caracterizado por 78 testes; snapshot com 38/38 entradas íntegras. |
| T2 | Parcial: tipos/cenários presentes, sem demonstração integral dos vetores e critérios. |
| T3/T4 | Parciais; falha visual impede promover percepção como concluída. |
| T5 | Ausente: `src/vision/pipeline.rs` e `tests/pipeline_desktop.rs`; composição visual/envelope e normalização de replay não demonstradas. |
| T6/T7 | Código lógico e testes isolados/sintéticos; não comprova runtime ou segurança física. |
| T8 | Parcial: somente composição de controle simulada; T5 ausente impede seguimento integrado a partir de imagens. |
| T9 | Ausente: `tests/support/metricas.rs`, `tests/metricas_desktop.rs`, `tests/ciclo_desktop.rs`; matriz 1D e benchmark de 200 ciclos não demonstrados. |
| T10 | Validação independente executada com falha; relatório não encerra tarefas anteriores nem substitui revisão humana. |

### Resumo das fases gerais 5–10

Todas permanecem pendentes; mocks isolados não equivalem à cobertura dessas fases:

| Fase do plano geral | Estado e trabalho pendente |
| --- | --- |
| 5 — Adaptadores do Pi | Pendente: fonte de reprodução de produção, backend CSI, codec e sessão USB. Fixtures de transporte/quadros não os implementam. |
| 6 — Lógica e drivers Mega PCB | Pendente: parser, mistura de motores, watchdog e drivers; `firmware/mega-pcb/` ainda não criado. Sem compile/flash AVR. |
| 7 — Integração sem hardware | Pendente: executáveis Pi/Mega, malha fechada com modelo de rodas e ponta a ponta quadro → bytes → rodas → parada. `main.rs` mínimo e T8 simulado não cumprem 7A–7D. |
| 8 — Regressões e falhas | Pendente: matriz visual/de trajetória e falhas sobre o fluxo integrado. Casos isolados existentes não cumprem 8A–8D; não depende de injetar falhas em hardware nesta fase. |
| 9 — Builds e prontidão | Pendente: artefatos ARM/AVR, roteiro e revisão de prontidão. Build desktop aprovado não valida 9A–9D; teste global permanece com falha. |
| 10 — Bancada e pista | Não executada: 10A–10D, sem câmera Pi, USB/atuação, pista ou medições físicas. |

### Divergências e observações

- O único alvo com falha nos logs é geometria; isso é falha funcional e violação do requisito visual, não evidência de que o contrato está cumprido.
- Não houve rede, commits, integração ao runtime, testes físicos, artefatos ARM/AVR ou benchmarks nesta rodada.
- O desenho foi aprovado em conversa; a spec mantém rótulo desatualizado, fora do escopo desta edição. O diff crítico de implementação ainda exige revisão humana.
- O registro de 34 arquivos não rastreados antecede esta documentação; não é inventário atualizado nem inclui a branch `main`.
- Os logs finais demonstram resultados de execução, não por si só um ciclo TDD vermelho/verde. Evidências TDD anteriores permanecem relatos separados; não foram repetidas aqui.
- Não há medição de `t_zero`, rodas, cadência MOVE garantida, handshake 1A ou aprovação integral C7/C8/C9. Zero lógico/STOP simulado não demonstra parada física.

### Histórico e correções de interpretação

A edição documental anterior confundiu contagens e escopos. Este registro preserva a rastreabilidade sem manter as alegações como estado válido: atribuiu 169 aprovações ao comando com fail-fast e 170 aprovações não-doc ao comando completo; classificou mocks como cobertura das fases 5–9; incluiu `main` como arquivo; e tratou bloqueio de linha genuína como ausência de quebra de contrato. Essas interpretações ficam substituídas pelas contagens, funções e pendências verificadas neste relatório. Os históricos de 0/18/168/186 testes nos arquivos de status pertencem a rodadas anteriores, não à suíte desta auditoria.

---
*Este documento é uma atualização de seguimento ao estado verificado (CURRENT_STATUS.md e obr-robot-V2/CURRENT_STATUS.md) e deve ser lido em conjunto com os arquivos de status raiz e V2.*
