# Seguimento desktop — desenho proposto (NÃO aprovado)

Este desenho orienta quem planeja a restauração seletiva e o desenvolvimento de percepção e controle no desktop. Use-o para revisar as interfaces e os testes de 3B–4D, com comunicação simulada e sem hardware.

**Status:** proposta para revisão, não implementação existente nem autorização para implementar, executar comandos, fazer commits ou operar dispositivos. Os algoritmos e parâmetros identificados como propostas dependem de aprovação e testes. Este texto não declara 1A implementada nem demonstra segurança física.

## 1. Contexto e decisão de reaproveitamento

Segundo o [estado da raiz](../../../../CURRENT_STATUS.md), o código Rust ativo após o arquivamento contém apenas `src/main.rs`, mínimo. **`main.rs` é um arquivo, não uma afirmação sobre a branch ativa.** Não há evidência aqui para declarar outras branches arquivadas.

A decisão do usuário é **copiar/restaurar seletivamente arquivos do snapshot**, preservando o original, e não reconstruir o trabalho a partir de descrições nem copiar indiscriminadamente o ambiente. O [snapshot histórico](../../../archive/2026-12-19-pre-reinicio/README.md) registra biblioteca/visão, testes, fixtures e contexto. Não há fundamento para afirmar que sua cópia completa traria firmware ou hardware.

3A (preparação de imagem) e 2C (dublês) permanecem **parciais**. Os 186 testes registrados no estado são evidência histórica do snapshot, não testes deste desenho nem prova de runtime, retomada, handshake completo ou hardware. 3A contempla preparação GRAY8, orientação e ROI; não comprova normalização de intensidade ou detector.

Antes de qualquer restauração, a fase de planejamento deve:

1. Identificar os arquivos exatos de origem e destino, suas dependências e eventuais conflitos com trabalho ativo.
2. Delimitar o subconjunto de 3A/2C e fixtures a copiar, incluindo registros de módulos e manifestos estritamente necessários; não supor que arquivos isolados compilam.
3. Registrar o que permanece incompleto e os testes de caracterização/regressão exigidos para o subconjunto restaurado.
4. Prever a conferência de conteúdo e permissões das cópias e a preservação integral do snapshot, sem alterar seus originais.

Esta proposta não fixa essa lista antecipadamente nem efetua restauração. A aprovação do desenho não substitui autorização de escrita ou revisão humana dos futuros diffs críticos.

## 2. Interfaces e limites comuns

O [contrato 1B](../../FASE-1B-CONTRATO-VISAO-CONTROLE.md) é a referência para quadro, envelope, geometria, estados e ordem temporal. O [contrato 1D](../../FASE-1D-CASOS-E-METRICAS.md) define casos e métricas. O [plano de dez fases](../../PLANO-10-FASES.md) delimita as entregas.

O fluxo proposto é fonte falsa → preparação 3A → máscara 3B → observação 3C → pipeline 3D → controle 4A–4D → coletor/transporte em memória. Relógio lógico controlável, entregas FIFO e eventos de falha tornam o ensaio determinístico. Não há câmera, serial real, drivers de motores ou modelo de rodas neste recorte.

Respeite estas invariantes:

- Aceitar somente GRAY8, um canal, dimensões positivas, `stride >= largura` e comprimento exatamente `altura × stride`. Ignorar padding como imagem; verificar aritmética, conversões e índices.
- Aplicar orientação antes da ROI canônica semiaberta. Validar ROI e `y_ref`; converter coordenadas locais para o quadro inteiro.
- Preservar `epoca_fonte` e `timestamp_captura_us` inalterados de quadro a controle. A fonte estabelece um domínio monotônico comparável; processamento/entrega não substitui captura.
- Configurar explicitamente ROI, `y_ref`, limiar de confiança e `IDADE_MAXIMA`, além dos parâmetros do algoritmo/controle. Configuração obrigatória ausente ou inválida bloqueia movimento, limpa a ativa e solicita STOP/zero lógico; não usar defaults silenciosos.
- Separar falha de envelope, descartada conforme 1B, de payload `Invalida` em envelope temporalmente aceito, que revoga a observação ativa.

## 3. Percepção: 3B–3D

As escolhas de segmentação e extração desta seção são propostas implementáveis para iniciar os ensaios, não regras impostas por 1B nem promessa de cobertura universal.

### 3B. Segmentar linha escura sobre fundo claro

As [fixtures 2B](../../../archive/2026-12-19-pre-reinicio/tests/fixtures/vision_2b.rs) usam linha `20` e fundo `220` no modo normal; baixo contraste usa `100` e `140`. No gerador existente, `BaixoContraste` e `Sombra` são variantes alternativas de `Luz`, não efeitos combinados: `Sombra` parte de `20/220` e aplica divisão inteira `(3 × pixel)/4` na região `x=[240,400)`, `y=[260,440)`, produzindo `15/165`. A fixture sem linha usa fundo `220` e padding `0xA5` separado dos pixels. Esses valores descrevem o gerador consultado, não uma calibração de pista real. Não sustentam interpretar quadro todo escuro como pista vazia nem procurar linha clara.

Limiarização global (`intensidade <= T`) permanece uma alternativa de referência com domínio limitado. **`T=120` é apenas um exemplo proposto**, não parâmetro da fixture nem separação garantida sob combinação de efeitos. Aplicar a sombra ao baixo contraste, como extensão proposta, produziria linha `75` e fundo `105` na região sombreada; ambos seriam candidatos com esse limiar. Portanto, ele não basta para distinguir linha de fundo nessa combinação. Não reconhecer uma região de fundo sombreado como `Valida`, ainda que ela forme componente conectado; bloquear conservadoramente se a evidência não permitir distingui-la.

Como alternativa local proposta para investigar essa limitação, avalie intervalos escuros delimitados por vizinhanças laterais mais claras na mesma linha da ROI. Compare a intensidade média do intervalo com a de cada vizinhança e exija contraste mínimo em ambos os lados, além de largura e suporte vertical de 3C. Fixe tamanho das vizinhanças e contraste mínimo no perfil antes do ensaio, sem consultar a verdade do quadro. Borda de sombra unilateral, vizinhança cortada ou contraste insuficiente não habilita uma hipótese válida por esse critério. Essa abordagem também pode confundir faixas estreitas de sombra com linha: os testes devem demonstrar seus limites; evidência incompatível ou insuficiente resulta em `Ambigua`, sem prometer rejeição universal de sombras.

Compare o limiar global e a proposta local usando os modos existentes e extensões explícitas: baixo contraste com sombra, fundo sem linha sob sombra e bordas/faixas de sombra com larguras variadas. Exija ausência de falso reconhecimento do fundo como linha; admitir bloqueio conservador não equivale a atingir a meta de detecção onde a verdade contém linha utilizável. Limiarização local ou normalização só deve ter êxito declarado após testes; não há resultados executados aqui. A máscara permanece saída separada, sem modificar buffer ou envelope.

Não restringir a API a `640×480` ou a uma ROI fixa. Validar dimensões e testar outras larguras, paridades, strides e orientações permitidas por 1B. A fixture histórica é referência, não domínio único.

### 3C. Extrair hipóteses e geometria conservadoramente

A proposta de extração usa intervalos contíguos de pixels candidatos por linha da ROI. Um perfil declara largura mínima/máxima dos intervalos, suporte vertical mínimo, deslocamento máximo entre linhas vizinhas e faixa vertical de análise contendo `y_ref`. Esses parâmetros devem ser fixados e testados no planejamento, sem números implícitos.

Associe intervalos entre linhas adjacentes para formar trilhas. Exija suporte em `y_ref` para estimar sua posição; não extrapole através de uma lacuna. Detecte associações múltiplas, ramificações e junções na faixa analisada antes de selecionar a hipótese. Não escolha ramo por proximidade ao centro, geometria antiga ou por ser o maior componente. Uma continuação fora da faixa não é prova de continuidade dentro dela.

Para uma trilha única elegível, use o centro do intervalo em `y_ref` como centroide horizontal. Como proposta de confiança, use a fração de linhas da faixa com suporte único elegível da trilha, finita em `[0,1]`; não a trate como probabilidade calibrada. Evidência residual rejeitada por largura/suporte não vira automaticamente ausência. Os limites de largura também evitam aceitar uma ROI toda preenchida como linha.

Produza exatamente um dos estados de 1B:

| Estado | Resultado |
| --- | --- |
| `Valida` | Hipótese única inequívoca, suporte em `y_ref`, geometria no domínio e confiança maior ou igual ao limiar válido. Somente este payload contém geometria, erro, confiança e ângulo opcional. |
| `Ausente` | Sem evidência de linha na ROI analisada; por exemplo, o fundo claro uniforme da fixture sem linha. |
| `Ambigua` | Evidência insuficiente, confiança finita abaixo do limiar, múltiplas hipóteses incompatíveis, cruzamento sem regra ou região escura sem forma de linha identificável. |
| `Invalida` | Violação de quadro, configuração ou resultado, com motivo obrigatório. Tem precedência sobre classificação perceptiva. |

Ruído residual isolado deve ter casos de evidência insuficiente (`Ambigua`); não afirmar que qualquer ruído sempre produz a mesma classificação. Um quadro uniforme escuro válido não é automaticamente `Ausente`: a proposta o trata como evidência não discriminante (`Ambigua`). Layout ou cálculo inválido continua `Invalida`.

A geometria de `Valida` segue 1B:

- Converter o centroide local para `x_centroide` canônico global finito em `[0,W−1]`, validando também o domínio local da ROI.
- Quantizar `x_linha=floor(x_centroide+0,5)`, com empate para cima, sem saturar entradas inválidas.
- Calcular `erro_lateral=i64(x_linha)−i64(floor(W/2))`, usando conversões checked. O eixo é do quadro inteiro, não da ROI.
- Estimar ângulo somente com dois pontos canônicos adequados da mesma trilha, `y_distante < y_proximo`, pela fórmula `atan2(x_distante−x_proximo, y_proximo−y_distante)*180/pi`.
- Manter ângulo ausente quando faltar par adequado, sem reutilizar ângulo antigo nem convertê-lo em zero. Ângulo presente deve ser finito em `(-90,90)`.
- Classificar como `Invalida` valores não finitos, confiança fora de `[0,1]` ou geometria/ângulo fora do domínio; não ocultar falha numérica como ausência.

Este extrator pode bloquear conservadoramente cantos, sombras ou bifurcações não resolvidos. C5A exige verdade utilizável em `y_ref` sem extrapolação; um resultado `Ambigua` nesse caso reprova a meta visual aplicável, não autoriza reduzir a meta ou declarar cobertura do canto.

### 3D. Compor e rastrear o pipeline

Ligue preparação, máscara e estimação; compare a saída com a verdade independente das fixtures. Preserve o envelope em todos os estados, inclusive os negativos, quando ele existir. Nunca fabrique envelope para tornar entrada malformada elegível.

A normalização de replay pertence ao adaptador: uma base por ativação, `base_mono_us+(t_gravado−primeiro_carimbo_gravado)`, com aritmética checked, conforme 1B. O pipeline não refaz essa base por entrega. Registre durações de processamento separadamente dos timestamps de captura.

## 4. Controle e comunicação simulada: 4A–4D

O recorte verifica comandos e bloqueios lógicos. Um dublê publica explicitamente link operacional/indisponível, autorização concedida/revogada e eventos de parada/rearme. Esses sinais são entradas de teste, **não implementação ou validação do handshake 1A**.

### 4A. Correção e convenções de sinais

Na geometria canônica válida, erro lateral positivo indica linha à direita; ângulo positivo indica inclinação à direita do ponto próximo ao distante. Para o comando, `wz > 0` significa giro à direita/horário visto de cima, conforme [1A](../../FASE-1A-PROTOCOLO-USB.md); `vx > 0` significa avanço.

Como lei inicial proposta, use soma proporcional de erro lateral e ângulo, com ganhos não negativos finitos, unidades explícitas e saturação em `[-wz_max,+wz_max]`. A avaliação é somente para observação ativa `Valida` e fresca, com demais condições satisfeitas. Teste erro e ângulo isoladamente: quando discordam, a soma e os ganhos determinam o resultado, não uma regra de sinal universal.

Como política conservadora inicial quando o ângulo está ausente, use apenas a parcela lateral e limite o avanço a um teto reduzido configurado. Isso é uma política proposta, não a substituição de ângulo ausente por `0°`. Não carregue estado angular anterior. Resultado não finito ou parâmetro inválido bloqueia e solicita STOP.

`Ausente`, `Ambigua` e `Invalida` não têm erro ou ângulo: não os converter em erro zero. STOP pode produzir saída lógica zero, mas esse zero é uma decisão de bloqueio, não uma medida de linha centrada.

### 4B. Ordem temporal, marcador e bloqueios

O marcador opcional `M` guarda o último carimbo novo e fresco aceito na época ativa, independentemente da variante. `M` vazio não é zero. Somente a **ativação explícita de uma nova época de fonte**, inédita na execução, inicializa seu marcador vazio: limpa fila/ativa, invalida atuação, bloqueia e solicita STOP. Expiração, perda, STOP, heartbeat e reconexão de comunicação não reinicializam `M`.

Cada evento usa um único `agora`, no domínio da época ativa. Primeiro trate configuração inválida, ativação de fonte e vencimento da ativa, além dos bloqueios simulados de comunicação/autorização. Depois retire o lote disponível no início do evento e processe-o por ordinal crescente e exclusivo de publicação (FIFO), sem esperar lacunas nem reordenar por timestamp ou variante. Entradas posteriores ao corte ficam para o próximo evento.

O resumo de entregas deve conservar a primeira regra aplicável da tabela de 1B §7.1:

| Condição | Efeito |
| --- | --- |
| Configuração obrigatória inválida | Não avança `M` nem instala ativa; limpa, bloqueia e solicita STOP. |
| Envelope ausente/malformado, época alheia/inválida ou relógio incomparável | Descarta sem alterar `M`, substituir ativa ou renovar prazo/permissão/comando. |
| Captura futura (`captura > agora`) | Rejeita sem saturar idade a zero e sem avançar `M`. |
| `captura = M` ou `captura < M` | Descarta duplicata ou atraso, respectivamente; não renova a ativa. |
| Captura nova, não futura, mas `idade >= IDADE_MAXIMA` | Descarta sem avançar `M` nem perturbar ativa ainda fresca. |
| Captura nova e fresca; `Ausente`, `Ambigua` ou `Invalida` | Avança `M`, revoga/limpa ativa, bloqueia e solicita STOP. |
| Captura nova e fresca; `Valida` conforme contrato | Avança `M` e pode atualizar ativa; isso não libera movimento por si só. |

Use `idade=agora−captura` com aritmética checked, depois de excluir futuro. Frescor exige `idade < IDADE_MAXIMA`, parâmetro positivo explícito. Um evento temporal independente de entregas vence a ativa no limite exato, limpa-a e solicita STOP, preservando `M`. Nenhum descarte prolonga seu prazo original.

Decida a elegibilidade temporal antes de usar o payload. Payload malformado em envelope novo e fresco é `Invalida`, com motivo obrigatório e efeito revogador; não criar quinto estado nem aceitar variante desconhecida permissivamente.

Se houver revogação ou expiração, STOP permanece pendente durante todo o evento. Uma `Valida` mais nova no mesmo lote pode atualizar ativa/`M`, mas não cancelar a parada nem liberar movimento naquele evento. A primeira entrega elegível em FIFO avança `M`; outra do mesmo carimbo é duplicata mesmo se seu payload for `Valida`. Uma primeira entrega inelegível não consome a elegibilidade da próxima.

### Retomada após interrupção e reconexão

Uma queda de link simulado bloqueia movimento, invalida comandos pendentes e solicita STOP. O dublê pode representar impossibilidade de emissão: registre a solicitação pendente/falha, sem inventar confirmação de parada.

Reconectar comunicação **não implica trocar época da câmera/replay**. Preserve época e `M` se a fonte não reiniciar. Só uma troca/reinício da fonte explicitamente ativada cria nova época, com as regras de 1B.

Como política conservadora proposta para este ensaio, registre o instante da interrupção/bloqueio no relógio lógico. Para retomar, exija:

1. Tratar explicitamente a parada pendente no dublê, sem confundir aceite lógico com rodas paradas.
2. Receber sinais explícitos de link operacional e autorização/rearme simulado aplicável, em evento posterior ao que solicitou STOP.
3. Aceitar observação `Valida` nova, fresca e capturada **após** a interrupção, respeitando época e `M`; quadro antigo em fila, ainda que fresco, não demonstra nova aquisição.
4. Gerar comando novo a partir dessa observação, sem restaurar saída anterior ou reenviar MOVE pendente.

Essas condições não autorizam o dublê a liberar travas reais de 1A. A integração futura deve demonstrar seus eventos reais de autorização/rearme e revisar a política proposta, sem enfraquecer 1B.

Em 1A, somente HEARTBEAT atual **aceito** renova o prazo da sessão; somente MOVE aceito inicia/renova o lease. Heartbeat não cria movimento, não renova lease, não rearma, não muda época/`M` e não renova frescor. O teste desta fronteira pode usar sinalização simulada explicitamente identificada; não representa cobertura completa do protocolo.

### 4C. Avanço, limites e STOP prioritário

Configure avanço nominal, teto reduzido sem ângulo, redução por magnitude de curva, redução por confiança e limites de variação. Dentro da faixa de confiança aceita, menor confiança deve reduzir ou manter o avanço, nunca aumentá-lo; abaixo do limiar, a observação é `Ambigua` e não habilita movimento. Curva mais intensa reduz ou mantém o avanço, dentro dos limites.

Qualquer limite mínimo positivo só se aplica a movimento autorizado, nunca a bloqueio ou parada. STOP tem prioridade sobre movimento, fila e suavização: cancela comando antigo e contorna a rampa para produzir zero lógico imediato. Um movimento posterior não pode sobrescrever STOP pendente. Essa prioridade é lógica; não comprova emissão serial nem frenagem.

### 4D. Compor a sequência de seguimento

Exercite reta → curva → perda → retomada com fonte, relógio e comunicação em memória. Registre estados discriminados, envelope, `M`, ativa, autorização, parada pendente e comandos. Comece com saída não zero antes da perda; confirme bloqueio e STOP, tente retomadas indevidas e só depois forneça nova aquisição, rearme simulado explícito e comando recalculado. Execute também a sequência espelhada e o ramo com interrupção de comunicação.

## 5. TDD e matriz de verificação proposta

Antes de implementar cada comportamento, escreva um teste focado, demonstre a falha pertinente, implemente o mínimo e verifique regressões. Teste que já passa caracteriza comportamento restaurado; não prova correção nova. Use somente fixtures, mocks e diretórios temporários, nunca dispositivos ou dados de produção.

A referência histórica declara `640×480`, stride `648`, ROI `(100,200,440,280)`, `y_ref=400`, limiar `0,5` e `IDADE_MAXIMA=200_000 µs`. O gerador de sequências usa captura `1_000_000 + indice × 33_333 µs` e `agora_us` de referência `10_000 µs` depois. C2 usa colunas `280/360`, portanto deslocamentos `−40/+40` em relação ao eixo `320`. Esses são dados da fonte consultada, não parâmetros universais. Ângulos `±45°`, fronteiras temporais e combinações de iluminação da matriz são vetores propostos a partir dos contratos ou extensões, não valores atribuídos às receitas históricas inclinadas. As linhas da matriz descrevem cobertura a verificar, **não testes já existentes ou executados**:

| Grupo | Cobertura e asserções mínimas |
| --- | --- |
| Preparação/segmentação | Modos existentes de linha escura/fundo claro, sombra e baixo contraste; fundo claro sem linha. Extensões propostas combinando baixo contraste/sombra e fundo sem linha sombreado, incluindo bordas/faixas estreitas: não aceitar fundo como linha; medir também falhas de detecção de linha real. Comparar limiar global/local sem alegar êxito. Máscara sem padding e sem mutação da entrada; outras dimensões, ROI deslocada, largura par/ímpar e quatro orientações. |
| Evidência/ambiguidade | Ruído residual, duas linhas incompatíveis, ramificação/cruzamento sem regra, ROI toda escura, falta de suporte em `y_ref`, confiança abaixo/no limiar. Não inventar continuidade ou erro zero. |
| Domínios de 1B | Formato/canais, stride, comprimentos truncado/excedente, ROI/referência inválida, aritmética checked, NaN/infinito e resultados fora do domínio; motivo de `Invalida` e precedência corretos. |
| Geometria/sinais | Conversão ROI→global, empate `0,5`, bordas em largura par/ímpar, erro `±40`, ângulos `±45°`, ângulo ausente e malformado. Ganhos isolados, sinais discordantes, simetria e saturação de `wz`, sem inverter a convenção direita positiva. |
| Envelope/replay | Preservação em todas as variantes, normalização única, underflow/overflow, futuro rejeitado sem avanço de `M`, época alheia e domínio incomparável. |
| Tempo | Idades `199/200/201 ms`, expiração no silêncio, soma de vencimento sem wrap; descarte expirado não revoga ativa fresca nem avança `M`. `M` vazio aceita primeiro carimbo zero se fresco; `M=u64::MAX` não reinicia. |
| FIFO/lote | Mesmo carimbo com `Ausente→Valida` e ordem inversa; carimbos crescentes `Ausente→Valida` mantêm STOP no evento mesmo atualizando ativa/`M`. Primeira inelegível não impede a próxima; ordinais com lacunas não bloqueiam; entradas após corte ficam para próximo evento. |
| Bloqueios | Configuração inválida impede avanço de `M`/instalação; revogação, STOP e vencimento preservam `M`; nova época inédita o inicializa vazio e limpa fila. Descartes não renovam ativa ou autorização. |
| Comunicação simulada | Queda/silêncio sinalizado, falha de envio, reconexão sem reinício da fonte preservando época/`M`, e reinício de fonte independente da reconexão. Ausência de replay de comando; quadro anterior à interrupção não satisfaz retomada. |
| Rearme/heartbeat | `Valida` não limpa STOP nem autoriza; exige sinal explícito e comando novo. Simular sessão mantida por heartbeat com lease vencido, sem rearmar nem movimentar. Identificar a simulação, sem alegar handshake testado. |
| Velocidade/composição | Redução por curva/confiança, política sem ângulo, parâmetros inválidos, STOP contornando suavização e mínimo positivo. Reta→curva→perda→retomada e espelho, com saída inicialmente não zero e tentativas negativas de recuperação. |

Para lacuna C6, teste janela lógica fechada `[0,100] ms`, inclusive `100/101 ms`. Só há avanço reduzido com geometria nova e válida, frescor e demais condições satisfeitas; sem isso, STOP. Recuperação tardia é aquisição após parada, não continuação da janela. Para C5B/perda e C9/ambiguidade, confira bloqueio sem inventar manobra. A saída zero do coletor não equivale a rodas simuladas em zero.

## 6. Métricas de 1D e limites de conclusão

Para C1–C4 e C5A, fixe previamente a janela de exatamente 20 quadros estruturalmente válidos com verdade utilizável. Registre formato, dimensões, stride, orientação, ROI, `y_ref`, confiança, cadência, carimbos e verdade. Meça `e_vis=x_detectado−x_verdade`, distinto de `d=x_verdade−floor(W/2)`.

A meta de visão exige 20/20 observações `Valida`, pelo menos 19/20 com `|e_vis| <= 15 px` e pico `<= 30 px`. Não excluir/repor resultados ruins nem exigir convergência em sequência aberta C2. Fixture/montagem defeituosa invalida o ensaio; falha do detector reprova o critério correspondente. A métrica não se aplica a C6–C9 ou C5B.

Para tempo de ciclo, a meta proposta de 1D usa 200 quadros fixados antes do ensaio e relógio monotônico **real**, do início do processamento à entrega do comando ao transporte falso. Registre as 200 durações, máximo e violações, ambiente e configuração. Cada ciclo deve ser `<= 50 ms`; relógio lógico de falhas não mede custo computacional.

Os prazos de parada completos permanecem os de 1D:

| Caso | Referência e limites nominais |
| --- | --- |
| C7 | `t0`: entrega da primeira `Ausente` estruturalmente válida, partindo de saída não zero. Emissão `t_stop ∈ [t0,t0+50 ms]`; rodas simuladas `t_zero ∈ [t_stop,t0+500 ms]`. |
| C8 | `t0`: captura do último quadro aceito antes do silêncio. Emissão `t_stop ∈ [t0+200 ms,t0+250 ms]`; rodas simuladas `t_zero ∈ [t_stop,t0+300 ms]`. |

Neste recorte, registre solicitação lógica e, quando efetivamente observada, entrega ao transporte em memória, sem chamar a primeira de `t_stop`. **Sem modelo de rodas e cadeia causal demonstrada até `t_zero`, C7/C8 completos não estão aprovados.** C9 também não tem seu critério completo de rodas demonstrado. O frescor de 200 ms não comprova os orçamentos de parada e não cria outra janela.

Falhas de comunicação têm eventos e prazos próprios em 1A; não aplicar indiscriminadamente os intervalos nominais C7/C8 a corte local, nem inventar watchdog genérico. Resultados parciais precisam indicar exatamente o trecho observado, as entradas simuladas e o que falta integrar.

## 7. Escopo posterior e revisão

As fases posteriores permanecem fora desta entrega:

| Fases | Pendências, sem declaração de conclusão |
| --- | --- |
| 5 | Adaptadores de replay/CSI, codec e sessão USB completos; os sinais do dublê não os substituem. |
| 6 | Parser, mistura, watchdog e drivers do Mega; configuração AVR restrita ao pacote futuro de firmware. |
| 7–8 | Integração dos programas, malha fechada, rodas simuladas, ponta a ponta e matriz completa de regressões/falhas, incluindo critérios integrais C7/C8/C9. |
| 9 | Builds dos alvos, ensaio reproduzível e revisão de prontidão; verificação desktop não comprova ARM/AVR. |
| 10 | Primeiro uso do robô real, após os critérios do plano e revisão humana; câmera, USB, atuação e pista não são autorizados aqui. |

Revise esta proposta antes do planejamento de implementação. Nesse planejamento, identifique a restauração parcial exata, feche os parâmetros de segmentação/controle e associe cada teste ao contrato e ao arquivo responsável. Divergências devem permanecer explícitas, não ser resolvidas inventando conclusão de 3A/2C ou implementação de 1A.

Depois da implementação autorizada, registre apenas verificações realmente executadas, resultados individuais e limitações. Exija revisão humana dos diffs críticos de `src/main.rs`, `src/vision/`, `src/control/`, `src/hardware/`, `Cargo.toml` e `Cargo.lock`, e de mudanças de segurança. Aprovação do desenho não equivale à revisão desses diffs. **Este documento continua proposto e NÃO aprovado.**
