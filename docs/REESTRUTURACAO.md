# Reestruturação do robô OBR 2026

Veja o [plano de 10 fases](PLANO-10-FASES.md) para as tarefas delegáveis, suas dependências e os critérios que antecedem o primeiro teste no robô.

Para iniciar 2A–2D, consulte o [índice de integração da Fase 1](FASE-1-CONTRATOS.md). Os contratos 1A–1D têm aprovação estática individual; sua integração documental aguarda validação independente e revisão humana. Isso não comprova implementação, teste executado ou aceite físico.

## Decisões confirmadas

| Tema | Decisão |
| --- | --- |
| Escopo | Reescrever em Rust tanto a aplicação do Raspberry Pi quanto o firmware do Arduino Mega 2560. |
| Montagem | Usar o Mega com a PCB personalizada como referência. |
| Câmera | Usar a Raspberry Pi Camera Module 2, conectada pela interface CSI do Pi. |
| Comunicação | Usar cabo USB para a comunicação serial entre o Pi e o Mega. |
| Primeira entrega | Fazer o robô seguir uma linha com a câmera, o Pi e o Mega PCB. |
| Estratégia | Redesenhar a lógica de competição desde o início. Usar o legado para entender a montagem, o comportamento do hardware e a comunicação existente. |
| Git | Versionar a V2 em um repositório próprio, separado de `obr-robot-legacy/`. |

## Organização

- **Raspberry Pi:** o pacote Cargo atual fica na raiz da V2. `src/main.rs` ligará a captura de imagem, a detecção da linha, o controle e a serial. As pastas `src/vision/`, `src/control/` e `src/hardware/` estão reservadas, respectivamente, para processamento visual, decisões de movimento e adaptadores de câmera e serial. A lógica de controle deve poder ser testada no desktop com entradas simuladas.
- **Mega PCB:** a localização proposta para o pacote de firmware é `firmware/mega-pcb/`. Ele será responsável pelo acionamento dos motores, pela leitura dos comandos e pela parada local em caso de falha. Manter a toolchain e o alvo AVR nesse pacote evita aplicar a configuração embarcada à aplicação Linux. O alvo Rust [`avr-none`](https://doc.rust-lang.org/rustc/platform-support/avr-none.html) é Tier 3 e exige compilação cruzada; validar cedo o build e a gravação para o ATmega2560.
- **Interface Pi–Mega:** o [contrato 1A](FASE-1A-PROTOCOLO-USB.md) documenta o perfil serial ASCII inicial a 115200 baud para desenvolvimento no desktop. O perfil fixa gramática, sessão, autorização e parada, inspirado no legado, sem prometer compatibilidade com ele nem confirmação elétrica. A implementação e os ensaios de bancada continuam pendentes.

## Primeira entrega: seguir linha

Critérios de verificação propostos:

1. Capturar imagens da Camera Module 2 no Raspberry Pi e detectar a linha em imagens de teste.
2. Verificar em bancada que o Pi envia os comandos pela USB e que o firmware Rust responde, aciona os motores e para quando solicitado.
3. Demonstrar na pista que o robô acompanha a linha em retas e curvas. Verificar que ele para se perder a linha, a câmera ou a comunicação.

Obstáculos, resgate, garra e sensores auxiliares ficam fora dos critérios desse marco. Tolerâncias, velocidade e critérios para recuperação da linha ainda precisam ser definidos em pista.

## Referências e pendências

- No checkout irmão `obr-robot-legacy/`, use `arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` e `docs/hardware/HARDWARE.md` para conferir a montagem da PCB. Para a serial, consulte `raspberry/communication.py` e `raspberry/tests/test_serial_protocol.py`.
- O firmware legado da PCB executa um autoteste com movimento ao iniciar: `READY` não indica o fim do autoteste (`BOOT_TEST_DONE`), e `EMERGENCY_STOP` é o comando que o interrompe. Neste marco, a V2 exige boot/reset sem atuação de motores ou garra, sem autoteste com movimento e com atuação lógica inicialmente travada conforme [1A §2.2](FASE-1A-PROTOCOLO-USB.md#22-produto-de-estados-e-handshake); ENABLE por si não move. Qualquer retorno de autoteste com atuação é mudança futura fora do marco e exige revisão explícita, não uma decisão pendente para iniciar as fases atuais. As ressalvas elétricas de reset/STBY e a confirmação física permanecem em [1C §5](FASE-1C-REFERENCIA-PCB.md#5-especificação-de-partida-da-v2-registro-da-fase-1c).
- Ainda faltam escolher o backend de captura CSI e validar a toolchain AVR, o gravador e o fluxo de implantação no Pi.
- Permanecem pendentes a estratégia concreta para identidades/marcas não reutilizadas e a fronteira comprovável de transporte de 1A; sem prova, não rearma. Boot físico, polaridade, serigrafia, latência e calibração exigem as verificações da fase 10; a integração documental não as substitui.
- A V2 contém apenas o esqueleto Cargo da aplicação. O pacote AVR ainda não foi criado. O repositório público independente da V2 é `https://github.com/danielbraga78/obr-robot-V2`.
- Para o redesenho futuro da PCB, use KiCad e o KiCAD-MCP-Server. No ambiente local, o servidor está restrito à V2 e em modo somente leitura; localize e confirme o projeto-fonte da placa antes de habilitar alterações.
