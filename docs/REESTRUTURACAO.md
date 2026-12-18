# Reestruturação do robô OBR 2026

Veja o [plano de 10 fases](PLANO-10-FASES.md) para as tarefas delegáveis, suas dependências e os critérios que antecedem o primeiro teste no robô.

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
- **Interface Pi–Mega:** para desenvolver os dois lados em etapas, a proposta inicial é partir do protocolo legado de linhas ASCII a 115200 baud e verificar em bancada o movimento, a parada e a perda de comunicação. O formato definitivo do protocolo segue em aberto.

## Primeira entrega: seguir linha

Critérios de verificação propostos:

1. Capturar imagens da Camera Module 2 no Raspberry Pi e detectar a linha em imagens de teste.
2. Verificar em bancada que o Pi envia os comandos pela USB e que o firmware Rust responde, aciona os motores e para quando solicitado.
3. Demonstrar na pista que o robô acompanha a linha em retas e curvas. Verificar que ele para se perder a linha, a câmera ou a comunicação.

Obstáculos, resgate, garra e sensores auxiliares ficam fora dos critérios desse marco. Tolerâncias, velocidade e critérios para recuperação da linha ainda precisam ser definidos em pista.

## Referências e pendências

- No checkout irmão `obr-robot-legacy/`, use `arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` e `docs/hardware/HARDWARE.md` para conferir a montagem da PCB. Para a serial, consulte `raspberry/communication.py` e `raspberry/tests/test_serial_protocol.py`.
- O firmware legado da PCB executa um autoteste com movimento ao iniciar: `READY` não indica o fim do autoteste (`BOOT_TEST_DONE`), e `EMERGENCY_STOP` é o comando que o interrompe. Decidir se a V2 mantém, altera ou remove esse autoteste antes de implementar a inicialização no Mega.
- Ainda faltam escolher o backend de captura CSI e validar a toolchain AVR, o gravador e o fluxo de implantação no Pi.
- A V2 contém apenas o esqueleto Cargo da aplicação. O pacote AVR ainda não foi criado. O repositório público independente da V2 é `https://github.com/danielbraga78/obr-robot-V2`.
