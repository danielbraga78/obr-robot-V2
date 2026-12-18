# Fase 1B — Contrato câmera → visão → controle

**Status:** proposta de contrato interno (fase 1, plano de 10 fases).  
**Escopo:** somente Markdown. Sem Rust, sem configuração de build, sem commits, sem instalações, sem uso de dispositivo.  
**Autor:** subagent-documentacao (execução direta, sem delegação).  
**Revisão de contrato:** este documento corrige os 8 achados de revisão listados na seção 10 (veredito final); não é implementação executável.

---

## 1. Contexto e escopo

Este documento especifica o **contrato interno** entre três blocos da aplicação V2 (Raspberry Pi):

1. **Câmera** — fonte de quadros (captura ou reprodução).
2. **Visão** — detecção e geometria da linha.
3. **Controle** — decisão de movimento a partir da saída da visão.

Fonte do escopo: `docs/PLANO-10-FASES.md`, item **1B** ("Definir formato do quadro, convenção esquerda/direita, erro lateral, confiança, ausência de linha e instante associado ao quadro") e `docs/REESTRUTURACAO.md` (câmera: Raspberry Pi Camera Module 2 via CSI; primeira entrega: seguimento de linha).

**O que este contrato especifica:** o formato abstrato do quadro, a convenção de coordenadas, o sinal e domínio do erro lateral, a confiança, a distinção entre linha ausente e linha ambígua, entradas inválidas, o timestamp monotônico capturado, a idade e a ordem dos quadros.

**O que este contrato NÃO especifica (deixado a backends físicos ou a outras fases):**
- backend de captura CSI real (backend físico, valores a medir na fase 10);
- **valor numérico** do limite máximo de idade e da linha de referência vertical: esses valores são parâmetros de **1D — Casos e métricas**; este contrato (1B) fixa apenas as **unidades**, as **regras de comparação no limite**, a **expiração mesmo no silêncio** e o **comportamento na ausência ou configuração inválida**;
- pinagem, polaridade e canais PWM da PCB (fase **1C — Referência da PCB**, ainda em construção);
- protocolo USB/serial entre Pi e Mega (fase **1A — Protocolo USB**, ainda em construção).

Não afirme capacidades não testadas. Este documento define um contrato abstrato; não valida a câmera CSI nem o robô físico e pode ser verificado com imagens sintéticas e reprodução.

---

## 2. Princípios

- **Imagens sintéticas e reprodução:** o contrato deve ser implementável e testável no desktop com quadros gerados deterministicamente (fase **2B — Imagens de referência**).
- **Sem uso de dispositivo:** nenhuma operação pressupõe câmera real, Mega 2560, PCB ou pista física.
- **Leitura é padrão:** este documento não altera `REESTRUTURACAO.md`, `PLANO-10-FASES.md` nem qualquer outro arquivo irmão; não os usa incompletos como norma.
- **Fatos verificados vs pendências:** fatos vêm dos documentos lidos na seção 7 (Evidência primária); pendências são listadas na seção 8.

---

## 3. Contrato interno (abstrato)

### 3.1 Quadro de imagem

Cada quadro entregue pela câmera à visão deve conter os campos abaixo. A visão não interpreta o backend físico; recebe o quadro já descodificado neste formato.

| Campo | Tipo | Domínio / valores | Obrigatório | Observações |
|-------|------|-------------------|-------------|-------------|
| `formato` | enum | `GRAY8`, `RGB24`, `YUV420` (apenas `GRAY8` obrigatório neste contrato) | Sim | `GRAY8` é o mínimo comum obrigatório; a visão deve aceitá-lo. `RGB24` e `YUV420` são candidatos de extensão, fora da base; rejeitados se não especificados por completo (veja abaixo). |
| `largura` | u32 | > 0 | Sim | Número de colunas do quadro. |
| `altura` | u32 | > 0 | Sim | Número de linhas do quadro. |
| `stride` | u32 | ≥ largura × bytes_por_pixel | Sim | Distância em bytes entre o início de duas linhas consecutivas. Permite padding; a visão deve usar `stride`, não `largura × bpp`, para indexar linhas. |
| `canais` | u8 | 1 (GRAY8) ou 3 (RGB24) | Sim | 1 para monocromático, 3 para colorido. |
| `orientacao` | enum | `NORMAL`, `ROT_180`, `FLIP_H`, `FLIP_V` | Sim | Orientação do quadro relativo à montagem da câmera e à direita do robô. A visão converte para o sistema canônico antes de calcular erro. |
| `dados` | slice de u8 | `altura × stride` bytes alocados (ou mais, com excesso explícito) | Sim | Conteúdo dos pixels. |
| `timestamp_captura` | u64 | µs monotônico, domínio [0, u64::MAX] | Sim | Instante de aquisição (seção 3.8). |

**Formato canônico `GRAY8`:** exatamente **1 byte por pixel** (1 canal, 8 bits), ou seja, `canais = 1` e `bytes_por_pixel = 1`. `RGB24` (3 bytes/pixel) e `YUV420` são formatos candidatos fora da base deste contrato; a visão os rejeita como "formato não suportado" a menos que estejam **completamente especificados** (bytes por canal/pixel, plano único ou múltiplo, stride por plano, subsamplagem, ordem de bytes, intervalo/range e domínio de cores). Sem especificação completa → rejeição inequívoca.

**Stride e padding:** `stride` é a distância em bytes entre o início de duas linhas consecutivas; `stride ≥ largura × bytes_por_pixel` (para `GRAY8`, `stride ≥ largura`). Cada linha ocupa exatamente `stride` bytes; os bytes de padding entre o último pixel válido de uma linha e o início da próxima **não são interpretados**, e a regra vale **inclusive para a última linha** (os bytes após a última linha válida, até completar `altura × stride`, são padding e não são lidos como pixels).

**Slice `dados`:** o comprimento exato esperado é `altura × stride`. Se o buffer alocado for maior, o excedente além de `altura × stride` deve ser **declarado explicitamente** (campo próprio ou política documentada) e não é interpretado como pixels do quadro. Rejeitar quadro com `len(dados) < altura × stride`.

**Operações verificadas:** `largura × bytes_por_pixel`, `altura × stride` e a indexação de linha `y × stride + x` devem ser computadas com multiplicação/conversão (`u32`↔`usize`) e indexação checadas contra overflow e bounds; `x ∈ [0, largura)`, `y ∈ [0, altura)`. Não há acesso fora do domínio, sem exceção.

### 3.2 Coordenadas, orientação e ponto de referência

- Sistema de coordenadas da visão: 2D, inteiro, origem no **canto superior esquerdo** do quadro (após correção de orientação). O eixo x cresce para a **direita** e o eixo y cresce para **baixo**, na orientação canônica.
- **Centros dos pixels:** coordenadas inteiras referenciam centros de pixel; o pixel `(x, y)` cobre o contíguo `[x − 0.5, x + 0.5) × [y − 0.5, y + 0.5)` em unidades do quadro. Detecções inteiras são índices de coluna/linha (centros de pixel). Médias ponderadas, se usadas, são em ponto flutuante com **regra de arredondamento declarada** ao converter para inteiro (ex.: round half away from zero).
- `orientacao` está **vinculada à montagem da câmera e à direita do robô**: descreve como o quadro do sensor se monta em relação à direita do robô (ex.: a direita do quadro = a direita do robô, ou invertida).
- A orientação é aplicada **prévia ao recorte** e a qualquer conversão de coordenadas: primeiro corrige `orientacao` para o quadro canônico, depois recorta/converte.
- **Transformações exatas buffer → canônico** `(x', y')` sobre quadro de `(largura L, altura A)`:
  - `NORMAL`: `(x, y)`
  - `ROT_180`: `(L − 1 − x, A − 1 − y)`
  - `FLIP_H`: `(L − 1 − x, y)`
  - `FLIP_V`: `(x, A − 1 − y)`
- **Conversão para coordenada global/canônica:** após aplicar `orientacao`, as coordenadas já estão no sistema canônico do quadro (origem canto superior esquerdo, x para a direita do robô, y para baixo). Uma **linha vertical** (x constante) permanece vertical sob `NORMAL`/`FLIP_V` e tem x constante mapeado sob `ROT_180`/`FLIP_H`; a detecção de "linha vertical" é x constante no quadro canônico e não depende do recorte aplicado antes da orientação.
- **Ponto de referência para o erro lateral:** centro horizontal do quadro, `x_ref = largura / 2` (divisão inteira, floor). O ponto de referência vertical (linha de varredura da pista) é um **parâmetro dependente de 1D** (seção 6) e não está fixo neste contrato.

### 3.3 Erro lateral

O erro lateral é a saída primária da visão para o controle.

| Propriedade | Especificação |
|-------------|---------------|
| Nome | `erro_lateral` |
| Unidade | pixels do quadro (domínio da imagem) |
| Definição | `erro_lateral = x_linha − x_ref`, onde `x_linha` é a posição horizontal estimada da linha no ponto de referência vertical e `x_ref = largura / 2` (floor). |
| Sinal | **direita positiva**: `erro_lateral > 0` = linha à **direita** do centro; `erro_lateral < 0` = linha à **esquerda**; `erro_lateral = 0` = linha centrada no ponto de referência. |
| Domínio realmente alcançável (índices inteiros) | `x_linha ∈ [0, largura − 1]` ⇒ `erro_lateral ∈ [−⌊largura/2⌋, largura − 1 − ⌊largura/2⌋]`. |

**Exemplos de paridade (centros e bordas):**
- `largura = 640` (par): `x_ref = 320`; colunas válidas 0..639; erro ∈ `[−320, +319]`; borda esquerda `x = 0` → −320; borda direita `x = 639` → +319; **não existe erro +320** com índice inteiro de pixel (320 estaria fora do quadro).
- `largura = 639` (ímpar): `x_ref = 319`; colunas válidas 0..638; erro ∈ `[−319, +319]`; centro exato `x = 319` → 0; bordas simétricas.

**Zero não é sentinela:** `erro_lateral = 0` significa linha centrada no ponto de referência; nunca indica ausência ou invalidez. Ausência/invalidez são sinalizadas por `linha_valida = false` com erro indefinido e motivo de rejeição.

**Sem inferir movimento de erro zero:** erro zero não indica robô parado nem ausência de desvio a corrigir; o controle não deve inferir movimento (ou parada) apenas do valor do erro.

**Tipo/arredondamento:** se `x_linha` vem de média ponderada (ponto flutuante), converta para inteiro com regra declarada **antes** de subtrair `x_ref`; documente o tipo (`u32`/`i32`/`f32`) em cada fronteira de interface.

### 3.4 Direção da linha / ângulo (extensão opcional)

A saída obrigatória do contrato 1B para o controle é `erro_lateral`. A direção/ângulo da linha é informação auxiliar.

Qualquer ângulo que cruze a interface visão→controle deve definir: **unidade**, **intervalo (domínio)**, **referencial** (ex.: 0° = linha vertical no quadro), **sinal** (sentido de rotação) e **ausência** (o que significa não haver ângulo). Se este contrato não fixar esses valores, a direção é explicitamente uma **extensão não interoperável**: a visão pode calculá-la internamente (3C) e o controle pode consumi-la (4A) apenas se ambas as partes assinarem uma interface concreta na integração; 1B por si não garante interoperabilidade de direção. Atenção: 3C estima geometria (posição, direção, confiança) e 4A aplica correção de direção; harmonizar unidades e exemplos no momento da integração (3C/4A), não neste contrato.

### 3.5 Confiança

| Propriedade | Especificação |
|-------------|---------------|
| Nome | `confianca` |
| Domínio | `[0.0, 1.0]` (ponto flutuante) |
| Semântica | `1.0` = detecção firme e unívoca da linha; `0.0` = nenhuma evidência confiável. Valores intermediários expressam grau de certeza da visão sobre `erro_lateral` (e direção, se usada). |
| Uso pelo controle | cabe ao controle decidir como usar `confianca` (ex.: reduzir avanço sob baixa confiança). O controle não deve interpretar `confianca` como probabilidade de acerto a menos que a visão documente essa calibração. |

A confiança **não** é um substituto para a distinção linha ausente vs ambígua (seção 3.6). Valores não finitos (`NaN`, `±Inf`) em `confianca` são rejeitados inequivocamente (seção 3.7).

### 3.6 Estados: válido / ausente / ambígua / entrada inválida

São estados **disjuntos e mutuamente exclusivos** por quadro:

| Estado | Condição | Dados entregues | Domínio de `erro_lateral` | Geometria acionável | Uso pelo controle |
|--------|----------|-----------------|---------------------------|---------------------|-------------------|
| **válido** | linha detectada de forma unívoca | `linha_valida = true`, `erro_lateral` definido, `confianca` acima do limiar de uso da visão | dentro do domínio alcançável (3.3) | **sim** — somente neste estado há geometria acionável | segue com correção baseada no erro |
| **ausente** | não há evidência suficiente de linha | `linha_valida = false`, `erro_lateral` indefinido, `confianca ≈ 0` | — | **não** | perda de linha, não desvio |
| **ambígua** | evidência conflitante (dois candidatos, candidato fraco, fundo ruidoso) | `linha_valida = false` ou `true` com confiança baixa, conforme política da visão; `erro_lateral` se reportado, com baixa confiança | se reportado, dentro do domínio | **não** (ou com restrição de política) | cautela (ex.: reduzir avanço); não confunde com ausência total |
| **entrada inválida** | quadro rejeitado (seção 3.7) ou fora de domínio de timestamp (3.8) | `linha_valida = false`, sem erro, código de motivo de rejeição | — | **não** | nenhum comando de movimento implícito |

Regras gerais:
- **Zero não é sentinela** em nenhum estado: `erro_lateral = 0` ocorre somente no estado válido (linha centrada).
- **Rejeição inequívoca de não finitos:** `NaN`, `+Inf`, `−Inf` em `erro_lateral`, `confianca` ou coordenadas → tratados como entrada inválida, nunca propagados como comando.
- **Sem geometria acionável fora do estado válido:** o controle não deve derivar movimento de `erro_lateral`, confiança ou coordenadas quando `linha_valida = false`.

### 3.7 Entradas inválidas

A visão deve rejeitar (ou sinalizar como inválida) qualquer quadro com:

- `len(dados) < altura × stride`;
- `largura == 0` ou `altura == 0`;
- `stride < largura × bytes_por_pixel` (para o formato declarado);
- `formato` desconhecido ou não suportado pela visão (incluindo `RGB24`/`YUV420` sem especificação completa);
- `timestamp_captura` fora de ordem, duplicado, atrasado, expirado ou futuro (seção 3.8);
- valores não finitos em campos de ponto flutuante, se houver.

Comportamento esperado ao receber entrada inválida: a visão **não** produz `erro_lateral` nem movimenta o robô; reporta `linha_valida = false` com um **código de motivo de rejeição**. Entrada inválida nunca resulta em comando de movimento implícito e nunca reutiliza uma observação anterior.

### 3.8 Timestamp monotônico capturado, idade e ordem

Cada quadro carrega um `timestamp_captura` capturado no momento da aquisição (câmera ou fonte de reprodução).

- **Unidade e domínio exatos:** `u64`, **microssegundos (µs)**, relógio monotônico da fonte de captura, domínio `[0, u64::MAX]`; estritamente não decrescente entre quadros sucessivos da mesma fonte.
- **Origem compartilhada ou regra de conversão:** captura, visão e controle usam a **mesma origem** de relógio monotônico. Em **replay** (2B/2C/5A) o carimbo original é mantido e o relógio de replay é controlável/simulado. Após **reinício** da fonte de captura, qualquer nova origem deve ser declarada com sua regra de conversão (deslocamento), ou os quadros pré-reinício são considerados fora de domínio. Não se assume sincronia entre relógios distintos sem declaração explícita.
- **Preservar o carimbo ao transportar a observação:** `timestamp_captura` viaja com a observação da visão para o controle **sem ser reescrito**; o controle não regenera nem rebaseia o carimbo.
- **Regras de igualdade, futuro e subtração fora do domínio:**
  - igualdade de timestamps (duplicado): descartado; não gera nova observação, não altera a referência de ordem.
  - `timestamp_captura > agora` (futuro): fora do domínio, rejeitado (relógio adiantado ou reinício).
  - subtração `agora − timestamp_captura` só definida quando `agora ≥ timestamp_captura`; caso contrário fora do domínio (rejeitar ou saturar, definido explicitamente; **nunca underflow de `u64**`).
- **Idade do quadro:** `idade = agora − timestamp_captura`, onde `agora` é lido no **mesmo relógio monotônico** no instante em que o **controle consome** o quadro.
- **Quem valida frescor no uso:** o **controle (consumidor)** valida a idade no momento da decisão; a visão pode pré-filtrar, mas a validação de frescor para uso no controle ocorre no controle.
- **Referência de ordem:** o controle processa quadros na ordem crescente de `timestamp_captura`; a referência de ordem é o último timestamp aceito (high-water mark).
- **Limite de validade (valor de 1D; regras de 1B):** o valor numérico de `IDADE_MAXIMA` é um parâmetro de **1D** (não fixo aqui). 1B fixa as **unidades (µs)** e as regras: quadro utilizável se `idade <= IDADE_MAXIMA` (**limite inclusivo**); expirado se `idade > IDADE_MAXIMA`. A comparação no limite é definida explicitamente: no limite exato o quadro ainda é válido. Se `IDADE_MAXIMA` não estiver configurado ou for inválido, o controle trata todo quadro como expirado (sem uso) — comportamento seguro por ausência de configuração válida.
- **Expiração mesmo no silêncio:** sem novos quadros da câmera, a idade do último quadro cresce e ele expira ao passar do limite; ausência de quadros **não** implica frescor.
- **Tratamento de inválidos/duplicados/atrasados com efeito explícito:** atrasado (fora de ordem ou expirado) e duplicado são **descartados**; não atualizam a referência de ordem, não produzem nova observação ativa e não geram movimento antigo. A **saída ativa** de movimento só é derivada de uma observação ativa válida e recente (eco da regra de 4B: nenhuma recuperação reutiliza comando antigo com base em quadro expirado).
- **Retomada com observação nova:** após ausência ou expiração, o controle retoma somente ao receber um quadro válido e recente, atualizando a observação ativa a partir dele.
- **Comunicação operacional e comando novo:** movimento é permitido somente com **comunicação operacional** (serial/heartbeat ativos, conforme 1A/4B) **+** quadro recente **+** linha válida; sem comunicação operacional não há comando novo de movimento (saída zero/parada). Todo comando de movimento é derivado de uma observação atual; nenhum comando é reenviado após expiração ou reinício.

---

## 4. Backend físico (separado do contrato interno)

O contrato interno acima é independente do backend físico de captura. O backend físico é de responsabilidade da fase **5B — Captura CSI** e da fase **10A — Câmera no Pi**, e inclui, sem se limitar a:

- seleção e encapsulamento do backend da Camera Module 2 (CSI);
- entrega, erro e fim de captura;
- orientação nativa do sensor e conversão para o formato da seção 3.1;
- latência real de captura;
- estabilidade de quadros na montagem física.

**Valores a medir (não definidos neste contrato):** taxa de quadros, latência captura→visão, jitter do timestamp, orientação nativa do sensor CSI, formato nativo entregue pelo backend. Esses valores são medidos apenas com dispositivo real (fase 10) e não são afirmados aqui.

Nada neste documento autoriza uso de câmera, serial, Mega 2560, PCB ou pista.

---

## 5. Exemplos concretos e checagens de contrato em papel

Quadro exemplo: `largura = 640`, `altura = 480`, `x_ref = 320`.

| Cenário | `x_linha` estimado | `erro_lateral` | Interpretação para o controle |
|---------|-------------------|----------------|-------------------------------|
| Linha à esquerda | 200 | −120 | linha 120 px à esquerda do centro; controle corrige para a esquerda (sinal negativo) |
| Linha centrada | 320 | 0 | linha no centro; avanço em reta (zero ≠ parada, zero ≠ ausência) |
| Linha à direita | 440 | +120 | linha 120 px à direita do centro; controle corrige para a direita (sinal positivo) |
| Linha à borda direita (L=640) | 639 | +319 | limite máximo alcançável com índice inteiro; +320 não existe |
| Linha ausente | — | indefinido | `linha_valida = false`, `confianca ≈ 0`; perda de linha, não desvio |
| Linha ambígua | 320 (candidato fraco) | 0 (baixa confiança) | `linha_valida` falso ou confiança baixa; controle reduz avanço, não confia cegamente |
| Entrada inválida | — | rejeitado | `dados` truncado, `largura = 0`, timestamp fora de ordem etc.; `linha_valida = false`, código de motivo, nenhum movimento |

**Checagens de contrato em papel (não são testes de software nem de hardware):**

- **Padding / truncamento:** `L = 4`, `A = 2`, `stride = 4` → slice exato de 8 bytes. `len = 7` → rejeitado (`dados` insuficiente). `len = 9` com excedente declarado → aceito; o byte 9 é excedente explícito, não pixel. Os bytes de padding da **última linha** (linha 1, bytes 4..7 de cada linha se `stride > largura`) não são interpretados.
- **Imagem assimétrica com orientação e recorte:** `L = 639`, `A = 479`, `orientacao = FLIP_H`, recorte de colunas `[100, 500)`. A orientação é aplicada **antes** do recorte: ponto do buffer `(x = 150, y = 200)` → canônico `(L − 1 − 150, 200) = (488, 200)`; só então se aplica o recorte em coordenadas canônicas. Qualquer deslocamento do recorte para coordenadas globais deve ser declarado pela política de recorte.
- **Paridade (centros e bordas):** veja a tabela de 3.3. `L = 640` (par): `x_ref = 320`, erro ∈ `[−320, +319]`, bordas assimétricas. `L = 639` (ímpar): `x_ref = 319`, erro ∈ `[−319, +319]`, centro exato e bordas simétricas.
- **Estados:** válido (erro +40, confiança 0,95 → movimento corretivo); ausente (`linha_valida = false`, erro indefinido → perda de linha); ambígua (dois candidatos, confiança 0,45 → cautela); entrada inválida (slice truncado, motivo `dados_insuficientes` → nenhum movimento).
- **Relógio simulado em papel:** `agora = 10_000_000 µs`, `timestamp = 9_990_000 µs` → `idade = 10_000 µs`; com `IDADE_MAXIMA = 10_000 µs` → **válido** (limite inclusivo); `idade = 10_001 µs` → expirado. Duplicado (mesmo `timestamp`) → descartado, não altera referência de ordem. Futuro (`timestamp = 10_000_001 µs > agora`) → fora do domínio, rejeitado. Silêncio: decorridos `10_001 µs` sem novo quadro, o último expira mesmo sem novo quadro chegando.

---

## 6. Parâmetros dependentes de 1D (em aberto)

Os seguintes parâmetros são **referenciados, não definidos**, neste contrato porque dependem da fase **1D — Casos e métricas** (ainda em construção):

- valor numérico do **limite máximo de idade** do quadro para uso no controle (`IDADE_MAXIMA`; 1B fixa unidades µs, regra de limite inclusivo e expiração no silêncio);
- ponto de referência vertical (linha de varredura da pista no quadro);
- metas provisórias de erro lateral máximo, tempo de ciclo e parada;
- critérios de retas, curvas, cantos, lacunas e perda de linha (cenários de 1D);
- tratamento de cruzamentos (regra aplicável ou caso ambíguo sem manobra definida, conforme 1D).

Qualquer código que leia esses valores deve tratá-los como configuráveis, não como constantes fixas neste documento.

---

## 7. Evidência primária e rastreabilidade

Fontes consultadas (leitura direta, sem afirmação de capacidade não testada):

- `docs/PLANO-10-FASES.md` — item 1B define o escopo deste contrato; item 1D define casos e métricas em aberto referenciados na seção 6.
- `docs/REESTRUTURACAO.md` — câmera: Raspberry Pi Camera Module 2 via CSI; primeira entrega: seguimento de linha; `src/vision/` reservado para processamento visual; lógica de controle testável no desktop com entradas simuladas.
- `AGENTS.md` — regras do projeto e de testes; nenhum pacote AVR/firmware inicializado.
- `PROJECT_PREFERENCES.md`, `CURRENT_STATUS.md`, `START_HERE.md` (raiz do repositório).

Fatos verificados neste documento: apenas o conteúdo dos documentos acima e a estrutura de contrato abstrato nele definida. Pendências: backend CSI real, valores de tolerância, pinagem PCB, protocolo USB, o valor numérico de `IDADE_MAXIMA` e a linha de referência vertical (1D), e todos os parâmetros de 1D.

---

## 8. Pendências e não-afirmações

- Não há afirmação de que a Camera Module 2 entregue `GRAY8`, `RGB24` ou `YUV420` nativamente; isso é de backend físico (fase 5B/10A).
- Não há afirmação de taxa de quadros, latência, estabilidade ou orientação nativa do sensor CSI (medir apenas com dispositivo real).
- Não há valor numérico de `IDADE_MAXIMA` nem da linha de referência vertical (1D).
- Não há valores de erro máximo, tempo de ciclo ou parada (dependem de 1D).
- Não há integração com protocolo USB/serial (1A) nem com a PCB do Mega (1C).
- A direção/ângulo da linha é extensão não interoperável neste contrato; a interface concreta 3C→4A fica para a integração.
- Nenhum comportamento de movimento foi implementado nem testado; este documento é somente especificação de contrato.
- As checagens da seção 5 são exemplos e fronteiras em papel; não são testes de software nem de hardware.

---

## 9. Pontos de integração

| Ponto | Fase relacionada | Natureza da integração |
|-------|------------------|------------------------|
| Formato do quadro, stride, padding, timestamp | 1B (este documento) | consumido por 3A–3D (visão) e 4A–4D (controle) |
| Erro lateral, confiança, linha válida, estados | 1B (este documento) | consumido por 4A (correção de direção) e 4B (estados/bloqueios) |
| Direção/ângulo da linha | 1B (extensão não interoperável) | interface concreta a definir entre 3C e 4A na integração |
| Parâmetros de referência vertical, idade máxima, tolerâncias | 1D (casos e métricas) | preenchem seção 6 quando 1D for concluída |
| Pinagem/polaridade/PWM PCB | 1C (referência da PCB) | backend físico, fora do escopo deste contrato |
| Protocolo USB/serial Pi–Mega | 1A (protocolo USB) | transporte do comando de controle para o Mega, fora do escopo deste contrato |
| Quadros sintéticos e reprodução | 2B (imagens de referência) | valida este contrato no desktop sem dispositivo |
| Relógio controlável e fonte de quadros | 2C (dublês do Pi) | suporta verificação de frescor/ordem/expiração sem dispositivo |

---

## 10. Verificação documental (este documento) e correção dos 8 achados

Realizada pelo próprio subagent-documentacao (sem delegação):

- **Arquivo produzido/editado exclusivamente:** `docs/FASE-1B-CONTRATO-VISAO-CONTROLE.md`. Nenhum outro arquivo foi tocado.
- **Fontes:** leituras diretas confirmadas de `AGENTS.md`, `PROJECT_PREFERENCES.md`, `CURRENT_STATUS.md`, `START_HERE.md`, `docs/REESTRUTURACAO.md` e `docs/PLANO-10-FASES.md`.
- **Comandos executados:** nenhum comando de build/teste durante a redação deste documento (escopo somente Markdown; sem uso de dispositivo).
- **Verificação:** checagens de contrato em papel na seção 5 (padding/truncamento, imagem assimétrica com orientação e recorte, paridade, estados, relógio simulado). Não se alegam testes de software nem de hardware.

**Correção dos 8 achados (arquivo:seção/linhas de referência da versão anterior → nova especificação):**

1. **Estados disjuntos (antigo :94–109/155):** seção 3.6 define estados disjuntos **válido / ausente / ambígua / entrada inválida** com dados e domínio de `erro_lateral` por estado; geometria acionável somente em **válido**; **zero não é sentinela**; rejeição inequívoca de não finitos. Refletido também na tabela de exemplos da seção 5.
2. **Frescor, ordem e expiração (antigo :107–109/123–125):** seção 3.8 define quem valida frescor no uso (controle, no consumo), referência de ordem (high-water mark), tratamento de inválidos/duplicados/atrasados com efeito explícito sobre referência/observação/saída ativa, expiração mesmo no silêncio, comparação no limite (inclusivo), retomada com observação nova, comunicação operacional e comando novo.
3. **Timestamp (antigo :113–125):** seção 3.8 fixa unidade exata (µs, u64) e domínio, origem compartilhada com regra de conversão para captura/replay/reinício, preservação do carimbo ao transportar a observação, e regras de igualdade/futuro/subtração fora do domínio (não underflow de u64).
4. **GRAY8, stride, padding (antigo :48–54/101–106):** seção 3.1 define GRAY8 canônico (1 byte/pixel), índice e stride, regra de padding inclusive última linha, slice de comprimento exato ou excedente explícito, multiplicação/conversão/indexação verificadas, e RGB24/YUV420 como candidatos fora da base, rejeitados se não especificados por completo.
5. **Buffer→canônico e orientação (antigo :53–63):** seção 3.2 define transformações exatas buffer→canônico para `NORMAL/ROT_180/FLIP_H/FLIP_V`, orientação vinculada à montagem/direita do robô, orientação prévia ao recorte, e conversão para coordenada global/canônica incluindo linha vertical (x constante).
6. **Centros, paridade, arredondamento (antigo :56–75/147–155):** seções 3.2 e 3.3 definem centros dos pixels, tipo/arredondamento de referências e detecção, domínio realmente alcançável, exemplos par (640) e ímpar (639) em centros/bordas, e sem inferir movimento de erro zero.
7. **Ângulo que cruza interface (antigo :77):** seção 3.4 declara que direção/ângulo exige unidade, intervalo, referencial, sinal e ausência definidos, senão é explícita **extensão não interoperável** (atenção à integração 3C/4A).
8. **Seções e fontes (antigo :36/62/107/180):** corrigidas referências de seção (evidência primária é a seção 7, não 9; timestamp é seção 3.8; entradas inválidas é 3.7) e fontes para `AGENTS.md` na raiz da V2, com caminhos relativos ao repositório.

**Veredicto:** revisão documental concluída. O documento cobre os itens exigidos em 1B, separa contrato interno de backend físico/valores a medir, fixa unidades e regras de validade cabíveis a 1B (deixando o valor numérico da idade máxima e da linha vertical a 1D), traz exemplos e checagens em papel, e não edita nem usa documentos irmãos como autoridade. Sujeita à revisão humana do diff antes de integração (AGENTS.md, seção 5).
