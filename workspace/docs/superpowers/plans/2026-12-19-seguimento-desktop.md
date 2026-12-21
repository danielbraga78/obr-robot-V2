# Seguimento desktop — plano de implementação

> **Para agentes executores:** use a skill `executing-plans` para executar cada tarefa atribuída. A distribuição às equipes pertence exclusivamente ao orquestrador; especialistas não delegam. Acompanhe os passos pelas caixas de seleção. Não faça stage, commits, push ou integração automática.

**Objetivo:** restaurar seletivamente a base desktop e implementar/testar percepção 3B–3D e controle 4A–4D com comunicação explicitamente simulada, sem hardware.

**Arquitetura:** preserve a preparação emprestada de imagem do snapshot e acrescente módulos puros de segmentação, geometria e controle. Separe envelope temporal de payload discriminado, publique observações em FIFO e use relógio lógico e transporte em memória nos testes. Não integre o executável `main.rs`, protocolo USB real, firmware ou rodas simuladas neste recorte.

**Stack:** Rust edição 2024, pacote `obr-robot`, biblioteca `obr_robot`, somente biblioteca padrão; Cargo offline e lock preservado. A versão histórica registrada é Rust 1.99.1, não uma MSRV inferida.

**Desenho:** [seguimento desktop](../specs/2026-12-19-seguimento-desktop-design.md). **A aprovação expressa do desenho foi informada em conversa pelo solicitante deste plano; seu arquivo ainda contém “proposto/NÃO aprovado”.** Este plano registra a discrepância sem editar o desenho. Aprovação do desenho não aprova este plano, novos parâmetros ou futuros diffs críticos.

## Restrições globais

- Esta rodada cria somente este plano. Restauração, código, testes, builds e atualização de status são passos futuros, sujeitos à autorização de execução; nenhum foi executado aqui.
- Sem commits por proibição do usuário, inclusive nos pontos em que a skill sugere commit. Entregar diffs e evidências para revisão.
- Preservar integralmente `archive/2026-12-19-pre-reinicio/`; copiar, nunca mover ou editar originais. Não escrever `target/` no snapshot.
- Confirmar caminhos reais, conflitos e autorização antes de escrita; não sobrescrever trabalho preexistente. Fazer backup com permissões de arquivo crítico existente antes de alterá-lo, em diretório autorizado.
- Sem dispositivos, câmera, serial, rede, sudo, AVR global, instalação de dependências ou dados de produção. Testes somente com fixtures, mocks e diretórios temporários.
- GRAY8, um canal, layout exato, aritmética checked, orientação antes da ROI, coordenadas canônicas globais e envelope preservado conforme [1B](../../FASE-1B-CONTRATO-VISAO-CONTROLE.md).
- Somente `Valida` contém geometria/erro/confiança/ângulo. Ausência de linha ou ângulo não vira zero; não reutilizar geometria antiga.
- Só ativação explícita de época inédita da fonte inicializa `M` vazio. STOP, vencimento, perda, heartbeat e reconexão preservam `M`.
- Frescor estrito `idade < IDADE_MAXIMA`; fixture explícita `200_000 µs`. Limiar explícito de confiança `0,5` na fixture, sem fallback de configuração.
- FIFO por ordinal exclusivo, lote cortado no início do evento, um `agora`; vencimentos/bloqueios antes das entregas. STOP não é cancelado por outra entrega no evento.
- Reconexão não reinicia fonte. Retomada requer parada tratada, link e rearme/autorização simulados explícitos em evento posterior, aquisição após interrupção e comando novo.
- Em [1A](../../FASE-1A-PROTOCOLO-USB.md), HEARTBEAT atual aceito renova apenas sessão; MOVE aceito renova lease. O dublê não implementa nem valida 1A.
- 3A/2C continuam parciais; zero lógico não prova emissão serial, rodas zeradas, C7/C8/C9 completos ou segurança física.
- Revisão humana obrigatória antes de integrar alterações críticas ou de segurança. Nenhum agente pode substituir essa revisão por resultado de testes.

## Foco da revisão

Os cinco riscos adicionais recebem testes nas tarefas indicadas:

1. Fundo sombreado confundido com linha, sobretudo `140→105` sob `3/4`: nunca aprovar a hipótese por conectividade apenas (T3/T4).
2. Confirmação/rearme atrasado de uma parada anterior: não liberar a parada corrente (T6/T7).
3. Regressão de relógio e esgotamento de ordinal/identificadores: bloquear sem wrap ou limpar `M` para contornar o limite (T2/T6).
4. Payload numérico malformado em envelope duplicado/alheio: decidir descarte temporal antes do payload, sem revogar ativa fresca indevidamente (T6).
5. Janela visual/benchmark escolhida depois dos resultados ou vetor inválido omitido: conservar denominadores e distinguir falha do detector de ensaio inválido (T8/T9).

## 1. Fontes verificadas e restauração exata

Todos os caminhos deste plano são relativos a `obr-robot-V2/`, salvo indicação. Para a tabela, `S = archive/2026-12-19-pre-reinicio/`. Cada linha significa **copiar `S + caminho` para `caminho`**, inicialmente byte a byte e preservando permissões.

As dependências foram identificadas nos imports/declarações, não por compilação nesta rodada:

| Caminho a restaurar | Dependência direta e motivo |
| --- | --- |
| `src/lib.rs` | Declara `vision`; permite os testes importarem `obr_robot`. |
| `src/vision/mod.rs` | Declara `quadro` e `preparacao`. |
| `src/vision/quadro.rs` | Só `std`; envelope, épocas, entrada e validação do quadro. |
| `src/vision/preparacao.rs` | `vision::quadro`; ROI, orientação, vista emprestada e conversão local/global. |
| `tests/fixtures/vision_2b.rs` | Só `std`; geração determinística e verdade, sem detector. |
| `tests/vision_2b.rs` | `fixtures/vision_2b.rs`; caracterização das receitas. |
| `tests/preparacao_3a.rs` | Biblioteca `vision::{quadro,preparacao}`; testes de layout/domínio. |
| `tests/preparacao_3a_fixtures.rs` | Biblioteca e `fixtures/vision_2b.rs`; conversão e preservação de pixels/envelope. |
| `tests/fixtures/clock_2c.rs` | Só `std`; relógio controlável sem wrap. |
| `tests/clock_2c.rs` | `fixtures/clock_2c.rs`; regressão do relógio. |
| `tests/fixtures/frames_2c.rs` | `fixtures/vision_2b.rs` pelo caminho irmão; fila falsa e estados de fonte. |
| `tests/frames_2c.rs` | `fixtures/frames_2c.rs` e tipos 2B reexportados ali. |
| `tests/fixtures/transport_2c.rs` | `std::{rc,cell,collections}`; fluxo de bytes em memória. |
| `tests/transport_2c.rs` | `fixtures/transport_2c.rs`; desconexão e leitura fragmentada. |
| `tests/integration_2c.rs` | As três fixtures 2C, mais 2B transitivamente; caracteriza tempo/fonte/transporte. |

São **15 cópias**, não restauração completa. `Cargo.toml` ativo e arquivado consultados têm o mesmo pacote/edição e nenhuma dependência; manter o manifesto ativo e `Cargo.lock`. Cargo descobre `src/lib.rs` e testes de integração sem entradas adicionais. Não copiar `src/main.rs`, manifestos, contratos, planos históricos, `trace_2c`, `oracle_2c`, `oracle_c8_2c`, `protocol_2d` ou seus testes. Os oráculos antigos não são o controlador novo e sua exclusão não significa falha dos testes históricos.

Limites importantes das cópias:

- `frames_2c` usa tipos próprios de época/envelope e não normaliza replay. O adaptador de testes deve fazer conversão explícita, sem confundir mudança de fonte com link.
- `FilaFrames` filtra época na publicação; casos de época alheia do controlador devem entrar pela fila nova de observações, não ser filtrados antes do teste.
- `integration_2c` antigo demonstra injeção em dublês, não handshake, controle, causalidade até rodas ou timestamp comparável por si só.
- Não importar arquivos do snapshot diretamente nos testes ativos. Após restaurar, todos os `#[path]` resolvem sob `tests/`; o snapshot permanece independente.

## 2. Mapa dos arquivos novos e responsabilidade

O integrador é o único escritor de `src/lib.rs`, `src/vision/mod.rs` e `src/control/mod.rs`, sempre em passos seriais. Os implementadores abaixo não alteram registros de módulos.

| Arquivos novos | Responsabilidade/tarefa |
| --- | --- |
| `src/vision/observacao.rs`; `tests/observacao_desktop.rs` | Tipos de payload, geometria e validação compartilhada (T2). |
| `tests/support/mod.rs`; `tests/support/cenarios.rs`; `tests/cenarios_desktop.rs` | Adaptadores 2B/2C e extensões de verdade independente (T2). |
| `src/vision/segmentacao.rs`; `tests/segmentacao_desktop.rs` | Máscara e evidência local/global (T3). |
| `src/vision/geometria.rs`; `tests/geometria_desktop.rs` | Trilhas, ambiguidade, confiança e geometria (T4). |
| `src/vision/pipeline.rs`; `tests/pipeline_desktop.rs` | Composição 3A–3C e mapeamento de erros (T5). |
| `src/control/fila.rs`; `src/control/temporal.rs`; `tests/temporal_desktop.rs` | FIFO, épocas, frescor, ativa e parada pendente (T6). |
| `src/control/seguimento.rs`; `tests/seguimento_desktop.rs` | Correção, velocidade e suavização subordinadas a STOP (T7). |
| `tests/support/simulacao.rs`; `tests/seguimento_integrado.rs` | Comunicação/supervisão simuladas e composição 4D (T8). |
| `tests/support/metricas.rs`; `tests/metricas_desktop.rs`; `tests/ciclo_desktop.rs` | Critérios 1D, relatório e benchmark explícito (T9). |

Só T1 restaura os 15 arquivos; não os distribuir para cópia concorrente. Preservar `.gitkeep`. `src/main.rs`, `src/hardware/`, manifestos e firmware ficam fora do diff planejado. Qualquer necessidade de dependência extra ou alteração desse escopo exige revisão do plano.

## 3. Contratos tipados a congelar em T2

As assinaturas desta seção são decisões de interface para a implementação futura, não código já existente. Use `Debug/Clone/PartialEq` quando apropriado; tipos com `f64` não implementam `Eq`.

### Observação e domínio

Reutilize sem renomear `vision::quadro::{Envelope,EpocaFonte,QuadroEntrada,ErroPreparacao}` e `vision::preparacao::{ConfigPreparacao,ImagemPreparada,Roi,Ponto,PontoReal}`. O snapshot já fornece `preparar(QuadroEntrada<'a>, ConfigPreparacao) -> Result<ImagemPreparada<'a>, ErroPreparacao>`.

Em `vision/observacao.rs`, defina os tipos públicos:

```rust
pub struct DominioGeometria {
    pub largura: u32, pub altura: u32, pub roi: Roi, pub y_ref: u32,
}
pub struct LinhaValida {
    pub x_centroide: f64, pub y_ref: u32, pub erro_lateral: i64,
    pub confianca: f64, pub angulo_graus: Option<f64>,
}
pub enum MotivoInvalida {
    Preparacao(ErroPreparacao), Configuracao, Aritmetica,
    NaoFinito, GeometriaForaDoDominio, PayloadMalformado,
}
pub enum Payload {
    Valida(LinhaValida), Ausente, Ambigua,
    Invalida { motivo: MotivoInvalida },
}
pub struct Observacao { pub envelope: Envelope, pub payload: Payload }
pub fn validar_linha(
    linha: &LinhaValida, dominio: DominioGeometria, limiar: f64,
) -> Result<(), MotivoInvalida>;
pub fn quantizar_erro(x: f64, largura: u32)
    -> Result<(u32, i64), MotivoInvalida>;
pub fn angulo(distante: PontoReal, proximo: PontoReal,
    largura: u32, altura: u32) -> Result<Option<f64>, MotivoInvalida>;
```

`validar_linha` verifica também coerência do erro com o centroide quantizado, `y_ref`, ROI e limiar. O produtor 3C primeiro verifica configuração/domínios/números e só então classifica escore finito abaixo do limiar como `Ambigua`, sem construir `Valida`. No consumidor, escore abaixo do limiar dentro de um payload já declarado `Valida` viola a variante recebida: retorna `PayloadMalformado` e resulta em `Invalida`. O consumidor só inspeciona o payload depois da elegibilidade temporal. NaN/infinito/fora do domínio sempre resulta em `Invalida`, sem ocultar violação geométrica por confiança baixa.

Para `angulo`, pontos finitos dentro do quadro mas sem par orientado adequado retornam `Ok(None)`; entradas não finitas/fora do domínio são erro, não ausência. Na extração, oriente os pontos para `y_distante < y_proximo` antes de chamar.

### Segmentação e geometria

Em `segmentacao.rs`, defina `ModoSegmentacao::{Global { limiar: u8 }, Local { raio: u32, vizinhanca: u32, contraste_min: f64 }}` e `ConfigSegmentacao { pub modo: ModoSegmentacao, pub fundo_min_ausencia: u8 }`. Defina `Mascara { pub dominio: DominioGeometria, pub pixels: Vec<bool>, pub evidencia_residual: bool }`, em ordem de linhas locais, exatamente `roi.largura × roi.altura` itens. Consistência da máscara também é validada por 3C.

```rust
pub fn segmentar(imagem: &ImagemPreparada<'_>, config: &ConfigSegmentacao)
    -> Result<Mascara, MotivoInvalida>;
// Em geometria.rs:
pub struct ConfigGeometria {
    pub largura_min: u32, pub largura_max: u32,
    pub y_inicio: u32, pub y_fim: u32, // globais, faixa semiaberta
    pub suporte_min: u32, pub deslocamento_max: u32,
    pub limiar_confianca: f64,
}
pub fn estimar(mascara: &Mascara, config: &ConfigGeometria) -> Payload;
// Em pipeline.rs:
pub fn observar(entrada: QuadroEntrada<'_>, preparacao: ConfigPreparacao,
    segmentacao: &ConfigSegmentacao, geometria: &ConfigGeometria) -> Observacao;
```

O pipeline guarda o envelope antes de validar layout, produzindo `Invalida` com envelope original em caso de erro. Falha/ausência de envelope é representada somente na entrada temporal descrita a seguir, não fabricando `Observacao`.

### Fila, supervisão e controle

Em `control/fila.rs`, `EntradaObservacao { pub envelope: Option<Envelope>, pub dominio_comparavel: bool, pub payload: Payload }`, `Entrega { pub ordinal: u64, pub entrada: EntradaObservacao }`, e `ErroFila::{OrdinalEsgotado,Capacidade}`. `FilaObservacoes` possui `nova(capacidade: usize) -> Self`, `publicar(EntradaObservacao) -> Result<u64,ErroFila>`, `retirar_lote() -> Vec<Entrega>` e `limpar()`. Só a fila atribui ordinal; limpar não reinicia seu contador. Capacidade zero ou overflow bloqueia publicação e deve ser comunicado ao controlador como falha local.

Em `control/temporal.rs`, defina:

```rust
pub struct PerfilTemporal {
    pub dominio: DominioGeometria, pub limiar_confianca: f64,
    pub idade_maxima_us: u64,
}
pub enum AutorizacaoSimulada { Revogada, Concedida { parada_id: u64 } }
pub enum EventoLacuna { Nenhum, Inicio, Encerrar }
pub struct ContextoEvento {
    pub agora_us: u64,
    pub ativar_fonte: Option<EpocaFonte>,
    pub link_operacional: bool,
    pub autorizacao: AutorizacaoSimulada,
    pub parada_tratada: Option<u64>,
    pub falha_local: bool,
    pub configuracao_seguimento_valida: bool,
    pub lacuna: EventoLacuna,
}
pub struct Ativa { pub envelope: Envelope, pub linha: LinhaValida }
pub enum Permissao {
    Bloqueada, Stop { parada_id: u64 },
    Apta { ativa: Ativa, lacuna_reduzida: bool },
}
pub struct EstadoTemporal {
    pub epoca: Option<EpocaFonte>, pub marcador: Option<u64>,
    pub ativa: Option<Ativa>, pub parada_id: u64,
    pub stop_pendente: bool, pub bloqueio_desde_us: Option<u64>,
}
pub struct ResultadoTemporal {
    pub permissao: Permissao, pub estado: EstadoTemporal,
}
```

`ControladorTemporal::novo(perfil: Option<PerfilTemporal>) -> Self`, `definir_perfil(&mut self, Option<PerfilTemporal>)` e `evento(&mut self, ContextoEvento, &mut FilaObservacoes) -> ResultadoTemporal` são a interface. Acrescente `bloquear_falha(&mut self, agora_us: u64) -> ResultadoTemporal` para finalizar o mesmo evento com STOP após falha de cálculo do seguidor: preserva `M`, não drena fila nem processa rearme novamente. Estado interno privado mantém épocas já usadas, último `agora`, número do evento da parada, início de lacuna e identificadores checked. `None`/perfil inválido ou `configuracao_seguimento_valida=false` bloqueia também avanço de `M`.

Parada recebe ID monotônico: coalescer solicitações enquanto pendente, sem renovar seu instante; bloqueio novo após retomada gera outro ID. Aceite de parada e autorização precisam referir o ID corrente e ocorrer em evento posterior à solicitação. Persistir bloqueio não deve emitir novos IDs indefinidamente. Exaustão ou regressão do relógio mantém bloqueio terminal da instância, sem wrap. Falha local recuperável, como envio simulado recusado, mantém STOP pendente até tratamento/rearme explícitos, sem impedir para sempre o teste de reconexão. Registre a falha como diagnóstico, nunca como época nova.

Em `control/seguimento.rs`, `PerfilSeguimento` tem campos `k_erro`, `k_angulo`, `wz_max`, `vx_nominal`, `vx_min`, `vx_max`, `vx_sem_angulo`, `vx_lacuna`, `variacao_vx_por_s`, todos `f64` explícitos, finitos e não negativos, com mínimos/tetos consistentes. Defina `Comando { pub id: u64, pub envelope: Envelope, pub vx: f64, pub wz: f64 }` e `AcaoLogica::{Bloqueada,Stop { parada_id: u64 },Movimento(Comando)}`.

`Seguidor::novo(perfil: Option<PerfilSeguimento>) -> Self`, `perfil_valido(&self) -> bool` e `decidir(&mut self, agora_us: u64, permissao: &Permissao) -> AcaoLogica` compõem 4A/4C. Valores `vx/wz` são **componentes lógicas normalizadas**, não mm/s, graus/s ou bytes 1A. Nenhum codec/conversão serial faz parte deste plano. A composição informa `perfil_valido()` antes de chamar o supervisor, impedindo avanço de `M` com configuração obrigatória inválida. Falha numérica posterior devolve `Bloqueada`; T8 chama `bloquear_falha` e coleta STOP no mesmo ciclo, sem executar outro evento temporal.

## 4. Parâmetros iniciais e limite de viabilidade

Estes valores são **decisões propostas de ensaio deste plano**, não extraídos da aprovação do desenho nem calibração universal:

- Visão: perfil histórico de ROI/referência, confiança `0,5`, modo local `raio=12`, `vizinhanca=4`, `contraste_min=20`, `fundo_min_ausencia=140`; modo global `limiar=120` somente como comparação limitada.
- Geometria: larguras `3..=15 px`, faixa global `[350,450)`, suporte mínimo `10` linhas, deslocamento máximo `3 px` entre linhas adjacentes. A faixa contém `y_ref=400`; outras dimensões exigem perfil explicitamente compatível, nunca hardcode.
- Controle: `k_erro=0,01/px`, `k_angulo=0,005/grau`, `wz_max=1`, `vx_nominal=0,5`, `vx_min=0`, `vx_max=0,5`, `vx_sem_angulo=0,2`, `vx_lacuna=0,1`, `variacao_vx_por_s=2`. Capacidade da FIFO de ensaio: `256`.

Local: estime por pixel o percentil superior de 75% da janela horizontal de raio configurado (posição `floor(3×(n−1)/4)` na lista ordenada). Marque candidato quando a diferença entre essa referência e o pixel for pelo menos `contraste_min`. No modo local, valide depois cada intervalo máximo contíguo: vizinhanças de ambos os lados devem existir e suas médias exceder a média do intervalo pelo mesmo mínimo. Sem flancos ou contraste bilateral, não aceite o intervalo como hipótese. O modo global permanece a máscara bruta de comparação, sem esse filtro local, e não é selecionado como detector aprovado por suas características isoladas.

Retenha `evidencia_residual` quando houver candidato rejeitado ou pixel abaixo de `fundo_min_ausencia`; máscara sem candidato e sem evidência é `Ausente`, com evidência é `Ambigua`. Isso impede tratar todo escuro como pista vazia. Valide contraste positivo, finito e `<=255`, raio/vizinhança positivos e operações de tamanho checked; janelas de referência são recortadas à ROI, mas flancos incompletos não são inventados.

**Gate de viabilidade T3/T4:** uma faixa de sombra pode ser visualmente indistinguível de uma linha. Não há algoritmo universal prometido. Fixe os vetores adversariais antes de ajustar parâmetros; se o perfil aceitar fundo como linha nesses vetores, o gate falha. Não resolver relaxando os testes ou consultando a verdade em produção: apresentar evidência, bloquear a promoção do detector e pedir revisão do modelo/perfil. Testes de controle com observações sintéticas podem continuar independentemente, sem declarar percepção pronta.

## 5. Ordem, equipes e posse de arquivos

O orquestrador atribui trabalho conforme os perfis do projeto, não cria novas sessões/delegação recursiva. Dependências: **T1 → T2 → (T3 → T4 → T5)** e **T2 → T6 → T7**; **T5+T7 → T8 → T9 → T10**. A trilha T3–T5 pode correr em paralelo à trilha T6–T7, com arquivos distintos e interfaces congeladas. T7 aguarda os tipos compiláveis produzidos por T6. T8 só começa após gates desses módulos.

| Papel | Escopo e exclusões |
| --- | --- |
| `subagent-diagnostico` | Confirmar fontes, destinos, conflitos e dependências em T1; somente leitura. |
| `subagent-arquitetura` | Conferir contratos/interfaces T2; não editar arquivos compartilhados de executores. |
| `subagent-implementacao` | Código dos módulos atribuídos; um escritor por arquivo/tarefa, sem delegar. |
| `subagent-testes` | Escrever testes nos arquivos da tarefa antes da implementação, depois entregar posse ao implementador; nunca escrever simultaneamente no mesmo arquivo. |
| `subagent-revisao` | Revisor independente por gate, sem edição; priorizar defeitos, não só estilo. |
| `subagent-seguranca` | Revisar snapshot, autorização, bloqueios e distinção lógico/físico; sem operar hardware. |
| `subagent-validacao` | Após autorização, somente verificações offline pertinentes, sem reparar fontes. |
| `subagent-documentacao` / integrador designado | Integrador com permissão de implementação registra módulos serialmente; documentação relata resultados em T10 após autorização específica, sem editar código. |

Use só os especialistas úteis em cada onda; não iniciar seis tarefas artificiais. Leitores podem revisar em paralelo, escritores recebem arquivos distintos. Troca de assinatura exige parar dependentes e atualizar plano por autorização, não improvisar interfaces divergentes.

## 6. Tarefas executáveis

Os comandos seguintes são **instruções futuras não executadas**. Execute em `obr-robot-V2/`, como usuário comum, sem sudo. Para comandos Cargo de teste/build/lint, passe no ambiente do processo `CARGO_NET_OFFLINE=true` e `CARGO_TARGET_DIR=/tmp/opencode/obr-seguimento-desktop`; não altere configuração global. Se faltar toolchain/cache, registre bloqueio: não instalar nem habilitar rede. Cada teste filtrado precisa mostrar pelo menos um teste executado; “0 tests” não é verde.

### T1. Restaurar e caracterizar o subconjunto exato

**Arquivos:** somente as 15 cópias da seção 1. **Responsável:** integrador, após diagnóstico e autorização. **Interfaces:** preserva APIs históricas de preparação e dublês; não produz detector/controlador.

- [ ] Confirmar fontes/destinos reais e ausência de conflitos; comparar origens com `INVENTARIO.json`/`SHA256SUMS` sem atualizar os manifestos. Se algum destino existir, parar para decisão, não sobrescrever.
- [ ] Copiar primeiro os sete arquivos `tests/*.rs` da tabela e as quatro fixtures; registrar `cargo test --offline --locked --test preparacao_3a` falhando pela ausência de `obr_robot::vision` no ativo. É falha estrutural esperada, não prova de bug comportamental.
- [ ] Copiar os quatro arquivos `src/` da tabela, preservando bytes/permissões; conferir as 15 cópias e que nenhuma origem foi alterada.
- [ ] Rodar `cargo test --offline --locked --test vision_2b --test preparacao_3a --test preparacao_3a_fixtures --test clock_2c --test frames_2c --test transport_2c --test integration_2c`; esperar saída exit 0 e testes efetivamente executados, sem prometer a contagem 186.
- [ ] Submeter diff da restauração à revisão independente/humana; não “corrigir” snapshot para fazer cópia passar. Caracterização já verde não é comportamento novo.

### T2. Congelar tipos e preparar vetores novos

**Criar:** `src/vision/observacao.rs`, `tests/observacao_desktop.rs`, `tests/support/mod.rs`, `tests/support/cenarios.rs`, `tests/cenarios_desktop.rs`. **Integrador modifica:** `src/vision/mod.rs`, `src/lib.rs`; cria `src/control/mod.rs` com registros das tarefas seguintes somente quando seus arquivos existirem.

**Consome:** tipos históricos; **produz:** seção 3, adaptadores e cenários tipados. Em `support/cenarios.rs`, defina `Cenario { pub id: &'static str, pub quadro: vision_2b::Quadro, pub perfil: vision_2b::Perfil, pub x_verdade: Option<u32> }`, `entrada(&Cenario) -> QuadroEntrada<'_>`, `baixo_contraste_sombreado() -> Cenario`, `fundo_sombreado(largura_faixa: u32) -> Cenario`. Use `#[path="../fixtures/vision_2b.rs"]` nesse arquivo para os tipos históricos; `support/mod.rs` só declara módulos, sem tipos duplicados.

- [ ] Escrever `quantizacao_roi_e_nao_finitos`: `quantizar_erro(320.5,640)==Ok((321,1))`, `quantizar_erro(318.5,639)==Ok((319,0))`, bordas `−320/+319` em 640; NaN/infinito/coluna 640 são erro. `validar_linha` rejeita erro inconsistente e domínio fora da ROI; testar limiar inválido separadamente de confiança baixa.
- [ ] Escrever `angulo_opcional_nao_e_zero`: pontos `(420,300)/(320,400)` dão `Some(45)`, espelho `Some(-45)`, par com y iguais dá `None`; NaN é erro. Não atribuir esses ângulos às receitas históricas inclinadas.
- [ ] Rodar `cargo test --offline --locked --test observacao_desktop`; registrar vermelho inicial por API ausente e, após stubs, por asserção/erro retornado. Implementar funções da seção 3 e repetir até verde.
- [ ] Escrever `combinacao_tem_valores_75_105`: gerar baixo contraste e aplicar sombra somente em pixels na região histórica, conservando padding/envelope; verificar linha `75`, fundo `105` na região e `100/140` fora. `fundo_sombreado` não tem verdade de linha; suas faixas devem incluir larguras `9`, `40` e `160`.
- [ ] Rodar `cargo test --offline --locked --test cenarios_desktop`, demonstrar vermelho pela extensão ausente e implementar os adaptadores/extras até verde. Mapear formatos/orientações exaustivamente, sem converter entrada inválida em GRAY8.
- [ ] Revisão independente congela tipos; os fixtures restaurados não são editados. Registros `mod` pertencem somente ao integrador.

### T3. Implementar máscara global/local e evidência residual

**Criar:** `src/vision/segmentacao.rs`, `tests/segmentacao_desktop.rs`. **Consome:** preparação e cenários T2. **Produz:** `segmentar`, tipos e layout da seção 3. Dependências: T2.

- [ ] Escrever `global_120_nao_separa_75_105`: na extensão, a máscara global marca ambos. A asserção caracteriza a limitação, não aprova o detector. Escrever `local_requer_dois_flancos`: fundo constante não gera hipótese; borda unilateral e flanco cortado não passam; linha com flancos `105` e interior `75` satisfaz contraste `20`.
- [ ] Escrever `padding_e_orientacao_nao_alteram_mascara`: buffers reorientados fisicamente com metadado correspondente produzem mesma máscara; variar padding não muda saída, entrada permanece igual. Incluir largura 639, stride igual/maior, ROI deslocada e todas as orientações.
- [ ] Rodar `cargo test --offline --locked --test segmentacao_desktop`; após API/stubs, exigir falha por contraste/flanco incorreto antes de implementar o algoritmo local da seção 4.
- [ ] Implementar `segmentar`; testar contraste `NaN`, infinito, zero/negativo, raio/vizinhança zero, falhas aritméticas e máscara com comprimento exato. Contraste não pode ser omitido na variante local tipada; ausência do perfil na futura fronteira de configuração deve bloquear, não criar default. Repetir comando até verde e rodar regressão T1.
- [ ] Revisar dados adversariais com segurança/testes antes de T4. Não declarar que máscara local prova linha nem que resolve faixa de sombra indistinguível.

### T4. Extrair trilhas, ambiguidade e geometria

**Criar:** `src/vision/geometria.rs`, `tests/geometria_desktop.rs`. **Consome:** máscara/ConfigGeometria; **produz:** `estimar -> Payload`, sem envelope novo.

- [ ] Escrever `trilha_unica_em_y_ref`: máscara conhecida com faixa vertical em x global `360`, `y_ref=400` produz erro `+40`; x `280` produz `−40`. Usar centro do intervalo, conversão global antes da quantização e confiança `linhas_com_suporte/faixa_altura`. Aceitar exatamente `0,5`, rejeitar abaixo como `Ambigua`.
- [ ] Escrever `nao_escolhe_ramo`: duas trilhas incompatíveis, divisão/junção ou cruzamento dentro da faixa → `Ambigua`; máscara vazia sem evidência → `Ausente`; evidência residual/ROI toda escura → `Ambigua`. Máscara de tamanho/domínio inválido → `Invalida`.
- [ ] Rodar `cargo test --offline --locked --test geometria_desktop`, registrar vermelho comportamental com extrator mínimo antes da seleção de trilhas; implementar associação em linhas adjacentes por distância entre centros `<= deslocamento_max`, sem atravessar linha sem suporte. Qualquer associação múltipla na hipótese analisada impede seleção.
- [ ] Para ângulo, usar centros da linha mais distante e mais próxima com suporte na trilha dentro da faixa; um único ponto dá `None`. Não extrapolar a `y_ref` ausente nem esconder resultado não finito.
- [ ] Acrescentar `fundo_sombreado_nunca_valida` usando T2/T3 e verdades negativas fixadas. Verificar também linha real sob combinação: se bloquear, registrar falha visual, não êxito. Rodar o mesmo comando e regressão T3; se houver falso positivo nas faixas adversariais, **parar promoção de percepção e aplicar gate da seção 4**.
- [ ] Revisão independente/humana dos critérios antes de ligar o pipeline. Não ajustar perfil com verdade por quadro.

### T5. Compor pipeline, envelope e normalização simulada

**Criar:** `src/vision/pipeline.rs`, `tests/pipeline_desktop.rs`. **Modificar pelo responsável T2:** `tests/support/cenarios.rs` para `ReplaySimulado`, com `novo(base_mono_us: u64, primeiro_gravado_us: u64) -> Self` e `normalizar(&self, gravado_us: u64) -> Result<u64,MotivoInvalida>`. Não criar adaptador CSI/replay de produção.

**Consome:** T1–T4; **produz:** `observar` e replay exclusivamente de teste.

- [ ] Escrever `envelope_preservado_nos_quatro_payloads`: testar cenários válidos/ausentes/ambíguos e layout inválido, mantendo o mesmo envelope. Envelope ausente é ensaiado só em T6.
- [ ] Escrever `replay_base_unica`: base `10_020_000`, primeiro `700_000`, registro `730_000` normaliza `10_050_000`; repetição preserva carimbo; `699_999` e overflow são erro, sem rebase por entrega.
- [ ] Rodar `cargo test --offline --locked --test pipeline_desktop`; registrar vermelho, implementar composição/mapa de erros e normalização checked, repetir até verde.
- [ ] Verificar formato/canais inválidos, truncamento/excesso e ROI/referência inválida como `Invalida`, sem extrair parcialmente. Rodar regressão visual/preparação; somente o adaptador estabelece envelope antes da observação.

### T6. Implementar FIFO, tempo, época, STOP e retomada

**Criar:** `src/control/fila.rs`, `src/control/temporal.rs`, `tests/temporal_desktop.rs`. **Consome:** observação/domínio T2; não depende do detector. **Produz:** `ControladorTemporal`, fila e `Permissao` da seção 3.

- [ ] Escrever `fifo_corte_e_ordinais`: retirar lote A, publicar B depois, B só aparece na retirada seguinte; limpar não reinicia ordinal; lacunas não bloqueiam. Usar teste unitário privado para contador em `u64::MAX`; overflow/capacidade não sobrescreve item nem dá wrap.
- [ ] Escrever `negativa_antes_da_valida_mesmo_carimbo`: iniciar com ativa/`M=1_000_000`, em `agora=1_100_000` publicar `Ausente` e `Valida` com captura `1_050_000`; esperar `M=1_050_000`, sem ativa, STOP. Inverter FIFO: primeira `Valida` aceita e segunda duplicata não revoga. Publicar `Ausente(1_050_000)→Valida(1_075_000)`: ativa/M atualizam, mas resultado segue STOP nesse evento.
- [ ] Escrever `expiracao_antes_da_entrega`: captura `1_000_000`, eventos em `1_199_000/1_200_000/1_201_000`; aos 200 ms limpa e solicita STOP sem entregas. Uma `Valida` fresca no limite não cancela a parada; `M` não zera.
- [ ] Rodar `cargo test --offline --locked --test temporal_desktop`; registrar vermelho por asserção após stubs. Implementar tabela 1B §7.1 na ordem exata, com transições prévias antes do corte FIFO, depois repetir até verde.
- [ ] Escrever `descartes_nao_renovam`: envelope ausente, época alheia, futuro, duplicata/atraso e frente expirada não alteram ativa fresca/`M`. Payload NaN em envelope inelegível é descarte, não revogação; no novo/fresco vira `Invalida` e avança `M`. Perfil inválido impede instalação/avanço, inclusive se depois chegar `Valida`.
- [ ] Escrever `epoca_nao_e_link`: nova época inédita limpa FIFO/ativa e inicia `M=None`; reconectar mantém época/`M`. Primeiro carimbo zero pode ser fresco; identificador repetido e `M=u64::MAX` não permitem reset de conveniência.
- [ ] Escrever `rearme_id_antigo_nao_libera`: queda de link registra bloqueio; confirmação/autorização de parada antiga ou no mesmo evento não libera. Em evento posterior com ID corrente e link apto, observação capturada antes/no instante da interrupção ainda não satisfaz retomada. Captura estritamente posterior, aceita como nova, permite `Apta`; comando ainda não existe.
- [ ] Escrever `relogio_regrediu_e_identidade_esgotou`: regressão de `agora`, overflow de parada/evento e época reutilizada bloqueiam; para contador privado use teste unitário, não API pública de bypass.
- [ ] Escrever `lacuna_100_101_ms`: início sinalizado na entrega da primeira observação da lacuna, não na captura; aos 100 ms a janela é aberta, aos 101 fechada. Durante a janela, avanço reduzido exige `Valida` nova aceita no lote do evento, além dos demais bloqueios; ativa de evento anterior não basta. Sem isso solicita STOP; atraso só recupera após parada/rearme. Sinal de lacuna nunca cria geometria nem redefine origem em cada quadro.
- [ ] Repetir `cargo test --offline --locked --test temporal_desktop` após cada grupo e rodar regressões T2. Movimento na retomada exige nova captura aceita após bloqueio; não basta reencontrar ativa antiga. Rever humanos antes de integrar segurança.

### T7. Implementar correção e velocidade subordinadas à permissão

**Criar:** `src/control/seguimento.rs`, `tests/seguimento_desktop.rs`. **Consome:** `Permissao`/`Ativa` congeladas em T2, inicialmente construídas em testes; **produz:** `Seguidor` e `AcaoLogica`.

- [ ] Escrever `direita_positiva_e_saturacao`: erro `+40` com ganho angular zero dá `wz=+0,4`, espelho `−0,4`; erro zero e ângulo `±45°` com ganho lateral zero dá `±0,225`. Erro `+200` satura em `+1`. Incluir sinais discordantes e verificar soma explícita, sem regra absoluta de sinal.
- [ ] Escrever `angulo_ausente_limita_sem_reusar`: após ângulo presente, nova linha sem ângulo usa só parcela lateral e teto `0,2`; não usar valor angular anterior. Comparar confiança `0,5/1` com demais dados iguais; menor confiança não aumenta avanço.
- [ ] Rodar `cargo test --offline --locked --test seguimento_desktop`, demonstrar vermelho comportamental, implementar `wz=clamp(k_erro×erro+k_angulo×angulo)` só quando ângulo existe; ausente usa ramo lateral.
- [ ] Implementar alvo de avanço `vx_nominal×confianca/(1+abs(wz))`, limitado por `vx_max`, teto sem ângulo/lacuna e mínimo autorizado. Validar configuração para que tetos aplicáveis não sejam inferiores ao mínimo. O mínimo limita o alvo, não impõe salto à saída durante aceleração. Aplicar limite de variação por diferença checked de tempo lógico em segundos; primeira decisão parte de zero sem salto, STOP zera imediatamente a memória da suavização. Registre o instante de cada decisão para a rampa, sem redefinir carimbo da observação.
- [ ] Escrever `stop_fura_rampa_e_minimo`: partindo de saída não zero, `Permissao::Stop` devolve `Stop` no mesmo passo, mesmo com `vx_min>0`; `Bloqueada` não cria movimento; próxima permissão usa comando com ID novo. `NaN`, infinito, perfil ausente/negativo ou ID esgotado bloqueiam, sem clamp de parâmetro inválido.
- [ ] Repetir comando até verde; registrar que valores são componentes lógicas, sem rodas ou codec. Revisão independente de sinais/unidades antes de T8.

### T8. Compor 4D e comunicação explicitamente simulada

**Criar:** `tests/support/simulacao.rs`, `tests/seguimento_integrado.rs`. **Integrador modifica:** `tests/support/mod.rs` para registrar suporte. Nenhuma mudança de `main.rs`.

**Interfaces:** `Simulacao` possui fila, controlador temporal, seguidor, relógio 2C e `Vec<RegistroSimulado>`. Construtor `nova(temporal: Option<PerfilTemporal>, seguimento: Option<PerfilSeguimento>, capacidade: usize) -> Self`. `publicar(&mut self, observacao: Observacao) -> Result<u64,ErroFila>` converte fielmente para entrada comparável; `evento(&mut self, contexto: ContextoEvento) -> AcaoLogica` compõe T6/T7 e registra resultado. O relógio controlável acompanha `contexto.agora_us` sem avanço oculto; regressão é ensaiada diretamente contra T6. `RegistroSimulado { pub agora_us: u64, pub estado: EstadoTemporal, pub acao: AcaoLogica, pub entregue: bool }`; `entregue` significa apenas aceite no coletor de ações em memória. Acrescentar `definir_falha_envio(&mut self, falhar: bool)` e `registros(&self) -> &[RegistroSimulado]`; não chamar isso de ACK 1A ou `t_zero`.

- [ ] Escrever `reta_curva_perda_retomada`: enviar reta apta e curva, provar saída não zero; perda → STOP; `Valida` no lote da perda não libera; rearme simulado posterior e captura após perda geram comando novo. Executar espelho esquerda/direita.
- [ ] Escrever `desconexao_sem_nova_epoca`: queda bloqueia/descarta comando; falha de envio mantém parada pendente, `entregue=false`. Reconexão preserva época/`M`; tentativa com quadro antigo ou autorização antiga não move. Aceite lógico de STOP com ID corrente, autorização explícita posterior e nova captura permitem comando recalculado, sem reenviar pendências.
- [ ] Rodar `cargo test --offline --locked --test seguimento_integrado`; demonstrar vermelho antes do agendamento/propagação de falhas e implementar o dublê. T8 obtém `perfil_valido()` antes de T6: perfil inválido não pode avançar `M`. Se ocorrer falha de cálculo posterior em T7 quando a permissão era `Apta`, chamar `bloquear_falha`, coletar STOP e zerar memória do seguidor passando essa permissão de STOP, sem publicar movimento ou executar outro evento temporal.
- [ ] Acrescentar `heartbeat_nao_e_rearme`: roteiro de sinais em relógio lógico com último MOVE aceito simulado em `0`, heartbeat aceito simulado em `100 ms`, perda de autorização por lease em `150 ms` mantendo sessão sinalizada operacional. Saída bloqueada/STOP, época/`M` preservados. O teste injeta a semântica de 1A, **não testa seu parser, timers ou handshake**.
- [ ] Acrescentar silêncio de câmera, fila esgotada, fonte em espera/fim/erro, cruzamento sem regra e C5B, sempre começando em movimento para verificar revogação. Injetar falhas sem confundir `Aguardando` com quadro `Ausente`.
- [ ] Repetir até verde e rodar T5/T6/T7. Revisão independente e de segurança verifica parada antes de emissão simulada e nenhum movimento no evento de STOP.

### T9. Implementar métricas 1D sem falsa aprovação integral

**Criar:** `tests/support/metricas.rs`, `tests/metricas_desktop.rs`, `tests/ciclo_desktop.rs`. **Integrador modifica:** `tests/support/mod.rs`.

**Interfaces:** `StatusEnsaio::{Aprovado,Reprovado,Invalido}`, `avaliar_visao(resultados: &[Option<Observacao>], verdades: &[u32], dominio: DominioGeometria, limiar: f64) -> StatusEnsaio`, `avaliar_ciclos(duracoes: &[std::time::Duration]) -> StatusEnsaio`. Fixture/montagem inválida é verificada antes de chamar avaliação; saída ausente/não válida é falha do detector, não invalidade da fixture.

- [ ] Escrever `denominador_20_nao_filtra`: exatamente 20 válidas, 19 erros `<=15` e um `30` aprovam; um `31`, duas violações de 15, ausência de observação ou uma variante não válida reprovam. Comprimento diferente de 20/verdade fora do domínio invalida. C2 detectado em `360`, verdade `360`, eixo `320` tem `e_vis=0`, não `40`.
- [ ] Escrever `ciclo_50_51_e_200_amostras`: 200 durações de 50 ms aprovam; uma de 51 ms reprova; 199 durações invalidam. Rodar `cargo test --offline --locked --test metricas_desktop`; implementar avaliadores após vermelho e repetir até verde.
- [ ] Fixar por ID/índices `0..20` cada janela histórica C1–C4/C5A antes de rodar detector; incluir modos normal/sombra/baixo contraste separadamente. As extensões de combinação permanecem ensaios separados com verdade documentada. Registrar todos os resultados, inclusive falhas e bloqueios conservadores; não trocar janela para obter aprovação.
- [ ] Criar em `ciclo_desktop.rs` um teste `#[ignore = "medicao explicita de 200 ciclos no desktop"]` chamado `duzentos_ciclos_reais`: fixar 200 quadros usando pixels de `c1-normal` com índice `i % 20`, captura `1_000_000+i×33_333 µs`, uma época de ensaio inédita e `agora=captura+10_000 µs`; preservar a verdade em x `320`. Preparar todos os buffers antes de medir, declarar aquecimento prévio ou sua ausência, e medir com `Instant` do início do processamento à coleta da ação. Imprimir os 200 pares relativos/durações, máximo, violações, configurações e metadados do ambiente fornecidos pelo validador.
- [ ] Executar, só após autorização, `cargo test --offline --locked --release --test ciclo_desktop -- --ignored --nocapture --test-threads=1`; nenhuma exclusão/aquecimento retroativo. Rodada funcional comum não aprova benchmark ignorado.
- [ ] Registrar C7 solicitação desde primeira `Ausente` e C8 vencimento desde captura do último aceito. Se houver coleta efetiva de STOP, registrar instante e falha de entrega separadamente; sem modelo de rodas não existe `t_zero` medido e não há aprovação completa C7/C8/C9.

### T10. Validação global, revisão e relatório limitado

**Responsáveis:** validação/revisão/segurança independentes, sem editar fontes para “arrumar” testes. **Arquivos de relatório futuro:** `docs/SEGUIMENTO-DESKTOP-VALIDACAO.md`, `CURRENT_STATUS.md` da V2 e `../CURRENT_STATUS.md` da raiz, somente após autorização específica; não estão autorizados nesta rodada documental.

- [ ] Rodar, com ambiente offline/target externo definidos, `cargo fmt --check`, `cargo clippy --offline --locked --all-targets --all-features -- -D warnings`, `cargo test --offline --locked` e `cargo build --offline --locked`. Registrar versão efetiva do Rust, SO/CPU, comandos, exit codes, testes executados/ignorados; não inferir MSRV.
- [ ] Verificar novamente integridade das origens do snapshot e revisar diff completo, incluindo arquivos não rastreados; nenhuma alteração em `main.rs`, `src/hardware/`, manifestos ou snapshot é esperada. Diferenças de hashes das cópias só são admissíveis em arquivos ativos explicitamente modificados nas tarefas.
- [ ] Associar cada requisito da spec a T1–T9 e a resultados reais. Listar falhas de viabilidade/visão, benchmark não executado ou reprovado, ausência de runtime/handshake/rodas/ARM/AVR/CSI/USB; não reduzir critérios para concluir.
- [ ] Solicitar leitura humana dos diffs de visão/controle, módulos de integração e segurança. Revisão do desenho, revisão automatizada e suíte verde não substituem essa leitura. Sem integração automática ou commits.
- [ ] Depois de autorização documental, registrar somente resultados verificados nos três relatórios previstos, preservando histórico e distinguindo desenho aprovado em conversa de evidência de código/testes. Se não houver autorização, entregar o relato sem editar esses arquivos.

## 7. Critérios de saída, lacunas e bloqueios

Este plano está pronto para revisão, não é uma execução. A implementação só pode ser declarada verificada no escopo desktop quando houver evidência red/green, regressões, comandos globais e revisão humana, além de relato separado das metas visuais/ciclo efetivamente satisfeitas. Não basta contagem de testes ou ausência de erro de compilação.

As lacunas que permanecem explícitas são:

- Aprovação conversacional do desenho não está sincronizada no arquivo da spec; sincronização fica fora desta autorização de arquivo único.
- Os parâmetros da seção 4 requerem revisão e ensaios. Faixas de sombra indistinguíveis podem reprovar o gate; nesse caso, revisar o recorte com o usuário, não declarar sucesso universal.
- Restauração proposta é exatamente o subconjunto de 15 arquivos e não completa 3A/2C. A necessidade de dependências extras exige ajuste autorizado do plano.
- Não há MSRV definida/verificada. O validador deve confirmar toolchain/cache existentes sem instalação; falta de cache/toolchain bloqueia execução offline.
- A fonte falsa e o coletor de ações permitem demonstrar retomada lógica; não implementam sessão/autorização 1A real, cadência MOVE garantida, codec ou supervisão Mega.
- Sem rodas simuladas e integração causal, os prazos integrais de [1D](../../FASE-1D-CASOS-E-METRICAS.md) ficam pendentes: C7 emissão até `t0+50 ms` e zero até `t0+500 ms`; C8 emissão em `[t0+200,t0+250] ms` e zero até `t0+300 ms`. Expiração aos 200 ms não aprova esses critérios.
- Fases 5–10 do [plano geral](../../PLANO-10-FASES.md), runtime, artefatos ARM/AVR e hardware continuam fora deste plano.

**Próximo passo:** revisão do plano pelo orquestrador e pela pessoa responsável, confirmação dos parâmetros/gates e autorização explícita da primeira onda. Somente então atribuir T1 e avançar pelos gates. Nada neste documento autoriza comandos agora ou commits em qualquer etapa.
