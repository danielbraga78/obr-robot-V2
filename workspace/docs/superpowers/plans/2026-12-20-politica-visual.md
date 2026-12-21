# Política visual permissiva com residual — plano de implementação

> **Para agentes executores:** REQUIRED SUB-SKILL: use `superpowers:subagent-driven-development` ou `superpowers:executing-plans` para executar o plano tarefa por tarefa. As caixas indicam trabalho futuro; nenhuma delas foi executada por este documento.

**Objetivo:** avaliar e, somente após um critério discriminativo ser aprovado, reconhecer uma linha consistente em pista bem iluminada apesar de `evidencia_residual`, preservando os demais gates geométricos e de ambiguidade.

**Arquitetura:** mantenha a decisão visual em `src/vision/`, separando a evidência residual da decisão de que uma hipótese de linha é consistente. Compare dados Gray8 brutos, máscara e geometria com positivos, negativos e perturbações previamente fixados. Não altere a interface pública para transportar mais evidência sem uma revisão do desenho; interrompa o plano se nenhum critério satisfizer os casos negativos e positivos definidos.

**Stack:** Rust 2024, Cargo offline e lockfile existente; testes somente com imagens/fixtures, mocks e diretórios temporários. Não introduzir dependências ou ferramentas que exijam rede sem revisão explícita.

**Desenho:** [Política visual permissiva com evidência residual](../specs/2026-12-20-politica-visual-design.md). A política permissiva foi aprovada pelo usuário para avaliação. Nenhum algoritmo ou limiar recebeu aprovação por esse fato.

## Restrições globais

- Mantenha este plano como trabalho futuro; esta tarefa grava somente os dois documentos de política e não autoriza código, hardware, commit ou alteração de estado.
- Preserve os arquivos existentes e confirme o alvo Git antes de escrever. Faça backup preservando permissões antes de mudar arquivos críticos existentes.
- Não use rede, câmera, serial real, motores, robô real, sudo, AVR global ou dados de produção.
- Execute testes somente com as 31 imagens documentadas em `imagens/README.md`, fixtures derivadas com proveniência registrada, mocks e diretórios temporários.
- Não consulte `x_verdade` em runtime nem use verdade para escolher candidatos ou ajustar o detector durante a avaliação final.
- Não remova o veto residual como mudança isolada. A sombra original de 9 px deve permanecer não `Valida` se um critério seguro a separar; o falso positivo com raster idêntico é uma limitação explicitamente aceita.
- Não adote `0,73` nem outro limiar dos experimentos exploratórios. Fixe o domínio, os parâmetros e a janela de avaliação antes de observar os resultados finais.
- Preserve os critérios existentes de geometria, confiança, ambiguidade, validação numérica e contrato 1B. Falha de percepção não pode virar sucesso por exclusão de quadro.
- Mudanças em `src/vision/` exigem revisão humana do diff crítico antes da integração. Revisão automatizada e testes não a substituem.

## Foco de revisão

1. **Sombra estreita com geometria plausível:** a sombra original de 9 px suporta 90/100 linhas e confiança calculada 0,9, acima do limiar 0,5. Teste que ela não se torne `Valida` ao aceitar a linha verdadeira.
2. **Raster causalmente ambíguo:** uma sombra que gera exatamente os mesmos pixels que a linha tem a mesma máscara e saída; fixe esse limite e não anuncie distinção universal.
3. **Variação de iluminação:** uma regra fotométrica pode mudar com exposição ou transformação de intensidade; teste ganhos, offsets e perturbações declarados antes de fixar parâmetros.
4. **Geometrias difíceis e ambiguidades:** ramos, cruzamentos, ROI escura, suporte ausente e outras situações do README não podem virar linhas únicas por uma regra que favorece continuidade ou centro.
5. **Imagem sem fixture reproduzível:** a raiz contém PNGs fora do repositório V2 e `Cargo.toml` não declara dependências. Registre qualquer bloqueio de leitura/conversão; não presuma que os PNGs já são cobertos pelos testes sintéticos.

---

## Mapa de arquivos da execução futura

| Caminho | Responsabilidade prevista | Limite |
| --- | --- | --- |
| `imagens/README.md` e `imagens/*.png` (raiz irmã de V2) | Fonte de requisitos e imagens para o inventário de cenários | Não editar nem mover as fontes; o diretório de imagens não é o repositório Git da V2. |
| `tests/fixtures/vision_2b.rs` e `tests/support/cenarios.rs` | Gerar/encaminhar positivos, sombras negativas, negativos equivalentes e perturbações determinísticas | Verdade permanece no teste/oráculo, nunca no caminho de produção. |
| `tests/geometria_desktop.rs` | Testes de aceitação da geometria e dos estados | Preservar os casos atuais de ambiguidade e invalidez; não enfraquecer asserções existentes para obter verde. |
| `tests/segmentacao_desktop.rs` | Contratos de máscara e de evidência residual | Preservar a observabilidade do residual; não apagá-lo para ocultar o problema. |
| `src/vision/segmentacao.rs` | Produção da máscara e do residual, se o critério aprovado exigir alteração | Não acrescentar campos/API antes de demonstrar a necessidade e revisar a interface. |
| `src/vision/geometria.rs` | Decisão de hipótese e preservação dos gates geométricos | Só aceitar mudança mínima após o gate experimental e revisão humana. |
| `docs/SEGUIMENTO-DESKTOP-VALIDACAO.md` e `CURRENT_STATUS.md` | Registrar resultado futuro, somente depois da execução autorizada | Fora desta tarefa documental; não editar nesta rodada. |

Se a leitura direta dos PNGs não estiver disponível por ferramenta instalada e offline, pare antes de adicionar dependência ou copiar/converter ativos. Apresente a lacuna e peça decisão. Não declare que a matriz do README foi testada somente porque os testes sintéticos passaram.

## Tarefa 1: fixar domínio, fontes e matriz de teste

**Arquivos:** leitura de `imagens/README.md`, `imagens/*.png`, `docs/FASE-1D-CASOS-E-METRICAS.md`, `src/vision/` e testes existentes. Nenhum arquivo de produção é alterado nesta tarefa.

- [ ] **Passo 1: inventariar as fontes.** Relacione as 25 geometrias, os seis exemplos de marcadores verdes e as condições físicas adicionais do README aos arquivos PNG existentes. Registre, por imagem, dimensões, formato/canais, orientação, conteúdo visual relevante, existência de fixture correspondente e estado esperado segundo README/1B/1D.
- [ ] **Passo 2: verificar acesso offline aos pixels.** Confira ferramentas e dependências já disponíveis, sem rede ou instalação. Se não houver conversão reproduzível que os testes possam usar, pare e relate o bloqueio; não fabrique um teste de imagem com pixels sintéticos e o chame de teste dos PNGs.
- [ ] **Passo 3: separar requisitos de linha e de marcador.** Inclua os seis PNGs de marcador no inventário/regressão visual aplicável, mas não implemente nem alegue detecção/associação de marcador verde neste trabalho de linha. Marque explicitamente o que exige outro módulo ou dados coloridos que o fluxo Gray8 não preserva.
- [ ] **Passo 4: declarar o domínio desktop.** Antes de medir saídas, documente quais condições dos PNGs representam a pista bem iluminada e quais transformações determinísticas cobrem exposição, ganho/offset, contraste, ruído, largura/extensão de sombra e ROI. Escolha parâmetros e sementes antes da janela final; não infira “bem iluminada” de um limiar escolhido para fazer o detector passar.

**Gate da tarefa:** não iniciar ajuste nem implementação enquanto o inventário não distinguir cenários cobertos, fixtures sintéticas e lacunas de acesso aos PNGs.

## Tarefa 2: escrever os testes focados antes da implementação

**Arquivos:**
- Modificar: `tests/geometria_desktop.rs`
- Modificar, se necessário: `tests/support/cenarios.rs`
- Modificar, se necessário: `tests/fixtures/vision_2b.rs`
- Preservar: `tests/segmentacao_desktop.rs`

**Interfaces:** use `preparar`, `segmentar`, `Mascara` e `estimar` existentes. Se os testes exigirem intensidades que a interface descarta, registre a necessidade; não altere assinaturas nesta tarefa.

- [ ] **Passo 1: caracterizar os atuais testes críticos sem relaxá-los.** Execute `linha_real_sob_sombra_baixo_contraste_fica_registrada`, `fundo_sombreado_nunca_valida`, `medir_resultados_das_receitas_genuinas_2b`, `sombra_9px_produz_faixa_candidata_sem_aprovar_gate` e os casos de geometria ramificada. Registre cada resultado; o baseline de status é 173/174, com a falha visual já conhecida, não uma suíte verde.
- [ ] **Passo 2: manter o teste positivo como critério RED.** O caso da linha real sob sombra deve exigir `Valida`, geometria válida em `y_ref` e comparação com a verdade somente no teste. Confirme que falha antes de implementar o critério.
- [ ] **Passo 3: fixar o negativo original.** Para `fundo_sombreado(9)`, exija que o classificador não produza `Valida`, se o critério candidato alegar separação. Preserve também as faixas de 40 e 160 px e os testes de evidência residual.
- [ ] **Passo 4: fixar o negativo equivalente.** Crie uma cena sem linha cuja causa declarada seja sombra, mas cujo raster Gray8 seja byte a byte igual ao positivo. Verifique a igualdade dos pixels, da máscara e do residual. Pela política aprovada, sua saída pode acompanhar a do positivo; documente-a como falso positivo aceito, não como detecção de linha verdadeira.
- [ ] **Passo 5: preservar os critérios de geometria.** Mantenha os testes para trilhas únicas, larguras, suporte, confiança, `y_ref`, bifurcações, cruzamentos, ROI toda escura e dados/configuração inválidos. Resultados ambíguos existentes não podem se tornar `Valida` por alteração não relacionada.

**Verificação RED:** execute o teste focado de linha antes de produção e confirme falha por `Ambigua`, não por erro de compilação ou fixture inválida. Execute os negativos atuais e guarde o resultado de referência.

## Tarefa 3: avaliar hipóteses discriminativas sem tocar na produção

**Arquivos:** testes e fixtures das Tarefas 1–2; diagnósticos e artefatos temporários somente em `/tmp/opencode/obr-politica-visual/`.

- [ ] **Passo 1: comparar sinal bruto, máscara e decisão atual.** Para cada vetor, registre intensidades do intervalo e dos dois flancos, residual, pixels candidatos por linha, continuidade dentro e fora da faixa geométrica, saída e geometria. Diferencie o que o segmentador observa do que `estimar` recebe.
- [ ] **Passo 2: comparar estratégias, sem escolher o resultado depois de ver a janela final.** Avalie pelo menos: veto residual atual; ignorar residual apenas como contrafactual de risco; critério geométrico/contextual na máscara; e critério fotométrico que use dados brutos, se sua interface puder ser projetada sem ocultar informação. Inclua a hipótese exploratória de razão candidato/flancos apenas como comparação: `0,73` não é limiar aprovado, pois o diagnóstico anterior aceitou sombra interna e falhou após offset `+10`.
- [ ] **Passo 3: medir positivos e negativos juntos.** Use os positivos de baixo contraste com e sem sombra, as receitas relevantes do catálogo, a sombra original de 9 px e as faixas de 40/160 px. Acrescente negativos de faixa estreita dentro de sombra ampla, variações de intensidade e a imagem equivalente. Não reporte somente média ou confiança; registre cada caso e cada falso positivo/negativo.
- [ ] **Passo 4: testar perturbações fixadas.** Aplique as transformações definidas na Tarefa 1 aos positivos e negativos, sem consultar saídas para escolher magnitude, sementes, ROI ou amostras. Verifique clipping, mudanças de máscara, mudanças de confiança e inversões de classificação.
- [ ] **Passo 5: avaliar a matriz do README e as métricas 1D.** Compare cada imagem/fixture com o comportamento descrito. Para C1–C4 e C5A, aplique a janela fixa de 20 quadros e os limites 20/20 `Valida`, pelo menos 19/20 com `|e_vis| <= 15 px` e pico `<= 30 px`, conforme 1D. Para C5B e C6–C9, aplique seus estados próprios; não exija `Valida` onde a referência pede perda ou ambiguidade. Não afirme cobertura de um PNG sem executar a leitura reproduzível dele.
- [ ] **Passo 6: emitir uma tabela de trade-offs.** Para cada hipótese, registre positivos aceitos, negativos incorretamente aceitos, positivos perdidos, sensibilidade às perturbações e dados que a regra usa. Identifique separadamente os casos que são idênticos no raster e portanto indistinguíveis.

**Gate de critério:** o usuário ou revisor deve aprovar, a partir da tabela, o critério e o domínio antes de qualquer escrita em `src/vision/`. Se nenhum critério preservar positivos e negativos exigidos, pare e entregue a evidência e as alternativas; não remova o veto, não escolha um limiar arbitrário e não alegue sucesso.

## Tarefa 4: implementar somente o critério aprovado

**Arquivos:**
- Modificar, conforme a decisão: `src/vision/geometria.rs` e/ou `src/vision/segmentacao.rs`
- Modificar: `tests/geometria_desktop.rs`, `tests/segmentacao_desktop.rs` e helpers de fixture estritamente necessários
- Se o critério exigir mudar a interface ou transportar Gray8 além da máscara: pare, atualize desenho e plano, e obtenha aprovação/revisão da nova interface antes de codificar.

**Interfaces:** preserve `estimar(&Mascara, &ConfigGeometria) -> Payload` e tipos existentes se o critério aprovado puder ser expresso com a informação atual. Não invente assinatura ou métrica que a Tarefa 3 não tenha validado. Não use `x_verdade` na biblioteca.

- [ ] **Passo 1: confirmar um backup seguro antes da primeira escrita crítica.** Salve os arquivos existentes que serão modificados, preservando permissões, em local autorizado; confirme o caminho e a restauração antes de editar.
- [ ] **Passo 2: manter os testes da Tarefa 2 em RED.** Execute o teste positivo e os negativos focados imediatamente antes da mudança de produção.
- [ ] **Passo 3: implementar a menor alteração.** Permita residual junto de uma hipótese única apenas sob o critério aprovado. Mantenha geometria, confiança, validação de domínio, `Ambigua` e `Invalida` como gates independentes. Não transforme `evidencia_residual` em `false` para contornar o veto.
- [ ] **Passo 4: verificar o ciclo GREEN.** Execute o positivo, a sombra original de 9 px, o negativo equivalente e os testes de geometrias ambíguas. Se o original de 9 px virar `Valida`, reverta a hipótese experimental e retorne ao gate; não aceite esse resultado como custo implícito.
- [ ] **Passo 5: executar perturbações e matriz congeladas.** Reexecute o conjunto da Tarefa 3 sem alterar o domínio ou limiares depois dos resultados. Registre as saídas individuais e o resultado dos critérios 1D.

## Tarefa 5: executar regressão completa e verificar o diff

**Arquivos:** somente o escopo previamente aprovado nas tarefas; nenhum arquivo de firmware/hardware.

- [ ] **Passo 1: rodar formatação.** `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-politica-visual cargo fmt --check`. Esperado: exit 0.
- [ ] **Passo 2: rodar Clippy.** `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-politica-visual cargo clippy --offline --locked --all-targets --all-features -- -D warnings`. Esperado: exit 0, sem warnings.
- [ ] **Passo 3: rodar toda a suíte.** `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-politica-visual cargo test --offline --locked --no-fail-fast`. Esperado: todos os testes e doctests aprovados; não omitir falha preexistente nem contar doctests duas vezes.
- [ ] **Passo 4: rodar build.** `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-politica-visual cargo build --offline --locked`. Esperado: exit 0.
- [ ] **Passo 5: auditar mudanças.** Confira `git status`, `git diff --check`, diffs rastreados e não rastreados. Confirme que somente os arquivos autorizados mudaram, os PNGs-fonte e imagens do usuário não foram alterados e não houve commit.

## Tarefa 6: revisão humana e decisão de conclusão

**Arquivos:** diff completo aprovado, testes, matriz e tabela de trade-offs. A revisão não é substituída por este plano ou por testes automatizados.

- [ ] **Passo 1: solicitar revisão humana do diff crítico.** O revisor examina em particular `src/vision/`, a relação entre residual e `Valida`, todos os negativos, os parâmetros, a classificação da imagem equivalente e qualquer mudança de interface.
- [ ] **Passo 2: solicitar revisão da evidência de domínio.** Confirmar que “bem iluminada” tem faixa operacional documentada, a matriz deriva de `imagens/README.md`, os denominadores/janelas foram fixados antes da execução e nenhum quadro ruim foi descartado.
- [ ] **Passo 3: fechar somente com evidência.** Registrar resultados por imagem, falhas, falsos positivos aceitos, limites, comandos executados e decisão humana em `docs/SEGUIMENTO-DESKTOP-VALIDACAO.md` e `CURRENT_STATUS.md`, quando uma tarefa futura autorizar essas edições. Não declarar runtime, hardware, performance física ou revisão concluída sem essa evidência.

## Condições de parada

Pare antes de escrever código se o acesso às imagens não for reproduzível, se o domínio de iluminação não puder ser definido, se os positivos e negativos não puderem ser avaliados sem vazamento da verdade, se uma nova interface for necessária sem aprovação ou se nenhuma hipótese mantiver os gates geométricos. A saída esperada nesses casos é uma tabela de evidências e a pergunta de decisão, não uma correção especulativa.

Este plano não foi executado. Ele não declara que o detector reconhece a linha real, rejeita a sombra original de 9 px, cumpre a matriz do README ou passou regressão.