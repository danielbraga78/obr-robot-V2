# Política visual permissiva com evidência residual — desenho

**Status:** o usuário aprovou a direção de avaliação: em pista bem iluminada, uma linha geometricamente consistente pode ser reconhecida mesmo quando há evidência residual. Esta aprovação define uma política a avaliar; não demonstra implementação, limiar validado, cobertura da matriz, desempenho físico ou revisão humana de código.

**Leitores:** responsáveis por percepção, testes desktop e revisão humana. Este documento define o comportamento esperado e os limites para planejar uma mudança futura em visão.

## Intenção

Permitir `Valida` para uma linha escura consistente sob a condição de pista bem iluminada, ainda que `evidencia_residual` esteja presente, sem descartar os critérios geométricos e de ambiguidade restantes. Tentar rejeitar a faixa sombreada original de 9 px sem linha, desde que os ensaios encontrem um critério que também preserve os positivos definidos. Registrar como limitação aceita que uma sombra com a mesma imagem observável de uma linha pode produzir o mesmo resultado.

A meta é corrigir o bloqueio visual evidenciado em desktop. Não é uma alegação de detecção universal de sombras nem autorização para operar o robô real.

## Decisões aprovadas e limites

1. **Residual não é veto automático para uma linha consistente.** A presença de residual deve continuar observável; a futura política pode permitir `Valida` quando uma hipótese única de linha atender aos critérios aprovados de geometria e consistência.
2. **Preservar os demais gates.** Não relaxar largura elegível, suporte em `y_ref`, continuidade/deslocamento, unicidade de hipótese, confiança configurada, validação numérica, domínios ou classificação de geometrias ambíguas. Ramos, cruzamentos sem regra, dados/configuração inválidos e evidência insuficiente não viram linha válida por conveniência.
3. **Tentar rejeitar o negativo original de 9 px.** `fundo_sombreado(9)` continua sendo um negativo importante: não deve produzir `Valida` se houver critério que preserve os positivos do domínio definido. Se isso não puder ser alcançado com evidência demonstrável, parar e apresentar o trade-off; não escolher um limiar depois de ver os resultados nem enfraquecer silenciosamente essa proteção.
4. **Aceitar um falso positivo observacionalmente idêntico como limite explícito.** Quando o raster relevante for idêntico ao de uma linha aprovada, uma política determinística de quadro único pode produzir a mesma classificação. O projeto aceita esse falso positivo específico como limite conhecido; não se deve declarar que sombras equivalentes foram distinguidas.
5. **`x_verdade` é somente oráculo de avaliação.** A verdade independente pode calcular erro e classificar resultados nos testes offline. Não pode selecionar candidatos, alterar parâmetros em runtime, determinar o estado de produção ou fornecer uma resposta ao detector.
6. **Sem limiar aprovado.** Nenhum valor de razão de intensidade, contraste, suporte ou confiança novo é fixado por este desenho. Valores usados em ensaios exploratórios são evidência de sensibilidade, não parâmetros de produção.

## Evidência disponível

O estado verificado registra a falha `tests/geometria_desktop.rs::linha_real_sob_sombra_baixo_contraste_fica_registrada`, que recebe `Ambigua`, e um baseline de 173/174 testes executados. O teste específico foi reproduzido em diagnóstico desktop anterior; os documentos de estado continuam sendo a fonte do baseline completo. Consulte o [estado atual](../../../CURRENT_STATUS.md) e o [relatório de validação desktop](../../SEGUIMENTO-DESKTOP-VALIDACAO.md).

O diagnóstico temporário documentado no histórico da tarefa observou:

| Vetor sintético | Máscara | Suporte na faixa geométrica | Medição exploratória em `y_ref` |
| --- | ---: | ---: | --- |
| Linha real sombreada | 2.520 pixels | 100/100 linhas; confiança calculada 1,0 | run de 9 px, média 75; flancos 105 |
| Sombra original de 9 px, sem linha | 1.620 pixels | 90/100 linhas; confiança calculada 0,9 | run de 9 px, média 105; flancos 140 |
| Sombra interna mais escura, sem linha | 1.710 pixels | 100/100 linhas; confiança calculada 1,0 | run de 9 px, média 75; flancos 105 |

As confianças acima são os resultados da fórmula atual de suporte, não probabilidades calibradas. Uma hipótese temporária de razão candidato/flancos `<= 0,73` separou os dois primeiros vetores, mas também aceitou o negativo de sombra interna e rejeitou o positivo após uma elevação uniforme de 10 níveis (`0,7391`). Portanto, esse número não está aprovado e não pode ser copiado para produção.

Também foi construído um negativo causal alternativo — sombra estreita sobre uma região sombreada — cujo raster Gray8 ficou byte a byte igual ao positivo. A máscara completa e `evidencia_residual` também ficaram iguais. Com o veto atual, ambos são `Ambigua`; num contrafactual que apenas desliga o veto, ambos são `Valida`, com centro 320 e confiança 1,0. Esse experimento demonstra equivalência da observação, não valida uma política de detecção.

A implementação atual torna a limitação observável: [`segmentacao.rs`](../../../src/vision/segmentacao.rs) produz uma máscara binária e uma flag residual; a flag inclui qualquer pixel abaixo de `fundo_min_ausencia`. [`geometria.rs`](../../../src/vision/geometria.rs) analisa a faixa configurada e, no fim, transforma `Valida` em `Ambigua` quando a flag é verdadeira. As medições e resultados citados são evidência sintética desktop, não calibração de câmera ou pista.

## Alternativas consideradas

| Abordagem | Vantagem | Risco ou limite | Decisão |
| --- | --- | --- | --- |
| Ignorar ou remover o veto residual para toda linha geométrica | Mudança pequena e faria o teste positivo passar no contrafactual | A sombra original de 9 px também vira `Valida` com confiança 0,9, acima do limiar 0,5 | Rejeitada como correção isolada |
| Avaliar evidência residual junto de consistência geométrica e fotométrica em um domínio explícito | Pode aceitar o positivo e rejeitar negativos distinguíveis sem apagar o residual | Nenhum critério foi validado; requer negativos adversariais, perturbações e parâmetros fixados antes da janela final | Direção aprovada para investigação desktop |
| Usar temporalidade, outra vista ou evidência independente para distinguir sombras | Pode acrescentar informação ausente em um quadro Gray8 | Amplia o escopo e não deve ser simulada como se já existisse | Alternativa futura se a separação de quadro único falhar |

O desenho escolhe a segunda abordagem como hipótese de trabalho, não como algoritmo definido. A avaliação pode concluir que algum subconjunto da classe de sombras não é separável no domínio disponível. Nesse caso, documente o limite e submeta o trade-off à revisão; não alegue separação universal.

## Domínio e comportamento esperados

“Pista bem iluminada” ainda precisa de uma definição operacional para o desktop. Antes de fixar parâmetros, o plano deve especificar as imagens/fontes, transformações permitidas, faixa de intensidade e perturbações usadas. Não inferir uma faixa física de iluminação a partir de valores sintéticos Gray8.

No domínio declarado:

- Uma linha única e consistente pode gerar `Valida` com `evidencia_residual=true`, sem mudar coordenadas, quantização, confiança calculada ou ângulo fora do que os contratos existentes permitem.
- Evidência residual não representada por uma hipótese consistente continua impedindo `Ausente` indevido; o significado e os casos de `Ambigua` precisam ser testados explicitamente.
- O negativo `fundo_sombreado(9)` deve permanecer não válido se o critério aprovado conseguir separá-lo do positivo. As faixas de 40 e 160 px também continuam como controles negativos.
- O negativo construído com raster idêntico pode acompanhar a classificação do positivo; registre-o como falso positivo conhecido, não como distinção bem-sucedida.
- Duas linhas, ramos, cruzamentos sem regra, ROI toda escura, falta de suporte, configuração inválida, valores fora do domínio e demais ambiguidades mantêm seus estados e salvaguardas.
- Uma mudança de critério não pode melhorar a taxa de positivos por reclassificar falha de montagem/fixture como sucesso, remover quadros difíceis ou consultar a verdade em produção.

## Relação com imagens, contratos e métricas

Use [`imagens/README.md`](../../../../imagens/README.md) como referência de comportamento: 25 geometrias/condições de pista, seis exemplos de marcadores verdes e condições físicas adicionais, incluindo sombras, linha desgastada, mudança de superfície e reflexos. A política visual não implementa uma nova regra de marcadores nem substitui o manual da temporada. Cada cenário aplicável deve ser mapeado para uma imagem/fixture e para o estado esperado; ausência de fixture ou de decodificação deve aparecer como lacuna, não como cobertura presumida.

Respeite os estados e domínios de [1B](../../FASE-1B-CONTRATO-VISAO-CONTROLE.md). Para C1–C4 e C5A, preserve as metas provisórias de visão de [1D](../../FASE-1D-CASOS-E-METRICAS.md): janela de 20 quadros fixada antes da execução, `Valida` nos 20, ao menos 19 erros `|e_vis| <= 15 px` e pico `<= 30 px`. Elas não foram demonstradas pelo baseline atual e não são substituídas pelas 20 receitas do teste de caracterização. C5B e C6–C9 seguem seus critérios próprios; não force `Valida` onde o README ou 1D exigem perda, ambiguidade ou decisão específica.

## Fora de escopo e segurança

Este desenho não altera código, parâmetros, interfaces, `CURRENT_STATUS.md`, comportamento de controle, firmware, protocolo, marcadores verdes ou integração ao runtime. Não autoriza câmera, serial, motores, robô real, rede, gravação em disco crítico ou commit. Testes futuros usam apenas imagens/fixtures, mocks e diretórios temporários. Mudanças em `src/vision/` exigem revisão humana do diff crítico antes de integração; aprovação desta política não equivale a essa revisão.

## Critério para seguir ao plano

O plano deve manter separados: (a) o objetivo aprovado de reconhecer a linha real apesar do residual; (b) a preferência de rejeitar a sombra original de 9 px, se possível; e (c) o falso positivo explicitamente aceito para raster equivalente. Deve avaliar critérios e trade-offs antes de implementar, fixar os casos e parâmetros antes da janela final, executar regressão completa e obter revisão humana. Sem evidência suficiente, o resultado é uma limitação relatada e uma decisão pendente — não uma alegação de êxito visual.