#[path = "../fixtures/vision_2b.rs"]
pub mod vision_2b;

use obr_robot::vision::observacao::MotivoInvalida;
use obr_robot::vision::quadro::{Envelope, EpocaFonte, Formato, Orientacao, QuadroEntrada};

#[allow(
    dead_code,
    reason = "o suporte é incluído também por binários de teste que não exercitam replay"
)]
pub struct ReplaySimulado {
    base_mono_us: u64,
    primeiro_gravado_us: u64,
}

#[allow(
    dead_code,
    reason = "novo e normalizar são exercitados no teste dedicado de replay, não em todos os binários"
)]
impl ReplaySimulado {
    pub fn novo(base_mono_us: u64, primeiro_gravado_us: u64) -> Self {
        Self {
            base_mono_us,
            primeiro_gravado_us,
        }
    }

    pub fn normalizar(&self, gravado_us: u64) -> Result<u64, MotivoInvalida> {
        let deslocamento_us = gravado_us
            .checked_sub(self.primeiro_gravado_us)
            .ok_or(MotivoInvalida::Aritmetica)?;
        self.base_mono_us
            .checked_add(deslocamento_us)
            .ok_or(MotivoInvalida::Aritmetica)
    }
}

pub struct Cenario {
    pub id: &'static str,
    pub quadro: vision_2b::Quadro,
    pub perfil: vision_2b::Perfil,
    pub x_verdade: Option<u32>,
}

pub fn entrada(cenario: &Cenario) -> QuadroEntrada<'_> {
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(cenario.quadro.envelope.epoca_fonte),
            timestamp_captura_us: cenario.quadro.envelope.timestamp_captura_us,
        },
        formato: match cenario.quadro.formato {
            vision_2b::Formato::Gray8 => Formato::Gray8,
            vision_2b::Formato::Rgb24 => Formato::Rgb24,
            vision_2b::Formato::Yuv420 => Formato::Yuv420,
        },
        largura: cenario.quadro.largura,
        altura: cenario.quadro.altura,
        stride: cenario.quadro.stride,
        canais: cenario.quadro.canais,
        orientacao: match cenario.quadro.orientacao {
            vision_2b::Orientacao::Normal => Orientacao::Normal,
            vision_2b::Orientacao::Rot180 => Orientacao::Rot180,
            vision_2b::Orientacao::FlipH => Orientacao::FlipH,
            vision_2b::Orientacao::FlipV => Orientacao::FlipV,
        },
        dados: &cenario.quadro.dados,
    }
}

pub fn baixo_contraste_sombreado() -> Cenario {
    let sequencia = vision_2b::catalogo()
        .iter()
        .find(|sequencia| sequencia.id == "c1-baixo-contraste")
        .expect("a fixture histórica deve conter c1-baixo-contraste");
    let amostra = vision_2b::gerar(sequencia, 0).expect("a fixture deve gerar o quadro");
    let mut quadro = amostra.quadro;
    for y in 260..440 {
        for x in 240..400 {
            let indice = usize::try_from(y)
                .ok()
                .and_then(|linha| usize::try_from(quadro.stride).ok()?.checked_mul(linha))
                .and_then(|inicio| usize::try_from(x).ok()?.checked_add(inicio))
                .expect("índice da região sombreada cabe no buffer da fixture");
            let pixel = quadro
                .dados
                .get_mut(indice)
                .expect("região sombreada está dentro da fixture");
            *pixel = u8::try_from((3_u16 * u16::from(*pixel)) / 4)
                .expect("a escala 3/4 permanece no domínio u8");
        }
    }

    Cenario {
        id: "baixo-contraste-sombreado",
        quadro,
        perfil: amostra.perfil,
        x_verdade: Some(320),
    }
}

pub fn fundo_sombreado(largura_faixa: u32) -> Cenario {
    let amostra = vision_2b::gerar_sem_linha().expect("a fixture deve gerar o quadro sem linha");
    let mut quadro = amostra.quadro;
    let stride = usize::try_from(quadro.stride).expect("stride da fixture cabe em usize");
    let largura = usize::try_from(quadro.largura).expect("largura da fixture cabe em usize");
    for linha in quadro.dados.chunks_exact_mut(stride) {
        linha[..largura].fill(140);
    }

    let centro = quadro.largura / 2;
    let inicio = centro.saturating_sub(largura_faixa / 2);
    let fim = inicio.saturating_add(largura_faixa).min(quadro.largura);
    for y in 260..440 {
        let linha_inicio = usize::try_from(y)
            .ok()
            .and_then(|linha| usize::try_from(quadro.stride).ok()?.checked_mul(linha))
            .expect("offset da linha cabe no buffer da fixture");
        for x in inicio..fim {
            let indice = linha_inicio
                .checked_add(usize::try_from(x).expect("x cabe em usize"))
                .expect("índice do pixel cabe em usize");
            quadro.dados[indice] = 105;
        }
    }

    let id = match largura_faixa {
        9 => "fundo-sombreado-9px",
        40 => "fundo-sombreado-40px",
        160 => "fundo-sombreado-160px",
        _ => "fundo-sombreado",
    };
    Cenario {
        id,
        quadro,
        perfil: amostra.perfil,
        x_verdade: None,
    }
}
