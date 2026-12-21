# README --- Guia de situações para robô seguidor de linha

Este documento descreve como o robô deve se comportar nas situações
representadas nas imagens de referência criadas para os testes de visão
computacional e navegação.

O material foi organizado em duas partes:

1.  **25 geometrias e condições de pista** --- imagens individuais do
    primeiro conjunto.
2.  **6 exemplos de interseções com marcadores verdes** --- imagens
    individuais do segundo conjunto.

> **Importante:** as imagens são cenários didáticos para testes. Nem
> todos os casos são elementos oficiais da OBR. Para competição,
> prevalecem o manual da temporada, o nível e a modalidade da equipe.

------------------------------------------------------------------------

## 1. Regras gerais de navegação

O robô deve:

-   Detectar a linha escura sobre o piso claro.
-   Estimar a posição e a orientação da linha em relação ao robô.
-   Reduzir a velocidade quando a geometria exigir correções mais fortes
    ou quando a percepção estiver incerta.
-   Manter a linha dentro do campo de visão e evitar corrigir usando
    apenas um ponto isolado da imagem.
-   Confirmar que reencontrou a linha depois de uma curva, interseção ou
    lacuna.
-   Distinguir uma interseção real de uma curva larga ou de uma região
    de fita sobreposta.
-   Não escolher uma ramificação arbitrariamente: em interseções da OBR,
    interpretar os marcadores conforme o manual.

### Estratégia de controle recomendada

Use a visão para estimar pelo menos:

-   **Erro lateral:** distância entre o centro da linha e o centro de
    referência do robô.
-   **Direção da linha:** orientação local da linha em relação ao eixo
    longitudinal do robô.
-   **Curvatura:** quanto a direção da linha muda ao longo da imagem.
-   **Confiança da detecção:** qualidade da segmentação e continuidade
    da linha.
-   **Topologia local:** uma linha contínua, bifurcação, interseção, fim
    de linha ou gap.

O controlador de motores deve receber essas estimativas e escolher
velocidade e correção. Não é necessário criar um algoritmo completamente
diferente para cada imagem: classifique a situação e use comportamentos
reutilizáveis.

------------------------------------------------------------------------

# Parte A --- 25 situações de pista

## 2. Retas e curvas

### 01 --- Reta

**O que fazer:** manter os motores em velocidade equilibrada e corrigir
suavemente pequenos desvios laterais.\
**Detecção:** linha aproximadamente central, com orientação quase
paralela ao eixo do robô.\
**Cuidado:** não oscilar os motores tentando corrigir ruídos pequenos da
imagem.

### 02 --- Curva suave

**O que fazer:** acompanhar a mudança gradual da direção da linha,
aplicando correção progressiva.\
**Detecção:** a linha muda de posição e orientação de maneira contínua.\
**Cuidado:** antecipar a curva usando pontos mais distantes na imagem,
não apenas a posição próxima ao robô.

### 03 --- Curva de 45°

**O que fazer:** iniciar a correção antes que a linha chegue à borda do
campo de visão; reduzir a velocidade se a mudança for rápida.\
**Detecção:** orientação da linha muda de forma perceptível em pouco
espaço.\
**Cuidado:** evitar uma guinada brusca baseada em um único quadro.

### 04 --- Curva de 90°

**O que fazer:** reduzir a velocidade, reconhecer a direção da saída e
executar uma conversão controlada até localizar novamente a linha.\
**Detecção:** a linha de aproximação termina ou muda fortemente de
orientação, e a saída aparece lateralmente.\
**Cuidado:** não tratar toda região larga de fita como uma interseção.
Distinguir curva de 90° de cruzamento.

### 05 --- Curva de 180° (U)

**O que fazer:** reduzir bastante a velocidade, executar a inversão de
direção de forma controlada e confirmar a linha na saída.\
**Detecção:** trajetória retorna em direção aproximadamente oposta à
aproximação.\
**Cuidado:** evitar girar por tempo fixo sem realimentação visual ou
odométrica.

### 06 --- Curva em S

**O que fazer:** acompanhar a primeira curva e preparar a correção
oposta imediatamente; manter velocidade compatível com a sequência.\
**Detecção:** a orientação da linha muda de sinal ao longo do percurso.\
**Cuidado:** não esperar o robô terminar a primeira curva para começar a
perceber a segunda.

### 07 --- Curvas em sequência

**O que fazer:** usar uma velocidade conservadora e estimar a trajetória
alguns centímetros à frente.\
**Detecção:** mudanças de direção sucessivas com pouco trecho reto entre
elas.\
**Cuidado:** evitar acelerar em cada pequeno trecho reto se a próxima
curva já estiver visível.

### 08 --- Curva de raio variável

**O que fazer:** ajustar a correção continuamente conforme a curvatura
aumenta ou diminui.\
**Detecção:** a linha começa com uma curvatura e gradualmente fica mais
fechada ou mais aberta.\
**Cuidado:** não assumir que o raio da curva é constante.

## 3. Interseções e ramificações

### 09 --- Interseção em T

**O que fazer:** identificar as três ramificações e decidir conforme a
regra da pista. Na OBR, uma interseção marcada exige seguir a direção
indicada pelo marcador verde imediatamente anterior; sem marcador antes,
seguir reto quando essa configuração se aplicar ao desafio.\
**Detecção:** região de linha larga com três saídas conectadas.\
**Cuidado:** não confundir o ramo transversal com uma instrução
automática de virar.

### 10 --- Cruzamento em +

**O que fazer:** identificar as quatro ramificações e aplicar a mesma
lógica de marcadores: seguir a direção indicada pelo marcador verde
anterior ou seguir reto quando for uma interseção sem marcação.\
**Detecção:** duas trajetórias atravessam a região central.\
**Cuidado:** não escolher a saída com base apenas na maior área preta
detectada.

### 11 --- Bifurcação em Y

**O que fazer:** detectar a divisão em dois ramos e escolher somente
quando houver regra ou informação válida que determine a saída.\
**Detecção:** uma linha de entrada se divide em dois caminhos.\
**Cuidado:** se não houver instrução definida, não inventar uma regra de
escolha.

### 12 --- Bifurcação assimétrica

**O que fazer:** detectar os dois ramos mesmo que tenham ângulos
diferentes; aplicar a decisão prevista para o percurso.\
**Detecção:** divisão em que um ramo é mais aberto ou mais fechado que o
outro.\
**Cuidado:** não classificar o ramo mais evidente como o correto sem
verificar a instrução.

### 13 --- Convergência de duas linhas

**O que fazer:** acompanhar a linha de saída comum e estabilizar o
controle depois da união.\
**Detecção:** dois caminhos se unem em uma única trajetória.\
**Cuidado:** evitar que o detector alterne entre os dois ramos antes da
união.

### 14 --- Interseções consecutivas

**O que fazer:** resolver cada interseção separadamente, mantendo o
estado da decisão atual até concluir a travessia.\
**Detecção:** duas ou mais regiões de ramificação próximas.\
**Cuidado:** não reutilizar o marcador de uma interseção para decidir a
próxima.

## 4. Descontinuidades

### 15 --- Gap curto

**O que fazer:** manter a direção e atravessar a lacuna com movimento
contínuo; procurar a continuação esperada à frente.\
**Detecção:** interrupção curta da linha em trecho aproximadamente
reto.\
**Cuidado:** não declarar linha perdida imediatamente quando a ausência
é compatível com um gap.

### 16 --- Gap longo

**O que fazer:** reduzir a velocidade antes da lacuna, preservar a
orientação estimada e procurar a linha na região prevista.\
**Detecção:** interrupção maior, mas ainda compatível com a geometria do
percurso.\
**Cuidado:** não aumentar excessivamente a distância de busca e capturar
uma linha de outro ramo.

### 17 --- Beco sem saída

**O que fazer:** na regra da OBR, reconhecer as duas marcações verdes
antes da interseção e seguir o caminho oposto indicado por elas,
retornando pela linha de onde veio.\
**Detecção:** duas marcações verdes associadas à interseção, conforme o
desenho e o sentido de aproximação do manual.\
**Cuidado:** não confundir com uma interseção comum marcada por apenas
um quadrado verde.

### 18 --- Linha obstruída

**O que fazer:** reconhecer que a linha está bloqueada por um objeto,
executar o comportamento de desvio exigido pela tarefa e procurar a
linha depois do obstáculo.\
**Detecção:** obstáculo ocupando a trajetória, com linha visível antes e
possivelmente depois dele.\
**Cuidado:** desviar não significa abandonar permanentemente o percurso.

### 19 --- Linha parcialmente encoberta

**O que fazer:** estimar a continuidade da linha usando a parte visível
antes da obstrução e procurar sua continuação depois dela.\
**Detecção:** parte da linha desaparece atrás de um objeto ou elemento
da pista.\
**Cuidado:** distinguir uma obstrução visual de um gap real.

### 20 --- Segmentos desconectados

**O que fazer:** verificar se os segmentos estão alinhados e se a
distância entre eles é compatível com uma descontinuidade atravessável.\
**Detecção:** trechos separados de linha no campo de visão.\
**Cuidado:** não conectar segmentos distantes sem evidência geométrica.

## 5. Formatos geométricos especiais

### 21 --- Círculo completo

**O que fazer:** acompanhar a curvatura continuamente, mantendo
velocidade estável e estimando a posição da linha à frente.\
**Detecção:** trajetória fechada ou circular.\
**Cuidado:** em uma pista real, verificar se existem entradas, saídas ou
ramificações associadas ao círculo.

### 22 --- Semicírculo

**O que fazer:** acompanhar a curva por aproximadamente meia volta e
estabilizar a direção na saída.\
**Detecção:** arco contínuo com mudança total de direção próxima de
180°.\
**Cuidado:** não confundir com um retorno em U muito fechado.

### 23 --- Zigue-zague

**O que fazer:** alternar as correções de direção sem perder a previsão
do próximo segmento.\
**Detecção:** sucessivas mudanças de orientação em sentidos alternados.\
**Cuidado:** limitar velocidade para evitar que a inércia leve o robô
para fora da linha.

### 24 --- Espiral

**O que fazer:** acompanhar a curvatura variável e atualizar
continuamente o centro e a direção local da trajetória.\
**Detecção:** curva que gira em torno de uma região central,
aproximando-se ou afastando-se dela.\
**Cuidado:** evitar depender de um raio fixo ou de uma única referência
de centro.

### 25 --- Curvas estreitas

**O que fazer:** reduzir velocidade, aumentar a atenção à orientação
local da linha e usar correções suaves e frequentes.\
**Detecção:** curva com raio pequeno em relação à distância entre eixos
e à capacidade de giro do robô.\
**Cuidado:** verificar se a câmera consegue enxergar a saída antes de o
robô chegar ao ponto de decisão.

------------------------------------------------------------------------

# Parte B --- 6 exemplos de marcadores verdes

## 6. Regra oficial de interseções marcadas

Na versão 1.1 do Manual de Regras e Instruções da OBR 2026 para Robótica
de Resgate presencial, uma interseção marcada tem três ou quatro
ramificações. O robô deve seguir o sentido indicado pelo marcador verde
**imediatamente anterior à interseção**, localizado na região interna da
curva. O manual especifica marcador verde de 2,5 cm × 2,5 cm.

Uma interseção sem marcação deve ser atravessada em linha reta, **mesmo
que exista um marcador verde diretamente depois dela**. O manual também
descreve o beco sem saída como um caso próprio, com **duas marcações
verdes antes da interseção**, indicando que o robô deve seguir o caminho
oposto e retornar pela linha de onde veio.

### 26 --- T com marcador à esquerda

**O que fazer:** ao chegar pelo ramo de entrada mostrado no exemplo,
virar à esquerda, pois o marcador está imediatamente antes da interseção
no lado correspondente à curva.\
**Implementação:** detectar o marcador, associá-lo à próxima interseção
e registrar a decisão `LEFT` até completar a conversão.

### 27 --- T com marcador à direita

**O que fazer:** virar à direita, seguindo a direção indicada pelo
marcador anterior à interseção.\
**Implementação:** registrar `RIGHT`, reduzir a velocidade e confirmar a
linha de saída.

### 28 --- Cruzamento + com marcador à esquerda

**O que fazer:** atravessar a região central e escolher o ramo à
esquerda indicado pelo marcador.\
**Implementação:** reconhecer quatro ramificações, localizar o marcador
associado à curva e selecionar a saída esquerda.

### 29 --- Cruzamento + com marcador à direita

**O que fazer:** escolher o ramo à direita indicado pelo marcador
anterior à interseção.\
**Implementação:** registrar `RIGHT` e confirmar que o robô entrou na
linha de saída correta.

### 30 --- Interseção sem marcador

**O que fazer:** seguir reto pela linha de entrada, sem converter para
os ramos laterais.\
**Implementação:** se não houver marcador válido antes da interseção,
selecionar `STRAIGHT`, desde que a situação corresponda à interseção sem
marcação descrita no manual.

### 31 --- Marcador depois da interseção

**O que fazer:** seguir reto. Um marcador verde que aparece somente
depois da interseção não altera a decisão daquele cruzamento.\
**Implementação:** limitar a busca do marcador à região anterior à
interseção. Não usar um marcador posterior para decidir a interseção
atual.

------------------------------------------------------------------------

## 7. Beco sem saída: caso oficial que também deve ser testado

O beco sem saída é uma situação oficial importante, embora não esteja
representado como painel próprio no conjunto de seis exemplos de
marcadores.

**O que fazer:**

1.  Detectar duas marcações verdes antes da interseção.
2.  Associar as duas marcações ao mesmo evento de beco sem saída.
3.  Interpretar o caminho oposto indicado pelo conjunto de marcadores,
    conforme o sentido de aproximação.
4.  Executar o retorno.
5.  Reencontrar e seguir a linha de onde o robô veio.

Não implemente o beco sem saída como "qualquer T sem saída". A regra
oficial usa duas marcações verdes e define o retorno pela linha de
origem.

------------------------------------------------------------------------

## 8. Condições físicas e visuais adicionais para testar

Os exemplos abaixo foram mencionados no planejamento inicial, mas não
são todos painéis individuais do primeiro conjunto de 25 imagens. São
testes de robustez recomendados.

  -----------------------------------------------------------------------
  Situação                            Comportamento esperado
  ----------------------------------- -----------------------------------
  Linha mais larga ou mais estreita   Ajustar a segmentação sem deslocar
                                      artificialmente o centro da linha.

  Linha desgastada ou desbotada       Usar limiar adaptável e
                                      continuidade espacial; reduzir
                                      velocidade se a confiança cair.

  Marcação colorida                   Separar a detecção de cores da
                                      segmentação da linha escura.

  Mudança de superfície               Recalibrar exposição/limiar quando
                                      necessário e manter a geometria da
                                      linha.

  Sombras                             Evitar classificar sombra como
                                      linha; usar cor, contraste e
                                      continuidade.

  Reflexos e brilho                   Detectar regiões saturadas e
                                      reduzir a confiança da segmentação.

  Subida                              Manter a linha centralizada e
                                      compensar a alteração de tração.

  Descida                             Controlar velocidade para evitar
                                      aceleração e perda de aderência.

  Lombada                             Manter estabilidade mecânica e
                                      evitar que a câmera perca a
                                      referência da linha.

  Gangorra                            Atravessar com velocidade
                                      controlada e manter a direção
                                      durante o movimento da placa.

  Desvio de obstáculo                 Detectar o obstáculo, contorná-lo
                                      conforme a tarefa e reencontrar a
                                      linha.

  Desnível entre ladrilhos            Tolerar pequenas mudanças de
                                      inclinação e perspectiva sem perder
                                      a linha.

  Curva sobre rampa                   Combinar estimativa de curvatura
                                      com controle de velocidade e
                                      tração.

  Curva próxima à borda               Manter a trajetória sem permitir
                                      que o robô saia do ladrilho.
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 9. Máquina de estados sugerida

Uma implementação pode usar estados separados para percepção, decisão e
movimento:

1.  `FOLLOW_LINE` --- seguimento normal.
2.  `APPROACH_CURVE` --- aproximação de curva e redução preventiva.
3.  `FOLLOW_CURVE` --- acompanhamento de curva.
4.  `DETECT_INTERSECTION` --- confirmação de T, + ou bifurcação.
5.  `READ_GREEN_MARKER` --- leitura do marcador anterior à interseção.
6.  `TURN_LEFT` --- conversão à esquerda.
7.  `TURN_RIGHT` --- conversão à direita.
8.  `GO_STRAIGHT` --- travessia reta.
9.  `DEAD_END_RETURN` --- retorno indicado por duas marcações verdes.
10. `CROSS_GAP` --- travessia de lacuna.
11. `RECOVER_LINE` --- busca controlada da linha perdida.
12. `OBSTACLE_HANDLING` --- comportamento de desvio de obstáculo.
13. `RAMP_MODE` --- controle em rampa.
14. `LOW_CONFIDENCE` --- reduzir velocidade e tentar recuperar uma
    detecção confiável.
15. `STOP` --- parada segura quando não for possível continuar.

**Regra de projeto:** não execute uma conversão apenas porque um quadro
isolado parece mostrar um marcador. Confirme a detecção por mais de um
quadro, associe o marcador à próxima interseção e mantenha a decisão até
a manobra terminar.

------------------------------------------------------------------------

## 10. Sequência recomendada de testes

1.  Reta e curva suave.
2.  Curvas de 45° e 90°.
3.  Curva em S e curvas consecutivas.
4.  Curva de 180° e raio variável.
5.  Interseções T e + sem marcador.
6.  T e + com marcador à esquerda e à direita.
7.  Marcador depois da interseção.
8.  Beco sem saída com duas marcações.
9.  Gap curto e longo.
10. Linha parcialmente encoberta e linha perdida.
11. Variações de largura, iluminação, sombras e reflexos.
12. Rampas, lombadas, gangorra e desníveis.
13. Combinações de curva, interseção, gap e obstáculo.

Registre para cada teste: imagem original, máscara de segmentação,
classe reconhecida, confiança, erro lateral, orientação estimada,
velocidade comandada, correção dos motores e resultado da manobra.

------------------------------------------------------------------------

## 11. Observações sobre a OBR

Este README é um guia de engenharia e testes, não substitui o
regulamento. O Manual de Regras e Instruções 2026 consultado é a versão
1.1, de julho de 2026, para a modalidade Robótica de Resgate presencial,
Regional e Estadual. A organização pode atualizar as regras; verifique
sempre a versão aplicável à sua etapa e nível.

Pontos oficiais relevantes do manual consultado:

-   A linha escura pode fazer curvas de qualquer angulação, incluindo
    retas, curvas grandes e pequenas, curvas de 90°, zigue-zagues e
    círculos.
-   A arena pode incluir gaps, rampas, interseções, becos sem saída,
    lombadas, gangorras e obstáculos.
-   Gaps oficiais são colocados em trechos retos; o comprimento máximo
    indicado é de 10 cm no Nível 1 e 15 cm no Nível 2.
-   Interseções marcadas usam marcador verde de 2,5 cm × 2,5 cm antes do
    cruzamento.
-   Interseções sem marcação devem ser atravessadas em linha reta, mesmo
    quando há marcador diretamente depois.
-   Beco sem saída usa duas marcações verdes antes da interseção e exige
    seguir o caminho oposto, retornando pela linha de origem.

### Fontes oficiais

-   [Documentos e Manuais da OBR --- temporada
    2026](https://obr.robocup.org.br/documentos-e-manuais/)
-   [Manual OBR 2026 --- Robótica de Resgate, Regional e Estadual,
    versão 1.1
    (PDF)](https://obr.robocup.org.br/wp-content/uploads/2026/07/OBR2026_REGIONAL_ESTADUAL_MANUAL-DE-REGRAS-E-INSTRUCOES_v1.2.pdf)
