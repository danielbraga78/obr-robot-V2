#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EpocaFonte(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope {
    pub epoca_fonte: EpocaFonte,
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
pub struct QuadroEntrada<'a> {
    pub envelope: Envelope,
    pub formato: Formato,
    pub largura: u32,
    pub altura: u32,
    pub stride: u32,
    pub canais: u8,
    pub orientacao: Orientacao,
    pub dados: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPreparacao {
    FormatoNaoSuportado,
    CanaisInvalidos,
    DimensoesInvalidas,
    StrideInvalido,
    ComprimentoInvalido { esperado: usize, recebido: usize },
    AritmeticaInvalida,
    RoiAusente,
    RoiInvalida,
    ReferenciaAusente,
    ReferenciaInvalida,
    CoordenadaForaDoDominio,
    NaoFinito,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuadroValidado<'a> {
    envelope: Envelope,
    largura: u32,
    altura: u32,
    stride: u32,
    orientacao: Orientacao,
    dados: &'a [u8],
}

fn indice_checked(y: usize, stride: usize, x: usize) -> Result<usize, ErroPreparacao> {
    y.checked_mul(stride)
        .and_then(|linha| linha.checked_add(x))
        .ok_or(ErroPreparacao::AritmeticaInvalida)
}

impl<'a> QuadroValidado<'a> {
    pub fn validar(entrada: QuadroEntrada<'a>) -> Result<Self, ErroPreparacao> {
        if entrada.formato != Formato::Gray8 {
            return Err(ErroPreparacao::FormatoNaoSuportado);
        }
        if entrada.canais != 1 {
            return Err(ErroPreparacao::CanaisInvalidos);
        }
        if entrada.largura == 0 || entrada.altura == 0 {
            return Err(ErroPreparacao::DimensoesInvalidas);
        }
        if entrada.stride < entrada.largura {
            return Err(ErroPreparacao::StrideInvalido);
        }

        let _largura =
            usize::try_from(entrada.largura).map_err(|_| ErroPreparacao::AritmeticaInvalida)?;
        let altura =
            usize::try_from(entrada.altura).map_err(|_| ErroPreparacao::AritmeticaInvalida)?;
        let stride =
            usize::try_from(entrada.stride).map_err(|_| ErroPreparacao::AritmeticaInvalida)?;
        let esperado = altura
            .checked_mul(stride)
            .ok_or(ErroPreparacao::AritmeticaInvalida)?;

        if entrada.dados.len() != esperado {
            return Err(ErroPreparacao::ComprimentoInvalido {
                esperado,
                recebido: entrada.dados.len(),
            });
        }

        Ok(Self {
            envelope: entrada.envelope,
            largura: entrada.largura,
            altura: entrada.altura,
            stride: entrada.stride,
            orientacao: entrada.orientacao,
            dados: entrada.dados,
        })
    }

    pub fn envelope(&self) -> Envelope {
        self.envelope
    }

    pub fn largura(&self) -> u32 {
        self.largura
    }

    pub fn altura(&self) -> u32 {
        self.altura
    }

    pub fn orientacao(&self) -> Orientacao {
        self.orientacao
    }

    pub fn pixel_buffer(&self, x: u32, y: u32) -> Result<u8, ErroPreparacao> {
        if x >= self.largura || y >= self.altura {
            return Err(ErroPreparacao::CoordenadaForaDoDominio);
        }

        let y = usize::try_from(y).map_err(|_| ErroPreparacao::AritmeticaInvalida)?;
        let stride =
            usize::try_from(self.stride).map_err(|_| ErroPreparacao::AritmeticaInvalida)?;
        let x = usize::try_from(x).map_err(|_| ErroPreparacao::AritmeticaInvalida)?;
        let indice = indice_checked(y, stride, x)?;

        self.dados
            .get(indice)
            .copied()
            .ok_or(ErroPreparacao::AritmeticaInvalida)
    }
}

#[cfg(test)]
mod tests {
    use super::{ErroPreparacao, indice_checked};

    #[test]
    fn indice_sem_wrap() {
        assert_eq!(
            indice_checked(usize::MAX, 2, 0),
            Err(ErroPreparacao::AritmeticaInvalida)
        );
        assert_eq!(
            indice_checked(1, usize::MAX, 1),
            Err(ErroPreparacao::AritmeticaInvalida)
        );
        assert_eq!(indice_checked(1, 6, 3), Ok(9));
    }
}
