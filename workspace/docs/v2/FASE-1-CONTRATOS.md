# Fase 1 — Índice de integração dos contratos

Para quem inicia 2A–2D: use este índice para localizar as autoridades e preparar
fixtures coerentes. A integração é documental, após aprovação estática individual
de 1A–1D; não comprova código, testes executados ou aceite físico. A revisão
independente da integração e a revisão humana continuam necessárias.

## Autoridades e mapa de interfaces

Os documentos se complementam nos seguintes limites; este índice não duplica sua
gramática, tabelas de hardware ou calibração:

| Item e referência | Autoridade | Interface e consumidores |
| --- | --- | --- |
| [1A — USB](FASE-1A-PROTOCOLO-USB.md) | Gramática ASCII, unidades, identidade, sessão, geração, autorização e prazos locais. | Controle Pi → codec/transporte → núcleo Mega; 2C/2D, 4B, 5C/5D e 6A/6C. |
| [1B — Visão e controle](FASE-1B-CONTRATO-VISAO-CONTROLE.md) | Quadro canônico, observação discriminada, época, ordem, perfil e frescor. | Fonte → visão → controle; 2B/2C, 3A–3D, 4A/4B e 5A/5B. |
| [1C — PCB](FASE-1C-REFERENCIA-PCB.md) | Referência extraída do legado para pinos, PWM e polaridade lógica; requisito de partida V2, não confirmação elétrica. | Núcleo Mega → drivers/saídas; 2A, 6B/6D e confirmação física na fase 10. |
| [1D — Casos e métricas](FASE-1D-CASOS-E-METRICAS.md) | Cenários, verdade visual, critérios de desktop e eventos de medição. | Fixtures → avaliação visual/temporal e rodas simuladas; 2B/2C, 7C/7D e 8A–8D. |

### Fluxo e limites de parada

Movimento exige simultaneamente observação `Valida` nova e fresca conforme 1B,
perfil válido, link/sessão operacional e geração/autorização vigentes conforme
1A. Após bloqueio, a retomada exige comando novo; nunca reutiliza movimento
anterior. Uma observação válida não cancela STOP pendente nem habilita
automaticamente.

Distinga cada evidência do fluxo:

| Camada | O que comprova no contrato | O que não comprova |
| --- | --- | --- |
| STOP/zero lógico de 1B | Bloqueio e solicitação pelo controle. | Emissão ao transporte. |
| Emissão ao transporte simulado | Evento `t_stop` definido em 1D. | Recepção/aceitação pelo Mega ou rodas zeradas. |
| Zero lógico do Mega antes de ACK (1A) | Revogação e saída lógica zero antes da confirmação. | Rodas simuladas a zero ou parada física. |
| Rodas simuladas em zero (1D) | Evento `t_zero`, sob modelo e causalidade registrados. | Frenagem ou imobilidade do robô real. |
| Parada física | Pendente de ensaio na fase 10. | Não pode ser inferida de ACK, zero lógico ou simulação. |

Boot/reset deste marco não aciona motores nem garra, não executa autoteste com
movimento e começa com atuação lógica travada conforme
[1A §2.2](FASE-1A-PROTOCOLO-USB.md#22-produto-de-estados-e-handshake).
ENABLE por si só não move. A referência LOW/LOW e duty zero de
[1C §5](FASE-1C-REFERENCIA-PCB.md#5-especificação-de-partida-da-v2-registro-da-fase-1c)
descreve saídas após inicialização pelo firmware, não o estado elétrico durante
reset; STBY e a montagem ainda exigem confirmação física.

### Coordenadas, unidades e relógios

- Use x crescente para a direita no quadro canônico completo. A posição horizontal
  e seus erros são medidos na linha horizontal `y_ref`, válida dentro da ROI
  (região de interesse), com conversão ROI → quadro conforme
  [1B §3](FASE-1B-CONTRATO-VISAO-CONTROLE.md#3-coordenadas-orientação-e-região-de-interesse).
- Não confunda `d` (linha verdadeira menos eixo) com `e_vis` (detecção menos verdade):
  veja [1D — Visão](FASE-1D-CASOS-E-METRICAS.md#visão). Erro em pixels não é
  comando em milésimos: 1A define `vx` positivo para avanço, `wz` positivo para
  giro horário/direita e `vy=0` neste marco. A conversão de controle e a
  calibração não são fornecidas por esse sinal.
- Os **200 ms de idade máxima** são provisórios de fixture, com relógio
  controlado: fresco em `<200 ms`, expirado em `>=200 ms`, conforme
  [1B §7](FASE-1B-CONTRATO-VISAO-CONTROLE.md#7-frescor-ordem-e-atuação).
  Não são timeout USB nem orçamento adicional de parada.
- Lease de **150 ms** desde o último MOVE aceito e sessão de **400 ms**
  desde CONFIRM, renovada somente por HEARTBEAT atual aceito, são prazos
  independentes do Mega; veja
  [1A §3.1](FASE-1A-PROTOCOLO-USB.md#31-prazos-independentes).
  Nesse mesmo contrato, prazo de ACK, cadências de publicação/heartbeat e limite
  de escrita têm eventos próprios; não os derive da idade do quadro.
- Para C7/C8, preserve exatamente `t0`, `t_stop`, `t_zero` e intervalos de
  [1D — Tempo de parada](FASE-1D-CASOS-E-METRICAS.md#tempo-de-parada).
  Os limites de emissão de parada não são o teto de **50 ms de ciclo**, medido
  com relógio monotônico real em
  [1D — Tempo de ciclo](FASE-1D-CASOS-E-METRICAS.md#tempo-de-ciclo),
  nem a cadência de publicação MOVE de 1A.

Em C7/C8 nominais, prepare a fixture com saída inicialmente não zero, registre
saúde do link/sessão, último MOVE aceito e renovações pertinentes, modelo de rodas
e entrega simulada. Demonstre que o lease não expirou antes de a parada sob teste
causar o zero. Em C8, pare a câmera, não o tráfego saudável por suposição:
preserve apenas comandos novos elegíveis enquanto a observação ainda for fresca,
conforme 1A/1B. Se o corte local ocorrer primeiro, registre cenário de proteção
distinto, não confirmação da parada C7/C8. Não ajuste prazos para esconder essa
diferença. 2C, 7D e 8C–8D devem implementar e verificar essa instrumentação.

## Marcos de verificação para as próximas tarefas

Os marcos abaixo são entregas futuras, não verificações executadas:

| Tarefa | Evidência a preparar |
| --- | --- |
| 2A | Pacote AVR isolado, artefato mínimo e comando reproduzível; nenhuma gravação. Usar partida de 1A/1C como requisito, sem alegar prova elétrica pelo build. |
| 2B | Fixtures determinísticas com verdade, orientação/ROI e referência canônica de 1B; janelas e casos de 1D, distinguindo `d` de `e_vis`. |
| 2C | Relógio controlável, fonte falsa, transporte em memória e eventos rastreáveis; expiração silenciosa, STOP pendente, reconexão sem reutilização e precondições causais C7/C8. |
| 2D | Dados compartilhados derivados dos vetores de 1A: framing, limites, correlação, Q no despacho, geração, prioridades, deadlines e rejeições. |
| 4B/5D/6C | Implementar bloqueios, sessão, filas, lease e rearme, com identidades não reutilizadas e fronteira de transporte comprovável. |
| 7D/8C–8D | Verificar quadro → comando → saída → parada; separar falhas visuais, corte local e parada nominal com registros causais e relógios apropriados. |
| 9D/10 | Revisar prontidão antes de qualquer ensaio físico; confirmar na fase 10 o que simulação e compilação não demonstram. |

Consulte o [plano de 10 fases](PLANO-10-FASES.md) para dependências e escopo;
esta tabela não altera as fases nem autoriza sua execução.

## Aceite documental e ponte para validação

Use este checklist na revisão da integração:

- [ ] Conferir links, autoridades e coerência entre observação, autorização e
  comando novo, sem confundir as cinco camadas de parada.
- [ ] Conferir sinais, referências canônicas, unidades e matriz de relógios
  sem duplicar ou redefinir parâmetros dos contratos.
- [ ] Conferir partida travada sem atuação, ressalvas elétricas e precondições
  causais C7/C8 nas futuras fixtures.
- [ ] Obter validação documental independente e revisão humana do diff;
  só depois atualizar `CURRENT_STATUS.md` no escopo autorizado.
- [ ] Nas fases de implementação, registrar comandos e resultados reais dos
  testes, vinculados aos critérios de 1A–1D; aceite documental não os substitui.

Permanecem pendentes a implementação Rust no Pi e AVR, a estratégia concreta de
não reutilização de identidades/marcas e a prova da fronteira de transporte
(sem prova, não rearma), o backend CSI, os builds e as verificações executáveis.
Boot físico, polaridade, serigrafia/conector↔roda, latência e parada real exigem
provas na fase 10; conversão para saídas, tolerâncias e parâmetros físicos exigem
calibração. O autoteste com atuação não é decisão pendente para iniciar as fases
deste marco: qualquer retorno dele é mudança futura fora do escopo, com revisão
explícita.
