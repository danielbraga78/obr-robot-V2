# Preparação de imagem 3A Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Construir o núcleo produtivo puro que valida GRAY8 e oferece uma
vista de ROI canônica com conversões checked, sem completar toda a fase 3A.

**Architecture:** Uma biblioteca Cargo exporta tipos produtivos próprios e
uma vista imutável sobre um buffer emprestado. A leitura resolve a orientação
do quadro inteiro antes de selecionar pixels da ROI; somente testes adaptam
as fixtures antigas para a API produtiva.

**Tech Stack:** Rust edição 2024, biblioteca padrão, Cargo, sem dependências.

**Spec:** [Desenho 3A](../specs/2026-12-19-preparacao-imagem-3a-design.md).
Leia também `docs/FASE-1B-CONTRATO-VISAO-CONTROLE.md`, §§2–3 e §8.

## Global Constraints

- Aceitar somente `GRAY8`, um canal, dimensões `u32` positivas e
  `stride >= largura`.
- Exigir comprimento real exatamente `altura × stride`, incluindo padding da
  última linha; rejeitar truncamento e excesso.
- Interpretar orientação **antes** de aplicar a ROI canônica.
- Preservar época e timestamp de captura bit a bit.
- `x_ref=floor(W/2)` usa largura inteira, nunca largura da ROI.
- **3A permanece parcial**: nenhuma normalização fotométrica foi especificada.
- Sem detector, máscara, controle, runtime, USB, câmera, dispositivo ou firmware.
- Sem commits ou push. **Não executar este plano antes da revisão solicitada.**
- Não alterar fixtures existentes, `src/main.rs`, `Cargo.toml` ou `Cargo.lock`.
  Não importar `tests/` a partir de `src/`.
- Sem MSRV definida no manifesto: não inventar uma nem alegar teste nela.
  Registrar a toolchain real da execução; negociar MSRV separadamente.

## Review Focus

Os cinco riscos adicionais à trajetória nominal recebem testes nas tarefas:

1. Excesso ou falta somente no padding final também invalida o quadro — tarefa 1.
2. ROI no limite `u32::MAX` falha sem wrap, independentemente do tamanho de
   memória disponível — tarefa 2.
3. Centroides na área contínua do pixel, mas fora dos centros extremos,
   continuam inválidos; NaN e infinitos também — tarefa 2.
4. Imagem assimétrica com padding e ROI fora do centro não pode sofrer
   “recortar primeiro, orientar depois” — tarefa 3.
5. Carimbo zero ou `u64::MAX` não pode ser substituído nem filtrado por
   preparação geométrica — tarefa 3.

---

## Antes de executar

O leitor é o implementador/revisor Rust. Este é um plano, não uma implementação
aprovada. Confirme a revisão do plano com o usuário e preserve alterações
preexistentes: a inspeção encontrou documentos modificados e `tests/` e
`docs/superpowers/` não rastreados. Não limpar, restaurar, adicionar ao index
ou sobrescrever esses arquivos. Se qualquer alvo a criar passar a existir,
pare e reconcilie seu conteúdo em vez de substituí-lo.

Execute na raiz `obr-robot-V2/`, usando somente memória, fixtures e
`/tmp/opencode/` para artefatos. O perfil atual não delega; revisão independente
é um gate posterior a ser providenciado pelo orquestrador, não trabalho
delegado por este documento agora.

## Mapa de arquivos futuro

| Ação | Caminho | Responsabilidade |
| --- | --- | --- |
| Criar | `src/lib.rs` | `pub mod vision;`, biblioteca importável como `obr_robot` |
| Criar | `src/vision/mod.rs` | `pub mod quadro; pub mod preparacao;` |
| Criar | `src/vision/quadro.rs` | Envelope, entrada, erros, validação e acesso checked ao buffer |
| Criar | `src/vision/preparacao.rs` | Configuração, ROI validada, conversões e vista orientada |
| Criar | `tests/preparacao_3a.rs` | Testes públicos de layout, ROI e orientação |
| Criar | `tests/preparacao_3a_fixtures.rs` | Adaptação 2B apenas em testes e regressão de pixels |
| Atualizar após implementação | `CURRENT_STATUS.md` | Resultados reais e limites, mediante escopo confirmado |
| Atualizar após implementação | `docs/superpowers/specs/2026-12-19-preparacao-imagem-3a-design.md` | Rastreio de evidências e pendências, sem declarar 3A completa |

Não criar arquivo Rust órfão: a cadeia é `src/lib.rs → vision/mod.rs →
quadro.rs/preparacao.rs`; os testes de integração importam `obr_robot::vision`.
Cargo descobre `src/lib.rs` sem mudar o manifesto. Os dois últimos arquivos
não são alterados nesta rodada de planejamento.

## Contratos Rust propostos

Os blocos definem interfaces, não corpos a copiar. Tipos de valor usam
`Debug, Clone, Copy, PartialEq, Eq`, salvo os que contêm `f64`.

Em `src/vision/quadro.rs`, declare:

```rust
pub struct EpocaFonte(pub u64); // Opaco; sem geração ou validação temporal.
pub struct Envelope {
    pub epoca_fonte: EpocaFonte,
    pub timestamp_captura_us: u64,
}
pub enum Formato { Gray8, Rgb24, Yuv420 }
pub enum Orientacao { Normal, Rot180, FlipH, FlipV }
pub struct QuadroEntrada<'a> {
    pub envelope: Envelope,
    pub formato: Formato,
    pub largura: u32,
    pub altura: u32,
    pub stride: u32,
    pub canais: u8,
    pub orientacao: Orientacao,
    pub dados: &'a [u8],
}
pub enum ErroPreparacao {
    FormatoNaoSuportado,
    CanaisInvalidos,
    DimensoesInvalidas,
    StrideInvalido,
    ComprimentoInvalido { esperado: usize, recebido: usize },
    AritmeticaInvalida,
    RoiAusente,
    RoiInvalida,
    ReferenciaAusente,
    ReferenciaInvalida,
    CoordenadaForaDoDominio,
    NaoFinito,
}
pub struct QuadroValidado<'a> { /* campos privados */ }
```

Métodos de `QuadroValidado<'a>`:

```rust
pub fn validar(entrada: QuadroEntrada<'a>) -> Result<Self, ErroPreparacao>;
pub fn envelope(&self) -> Envelope;
pub fn largura(&self) -> u32;
pub fn altura(&self) -> u32;
pub fn orientacao(&self) -> Orientacao;
pub fn pixel_buffer(&self, x: u32, y: u32) -> Result<u8, ErroPreparacao>;
```

`QuadroValidado` não tem construtor público alternativo nem campos públicos.
Valide, nesta ordem: formato, canais, dimensões, stride, conversões
`usize::try_from`, produto checked em `usize`, comprimento exato. Não exigir
que o produto caiba em `u32`: ele é tamanho de slice, não dimensão.
`pixel_buffer` valida domínio, converte representações e usa multiplicação,
soma checked e `slice.get`, nunca indexação não verificada.
Implemente o helper privado
`fn indice_checked(y: usize, stride: usize, x: usize) -> Result<usize, ErroPreparacao>`
nesse módulo para isolar e testar overflow sem buffers gigantes.

Em `src/vision/preparacao.rs`, declare:

```rust
pub struct Roi {
    pub x0: u32, pub y0: u32,
    pub largura: u32, pub altura: u32,
}
pub struct ConfigPreparacao {
    pub roi: Option<Roi>,
    pub y_ref: Option<u32>,
}
pub struct Ponto { pub x: u32, pub y: u32 }
pub struct PontoReal { pub x: f64, pub y: f64 }
pub struct RoiValidada { /* campos privados */ }
pub struct ImagemPreparada<'a> { /* campos privados */ }
pub fn preparar<'a>(
    entrada: QuadroEntrada<'a>,
    config: ConfigPreparacao,
) -> Result<ImagemPreparada<'a>, ErroPreparacao>;
```

`PontoReal` usa `Debug, Clone, Copy, PartialEq`, sem `Eq`. Métodos de
`RoiValidada`:

```rust
pub fn validar(
    config: ConfigPreparacao, largura: u32, altura: u32,
) -> Result<Self, ErroPreparacao>;
pub fn roi(&self) -> Roi;
pub fn y_ref(&self) -> u32;
pub fn y_local_ref(&self) -> u32;
pub fn x_ref(&self) -> u32;
pub fn local_para_canonico(&self, p: Ponto) -> Result<Ponto, ErroPreparacao>;
pub fn local_real_para_canonico(
    &self, p: PontoReal,
) -> Result<PontoReal, ErroPreparacao>;
```

`RoiValidada::validar` verifica dimensões positivas, presença de ROI, dimensões
positivas da ROI, extremidades checked, inclusão no quadro, presença de
`y_ref`, domínio semiaberto e subtração checked, nessa ordem. Overflow é
`AritmeticaInvalida`, não `RoiInvalida`. Não há default de ROI ou referência.
O tipo pode ser validado sem imagem alocada para testar limites geométricos.

Conversão inteira retorna erro para `x >= largura_roi` ou `y >= altura_roi`,
soma origens checked e reverifica o domínio do quadro inteiro. Não oferecer
conversão infalível nem `as` truncante. Conversão real rejeita primeiro não
finitos, depois valores fora de `[0,w_roi−1] × [0,h_roi−1]`, soma origens
com `f64::from(u32)` (exato para todo `u32`), verifica finitude e domínio
canônico. Não quantiza nem satura; falha numérica retorna `AritmeticaInvalida`.

Métodos de `ImagemPreparada<'a>`:

```rust
pub fn envelope(&self) -> Envelope;
pub fn largura_quadro(&self) -> u32;
pub fn altura_quadro(&self) -> u32;
pub fn roi_validada(&self) -> &RoiValidada;
pub fn pixel_local(&self, p: Ponto) -> Result<u8, ErroPreparacao>;
```

`preparar` valida primeiro quadro e depois configuração. A vista contém os
dois tipos validados; `pixel_local` converte para canônico e só então aplica
a inversa da orientação inteira para buscar no buffer. Subtrações de
`W−1−x`/`H−1−y` são checked. Não há saída `Vec`, orientação residual a
reaplicar, relógio ou validação de perfil de controle.

### Task 1: Validar layout e publicar biblioteca

**Files:** criar `src/lib.rs`, `src/vision/mod.rs`,
`src/vision/quadro.rs`, `tests/preparacao_3a.rs`.

**Interfaces:** consome slices e metadados sem fixtures; produz todos os
tipos e métodos de `quadro` definidos no contrato deste plano. Nesta tarefa,
registre apenas `quadro` em `vision/mod.rs`; registre `preparacao` na tarefa 2.

- [ ] **RED:** escreva `layout_exato_e_padding`, construindo GRAY8 `4×2`,
  stride `6`, dados `[1,2,3,4,165,165,5,6,7,8,165,165]`. Assertar validação
  bem-sucedida, `pixel_buffer(3,1)==Ok(8)` e `(4,1)`/`(0,2)` com
  `CoordenadaForaDoDominio`. Comprimentos `11` e `13` devem retornar
  `ComprimentoInvalido { esperado:12, recebido:11/13 }`. Sem padding,
  `4×2`, stride `4`, oito bytes devem ser aceitos.
- [ ] **Execute RED:** `cargo test --offline --locked --test preparacao_3a`.
  Sem a biblioteca/API, esperar falha de compilação por import ausente,
  não tratar falha de ambiente como RED de comportamento.
- [ ] **GREEN:** crie a cadeia de módulos e implemente a interface `quadro`.
  Não registre módulo ainda inexistente.
- [ ] **Amplie RED:** escreva `layout_rejeita_metadados` isolando cada erro:
  `Rgb24` e `Yuv420` → `FormatoNaoSuportado`; canais `0`/`3` →
  `CanaisInvalidos`; largura/altura `0` → `DimensoesInvalidas`; largura `4`,
  stride `3` → `StrideInvalido`. Execute o mesmo alvo e registre falhas.
  Se já passarem pela validação mínima, registre cobertura, não RED fictício.
- [ ] **Amplie RED aritmético:** em `quadro.rs`, teste unitário
  `indice_sem_wrap`: `(usize::MAX,2,0)` e `(1,usize::MAX,1)` →
  `Err(AritmeticaInvalida)`; `(1,6,3)` → `Ok(9)`.
  Execute `cargo test --offline --locked --lib indice_sem_wrap`.
- [ ] **GREEN e revisão local:** complete validações checked e execute os dois
  alvos. Exigir sucesso sem panic e sem mudança nas fixtures existentes.
  Para `u32::MAX × u32::MAX` com slice vazio, testar condicionalmente por
  `usize::BITS`: em 64 bits, erro de comprimento, não overflow inventado;
  em 32 bits, `AritmeticaInvalida`. Não alocar o tamanho declarado.

### Task 2: Validar ROI e conversões locais

**Files:** criar `src/vision/preparacao.rs`; modificar `src/vision/mod.rs`
e `tests/preparacao_3a.rs`.

**Interfaces:** consome `ErroPreparacao` da tarefa 1; produz `Roi`,
`ConfigPreparacao`, `Ponto`, `PontoReal`, `RoiValidada` e seus métodos.

- [ ] **RED:** escreva `roi_referencias_e_conversoes` para quadro `640×480`,
  ROI `(100,200,440,280)`, `y_ref=400`. Assertar `y_local_ref()==200`,
  `x_ref()==320`, local `(200,200)` → `Ok((300,400))`, `(439,279)` →
  `Ok((539,479))`; `x=440` ou `y=280` → `CoordenadaForaDoDominio`.
  Para largura `639`, assertar `x_ref()==319`, sem mudar o cálculo pela ROI.
  O núcleo do teste nominal deve usar estas asserções Rust:

  ```rust
  let r = RoiValidada::validar(
      ConfigPreparacao {
          roi: Some(Roi {
              x0: 100, y0: 200, largura: 440, altura: 280,
          }),
          y_ref: Some(400),
      },
      640,
      480,
  ).unwrap();
  assert_eq!(r.y_local_ref(), 200);
  assert_eq!(r.x_ref(), 320);
  assert_eq!(
      r.local_para_canonico(Ponto { x: 200, y: 200 }),
      Ok(Ponto { x: 300, y: 400 }),
  );
  assert_eq!(
      r.local_para_canonico(Ponto { x: 440, y: 0 }),
      Err(ErroPreparacao::CoordenadaForaDoDominio),
  );
  ```
- [ ] **Execute RED:** `cargo test --offline --locked --test preparacao_3a roi_`.
  Esperar API ausente; criar módulo e interface, mantendo invariantes privadas.
- [ ] **GREEN:** implemente validação e conversão inteira, execute o mesmo alvo.
- [ ] **RED de fronteiras:** escreva `roi_configuracao_invalida` com ausência
  de ROI → `RoiAusente`; ausência de `y_ref` com ROI válida →
  `ReferenciaAusente`; largura/altura da ROI `0` e extremidades maiores que
  quadro → `RoiInvalida`; `y_ref=199`/`480` →
  `ReferenciaInvalida`; `y_ref=200`/`479` aceitos.
  ROI `(u32::MAX,0,1,1)` no quadro `u32::MAX×1` →
  `AritmeticaInvalida`; repetir overflow vertical com
  `(0,u32::MAX,1,1)` no quadro `1×u32::MAX`.
  No validador independente de ROI, quadro `0×1` ou `1×0` retorna
  `DimensoesInvalidas`, mesmo com configuração presente.
- [ ] **RED de reais:** escreva `roi_centros_reais` com a ROI nominal:
  `(200.5,200.0)` → `(300.5,400.0)`; `(439.0,279.0)` →
  `(539.0,479.0)`; `x=-0.25`, `439.25`, `y=279.25` →
  `CoordenadaForaDoDominio`; `NaN`, `+∞`, `−∞` em cada eixo →
  `NaoFinito`. ROI `1×1` aceita somente centro `(0,0)`.
  ROI `(u32::MAX-1,0,1,1)` no quadro `u32::MAX×1` aceita local `(0,0)`
  e retorna global `u32::MAX-1` sem wrap.
- [ ] **Execute RED/GREEN:** rode o filtro `roi_`, registre quais casos
  falham antes da mudança e implemente só as validações faltantes. Exigir
  todos os casos verdes, com `Result` em ambas as conversões.

### Task 3: Expor a vista canônica orientada

**Files:** modificar `src/vision/preparacao.rs` e `tests/preparacao_3a.rs`.

**Interfaces:** consome `QuadroValidado` e `RoiValidada`; produz
`preparar` e `ImagemPreparada` com todos os métodos definidos neste plano.

- [ ] **RED:** escreva `orientacao_antes_da_roi`. Use buffer `4×3`, stride `6`:
  linhas `[1,2,3,4,165,165]`, `[5,6,7,8,165,165]`,
  `[9,10,11,12,165,165]`; ROI canônica `(1,0,2,2)`, `y_ref=1`.
  Lendo em ordem de linhas locais, assertar:
  `Normal=[2,3,6,7]`, `Rot180=[11,10,7,6]`,
  `FlipH=[3,2,7,6]`, `FlipV=[10,11,6,7]`.
  Esses resultados são oráculo literal, não calculado pela implementação.
- [ ] **Execute RED:** `cargo test --offline --locked --test preparacao_3a orientacao_`.
  Esperar API ausente ou divergência dos pixels, nunca dependência de câmera.
- [ ] **GREEN:** implemente a vista sem alocação e o mapeamento checked
  canônico → buffer usando as dimensões do quadro, não as da ROI.
- [ ] **Amplie testes:** `orientacao_impar` coloca marcador `73` em buffer
  `639×479`, stride `641`, posição `(150,200)`, orientação `FlipH`;
  ROI `(100,100,400,300)`, `y_ref=200`. Assertar
  `pixel_local((388,100))==Ok(73)` e conversão local →
  `(488,200)`. Teste `orientacao_unitaria` verifica as quatro orientações
  em quadro `1×1`, stride `2`, dados `[73,165]`, ROI `(0,0,1,1)`.
- [ ] **Amplie envelope:** `envelope_preservado` usa época `41` e depois
  `u64::MAX`, carimbos `0`, `1_000_000` e `u64::MAX`, em cada orientação.
  Assertar igualdade integral de `envelope()`, dimensões inteiras `4×3`
  e erro ao acessar local `(2,0)` na ROI `2×2`.
  `preparar` com layout inválido e ROI ausente retorna erro de layout;
  com layout válido e ROI ausente retorna `RoiAusente`.
- [ ] **Verifique GREEN:** `cargo test --offline --locked --test preparacao_3a`.
  Exigir todos os casos verdes, sem alteração fotométrica ou consulta de tempo.

### Task 4: Verificar contra fixtures 2B e encerrar o recorte

**Files:** criar `tests/preparacao_3a_fixtures.rs`; após implementação e
autorização de escopo confirmada, atualizar o estado e a spec conforme mapa.

**Interfaces:** consome somente a API pública produtiva e a fixture existente.
No novo teste, incluir `#[path = "fixtures/vision_2b.rs"] mod fixture;`.
Definir helper de teste
`fn entrada(q: &fixture::Quadro) -> QuadroEntrada<'_>` com mapeamento
exaustivo de formato/orientação, envelope reconstruído com `EpocaFonte`,
metadados copiados e `dados: &q.dados`; definir
`fn config(p: &fixture::Perfil) -> ConfigPreparacao` com ROI e referência
explícitas. Não copiar limiar/frescor para o núcleo 3A e não criar conversões
produtivas dependentes da fixture.

- [ ] **Escreva regressão:** `fixtures_preservam_pixels` percorre os 20 itens
  do catálogo, índices `0`, `2`, `19`, e as quatro orientações produzidas
  por `fixture::reorientar`. Compare cada pixel da ROI preparada com o
  pixel canônico da amostra original em offset
  `(200+y_local)*648+(100+x_local)`, por laços de teste, não pelo código 3A.
  Assertar ROI `440×280`, quadro `640×480`, `y_local_ref=200`,
  `x_ref=320` e envelope exatamente igual ao da amostra original.
- [ ] **Escreva regressão explícita:** `fixtures_valores_sem_normalizacao`
  verifica C1 em `(220,200)` local: `20`, `15`, `100` respectivamente
  para normal, sombra e baixo contraste. `gerar_sem_linha()` retorna `220`
  nesse mesmo local. Conferir estaticamente que a API não emite estado perceptivo;
  não inventar uma asserção de runtime para ausência de um tipo na API.
- [ ] **Execute e registre:** `cargo test --offline --locked --test preparacao_3a_fixtures`.
  Esperar PASS. Esses testes podem já nascer verdes porque verificam o núcleo
  existente: não alegar RED que não ocorreu. Regressões das tarefas 1–3
  devem ter evidência de falha anterior à respectiva correção.
- [ ] **Verifique offline completo:** execute, registrando comando, exit code
  e contagem real, sem substituir o total por números históricos:

  ```bash
  cargo --version
  rustc --version
  CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-3a-target cargo fmt --check
  CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-3a-target cargo clippy --offline --locked --all-targets --all-features -- -D warnings
  CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-3a-target cargo test --offline --locked
  CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/obr-3a-target cargo build --offline --locked
  git diff --check
  ```

  Os comandos focados também devem usar `CARGO_NET_OFFLINE=true` e
  `CARGO_TARGET_DIR=/tmp/opencode/obr-3a-target`. Falha por toolchain/cache
  ausente é bloqueio: não instalar dependências nem usar rede silenciosamente.
  Não executar compilação cruzada ou testes de dispositivo neste recorte.
- [ ] **Registre evidências:** atualizar estado/spec somente após a execução,
  separando testes de software, ausência de hardware, MSRV não definida,
  pendências 2A/2C e 3A parcial. Se a autorização continuar limitada aos
  arquivos novos, relatar a atualização pendente ao orquestrador em vez de
  editar `CURRENT_STATUS.md` fora do escopo.
- [ ] **Revisão independente:** disponibilizar diff e arquivos novos completos
  ao revisor designado pelo orquestrador; pedir conferência de orientação,
  ROI, overflow, ausência de imports de fixtures em produção e ausência de
  arquivos órfãos. `git diff` sozinho não mostra não rastreados: enumerá-los
  e fornecer conteúdo integral. Não afirmar revisão ainda não realizada.
- [ ] **Revisão humana:** aguardar leitura dos diffs de `src/vision/` e demais
  mudanças pelo usuário antes de integração. Não mesclar, commitar ou fazer
  push; aprovação do desenho/plano não equivale a revisão desses diffs.

## Autoconferência do plano e entrega

Cobertura: tarefa 1 cobre 1B §2; tarefa 2 cobre ROI/referências e conversões
de §3; tarefa 3 cobre orientação anterior à ROI e preservação do envelope;
tarefa 4 verifica interoperabilidade unilateral com 2B e regressões offline.
Os cinco riscos de Review Focus têm casos explícitos nas tarefas indicadas.
Não há tarefa de detector, política temporal ou normalização fotométrica.

As interfaces propostas são independentes dos tipos homônimos de fixture.
Retornos de conversão são falíveis, inclusive após validar a ROI. A biblioteca
é alcançável pelos alvos Cargo. O recorte não fecha 3A nem resolve 2A/2C.
Esta autoconferência documental não é revisão independente nem revisão humana.

**Próximo passo:** o usuário revisa este plano e confirma seu conteúdo antes
de qualquer implementação. Esta entrega não escolhe nem inicia execução.
