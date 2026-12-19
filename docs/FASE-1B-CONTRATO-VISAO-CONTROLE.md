# Fase 1B — Contrato câmera → visão → controle

Este contrato é uma referência para quem implementa captura, percepção e controle da V2. Define como entregar quadros e observações sem confundir geometria, ausência de linha, ambiguidade, entrada inválida ou informação vencida.

## 1. Escopo e dependências

O item 1B do [plano](PLANO-10-FASES.md) define formato do quadro, esquerda/direita, erro lateral, confiança, ausência de linha e instante associado ao quadro. Este contrato atende também às interfaces de preparação da imagem (3A), estimação de geometria (3C), correção de direção (4A) e estados/bloqueios (4B).

A [reestruturação](REESTRUTURACAO.md) fixa a primeira entrega: seguir linha com Camera Module 2 via CSI, aplicação Rust no Pi e Mega PCB por USB. O contrato interno independe do backend físico e permite quadros sintéticos, reprodução e relógio simulado no desktop.

Não define algoritmo de segmentação, ganhos, avanço, mistura de rodas, pinagem, backend CSI nem protocolo serial. Não afirma compatibilidade nativa da câmera, desempenho ou parada física. As [instruções da V2](../AGENTS.md) e as [instruções da raiz](../../AGENTS.md) delimitam segurança e revisão.

1A e 1D permanecem pontos de integração sujeitos a revisão, não fontes de regras adicionais implícitas. Para retomada, este contrato exige observação nova, link operacional, autorização conforme 1A e novo comando; não redefine a máquina de autorização do protocolo.

## 2. Envelope comum e representação do quadro

Cada quadro e sua observação carregam o mesmo envelope:

| Campo | Representação | Regra |
| --- | --- | --- |
| `epoca_fonte` | Identificador opaco de época | Identifica a ativação da fonte; obrigatório, reconhecível pelo controle e não reutilizado na execução. |
| `timestamp_captura_us` | `u64`, microssegundos | Instante de aquisição normalizado no domínio monotônico comparável ao relógio do controle; intervalo `[0, u64::MAX]`. |

O adaptador estabelece o envelope antes de entregar o quadro. Quadro → visão → observação → controle preserva os dois campos inalterados. O instante de processamento ou entrega não substitui o instante de captura. Metadados de rastreio não substituem o envelope.

Além do envelope, o quadro contém:

| Campo | Representação | Regra da base |
| --- | --- | --- |
| `formato` | Enumeração de formato | Somente `GRAY8` aceito. |
| `largura`, `altura` | `u32` | Dimensões positivas do quadro inteiro. |
| `stride` | `u32`, bytes | Distância entre inícios de linhas; `stride >= largura`. |
| `canais` | `u8` | Exatamente `1`. |
| `orientacao` | Enumeração | `NORMAL`, `ROT_180`, `FLIP_H` ou `FLIP_V`. |
| `dados` | Slice de `u8` | Comprimento real exatamente `altura × stride`. |

### 2.1 GRAY8, stride e padding

`GRAY8` usa um canal, um byte por canal e um byte por pixel. Cada linha ocupa `stride` bytes: os primeiros `largura` são pixels; os restantes são padding não interpretado, inclusive na última linha.

O comprimento real do slice deve ser **exatamente** `altura × stride`. Truncamento e excesso são inválidos, mesmo que o produtor declare o excesso. A base sempre rejeita `RGB24`, `YUV420` e qualquer outro formato; uma futura extensão exige outro contrato completo, não uma exceção nesta base.

Multiplicações, somas, conversões de representação e índices são checked: incluem o tamanho esperado, conversão entre `u32` e `usize` e índice `y × stride + x`. Um pixel só é acessível com `0 <= x < largura`, `0 <= y < altura` e índice dentro do slice. Falha de aritmética, conversão ou limites invalida o quadro; não há wrap, saturação ou leitura parcial.

Exemplo com offsets globais baseados em zero: `largura=4`, `altura=2`, `stride=6`:

| Comprimento real | Resultado |
| --- | --- |
| `12` | Aceito quanto ao layout: pixels `0–3` e `6–9`; padding `4–5` e `10–11`. |
| `11` | Rejeitado: truncado, mesmo que o byte ausente fosse padding. |
| `13` | Rejeitado: excedente, sem exceção por declaração do produtor. |

Com `stride=largura=4` e `altura=2`, o comprimento exato é `8` e não existe padding.

## 3. Coordenadas, orientação e região de interesse

Todas as medidas entregues ao controle usam o quadro canônico inteiro: origem no canto superior esquerdo, x crescente para a direita do robô e y crescente para baixo. Coordenadas inteiras identificam centros de pixels. O pixel `(x,y)` ocupa `[x−0,5,x+0,5) × [y−0,5,y+0,5)` em unidades de pixel.

A orientação descreve a relação do buffer com a montagem e a direita do robô. Para largura `W` e altura `H`, aplique a transformação buffer → canônico antes de recortar ou estimar geometria:

| Orientação | Coordenada canônica a partir de `(x,y)` do buffer |
| --- | --- |
| `NORMAL` | `(x, y)` |
| `ROT_180` | `(W−1−x, H−1−y)` |
| `FLIP_H` | `(W−1−x, y)` |
| `FLIP_V` | `(x, H−1−y)` |

Uma linha vertical tem x constante no quadro canônico. As quatro transformações preservam sua verticalidade, embora possam mudar sua coluna.

A região de interesse (ROI) é canônica, semiaberta, com origem inteira `(x0,y0)` e dimensões positivas `w_roi × h_roi`:

- `0 <= x0`, `0 <= y0`, `x0+w_roi <= W`, `y0+h_roi <= H`;
- domínio da ROI: `[x0,x0+w_roi) × [y0,y0+h_roi)`;
- conversão local → global: `x_global=x0+x_local`, `y_global=y0+y_local`;
- referência horizontal: `x_ref=floor(W/2)`, sempre do quadro inteiro;
- referência vertical: `y_ref` é uma linha inteira configurada no quadro canônico, com `y0 <= y_ref < y0+h_roi`;
- referência vertical local: `y_local_ref=y_ref−y0`.

Verifique somas, subtrações, conversões e limites da ROI antes de usá-la. Para centros locais inteiros, os domínios são `0..w_roi−1` e `0..h_roi−1`. Centroides reais finitos respeitam esses mesmos extremos de centros; pertencer apenas à área contínua do pixel de borda não autoriza uma coordenada fora deles. ROI ou referência ausente/inválida é configuração inválida e impede movimento.

Exemplos de orientação e recorte:

- `W=639`, `H=479`, `FLIP_H`: ponto do buffer `(150,200)` vira `(488,200)`. Na ROI canônica `x=[100,500)`, `y=[100,400)`, o ponto local é `(388,100)`; a conversão global recupera `(488,200)`.
- `W=640`, ROI `x=[100,500)`, `y=[200,480)`, `y_ref=400`: `y_local_ref=200`. Com `x_local=200`, `x_global=300`, `x_ref=320` e erro lateral `−20`, não zero.

## 4. Estado discriminado da observação

O payload é exatamente uma das quatro variantes da tabela. Não existe booleano paralelo `linha_valida`. Apenas `Valida` contém geometria, erro lateral, confiança e ângulo opcional; as outras variantes não contêm esses campos, nem candidatos geométricos na interface de controle.

| Variante | Condição | Campos do payload |
| --- | --- | --- |
| `Valida` | Hipótese única elegível, selecionada inequivocamente, geometria dentro do domínio e confiança finita em `[0,1]` maior ou igual ao limiar válido do perfil. | Geometria canônica em `y_ref`, `erro_lateral`, `confianca` e `angulo_graus` opcional. |
| `Ausente` | Sem evidência de linha. | Nenhum campo geométrico, erro, confiança ou ângulo. |
| `Ambigua` | Hipóteses incompatíveis sem seleção inequívoca, ou evidência insuficiente para aceitar uma hipótese, inclusive confiança finita abaixo do limiar. | Nenhum campo geométrico, erro, confiança ou ângulo. |
| `Invalida` | Quadro, configuração ou resultado viola o contrato. | `motivo` obrigatório; nenhum campo geométrico, erro, confiança ou ângulo. |

Havendo violação do contrato, `Invalida` tem precedência sobre a classificação perceptiva. Exemplos de motivos: `layout_invalido`, `formato_nao_suportado`, `aritmetica_invalida`, `roi_invalida`, `configuracao_invalida`, `nao_finito` e `geometria_fora_do_dominio`.

`NaN` ou infinito em geometria, confiança ou ângulo presente implica `Invalida`, nunca `Ambigua`. Confiança fora de `[0,1]`, geometria fora do domínio ou ângulo presente fora de `(-90,90)` também implica `Invalida`. Isso inclui a validação do resultado antes de construir `Valida` e a defesa do consumidor contra payload malformado.

Falhas de envelope são descartes temporais conforme a seção 7, não um novo payload `Invalida` que revoga por si só uma observação ainda fresca. Um quadro com envelope temporal aceito e layout inválido, por outro lado, produz `Invalida` e revoga a ativa.

### 4.1 Confiança e limiar

`confianca` usa `f64` finito em `[0,1]`. Expressa a força da evidência da hipótese selecionada, não uma probabilidade calibrada de acerto. A confiança não substitui os estados.

O perfil deve configurar explicitamente um limiar finito em `[0,1]`. Limiar ausente, `NaN`, infinito ou fora desse intervalo é configuração inválida: impede movimento, limpa a observação ativa e solicita STOP/zero lógico. Não existe fallback silencioso.

A fixture de referência declara explicitamente **limiar `0,5`**; esse default de fixture não preenche uma configuração de perfil ausente. Com hipótese única elegível e demais requisitos satisfeitos, confiança `0,5` aceita o empate; `0,499` resulta em `Ambigua`. Duas hipóteses incompatíveis sem seleção inequívoca continuam `Ambigua`, mesmo que ambas ultrapassem o limiar.

## 5. Geometria de Valida

A geometria contém a posição canônica da linha na referência vertical: centroide horizontal `x_centroide` em `f64`, finito no domínio `[0,W−1]`, e `y_ref` inteiro válido. Se houver estimativa local na ROI, converta-a para o quadro inteiro antes da quantização.

### 5.1 Quantização e erro lateral

Quantize `x_centroide` com empates `0,5` para cima: `x_linha=floor(x_centroide+0,5)`. Verifique o domínio antes da operação; não sature entradas inválidas. O resultado `x_linha` é um índice `u32` no quadro; as conversões devem ser checked.

Calcule só depois o erro inteiro, em `i64` para acomodar qualquer largura `u32` válida:

`erro_lateral=i64(x_linha)−i64(floor(W/2))`

A unidade é pixel do quadro inteiro. O sinal positivo indica linha à direita, negativo à esquerda. Zero significa linha centrada em `y_ref`; não é sentinela de ausência, indicação de parada nem autorização de avanço. A confiança, o estado e o frescor continuam obrigatórios.

O domínio alcançável é `[-floor(W/2), W−1−floor(W/2)]`. A tabela explicita paridade e quantização:

| Quadro / posição canônica | `x_ref` | Resultado |
| --- | --- | --- |
| `W=640`, bordas `0` e `639` | `320` | Erros `−320` e `+319`; erro `+320` exigiria coluna `640`, fora do quadro. |
| `W=639`, bordas `0` e `638` | `319` | Erros `−319` e `+319`; coluna `319` tem erro zero. |
| `W=640`, centroide `320,5` | `320` | Quantiza para `321`, erro `+1`. |
| `W=639`, centroide `318,5` | `319` | Quantiza para `319`, erro zero. |
| `W=640`, `x0=100`, `x_local=200` | `320` | Centroide global `300`, coluna `300`, erro `−20`. |
| Centroide `NaN`, infinito ou fora de `[0,W−1]` | Não aplicável | `Invalida`, sem quantização por saturação. |

### 5.2 Ângulo opcional

`angulo_graus`, quando presente em `Valida`, é `f64` em graus, sem quantização em ponto fixo. Use um par de pontos canônicos finitos dentro do quadro, orientado em y: `(x_distante,y_distante)` e `(x_proximo,y_proximo)`, com `y_distante < y_proximo`. A fórmula única é:

`atan2(x_distante−x_proximo, y_proximo−y_distante)*180/pi`

A referência é para cima no quadro. O sinal positivo indica inclinação para a direita ao ir do ponto próximo ao distante; negativo, para a esquerda. O domínio é aberto `(-90,90)`; verifique também o resultado representado em `f64`.

Sem dois pontos adequados, o ângulo fica ausente. O consumidor não preserva o ângulo antigo nem substitui a ausência por zero. Um ângulo presente não finito ou fora do domínio invalida a observação inteira. Um resultado numérico inválido não deve ser ocultado como ausência. Este contrato não define a política de controle quando o ângulo está ausente.

Exemplos com ponto próximo `(320,400)`:

| Ponto distante | Resultado |
| --- | --- |
| `(320,300)` | `atan2(0,100)=0°`: alinhamento. |
| `(420,300)` | `atan2(100,100)=+45°`: inclinação à direita. |
| `(220,300)` | `atan2(−100,100)=−45°`: inclinação à esquerda. |
| Apenas ponto próximo, ou par com y iguais | Ângulo ausente: falta par adequado; não significa `0°`. |

## 6. Ativação de fonte, época e relógio

O controle ativa explicitamente uma nova `epoca_fonte` a cada troca ou reinício da fonte, inclusive ao reiniciar o mesmo arquivo de replay. Na ativação, invalida a atuação, bloqueia movimento, solicita STOP/zero lógico, limpa fila e observação ativa e inicializa o marcador temporal vazio **somente para a nova época**. Não reutiliza identificadores numa execução.

A associação entre identificador e ativação permite recusar mensagens atrasadas da época anterior, mesmo que seu timestamp pareça fresco. Limpar a fila não substitui essa identificação. Fonte sem época ativa ou sem relógio comparável não habilita movimento.

O marcador temporal `M` é opcional por época; vazio não equivale a zero. Assim, o primeiro carimbo `0` pode ser aceito se fresco e comparável. Depois de preenchido, somente um carimbo estritamente maior pode avançá-lo, observadas as regras da seção 7.

O identificador não faz wrap: se o mecanismo de épocas esgotar seus identificadores, não ativa outra época e mantém movimento bloqueado. Se `M=u64::MAX`, nenhum carimbo maior existe nessa época; repetição é duplicata e não se reinicia `M` para contornar isso. A continuidade exige ativação explícita de outra época sem reutilização e domínio comparável válido. Se o próprio relógio não puder continuar em `u64`, bloqueie movimento; nova época não autoriza wrap do relógio nem conversão silenciosa.

### 6.1 Captura live

O adaptador live mapeia o instante de aquisição ao mesmo domínio monotônico em microssegundos usado pelo controle. Deve estabelecer e validar a conversão, com aritmética checked, antes da entrega. Não usa hora civil nem instante de entrega para disfarçar uma aquisição incomparável. Se não consegue estabelecer comparabilidade, não entrega observação apta à ativação de movimento.

### 6.2 Replay

Na ativação da época de replay, fixe `base_mono_us` no relógio monotônico escolhido para esse replay, o mesmo consultado pelo controle, real ou simulado. Fixe `primeiro_carimbo_gravado` no primeiro registro da sequência. A única normalização é:

`timestamp_captura_us=base_mono_us+(t_gravado−primeiro_carimbo_gravado)`

A subtração e a soma são checked em `u64`. O primeiro registro tem diferença zero e normaliza para `base_mono_us`; não se recalcula a base a cada entrega. `t_gravado` é preservado apenas como metadado de rastreio. O carimbo normalizado entra no quadro e segue inalterado até o controle.

Sem primeiro carimbo válido, não há normalização nem entrega apta ao movimento. `t_gravado < primeiro_carimbo_gravado` causa rejeição por underflow, não rebase. Overflow da soma causa rejeição, nunca wrap ou saturação. Carimbos gravados iguais geram carimbos normalizados iguais: são duplicatas após a primeira aceitação. Entrega adiantada em relação ao relógio escolhido é futuro e deve ser rejeitada; o controle não a limita a `agora`.

Exemplo numérico de troca e replay:

1. Na época live `E41`, `agora=10_000_000`, uma observação de captura `9_990_000` tem idade `10_000 µs`.
2. Em `agora=10_020_000`, o controle ativa replay `E42`: solicita STOP lógico, limpa fila/ativa e inicia `M` vazio. Fixa `base_mono_us=10_020_000` e `primeiro_carimbo_gravado=700_000`.
3. O registro `t_gravado=700_000` normaliza para `10_020_000`; entregue nesse instante tem idade zero. `t_gravado=730_000` normaliza para `10_050_000`; entregue em `10_060_000` tem idade `10_000 µs`.
4. Um quadro atrasado de `E41`, mesmo com captura `10_055_000`, é recusado por época alheia. Não altera `M` nem a observação de `E42`.
5. Outro registro `730_000` normaliza para `10_050_000`: duplicata se esse carimbo já foi aceito. Em um cenário independente de entrega adiantada, registro `740_000` normaliza para `10_060_000`; entregue em `10_055_000`, é futuro e rejeitado sem avanço de `M`.

Com `base_mono_us=u64::MAX−5` e diferença gravada `6`, a soma falha: não entrega um carimbo pequeno após wrap. Com primeiro carimbo `700_000` e registro `699_999`, a subtração falha.

## 7. Frescor, ordem e atuação

O controle valida frescor no instante de cada decisão, mesmo que a visão tenha pré-filtrado quadros. `agora` e `timestamp_captura_us` pertencem ao mesmo domínio monotônico da época ativa.

Defina `idade=agora−timestamp_captura_us` com subtração checked somente após verificar `timestamp_captura_us <= agora`. Uma amostra é fresca exclusivamente em `0 <= idade < IDADE_MAXIMA`; em `idade >= IDADE_MAXIMA` está expirada. Futuro não é idade zero por saturação.

`IDADE_MAXIMA` é um parâmetro positivo `u64` em microssegundos. Ausência, zero ou valor não representável é configuração inválida: bloqueia movimento, limpa a ativa e solicita STOP/zero lógico. A fixture declara provisoriamente **`200 ms = 200_000 µs`**; isso não é valor de bancada nem medição física.

O controle mantém evento temporal independente de novos quadros. Ao atingir o vencimento da observação ativa, limpa-a, bloqueia movimento e emite/solicita STOP/zero lógico. Silêncio da câmera não pode impedir essa transição. Calcule o vencimento com soma checked ou compare idades sem overflow; jamais transforme falha aritmética em extensão da validade.

Cada evento usa um único `agora`. Antes de processar novas entregas nesse instante, o controle:
1. processa configuração inválida, troca de época e vencimento da ativa aplicáveis;
2. retira um lote das entradas disponíveis no início do evento;
3. processa as entregas desse lote em ordem crescente de ordinal (FIFO de publicação fixada por ordinal crescente e exclusivo atribuído na fila como metadado, não altera carimbo, época, formato GRAY8 ou fios de 1A), usando um só `agora`;
4. o que entrar depois do corte vai ao próximo evento, sem bloquear por lacunas de ordinal e sem ordenar novamente por timestamp/variante.

Uma entrega no mesmo instante não desfaz STOP já solicitado. Se a primeira for de outra época/envelope inválido/não fresca, não avança `M`; não rouba elegibilidade da próxima válida. Expirar ou revogar a ativa não reinicia `M`. Uma revogação ou expiração no lote mantém STOP pendente e NUNCA libera comando de movimento nesse mesmo evento, mesmo se outra entrega mais nova atualizar ativa/M; manter retomada sujeita a 1A/observação fresca/comando novo conforme o texto.

### 7.1 Tabela fechada de decisões

Após as transições prévias, aplique a primeira linha de entrega que corresponda. Enquanto houver configuração obrigatória inválida, a primeira linha bloqueia também a instalação de ativa e o avanço de `M` por entregas. Nas linhas de descarte, a ativa anterior só permanece apta enquanto **seu próprio** prazo e todas as outras condições permitirem; descarte não renova valor, prazo, autorização ou comando.

| Evento ou classe de entrega | Marcador `M` | Observação ativa | Atuação lógica |
| --- | --- | --- | --- |
| Configuração obrigatória inválida | Não avança | Limpa | Bloqueia e solicita STOP/zero. |
| Troca/reinício de fonte ativado | Vazio na nova época; não reutiliza o da anterior | Limpa; limpa também fila | Bloqueia e solicita STOP/zero. |
| Evento temporal com ativa em `idade >= IDADE_MAXIMA` | Não altera | Limpa | Bloqueia e solicita STOP/zero, inclusive sem entregas. |
| Envelope ausente/malformado, época inválida/alheia ou domínio não comparável | Não altera | Não substitui nem prorroga a anterior | Descarte; nenhuma nova permissão ou comando. |
| Época ativa e comparável, mas captura `> agora` | Não altera | Não substitui nem prorroga a anterior | Rejeita futuro sem saturar. |
| Época ativa, captura não futura, `M` preenchido e captura `= M` | Não altera | Não substitui nem prorroga a anterior | Descarta duplicata. |
| Época ativa, captura não futura, `M` preenchido e captura `< M` | Não altera | Não substitui nem prorroga a anterior | Descarta entrega atrás do marcador. |
| Época ativa, captura não futura, `M` vazio ou captura `> M`, mas idade `>= IDADE_MAXIMA` | Não altera | Descarta a amostra recebida sem perturbar uma ativa ainda fresca | Não renova; mantém bloqueio se a ativa já venceu. |
| Época ativa, captura `<= agora`, `M` vazio ou captura `> M`, idade `< IDADE_MAXIMA`, payload `Ausente`, `Ambigua` ou `Invalida` | Avança para captura, uniformemente para os três estados | Revoga/limpa | Bloqueia e solicita STOP/zero. |
| Mesmas condições temporais da linha anterior, payload `Valida` conforme contrato | Avança para captura | Pode instalar/atualizar com a nova observação | Apenas torna a observação apta; movimento exige demais condições e novo comando na retomada. |
| Lote com múltiplas entregas no mesmo `agora` ordenadas por ordinal FIFO: a primeira entrega elegível pela ordem FIFO avança `M` conforme seu payload (incluindo revogação); as subsequent entregas com mesmo timestamp são descartadas como duplicatas, sem avançar `M` nem renovar condições. Se a primeira for de outra época/envelope inválido/não fresca, `M` não é avançado e a próxima elegível na ordem FIFO é avaliada. | — | — | — |

Payload malformado num envelope novo e fresco é `Invalida` com motivo obrigatório. Não existe quinto estado nem tratamento permissivo de variante desconhecida. A validade temporal do envelope é decidida antes de usar seu payload.

Uma observação ativa é uma `Valida` temporalmente aceita; o marcador é o último carimbo novo e fresco aceito, **independentemente** do estado do payload. Por isso, uma entrega fresca `Ausente` também impede que uma `Valida` mais antiga volte a ser aceita. Descartes de envelope ou de amostra expirada não avançam o marcador.

Movimento exige simultaneamente observação ativa `Valida` e fresca, perfil válido, link operacional e autorização conforme 1A. Após perda, expiração, troca de fonte ou outro bloqueio, a retomada exige uma observação nova que passe pelo contrato e um **novo comando**; não reaproveita comando antigo. Receber `Valida` não cancela uma parada pendente nem rearma automaticamente o protocolo.

STOP/zero aqui é saída ou solicitação lógica do controle, não confirmação de emissão serial, rodas zeradas ou robô fisicamente imóvel. O frescor provisório de `200 ms` é distinto do orçamento C8 de emissão/rodas em 1D; não o redefine nem comprova seu cumprimento.

### 7.2 Exemplos temporais em papel

Com `IDADE_MAXIMA=200_000 µs` explicitamente na fixture e captura `1_000_000 µs`, as fronteiras são:

| `agora` em µs | Idade | Resultado temporal |
| --- | --- | --- |
| `1_199_000` | `199 ms` | Fresca; ainda depende de estado, ordem, perfil, link e autorização. |
| `1_200_000` | `200 ms` | Expirada no limite exato; limpa a ativa e solicita STOP/zero. |
| `1_201_000` | `201 ms` | Expirada; silêncio não conserva a ativa nem renova prazo. |

As sequências seguintes explicitam marcador, descartes e retomada:

- **Descarte sem renovação:** ativa de captura `1_000_000`, `M=1_000_000`. Em `agora=1_100_000`, duplicata `1_000_000`, entrega `999_999`, época alheia, envelope sem época e futuro `1_100_001` são descartados. `M` e captura da ativa permanecem `1_000_000`; o vencimento continua `1_200_000`.
- **Amostra expirada com ativa fresca:** em `agora=1_200_000`, ativa de captura `1_150_000` tem idade `50 ms` e `M=1_150_000`. Uma entrega de captura `1_000_000` já tem `200 ms` e também está atrás de `M`: é descartada sem tocar a ativa. Uma frente expirada maior que `M`, quando não há ativa, também não avança `M` nem instala observação.
- **Payload negativo novo:** ativa de captura `1_000_000`, `M=1_000_000`; em `agora=1_100_000` chega `Ambigua` com captura `1_050_000`. A idade é `50 ms`: avança `M=1_050_000`, limpa a ativa e solicita STOP. `Ausente` e `Invalida` têm o mesmo efeito temporal e de bloqueio.
- **Silêncio e entrega no mesmo instante:** ativa de captura `1_000_000` vence em `1_200_000`. O evento temporal limpa a ativa e solicita STOP antes de examinar uma nova `Valida` de captura `1_199_000` entregue nesse instante. Esta tem idade `1 ms` e pode atualizar ativa e `M`, mas não cancela STOP; retomada depende de link, autorização e novo comando.
- **Frente expirada tardia:** sem ativa e `M=900_000`, em `agora=1_200_000` chega `Valida` de captura `1_000_000`. Apesar de maior que `M`, está expirada: permanece sem ativa, `M=900_000`, sem retomada.

### Vetores de papel em §7.2

**Precondição comum:** São ensaios independentes com perfil válido e época ativa comum às entregas. `agora=1_100_000 µs`, `M=1_000_000 µs`, ativa `Valida` de captura `1_000_000 µs` (idade 100 ms sob `IDADE_MAXIMA=200_000 µs`); sem expiração/troca/STOP prévios no evento.

**Vector (a): mesmo carimbo e Ausente antes de Valida** — Em `agora=1_100_000`, duas entregas com o mesmo carimbo de captura `1_050_000` chegam simultaneamente: a primeira é `Ausente`, a segunda é `Valida`. Pela ordem FIFO de ordinal, a primeira (`Ausente`) avança `M=1_050_000`, limpa a ativa e solicita STOP. A segunda (`Valida`), tendo o mesmo timestamp, é descartada como duplicata conforme tabela, sem renovar. STOP permanece pendente.

**Vector (b): timestamps crescentes, payload revogador seguido de Valida no mesmo lote** — Em `agora=1_100_000`, duas entregas no mesmo lote com timestamps crescentes: a primeira é `Ausente` com captura `1_050_000`, a segunda é `Valida` com captura `1_075_000`. Pela ordem FIFO, a primeira (`Ausente`) avança `M=1_050_000`, limpa a ativa e solicita STOP (STOP pendente). A segunda (`Valida`) atualiza a ativa e `M` conforme a tabela (`M=1_075_000`), mas STOP permanece pendente e nenhum comando de movimento é liberado nesse mesmo evento — a retomada requer novo comando conforme 1A/observação fresca.

## 8. Parâmetros e integração

O perfil deve declarar limiar de confiança, ROI, `y_ref` e `IDADE_MAXIMA` válidos. Os defaults explícitos de fixture (`0,5` e `200_000 µs`) servem aos exemplos e testes de desktop, nunca substituem configuração ausente do perfil nem medição de bancada. Referência vertical e tolerâncias dos cenários devem ser compatibilizadas na integração com 1D, sem alterar suas métricas por inferência.

Os próximos passos integram este contrato nos pontos do plano:

| Item | Responsabilidade de integração |
| --- | --- |
| 2B/2C | Fixtures determinísticas, fonte falsa, relógio controlável e eventos temporais sem câmera ou serial real. |
| 3A | Validar layout, aplicar orientação antes da ROI e converter coordenadas locais para globais. |
| 3C | Produzir estado discriminado, geometria quantizada, confiança e ângulo opcional conforme este contrato. |
| 4A/4B | Consumir apenas `Valida` fresca; exercer sinal, bloqueio, expiração silenciosa e retomada sem comando antigo. |
| 1A/1D | Compatibilizar autorização, novo comando, métricas e orçamento C8 sem tratar documentos em revisão como normas adicionais. |
| 5A/5B | Implementar normalização única de replay e mapeamento monotônico do adaptador live. |
| 10A–10D | Confirmar no hardware o que depende de captura, transporte, atuação, montagem e pista. |

As tabelas e exemplos são especificações e checagens em papel, não resultados de teste executável ou físico. A validação de implementação deve cobrir layout exato, paridade, quantização, estados, ângulo ausente, épocas, replay, limites de idade e expiração no silêncio, somente com fixtures, mocks e relógio controlável antes da fase de hardware.
