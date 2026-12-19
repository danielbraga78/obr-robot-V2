# Preparação de imagem 3A — desenho aprovado

Este desenho orienta quem revisa e depois implementa o núcleo puro de preparação
de imagem. Registra o recorte aprovado informado pelo usuário; não registra
aprovação deste diff nem autoriza iniciar a implementação antes da revisão do
[plano técnico](../plans/2026-12-19-preparacao-imagem-3a.md).

## Escolha e alternativas

As alternativas discutidas foram avançar no núcleo produtivo de 3A, usando 2B
para verificação offline, ou priorizar as pendências de 2A/2C. A primeira entrega
software reutilizável sem depender de hardware; a segunda antecipa build AVR e
dublês de integração, mas não é necessária à transformação geométrica pura.
O usuário escolheu **3A produtivo neste recorte**, mantendo 2A/2C pendentes.
Isso não encerra a fase 2, não valida ARM/AVR e não amplia o prefixo simulado C8.

## Regras aprovadas

A autoridade geométrica é
[Fase 1B](../../FASE-1B-CONTRATO-VISAO-CONTROLE.md), §§2–3 e §8:

- Aceitar somente `GRAY8`, um canal, dimensões `u32` positivas e
  `stride >= largura`. Exigir comprimento real exatamente `altura × stride`,
  incluindo padding da última linha; rejeitar truncamento e excesso.
- Verificar aritmética, conversões e índices sem wrap, saturação ou leitura
  parcial. Padding nunca é pixel.
- Interpretar orientação **antes** de aplicar a ROI canônica: `NORMAL=(x,y)`,
  `ROT_180=(W−1−x,H−1−y)`, `FLIP_H=(W−1−x,y)`,
  `FLIP_V=(x,H−1−y)`. Essas transformações não trocam largura e altura.
- Validar ROI explícita, positiva e semiaberta, inteiramente dentro do quadro;
  somar suas extremidades com operações checked. Validar `y_ref` canônico
  explícito em `[y0,y0+h_roi)`; calcular `y_local_ref=y_ref−y0`.
- Preservar época e timestamp de captura bit a bit, sem criar época, consultar
  relógio, normalizar replay ou substituir captura por processamento.
- Converter centros locais para coordenadas do quadro canônico inteiro.
  Validar domínio antes da soma, inclusive para coordenadas reais finitas.
  `x_ref=floor(W/2)` usa largura inteira, nunca largura da ROI.

## Organização proposta para revisão

Criar uma biblioteca Cargo via `src/lib.rs`, registrando `vision` e seus módulos
`quadro` e `preparacao`; manter `src/main.rs` inalterado. Tipos de produção
pertencem a `src/vision/`, sem dependência de `tests/fixtures/`. Adaptar fixtures
somente do lado dos novos testes de integração.

A proposta técnica é uma **vista emprestada, imutável e sem alocação**:
validar o quadro inteiro, validar a configuração canônica e expor pixels locais
por um mapeamento local → canônico → buffer. As quatro orientações são suas
próprias inversas. A vista equivale a orientar o quadro inteiro e só então
recortar; não transforma a ROI como se fosse uma região do buffer.
Não precisa materializar cópia do quadro nem do recorte. Essa representação,
os nomes Rust e os erros tipados são decisões técnicas propostas no plano,
não decisões adicionais atribuídas ao usuário.

Erros de layout, configuração, aritmética e coordenadas retornam `Result`;
nenhum erro produz imagem parcial. 3A não produz observação `Invalida`,
`Valida`, `Ausente` ou `Ambigua`: a tradução para estados pertence à integração
posterior. Também não valida frescor ou autorização a partir do envelope.

## Evidências e ambiguidades delimitadas

- `Cargo.toml` declara `obr-robot`, edição 2024, sem dependências ou MSRV
  explícita; `src/main.rs` é mínimo e ainda não existe `src/lib.rs`.
- A fixture `tests/fixtures/vision_2b.rs` usa quadro `640×480`, stride `648`,
  ROI `(100,200,440,280)` e `y_ref=400`. A ROI do exemplo de 1B com largura
  `400` é outro caso válido, **não** a configuração dessa fixture.
- A referência ímpar de 1B é `639×479`; `FLIP_H` leva `(150,200)` a
  `(488,200)`. Não fixar resolução de produção pelas dimensões da fixture.
- “Normalização” em [3A do plano de fases](../../PLANO-10-FASES.md) não
  especifica transformação fotométrica. Este recorte não inventa equalização,
  escala de intensidades, limiarização ou parâmetros. Preserva valores `u8`.
  **3A permanece parcial** até esclarecer essa parte por decisão separada.
- Época é identificador opaco em 1B; a proposta transporta um novo tipo sobre
  `u64`, compatível com a fixture, sem reservar zero ou gerir identificadores.
  A política de ativação e comparabilidade do relógio continua fora de 3A.

## Limites e aceitação

Não incluir detector, máscara, controle, runtime, USB, câmera, dispositivo,
firmware, alteração de dependências ou normalização fotométrica não
especificada. Não calcular erro lateral, confiança, ângulo ou quantização.
Aceitar centros reais locais apenas para conversão geométrica, sem segmentação.

A implementação futura deve demonstrar RED/GREEN com valores explícitos,
orientação assimétrica antes do recorte, limites checked, preservação do
envelope e reprodução das fixtures no desktop. Revisão independente e revisão
humana dos diffs críticos continuam obrigatórias; aprovação do desenho não
equivale a revisão de diff. Nesta entrega há apenas documentos novos, sem
implementação, commits, push, execução de hardware ou alegação de testes novos.
