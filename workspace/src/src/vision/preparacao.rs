use super::quadro::{Envelope, ErroPreparacao, Orientacao, QuadroEntrada, QuadroValidado};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roi {
    pub x0: u32,
    pub y0: u32,
    pub largura: u32,
    pub altura: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigPreparacao {
    pub roi: Option<Roi>,
    pub y_ref: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ponto {
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PontoReal {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoiValidada {
    roi: Roi,
    largura_quadro: u32,
    altura_quadro: u32,
    y_ref: u32,
    y_local_ref: u32,
    x_ref: u32,
}

impl RoiValidada {
    pub fn validar(
        config: ConfigPreparacao,
        largura: u32,
        altura: u32,
    ) -> Result<Self, ErroPreparacao> {
        if largura == 0 || altura == 0 {
            return Err(ErroPreparacao::DimensoesInvalidas);
        }

        let roi = config.roi.ok_or(ErroPreparacao::RoiAusente)?;
        if roi.largura == 0 || roi.altura == 0 {
            return Err(ErroPreparacao::RoiInvalida);
        }

        let x_fim = roi
            .x0
            .checked_add(roi.largura)
            .ok_or(ErroPreparacao::AritmeticaInvalida)?;
        let y_fim = roi
            .y0
            .checked_add(roi.altura)
            .ok_or(ErroPreparacao::AritmeticaInvalida)?;
        if x_fim > largura || y_fim > altura {
            return Err(ErroPreparacao::RoiInvalida);
        }

        let y_ref = config.y_ref.ok_or(ErroPreparacao::ReferenciaAusente)?;
        if y_ref < roi.y0 || y_ref >= y_fim {
            return Err(ErroPreparacao::ReferenciaInvalida);
        }
        let y_local_ref = y_ref
            .checked_sub(roi.y0)
            .ok_or(ErroPreparacao::AritmeticaInvalida)?;

        Ok(Self {
            roi,
            largura_quadro: largura,
            altura_quadro: altura,
            y_ref,
            y_local_ref,
            x_ref: largura / 2,
        })
    }

    pub fn roi(&self) -> Roi {
        self.roi
    }

    pub fn y_ref(&self) -> u32 {
        self.y_ref
    }

    pub fn y_local_ref(&self) -> u32 {
        self.y_local_ref
    }

    pub fn x_ref(&self) -> u32 {
        self.x_ref
    }

    pub fn local_para_canonico(&self, p: Ponto) -> Result<Ponto, ErroPreparacao> {
        if p.x >= self.roi.largura || p.y >= self.roi.altura {
            return Err(ErroPreparacao::CoordenadaForaDoDominio);
        }

        let canonico = Ponto {
            x: self
                .roi
                .x0
                .checked_add(p.x)
                .ok_or(ErroPreparacao::AritmeticaInvalida)?,
            y: self
                .roi
                .y0
                .checked_add(p.y)
                .ok_or(ErroPreparacao::AritmeticaInvalida)?,
        };
        if canonico.x >= self.largura_quadro || canonico.y >= self.altura_quadro {
            return Err(ErroPreparacao::CoordenadaForaDoDominio);
        }
        Ok(canonico)
    }

    pub fn local_real_para_canonico(&self, p: PontoReal) -> Result<PontoReal, ErroPreparacao> {
        if !p.x.is_finite() || !p.y.is_finite() {
            return Err(ErroPreparacao::NaoFinito);
        }

        let x_max_local = f64::from(self.roi.largura - 1);
        let y_max_local = f64::from(self.roi.altura - 1);
        if p.x < 0.0 || p.x > x_max_local || p.y < 0.0 || p.y > y_max_local {
            return Err(ErroPreparacao::CoordenadaForaDoDominio);
        }

        let x = f64::from(self.roi.x0) + p.x;
        let y = f64::from(self.roi.y0) + p.y;
        if !x.is_finite() || !y.is_finite() {
            return Err(ErroPreparacao::AritmeticaInvalida);
        }

        let x_max_quadro = f64::from(self.largura_quadro - 1);
        let y_max_quadro = f64::from(self.altura_quadro - 1);
        if x < 0.0 || x > x_max_quadro || y < 0.0 || y > y_max_quadro {
            return Err(ErroPreparacao::CoordenadaForaDoDominio);
        }

        Ok(PontoReal { x, y })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImagemPreparada<'a> {
    quadro: QuadroValidado<'a>,
    roi: RoiValidada,
}

impl<'a> ImagemPreparada<'a> {
    pub fn envelope(&self) -> Envelope {
        self.quadro.envelope()
    }

    pub fn largura_quadro(&self) -> u32 {
        self.quadro.largura()
    }

    pub fn altura_quadro(&self) -> u32 {
        self.quadro.altura()
    }

    pub fn roi_validada(&self) -> &RoiValidada {
        &self.roi
    }

    pub fn pixel_local(&self, p: Ponto) -> Result<u8, ErroPreparacao> {
        let canonico = self.roi.local_para_canonico(p)?;
        let orientacao = self.quadro.orientacao();
        let x = match orientacao {
            Orientacao::Normal | Orientacao::FlipV => canonico.x,
            Orientacao::Rot180 | Orientacao::FlipH => self
                .quadro
                .largura()
                .checked_sub(1)
                .and_then(|maximo| maximo.checked_sub(canonico.x))
                .ok_or(ErroPreparacao::AritmeticaInvalida)?,
        };
        let y = match orientacao {
            Orientacao::Normal | Orientacao::FlipH => canonico.y,
            Orientacao::Rot180 | Orientacao::FlipV => self
                .quadro
                .altura()
                .checked_sub(1)
                .and_then(|maximo| maximo.checked_sub(canonico.y))
                .ok_or(ErroPreparacao::AritmeticaInvalida)?,
        };

        self.quadro.pixel_buffer(x, y)
    }
}

pub fn preparar<'a>(
    entrada: QuadroEntrada<'a>,
    config: ConfigPreparacao,
) -> Result<ImagemPreparada<'a>, ErroPreparacao> {
    let quadro = QuadroValidado::validar(entrada)?;
    let roi = RoiValidada::validar(config, quadro.largura(), quadro.altura())?;

    Ok(ImagemPreparada { quadro, roi })
}
