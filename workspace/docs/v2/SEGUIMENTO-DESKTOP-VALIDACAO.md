# Seguimento de Validação Desktop — Robô OBR 2026 V2

**Leitura do estado corrente:** veja a [rodada T9/angular de 21/12/2026](#rodada-t9-angular-2026-12-21). A data de abertura e as atualizações preexistentes, inclusive títulos que dizem “estado atual”, pertencem ao histórico; seus resultados não substituem a rodada mais recente.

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
<a id="atualizacao-desktop-2026-12-21"></a>

## Atualização desktop — estado atual em 21/12/2026

Esta seção orienta a leitura do checkout atual e substitui, como estado atual, os relatos históricos de **T5 ausente** neste documento e em `CURRENT_STATUS.md`. O histórico de 19/12 permanece inalterado. **T5 está parcial**, com composição desktop e normalização aritmética de replay simulado; não há aprovação integral do seguimento.

### Evidências de execução

A validação existente está em `/tmp/opencode/obr-independent-lint-rename-PiXcbe/`. Esta correção documental consultou os logs e o código, sem repetir Cargo. `environment.txt` registra Cargo **1.99.1** (`5f94df478`) e rustc **1.99.1** (`58cf8f9c3`), `CARGO_NET_OFFLINE=true` e `CARGO_TARGET_DIR=/tmp/opencode/obr-independent-lint-rename-PiXcbe/target`.

Os resultados em `exit-codes.tsv`, `test.log` e `summary.txt` são:

| Verificação da rodada | Resultado |
| --- | --- |
| Formatação (`cargo fmt`) | exit 0 |
| Lint (`cargo clippy`) | exit 0 |
| Suíte completa (`cargo test`, relatada com `--no-fail-fast`) | exit 101; 191 aprovações não-doc, 1 falha e 4 doctests aprovados |
| Compilação (`cargo build`) | exit 0 |

Total: **195 aprovados e 1 falha em 196 executados, 0 ignorados**. Os **4 doctests já estão incluídos** nos 195. Os logs disponíveis não transcrevem as linhas completas dos comandos; não confirmam isoladamente todas as opções usadas. Os comandos de verificação definidos pelo projeto são `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --locked` e `cargo build --locked`; listá-los aqui não significa que foram reexecutados nesta edição.

A falha permanece em `tests/geometria_desktop.rs::linha_real_sob_sombra_baixo_contraste_fica_registrada`: uma linha genuína sob sombra/baixo contraste retorna `Ambigua`. É falha funcional e violação do requisito visual, não êxito conservador.

### O que os testes demonstram

- **Pipeline — 10 testes:** `tests/pipeline_desktop.rs` exercita `src/vision/pipeline.rs::observar`, composição de preparação → segmentação → geometria. Verifica preservação do envelope, orientação antes da ROI, payloads e motivos de erro com fixtures sintéticas. Não demonstra a matriz de imagens reais nem corrige a regressão de baixo contraste.
- **Replay — 5 testes de aritmética:** `tests/replay_simulado_desktop.rs` exercita `ReplaySimulado` em `tests/support/cenarios.rs`. A normalização calcula `base_mono_us + (gravado_us - primeiro_gravado_us)` com operações verificadas. Os testes cobrem base, deslocamento, repetição sem rebase e erros de subtração/overflow. Não avaliam classificação visual. O helper não impõe ordem nem frescor: pode devolver novamente um carimbo anterior ao último entregue, desde que não seja anterior ao primeiro gravado.
- **Cenários visuais C1/C2/C3:** em `tests/seguimento_visual_desktop.rs`, `c1-normal`, `c2-esquerda-normal` e `c3-normal` têm verdade de linha, mas retornam `Ambigua` e levam a STOP lógico simulado. Os testes caracterizam essa limitação; passar neles não prova sucesso visual. `Ambigua` em C2 tampouco prova múltiplas trilhas. Casos adicionais de faixas sintéticas exercitam linha válida e múltiplos candidatos, sem certificar as geometrias reais.

### Pendências e limites

- **T5 parcial:** pipeline e helper de replay estão presentes, mas não aprovam matriz visual real, runtime, controle integral ou integração física. Testes sintéticos e STOP lógico não certificam comportamento nem parada físicos; as fases gerais não são encerradas por essa evidência.
- **Recuperação antiga não confirmada:** o worktree `/tmp/opencode/obr-politica-visual-task23` está ausente; os backups temporários daquela recuperação foram relatados como ausentes. Isso não estabelece que sejam irrecuperáveis. A preservação da antiga recuperação de controle não foi confirmada, e sua validação não é atribuída ao checkout atual.
- **Revisão pendente:** o diff crítico de código permanece sem commit e exige revisão humana. Esta correção altera somente documentação; não houve alteração de código, rede, hardware ou commit.

*Este documento é uma atualização de seguimento ao estado verificado (CURRENT_STATUS.md e obr-robot-V2/CURRENT_STATUS.md) e deve ser lido em conjunto com os arquivos de status raiz e V2.*

---
<a id="rodada-t9-angular-2026-12-21"></a>

## Rodada T9/angular — 21/12/2026

Para os responsáveis pela validação desktop, esta seção reúne a evidência mais recente e os bloqueios que impedem aprovar o seguimento. Ela sucede a primeira atualização de 21/12, sem apagar suas conclusões históricas. T5 e T9 estão parciais; os registros anteriores de tarefas ausentes e suas contagens não descrevem esta rodada.

### Execução independente e contagens

As fontes são `REPORT.md`, `environment.txt`, `exits.tsv`, `fmt.log`, `clippy.log`, `test.log` e `build.log` em `/tmp/opencode/obr-independent-post-benchmark-lint-h77ami/`. Os logs incluem os comandos completos. O ambiente registra Cargo/rustc **1.99.1**, branch `main`, HEAD `0bd359406c2f3d844416e02c6572c2bcc54a5775`, `CARGO_NET_OFFLINE=true` e `CARGO_TARGET_DIR=/tmp/opencode/obr-independent-post-benchmark-lint-h77ami/target`. Esse HEAD identifica a base Git, não uma revisão que incorpore as alterações locais.

Os resultados conferidos nos logs são:

| Comando registrado | Resultado |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --offline --locked --all-targets --all-features -- -D warnings` | exit 0 |
| `cargo test --offline --locked --no-fail-fast` | exit 101 |
| `cargo build --offline --locked` | exit 0 |

A soma das linhas `test result` é **237 aprovações não-doc + 4 doctests aprovados = 241 aprovados**, com **2 falhas**. São **243 testes executados**, mais **1 ignorado**, ou 244 entradas. Não some os doctests novamente. Esta edição documental leu e conferiu esses resultados, sem executar novamente Cargo; lint e build aprovados não tornam a suíte aprovada.

### Duas falhas funcionais, não aprovação conservadora

As falhas registradas são:

- `tests/geometria_desktop.rs::linha_real_sob_sombra_baixo_contraste_fica_registrada`, asserção na linha 220: uma linha genuína sob sombra/baixo contraste retorna `Ambigua`. O requisito visual continua violado.
- `tests/metricas_janelas_desktop.rs::janelas_fixas_c1_c4_c5a_gate_visual_1d`, asserção na linha 313: as **18 janelas sintéticas** de índices `0..20`, denominador fixo **20**, são reprovadas. Abrangem C1, C2 esquerda/direita, C3, C4 e C5A, cada uma em normal, sombra e baixo contraste. O log registra **360 quadros, todos com `payload=Ambigua`**.

A montagem das janelas é validada antes de chamar o detector, com verdade geométrica independente e configuração fixa. Isso distingue fixture inválida de reprovação visual; não demonstra aprovação das 25 geometrias ou das fotos do projeto. `Ambigua` e STOP lógico simulado não são sucesso de seguimento nem prova de parada física.

### T9 preparada parcialmente, sem medição de desempenho

O código presente oferece os seguintes recursos de teste:

- `tests/support/metricas.rs` define os estados `Aprovado`, `Reprovado` e `Invalido`. `avaliar_visao` exige 20 resultados válidos, pelo menos 19/20 com erro de estimação absoluto até 15 px e pico até 30 px. `avaliar_ciclos` exige 200 durações, todas até 50 ms. Esses avaliadores e seus casos em `tests/metricas_desktop.rs` testam critérios, não medem desempenho real.
- `tests/metricas_janelas_desktop.rs` prepara e executa as janelas sintéticas fixas; o alvo registra 5 aprovações e a falha do gate visual. Não há aprovação integral da matriz 1D.
- `tests/ciclo_desktop.rs::duzentos_ciclos_reais` prepara um benchmark opt-in de 200 ciclos de computação desktop, com metadados obrigatórios `OBR_BENCH_*`, medição por `Instant` e coleta em memória. O nome não indica robô físico: o ensaio não inclui codec, ACK, rodas ou `t_zero`.

O benchmark está marcado `#[ignore = "medicao explicita de 200 ciclos no desktop"]`. O log confirma que foi ignorado; a rodada não usou `--ignored`. As 12 aprovações do alvo `ciclo_desktop` não são 200 ciclos medidos. **Não há certificação de desempenho**, cadência do runtime ou prontidão ARM/AVR. Uma eventual medição exige autorização específica; não foi executada nesta edição.

### Correção angular e evidência de regressão

Em `src/vision/observacao.rs`, `validar_linha` (linhas 97–104) e `angulo` (linhas 167–176) usam comparações estritas para o intervalo aberto `(-90, 90)`. A validação rejeita −90 como `PayloadMalformado`; o cálculo rejeita um resultado arredondado a ±90 como `GeometriaForaDoDominio`, sem saturar nem ocultar o ângulo como `None`.

Os **6 testes de `tests/observacao_angulo_contrato.rs`** passam no `test.log` independente. Cobrem −90, o primeiro `f64` interior acima dele, cálculo arredondado a ambas as fronteiras, inclinações interiores com sinal preservado e coordenadas não finitas.

As evidências complementares anteriores, consultadas sem repetir os testes, são:

- `/tmp/opencode/obr-angulo-red-Paxkas/test.log`: o teste de rejeição de −90 falhou quando a validação ainda o aceitava (`Ok(())` em lugar de `Err(PayloadMalformado)`).
- `/tmp/opencode/obr-angulo-calculo-QyoQUH/focused.log`: os 6 testes focados passaram na cópia de trabalho isolada.
- `/tmp/opencode/obr-angulo-calculo-QyoQUH/mutation.diff` e `mutation.log`: a mutação na cópia `project/` reintroduziu o intervalo semiaberto no cálculo; o teste de arredondamento a −90 falhou com `Ok(Some(-90.0))`, enquanto os outros 5 passaram. Isso demonstra sensibilidade à regressão específica, não correção integral da visão.

A correção angular já estava no checkout antes desta edição documental. Alterações críticas em `src/vision/` continuam sujeitas à **revisão humana pendente**.

### Limites e continuidade

O pipeline de T5 continua parcial. `ReplaySimulado::normalizar`, em `tests/support/cenarios.rs`, soma à base o deslocamento desde o primeiro carimbo gravado, com aritmética verificada. Não mantém o último carimbo entregue nem verifica idade; portanto, não garante ordem ou frescor.

Esta evidência não aprova fotos reais, runtime, integração Pi+Mega, desempenho ou comportamento físico. As fases gerais 5–9 permanecem pendentes; a fase 10 não foi executada. A presença dos avaliadores e do benchmark preparado substitui a antiga descrição de T9 ausente, mas não encerra a tarefa.

A ausência registrada do worktree `/tmp/opencode/obr-politica-visual-task23` e dos backups temporários daquela recuperação não demonstra que o trabalho seja irrecuperável. A preservação da antiga recuperação de controle também não está confirmada; resultados daquela recuperação não validam este checkout.

Esta edição altera somente `CURRENT_STATUS.md` e este documento, após backups com `cp -p`. Preserva o histórico e as edições anteriores, sem alteração de código, rede, hardware ou commit. O próximo passo permanece tratar as duas falhas visuais e obter revisão humana do diff crítico; os resultados históricos, inclusive outras atualizações de 21/12, não substituem este estado.
