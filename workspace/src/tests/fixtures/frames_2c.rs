#[path = "vision_2b.rs"]
pub mod vision_2b;

pub type ErroGeracao = vision_2b::FixtureError;
use std::collections::{HashSet, VecDeque};

/// Identidade lógica da origem, independente da época que ela publica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DominioFonte(pub u64);

/// Identificador opaco de uma ativação da fonte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EpocaFonte(pub u64);

/// Amostra 2C: domínio de origem e o quadro determinístico já gerado em 2B.
#[derive(Debug, Clone, PartialEq)]
pub struct Amostra {
    pub dominio: DominioFonte,
    pub origem: vision_2b::Amostra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroEntrega {
    DominioDivergente,
    EpocaDivergente,
    FonteEncerrada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroTrocaEpoca {
    IdentidadeJaUsada,
}

/// Resultado do consumidor: espera, fim e falha são estados distintos.
#[derive(Debug, Clone, PartialEq)]
pub enum EstadoCaptura {
    Quadro(Amostra),
    Aguardando,
    Fim,
    Erro(ErroFonte),
}

/// Falha simulada da fonte; não representa erro de câmera ou hardware real.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroFonte {
    FalhaSimulada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstadoFonte {
    Aguardando,
    AusenciaTemporaria,
    Fim,
    Erro(ErroFonte),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroFixture {
    SequenciaDesconhecida,
    Geracao(ErroGeracao),
}

/// Seleciona o conteúdo pelo ID de sequência 2B. A época é exclusivamente a
/// identidade da ativação e substitui a época gravada na amostra-base 2B. O
/// timestamp continua sendo o da receita 2B; normalização temporal de replay
/// para um relógio ativo não é modelada nesta fixture 2C.
pub fn gerar_amostra(
    dominio: DominioFonte,
    epoca_ativa: EpocaFonte,
    sequencia_id: &str,
    indice: u32,
) -> Result<Amostra, ErroFixture> {
    let sequencia = vision_2b::catalogo()
        .iter()
        .find(|sequencia| sequencia.id == sequencia_id)
        .ok_or(ErroFixture::SequenciaDesconhecida)?;
    let mut origem = vision_2b::gerar(sequencia, indice).map_err(ErroFixture::Geracao)?;
    origem.quadro.envelope.epoca_fonte = epoca_ativa.0;

    Ok(Amostra { dominio, origem })
}

/// Fila sintética 2C. Não valida layout de quadros: a entrega mantém quadros
/// malformados disponíveis para que testes futuros exercitem o consumidor.
pub struct FilaFrames {
    dominio: DominioFonte,
    epoca: EpocaFonte,
    epocas_ativadas: HashSet<EpocaFonte>,
    fila: VecDeque<Amostra>,
    estado_fonte: EstadoFonte,
}

impl FilaFrames {
    pub fn nova(dominio: DominioFonte, epoca: EpocaFonte) -> Self {
        Self {
            dominio,
            epoca,
            epocas_ativadas: HashSet::from([epoca]),
            fila: VecDeque::new(),
            estado_fonte: EstadoFonte::Aguardando,
        }
    }

    /// Aceita somente amostras da identidade ativa. O conteúdo do quadro não
    /// é inspecionado nem corrigido nesta fixture.
    pub fn entregar(&mut self, amostra: Amostra) -> Result<(), ErroEntrega> {
        if amostra.dominio != self.dominio {
            return Err(ErroEntrega::DominioDivergente);
        }
        if amostra.origem.quadro.envelope.epoca_fonte != self.epoca.0 {
            return Err(ErroEntrega::EpocaDivergente);
        }
        if !matches!(
            self.estado_fonte,
            EstadoFonte::Aguardando | EstadoFonte::AusenciaTemporaria
        ) {
            return Err(ErroEntrega::FonteEncerrada);
        }

        self.fila.push_back(amostra);
        self.estado_fonte = EstadoFonte::Aguardando;
        Ok(())
    }

    /// Ativa uma época inédita na instância (independente do domínio) e limpa
    /// a fila. A unicidade é apenas por instância; coordenação entre instâncias
    /// ou reinícios fica a cargo do chamador.
    pub fn trocar_epoca(
        &mut self,
        dominio: DominioFonte,
        epoca: EpocaFonte,
    ) -> Result<usize, ErroTrocaEpoca> {
        if !self.epocas_ativadas.insert(epoca) {
            return Err(ErroTrocaEpoca::IdentidadeJaUsada);
        }

        let descartadas = self.fila.len();
        self.fila.clear();
        self.dominio = dominio;
        self.epoca = epoca;
        self.estado_fonte = EstadoFonte::Aguardando;
        Ok(descartadas)
    }

    /// Registra ausência temporária sem confundi-la com fim ou erro.
    pub fn informar_ausencia_temporaria(&mut self) {
        if matches!(
            self.estado_fonte,
            EstadoFonte::Aguardando | EstadoFonte::AusenciaTemporaria
        ) {
            self.estado_fonte = EstadoFonte::AusenciaTemporaria;
        }
    }

    pub fn informar_fim(&mut self) {
        self.estado_fonte = EstadoFonte::Fim;
    }

    pub fn informar_erro(&mut self, erro: ErroFonte) {
        self.estado_fonte = EstadoFonte::Erro(erro);
    }

    /// Entrega itens já enfileirados antes de retornar o estado da fonte.
    pub fn consumir(&mut self) -> EstadoCaptura {
        if let Some(amostra) = self.fila.pop_front() {
            return EstadoCaptura::Quadro(amostra);
        }

        match self.estado_fonte {
            EstadoFonte::Aguardando | EstadoFonte::AusenciaTemporaria => EstadoCaptura::Aguardando,
            EstadoFonte::Fim => EstadoCaptura::Fim,
            EstadoFonte::Erro(erro) => EstadoCaptura::Erro(erro),
        }
    }

    pub fn esta_vazia(&self) -> bool {
        self.fila.is_empty()
    }
}
