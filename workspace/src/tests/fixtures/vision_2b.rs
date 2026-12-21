#![allow(dead_code)]

const LARGURA: u32 = 640;
const ALTURA: u32 = 480;
const STRIDE: u32 = 648;
const ROI: Roi = Roi {
    x0: 100,
    y0: 200,
    largura: 440,
    altura: 280,
};
const Y_REF: u32 = 400;
const LINHA: u8 = 20;
const FUNDO: u8 = 220;
const PADDING: u8 = 0xA5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope {
    pub epoca_fonte: u64,
    pub timestamp_captura_us: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    Gray8,
    Rgb24,
    Yuv420,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientacao {
    Normal,
    Rot180,
    FlipH,
    FlipV,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roi {
    pub x0: u32,
    pub y0: u32,
    pub largura: u32,
    pub altura: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perfil {
    pub roi: Roi,
    pub y_ref: u32,
    pub limiar_confianca: f64,
    pub idade_maxima_us: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quadro {
    pub envelope: Envelope,
    pub formato: Formato,
    pub largura: u32,
    pub altura: u32,
    pub stride: u32,
    pub canais: u8,
    pub orientacao: Orientacao,
    pub dados: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdade {
    pub x_verdade: u32,
    pub deslocamento_d: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Amostra {
    pub indice: u32,
    pub quadro: Quadro,
    pub perfil: Perfil,
    pub agora_us: u64,
    pub verdade: Option<Verdade>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caso {
    C1,
    C2Esquerda,
    C2Direita,
    C3,
    C4,
    C5A,
    InclinadaEsquerda,
    InclinadaDireita,
    SemLinha,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Luz {
    Normal,
    Sombra,
    BaixoContraste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sequencia {
    pub id: &'static str,
    pub caso: Caso,
    pub luz: Luz,
    pub epoca_fonte: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureError {
    Indice,
    Dimensoes,
    Aritmetica,
    Roi,
    Geometria,
}

const CATALOGO: [Sequencia; 20] = [
    Sequencia {
        id: "c1-normal",
        caso: Caso::C1,
        luz: Luz::Normal,
        epoca_fonte: 1,
    },
    Sequencia {
        id: "c1-sombra",
        caso: Caso::C1,
        luz: Luz::Sombra,
        epoca_fonte: 2,
    },
    Sequencia {
        id: "c1-baixo-contraste",
        caso: Caso::C1,
        luz: Luz::BaixoContraste,
        epoca_fonte: 3,
    },
    Sequencia {
        id: "c2-esquerda-normal",
        caso: Caso::C2Esquerda,
        luz: Luz::Normal,
        epoca_fonte: 4,
    },
    Sequencia {
        id: "c2-esquerda-sombra",
        caso: Caso::C2Esquerda,
        luz: Luz::Sombra,
        epoca_fonte: 5,
    },
    Sequencia {
        id: "c2-esquerda-baixo-contraste",
        caso: Caso::C2Esquerda,
        luz: Luz::BaixoContraste,
        epoca_fonte: 6,
    },
    Sequencia {
        id: "c2-direita-normal",
        caso: Caso::C2Direita,
        luz: Luz::Normal,
        epoca_fonte: 7,
    },
    Sequencia {
        id: "c2-direita-sombra",
        caso: Caso::C2Direita,
        luz: Luz::Sombra,
        epoca_fonte: 8,
    },
    Sequencia {
        id: "c2-direita-baixo-contraste",
        caso: Caso::C2Direita,
        luz: Luz::BaixoContraste,
        epoca_fonte: 9,
    },
    Sequencia {
        id: "c3-normal",
        caso: Caso::C3,
        luz: Luz::Normal,
        epoca_fonte: 10,
    },
    Sequencia {
        id: "c3-sombra",
        caso: Caso::C3,
        luz: Luz::Sombra,
        epoca_fonte: 11,
    },
    Sequencia {
        id: "c3-baixo-contraste",
        caso: Caso::C3,
        luz: Luz::BaixoContraste,
        epoca_fonte: 12,
    },
    Sequencia {
        id: "c4-normal",
        caso: Caso::C4,
        luz: Luz::Normal,
        epoca_fonte: 13,
    },
    Sequencia {
        id: "c4-sombra",
        caso: Caso::C4,
        luz: Luz::Sombra,
        epoca_fonte: 14,
    },
    Sequencia {
        id: "c4-baixo-contraste",
        caso: Caso::C4,
        luz: Luz::BaixoContraste,
        epoca_fonte: 15,
    },
    Sequencia {
        id: "c5a-normal",
        caso: Caso::C5A,
        luz: Luz::Normal,
        epoca_fonte: 16,
    },
    Sequencia {
        id: "c5a-sombra",
        caso: Caso::C5A,
        luz: Luz::Sombra,
        epoca_fonte: 17,
    },
    Sequencia {
        id: "c5a-baixo-contraste",
        caso: Caso::C5A,
        luz: Luz::BaixoContraste,
        epoca_fonte: 18,
    },
    Sequencia {
        id: "inclinada-direita-normal",
        caso: Caso::InclinadaDireita,
        luz: Luz::Normal,
        epoca_fonte: 19,
    },
    Sequencia {
        id: "inclinada-esquerda-normal",
        caso: Caso::InclinadaEsquerda,
        luz: Luz::Normal,
        epoca_fonte: 20,
    },
];

pub fn catalogo() -> &'static [Sequencia] {
    &CATALOGO
}

pub fn gerar(seq: &Sequencia, indice: u32) -> Result<Amostra, FixtureError> {
    if indice >= 20 {
        return Err(FixtureError::Indice);
    }
    if seq.caso == Caso::SemLinha {
        return Err(FixtureError::Geometria);
    }

    validar_roi(ROI, Y_REF, LARGURA, ALTURA)?;
    let largura = usize::try_from(LARGURA).map_err(|_| FixtureError::Aritmetica)?;
    let altura = usize::try_from(ALTURA).map_err(|_| FixtureError::Aritmetica)?;
    let stride = usize::try_from(STRIDE).map_err(|_| FixtureError::Aritmetica)?;
    if STRIDE < LARGURA || largura == 0 || altura == 0 {
        return Err(FixtureError::Dimensoes);
    }
    let tamanho = altura.checked_mul(stride).ok_or(FixtureError::Aritmetica)?;
    let fundo = match seq.luz {
        Luz::BaixoContraste => 140,
        Luz::Normal | Luz::Sombra => FUNDO,
    };
    let mut dados = vec![fundo; tamanho];

    for y in 0..altura {
        let y_i64 = i64::try_from(y).map_err(|_| FixtureError::Aritmetica)?;
        let centro = centro_da_receita(seq.caso, indice, y_i64)?;
        if let Some(centro) = centro {
            for x in 0..largura {
                let x_i64 = i64::try_from(x).map_err(|_| FixtureError::Aritmetica)?;
                if pixel_de_linha(seq.caso, x_i64, y_i64, centro) {
                    let offset = y
                        .checked_mul(stride)
                        .and_then(|linha| linha.checked_add(x))
                        .ok_or(FixtureError::Aritmetica)?;
                    let valor_linha = match seq.luz {
                        Luz::BaixoContraste => 100,
                        Luz::Normal | Luz::Sombra => LINHA,
                    };
                    dados[offset] = valor_linha;
                }
            }
        }
    }

    if seq.luz == Luz::Sombra {
        let x_inicio = usize::try_from(240_u32).map_err(|_| FixtureError::Aritmetica)?;
        let x_fim = usize::try_from(400_u32).map_err(|_| FixtureError::Aritmetica)?;
        let y_inicio = usize::try_from(260_u32).map_err(|_| FixtureError::Aritmetica)?;
        let y_fim = usize::try_from(440_u32).map_err(|_| FixtureError::Aritmetica)?;
        for y in y_inicio..y_fim {
            for x in x_inicio..x_fim {
                let offset = y
                    .checked_mul(stride)
                    .and_then(|linha| linha.checked_add(x))
                    .ok_or(FixtureError::Aritmetica)?;
                let pixel = u16::from(dados[offset]);
                dados[offset] =
                    u8::try_from((3_u16 * pixel) / 4).map_err(|_| FixtureError::Aritmetica)?;
            }
        }
    }

    preencher_padding(&mut dados, largura, altura, stride)?;

    let indice_u64 = u64::from(indice);
    let incremento = indice_u64
        .checked_mul(33_333)
        .ok_or(FixtureError::Aritmetica)?;
    let timestamp_captura_us = 1_000_000_u64
        .checked_add(incremento)
        .ok_or(FixtureError::Aritmetica)?;
    let agora_us = timestamp_captura_us
        .checked_add(10_000)
        .ok_or(FixtureError::Aritmetica)?;
    let x_verdade = verdade_da_receita(seq.caso, indice)?;
    let deslocamento_d = i64::from(x_verdade)
        .checked_sub(i64::from(LARGURA / 2))
        .ok_or(FixtureError::Aritmetica)?;

    Ok(Amostra {
        indice,
        quadro: Quadro {
            envelope: Envelope {
                epoca_fonte: seq.epoca_fonte,
                timestamp_captura_us,
            },
            formato: Formato::Gray8,
            largura: LARGURA,
            altura: ALTURA,
            stride: STRIDE,
            canais: 1,
            orientacao: Orientacao::Normal,
            dados,
        },
        perfil: Perfil {
            roi: ROI,
            y_ref: Y_REF,
            limiar_confianca: 0.5,
            idade_maxima_us: 200_000,
        },
        agora_us,
        verdade: Some(Verdade {
            x_verdade,
            deslocamento_d,
        }),
    })
}

pub fn gerar_sem_linha() -> Result<Amostra, FixtureError> {
    validar_roi(ROI, Y_REF, LARGURA, ALTURA)?;
    let largura = usize::try_from(LARGURA).map_err(|_| FixtureError::Aritmetica)?;
    let altura = usize::try_from(ALTURA).map_err(|_| FixtureError::Aritmetica)?;
    let stride = usize::try_from(STRIDE).map_err(|_| FixtureError::Aritmetica)?;
    let tamanho = altura.checked_mul(stride).ok_or(FixtureError::Aritmetica)?;
    let mut dados = vec![FUNDO; tamanho];
    preencher_padding(&mut dados, largura, altura, stride)?;

    Ok(Amostra {
        indice: 0,
        quadro: Quadro {
            envelope: Envelope {
                epoca_fonte: 21,
                timestamp_captura_us: 1_000_000,
            },
            formato: Formato::Gray8,
            largura: LARGURA,
            altura: ALTURA,
            stride: STRIDE,
            canais: 1,
            orientacao: Orientacao::Normal,
            dados,
        },
        perfil: Perfil {
            roi: ROI,
            y_ref: Y_REF,
            limiar_confianca: 0.5,
            idade_maxima_us: 200_000,
        },
        agora_us: 1_010_000,
        verdade: None,
    })
}

pub fn reorientar(amostra: &Amostra, destino: Orientacao) -> Result<Amostra, FixtureError> {
    let quadro = &amostra.quadro;
    if quadro.orientacao != Orientacao::Normal {
        return Err(FixtureError::Geometria);
    }
    if quadro.formato != Formato::Gray8 || quadro.canais != 1 {
        return Err(FixtureError::Geometria);
    }
    if quadro.largura == 0 || quadro.altura == 0 || quadro.stride < quadro.largura {
        return Err(FixtureError::Dimensoes);
    }
    validar_roi(
        amostra.perfil.roi,
        amostra.perfil.y_ref,
        quadro.largura,
        quadro.altura,
    )?;

    let largura = usize::try_from(quadro.largura).map_err(|_| FixtureError::Aritmetica)?;
    let altura = usize::try_from(quadro.altura).map_err(|_| FixtureError::Aritmetica)?;
    let stride = usize::try_from(quadro.stride).map_err(|_| FixtureError::Aritmetica)?;
    let tamanho = altura.checked_mul(stride).ok_or(FixtureError::Aritmetica)?;
    if quadro.dados.len() != tamanho {
        return Err(FixtureError::Dimensoes);
    }

    let mut dados = vec![PADDING; tamanho];
    for cy in 0..altura {
        for cx in 0..largura {
            let (bx, by) = match destino {
                Orientacao::Normal => (cx, cy),
                Orientacao::Rot180 => (largura - 1 - cx, altura - 1 - cy),
                Orientacao::FlipH => (largura - 1 - cx, cy),
                Orientacao::FlipV => (cx, altura - 1 - cy),
            };
            let origem = cy
                .checked_mul(stride)
                .and_then(|linha| linha.checked_add(cx))
                .ok_or(FixtureError::Aritmetica)?;
            let destino_offset = by
                .checked_mul(stride)
                .and_then(|linha| linha.checked_add(bx))
                .ok_or(FixtureError::Aritmetica)?;
            dados[destino_offset] = quadro.dados[origem];
        }
    }
    preencher_padding(&mut dados, largura, altura, stride)?;

    let mut resultado = amostra.clone();
    resultado.quadro.orientacao = destino;
    resultado.quadro.dados = dados;
    Ok(resultado)
}

fn centro_da_receita(caso: Caso, indice: u32, y: i64) -> Result<Option<i64>, FixtureError> {
    let delta = i64::from(indice % 5)
        .checked_sub(2)
        .ok_or(FixtureError::Aritmetica)?;
    let centro = match caso {
        Caso::C1 | Caso::C5A => 320,
        Caso::C2Esquerda => 280,
        Caso::C2Direita => 360,
        Caso::C3 => centro_c3(delta, y)?,
        Caso::C4 => 639_i64
            .checked_sub(centro_c3(delta, y)?)
            .ok_or(FixtureError::Aritmetica)?,
        Caso::InclinadaDireita => {
            let distancia = 400_i64.checked_sub(y).ok_or(FixtureError::Aritmetica)?;
            320_i64
                .checked_add(distancia.div_euclid(4))
                .ok_or(FixtureError::Aritmetica)?
        }
        Caso::InclinadaEsquerda => {
            let distancia = 400_i64.checked_sub(y).ok_or(FixtureError::Aritmetica)?;
            320_i64
                .checked_sub(distancia.div_euclid(4))
                .ok_or(FixtureError::Aritmetica)?
        }
        Caso::SemLinha => return Ok(None),
    };
    Ok(Some(centro))
}

fn centro_c3(delta: i64, y: i64) -> Result<i64, FixtureError> {
    let distancia = 400_i64.checked_sub(y).ok_or(FixtureError::Aritmetica)?;
    let quadrado = distancia
        .checked_mul(distancia)
        .ok_or(FixtureError::Aritmetica)?;
    280_i64
        .checked_add(delta)
        .and_then(|valor| valor.checked_sub(quadrado.div_euclid(1600)))
        .ok_or(FixtureError::Aritmetica)
}

fn pixel_de_linha(caso: Caso, x: i64, y: i64, centro: i64) -> bool {
    match caso {
        Caso::C5A => {
            ((280..480).contains(&y) && (x - 320).abs() <= 4)
                || ((320..=440).contains(&x) && (y - 280).abs() <= 4)
        }
        _ => (x - centro).abs() <= 4,
    }
}

fn verdade_da_receita(caso: Caso, indice: u32) -> Result<u32, FixtureError> {
    let delta = i64::from(indice % 5)
        .checked_sub(2)
        .ok_or(FixtureError::Aritmetica)?;
    let x = match caso {
        Caso::C1 | Caso::C5A | Caso::InclinadaDireita | Caso::InclinadaEsquerda => 320,
        Caso::C2Esquerda => 280,
        Caso::C2Direita => 360,
        Caso::C3 => 280_i64.checked_add(delta).ok_or(FixtureError::Aritmetica)?,
        Caso::C4 => 359_i64.checked_sub(delta).ok_or(FixtureError::Aritmetica)?,
        Caso::SemLinha => return Err(FixtureError::Geometria),
    };
    u32::try_from(x).map_err(|_| FixtureError::Aritmetica)
}

fn validar_roi(roi: Roi, y_ref: u32, largura: u32, altura: u32) -> Result<(), FixtureError> {
    if roi.largura == 0 || roi.altura == 0 {
        return Err(FixtureError::Roi);
    }
    let x_fim = roi
        .x0
        .checked_add(roi.largura)
        .ok_or(FixtureError::Aritmetica)?;
    let y_fim = roi
        .y0
        .checked_add(roi.altura)
        .ok_or(FixtureError::Aritmetica)?;
    if x_fim > largura || y_fim > altura || y_ref < roi.y0 || y_ref >= y_fim {
        return Err(FixtureError::Roi);
    }
    Ok(())
}

fn preencher_padding(
    dados: &mut [u8],
    largura: usize,
    altura: usize,
    stride: usize,
) -> Result<(), FixtureError> {
    if stride < largura {
        return Err(FixtureError::Dimensoes);
    }
    for y in 0..altura {
        let inicio = y
            .checked_mul(stride)
            .and_then(|linha| linha.checked_add(largura))
            .ok_or(FixtureError::Aritmetica)?;
        let fim = y
            .checked_add(1)
            .and_then(|linha| linha.checked_mul(stride))
            .ok_or(FixtureError::Aritmetica)?;
        let padding = dados.get_mut(inicio..fim).ok_or(FixtureError::Dimensoes)?;
        padding.fill(PADDING);
    }
    Ok(())
}
