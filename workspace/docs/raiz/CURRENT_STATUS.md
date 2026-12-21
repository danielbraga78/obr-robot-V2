# Estado verificado do projeto — Robô OBR 2026

Fonte única da verdade. Atualizado apenas quando há mudança verificada de comportamento ou estrutura.

## Atualização de validação desktop (19/12/2026)

- Evidências: `/tmp/opencode/obr-independent-final-audit/`; comandos executados pela validação independente anterior, não repetidos nesta correção documental. Rust/Cargo 1.99.1, `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-independent-final`.
- `cargo fmt --check`, `cargo clippy --offline --locked --all-targets --all-features -- -D warnings` e `cargo build --offline --locked`: exit 0. `cargo test --offline --locked`: exit 101, **60 passaram e 1 falhou** até a interrupção por fail-fast; não executou o restante nem doctests.
- `cargo test --offline --locked --no-fail-fast`: exit 101, **169 passaram e 1 falhou sem doctests**, mais **4 doctests aprovados**; total **173 aprovados de 174 executados**. Não somar os doctests novamente ao total.
- Falha funcional e violação do requisito visual: `tests/geometria_desktop.rs::linha_real_sob_sombra_baixo_contraste_fica_registrada` retorna `Ambigua` para linha genuína sob sombra/baixo contraste. O bloqueio conservador não é êxito visual. As 20 receitas/amostras relatadas como `Ambigua` não demonstram a matriz nem uma janela de aprovação 1D.
- Snapshot preservado: log de integridade com **38/38** entradas aprovadas. T1 restaurou **15 arquivos**, caracterizados por **78 testes**; não é restauração integral. T2/T3/T4 parciais; T5 (pipeline) e T9 (métricas/benchmark) ausentes. T6/T7 e a composição de controle de T8 têm apenas evidências isoladas/simuladas, não seguimento visual integrado completo.
- Funções dos arquivos: `src/vision/` contém quadro/preparação, observação, segmentação e geometria parciais; `src/control/` contém fila, supervisor temporal e seguidor lógico. `tests/clock_2c.rs`, `frames_2c.rs`, `transport_2c.rs` e `integration_2c.rs` caracterizam dublês; `tests/support/` e `seguimento_integrado.rs` compõem simulação de testes. Não há `tests/controle/`; relógio/fonte falsos não são drivers, nem integração Pi+Mega.
- Fases gerais **5–9 pendentes**, exceto mocks isolados de teste que não cumprem essas fases: 5 adaptadores Pi, 6 firmware/drivers Mega, 7 executáveis/malha fechada/ponta a ponta, 8 matriz de regressões/falhas, 9 artefatos ARM/AVR e prontidão. Fase **10 não executada**, sem bancada/pista. T5–T9 do plano desktop não são as fases 5–9 do plano geral.
- Registro Git anterior à documentação: **34 arquivos não rastreados**, não contagem atual; `main` é a branch, não arquivo não rastreado. A raiz não é repositório; o alvo Git é `obr-robot-V2/`.
- Desenho aprovado em conversa, embora a spec ainda contenha “não aprovado”; revisão humana do **diff crítico de código permanece pendente**. Não houve rede, hardware, câmera/serial real, ARM/AVR, benchmark, commit ou integração ao runtime nesta rodada.
- Detalhamento por função, fase e evidência: [relatório de validação desktop](obr-robot-V2/docs/SEGUIMENTO-DESKTOP-VALIDACAO.md). Os registros seguintes são históricos e não substituem esta atualização.

## Histórico — estado ativo após arquivamento (19/12/2026)

- Na V2, implementação de visão/biblioteca, testes, fixtures e planos/desenho aprovados para arquivamento foram preservados em [snapshot histórico](obr-robot-V2/archive/2026-12-19-pre-reinicio/README.md): 26 movimentos, 11 cópias e backup adicional deste status em `contexto-raiz/CURRENT_STATUS.md`. SHA-256, bytes e permissões das 38 origens/cópias foram conferidos antes de remover as 26 origens.
- O código Rust ativo da V2 contém apenas `src/main.rs`, ainda mínimo; manifestos, configurações locais e demais arquivos foram preservados. Ativo: `fmt/clippy/test/build` exit 0, 0 testes validados; zero testes não demonstram funcionalidade.
- O snapshot passou novamente em 186 testes após o arquivamento; 3A e 2C permanecem parciais, sem demonstração de runtime ou hardware. A revisão humana do diff crítico permanece pendente
- Os registros abaixo são históricos, não validação do estado ativo. Os caminhos retirados da V2 passam a ser consultados no snapshot, cujo README registra referências frágeis.

## Histórico — validação pós-arquivamento (19/12/2026)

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

- Sistema de subagentes implementado na raiz do repositório (`AGENTS.md`, `.opencode/opencode.json`, `PROJECT_PREFERENCES.md`, `START_HERE.md`, `CURRENT_STATUS.md`).
- Configuração local de subagentes distribuída entre OpenCode, NVIDIA e GitHub Copilot, com OpenAI reservado ao perfil de tarefas complexas. Há oito perfis principais, oito reservas e dois perfis de complexidade; após `opencode reload`, `opencode debug agents` listou 18 IDs. Um teste seguro confirmou que o orquestrador inicia `subagent-diagnostico` e recebe a resposta; os fallbacks não foram exercitados. Especialistas em `mode: subagent` devem ser invocados pelo orquestrador. Contratos 1A–1D integrados documentalmente; revisão independente realizada; usuário informou revisão do diff documental da Fase 1, mas não declarou aprovação expressa; diffs novos de 2B/2D ainda aguardam revisão obrigatória; fechamento formal e alinhamento documental continuam pendentes; **somente** revisão documental da Fase 1 foi realizada; novos diffs de 2B/2D (incluindo tests/fixtures/vision_2b.rs, tests/vision_2b.rs, tests/fixtures/protocol_2d.rs, tests/protocol_2d.rs, docs/superpowers/plans/2026-12-18-fase-2b-2d.md e docs/FASE-1-CONTRATOS.md) aguardam revisão humana; nenhum deles tem aprovação humana ainda; não verifica/valida a implementação de produção ou testes físicos.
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

- Relato histórico, não conclusão da auditoria atual: “Nenhum falso positivo detectado: todos os 20 testes existentes continuam passando sem alteração de comportamento.” Isso não comprova matriz 1D nem elimina a falha visual registrada na atualização.

## Análise de Contraste e Sombra (estudo experimental — 21/12/2026)

### Contexto
Este documento resume hallazgos experimentais sobre distribuições de intensidade de pixel,
sombreamento e contraste no pipeline de visão da V2, executado em ambiente offline
com `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-c8-final-verify`.

### Hallazgos Principais

1. **`evidencia_residual` é acionado por QUALQUER pixel < 140 (fundo_min_ausencia)**
   - O threshold `fundo_min_ausencia: 140` no `ConfigSegmentacao` faz com que
     `evidencia_residual = true` quando **qualquer** pixel na ROI estiver abaixo 140.
   - Isso inclui pixels da linha (valor 20 = `LINHA`) em casos normal/baixo-contraste,
     não apenas pixels sombreados.
   - Pixels de fundo (valor 220 = `FUNDO`) não acionam sozinhos (220 >= 140).

2. **Bloqueio conservador promove `Valida` -> `Ambigua`**
   No final de `geometria::estimator` (geometria.rs:374):
   ```rust
   match payload_linha(mascara.dominio, config, &intervalos, trilha) {
       Ok(Payload::Valida(_)) if mascara.evidencia_residual => Payload::Ambigua,
       Ok(payload) => payload,
       Err(motivo) => invalidar(motivo),
   }
   ```
   Quando `evidencia_residual` é `true` e a linha seria `Valida`, o resultado
   é promovido para `Ambigua`. Isso é o "bloqueio conservador" documentado em
   CURRENT_STATUS.md como "O bloqueio conservador não é êxito visual".

3. **Sobreposição fundamental: linha presente + pixel abaixo threshold**
   A fonte do problema: o próprio pixel da linha tem valor 20 (LINHA), que é
   abaixo do threshold 140. Portanto, mesmo uma linha genuína e claramente
   visível classificará como `Ambigua` se houver qualquer pixel abaixo 140 na ROI.
   Isso cria sobreposição entre:
   - "Linha normal" (linha=20 < 140 => `evidencia_residual=true` => `Ambigua`)
   - "Linha sob sombra" (linha=20/100 < 140 + fundo sombreado < 140 => `Ambigua`)
   - "Sem linha" (fundo=220 >= 140, sem residual => `Ausente`)

### Resultados de Testes Experimentais

O novo teste `tests/distribuicao_contraste.rs` (módulo experimental) caracterizou
três cenários principais usando fixtures existentes e o pipeline completo
(preparação -> segmentação → geometria):

- **`distribuicao_baixocontraste_sombreado_test`**: PASSOU
  - Cenário: C1 Baixo-Contraste + Sombra
  - Linha genuína (x_verdade=320) detectada mas classificada como `Ambigua`
  por `evidencia_residual=true`. Isso corresponde exatamente ao teste
  `linha_real_sob_sombra_baixo_contraste_fica_registrada` que falha.

- **`distribuicao_sem_linha_test`**: PASSOU
  - Cenário: C4 Sem Linha (apenas fundo=220)
  - Sem `evidencia_residual` (fundo 220 >= 140), resultado `Ausente` correto.

- **`distribuicao_c1_normal_test`**: FALHOU (confirma a descoberta)
  - Cenário: C1 Normal (linha clara, "sem sombra artificial")
  - **Mesmo sem sombra artificial**, `evidencia_residual=true` porque o pixel
    da linha tem valor 20 < 140. O resultado é `Ambigua` em vez de `Valida`.
  - Isso demonstra que o problema afeta **todos** os casos onde o pixel da
    linha está abaixo do threshold, não apenas casos com sombra.

### Distribuição de Valores de Pixel por Cenário

| Cenário | Fundo | Linha | evidencia_residual | Payload Final |
|---------|-------|-------|-------------------|--------------|
| c1-normal | 220 | 20 | **true** (linha < 140) | Ambigua (promovido) |
| c1-baixo-contraste | 140 | 100 | **true** (ambos < 140) | Ambigua |
| c1-sombra | 220 + sombra | 20 + sombra | **true** | Ambigua |
| c4-sem_linha | 220 | - | false (nenhum < 140) | Ausente |

### Limitações e Designe Notes

- O threshold único `fundo_min_ausencia: 140` não distingue entre
  "linha escura genuína" e "fundo sombra escura". Qualquer pixel abaixo 140
  aciona o residual, promovendo `Valida` -> `Ambigua`.
- O design conservador evita falsos positivos (classificar fundo como linha)
  mas aceita o custo de rejeitar verdadeiras linhas under shadow/baixo-contraste.
- Não foram criados novos thresholds nem implementações de produto.
  Os valores documentados (140, 20, 100, 220) são os já existentes no código base.

### Próximos Passos (pendentes de revisão humana)

1. Decidir se o design conservador é aceitável ou se o threshold/decisão
   de residual deveria ser mais granular (ex: verificar se a área "residual"
   overlapa com a área da linha detectada).
2. Atualizar `tests/geometria_desktop.rs::linha_real_sob_sombra_baixo_contraste_fica_registrada`
   ou aceitar que ele retorna `Ambigua` para linhas genuínas under shadow.
3. Documentar este comportamento nos contratos de visão (FASE-1B-CONTRATO-VISAO-CONTROLE.md
   e FASE-1D-CASOS-E-METRICAS.md) para gerenciar expectativas.

### Arquivos Modificados

- `obr-robot-V2/workspace/docs/raiz/CURRENT_STATUS.md` — adicionada seção de
  análise de contraste e sombra com hallazgos experimentais.
- `obr-robot-V2/workspace/src/tests/distribuicao_contraste.rs` — novo teste
  experimental que caracteriza distribuições de intensidade e evidencia
  sobreposões (módulo de documento, não de produção).
