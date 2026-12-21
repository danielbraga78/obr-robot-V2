use super::observacao::{DominioGeometria, MotivoInvalida};
use super::preparacao::{ImagemPreparada, Ponto};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModoSegmentacao {
    Global {
        limiar: u8,
    },
    Local {
        raio: u32,
        vizinhanca: u32,
        contraste_min: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfigSegmentacao {
    pub modo: ModoSegmentacao,
    pub fundo_min_ausencia: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mascara {
    pub dominio: DominioGeometria,
    pub pixels: Vec<bool>,
    pub evidencia_residual: bool,
}

fn tamanho_mascara(largura: u32, altura: u32) -> Result<usize, MotivoInvalida> {
    usize::try_from(largura)
        .map_err(|_| MotivoInvalida::Aritmetica)?
        .checked_mul(usize::try_from(altura).map_err(|_| MotivoInvalida::Aritmetica)?)
        .ok_or(MotivoInvalida::Aritmetica)
}

fn ler_pixels(
    imagem: &ImagemPreparada<'_>,
    largura: u32,
    altura: u32,
) -> Result<Vec<u8>, MotivoInvalida> {
    let tamanho = tamanho_mascara(largura, altura)?;
    let mut pixels = Vec::with_capacity(tamanho);
    for y in 0..altura {
        for x in 0..largura {
            pixels.push(
                imagem
                    .pixel_local(Ponto { x, y })
                    .map_err(MotivoInvalida::Preparacao)?,
            );
        }
    }
    Ok(pixels)
}

fn referencia_local(
    pixels: &[u8],
    largura: usize,
    x: usize,
    y: usize,
    raio: usize,
) -> Result<u8, MotivoInvalida> {
    let inicio_x = x.saturating_sub(raio);
    let max_x = largura.checked_sub(1).ok_or(MotivoInvalida::Aritmetica)?;
    let fim_x = x
        .checked_add(raio.min(max_x - x))
        .ok_or(MotivoInvalida::Aritmetica)?;
    let inicio_linha = y.checked_mul(largura).ok_or(MotivoInvalida::Aritmetica)?;
    let mut janela = Vec::with_capacity(
        fim_x
            .checked_sub(inicio_x)
            .and_then(|comprimento| comprimento.checked_add(1))
            .ok_or(MotivoInvalida::Aritmetica)?,
    );
    for coluna in inicio_x..=fim_x {
        let indice = inicio_linha
            .checked_add(coluna)
            .ok_or(MotivoInvalida::Aritmetica)?;
        janela.push(*pixels.get(indice).ok_or(MotivoInvalida::Aritmetica)?);
    }
    janela.sort_unstable();
    let n_menos_um = janela
        .len()
        .checked_sub(1)
        .ok_or(MotivoInvalida::Aritmetica)?;
    let indice_percentil = n_menos_um
        .checked_mul(3)
        .ok_or(MotivoInvalida::Aritmetica)?
        / 4;
    janela
        .get(indice_percentil)
        .copied()
        .ok_or(MotivoInvalida::Aritmetica)
}

fn media(pixels: &[u8], inicio: usize, fim: usize) -> Result<f64, MotivoInvalida> {
    let faixa = pixels.get(inicio..fim).ok_or(MotivoInvalida::Aritmetica)?;
    let soma = faixa.iter().try_fold(0_u64, |acumulado, pixel| {
        acumulado
            .checked_add(u64::from(*pixel))
            .ok_or(MotivoInvalida::Aritmetica)
    })?;
    let quantidade = u32::try_from(faixa.len()).map_err(|_| MotivoInvalida::Aritmetica)?;
    if quantidade == 0 {
        return Err(MotivoInvalida::Aritmetica);
    }
    Ok(soma as f64 / f64::from(quantidade))
}

fn validar_local(
    pixels: &[u8],
    candidatos: &[bool],
    largura: usize,
    altura: usize,
    vizinhanca: usize,
    contraste_min: f64,
    mascara: &mut [bool],
) -> Result<bool, MotivoInvalida> {
    let mut candidato_rejeitado = false;
    for y in 0..altura {
        let inicio_linha = y.checked_mul(largura).ok_or(MotivoInvalida::Aritmetica)?;
        let fim_linha = inicio_linha
            .checked_add(largura)
            .ok_or(MotivoInvalida::Aritmetica)?;
        let linha_candidatos = candidatos
            .get(inicio_linha..fim_linha)
            .ok_or(MotivoInvalida::Aritmetica)?;
        let mut x = 0;
        while x < largura {
            if !linha_candidatos[x] {
                x += 1;
                continue;
            }
            let inicio = x;
            while x < largura && linha_candidatos[x] {
                x += 1;
            }
            let fim = x;
            let tem_flancos = inicio >= vizinhanca
                && fim
                    .checked_add(vizinhanca)
                    .is_some_and(|fim_flanco| fim_flanco <= largura);
            let aprovado = if tem_flancos {
                let inicio_esquerdo = inicio
                    .checked_sub(vizinhanca)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let fim_direito = fim
                    .checked_add(vizinhanca)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let inicio_intervalo = inicio_linha
                    .checked_add(inicio)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let fim_intervalo = inicio_linha
                    .checked_add(fim)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let inicio_flanco_esquerdo = inicio_linha
                    .checked_add(inicio_esquerdo)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let fim_flanco_direito = inicio_linha
                    .checked_add(fim_direito)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let media_intervalo = media(pixels, inicio_intervalo, fim_intervalo)?;
                let media_esquerda = media(pixels, inicio_flanco_esquerdo, inicio_intervalo)?;
                let media_direita = media(pixels, fim_intervalo, fim_flanco_direito)?;
                media_esquerda - media_intervalo >= contraste_min
                    && media_direita - media_intervalo >= contraste_min
            } else {
                false
            };
            if aprovado {
                let inicio_global = inicio_linha
                    .checked_add(inicio)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let fim_global = inicio_linha
                    .checked_add(fim)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                mascara
                    .get_mut(inicio_global..fim_global)
                    .ok_or(MotivoInvalida::Aritmetica)?
                    .fill(true);
            } else {
                candidato_rejeitado = true;
            }
        }
    }
    Ok(candidato_rejeitado)
}

pub fn segmentar(
    imagem: &ImagemPreparada<'_>,
    config: &ConfigSegmentacao,
) -> Result<Mascara, MotivoInvalida> {
    let roi_validada = imagem.roi_validada();
    let roi = roi_validada.roi();
    let tamanho = tamanho_mascara(roi.largura, roi.altura)?;
    if let ModoSegmentacao::Local {
        raio,
        vizinhanca,
        contraste_min,
    } = config.modo
        && (raio == 0
            || vizinhanca == 0
            || !contraste_min.is_finite()
            || contraste_min <= 0.0
            || contraste_min > 255.0)
    {
        return Err(MotivoInvalida::Configuracao);
    }

    let largura = usize::try_from(roi.largura).map_err(|_| MotivoInvalida::Aritmetica)?;
    let altura = usize::try_from(roi.altura).map_err(|_| MotivoInvalida::Aritmetica)?;
    let pixels = ler_pixels(imagem, roi.largura, roi.altura)?;
    if pixels.len() != tamanho {
        return Err(MotivoInvalida::Aritmetica);
    }

    let mut mascara = vec![false; tamanho];
    let mut evidencia_residual = pixels
        .iter()
        .any(|pixel| *pixel < config.fundo_min_ausencia);
    match config.modo {
        ModoSegmentacao::Global { limiar } => {
            for (destino, pixel) in mascara.iter_mut().zip(pixels.iter()) {
                *destino = *pixel <= limiar;
            }
        }
        ModoSegmentacao::Local {
            raio,
            vizinhanca,
            contraste_min,
        } => {
            let raio = usize::try_from(raio).map_err(|_| MotivoInvalida::Aritmetica)?;
            let vizinhanca = usize::try_from(vizinhanca).map_err(|_| MotivoInvalida::Aritmetica)?;
            let mut candidatos = vec![false; tamanho];
            for y in 0..altura {
                for x in 0..largura {
                    let indice = y
                        .checked_mul(largura)
                        .and_then(|linha| linha.checked_add(x))
                        .ok_or(MotivoInvalida::Aritmetica)?;
                    let referencia = referencia_local(&pixels, largura, x, y, raio)?;
                    let pixel = *pixels.get(indice).ok_or(MotivoInvalida::Aritmetica)?;
                    if f64::from(referencia) - f64::from(pixel) >= contraste_min {
                        *candidatos
                            .get_mut(indice)
                            .ok_or(MotivoInvalida::Aritmetica)? = true;
                    }
                }
            }
            evidencia_residual |= validar_local(
                &pixels,
                &candidatos,
                largura,
                altura,
                vizinhanca,
                contraste_min,
                &mut mascara,
            )?;
        }
    }

    Ok(Mascara {
        dominio: DominioGeometria {
            largura: imagem.largura_quadro(),
            altura: imagem.altura_quadro(),
            roi,
            y_ref: roi_validada.y_ref(),
        },
        pixels: mascara,
        evidencia_residual,
    })
}
