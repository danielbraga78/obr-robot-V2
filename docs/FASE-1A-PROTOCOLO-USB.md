# Fase 1A — Contrato de Protocolo USB (V2)

**Projeto:** Robô OBR 2026 — `obr-robot-V2/`  
**Autor:** subagent-documentacao (subagente de documentação)  
**Escopo:** Exclusivamente Markdown. Sem Rust, configuração, commits, builds, instalações ou dispositivos.  
**Status:** Proposta de contrato para codec, sessão e futuros vetores de protocolo entre o Raspberry Pi (V2) e o Mega 2560 com PCB (V2), sobre cabo USB serial.

---

## 1. Escopo e fontes

Este documento especifica a **Fase 1A — Protocolo USB** do `PLANO-10-FASES.md`: enquadramento, unidades de movimento, confirmação, heartbeat, parada e rearme. Parte do serial textual a 115200 baud do legado como ponto de partida e registra o que a V2 precisa aceitar.

Fontes legadas lidas (apenas leitura; nenhuma alteração):

- `obr-robot-legacy/raspberry/communication.py` — transporte serial do Pi (SerialTransport).
- `obr-robot-legacy/raspberry/tests/test_serial_protocol.py` — testes de comportamento do transporte.
- `obr-robot-legacy/arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` — sketch do Mega PCB (parser de comandos, watchdog, autoteste de boot).
- `AGENTS.md` — regras do projeto e referências de migração.
- `docs/REESTRUTURACAO.md` — decisões confirmadas e pendências da interface Pi–Mega.
- `docs/PLANO-10-FASES.md` — definição da Fase 1A.

Não houve leitura de documentos irmãos parciais de outras fases. Nenhum deles foi editado.

---

## 2. O que o legado realmente aceita (fatos verificados, com citações)

Esta seção registra **somente** comportamento observável nas fontes legadas citadas. Nada aqui declara compatibilidade da V2 com o legado; serve como base de comparação.

| Item | Comportamento legado | Fonte (caminho:linha) |
|------|----------------------|-----------------------|
| Taxa de baud | 115200 baud, default do transporte | `communication.py:22` (`baudrate: int = 115200`) |
| Taxa de baud | `Serial.begin(115200)` e `Serial1.begin(115200)` | `robot_mega_pcb.ino:697-698` |
| Taxa de baud | `kSerialBaudrate = 115200` | `robot_mega_pcb.ino:83` |
| Enquadramento | Linhas de texto ASCII terminadas por `\n` | `communication.py:198` envia `(command + "\n")`; `robot_mega_pcb.ino:679-686` trata `\n` como fim de linha |
| Carriage return | `\r` é ignorado (não encerra linha, é descartado) | `robot_mega_pcb.ino:676-678` (`if (value == '\r') { continue; }`) |
| Capacidade de linha | Máximo 96 caracteres por linha; excedente zera a linha e emite `ERROR` | `robot_mega_pcb.ino:160-161` (`kSerialLineCapacity = 96`); `robot_mega_pcb.ino:687-690` |
| Comando de movimento | `MOVE,vx,vy,wz` (três floats separados por vírgula) | `robot_mega_pcb.ino:586-606` |
| Comando de parada | `STOP` | `robot_mega_pcb.ino:563-571` |
| Parada de emergência | `EMERGENCY STOP` ou `EMERGENCY_STOP` | `robot_mega_pcb.ino:546-554` |
| Liberação de emergência | `EMERGENCY RELEASE` ou `EMERGENCY_RELEASE` | `robot_mega_pcb.ino:556-561` |
| Heartbeat / keepalive | `HEARTBEAT` do Pi para o Mega | `communication.py:109` (`send_command("HEARTBEAT")`); `robot_mega_pcb.ino:638-642` |
| Ping | `PING` → `PONG` | `robot_mega_pcb.ino:632-636` |
| Garra | `GRAB` / `RELEASE` | `robot_mega_pcb.ino:608-620` |
| Servo | `SERVO,<angulo>` | `robot_mega_pcb.ino:622-630` |
| Sensor ultrassom | `SENSOR,ULTRASONIC,ON|OFF` | `robot_mega_pcb.ino:644-668` |
| Calibração | `CAL`, `CAL,ON|OFF`, `CAL,<m>,<duty>` | `robot_mega_pcb.ino:482-538` |
| Resposta OK | `OK` para MOVE válido, STOP, HEARTBEAT, SERVO, PING, SENSOR | `robot_mega_pcb.ino:603, 569, 641, 628, 635, 656/664` |
| Resposta ERROR | `ERROR` para comando desconhecido ou parâmetros inválidos | `robot_mega_pcb.ino:670`; linha longa `robot_mega_pcb.ino:689` |
| Resposta emergência travada | `EMERGENCY_LOCKED` | `robot_mega_pcb.ino:552, 589` |
| Resposta emergência liberada | `EMERGENCY_RELEASED` | `robot_mega_pcb.ino:560` |
| Resposta PONG | `PONG` | `robot_mega_pcb.ino:635` |
| Resposta captura/libera bola | `BALL_CAPTURED` / `BALL_DROPPED` | `robot_mega_pcb.ino:611, 619` |
| Resposta calibration table | `CAL_TABLE ...` | `robot_mega_pcb.ino:470-479` |
| Resposta calibration run | `CAL_RUN <m>,<duty>` | `robot_mega_pcb.ino:533-536` |
| Resposta calibration on/off | `CAL_ON` / `CAL_OFF` | `robot_mega_pcb.ino:495, 503` |
| Resposta boot started | `BOOT_TEST_STARTED` nas duas portas | `robot_mega_pcb.ino:334-335` |
| Resposta boot done | `BOOT_TEST_DONE` nas duas portas | `robot_mega_pcb.ino:379-380` |
| Resposta READY | `READY` nas duas portas ao final de `setup()` | `robot_mega_pcb.ino:704-705` |
| Watchdog Mega | `kWatchdogTimeoutMs = 1000` ms; silêncio > 1 s para movimento zera saída e imprime `WATCHDOG` | `robot_mega_pcb.ino:73, 463-467` |
| Watchdog Mega suspenso | Durante autoteste de boot (`loop:711` salta `handleWatchdog`) e durante `calibrationMode` (`handleWatchdog:452-462`) | `robot_mega_pcb.ino:711, 452-462` |
| Watchdog Mega rearme | `resetWatchdog()` atualiza `g_lastCommandMs`; chamado em MOVE, HEARTBEAT, PING, GRAB, RELEASE, CAL,OFF | `robot_mega_pcb.ino:396-398, 602, 633, 639, 610, 617, 502` |
| Watchdog do Pi | `SerialTransport._check_watchdog`: silêncio > `heartbeat_timeout` emite `WATCHDOG` e envia `STOP` | `communication.py:238-265` |
| Heartbeat do Pi | Enviado a cada `heartbeat_interval` (default 1.0 s) | `communication.py:106-110` |
| Timeouts default do Pi | `heartbeat_interval=1.0`, `heartbeat_timeout=2.5` | `communication.py:22` |
| MOVE substitui MOVE pendente | Fila do Pi: novo MOVE remove MOVE anteriores | `test_serial_protocol.py:12-19` |
| STOP limpa fila | `STOP` remove todos os comandos pendentes | `test_serial_protocol.py:21-28` |
| EMERGENCY_STOP preempção | Remove todos os comandos pendentes | `test_serial_protocol.py:30-37` |
| STOP durante autoteste | Responde `BOOT_TEST_BUSY` e não para | `robot_mega_pcb.ino:563-566` |
| Qualquer comando durante autoteste | `MOVE,`, `CAL`, `GRAB`, `RELEASE`, `SERVO,` respondem `BOOT_TEST_BUSY` | `robot_mega_pcb.ino:573-578` |
| EMERGENCY_STOP durante autoteste | Interrompe autoteste, ativa `g_safetyStopActive`, trava movimento, responde `EMERGENCY_LOCKED` | `robot_mega_pcb.ino:546-554` |
| READY no boot | Impresso antes de `BOOT_TEST_DONE`; **não indica fim do autoteste** | `robot_mega_pcb.ino:704-705` vs `379-380`; `AGENTS.md:9` |
| Porta ativa | `g_activeControlPort` aponta para a Stream que enviou o comando; respostas vão para essa porta | `robot_mega_pcb.ino:541, 165-166` |
| Duas portas serial | `Serial` (USB) e `Serial1` (UART), ambas a 115200 | `robot_mega_pcb.ino:697-698` |
| Comando vazio | Ignorado pelo transporte do Pi (`send_command` retorna se vazio) | `communication.py:54-55` |
| Normalização Pi | Comandos são `strip().upper()` antes de enfileirar | `communication.py:56` |
| Buffer de leitura Pi | Acumula bytes, divide por `\n`, ignora linhas vazias | `communication.py:212-236` |

### Observações de risco verificadas no legado (não são requisitos da V2, apenas contexto)

- O transporte do Pi **não preempte** um write já iniciado (comentário em `communication.py:58-59`).
- O autoteste de boot do Mega **move os motores** (gira no lugar) antes de imprimir `BOOT_TEST_DONE` (`robot_mega_pcb.ino:328-381`).
- `READY` é impresso **antes** do fim do autoteste (`robot_mega_pcb.ino:704-705`), então `READY` não autoriza movimento (`AGENTS.md:9`).

---

## 3. O que a V2 exigirá (contrato proposto — valores marcados para validação posterior)

Toda esta seção é **proposta da V2**, não comportamento verificado do legado. Valores marcados com **[PENDENTE DE VALIDAÇÃO]** devem ser confirmados em bancada ou pista antes de congelar.

### 3.1 Princípios gerais

1. **Autossuficiência:** o contrato define codec, sessão e vetores sem depender de documento irmão parcial.
2. **Nenhum comando antigo reativa:** depois de parada, perda de comunicação ou partida, nenhum comando de movimento recebido anteriormente pode ser reaplicado. Cada ciclo de movimento exige um novo comando válido aceito após a condição de habilitação.
3. **Partida sem movimento:** o robô parte com atuação desabilitada (saída zero para todas as rodas). Movimento só é liberado por um comando explícito de habilitação após quadro recente, comunicação operacional e linha válida.
4. **Sinais:** avanço positivo é para frente; correção positiva vira à direita.
5. **Prioridade de parada:** `STOP` / emergência tem prioridade sobre qualquer suavização, fila ou comando de movimento pendente.

---

## 4. Camada de bytes e enquadramento

### 4.1 Física e taxa

- Interface: USB serial entre Raspberry Pi e Mega 2560 com PCB.
- Taxa: **115200 baud** (mesma do legado; **[PENDENTE DE VALIDAÇÃO]** confirmar em bancada com o cabo USB e a PCB da V2).
- Codificação: ASCII/UTF-8, apenas caracteres imprimíveis mais terminador.

### 4.2 Enquadramento por linha

- Cada mensagem é uma **linha de texto ASCII** terminada por um único caractere de fim de linha.
- Terminador proposto para envio da V2 (ambos os lados): **`\n`** (LF).
- Na recepção, **`\r` (CR) é ignorado e não encerra linha** (mesma regra do legado, `robot_mega_pcb.ino:676-678`), para tolerar terminais e adaptadores que enviam CRLF.
- Uma linha é considerada completa quando ocorre `\n` ou quando o buffer atinge o limite de capacidade.

### 4.3 Limites de linha

- Capacidade máxima de linha: **96 caracteres** (incluindo terminador; mesma do legado, `robot_mega_pcb.ino:160-161`) — **[PENDENTE DE VALIDAÇÃO]** confirmar se suficiente para todos os comandos da V2.
- Linha excedente: buffer é descartado e resposta `ERROR` é emitida (mesma do legado, `robot_mega_pcb.ino:687-690`).
- Linha vazia (apenas terminador): ignorada, sem resposta (mesma do legado, `communication.py:229-230` e `robot_mega_pcb.ino:681`).

### 4.4 Case e espaços

- Comandos são normalizados para **maiúsculas** antes do parsing (mesma do legado, `communication.py:56` e `robot_mega_pcb.ino:543-544`).
- Espaços em branco nas extremidades são removidos (`trim`) antes do parsing (mesma do legado, `robot_mega_pcb.ino:543`).

---

## 5. Gramática e comandos

### 5.1 Gramática (notação informal)

```
linha        := comando [separador argumentos] terminador
comando      := token ASCII maiúsculo
separador    := ','
argumento    := número inteiro ou decimal com ponto opcional, ou token alfanumérico
argumentos   := argumento (separador argumento)*
terminador   := '\n'  (recepção também aceita '\r' ignorado)
```

### 5.2 Conjunto de comandos proposto para a V2

| Comando | Formato | Significado | Resposta esperada | Notas |
|---------|---------|-------------|-------------------|-------|
| `MOVE` | `MOVE,<vx>,<vy>,<wz>` | Novo comando de movimento (avanço, deslocamento lateral, rotação) | `OK` se aceito; `ERROR` se inválido; `EMERGENCY_LOCKED` se em parada de emergência | Substitui qualquer MOVE pendente na fila do remetente **[PENDENTE DE VALIDAÇÃO]** |
| `STOP` | `STOP` | Parada suave imediata; saída zero nas rodas | `OK` | Prioridade máxima sobre fila e suavização |
| `EMERGENCY_STOP` | `EMERGENCY_STOP` | Parada de emergência; trava movimento; exige `EMERGENCY_RELEASE` para rearme | `EMERGENCY_LOCKED` | Não pode ser desfeito por `STOP` |
| `EMERGENCY_RELEASE` | `EMERGENCY_RELEASE` | Libera travamento de emergência; não reativa movimento sozinho | `EMERGENCY_RELEASED` | **[PENDENTE DE VALIDAÇÃO]** definir se requer novo comando de habilitação |
| `HEARTBEAT` | `HEARTBEAT` | Keepalive do Pi para o Mega; renova watchdog local | `OK` | Enviado periodicamente pelo lado Pi |
| `PING` | `PING` | Teste de conectividade | `PONG` | Útil para vetores de teste |
| `ENABLE_MOTION` | `ENABLE_MOTION` | Habilita atuação (sai do estado "partida sem movimento") | `OK` se condições satisfeitas; `ERROR` caso contrário | **[PENDENTE DE VALIDAÇÃO]** nome e condições de habilitação |
| `DISABLE_MOTION` | `DISABLE_MOTION` | Desabilita atuação; saída zero | `OK` | **[PENDENTE DE VALIDAÇÃO]** |

Comandos do legado **não adotados** na primeira entrega da V2 (fora de escopo: obstáculos, resgate, garra, sensores auxiliares — `REESTRUTURACAO.md:31`):

- `GRAB`, `RELEASE`, `SERVO,`, `SENSOR,`, `CAL,*` — fora do marco de seguimento de linha.

### 5.3 Validação de `MOVE`

- Deve ter exatamente três argumentos numéricos (`vx`, `vy`, `wz`).
- Argumentos fora do intervalo aceitável → `ERROR`, sem movimento.
- Qualquer comando malformado → `ERROR`, sem movimento.
- Comando inválido **não pode virar movimento** (mesmo princípio do legado, `PLANO-10-FASES.md:49` "Comando inválido não pode virar movimento").

### 5.4 Vetores de teste (futuros, 2D)

Os vetores compartilhados de Fase 2D (`PLANO-10-FASES.md:24`) devem cobrir, pelo menos:

- Linha válida completa `MOVE,180,0,20` → `OK`.
- `MOVE` com menos ou mais de três argumentos → `ERROR`.
- `MOVE` com argumento não numérico → `ERROR`.
- Linha maior que 96 caracteres → `ERROR` e descarte de buffer.
- `STOP` durante fila de MOVEs pendentes → `OK` e fila limpa.
- `EMERGENCY_STOP` → `EMERGENCY_LOCKED`, movimento travado.
- `EMERGENCY_RELEASE` após `EMERGENCY_STOP` → `EMERGENCY_RELEASED`.
- `HEARTBEAT` → `OK`.
- `PING` → `PONG`.
- Comando desconhecido → `ERROR`.
- Linha vazia → ignorada, sem resposta.
- Linha terminada em `\r\n` → aceita, `\r` ignorado.

---

## 6. Unidade e sinais dos comandos

### 6.1 Convenção de sinais (coordenação obrigatória)

- **Avanço positivo (`vx > 0`)** = robô se move para frente.
- **Correção positiva (`vy > 0`)** = robô vira à direita.
- Rotação (`wz`) segue a mesma convenção de direção do legado (**sentido horário / esquerda contra direita** conforme `robot_mega_pcb.ino:296-301`) — **[PENDENTE DE VALIDAÇÃO]** confirmar na PCB da V2.
- Valores fora de `[-kMaxMotorSpeed, kMaxMotorSpeed]` são saturados ou rejeitados — **[PENDENTE DE VALIDAÇÃO]** definir limite numérico na V2 (legado usava 255, `robot_mega_pcb.ino:84`).

### 6.2 Unidades

- `vx`, `vy`, `wz`: unidades arbitrárias de comando de velocidade, mapeadas para duty PWM pelo firmware do Mega. Escala exata **[PENDENTE DE VALIDAÇÃO]** (definir em `1C · Referência da PCB` e `4C · Velocidade e limites`).
- O zero absoluto significa parada de todas as rodas.

---

## 7. Confirmações e erros

### 7.1 Respostas do Mega (resposta por linha recebida)

| Resposta | Significado |
|----------|-------------|
| `OK` | Comando válido aceito e executado (incluindo `MOVE`, `STOP`, `HEARTBEAT`, `ENABLE_MOTION`, `DISABLE_MOTION`) |
| `ERROR` | Comando desconhecido, malformado, argumentos inválidos ou linha excedente. **Sem movimento.** |
| `EMERGENCY_LOCKED` | Comando recebido enquanto em parada de emergência; movimento permanece travado |
| `EMERGENCY_RELEASED` | Travamento de emergência liberado |
| `PONG` | Resposta a `PING` |

### 7.2 Eventos do transporte (lado Pi, não enviados pelo Mega)

| Evento | Significado |
|--------|-------------|
| `WATCHDOG` | Silêncio da comunicação por mais de `heartbeat_timeout`; transporte envia `STOP` e avisa a aplicação |
| Desconexão | Porta serial indisponível; aplicação trata como perda de comunicação |

### 7.3 Política de erro

- Cada linha inválida gera exatamente uma resposta `ERROR`.
- Nenhum comando inválido gera movimento parcial.
- Erros de parsing não colocam o robô em estado inconsistente: o último comando válido continua sendo o único candidato a execução (sujeito a watchdog e habilitação).

---

## 8. Sessão: conexão, heartbeat e watchdog

### 8.1 Conexão

- O lado Pi inicia a conexão na porta USB candidata (mesma estratégia de fallback do legado, `communication.py:133-155`).
- Após abertura bem-sucedida da porta, o transporte considera a conexão ativa e reinicia contadores de heartbeat e última mensagem recebida (mesma do legado, `communication.py:170-182`).
- **[PENDENTE DE VALIDAÇÃO]** definir handshake de boas-vindas (ex.: Mega envia `READY` ou equivalente após boot; Pi aguarda ou não antes de enviar comandos).

### 8.2 Heartbeat

- O lado Pi envia `HEARTBEAT` a cada intervalo configurável (legacy default: 1.0 s, `communication.py:22`).
- O Mega renova seu watchdog local ao receber qualquer comando válido, incluindo `HEARTBEAT` (legacy: `robot_mega_pcb.ino:638-641`).
- **[PENDENTE DE VALIDAÇÃO]** definir intervalo e timeout do heartbeat na V2 (valores propostos: intervalo 1.0 s, timeout 2.5 s — mesmos do legado, mas devem ser reavaliados para a pista).

### 8.3 Watchdog local do Mega

- Se o Mega não receber comando válido por mais de `kWatchdogTimeoutMs` (legacy: 1000 ms, `robot_mega_pcb.ino:73`), ele para todos os motores e emite `WATCHDOG` na porta ativa (legacy: `robot_mega_pcb.ino:463-467`).
- **[PENDENTE DE VALIDAÇÃO]** definir timeout de watchdog da V2 (proposto: 1000 ms, mesmo do legado, a confirmar em bancada).
- O watchdog do Mega é suspenso durante qualquer autoteste de boot ou calibração, se esses existirem na V2 **[PENDENTE DE VALIDAÇÃO]**.

### 8.4 Watchdog do transporte do Pi

- Se o Pi não receber mensagem do Mega por mais de `heartbeat_timeout` (legacy default: 2.5 s, `communication.py:22`), o transporte emite evento `WATCHDOG`, envia `STOP` e mantém a conexão (legacy: `communication.py:238-265`).
- **[PENDENTE DE VALIDAÇÃO]** definir se a V2 mantém o watchdog do Pi, o do Mega, ou ambos, e seus timeouts.

---

## 9. Prioridade de parada e rearme

### 9.1 Estados de atuação

| Estado | Movimento permitido? | Como sair |
|--------|----------------------|-----------|
| `PARTIDA_SEM_MOVIMENTO` (boot) | Não. Saída zero nas rodas. | Comando explícito de habilitação (`ENABLE_MOTION`) após quadro recente, comunicação operacional e linha válida **[PENDENTE DE VALIDAÇÃO]** |
| `HABILITADO` | Sim, sujeito a watchdog e quadro recente. | — |
| `PARADO_POR_STOP` | Não. Saída zero. | Novo comando de movimento válido após habilitação |
| `PARADO_POR_PERDA_DE_COMUNICACAO` | Não. Saída zero. Watchdog zera saída. | Restauração da comunicação + novo comando válido + habilitação |
| `EMERGENCY_LOCKED` | Não. Travado por emergência. | `EMERGENCY_RELEASE` + novo comando de habilitação **[PENDENTE DE VALIDAÇÃO]** |

### 9.2 Regras de parada

1. **Partida não libera movimento:** ao iniciar (boot), o robô parte com saída zero. Nenhum comando de movimento recebido durante ou antes do boot é executado automaticamente.
2. **Perda de comunicação não libera movimento:** se a comunicação cai (silêncio, desconexão, reset do Mega), a saída das rodas vai a zero imediatamente (watchdog local do Mega e/ou `STOP` do transporte do Pi).
3. **Parada não libera movimento:** depois de `STOP`, perda de comunicação ou emergência, o robô permanece parado até receber um novo comando de habilitação seguido de um novo comando de movimento válido.
4. **Nenhum comando antigo reativa:** comandos de movimento recebidos antes de uma parada/perda/reinício são descartados e não são reaplicados após o rearme. Cada ciclo exige um comando novo e válido.
5. **Prioridade de `STOP`:** `STOP` e `EMERGENCY_STOP` têm prioridade sobre qualquer fila de comandos de movimento, suavização de controle ou heartbeat pendente. A fila de MOVEs pendentes do remetente é limpa ao receber `STOP` (mesma do legado, `test_serial_protocol.py:21-28`).

### 9.3 Rearme

- Rearme = sequência: conexão restaurada → comunicação operacional → `ENABLE_MOTION` aceito → novo `MOVE` válido aceito → movimento liberado.
- **[PENDENTE DE VALIDAÇÃO]** definir se `ENABLE_MOTION` exige quadro recente de câmera e linha válida (regras do controle, `4B · Estados e bloqueios`).

---

## 10. Boot sem movimento

- No boot do Mega, a atuação começa com saída zero para todas as rodas (`stopAllMotors()` em `robot_mega_pcb.ino:240-242` e `stopMotion()` em `702`).
- Se a V2 mantiver um autoteste de boot com movimento (como o legado, `robot_mega_pcb.ino:328-381`), ele deve ser decidido explicitamente antes da implementação (`REESTRUTURACAO.md:36`). **[PENDENTE DE VALIDAÇÃO]** decidir se a V2 mantém, altera ou remove o autoteste de boot.
- `READY` (ou equivalente) no boot **não indica** que o movimento está liberado (`AGENTS.md:9`; `robot_mega_pcb.ino:704-705` imprime `READY` antes de `BOOT_TEST_DONE`).
- Durante qualquer autoteste de boot, `STOP` comum não deve liberar movimento (legado responde `BOOT_TEST_BUSY`, `robot_mega_pcb.ino:563-566`); `EMERGENCY_STOP` interrompe o autoteste e trava (`robot_mega_pcb.ino:546-554`). **[PENDENTE DE VALIDAÇÃO]** definir comportamento equivalente na V2 se houver autoteste.

---

## 11. Desconexão e reset

### 11.1 Desconexão do lado Pi

- Se a porta USB ficar indisponível, o transporte do Pi marca desconexão, fecha a porta e tenta reconectar após atraso (mesma do legado, `communication.py:112-131` e `143-142`).
- Comandos de movimento pendentes na fila **não são reenviados** após reconexão (`PLANO-10-FASES.md:45` "Confirmar que desligar e reconectar não reenvia comandos de movimento pendentes").
- Ao reconectar, o robô permanece em estado parado até novo comando de habilitação e novo `MOVE` válido.

### 11.2 Reset do Mega

- Um reset do Mega reinicia `setup()` e `loop()`; a saída volta a zero (`stopMotion()` em `702`).
- Qualquer estado de movimento anterior é perdido; não há persistência de comando entre resets.
- Após reset, o Mega responde apenas a novos comandos recebidos na porta ativa.

### 11.3 Comportamento após reconexão/reset (resumo)

- Nenhum comando de movimento pré-reset ou pré-desconexão é executado após o restabelecimento.
- O primeiro comando aceito após reconexão deve ser de habilitação (ou o primeiro `MOVE` só é aceito se a habilitação estiver ativa — **[PENDENTE DE VALIDAÇÃO]**).

---

## 12. Rejeição e replay de comandos antigos

### 12.1 Rejeição

São rejeitados (resposta `ERROR`, sem movimento):

- Linha vazia ou apenas espaços.
- Comando desconhecido (não está na tabela da seção 5.2).
- `MOVE` com número de argumentos diferente de três.
- `MOVE` com argumento não numérico.
- Argumentos fora do intervalo definido **[PENDENTE DE VALIDAÇÃO]**.
- Linha maior que 96 caracteres.
- Qualquer comando recebido enquanto o Mega está em `EMERGENCY_LOCKED` (resposta `EMERGENCY_LOCKED`, não `ERROR`).

### 12.2 Replay de comandos antigos

- Um comando de movimento é válido apenas no ciclo de comunicação em que foi recebido e aceito.
- Após parada, perda de comunicação, reconexão ou reset, comandos anteriores são **descartados** e não podem ser reaplicados.
- A aplicação do Pi deve enviar um novo `MOVE` a cada ciclo de controle (não depender de repetição automática de comandos antigos).
- **[PENDENTE DE VALIDAÇÃO]** definir mecanismo de sequência ou timestamp para detectar e rejeitar comandos duplicados/atrasados, se desejado para maior robustez.

---

## 13. Matriz legado → V2

| Tema | Legado (verificado) | V2 proposto (a validar) |
|------|---------------------|-------------------------|
| Taxa | 115200 baud | 115200 baud **[PENDENTE]** |
| Enquadramento | Linha ASCII terminada em `\n`; `\r` ignorado | Mesma **[PENDENTE]** |
| Capacidade de linha | 96 chars | 96 chars **[PENDENTE]** |
| Comando movimento | `MOVE,vx,vy,wz` | `MOVE,vx,vy,wz` **[PENDENTE]** (unidades e escala a definir) |
| Sinais | `vx>0` avança; `vy>0` direita (conforme comentário `robot_mega_pcb.ino:296-301`) | Idêntico **[PENDENTE na PCB V2]** |
| Parada | `STOP` (OK); `EMERGENCY_STOP` (trava); `EMERGENCY_RELEASE` | `STOP`, `EMERGENCY_STOP`, `EMERGENCY_RELEASE` + `ENABLE_MOTION`/`DISABLE_MOTION` **[PENDENTE]** |
| Heartbeat | `HEARTBEAT` do Pi a cada 1.0 s | `HEARTBEAT` a intervalo **[PENDENTE]** |
| Watchdog Mega | 1000 ms de silêncio → parada + `WATCHDOG` | Timeout **[PENDENTE]** (proposto 1000 ms) |
| Watchdog Pi | 2.5 s de silêncio → `WATCHDOG` + `STOP` | Timeout **[PENDENTE]** (proposto 2.5 s) |
| Boot | `READY` antes de `BOOT_TEST_DONE`; autoteste move motores | Boot sem movimento; `READY` não libera **[PENDENTE]** autoteste |
| Fila de comandos | MOVE substitui MOVE; STOP limpa fila; EMERGENCY_STOP preempte | Mesma política; nenhum comando antigo replay **[PENDENTE]** |
| Reconexão | Não reenvia pendentes | Não reenvia pendentes; parado até habilitação + novo MOVE **[PENDENTE]** |

---

## 14. Pendências e valores marcados para validação posterior

Os itens abaixo são **propostos** e devem ser confirmados antes de congelar o contrato:

1. Taxa de baud 115200 confirmada em bancada com o cabo USB e PCB da V2.
2. Capacidade de linha de 96 caracteres suficiente para todos os comandos da V2.
3. Unidades e escala de `vx`, `vy`, `wz` (mapeamento para duty PWM).
4. Limite numérico de argumentos de `MOVE` (saturação vs. rejeição).
5. Nome e condições do comando de habilitação (`ENABLE_MOTION` vs. outro).
6. Se o watchdog do Pi, do Mega ou ambos são mantidos na V2, e seus timeouts (propostos: heartbeat 1.0 s, timeout Pi 2.5 s, watchdog Mega 1000 ms).
7. Se a V2 mantém autoteste de boot com movimento; se sim, seu comportamento de parada/rearme.
8. Se `EMERGENCY_RELEASE` por si só reativa movimento ou exige novo `ENABLE_MOTION`.
9. Se `ENABLE_MOTION` exige quadro recente de câmera e linha válida (regras do controle de `4B`).
10. Mecanismo de sequência/timestamp para detecção de comandos duplicados ou atrasados (opcional).

---

## 15. Fontes citadas

- `docs/PLANO-10-FASES.md` — definição da Fase 1A (linhas 14, 24, 45, 49).
- `docs/REESTRUTURACAO.md` — decisões e pendências da interface Pi–Mega (linhas 21, 36).
- `obr-robot-legacy/raspberry/communication.py` — transporte serial do Pi (linhas citadas na seção 2).
- `obr-robot-legacy/raspberry/tests/test_serial_protocol.py` — testes de fila e watchdog (linhas citadas na seção 2).
- `obr-robot-legacy/arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` — sketch do Mega PCB (linhas citadas na seção 2).
- `AGENTS.md` — regras do projeto e referências de migração (linha 9).

---

**Fim do documento FASE-1A-PROTOCOLO-USB.md.** Escopo exclusivamente Markdown. Nenhum arquivo de código, configuração, build ou dispositivo foi alterado.
