# Fase 1A — Contrato USB V2

Referência normativa para quem implementa e revisa o codec, a sessão e a parada
do robô educacional OBR 2026. Define o perfil provisório de desktop compartilhado
por Pi e Mega PCB; não descreve firmware já implementado nem certifica parada
física. Transporte: USB serial, configuração inicial de 115200 baud.

Escopo: seguimento de linha, sem visão no fio, periféricos ou autoteste com
movimento. As decisões deste contrato concretizam a interface inicialmente aberta
em [Reestruturação](REESTRUTURACAO.md). Integram [1A, 2D, 4B, 5D e 6C do
plano](PLANO-10-FASES.md); nas fases 1–9 usam-se apenas dublês e relógios simulados.

## 1. Gramática e framing

### 1.1 Recepção incremental

Cada mensagem é conteúdo ASCII seguido de LF (`0A`), único terminador. O conteúdo
tem de 0 a 95 bytes; vazio é ignorado, sem resposta. Os únicos bytes de conteúdo
admissíveis são gráficos ASCII (`21`–`7E` hexadecimal), sujeitos ainda à gramática
fechada da seção 1.2: não há espaços, normalização, minúsculas ou extensões.
Tokens normativos são maiúsculos.

O parser tem os estados ACUMULAR, CR_PENDENTE e DESCARTAR:

- ACUMULAR guarda no máximo 95 bytes. LF entrega a linha completa e limpa o
  acumulador. CR (`0D`) muda para CR_PENDENTE, sem contar como conteúdo.
- CR_PENDENTE aceita exclusivamente LF: entrega o conteúdo e limpa o acumulador.
  Qualquer outro byte torna a linha inválida, inclusive outro CR.
- NUL, byte não gráfico fora do CR permitido, ou o 96º byte de conteúdo invalidam
  a linha. O parser limpa o acumulador e entra em DESCARTAR.
- DESCARTAR não acumula nem interpreta nenhum sufixo; somente LF retorna a
  ACUMULAR. Cada linha inválida produz **no máximo um** `V2,EVT,FRAMING`.
  A invalidação lógica ocorre na primeira falha; não espera LF.
- EOF, reset ou fronteira de conexão comprovada descartam qualquer fragmento,
  inclusive CR pendente. Fragmentos nunca são comandos.

CRLF é aceito, mas CR exclusivamente imediatamente antes do LF. CR não é dado
comum. NUL nunca é dado comum ou terminador no fio. Um buffer interno pode reservar
95 posições mais um NUL de implementação; isso não acrescenta um byte permitido.
Não existe parser de compatibilidade legado na V2. Em particular, a V2 **não**
reinicia a acumulação depois de overflow dentro da mesma linha.

### 1.2 Campos e mensagens fechadas

Na notação a seguir, aspas delimitam literais, `|` indica alternativas e os nomes
de campos não são transmitidos. Cada produção representa somente conteúdo; o
remetente acrescenta LF (ou CRLF). Não há campos opcionais. ACK de parada tem
duas produções explicitamente distintas, escolhidas pela existência de sessão.

| Campo | Linguagem e limite |
| --- | --- |
| `ID`, `SID` | Exatamente 16 caracteres `[0-9A-F]`; inteiro hexadecimal não nulo |
| `Q`, `G` | Decimal canônico de 1 a 4294967295, 1–10 dígitos, sem zeros iniciais |
| `V` | `0`, ou decimal de 1 a 1000, ou `-` seguido de decimal de 1 a 1000; 1–5 bytes |
| `T` | `CONFIRM|HEARTBEAT|RELEASE|ENABLE|DISABLE|MOVE|CLOSE` (máximo 9) |
| `P` | `STOP|E_STOP` (máximo 6) |
| `C` | `SESSION|SEQ|GEN|STATE|FORMAT|REPLAY|EXHAUSTED` (máximo 9) |
| `A` | `DISABLED|ARMED|RUNNING|LOCKED` (máximo 8) |
| `R` | `ERROR|STOP|E_STOP|LEASE_TIMEOUT|SESSION_TIMEOUT` (máximo 15) |

Pi → Mega, e nenhuma outra mensagem:

```text
"V2,OPEN," ID
"V2,CONFIRM," SID "," Q
"V2,HEARTBEAT," SID "," Q
"V2,RELEASE," SID "," Q "," G
"V2,ENABLE," SID "," Q "," G
"V2,DISABLE," SID "," Q
"V2,MOVE," SID "," Q "," G "," V ",0," V
"V2,CLOSE," SID "," Q
"V2," P "," ID
```

Mega → Pi, e nenhuma outra mensagem:

```text
"V2,OPENED," ID "," SID
"V2,ACK," T "," SID "," Q "," G
"V2,ACK0," P "," ID
"V2,ACKG," P "," ID "," SID "," G
"V2,ERR0,OPEN," ID "," C
"V2,ERR0," P "," ID "," C
"V2,ERR," T "," SID "," Q "," C
"V2,EVT,FRAMING"
"V2,EVT,FORMAT"
"V2,EVT,IDENTITY"
"V2,EVT," SID "," G "," A "," R
```

`OPENED` ecoa a **mesma tentativa ID** de OPEN; não é confirmação operacional.
ACK confirma aceitação lógica de `T`, correlacionada por `(T,SID,Q)`, e informa a
geração resultante `G`. ACK0 correlaciona `(P,ID)` quando não existe sessão; ACKG
correlaciona `(P,ID,SID)` quando existe, inclusive sessão ainda não confirmada, e
informa sua geração após parar. Pi conhece o ID global pendente mesmo sem sessão;
não precisa de link operacional para solicitar parada. ACKG não confirma handshake.
ERR/ERR0 rejeitam a requisição identificada e não confirmam ação aceita.

EVT é diagnóstico assíncrono, nunca ACK. EVT sem IDs não confirma requisição.
Somente um envelope completo com versão, tipo e campos de correlação canônicos
permite ERR: em MOVE, os campos finais podem estar errados, desde que o envelope
`SID,Q` seja inequívoco. Sem esse envelope, usa-se EVT FORMAT; falha de framing
usa EVT FRAMING, não ERR. Não se promete resposta correlacionada a lixo sem ID.
Os diagnósticos podem perder-se no transporte.

Não há PING, PONG, aliases de comandos, sentinelas de sessão, campos implícitos,
mensagens de visão ou outros comandos neste perfil V2.

### 1.3 Movimento e prova de comprimento

Em MOVE, os dois `V` são `vx` e `wz`, respectivamente; `vy` é literalmente `0`.
São inteiros por mil do limite lógico de cada componente, resolução de uma
unidade. `vx > 0` avança; `wz > 0` gira à direita/horário visto de cima.
`vy` é translação lateral, não giro. Rejeitam-se excesso de faixa, `+`, fração,
expoente, zero inicial, `-0` e campo vazio; não se satura valor inválido.

Comprimentos máximos de conteúdo, somando literais, campos e vírgulas:

| Família | Soma máxima em bytes |
| --- | --- |
| OPEN | `2+4+16+2 = 24` |
| CONFIRM/HEARTBEAT/DISABLE/CLOSE | `2+9+16+10+3 = 40` |
| ENABLE / RELEASE | `2+6+16+10+10+4 = 48` / `2+7+16+10+10+4 = 49` |
| MOVE | `2+4+16+10+10+5+1+5+7 = 60` |
| STOP/E_STOP | `2+6+16+2 = 26` |
| OPENED | `2+6+16+16+3 = 43` |
| ACK | `2+3+9+16+10+10+5 = 55` |
| ACK0 / ACKG | `2+4+6+16+3 = 31` / `2+4+6+16+16+10+5 = 59` |
| ERR0 | `2+4+6+16+9+4 = 41` |
| ERR | `2+3+9+16+10+9+5 = 54` |
| EVT sem IDs / com sessão | `2+3+8+2 = 15` / `2+3+16+10+8+15+5 = 59` |

Portanto a maior mensagem válida tem **60 bytes de conteúdo**, 61 com LF ou 62
com CRLF, abaixo de 95. Não se trata de largura de terminal. Os limites de
framing aceitam até 95 bytes, mas não tornam válida uma produção inexistente.

## 2. Estado, identidade e sessão

### 2.1 Identidades, sequência e geração

ID global do Pi identifica tanto tentativa OPEN quanto STOP/E_STOP. É inédito e
estritamente crescente para cada nova requisição dessas famílias, inclusive após
reset do Pi. SID é gerado pelo Mega a cada OPEN aceito e nunca reutilizado,
inclusive após reset. Um esquema admissível para cada origem é época monotônica
de boot de 32 bits seguida de contador de 32 bits, ambos sem wrap. A implementação
de persistência não é prescrita aqui; não se autoriza escrita em dispositivo.

O Mega compara ID com a marca global de requisições do Pi já consumidas e exige
`ID > marca`. A marca deve sobreviver aos resets do receptor para impedir replay
global; a origem deve preservar sua monotonicidade. Se não puder provar identidade
nova, continuidade da marca ou ausência de wrap, o sistema permanece travado e
não rearma; pode diagnosticar EVT IDENTITY. Não se substitui isso por timestamp
de parede ou contador volátil. A associação é a este par Pi–Mega, não a emissores
arbitrários; o protocolo não fornece autenticação criptográfica.

Cada SID começa com `G=1`. Dentro dele, CONFIRM usa `Q=1`; toda requisição de
sessão posterior exige `Q > último Q consumido`, estritamente, sem wrap. No Pi,
um único despachante serial escolhe a próxima requisição pela prioridade existente
e atribui `Q` às requisições de sessão em ordem real de despacho, somente quando
selecionadas para iniciar escrita (antes de serializar bytes dessa requisição);
nada recebe Q quando posto na fila, coalescido ou substituído antes de despacho.
Lacunas são permitidas; atrasados e duplicados são obrigatoriamente rejeitados.
Um envelope canônico da sessão corrente com Q maior consome Q mesmo se o comando
for rejeitado por geração, estado ou argumentos. Sessão errada não altera sua
marca Q. Essa regra de atribuição de Q articula-se com a política de prioridade e
escrita da §3.2, onde Q só é consumido em dispatch real e STOP/E_STOP usam ID
global sem consumir Q. ENABLE, MOVE e RELEASE comparam explicitamente
`G recebido == G corrente` no Mega; RELEASE anterior a uma nova trava não a libera.
CONFIRM usa Q=1; solicitações posteriores no mesmo SID são estritamente crescentes
e Q atribuído não é reutilizado, inclusive em escrita incerta; manter política de
falha já definida, sem retry. STOP/E_STOP continuam usando ID global, prioridade e
sem esperar ACK normal, não consomem Q.

Revogar autorização significa zerar as saídas lógicas, descartar MOVE e lease,
desabilitar (ou manter LOCKED) e incrementar G. ENABLE aceito também incrementa G,
iniciando outra autorização; o Pi precisa do ACK de ENABLE antes de gerar MOVE
nessa geração. Não há incremento com wrap: se faltar valor representável,
fecha-se a sessão e trava-se, sem aceitar rearme. IDs esgotados também impedem
nova sessão. Nenhum comando é retransmitido com o mesmo identificador.

### 2.2 Produto de estados e handshake

O estado é `(sessão, atuação)`: sessão AUSENTE, ABERTA ou OPERACIONAL; atuação
LOCKED, DISABLED, ARMED ou RUNNING. RUNNING exige sessão OPERACIONAL, autorização
vigente e lease ativo. Toda combinação não autorizada tem saída lógica zero.

No boot/reset: `(AUSENTE,LOCKED)`, saídas zero, nenhum lease ou comando herdado.
A trava fail-safe pós-reset é obrigatória mesmo que a trava anterior não tenha
persistência física. Não existe autoteste que mova neste marco.

O handshake ocorre nesta ordem:

1. Pi bloqueia movimento e envia OPEN com tentativa inédita. Mega aceita somente
   ID maior que a marca, consome-o, para e revoga a sessão anterior, cria SID novo
   com G=1 e Q ainda não consumido, e entra em ABERTA. Preserva LOCKED se travado;
   caso contrário fica DISABLED. Responde OPENED com ID e SID.
2. Pi aceita somente OPENED da tentativa pendente ainda dentro do prazo; envia
   CONFIRM com esse SID e Q=1. Mega aceita somente na sessão ABERTA correspondente,
   torna-a OPERACIONAL e inicia o relógio de sessão. Não habilita atuação.
3. Mega envia ACK de CONFIRM com SID, Q=1 e G corrente (1 se não houve revogação
   intermediária, por exemplo por STOP em ABERTA). Somente esse ACK tempestivo
   torna a sessão operacional para o Pi. ACK perdido deixa o Pi bloqueado:
   abandonar tentativa e iniciar novo OPEN, não repetir CONFIRM.

ABERTA nunca permite ENABLE/MOVE. Um novo OPEN para/desabilita, não libera E-stop.
CLOSE aceito responde ACK com a geração revogada e então fecha a sessão.
Expiração, fechamento, reset ou perda de conexão conhecida exigem novo handshake;
receber ENABLE na sessão antiga não restaura comunicação. Sem detecção de queda
pelo Mega, seus prazos locais continuam valendo. Porta aberta não é sessão.

### 2.3 Transições e regras padrão

Antes de processar uma mensagem, o Mega aplica os prazos vencidos da seção 3.
Entre comandos completos disponíveis no mesmo ciclo, E_STOP precede STOP e estes
precedem o restante; não se reordenam os demais. Bytes ainda não completados não
podem ser interpretados como parada.

As regras a seguir são totais com os padrões de rejeição da última linha:

| Entrada aceita | Pré-condição | Transição e resposta |
| --- | --- | --- |
| E_STOP com ID novo | Parser ativo, qualquer sessão/atuação | Zero, revoga G se houver sessão, LOCKED; ACK0 ou ACKG depois disso |
| STOP com ID novo | Parser ativo, qualquer sessão/atuação | Zero, revoga G se houver sessão; DISABLED salvo LOCKED preservado; ACK0 ou ACKG depois disso |
| RELEASE | Sessão OPERACIONAL, Q novo, G igual, LOCKED, liberação explicitamente autorizada pelo Pi | Revoga G, DISABLED, zero; ACK com G novo |
| ENABLE | Sessão OPERACIONAL, Q novo, G igual, DISABLED | Incrementa G, ARMED, zero e sem lease; ACK com G novo |
| MOVE | Sessão OPERACIONAL, Q novo, G igual, ARMED ou RUNNING, argumentos válidos | Aplica novo comando lógico, RUNNING; inicia/renova lease; ACK com G corrente |
| DISABLE | Sessão OPERACIONAL, Q novo, qualquer atuação | Revoga G, zero, DISABLED salvo LOCKED; ACK com G novo |
| HEARTBEAT | Sessão OPERACIONAL, Q novo, qualquer atuação | Renova apenas prazo de sessão; ACK com G corrente |
| CLOSE | Sessão OPERACIONAL, Q novo | Revoga G, zero, preserva LOCKED ou DISABLED; ACK e sessão AUSENTE |
| OPEN / CONFIRM | Conforme seção 2.2 | Conforme handshake, nunca movimento |
| Qualquer outra entrada não vazia | Inclui erro de framing, sintaxe, SID, Q, G ou estado | Rejeita, zero e revoga G da sessão existente, preserva LOCKED; não renova prazo algum |

No Pi, framing/sintaxe inválidos recebidos ou ERR da requisição corrente bloqueiam
movimentos e solicitam STOP; não renovam prazos. Eventos de lease/erro da sessão
corrente bloqueiam a autorização, mas não fecham por si a sessão; evento de
expiração de sessão a fecha também no Pi. Respostas sem pendência correspondente
são ignoradas como confirmação e nunca renovam os relógios. Não se responde a
ACK/ERR/EVT com ACK, evitando ciclos de diagnósticos entre os dois lados.

Para tornar rejeições no Mega determinísticas, validar nesta ordem: framing; envelope;
SID existente (`SESSION`); Q estritamente novo (`SEQ`, consumindo-o se novo);
produção e argumentos completos (`FORMAT`); G quando exigida (`GEN`); fase de
sessão e atuação (`STATE`). CONFIRM exige ABERTA e Q=1; os demais T exigem
OPERACIONAL. Falha de identidade comprovável impede aceite (`EXHAUSTED` quando
identificável, EVT IDENTITY caso contrário). Em OPEN/STOP/E_STOP, envelope válido
precede comparação da marca global (`REPLAY`); ID novo é consumido no aceite.
Se uma transição exigiria G acima do máximo, fecha/trava sem ACK de sucesso;
emite ERR EXHAUSTED quando houver envelope identificável. Q máximo pode ser
consumido, mas não há Q novo representável depois dele: o Pi bloqueia, solicita
parada global e inicia outro OPEN, sem tentar avançar Q ou reusar o máximo.
Essas falhas nunca autorizam wrap.

Na rejeição, sessão e prazo de sessão permanecem como estavam, salvo se já
expirados. Lease é cancelado. Emite ERR correlacionado quando possível, ou EVT
FORMAT/FRAMING; se há sessão, emite também EVT de estado com razão ERROR e G novo.
Assim até um erro de sessão antiga não pode virar movimento. Para STOP/E_STOP
com ID repetido/atrasado, não se aceita a requisição nem se envia ACK; a ação
fail-safe de rejeição zera/revoga, e E_STOP ainda mantém/impõe LOCKED. Retorna
ERR0 REPLAY quando identificável. Não atualizar a marca com ID menor.

RELEASE é a única transição que sai de LOCKED e somente para DISABLED. O Pi
exige autorização explícita de liberação, não a deduz de reconexão ou visão.
STOP, DISABLE, OPEN, expiração e reboot nunca liberam a trava. ENABLE repetido
em ARMED/RUNNING é erro, não reabilitação tácita. Apenas MOVE novo elegível após
ENABLE é gatilho de aplicação de movimento. MOVE com todos os componentes zero
também tem lease, mas significa somente zero lógico.

O Pi, e **apenas o Pi**, verifica linha válida, quadro fresco e sua sessão
operacional antes de ENABLE e antes de cada MOVE, inclusive ao retirar da fila.
O critério de frescor pertence ao contrato de visão/4B, não a campos USB.
O Mega verifica SID, Q, G, estado e relógios locais; não infere validade visual.
Perda de aptidão no Pi bloqueia movimentos e solicita STOP, sem aguardar ACK.

## 3. Relógios e parada

### 3.1 Prazos independentes

Todos os relógios são monotônicos locais; não há timestamp compartilhado no fio.
Todo vencimento usa `decorrido >= prazo` e é tratado **antes** da mensagem no
empate, inclusive ACK no Pi. Relógios não dependem de sucesso de escrita remota.

| Prazo do perfil desktop | Início/renovação e efeito |
| --- | --- |
| Heartbeat Pi nominal 100 ms | Após ACK de CONFIRM; publica HEARTBEAT com SID/Q novos, mesmo sem MOVE |
| Sessão Mega 400 ms | Desde CONFIRM aceito; somente HEARTBEAT atual aceito renova. Ao vencer: zero, revoga G, fecha sessão, EVT SESSION_TIMEOUT com SID anterior |
| Lease Mega 150 ms | Desde último MOVE aceito; HEARTBEAT jamais renova. Ao vencer: zero, revoga G, desabilita, EVT LEASE_TIMEOUT; sessão permanece se não expirada |
| ACK Pi 200 ms | Desde início da escrita de cada requisição, incluindo OPEN (espera OPENED). Ao vencer: bloqueia, abandona pendências, invalida sessão local e solicita STOP; novo handshake necessário |
| Publicação MOVE Pi até 50 ms | Enquanto apto e autorizado, intervalo entre novos comandos publicados não pode exceder 50 ms. Não é taxa máxima nem garantia de entrega |
| Escrita Pi 20 ms | Desde início de uma escrita; conclusão em `>=20 ms` já é falha local/incerta, conforme seção 3.2 |

Antes do primeiro MOVE não há lease: ARMED fica com zero lógico, protegido pelo
prazo de sessão. Se somente lease vencer, mantém-se sessão operacional: Pi obtém
G corrente por EVT ou ACK de HEARTBEAT, reavalia aptidão, envia novo ENABLE com
essa G e só após seu ACK envia MOVE novo. Não é obrigatório novo handshake.
Se a sessão vencer, nenhum HEARTBEAT ou ENABLE atrasado a reabre.

Quando ambos os prazos Mega vencem no mesmo instante, a expiração de sessão
domina: uma revogação, zero, fechamento, um EVT SESSION_TIMEOUT; não emitir outra
transição de lease. LOCKED é preservado. MOVE chegando exatamente aos 150 ms
não renova lease: primeiro desabilita/revoga, depois rejeita o MOVE antigo.
HEARTBEAT chegando exatamente aos 400 ms não renova sessão já fechada.

Nenhum OPEN, MOVE, STOP, DISABLE, RELEASE, ENABLE, CLOSE, erro ou diagnóstico
renova o prazo de sessão. Apenas MOVE aceito renova lease; rejeição cancela-o.
Não se adia vencimento para transmitir EVT ou ACK. Um ACK antigo nunca restaura
estado nem satisfaz outra pendência; Pi compara tipo, ID/SID/Q e prazo.
Mesmo entre respostas tempestivas, o Pi nunca reduz G conhecida para o mesmo
SID. ACK de geração anterior pode encerrar somente sua pendência, nunca habilitar
ou criar MOVE; após bloqueio local, nenhum ACK pendente o desfaz.

### 3.2 Escalonamento e escrita incerta

No Pi a prioridade é **emergência > STOP > restante**. Na solicitação de parada,
bloqueia imediatamente novos movimentos, descarta comandos ainda não escritos
e invalida as pendências normais de ACK; respostas posteriores não rearmam.
E_STOP substitui STOP ainda não escrito, nunca o contrário.

Há no máximo uma escrita de linha em curso; bytes de linhas diferentes nunca
são intercalados. Uma escrita já iniciada pode terminar antes dos 20 ms; em
seguida a parada usa ID global novo sem aguardar ACK normal. Não se retenta MOVE.
Uma linha já aceita pelo Mega antes da parada pode ter produzido saída lógica;
prioridade de fila não desfaz bytes/ações anteriores.

Na operação normal, ACKs de MOVE/HEARTBEAT podem ficar pendentes sem bloquear
novas publicações/escritas; cada um é rastreado por sua tupla e por seu prazo
próprio. A fila não escrita mantém somente o MOVE mais recente, e não atrasa
HEARTBEAT devido ou parada. ENABLE e CONFIRM exigem seus ACKs antes da etapa
dependente. Q é atribuído unicamente quando o despachante seleciona a requisição
para escrita — nunca quando posta na fila, coalescida ou substituída antes do
dispatch. Se não puder cumprir publicação/heartbeat, ou faltar capacidade para
rastrear pendências, o Pi perde aptidão e solicita STOP, em vez de acumular MOVE.
CONFIRM usa Q=1; solicitações posteriores no mesmo SID são estritamente crescentes
e Q atribuído não é reutilizado, inclusive em escrita incerta; manter política de
falha já definida, sem retry.

**Prioridade e escalonamento:** emergência > STOP > restante. Na solicitação de
parada, bloqueia imediatamente novos movimentos, descarta comandos ainda não escritos
e invalida as pendências normais de ACK; respostas posteriores não rearmam.
E_STOP substitui STOP ainda não escrito, nunca o contrário. STOP/E_STOP continuam
usando ID global, prioridade e sem esperar ACK normal, não consomem Q. Isso
articula-se com a regra de §2.1 onde Q só é consumido em dispatch real.

**Política única para escrita parcial/incerta:** abandonar a conexão e todos os
comandos pendentes; não enviar mais bytes nela, nem mesmo LF isolado ou uma nova
linha de STOP concatenável. Não completar nem retransmitir a linha incerta.
Só reabrir tráfego após comprovar uma fronteira de transporte que descarte os
fragmentos e bytes retidos de **ambos** os lados, inclusive parser remoto e
filas do transporte; mera reabertura da porta ou espera de 400 ms não prova isso.
Na falta dessa prova, permanecer bloqueado, sem tentar ressincronização em banda.
Após fronteira comprovada, usar novo OPEN/SID e o handshake completo; se houve
reset, permanece LOCKED até RELEASE autorizado. Isso não prescreve procedimento
de reset ou operação física de dispositivo.

Essa política nunca acrescenta terminador ao MOVE parcial. Não pode impedir que
uma linha inteira já entregue antes da falha tenha sido aceita: escrita local
concluída não prova entrega, e escrita incerta não prova ausência de entrega.
Perda silenciosa é possível; sem mais tráfego válido, lease e sessão cortam
localmente no Mega. Os 20 ms limitam somente a decisão local do Pi, **não** a
latência USB, a execução remota ou a distância/tempo de parada física.

O Mega zera logicamente e invalida autorização **antes** de ACK de STOP/E_STOP.
Isso não confirma velocidade zero, frenagem, latência real ou integridade do
hardware. Sem parser ativo, nem mesmo aceitação de parada pelo fio é garantida.

## 4. Vetores documentais compartilhados

Estes são resultados esperados para 2D, não testes executáveis ou acionamento de
motores. `\n`, `\r` e `\0` representam bytes LF, CR e NUL; não caracteres literais.
As repetições indicadas em prosa servem apenas à contagem de framing.

### 4.1 Codec e limites

Os casos de codec não pressupõem sessão nem prometem ACK ou ação:

| Entrada | Resultado do codec |
| --- | --- |
| `V2,MOVE,0000000100000001,4,3,180,0,20\n` | Produção MOVE válida: 37 bytes de conteúdo, 38 com LF |
| A mesma linha com CRLF | Mesma produção, 39 bytes no fio |
| Fragmentos `V2,MO` e `VE,0000000100000001,4,3,180,0,20\n` | Uma produção, nenhuma antes do LF |
| `\n` ou `\r\n` | Vazio ignorado |
| 95 bytes `A` e LF | Framing íntegro; gramática inválida → EVT FORMAT |
| 95 bytes `A`, CR e LF | Framing íntegro; CR não conta; gramática inválida |
| 96 bytes `A`, depois outro sufixo e LF | DESCARTAR desde o 96º; no máximo um EVT FRAMING; nenhum comando do sufixo |
| `V2,\0STOP\n`, CR seguido de `X`, ou byte não ASCII | Linha inválida, descartar até LF, EVT FRAMING no máximo uma vez |
| Fragmento MOVE sem LF seguido de EOF/reset | Descartado, nenhuma mensagem |

No envelope MOVE da primeira linha, trocar `180` por `-1000` ou `1000` é
numericamente válido; `1001`, `+1`, `01`, `-0`, `1.0`, `1E2` e vazio são
inválidos. Trocar o `0` lateral por `1` ou acrescentar argumento é inválido.
Um envelope recuperável produz ERR MOVE com o mesmo SID/Q, não ACK.

### 4.2 Fluxo inicial e correlação

Fase inicial: Mega recém-iniciado `(AUSENTE,LOCKED)`, identidades/épocas
comprovadas; marca global anterior do Pi menor que `0000000100000001`.
As linhas seguintes incluem LF implícito e ocorrem antes dos respectivos prazos:

```text
Pi    V2,OPEN,0000000100000001
Mega  V2,OPENED,0000000100000001,0000000100000001
Pi    V2,CONFIRM,0000000100000001,1
Mega  V2,ACK,CONFIRM,0000000100000001,1,1
Pi    V2,RELEASE,0000000100000001,2,1
Mega  V2,ACK,RELEASE,0000000100000001,2,2
Pi    V2,ENABLE,0000000100000001,3,2
Mega  V2,ACK,ENABLE,0000000100000001,3,3
Pi    V2,MOVE,0000000100000001,4,3,180,0,20
Mega  V2,ACK,MOVE,0000000100000001,4,3
Pi    V2,HEARTBEAT,0000000100000001,5
Mega  V2,ACK,HEARTBEAT,0000000100000001,5,3
```

RELEASE pressupõe autorização explícita; ENABLE/MOVE pressupõem aptidão visual
no Pi. Igualdade numérica entre tentativa e SID é permitida por serem domínios
distintos, não implica identidade de significado. OPENED com outra tentativa,
ACK com outro tipo/Q/SID ou EVT FRAMING não confirma nenhuma dessas requisições.

### 4.3 Relógios, parada e sessão antiga

Cada caso parte de sua própria fase inicial; não são continuação uns dos outros:

| Fase inicial e entrada | Comparação e resultado esperado |
| --- | --- |
| OPERACIONAL/ARMED, G=3, nenhum MOVE; HEARTBEAT atual a cada 100 ms | Não existe lease; permanece zero, HEARTBEAT não cria MOVE |
| OPERACIONAL/RUNNING, G=3, último MOVE em t=0; HEARTBEAT em t=100 | Em t=150, `150>=150`: revoga para G=4, DISABLED, EVT LEASE_TIMEOUT; sessão ainda operacional |
| Mesmo caso; MOVE com G=3 chega em t=150 | Prazo primeiro, depois ERR GEN e nova revogação para G=5; nada se move; ACK HEARTBEAT pode informar G=5 para nova autorização |
| CONFIRM em t=0, nenhum HEARTBEAT; MOVE aceito em t=250 | Em t=400 ambos vencem: sessão fecha, revoga uma vez, EVT SESSION_TIMEOUT, não EVT de lease |
| Sessão sem heartbeat desde t=0; HEARTBEAT chega em t=400 | `400>=400`: fecha antes de processar; ERR SESSION; novo handshake |
| Pi iniciou requisição em t=0; ACK correto chega em t=200 | `200>=200`: Pi expira primeiro, bloqueia e solicita STOP; ACK não vence deadline |
| OPERACIONAL/RUNNING, SID `0000000100000001`, G=3; STOP com ID `0000000100000002` | Zero/revoga G=4 antes de `V2,ACKG,STOP,0000000100000002,0000000100000001,4`; MOVE atrasado G=3 rejeitado |
| AUSENTE/LOCKED, marca menor; E_STOP ID `0000000100000002` | Aceito sem sessão: zero/trava antes de `V2,ACK0,E_STOP,0000000100000002` |
| Q consumido=5; chega MOVE da sessão com Q=4 ou Q=5 | ERR SEQ, zero/revoga; não renova relógios; duplicado não é repetido |
| LOCKED após E_STOP, G=4; RELEASE anterior com Q novo e G=3 | ERR GEN, mantém LOCKED e revoga G=5; só RELEASE novo com geração vigente pode liberar |
| Após STOP, Pi solicita E_STOP antes de iniciar escrita de STOP | Descarta STOP não escrito, emite E_STOP com outro ID inédito; nenhum MOVE novo |
| Reset após sessão anterior | AUSENTE/LOCKED, zero; época Mega nova, próximo SID por exemplo `0000000200000001`; SID anterior rejeitado, nunca rearma |
| Nova sessão após OPEN inédito | Para/desabilita, mantém eventual LOCKED; MOVE de SID anterior produz ERR SESSION, não afeta prazos por renovação |
| Escrita parcial/incerta | Nenhum LF de reparo ou retry MOVE; bloqueado até fronteira comprovada, então novo handshake |

### 4.4 Vetor documental 2D — cenário de prioridade e Q atípico

Cenário editorial com cronologia explícita, sem protocolos novos.

Em dublê, `t` é tempo lógico do ensaio em ms; cada linha completa do Pi é entregue e o ACK correspondente volta no instante declarado, escrita acaba antes de 20 ms (zero latência é simplificação do dublê, não garantia física). Inicial AUSENTE/LOCKED, tentativa e SID novos `0000000100000001`; Pi tem liberação autorizada e fica apto para ENABLE/MOVE conforme 1B; nenhum MOVE anterior.

t=0 Pi `V2,OPEN,0000000100000001` → Mega `V2,OPENED,0000000100000001,0000000100000001`.
t=10 `V2,CONFIRM,0000000100000001,1` → `V2,ACK,CONFIRM,0000000100000001,1,1`.
t=96 `V2,RELEASE,0000000100000001,2,1` → `V2,ACK,RELEASE,0000000100000001,2,2` (DISABLED).
t=100 `V2,ENABLE,0000000100000001,3,2` → `V2,ACK,ENABLE,0000000100000001,3,3` (ARMED, G=3, saída zero, nenhum lease).
t=108 apenas intenção interna MOVE `(vx=100,vy=0,wz=50)` entra na fila, SEM Q E SEM FRAME; t=109 outra intenção interna `(vx=200,vy=0,wz=30)` substitui primeira, AMBAS sem Q. No roteiro o despachante só volta a escolher para escrita em t=110.
heartbeat devido 100ms após CONFIRM ACK vence sobre intenção sem Q, vai `V2,HEARTBEAT,0000000100000001,4` → `V2,ACK,HEARTBEAT,0000000100000001,4,3` e renova sessão, sem lease.
t=111 sai no fio apenas o MOVE novo `V2,MOVE,0000000100000001,5,3,200,0,30` → `V2,ACK,MOVE,0000000100000001,5,3`; aqui começa o lease de 150ms (venceria em 261ms sem novo MOVE). Timer de sessão começou em 10ms/400ms e foi renovado em 110ms, sem expiração; ACKs recebem dentro de 200ms e escritas antes de 20ms; janelas de tempos são apenas para este vetor, não prosseguimento de toda sessão.

As linhas transmitidas terminam em LF. As intenções internas de 108 ms e 109 ms não são mensagens no fio; somente a mais recente recebe Q=5 quando despachada, depois do HEARTBEAT com Q=4. A intenção descartada não consome Q nem gera resposta.

| Pi → Mega (conteúdo) | Mega → Pi (conteúdo) |
| --- | --- |
| `V2,OPEN,0000000100000001` | `V2,OPENED,0000000100000001,0000000100000001` |
| `V2,CONFIRM,0000000100000001,1` | `V2,ACK,CONFIRM,0000000100000001,1,1` |
| `V2,RELEASE,0000000100000001,2,1` | `V2,ACK,RELEASE,0000000100000001,2,2` |
| `V2,ENABLE,0000000100000001,3,2` | `V2,ACK,ENABLE,0000000100000001,3,3` |
| intenções t108/109 sem Q, fora da gramática | — |
| `V2,HEARTBEAT,0000000100000001,4` | `V2,ACK,HEARTBEAT,0000000100000001,4,3` |
| `V2,MOVE,0000000100000001,5,3,200,0,30` | `V2,ACK,MOVE,0000000100000001,5,3` |

## 5. Fatos primários do legado

Esta seção é histórica, **não** gramática ou compatibilidade V2. As fontes são
arquivos reais do checkout irmão:
[sketch Mega PCB](../../obr-robot-legacy/arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino),
[transporte Pi](../../obr-robot-legacy/raspberry/communication.py) e
[testes de serial](../../obr-robot-legacy/raspberry/tests/test_serial_protocol.py).
As linhas citadas referem-se a esse checkout.

| Fato legado verificado | Fonte primária |
| --- | --- |
| 115200 baud; USB Serial e UART Serial1 | Sketch 83, 697–698; `communication.py` 22 |
| MOVE procura três separadores e chama `toFloat()` nas três substrings; não valida inteiro canônico nem toda a linguagem numérica V2 | Sketch 586–605, especialmente 592–599 |
| PING renova watchdog e responde somente PONG, não OK | Sketch 632–635 |
| HEARTBEAT responde OK | Sketch 638–641 |
| Capacidade 96 posições: 95 bytes mais NUL; LF processa acumulado não vazio | Sketch 160–164, 679–685 |
| Overflow zera comprimento, emite ERROR e volta a acumular os bytes seguintes da mesma linha; o sufixo pode ser interpretado ao próximo LF | Sketch 687–692; não há estado DESCARTAR |
| CR é ignorado em qualquer posição, não só antes do LF | Sketch 676–678 |
| Pi usa `strip().upper()` somente para classificar/priorizar; enfileira texto original e transmite `(command + "\n").encode("utf-8")` | `communication.py` 53–74, 198 |
| Falha de escrita pode reenfileirar o comando, inclusive MOVE | `communication.py` 201–207 |
| Renovam `g_lastCommandMs`: MOVE, HEARTBEAT, PING, GRAB, RELEASE, CAL,OFF | Sketch 396–398, 502, 602, 610, 617, 633, 639 |
| STOP/SERVO/SENSOR não renovam esse watchdog | Sketch 563–571, 622–630, 644–668 |
| Watchdog Mega usa `>1000 ms`, não o perfil V2; não roda durante autoteste e tem ramo próprio de calibração | Sketch 73, 451–467, 711–713 |
| Pi tem heartbeat default 1 s e timeout de silêncio 2,5 s; ao vencer solicita STOP | `communication.py` 22, 106–110, 238–265 |
| READY vem após iniciar autoteste, antes de BOOT_TEST_DONE; não libera movimento | Sketch 328–380, 699–705 |
| STOP durante autoteste responde BOOT_TEST_BUSY; E-stop legado o interrompe e trava | Sketch 546–554, 563–578 |
| Fila remove MOVE antigo; STOP/emergência limpam pendentes; testes não comprovam reconexão física | `communication.py` 56–71; `test_serial_protocol.py` 12–37 |
| GRAB/RELEASE, SERVO, SENSOR e CAL existem no legado e ficam fora deste marco V2 | Sketch 482–538, 608–630, 644–668 |

Também são referências [AGENTS da raiz](../../AGENTS.md), em particular a nota
de autoteste, e [as referências de migração](REESTRUTURACAO.md#referências-e-pendências).
O comportamento permissivo/overflow do legado não é requisito de preservação.

## 6. Pendências de implementação e verificação física

As decisões normativas já estão fixadas neste perfil; os itens seguintes não
reabrem como opcionais sequência, geração, handshake, rejeição ou trava:

- Implementar codec e vetores comuns (2D/5C/6A), sessão e filas (5D), estados e
  relógios locais (4B/6C), incluindo fronteira comprovável de transporte e
  identidades/marcas persistentes sem wrap. Sem prova, não rearma.
- Verificar futuramente com dublês os limites exatos, fragmentação, prioridades,
  deadlines empatados, ACKs atrasados, perda silenciosa, reset e sessões antigas.
  Os vetores desta referência são documentais, não resultados de execução.
- Calibrar posteriormente o perfil temporal e a conversão por mil para saídas
  limitadas, com polaridade/pinagem da referência 1C. Faixa, sinais e rejeição
  numérica aqui definidos não são pendências de decisão.
- Confirmar somente nas fases físicas apropriadas baudrate/cabo, retenção de
  buffers e resets reais, latência, corte local, direção, inércia e parada física.
  Nenhum ACK USB substitui essa verificação ou revisão humana do contrato.

Próxima entrega: transformar a seção 4 em dados compartilhados de 2D e confrontar
Pi/Mega contra as mesmas transições e relógios simulados, sem operar hardware.
