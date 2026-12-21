# Plano de 10 fases — seguimento de linha da V2

**Entrega:** fazer o robô seguir linha com a Camera Module 2 (CSI), o Raspberry Pi e o Mega 2560 com PCB, ligados por USB. Nas fases **1 a 9**, desenvolver e verificar no desktop, por compilação cruzada, imagens, reprodução de sequências e simulação. **A fase 10 é a primeira a usar o robô real.** Obstáculos, resgate e garra não fazem parte desse marco.

## Como distribuir aos subagentes

- Delegue por ID, uma tarefa por vez, com as entradas, os arquivos sob sua responsabilidade e a verificação esperada. Os IDs entre parênteses são dependências; tarefas de fases diferentes podem começar assim que essas dependências estiverem prontas.
- Evite delegar verificações ou dúvidas simples que o orquestrador possa resolver diretamente. Para trabalho curto que precise de delegação, use os perfis rápidos configurados e não use Kimi nem GLM.
- Distribua os agentes entre provedores: diagnóstico, documentação e validação no OpenCode Lightning; arquitetura e testes no NVIDIA Lightning; implementação e revisão no GitHub Copilot; segurança no NVIDIA Super VL. Use OpenAI somente pelo `subagent-complexo` em tarefas comprovadamente complexas; não use modelos lentos ou de alta capacidade para trabalho simples.
- Se um modelo/provedor estiver explicitamente indisponível antes do início do trabalho, tente uma vez o agente pareado com sufixo `-fallback`; os pares e provedores ficam em `.opencode/opencode.json`.
- Use os contratos e vetores das fases 1 e 2 como referência comum. Quem implementa um lado da interface pode testar contra mensagens gravadas ou um dublê, sem esperar pelo outro lado.
- Dê um único responsável a cada arquivo compartilhado (`Cargo.toml`, `main.rs`, arquivos que registram módulos e configuração de build). Reserve alterações nesses arquivos para as tarefas de integração. Cada subagente entrega sua mudança, o comando executado e o resultado da verificação.

## 1. Fixar os contratos e o escopo da pista

Consulte o [índice de integração da Fase 1](FASE-1-CONTRATOS.md) para autoridades, interfaces e marcos de verificação de 2A–2D. Os contratos 1A–1D têm aprovação estática individual; a integração documental ainda requer validação independente e revisão humana, sem comprovar implementação ou testes executados.

- **1A · Protocolo USB.** Especificar enquadramento, unidades de movimento, confirmação, heartbeat, parada e rearme. Usar o serial textual a 115200 baud do legado como ponto de partida e registrar o que a V2 precisa aceitar.
- **1B · Contrato câmera → visão → controle.** Definir formato do quadro, convenção esquerda/direita, erro lateral, confiança, ausência de linha e instante associado ao quadro.
- **1C · Referência da PCB.** Extrair pinagem, polaridade e canais PWM do sketch e da documentação da PCB. Registrar partida/reset sem atuação de motores ou garra, com atuação lógica inicialmente travada e sem autoteste com movimento neste marco; qualquer retorno de autoteste com atuação exige mudança futura e revisão explícita.
- **1D · Casos e métricas.** Recortar os cenários do primeiro marco (retas, curvas, cantos, lacunas e perda de linha) e tratar cruzamentos conforme a regra aplicável ou como caso ambíguo sem manobra definida. Fixar metas provisórias de erro, tempo de ciclo e parada para teste no desktop.

## 2. Preparar a verificação sem robô

- **2A · Build mínimo do Mega (1C).** Criar o pacote `firmware/mega-pcb/` e gerar um ELF mínimo para o ATmega2560. Isolar a configuração AVR do build do Pi. Guardar o comando reproduzível; gravação fica para a fase 10.
- **2B · Imagens de referência (1B, 1D).** Construir quadros sintéticos com posição esperada da linha. Cobrir deslocamento, inclinação, sombras, contraste baixo e ausência de linha com geração determinística.
- **2C · Dublês do Pi (1A, 1B).** Criar relógio controlável, fonte de quadros e transporte serial em memória. Demonstrar que o teste pode avançar no tempo e injetar desconexão sem dispositivo real.
- **2D · Vetores do protocolo (1A).** Preparar casos comuns de bytes e resultados esperados para Pi e Mega: linha fragmentada, comando inválido, confirmação, heartbeat e parada. Usar os mesmos dados nos dois lados.

## 3. Implementar a percepção da linha

- **3A · Preparar imagem (2B).** Implementar orientação, recorte e normalização; testar a conversão das coordenadas do recorte para as do quadro.
- **3B · Segmentar a linha (2B).** Produzir a máscara a partir de imagens já preparadas; testar contraste, sombra, ruído e pista vazia.
- **3C · Estimar geometria (1B, 2B).** Extrair posição, direção e confiança a partir de máscaras conhecidas; distinguir linha ausente de detecção ambígua.
- **3D · Ligar o pipeline (3A–3C).** Processar quadros completos e comparar saída e tempo de processamento contra as referências do desktop.

## 4. Implementar o controle de seguimento

- **4A · Correção de direção (1B, 1D).** Transformar erro lateral e direção da linha em correção limitada. Testar sinal da curva, simetria e saturação com observações sintéticas.
- **4B · Estados e bloqueios (1A, 1B, 2C).** Permitir movimento somente com quadro recente, linha válida e comunicação operacional. Testar perda, expiração e retorno com relógio simulado; nenhuma recuperação pode reutilizar comando antigo.
- **4C · Velocidade e limites (1A, 1D).** Definir avanço em reta e redução em curvas, com limites configuráveis. Testar que baixa confiança reduz o avanço e que diminuição de velocidade tem prioridade sobre a suavização.
- **4D · Compor o controlador (4A–4C).** Exercitar a sequência reta → curva → perda → retomada com observações simuladas e conferir os comandos gerados.

## 5. Desenvolver os adaptadores do Raspberry Pi

- **5A · Fonte de reprodução (2B, 2C).** Ler sequências gravadas ou sintéticas com marcações de tempo, usando a mesma interface de quadros da aplicação.
- **5B · Captura CSI (1B, 2C).** Selecionar e encapsular o backend da Camera Module 2. Simular entrega, erro e fim de captura no desktop; guardar a confirmação na câmera real para a fase 10.
- **5C · Codec serial do Pi (2D).** Implementar codificação e leitura incremental de mensagens. Verificar os vetores compartilhados, incluindo fragmentação e mensagens inválidas.
- **5D · Sessão USB (1A, 2C).** Implementar conexão, heartbeat, detecção de silêncio e reconexão com transporte falso. Confirmar que desligar e reconectar não reenvia comandos de movimento pendentes.

## 6. Desenvolver a lógica e os drivers do Mega PCB

- **6A · Parser de comandos (2D).** Validar cada mensagem e seus limites com os vetores comuns em testes no desktop. Comando inválido não pode virar movimento.
- **6B · Mistura dos motores (1A, 1C).** Converter avanço e correção em saídas limitadas para as rodas, com testes de direção, simetria, saturação e saída zero.
- **6C · Watchdog e parada (1A, 1C).** Implementar a transição de partida, habilitação, diminuição de velocidade e rearme com relógio simulado. Confirmar que perda de tráfego diminui a saída mesmo sem ordem do Pi.
- **6D · Drivers da PCB (1C, 2A).** Implementar os adaptadores AVR de serial, PWM e direção conforme a tabela da PCB. Conferir o mapeamento com saídas simuladas e a integração inicial por compilação cruzada.

## 7. Integrar os dois programas sem hardware

- **7A · Executável do Pi (3D, 4D, 5A–5D).** Ligar quadros, percepção, controle e USB. Demonstrar no desktop a opção de reproduzir quadros e capturar comandos sem abrir a câmera ou a serial real.
- **7B · Executável do Mega (6A–6D).** Ligar parser, supervisão e saídas no firmware. Gerar o ELF completo e exercitar o mesmo fluxo com drivers substitutos no desktop.
- **7C · Simulação em malha fechada (4D, 6B).** Criar um modelo simples que atualize a posição virtual do robô a partir dos comandos de roda e gere novas observações de linha. Demonstrar correção de desvios iniciais para ambos os lados.
- **7D · Ponta a ponta (7A, 7B).** Passar quadros e bytes pelos dois programas ou seus núcleos, usando relógio e transporte simulados. Conferir a sequência quadro → comando → saída de roda → controle de velocidade.

## 8. Cobrir regressões e falhas antes da pista

- **8A · Regressão visual (7D).** Reproduzir retas, curvas, cantos, lacunas e variações de iluminação. Comparar a posição estimada e a proporção de quadros válidos com as expectativas de cada sequência.
- **8B · Regressão de trajetória (7C, 7D).** Medir erro lateral, oscilações e saturação na simulação. Rodar a mesma trajetória com atrasos de quadro e diferentes desvios iniciais.
- **8C · Falhas de visão (7D).** Injetar quadro vazio, atrasado, fora de ordem e perda de linha. Registrar a diminuição de velocidade e verificar a transição ao receber quadros válidos novamente.
- **8D · Falhas da comunicação (7D).** Injetar silêncio, desconexão/reconexão, mensagem truncada e reinício simulado do Mega. Verificar parada, expiração do watchdog e ausência de movimento antigo após o rearme.

## 9. Validar os builds e preparar o ensaio

- **9A · Artefato do Pi (7A).** Compilar para a arquitetura e o sistema escolhidos para o Pi e registrar as dependências do backend CSI. Confirmar também `cargo fmt --check` e `cargo test --locked` na raiz da V2.
- **9B · Artefato do Mega (7B).** Gerar o firmware de release para a PCB, conferir tamanho de flash/RAM e registrar o comando de gravação sem executá-lo.
- **9C · Roteiro de bancada e pista (1C, 1D, 7D).** Preparar a sequência de ensaio, os limites iniciais de movimento, os pontos de parada imediata e os dados a registrar para reproduzir problemas depois.
- **9D · Revisão de prontidão (8A–8D, 9A–9C).** Consolidar os resultados, associar cada critério a um teste e congelar o conjunto inicial de parâmetros. Só liberar a fase 10 com os builds, o ponta a ponta e a matriz de falhas aprovados.

## 10. Validar em bancada e na pista

- **10A · Câmera no Pi (9D).** Abrir a Camera Module 2 real com a atuação desabilitada. Gravar imagens da montagem e conferir orientação, latência e estabilidade da captura.
- **10B · USB e atuação em bancada (9D).** Gravar o Mega, confirmar a troca de mensagens sem movimento e, com as rodas em diminuição de velocidade, conferir direção e corte por desconexão.
- **10C · Pista em baixa velocidade (10A, 10B).** Validar retas e curvas; depois provocar perda de linha e confirmar a diminuição de velocidade. Registrar quadros, comandos e configurações de cada percurso.
- **10D · Reproduzir e fechar o marco (10C).** Transformar falhas observadas em casos de reprodução no desktop, ajustar com base nesses casos e repetir na pista os testes afetados.

As tarefas da fase 10 são passos operacionais; agende-as em sequência se só houver um robô. A simulação mede a lógica e suas respostas a falhas. A bancada e a pista confirmam o que depende de montagem, iluminação, latência real e aderência.
