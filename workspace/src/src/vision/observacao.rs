use super::preparacao::{PontoReal, Roi};
use super::quadro::{Envelope, ErroPreparacao};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DominioGeometria {
    pub largura: u32,
    pub altura: u32,
    pub roi: Roi,
    pub y_ref: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinhaValida {
    pub x_centroide: f64,
    pub y_ref: u32,
    pub erro_lateral: i64,
    pub confianca: f64,
    pub angulo_graus: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoInvalida {
    Preparacao(ErroPreparacao),
    Configuracao,
    Aritmetica,
    NaoFinito,
    GeometriaForaDoDominio,
    PayloadMalformado,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Payload {
    Valida(LinhaValida),
    Ausente,
    Ambigua,
    Invalida { motivo: MotivoInvalida },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observacao {
    pub envelope: Envelope,
    pub payload: Payload,
}

fn validar_dominio(dominio: DominioGeometria) -> Result<(u32, u32), MotivoInvalida> {
    if dominio.largura == 0
        || dominio.altura == 0
        || dominio.roi.largura == 0
        || dominio.roi.altura == 0
    {
        return Err(MotivoInvalida::Configuracao);
    }

    let x_fim = dominio
        .roi
        .x0
        .checked_add(dominio.roi.largura)
        .ok_or(MotivoInvalida::Aritmetica)?;
    let y_fim = dominio
        .roi
        .y0
        .checked_add(dominio.roi.altura)
        .ok_or(MotivoInvalida::Aritmetica)?;
    if x_fim > dominio.largura || y_fim > dominio.altura {
        return Err(MotivoInvalida::Configuracao);
    }
    if dominio.y_ref < dominio.roi.y0 || dominio.y_ref >= y_fim {
        return Err(MotivoInvalida::Configuracao);
    }
    Ok((x_fim, y_fim))
}

pub fn validar_linha(
    linha: &LinhaValida,
    dominio: DominioGeometria,
    limiar: f64,
) -> Result<(), MotivoInvalida> {
    let (x_fim, _) = validar_dominio(dominio)?;
    if !limiar.is_finite() || !(0.0..=1.0).contains(&limiar) {
        return Err(MotivoInvalida::Configuracao);
    }

    if !linha.x_centroide.is_finite()
        || !linha.confianca.is_finite()
        || linha.angulo_graus.is_some_and(|angulo| !angulo.is_finite())
    {
        return Err(MotivoInvalida::NaoFinito);
    }

    if linha.y_ref != dominio.y_ref
        || linha.x_centroide < f64::from(dominio.roi.x0)
        || linha.x_centroide > f64::from(x_fim - 1)
    {
        return Err(MotivoInvalida::GeometriaForaDoDominio);
    }

    if !(0.0..=1.0).contains(&linha.confianca)
        || linha.confianca < limiar
        || linha
            .angulo_graus
            .is_some_and(|angulo| !(angulo > -90.0 && angulo < 90.0))
    {
        return Err(MotivoInvalida::PayloadMalformado);
    }

    let (_, erro) = quantizar_erro(linha.x_centroide, dominio.largura)?;
    if linha.erro_lateral != erro {
        return Err(MotivoInvalida::PayloadMalformado);
    }
    Ok(())
}

pub fn quantizar_erro(x: f64, largura: u32) -> Result<(u32, i64), MotivoInvalida> {
    if largura == 0 {
        return Err(MotivoInvalida::Configuracao);
    }
    if !x.is_finite() {
        return Err(MotivoInvalida::NaoFinito);
    }

    let maximo = f64::from(largura - 1);
    if x < 0.0 || x > maximo {
        return Err(MotivoInvalida::GeometriaForaDoDominio);
    }

    let quantizado = (x + 0.5).floor();
    if !quantizado.is_finite() || quantizado < 0.0 || quantizado > maximo {
        return Err(MotivoInvalida::Aritmetica);
    }
    let coluna = quantizado as u32;
    let erro = i64::from(coluna)
        .checked_sub(i64::from(largura / 2))
        .ok_or(MotivoInvalida::Aritmetica)?;
    Ok((coluna, erro))
}

pub fn angulo(
    distante: PontoReal,
    proximo: PontoReal,
    largura: u32,
    altura: u32,
) -> Result<Option<f64>, MotivoInvalida> {
    if largura == 0 || altura == 0 {
        return Err(MotivoInvalida::Configuracao);
    }
    if !distante.x.is_finite()
        || !distante.y.is_finite()
        || !proximo.x.is_finite()
        || !proximo.y.is_finite()
    {
        return Err(MotivoInvalida::NaoFinito);
    }

    let x_maximo = f64::from(largura - 1);
    let y_maximo = f64::from(altura - 1);
    if [distante, proximo]
        .iter()
        .any(|ponto| ponto.x < 0.0 || ponto.x > x_maximo || ponto.y < 0.0 || ponto.y > y_maximo)
    {
        return Err(MotivoInvalida::GeometriaForaDoDominio);
    }

    if distante.y >= proximo.y {
        return Ok(None);
    }

    let dx = distante.x - proximo.x;
    let dy = proximo.y - distante.y;
    let graus = dx.atan2(dy) * (180.0 / std::f64::consts::PI);
    if !graus.is_finite() {
        return Err(MotivoInvalida::NaoFinito);
    }
    if !(graus > -90.0 && graus < 90.0) {
        return Err(MotivoInvalida::GeometriaForaDoDominio);
    }
    Ok(Some(graus))
}
