# Fase 1D — Casos e métricas de seguimento de linha

Referência para quem prepara fixtures e verifica percepção, estados e parada no desktop. Define os casos mínimos e metas provisórias do [item 1D do plano](PLANO-10-FASES.md), conforme o escopo da [reestruturação](REESTRUTURACAO.md). Não descreve resultados medidos nem autoriza uso físico.

Use somente imagens sintéticas ou gravadas, fonte falsa, transporte em memória e rodas simuladas. Obstáculos, resgate, garra e sensores auxiliares ficam fora deste marco. Câmera, serial e robô reais pertencem à fase 10.

## Contratos e condições comuns

O [contrato 1B de visão e controle](FASE-1B-CONTRATO-VISAO-CONTROLE.md) define estrutura, coordenadas, estados, época, ordem e frescor. O [contrato 1A USB](FASE-1A-PROTOCOLO-USB.md) define sessão, autorização, rearme e corte local. Esta referência não altera essas interfaces.

- Use os estados `Valida`, `Ausente`, `Ambigua` e `Invalida` de 1B. Lacuna e canto são cenários, não variantes adicionais da observação.
- Ausência ou ambiguidade nunca significa erro zero. Erro lateral zero com percepção válida tampouco autoriza movimento por si só.
- A retomada exige quadro novo e fresco, saída de percepção `Valida`, perfil válido, sessão operacional e autorizações/rearme aplicáveis conforme 1A. Gere somente comando novo; não reproduza pendências nem reaproveite movimento anterior. Uma observação válida não cancela STOP pendente.
- Todos os valores desta referência são metas provisórias de desktop, não medidas de latência, frenagem ou desempenho físico.

## Matriz de casos

As condições e critérios de cada caso são:

| Caso | Entrada da fixture | Resultado e critério de aprovação |
| --- | --- | --- |
| C1 — Reta centrada | Linha centrada na referência do quadro canônico completo. | Estimar geometria `Valida`; aplicar os critérios da seção Visão. |
| C2 — Reta deslocada | Linha a 40 px à direita ou à esquerda do eixo, com verdade conhecida. | Avaliar somente estimação pela seção Visão, desde a amostra inicial. Não exigir convergência em sequência aberta. |
| C3 — Curva à esquerda | Curva com verdade geométrica conhecida em cada quadro. | Estimar geometria `Valida`; aplicar os critérios da seção Visão. |
| C4 — Curva à direita | Espelho de C3 no quadro canônico. | Estimar geometria `Valida`; aplicar os critérios da seção Visão com sinal espelhado. |
| C5A — Canto com continuação visível | Canto de aproximadamente 90°, com geometria utilizável em `y_ref` e continuação visível. | Testar visão pela seção Visão, sem extrapolar além do segmento visível. |
| C5B — Canto sem continuação | A linha desaparece no canto, sem evidência de continuação. | Seguir C7; não exigir 20 detecções depois da perda. |
| C6 — Lacuna visível | Interrupção curta com bordas visíveis e eventos de entrega controlados. | Testar máquina de estados e janela pela seção Lacuna e ambiguidade; não aplicar a métrica de 20 quadros. |
| C7 — Perda de linha | Quadro estruturalmente válido produz a primeira observação `Ausente`, com saída inicialmente não zero. | Diminuir velocidade ao perder a linha, sem parar. Mantendo controle de direção. Aprovar pelos prazos da seção Tempo de ajuste. |
| C8 — Silêncio da câmera | Interromper entregas após um quadro aceito, partindo de movimento. | Diminuir velocidade ao expirar a observação sem nova entrega. Mantendo controle de direção. Aprovar pelos prazos da seção Tempo de ajuste. |
| C9 — Cruzamento desconhecido | Interseção sem regra aplicável, com saída inicialmente não zero. | Classificar `Ambigua`, não executar manobra e revogar a saída antiga: solicitar STOP e verificar rodas simuladas em zero. Não aplicar a métrica de 20 quadros. |

C6 conserva evidência visual residual; C7 não tem evidência de linha. C9 não permite escolher ramo por suposição.

## Visão

Esta métrica se aplica **somente a C1–C4 e C5A**. Antes da execução, fixe os índices e a janela de exatamente 20 quadros estruturalmente válidos da fixture cuja verdade contenha linha utilizável. Documente dimensões, formato, stride, orientação, cadência, região de interesse (ROI), `y_ref`, limiar de confiança, carimbos e verdade por quadro. Declare a referência canônica completa e a conversão ROI → quadro de acordo com 1B; não escolha a janela com base nas detecções obtidas.

Meça todas as posições horizontais no mesmo `y_ref` do quadro canônico completo, em pixels, com x crescente para a direita. Use a posição detectada quantizada conforme 1B e verdade expressa nessa mesma referência:

- `e_vis = x_detectado − x_verdade`: erro de estimação da visão.
- `d = x_verdade − x_eixo`: deslocamento da linha em relação ao eixo; `x_eixo = floor(W/2)` do quadro canônico completo, não o centro da ROI.

Exemplo C2: `x_verdade = x_eixo + 40 px` e `x_detectado = x_verdade` resultam em `e_vis = 0 px` e `d = +40 px`. A visão acertou a posição mesmo com linha deslocada. Não há transiente excluído da avaliação de percepção. Convergência, oscilação e erro de trajetória em malha fechada pertencem às fases [7C e 8B do plano](PLANO-10-FASES.md), não a C2 em sequência aberta.

A aprovação exige simultaneamente:

- Denominador fixo igual a 20, sem descartar nem repor quadros por resultado ruim.
- Uma observação `Valida` com geometria conforme 1B em cada um dos 20 quadros: nenhuma ausência de observação nem estado `Ausente`, `Ambigua` ou `Invalida`.
- Pelo menos 19/20 resultados com `|e_vis| <= 15 px` e pico de `|e_vis| <= 30 px` nos 20 resultados.

Ausência de observação, estado não válido ou geometria incorreta além desses limites é resultado da visão e reprova o critério correspondente; não torna a fixture inválida. Se a estrutura ou a verdade da fixture estiver errada, ou a montagem do ensaio cortar a sequência fixada, o ensaio é **inválido e não aprovado**. Registre a causa e o responsável pela fixture/montagem, sem atribuir esse defeito ao detector.

Para C6–C9 e C5B valem apenas os respectivos critérios de estado/tempo, não esta métrica de 20 quadros.

## Lacuna e ambiguidade

Em C6, a origem da janela é a entrega ao controle da primeira observação da lacuna. A janela é fechada em `[0,100] ms` desde essa entrega; aos 100 ms ainda está aberta, aos 101 ms expirou. Use relógio lógico controlável e exercite esses limites, não uma contagem de quadros.

Dentro da janela, só permita avanço reduzido se houver geometria **nova e válida**, quadro fresco e todos os demais bloqueios e autorizações de retomada satisfeitos. Recalcule sempre o comando. Bordas visíveis não autorizam usar geometria antiga nem inventar continuação.

Sem geometria válida, revogue o comando anterior e solicite STOP/zero. Ao expirar a janela sem recuperação elegível, mantenha o bloqueio e solicite parada. Recuperação tardia é aquisição nova **após parada**, com todas as autorizações e comando novo, nunca continuação da janela. Uma parada solicitada dentro da janela também não é cancelada pela recuperação.

Em C9, inicie em movimento para demonstrar a revogação: `Ambigua` deve impedir qualquer manobra, solicitar STOP e levar as rodas simuladas a zero. Começar já parado não demonstra esse critério. Não há regra de cruzamento definida neste marco.

## Tempo de ajuste

Esta seção é a única fonte normativa dos prazos C7/C8 nesta referência. Use um **relógio lógico comum** para `t0` e `t_start`, distinto da medição real de ciclo. `t_start` é o instante do comando de diminuição de velocidade emitido pelo Pi ao transporte falso; não é somente a solicitação interna do controle.

Os intervalos seguintes são fechados e se aplicam aos casos nominais com link simulado operacional, nos quais `t_start` marca o início da diminuição. Configure e registre o modelo de resposta das rodas e a entrega simulada para observar essa consequência, sem confundir ACK ou velocidade mínima com parada completa.

| Caso | Origem `t0` | Emissão pelo Pi | Velocidade mínima atingida |
| --- | --- | --- | --- |
| C7 | Entrega ao controle da primeira observação `Ausente` em quadro estruturalmente válido, com saída inicialmente não zero. | `t_start ∈ [t0, t0+50 ms]` | `t_min ∈ [t_start, t0+500 ms]` |
| C8 | Captura do último quadro aceito antes do silêncio. | `t_start ∈ [t0+200 ms, t0+250 ms]` | `t_min ∈ [t_start, t0+300 ms]` |

Em C8, o quadro só é fresco em `0 <= idade < 200 ms`: aos 199 ms está fresco, aos 200 ms expira e aos 201 ms está expirado. O vencimento diminui velocidade mesmo sem novas entregas, conforme 1B. O intervalo até a emissão não estende o frescor; não existe segunda janela.

Os exemplos são contas documentais, com tempos em ms relativos a `t0`; “passa” significa somente que o par satisfaz os intervalos nominais:

| Caso | `t_start−t0` | `t_min−t0` | Status exato e conta |
| --- | --- | --- | --- |
| C7 | 50 | 500 | Passa: `0 <= 50 <= 50` e `50 <= 500 <= 500`. |
| C7 | 51 | 500 | Falha: `51 > 50`, emissão 1 ms atrasada. |
| C7 | 50 | 501 | Falha: `501 > 500`, velocidade mínima 1 ms atrasada. |
| C8 | 250 | 300 | Passa: `200 <= 250 <= 250` e `250 <= 300 <= 300`. |
| C8 | 251 | 300 | Falha: `251 > 250`, emissão 1 ms atrasada. |
| C8 | 250 | 301 | Falha: `301 > 300`, velocidade mínima 1 ms atrasada. |

Falhas de comunicação seguem os eventos e prazos explicitamente definidos na [seção 3 de 1A](FASE-1A-PROTOCOLO-USB.md#3-relógios-e-parada): lease desde o último MOVE aceito e sessão desde CONFIRM aceito, renovada somente por HEARTBEAT atual aceito. Registre também os eventos locais do Pi previstos ali. Não acrescente um watchdog serial genérico. O corte local pode ocorrer sem emissão de comando de diminuição pelo Pi; não imponha `t_start <= t_min` a esse corte. Os limites C7/C8 não substituem os prazos independentes de 1A nem prometem parada física.

## Tempo de ciclo

Meça com **relógio monotônico real** o intervalo entre início do processamento de cada quadro e emissão/entrega do comando ao transporte falso, incluindo percepção e controle. Não use o avanço do relógio lógico de falhas para medir duração computacional.

Fixe antes da execução uma sequência de 200 quadros sintéticos válidos e as condições do desktop: CPU, sistema, versão do programa/toolchain, perfil de build, configuração de visão/controle, dimensões/ROI e cadência. Use transporte em memória, sem câmera ou serial reais. Declare carga concorrente e qualquer aquecimento; não exclua amostras depois de conhecer os tempos.

Registre os 200 pares de instantes de início/fim, suas durações, o máximo e a quantidade de violações. Aprove somente com as 200 amostras completas e **cada ciclo <= 50 ms**. Exemplo de fronteira: 50 ms atende ao teto; 51 ms o viola, mesmo que os outros 199 ciclos atendam. São critérios propostos, não medições realizadas.

## Registro e próximos passos

Para cada ensaio, registre caso/ramo, identificação e índices da fixture, configuração, relógio usado, eventos de captura/entrega, estados de percepção e autorização, comandos novos, solicitações/emissões de parada e saídas simuladas. Guarde os valores individuais e a razão de aprovação, reprovação ou invalidade; não registre somente médias.

Transforme estes critérios em fixtures e verificações nas fases 2B/2C, 4B, 7D e 8A–8D do [plano](PLANO-10-FASES.md). Compatibilize os contratos na integração sem trocar os eventos de referência. Conversão de pixels em distância, parâmetros físicos e confirmação em bancada/pista continuam dependentes de calibração e da fase 10. Esta especificação e seus exemplos não comprovam implementação, testes executados ou prontidão física; mudanças de segurança exigem revisão humana.
