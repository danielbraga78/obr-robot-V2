# Snapshot histórico anterior ao reinício — 19/12/2026

Este arquivo orienta mantenedores que precisam consultar a implementação e os
testes anteriores ao reinício. Não representa o estado ativo nem uma entrega
validada do robô.

## Conteúdo e integridade

- 26 arquivos arquivados com a estrutura relativa original: biblioteca e visão
  em `src/`, testes e fixtures em `tests/`, dois planos e um desenho em
  `docs/superpowers/`.
- 11 cópias de contexto, sem remover suas origens: `Cargo.toml`, `Cargo.lock`,
  `src/main.rs`, `CURRENT_STATUS.md` e sete documentos em `docs/`.
- Um backup adicional do status da raiz em `contexto-raiz/CURRENT_STATUS.md`.
  Os dois backups de status preservam o conteúdo anterior à atualização.
- `INVENTARIO.json` identifica os 38 arquivos originais, suas origens, ações,
  tamanhos, permissões e hashes. `SHA256SUMS` registra apenas esses arquivos
  copiados; não inclui este README, o inventário nem o próprio manifesto.

Antes de remover qualquer uma das 26 origens, foram comparados SHA-256,
tamanho e permissões de todas as 38 origens e cópias, e as 38 entradas do
manifesto foram verificadas. Nenhuma divergência foi encontrada. Nenhum
diretório preexistente foi removido. Os demais 606 arquivos preexistentes da
V2 foram comparados por conteúdo e permissões imediatamente após o
arquivamento, antes das atualizações autorizadas de status.

## Limites das evidências históricas

O status preservado registra uma rodada anterior com 186 testes e
fmt/clippy/test/build aprovados, usando Rust 1.99.1 e
`/tmp/opencode/obr-3a-last`. Esse resultado é histórico: não foram executados
testes ou builds durante este arquivamento, nem do snapshot nem do pacote
ativo resultante.

A preparação de imagem 3A e o trabalho 2C são parciais. O prefixo simulado
até zero não demonstra cadência MOVE, retomada, handshake completo ou
causalidade independente. Runtime do robô, ARM/AVR, câmera CSI, USB físico e
hardware não foram demonstrados. Não interprete planos, testes de fixtures
ou registros históricos como conclusão dessas etapas.

## Verifique o snapshot offline

Em uma máquina com toolchain Rust compatível e após autorização para
testes/build, execute a partir da raiz de `obr-robot-V2/`:

```bash
CARGO_NET_OFFLINE=true \
CARGO_TARGET_DIR=/tmp/opencode/obr-pre-reinicio-validation \
cargo test \
  --manifest-path archive/2026-12-19-pre-reinicio/Cargo.toml \
  --offline --locked
```

Esse comando é uma instrução, não uma execução verificada nesta operação.
Registre o resultado em validação independente. O alvo externo evita
reutilizar ou criar `target/` no snapshot. O pacote ativo continua separado,
com apenas `src/main.rs` como código Rust ativo.

Para conferir os arquivos originais preservados, execute dentro deste
diretório:

```bash
sha256sum --check SHA256SUMS
```

## Referências frágeis e revisão humana

A inspeção anterior à alteração identificou os caminhos históricos de testes
e do plano 2B/2D no item de revisão humana dos dois status ativos. Após o
arquivamento, esses caminhos devem ser lidos com o prefixo
`archive/2026-12-19-pre-reinicio/` na V2; as seções antigas são históricas.
Não foram reescritas referências nos documentos originais ou nas cópias.

Os links locais entre os sete documentos copiados e os planos/desenho
mantêm sua estrutura. Os seguintes links das cópias mudam de alvo e deixam
de resolver após a mudança de profundidade:

| Arquivo no snapshot | Linha original | Referência frágil |
| --- | --- | --- |
| `docs/FASE-1A-PROTOCOLO-USB.md` | 469 | `../../obr-robot-legacy/arduino/firmware/robot_mega_pcb/robot_mega_pcb.ino` |
| `docs/FASE-1A-PROTOCOLO-USB.md` | 470 | `../../obr-robot-legacy/raspberry/communication.py` |
| `docs/FASE-1A-PROTOCOLO-USB.md` | 471 | `../../obr-robot-legacy/raspberry/tests/test_serial_protocol.py` |
| `docs/FASE-1A-PROTOCOLO-USB.md` | 494 | `../../AGENTS.md` |
| `docs/FASE-1B-CONTRATO-VISAO-CONTROLE.md` | 11 | `../AGENTS.md` e `../../AGENTS.md` |

Consulte essas referências a partir dos documentos ativos correspondentes.
Os caminhos no backup `contexto-raiz/CURRENT_STATUS.md` também mantêm o
contexto original da raiz, não o deste diretório. Âncoras Markdown e
referências textuais não receberam validação semântica completa.

Não houve stage, commit, push, acesso a hardware ou rede. A preservação dos
oito rastreados já modificados não equivale à aprovação de seus diffs; o
status da V2 recebeu somente a atualização adicional autorizada.
**A revisão humana do diff continua obrigatória**, inclusive para a
retirada da implementação de visão do pacote ativo.
