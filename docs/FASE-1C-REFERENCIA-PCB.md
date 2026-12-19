# Fase 1C — Referência da PCB (Mega 2560 + PCB customizada)

**Escopo desta fase (do PLANO-10-FASES.md, seção 1C):** extrair pinagem, polaridade lógica/direção e canais PWM do sketch legado e da documentação da PCB; registrar partida/reset da V2 sem atuação de motores ou garra, com atuação lógica inicialmente travada e sem autoteste com movimento neste marco.

**Este documento é apenas referência.** Não descreve operação real de dispositivos e não implementa firmware. Consulte o [índice de integração da Fase 1](FASE-1-CONTRATOS.md) para os contratos irmãos e seus limites; aprovação estática individual não comprova implementação nem confirmação física.

---

## Status

| Item | Valor |
|---|---|
| Resultado | DONE_WITH_CONCERNS |
| Fonte primária de pinagem | `obr-robot-legacy/arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` |
| Fonte primária de hardware | `obr-robot-legacy/docs/hardware/HARDWARE.md` (seção "Montagem com a PCB customizada") |
| Confirmação física (serigrafia J2–J5, multímetro) | Pendente — fase 10 (bancada) |

---

## Fontes consultadas

- `obr-robot-legacy/arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` — sketch da PCB (pinagem, polaridade, PWM, boot, protocolo).
- `obr-robot-legacy/docs/hardware/HARDWARE.md` — seção "Montagem com a PCB customizada" (linhas 472–571) e seção de mapeamento da montagem normal (linhas 18–57), para contraste.
- [item 1C do plano](PLANO-10-FASES.md#1-fixar-os-contratos-e-o-escopo-da-pista) — escopo da fase 1C.
- [Referências e pendências da reestruturação](REESTRUTURACAO.md#referências-e-pendências) — contexto de migração e partida.

---

## 1. Pinagem extraída (fonte primária: sketch da PCB)

A tabela abaixo reproduz o mapeamento do sketch `robot_mega_pcb.ino`, conferido contra o netlist do Fritzing segundo o próprio comentário do sketch (linhas 21–24). Os conectores J2–J5 são identificadores físicos usados na placa e **devem ser conferidos na serigrafia** — não estão nomeados no netlist XML (apenas como `motor`).

### Ponte H A — conectores J3 (Motor 1) e J2 (Motor 2)

| Função no sketch | Pino Mega | Conector PCB | Fonte (arquivo:linha) |
|---|---:|---|---|
| PWMA (enable/PWM, soft) | D33 | J3 | robot_mega_pcb.ino:43, HARDWARE.md:501 |
| AIN1 (direção) | D29 | J3 | robot_mega_pcb.ino:44, HARDWARE.md:502 |
| AIN2 (direção) | D31 | J3 | robot_mega_pcb.ino:45, HARDWARE.md:503 |
| A01 (contato Motor 1) | — | J3 pino 2 | HARDWARE.md:504 |
| A02 (contato Motor 1) | — | J3 pino 1 | HARDWARE.md:504 |
| PWMB (enable/PWM, soft) | D23 | J2 | robot_mega_pcb.ino:47, HARDWARE.md:506 |
| BIN1 (direção) | D27 | J2 | robot_mega_pcb.ino:48, HARDWARE.md:507 |
| BIN2 (direção) | D25 | J2 | robot_mega_pcb.ino:49, HARDWARE.md:508 |
| B01 (contato Motor 2) | — | J2 pino 1 | HARDWARE.md:509 |
| B02 (contato Motor 2) | — | J2 pino 2 | HARDWARE.md:509 |

### Ponte H B — conectores J5 (Motor 3) e J4 (Motor 4)

| Função no sketch | Pino Mega | Conector PCB | Fonte (arquivo:linha) |
|---|---:|---|---|
| PWMA (enable/PWM, soft) | D53 | J5 | robot_mega_pcb.ino:52, HARDWARE.md:516 |
| AIN1 (direção) | D49 | J5 | robot_mega_pcb.ino:53, HARDWARE.md:517 |
| AIN2 (direção) | D51 | J5 | robot_mega_pcb.ino:54, HARDWARE.md:518 |
| A01 (contato Motor 3) | — | J5 pino 2 | HARDWARE.md:519 |
| A02 (contato Motor 3) | — | J5 pino 1 | HARDWARE.md:519 |
| PWMB (enable/PWM, soft) | D43 | J4 | robot_mega_pcb.ino:56, HARDWARE.md:521 |
| BIN1 (direção) | D47 | J4 | robot_mega_pcb.ino:57, HARDWARE.md:522 |
| BIN2 (direção) | D45 | J4 | robot_mega_pcb.ino:58, HARDWARE.md:523 |
| B01 (contato Motor 4) | — | J4 pino 1 | HARDWARE.md:524 |
| B02 (contato Motor 4) | — | J4 pino 2 | HARDWARE.md:524 |

### Outros sinais da PCB

| Função | Pino Mega | Conector / nota | Fonte (arquivo:linha) |
|---|---:|---|---|
| Servo da garra (pulso) | D50 | J8 | robot_mega_pcb.ino:61, HARDWARE.md:534 |
| Servo reserva (pulso) | D48 | J9 (livre) | robot_mega_pcb.ino:61, HARDWARE.md:535 |
| Servo reserva (pulso) | D52 | J12 (livre) | robot_mega_pcb.ino:61, HARDWARE.md:536 |
| HC-SR04 TRIG | D44 | J6 pino 2 | robot_mega_pcb.ino:69, HARDWARE.md:549 |
| HC-SR04 ECHO | D46 | J7 pino 1 | robot_mega_pcb.ino:70, HARDWARE.md:548 |
| HC-SR04 VCC | J7 pino 2 | — | robot_mega_pcb.ino:65, HARDWARE.md:547 |
| HC-SR04 GND | J6 pino 1 | — | robot_mega_pcb.ino:67, HARDWARE.md:550 |
| STBY (habilitação pontes) | Jumper comum | STBY das duas pontes | HARDWARE.md:491 |
| Alimentação VM (motores) | J1 pino 2 | — | HARDWARE.md:489 |
| Alimentação VCC (lógica/servos) | J1 pino 2 | Máx 5 V | HARDWARE.md:490, 493–495 |
| GND comum | J1 pino 1 | — | HARDWARE.md:488 |
| Expansão J13.1 | D38 | Reserva | robot_mega_pcb.ino:39 |
| Expansão J13.2 | D36 | Reserva | robot_mega_pcb.ino:39 |
| Expansão J14.1 | D42 | Reserva | robot_mega_pcb.ino:39 |
| Expansão J14.2 | D40 | Reserva | robot_mega_pcb.ino:39 |
| Expansão J15.1 | A7 | Reserva | robot_mega_pcb.ino:40 |
| Expansão J15.2 | A6 | Reserva | robot_mega_pcb.ino:40 |

### Canal lógico -> conector (ordem do vetor `g_channels`, sketch linhas 176–181)

| Índice lógico | Nome no comentário | Conector | Ponte / canal |
|---|---|---|---|
| 0 | frente esquerda | J3 (Motor 1) | Ponte A, canal A |
| 1 | trás esquerda | J2 (Motor 2) | Ponte A, canal B |
| 2 | frente direita | J5 (Motor 3) | Ponte B, canal A |
| 3 | trás direita | J4 (Motor 4) | Ponte B, canal B |

> **Convenção de firmware, não confirmação física:** os nomes "frente esquerda", etc. são a ordem lógica do vetor `g_channels` do sketch (linhas 176–181) e da cinemática de `applyOmniMotion` (linhas 295–318). A associação de cada conector J2–J5 a uma roda específica (qual é FL/FR/RL/RR) e o sentido de rotação **não** estão definidos eletricamente — o netlist nomeia os headers apenas como `motor` (comentário sketch linhas 21–24; HARDWARE.md 480–482) e devem ser conferidos na serigrafia e na bancada (fase 10). Não tratar correspondência física como validada.

---

## 2. Polaridade lógica e direção

Fonte: `robot_mega_pcb.ino`, `setMotorSpeed` (linhas 261–273) e `applyOmniMotion` (linhas 295–318).

### Sinais de direção (IN1 / IN2)

```cpp
digitalWrite(in1Pin, reverse ? HIGH : LOW);
digitalWrite(in2Pin, reverse ? LOW : HIGH);
```

| `speed` (sinal) | `reverse` | IN1 | IN2 | Efeito nos pinos de direção |
|---|---|---|---|---|
| >= 0 | false | LOW | HIGH | sentido direto |
| < 0 | true | HIGH | LOW | sentido invertido |
| magnitude 0 via `setMotorSpeed(0)` | false | LOW | HIGH | sentido direto, enable a 0 (duty 0) |
| parado via `stopAllMotors()` | — | LOW | LOW | LOW/LOW, enable a 0 |

`setMotorSpeed(0)` **não** é equivalente a `stopAllMotors()`: o primeiro mantém IN1=LOW/IN2=HIGH com duty 0, o segundo força IN1=LOW/IN2=LOW (LOW/LOW) com enable a 0.

### Habilitação (enable / PWM)

- `writeEnable` escreve o duty no pino de enable (PWM por software ou `analogWrite` se o pino tiver PWM de hardware — linhas 227–233).
- Duty 0 desliga o enable.
- `kMaxMotorSpeed = 255` (linha 84).

### Zona morta e ganho (dutyForSpeed, linhas 247–259)

```cpp
if (magnitude <= 0) return 0;
long duty = lround(magnitude * kMotorGain[motorIndex]);
if (duty < kMotorMinDuty[motorIndex]) return 0;  // não gira: parar
if (duty > kMaxMotorSpeed) duty = kMaxMotorSpeed;
```

| Constante | Valor | Fonte | Observação |
|---|---|---|---|
| `kMotorMinDuty[4]` | {110, 110, 110, 110} | robot_mega_pcb.ino:110 | abaixo disso o comando vai a zero |
| `kMotorGain[4]` | {1.0f, 1.0f, 1.0f, 1.0f} | robot_mega_pcb.ino:111 | ganho relativo, sem offset de zona morta |
| `kMaxMotorSpeed` | 255 | robot_mega_pcb.ino:84 | saturação |

> **Nota de arquitetura:** a zona morta é tratada no lado do Pi (`fit_to_motor_deadband`), não somando offset no Mega (comentário linhas 101–104). Isso é relevante para o contrato 1A/1B/4C, não para esta referência de hardware.

### Cinemática (Mecanum/omnidirecional)

Fonte: `applyOmniMotion`, linhas 295–301. Convenção do comentário (linha 296): `vx > 0` avança, `vy > 0` desloca para a direita, `wz > 0` gira no sentido horario (esquerda contra direita).

| Motor lógico | Fórmula |
|---|---|
| 0 (frente esquerda, J3) | `vx + vy + wz` |
| 1 (trás esquerda, J2) | `vx - vy + wz` |
| 2 (frente direita, J5) | `vx - vy - wz` |
| 3 (trás direita, J4) | `vx + vy - wz` |

Escalação: `maxAbs = max(max(abs(motor1), abs(motor2)), max(abs(motor3), abs(motor4)))` (linha 303). Se `maxAbs > 255`, cada saída é multiplicada pelo fator comum 255/maxAbs; caso contrário (`maxAbs <= 255`), fator 1 inclusive no vetor nulo (`maxAbs == 0`). A proporção entre as quatro saídas é preservada antes da quantização para int. Exemplo assimétrico de papel: pré-escala (510,-306,102,-204), fator 1/2, saída (255,-153,51,-102). Sketch 303–317. Se `g_safetyStopActive`, para todos os motores (linhas 306–309).

> **Conflito / ponto de atenção:** a ordem lógica dos motores (0=FE, 1=TE, 2=FD, 3=TD) é uma convenção de firmware. O comentário das linhas 311–313 adverte que a PCB numera os conectores de J2 a J5 **sem dizer qual roda é qual** — deve ser conferido na bancada com o `SEQ` do `universal_calibration_test`. Não assumir mapeamento físico sem confirmação.

---

## 3. Canais PWM

Fonte: `robot_mega_pcb.ino`, linhas 113–225 (PWM por software) e linhas 43–58 (definição dos pinos).

### Características

| Item | Valor | Fonte |
|---|---|---|
| Pinos PWM | D23, D33, D43, D53 | linhas 43, 47, 52, 56 |
| Tipo | PWM por software (Timer2) | linhas 113–128, 202–225 |
| Motivo | nenhum dos 4 pinos tem PWM de hardware no Mega (são 2–13 e 44–46) | comentário linhas 12–17, 527–528 |
| Frequência do timer / ISR | 31,25 kHz | linha 222 (`OCR2A = 63`, prescaler 8, 16 MHz / 8 = 2 MHz; 2 MHz / 64 = 31,25 kHz) |
| Frequência efetiva de PWM | ~122 Hz | linha 118 (`31,25 kHz / 256 passos`) |
| Resolução | 256 passos (8 bits) | linha 117 |
| Duty nominal máximo estável | 255/256 | 256 passos de 0 a 255; 255 é o duty máximo não-saturado |
| Custo de CPU | ~8% (estimado) | linha 121 |
| Escrita | direta no registrador da porta (não `digitalWrite`) | linha 121 |

### Inicialização dos canais

`initSoftPwm()` (linhas 202–225): registra apenas os enables que **não** têm PWM de hardware (`digitalPinHasPWM` retorna false). Se algum dia um enable for movido para um pino com PWM de hardware (2–13 ou 44–46 por jumper), o canal passa a usar `analogWrite` sozinho (comentário linhas 203–205). Todos os quatro enables da PCB (D23, D33, D43, D53) são registrados para soft PWM. Qualquer remapeamento desses pinos depende de auditoria dos timers do Mega (qual timer cada pino usa e se há conflito com outros usos), não apenas de trocar o número do pino.

### duty por motor

`writeEnable(motorIndex, duty)` (linhas 227–233) escreve `g_softPwmDuty[motorIndex]` quando o canal usa soft PWM; caso contrário chama `analogWrite(pino, duty)`.

---

## 4. Comportamento de boot legado (referência para decisão da V2)

Fonte: `robot_mega_pcb.ino`, `setup()` (linhas 696–706), `startStartupTest()` (328–336), `handleStartupTest()` (338–381), `handleCommand()` (540–671), `handleWatchdog()` (451–468).

### Sequência de boot (`setup`)

1. `Serial.begin(115200)` e `Serial1.begin(115200)` (linhas 697–698).
2. `initMotors()` — todos os pinos OUTPUT, níveis LOW (linha 699).
3. `initGripper()` — servo anexado a D50, posição `kServoOpenAngle = 20` (linha 700).
4. `initUltrasonic()` — TRIG D44 saída LOW, ECHO D46 entrada (linha 701).
5. `stopMotion()` — comando inativo, velocidade zero, motores parados (linha 702).
6. `startStartupTest()` — ativa autoteste, imprime `BOOT_TEST_STARTED` nas duas portas (linha 703).
7. Imprime `READY` nas duas portas (linhas 704–705).

### Mensagens de boot

| Mensagem | Porta(s) | Significado | Fonte |
|---|---|---|---|
| `BOOT_TEST_STARTED` | Serial, Serial1 | autoteste iniciado | linhas 334–335 |
| `READY` | Serial, Serial1 | setup concluído (autoteste ainda em andamento) | linhas 704–705 |
| `BOOT_TEST_DONE` | Serial, Serial1 | autoteste finalizado, motores parados | linhas 379–380 |

> **Importante:** `READY` **não** indica fim do autoteste. O fim é `BOOT_TEST_DONE` (conforme AGENTS.md linha 9 e [referências da reestruturação](REESTRUTURACAO.md#referências-e-pendências)).

### Autoteste de boot (`handleStartupTest`)

- Gira no lugar (`applyOmniMotion(0, 0, direção × kStartupTurnSpeed)`) por `kStartupQuarterTurnMs = 1044` ms, para por `kStartupTurnPauseMs = 100` ms, repete `kStartupQuarterTurnCount = 4` vezes, inverte direção e repete mais 4 (total 8 quarter-turns), então finaliza com `stopMotion()`, `resetWatchdog()` e `BOOT_TEST_DONE` (linhas 344–380).
- `kStartupTurnSpeed = 120` (linha 77).
- Durante o autoteste, comandos `STOP`, `MOVE,`, `CAL`, `GRAB`, `RELEASE`, `SERVO,` respondem `BOOT_TEST_BUSY` (linhas 563–578). `STOP` comum não para o autoteste.

### Parada de emergência

| Comando | Efeito | Resposta | Fonte |
|---|---|---|---|
| `EMERGENCY_STOP` / `EMERGENCY STOP` | cancela autoteste (`g_startupTestActive=false`), ativa `g_safetyStopActive`, desativa calibração (`g_calibrationMode=false`), para motores | `EMERGENCY_LOCKED` | linhas 546–554 |
| `EMERGENCY_RELEASE` / `EMERGENCY RELEASE` | desativa `g_safetyStopActive`, para motores | `EMERGENCY_RELEASED` | linhas 556–561 |
| `STOP` (fora do autoteste) | para motores | `OK` | linhas 563–571 |

> **Limitação documentada (não implementar sequência de contorno):** `EMERGENCY_STOP` bloqueia apenas caminhos que consultam `g_safetyStopActive` — `MOVE` é bloqueado em `applyOmniMotion` (linhas 306–309) e em `handleCommand` (linhas 587–591), mas `setMotorSpeed`/`setMotorRawDuty`, `GRAB`, `RELEASE` e `SERVO,` não checam `g_safetyStopActive`, portanto não bloqueiam toda a atuação (servo e calibração crua podem ainda agir). Abortar o autoteste por `EMERGENCY_STOP` **não** emite `BOOT_TEST_DONE` (a mensagem só é enviada no término normal, linhas 379–380). Não há sequência operacional documentada para contornar a parada; `EMERGENCY_RELEASE` apenas limpa o lock e para os motores.

### Watchdog

- `kWatchdogTimeoutMs = 1000` (linha 73).
- `resetWatchdog()` atualiza `g_lastCommandMs = millis()` (linhas 396–398).
- O watchdog **não roda durante o autoteste**: `loop()` só chama `handleWatchdog()` quando `!g_startupTestActive` (linha 711).
- Renovação por comandos aceitos (conferida no sketch): `MOVE` (linha 602), `GRAB` (610), `RELEASE` (617), `PING` (633) e `HEARTBEAT` (639) chamam `resetWatchdog()`. `SERVO,` (622–630) e `SENSOR,` (644–668) **não** renovam o watchdog.
- Em calibração (`CAL,ON`), o watchdog é suspenso; após `kCalibrationTimeoutMs = 30000` ms encerra sozinho com `CAL_TIMEOUT` (linhas 452–461). Cada comando `CAL,<m>,<duty>` aceito renova o teto com `g_calibrationStartedMs = millis()` (linha 531). Comando `CAL,OFF` renova o watchdog normal via `resetWatchdog` (sketch 499–504), retomando a contagem de 1 s fora da calibração.
- Se não houver comando válido/heartbeat por mais de 1 s (e não estiver em calibração): `stopMotion()`, imprime `WATCHDOG`, atualiza `g_lastCommandMs` (linhas 463–467).
- Timeout **não** equivale a trava: após imprimir `WATCHDOG`, o loop continua e aceita novos comandos. O `1 s` é um parâmetro do legado; **não** vira norma da V2 — a V2 deve definir seu próprio comportamento em 1A/6C.

---

## 5. Especificação de partida da V2 (registro da fase 1C)

Com base no [item 1C do plano](PLANO-10-FASES.md#1-fixar-os-contratos-e-o-escopo-da-pista) e nas regras de boot do legado, o comportamento de partida da V2 é:

| Requisito | Especificação | Fonte / justificativa |
|---|---|---|
| Início do Mega | **sem atuação de motores ou garra** no boot/reset; atuação lógica inicialmente travada | [1A §2.2](FASE-1A-PROTOCOLO-USB.md#22-produto-de-estados-e-handshake): `(AUSENTE,LOCKED)`, saídas lógicas zero, sem lease nem comando herdado |
| Sequência automatizada com atuação no boot | **nenhuma neste marco**, sem autoteste com movimento | PLANO-10-FASES.md 1C; o autoteste legado é referência histórica, não requisito de preservação |
| Saída segura | motores parados, enable a 0, direção LOW/LOW (referência de estado seguro do legado, `stopAllMotors()` linhas 287–293) | `stopAllMotors()` do legado como **referência**, não prova de estado elétrico em reset: duty 0 + LOW/LOW é o valor gravado pelo firmware de inicialização, não uma medição elétrica; o jumper STBY das pontes não é comandado por software (jumper comum, HARDWARE.md:491), e a confirmação elétrica real ocorre somente na fase 10 (bancada com multímetro). A V2 **não** replica garra automática no boot: o legado anexa o servo a D50 e o posiciona em `kServoOpenAngle = 20°` (linhas 700, 383–386), mas isso é comportamento do legado, não requisito da V2. |
| Habilitação explícita | ENABLE por si só não move: exige sessão e autorização vigentes, ACK de ENABLE e MOVE novo elegível conforme 1A; o Pi verifica aptidão visual conforme 1B | [1A §2.3](FASE-1A-PROTOCOLO-USB.md#23-transições-e-regras-padrão); liberação de LOCKED exige RELEASE explicitamente autorizado |
| Watchdog de partida | saída lógica zero no boot/reset; depois, lease e sessão obedecem aos prazos independentes de 1A, sem importar o watchdog legado | [1A §3.1](FASE-1A-PROTOCOLO-USB.md#31-prazos-independentes); implementação futura em 6C; o 1 s legado não é normativo |
| Autoteste legado | **não replicar com atuação neste marco**; qualquer retorno é mudança futura fora do escopo e exige revisão explícita, não decisão pendente para iniciar as fases atuais | [Referências e pendências da reestruturação](REESTRUTURACAO.md#referências-e-pendências) |

> Nenhuma dessas regras pressupõe operação real de dispositivo. São requisitos de contrato e de estado seguro para a implementação futura (fase 6 e seguintes).

---

## 6. Conflitos, indícios físicos e confirmações pendentes

### Conflitos entre fontes

1. **Os mapas da montagem normal e da PCB não são intercambiáveis.** D23, D25, D27, D29 e D44 aparecem nos dois mapas, mas as funções e conexões podem diferir. Por exemplo, D23 é IN2 na montagem normal e PWMB na PCB. Para o Mega com a PCB, use somente o mapa da PCB (HARDWARE.md:26–33, 501–553).

2. **Associação conector ↔ roda não está definida eletricamente.** O netlist nomeia os headers como `motor` sem nomes físicos J2–J5 (HARDWARE.md linhas 480–482). A numeração J2–J5 e qual conector leva qual roda (FL/FR/RL/RR) deve ser conferida na serigrafia e na bancada.

3. **Pinos de enable sem PWM de hardware.** D23, D33, D43, D53 não têm PWM de hardware no Mega, então o firmware usa PWM por software via Timer2. Se a V2 mover esses pinos para a faixa 2–13 ou 44–46, muda o mecanismo de PWM (comentário sketch linhas 203–205).

### Indícios físicos (não validados)

- Serigrafia J2–J5: não confirmada por leitura de arquivo; requer inspeção física da PCB (fase 10).
- Sentido de rotação de cada motor: pode ser ajustado por firmware (fator de sinal), não requer rewire (HARDWARE.md linha 591); a associação física ainda falta confirmação.
- Tensão VCC da PCB: J1 pino 2 alimenta VCC das pontes e J7 pino 2; HARDWARE.md alerta (linhas 493–495) para confirmar com multímetro que não excede 5 V antes de energizar.

### Confirmação na fase 10

Conforme PLANO-10-FASES.md seção 10 (primeira fase a usar o robô real), a confirmação física ocorre em:
- **10B** (USB e atuação em bancada): gravar o Mega, confirmar troca de mensagens sem movimento, com rodas suspensas conferir direção, parada e corte por desconexão.
- **10C** (pista em baixa velocidade): validar retas e curvas, provocar perda de linha e confirmar parada.

Nenhuma dessas confirmações ocorreu ainda. Este documento não trata correspondência física como validada.

---

## 7. Fatos verificados vs. pendências

### Fatos verificados (por leitura das fontes primárias)

- Pinagem completa da PCB (pinos Mega, conector, função) extraída de `robot_mega_pcb.ino` linhas 43–58 e 69–70, corroborada por `HARDWARE.md` linhas 497–553.
- Quatro enables são soft PWM (Timer2, 122 Hz, 8 bits) — `robot_mega_pcb.ino` linhas 113–225.
- Polaridade de direção: IN1/IN2 invertem conforme sinal de velocidade — linhas 270–271.
- Zona morta: duty abaixo de 110 resulta em zero — linhas 247–259, 110.
- Cinemática Mecanum e convenção de sinais — linhas 295–301.
- Boot legado: `READY` não é fim de autoteste; fim é `BOOT_TEST_DONE`; autoteste mexe motores; `STOP` durante autoteste responde `BOOT_TEST_BUSY`; `EMERGENCY_STOP` trava movimento — linhas 328–381, 546–571.
- Watchdog de 1 s com parada e mensagem `WATCHDOG` — linhas 451–468.


### Pendências (não são deste documento resolver)

- Confirmação física de serigrafia J2–J5 e associação conector↔roda (fase 10).
- Implementação e verificação da partida sem atuação e travada conforme a seção 5; confirmação do estado elétrico durante reset/STBY na fase 10. Retorno de autoteste com atuação é mudança futura fora deste marco, com revisão explícita.
- Implementação e verificação do [protocolo V2 (1A)](FASE-1A-PROTOCOLO-USB.md) e do [contrato câmera→visão→controle (1B)](FASE-1B-CONTRATO-VISAO-CONTROLE.md), documentados; não são definições em aberto.
- Escolha do backend de captura CSI e validação da toolchain AVR ([referências e pendências](REESTRUTURACAO.md#referências-e-pendências)).

---

## 8. Interfaces de implementação (1A / 6B / 6D)

Este documento serve de entrada para:

- **1A (Protocolo USB):** usar o perfil documentado em [1A](FASE-1A-PROTOCOLO-USB.md) para enquadramento, unidades de movimento, confirmação, heartbeat, parada e rearme. A inspiração no serial textual legado a 115200 baud não implica compatibilidade nem confirmação elétrica.
- **6B (Mistura dos motores):** converter avanço e correção em saídas limitadas para as quatro rodas, usando a tabela de canais e a cinemática desta seção.
- **6D (Drivers da PCB):** implementar adaptadores AVR de serial, PWM e direção conforme a tabela da seção 1, conferindo mapeamento com saídas simuladas.

Não há implementação de firmware nem descrição de operação real de dispositivo neste documento. Toda confirmação física fica para a fase 10.
