use super::observacao::{
    DominioGeometria, LinhaValida, MotivoInvalida, Payload, angulo, quantizar_erro, validar_linha,
};
use super::preparacao::PontoReal;
use super::segmentacao::Mascara;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfigGeometria {
    pub largura_min: u32,
    pub largura_max: u32,
    pub y_inicio: u32,
    pub y_fim: u32,
    pub suporte_min: u32,
    pub deslocamento_max: u32,
    pub limiar_confianca: f64,
}

#[derive(Debug, Clone, Copy)]
struct Intervalo {
    y: u32,
    centro: f64,
    pais: u32,
    filhos: u32,
    proximo: Option<usize>,
}

struct Extracao {
    intervalos: Vec<Intervalo>,
    linhas: Vec<Vec<usize>>,
    evidencia_candidata: bool,
}

fn tamanho_mascara(dominio: DominioGeometria) -> Result<usize, MotivoInvalida> {
    usize::try_from(dominio.roi.largura)
        .map_err(|_| MotivoInvalida::Aritmetica)?
        .checked_mul(usize::try_from(dominio.roi.altura).map_err(|_| MotivoInvalida::Aritmetica)?)
        .ok_or(MotivoInvalida::Aritmetica)
}

fn validar_dominio(dominio: DominioGeometria) -> Result<(), MotivoInvalida> {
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
    Ok(())
}

fn validar_configuracao(
    dominio: DominioGeometria,
    config: &ConfigGeometria,
) -> Result<(), MotivoInvalida> {
    validar_dominio(dominio)?;
    let y_roi_fim = dominio
        .roi
        .y0
        .checked_add(dominio.roi.altura)
        .ok_or(MotivoInvalida::Aritmetica)?;
    if config.largura_min == 0
        || config.largura_min > config.largura_max
        || config.y_inicio >= config.y_fim
        || config.y_inicio < dominio.roi.y0
        || config.y_fim > y_roi_fim
        || dominio.y_ref < config.y_inicio
        || dominio.y_ref >= config.y_fim
        || config.suporte_min == 0
        || !config.limiar_confianca.is_finite()
        || !(0.0..=1.0).contains(&config.limiar_confianca)
    {
        return Err(MotivoInvalida::Configuracao);
    }
    Ok(())
}

fn extrair_intervalos(
    mascara: &Mascara,
    config: &ConfigGeometria,
) -> Result<Extracao, MotivoInvalida> {
    let dominio = mascara.dominio;
    let largura_roi =
        usize::try_from(dominio.roi.largura).map_err(|_| MotivoInvalida::Aritmetica)?;
    let mut intervalos = Vec::new();
    let mut linhas = Vec::new();
    let mut evidencia_candidata = false;

    for y in config.y_inicio..config.y_fim {
        let y_local = usize::try_from(
            y.checked_sub(dominio.roi.y0)
                .ok_or(MotivoInvalida::Aritmetica)?,
        )
        .map_err(|_| MotivoInvalida::Aritmetica)?;
        let inicio_linha = y_local
            .checked_mul(largura_roi)
            .ok_or(MotivoInvalida::Aritmetica)?;
        let fim_linha = inicio_linha
            .checked_add(largura_roi)
            .ok_or(MotivoInvalida::Aritmetica)?;
        let linha = mascara
            .pixels
            .get(inicio_linha..fim_linha)
            .ok_or(MotivoInvalida::Aritmetica)?;
        let mut indices_linha = Vec::new();
        let mut x_local = 0_usize;

        while x_local < largura_roi {
            if !linha[x_local] {
                x_local += 1;
                continue;
            }
            evidencia_candidata = true;
            let inicio = x_local;
            while x_local < largura_roi && linha[x_local] {
                x_local += 1;
            }
            let largura =
                u32::try_from(x_local - inicio).map_err(|_| MotivoInvalida::Aritmetica)?;
            if !(config.largura_min..=config.largura_max).contains(&largura) {
                continue;
            }
            let x_inicio = dominio
                .roi
                .x0
                .checked_add(u32::try_from(inicio).map_err(|_| MotivoInvalida::Aritmetica)?)
                .ok_or(MotivoInvalida::Aritmetica)?;
            let centro = f64::from(x_inicio) + (f64::from(largura) - 1.0) / 2.0;
            let indice = intervalos.len();
            intervalos.push(Intervalo {
                y,
                centro,
                pais: 0,
                filhos: 0,
                proximo: None,
            });
            indices_linha.push(indice);
        }
        linhas.push(indices_linha);
    }
    Ok(Extracao {
        intervalos,
        linhas,
        evidencia_candidata,
    })
}

fn associar_intervalos(
    intervalos: &mut [Intervalo],
    linhas: &[Vec<usize>],
    deslocamento_max: u32,
) -> Result<bool, MotivoInvalida> {
    let mut ambigua = false;
    for par_linhas in linhas.windows(2) {
        let anteriores = &par_linhas[0];
        let atuais = &par_linhas[1];
        if anteriores.is_empty() || atuais.is_empty() {
            continue;
        }
        for &indice_anterior in anteriores {
            let mut sucessores = Vec::new();
            for &indice_atual in atuais {
                let anterior = intervalos
                    .get(indice_anterior)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                let atual = intervalos
                    .get(indice_atual)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                if (anterior.centro - atual.centro).abs() <= f64::from(deslocamento_max) {
                    sucessores.push(indice_atual);
                }
            }
            if sucessores.len() > 1 {
                ambigua = true;
            }
            for indice_atual in sucessores {
                let anterior = intervalos
                    .get_mut(indice_anterior)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                anterior.filhos = anterior
                    .filhos
                    .checked_add(1)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                if anterior.filhos == 1 {
                    anterior.proximo = Some(indice_atual);
                }
                let atual = intervalos
                    .get_mut(indice_atual)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                atual.pais = atual
                    .pais
                    .checked_add(1)
                    .ok_or(MotivoInvalida::Aritmetica)?;
                if atual.pais > 1 {
                    ambigua = true;
                }
            }
        }
    }
    Ok(ambigua)
}

fn trilhas(intervalos: &[Intervalo]) -> Result<Vec<Vec<usize>>, MotivoInvalida> {
    let mut resultado = Vec::new();
    let mut visitado = vec![false; intervalos.len()];
    for (indice, intervalo) in intervalos.iter().enumerate() {
        if intervalo.pais != 0 || visitado[indice] {
            continue;
        }
        let mut trilha = Vec::new();
        let mut atual = Some(indice);
        while let Some(indice_atual) = atual {
            let marcado = visitado
                .get_mut(indice_atual)
                .ok_or(MotivoInvalida::Aritmetica)?;
            if *marcado {
                return Err(MotivoInvalida::Aritmetica);
            }
            *marcado = true;
            trilha.push(indice_atual);
            atual = intervalos
                .get(indice_atual)
                .ok_or(MotivoInvalida::Aritmetica)?
                .proximo;
        }
        resultado.push(trilha);
    }
    if visitado.iter().any(|marcado| !marcado) {
        return Err(MotivoInvalida::Aritmetica);
    }
    Ok(resultado)
}

fn payload_linha(
    dominio: DominioGeometria,
    config: &ConfigGeometria,
    intervalos: &[Intervalo],
    trilha: &[usize],
) -> Result<Payload, MotivoInvalida> {
    let no_referencia = trilha
        .iter()
        .filter_map(|indice| intervalos.get(*indice))
        .find(|intervalo| intervalo.y == dominio.y_ref)
        .ok_or(MotivoInvalida::GeometriaForaDoDominio)?;
    let altura_faixa = config
        .y_fim
        .checked_sub(config.y_inicio)
        .ok_or(MotivoInvalida::Aritmetica)?;
    let suporte = u32::try_from(trilha.len()).map_err(|_| MotivoInvalida::Aritmetica)?;
    let confianca = f64::from(suporte) / f64::from(altura_faixa);
    if !confianca.is_finite() {
        return Err(MotivoInvalida::NaoFinito);
    }

    let x_centroide = no_referencia.centro;
    let (_, erro_lateral) = quantizar_erro(x_centroide, dominio.largura)?;
    let angulo_graus = if trilha.len() < 2 {
        None
    } else {
        let distante = intervalos
            .get(*trilha.first().ok_or(MotivoInvalida::Aritmetica)?)
            .ok_or(MotivoInvalida::Aritmetica)?;
        let proximo = intervalos
            .get(*trilha.last().ok_or(MotivoInvalida::Aritmetica)?)
            .ok_or(MotivoInvalida::Aritmetica)?;
        angulo(
            PontoReal {
                x: distante.centro,
                y: f64::from(distante.y),
            },
            PontoReal {
                x: proximo.centro,
                y: f64::from(proximo.y),
            },
            dominio.largura,
            dominio.altura,
        )?
    };
    let linha = LinhaValida {
        x_centroide,
        y_ref: dominio.y_ref,
        erro_lateral,
        confianca,
        angulo_graus,
    };
    validar_linha(&linha, dominio, config.limiar_confianca)?;
    Ok(Payload::Valida(linha))
}

pub fn estimar(mascara: &Mascara, config: &ConfigGeometria) -> Payload {
    let invalidar = |motivo| Payload::Invalida { motivo };
    if let Err(motivo) = validar_configuracao(mascara.dominio, config) {
        return invalidar(motivo);
    }
    let tamanho_esperado = match tamanho_mascara(mascara.dominio) {
        Ok(tamanho) => tamanho,
        Err(motivo) => return invalidar(motivo),
    };
    if mascara.pixels.len() != tamanho_esperado {
        return invalidar(MotivoInvalida::Configuracao);
    }

    let extracao = match extrair_intervalos(mascara, config) {
        Ok(resultado) => resultado,
        Err(motivo) => return invalidar(motivo),
    };
    let mut intervalos = extracao.intervalos;
    let associacao_ambigua =
        match associar_intervalos(&mut intervalos, &extracao.linhas, config.deslocamento_max) {
            Ok(ambigua) => ambigua,
            Err(motivo) => return invalidar(motivo),
        };
    if associacao_ambigua {
        return Payload::Ambigua;
    }

    let candidatas: Vec<Vec<usize>> = match trilhas(&intervalos) {
        Ok(trilhas) => trilhas
            .into_iter()
            .filter(|trilha| {
                u32::try_from(trilha.len()).is_ok_and(|suporte| suporte >= config.suporte_min)
            })
            .collect(),
        Err(motivo) => return invalidar(motivo),
    };
    if candidatas.len() > 1 {
        return Payload::Ambigua;
    }
    let Some(trilha) = candidatas.first() else {
        return if mascara.evidencia_residual || extracao.evidencia_candidata {
            Payload::Ambigua
        } else {
            Payload::Ausente
        };
    };
    if !trilha.iter().any(|indice| {
        intervalos
            .get(*indice)
            .is_some_and(|intervalo| intervalo.y == mascara.dominio.y_ref)
    }) {
        return Payload::Ambigua;
    }

    let faixa_altura = match config.y_fim.checked_sub(config.y_inicio) {
        Some(altura) => altura,
        None => return invalidar(MotivoInvalida::Aritmetica),
    };
    let suporte = match u32::try_from(trilha.len()) {
        Ok(suporte) => suporte,
        Err(_) => return invalidar(MotivoInvalida::Aritmetica),
    };
    let confianca = f64::from(suporte) / f64::from(faixa_altura);
    if confianca < config.limiar_confianca {
        return Payload::Ambigua;
    }

    match payload_linha(mascara.dominio, config, &intervalos, trilha) {
        Ok(Payload::Valida(_)) if mascara.evidencia_residual => Payload::Ambigua,
        Ok(payload) => payload,
        Err(motivo) => invalidar(motivo),
    }
}
