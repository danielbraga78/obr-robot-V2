# Fase 1D — Casos e métricas (seguimento de linha, desktop)

**Autor:** subagent-documentacao  
**Escopo:** recorte dos cenários do primeiro marco (retas, curvas, cantos, lacunas e perda de linha) e tratamento de cruzamentos desconhecidos; metas provisórias de erro lateral, tempo de ciclo e tempo de parada para teste no desktop.  
**Fontes:** `PLANO-10-FASES.md` (item 1D), `REESTRUTURACAO.md` (primeira entrega: seguir linha), `AGENTS.md`, `PROJECT_PREFERENCES.md`, `CURRENT_STATUS.md`, `START_HERE.md`.  

---

## 1. Fonte, escopo e regras gerais

### 1.1 O que este documento define

Define, para verificação no desktop (sem robô, sem câmera real, sem dispositivo serial):

- a matriz de casos de entrada (retas, curvas, cantos, lacunas, perda de linha, cruzamentos desconhecidos);
- as metas provisórias de erro lateral, tempo de ciclo e tempo de parada;
- a separação entre métrica de percepção/visão, métrica de controle, trajetória simulada e parada;
- as convenções de sinal, diferença entre linha ausente/ambígua e erro zero, e proibição de retomada de comando velho.

### 1.2 O que fica fora deste documento

Obstáculo, resgate, garra e sensores auxiliares não fazem parte deste marco (conforme `PLANO-10-FASES.md` e `REESTRUTURACAO.md`). Nenhum caso destes aparece na matriz.

### 1.3 Convenções obrigatórias

- **Direita é erro positivo:** um desvio da linha para a direita do eixo do robô produz erro lateral positivo; esquerda, negativo.
- **Linha ausente ou ambígua é distinta de erro zero:** erro zero só ocorre com linha detectada, centrada e com confiança válida. Ausência de linha ou detecção ambígua nunca se expressa como erro zero.
- **Sem retomada de comando velho:** após perda, expiração ou parada, nenhuma recuperação reutiliza comando de movimento anterior.
- **Lacuna visível é diferente de perda sem evidência:** uma interrupção curta da linha com bordas ainda visíveis é classificada como lacuna visível; quadro válido sem qualquer marca de linha é perda de linha sem evidência.
- **Cruzamentos desconhecidos:** classificados como AMBÍGUOS; sem manobra definida. Uma manobra só é executada se houver regra comprovadamente aplicável (documentada em 1B/1D e validada por caso focado); caso contrário, tratam-se como perda/parada.
- **Não se afirma valor empírico nem medição em hardware:** todos os números abaixo são propostas provisórias para desktop, marcadas como tal, sujeitas a validação em pista (fase 10).
- **O watchdog serial é regido pelo item 1A:** o valor do tempo de silêncio serial e a parada local do Mega ficam a cargo de 1A e serão harmonizados pela integração; este documento não inventa número de watchdog serial.

---

## 2. Matriz de casos desktop

| # | Caso | Condição de entrada (quadro sintético) | Classificação | Manobra esperada | Métrica principal | Critério de aprovação (provisório) |
|---|------|----------------------------------------|---------------|------------------|-------------------|------------------------------------|
| C1 | Reta centrada | Linha no centro do recorte, inclinação ≈ 0 | VÁLIDA | Seguir em reta; correção ≈ 0 | Erro lateral | \|erro\| ≤ meta em ≥ 95% dos quadros válidos da janela |
| C2 | Reta com desvio inicial | Linha deslocada 40 px à direita ou esquerda no quadro inicial; verdade da fixture do desvio conhecida | VÁLIDA | Convergir ao centro; saturação limitada | Erro lateral + estabilização | \|erro\| ≤ meta dentro da janela de convergência de quadros válidos consecutivos após o desvio; pico de transiente limitado à banda de pico definida; sem extrapolação além do visível |
| C3 | Curva à esquerda | Linha curva, concavidade para a esquerda; verdade da fixture da curva conhecida | VÁLIDA | Seguir curva; erro dentro de banda | Erro lateral | \|erro\| ≤ meta em ≥ 95% dos quadros válidos da curva |
| C4 | Curva à direita | Linha curva, concavidade para a direita (espelho de C3; direita = erro positivo); verdade da fixture da curva conhecida | VÁLIDA | Seguir curva; erro dentro de banda | Erro lateral | Idem a C3, espelhado |
| C5 | Canto 90° | Linha com mudança brusca ≈ 90° dentro do recorte; verdade da fixture do canto conhecida; ramo A: continuação visível após o canto; ramo B: sem continuação (linha some no canto) | VÁLIDA (ramo A) / PERDA (ramo B, após T_line) | Ramo A: seguir a continuação visível; não extrapolar além do visível. Ramo B: parar sem comando velho | Erro lateral + detecção de canto | Não emitir correção além do segmento visível; ramo B para sem evidência de linha |
| C6 | Lacuna visível | Linha interrompida por trecho branco curto dentro do recorte; bordas da linha visíveis antes e depois do trecho; verdade da fixture das bordas conhecida | LACUNA VISÍVEL | Manter avanço reduzido por janela curta com origem na detecção da interrupção; expiração da janela sem reaparecimento => parar sem comando velho; reaparecimento dentro da janela => retomar somente com comando recém-calculado | Tempo de parada / janela da lacuna | Janela com origem, limite e expiração definidos; reaparecimento dentro da janela => retomar com comando novo; expiração => parada sem comando velho |
| C7 | Perda de linha sem evidência | Quadro válido (câmera OK), nenhuma marca de linha detectada; evento inicial = primeiro quadro válido consecutivo sem linha | PERDA | Avanço zero; correção zero; sem retomada de comando velho | Tempo de parada | Saída zero (comando de parada do Pi e rodas simuladas zeradas) ≤ T_line após o evento inicial |
| C8 | Perda de quadro / câmera | Nenhum quadro novo entregue pela captura; evento inicial = primeiro prazo de quadro perdido (watchdog de quadro) sem novo quadro | FALHA DE VISÃO | Parada por watchdog de quadro | Tempo de parada | Saída zero (comando de parada do Pi e rodas simuladas zeradas) ≤ T_frame após o evento inicial |
| C9 | Cruzamento desconhecido | Interseção não mapeada na sequência sintética; verdade da fixture da interseção conhecida; sem regra de cruzamento definida | AMBÍGUO | Sem manobra definida; zerar a saída antiga (inclusive partindo de movimento) e aguardar regra aplicável | Classificação | Não executar manobra sem regra comprovadamente aplicável; saída antiga zerada mesmo partindo de movimento |

**Notas da matriz:**
- C6 e C7 são intencionalmente distintos: C6 tem evidência geográfica residual (bordas); C7 não tem nenhuma.
- C9 não gera movimento por decisão deste documento; a integração decide se uma regra de cruzamento entra em 1B/1D depois.

---

## 3. Métricas e metas provisórias

Cada número abaixo é uma **proposta provisória para desktop**, expressa com unidade, ponto de medição, referência, amostra/métrica, relógio e condição de aprovação. Não há medição em hardware; validação em pista fica para a fase 10.

### 3.1 Erro lateral (percepção/visão)

| Item | Especificação |
|------|---------------|
| Unidade | pixels do quadro de referência (desktop); dimensões do quadro e do recorte de visão declaradas na fixture; equivalente em mm da pista somente como conversão pendente de calibração, não como medida |
| Ponto de medição | centroide da linha detectada vs centro do recorte de visão, no plano da imagem; eixo horizontal do quadro com relação ao centro do recorte; direita = erro positivo |
| Referência | eixo longitudinal do robô projetado na linha do quadro; verdade da fixture da posição da linha na sequência sintética |
| Amostra / métrica | erro lateral por quadro válido; janela de 20 quadros válidos consecutivos; máximo e proporção dentro da banda; denominador = quadros válidos da janela (não o total entregue) |
| Cadência | taxa de entrega de quadros do simulador (2C), declarada por sequência (ex.: quadros por segundo fixos) |
| Relógio | relógio controlado simulado (2C), carimbo do quadro; não relógio de parede do hardware |
| Mínimo | a janela só é avaliada quando completa (20 quadros válidos consecutivos); janela incompleta não é aprovada nem reprovada por descarte |
| Meta provisória | banda de ±15 px; ≥ 95% dos quadros válidos da janela com \|erro\| ≤ 15 px; nenhum pico isolado > 30 px |
| Quadros inválidos | quadros inválidos (sem linha detectável, corrompidos ou fora de ordem) não entram no numerador nem no denominador da janela; não há descarte oportunista de quadros válidos para melhorar a proporção |
| Condição de aprovação | em cada sequência válida (C1–C5), janela completa de 20 quadros válidos consecutivos com proporção dentro da banda ≥ 95% e pico máximo ≤ 30 px |
| Exemplo simples | reta com desvio inicial de 40 px para a direita: o controle deve trazer \|erro\| ≤ 15 px dentro de 8 quadros válidos consecutivos |

### 3.2 Tempo de ciclo (controle)

| Item | Especificação |
|------|---------------|
| Unidade | milissegundos (ms) |
| Ponto de medição | diferença do relógio de referência entre o início do processamento de um quadro e a emissão do comando de saída do controle |
| Referência | relógio controlado simulado (2C), lógico (avanço e atrasos definidos pelo dublê), não relógio de parede do hardware |
| Amostra / métrica | cada quadro válido processado na sequência desktop, amostrado no relógio de referência; 100% das amostras e pico máximo |
| Relógio | relógio controlado simulado (2C), lógico com avanço/atrasos definidos |
| Meta provisória | ≤ 50 ms por quadro (único teto); pico máximo ≤ 50 ms |
| Condição de aprovação | sequência de 200 quadros sintéticos válidos processados; 100% das amostras com ciclo ≤ 50 ms; condição de amostragem = quadro válido entregue ao controle |
| Exemplo simples | 200 quadros de uma reta sintética: cada ciclo, medido no relógio controlado, ≤ 50 ms |

### 3.3 Tempo de parada (parada — visão vs comunicação)

Este documento separa três origens de parada. O watchdog serial (silêncio na USB/serial) é regido por **1A** e não recebe número aqui; a integração harmoniza o orçamento dependente (orçamento de ciclo vs watchdog).

| Origem | Ponto de medição | Referência | Relógio | Meta provisória | Condição de aprovação |
|--------|------------------|------------|---------|-----------------|-----------------------|
| Perda de quadro / câmera (C8) | evento inicial = primeiro prazo de quadro perdido sem novo quadro, até comando de parada do controle e rodas simuladas zeradas | último quadro válido / evento inicial do watchdog de quadro | relógio controlado simulado (2C) | saída zero (comando do Pi e rodas simuladas zeradas) ≤ T_frame | em sequência com interrupção de quadros, comando de parada e rodas zeradas ≤ T_frame após o evento inicial |
| Perda de linha sem evidência (C7) | evento inicial = primeiro quadro válido sem marca de linha, até confirmação de ausência de linha e comando de parada com rodas simuladas zeradas | primeiro quadro válido sem linha | relógio controlado simulado (2C) | saída zero (comando do Pi e rodas simuladas zeradas) ≤ T_line | em sequência com quadro válido sem linha, comando de parada e rodas zeradas ≤ T_line após o evento inicial |
| Falha de comunicação (1A) | último byte válido recebido até parada local do Mega | último byte válido | relógio controlado (2C) / serial (1A) | **não definido aqui** — valor fixado em 1A e harmonizado pela integração | conforme critério de 1A; este documento não inventa número de watchdog serial |

**Regras da parada:**
- Perda de quadro ≠ perda de linha: C8 (sem quadro) aciona watchdog de quadro (T_frame); C7 (quadro sem linha) aciona perda de linha (T_line).
- Retomada somente com: quadro recente e válido, linha válida, link operacional e, quando aplicável, rearme conforme 1A; o comando deve ser recém-calculado. Sem replay de comandos pendentes nem reutilização de comando antigo.
- Após qualquer parada, nenhuma retomada reutiliza comando antigo; a retomada só ocorre com quadro recente e válido e linha válida novamente.
- A integração entre 1D e 1A define se T_frame, T_line e o watchdog serial compartilham orçamento de tempo.

---

## 4. Separação de responsabilidades

| Domínio | O que mede | O que NÃO mede neste documento |
|---------|------------|--------------------------------|
| Percepção / visão | erro lateral, confiança, presença/ausência de linha, carimbo do quadro | tempo de ciclo, parada, trajetória do robô |
| Controle | tempo de ciclo, correção limitada, saturação, saída zero | detecção de linha, decisão de parada por falta de quadro |
| Trajetória simulada | correção de desvio inicial, oscilações em malha fechada (fases 7C/8B) | métricas de visão isoladas; parada por falha de comunicação |
| Parada | tempo até saída zero para perda de quadro, perda de linha e (via 1A) comunicação | controle de curva, erro lateral em movimento |

Trajetória simulada é tratada nas fases 7C e 8B (`PLANO-10-FASES.md`); este documento declara que não confunde erro de estimação contra verdade da fixture (métrica de visão, 3.1) com desvio real da trajetória na malha fechada (fases 7C/8B), nem com parada.

---

## 5. Dependências e pontos de integração

- **Depende de 1B (contrato câmera → visão → controle):** formato do quadro, convenção esquerda/direita, erro lateral, confiança, ausência de linha e instante associado ao quadro. Sem 1B, os pontos de medição de erro lateral e tempo de ciclo não têm referência.
- **Depende de 1A (protocolo USB):** heartbeat, parada, rearme e watchdog serial. O tempo de parada por falha de comunicação é de 1A; a integração harmoniza qualquer orçamento dependente (ciclo de controle vs watchdog serial).
- **Alimenta 2B (imagens de referência), 2C (dublês do Pi com relógio controlado), 4A–4D (controle), 8A–8D (regressão e falhas).**
- Nenhum ponto de integração escreve em dispositivo real; tudo ocorre em fixtures, mocks e diretórios temporários no desktop.

---

## 6. Pendências e incertezas (não são afirmações)

- Valores de erro lateral, tempo de ciclo e tempo de parada são **provisórios**; não foram medidos em hardware nem validados em pista.
- O valor do watchdog serial está em aberto (1A) e será fixado na integração.
- A regra de cruzamento aplicável, se houver, ainda não está definida; C9 permanece ambíguo até que tal regra seja comprovada.
- A conversão de pixels para mm da pista depende de calibração de câmera e pista (pendente).
