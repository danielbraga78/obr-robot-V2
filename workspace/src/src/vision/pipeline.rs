use super::geometria::ConfigGeometria;
use super::observacao::{MotivoInvalida, Observacao, Payload};
use super::preparacao::{ConfigPreparacao, preparar};
use super::quadro::QuadroEntrada;
use super::segmentacao::{ConfigSegmentacao, segmentar};

// Pipeline mínimo do contrato `observar` (plano desktop T5, §3).
//
// Composição: preparação → segmentação → geometria, montando `Observacao`
// com o envelope do quadro original em todo caminho de saída.
//
// Erros de preparação mapeiam para `Invalida(Preparacao(erro))`,
// preservando o motivo tipado. Erros de segmentação e payloads de
// geometria são transmitidos sem substituição por ausência ou ambiguidade.
// O veto residual (evidência residual) é aplicado por `geometria::estimar`.
// O envelope não é recriado nem normalizado: valores extremos são metadados.
pub fn observar<'a>(
    entrada: QuadroEntrada<'a>,
    preparacao: ConfigPreparacao,
    segmento: &ConfigSegmentacao,
    geometria: &ConfigGeometria,
) -> Observacao {
    // `QuadroEntrada` é `Copy`: copia o envelope antes de mover o quadro
    // para `preparar`, preservando o envelope mesmo quando a validação falha.
    let envelope = entrada.envelope;

    let imagem = match preparar(entrada, preparacao) {
        Ok(imagem) => imagem,
        Err(erro) => {
            return Observacao {
                envelope,
                payload: Payload::Invalida {
                    motivo: MotivoInvalida::Preparacao(erro),
                },
            };
        }
    };

    let mascara = match segmentar(&imagem, segmento) {
        Ok(mascara) => mascara,
        Err(motivo) => {
            return Observacao {
                envelope,
                payload: Payload::Invalida { motivo },
            };
        }
    };

    let payload = super::geometria::estimar(&mascara, geometria);

    Observacao { envelope, payload }
}
