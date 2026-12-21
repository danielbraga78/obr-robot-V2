// Avaliadores de métricas do plano T9 (visão: 20 quadros; tempo de ciclo: 200 amostras).
// Contratos: FASE-1B-CONTRATO-VISAO-CONTROLE.md e FASE-1D-CASOS-E-METRICAS.md.
//
// Importação direta pelo teste via #[path]; não depende de tests/support/mod.rs.

use obr_robot::vision::observacao::{
    DominioGeometria, Observacao, Payload, quantizar_erro, validar_linha,
};
use std::time::Duration;

/// Resultado de um ensaio de métrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusEnsaio {
    Aprovado,
    Reprovado,
    Invalido,
}

/// Avalia a métrica de visão sobre uma janela fixa de 20 quadros.
///
/// Regras (contrato 1D, seção Visão):
/// - Denominador fixo igual a 20: nenhuma redução por ausência ou resultado ruim.
/// - Cada um dos 20 quadros deve trazer `Payload::Valida` com geometria conforme 1B.
/// - Pelo menos 19/20 com `|e_vis| <= 15 px` e pico de `|e_vis| <= 30 px`.
/// - `e_vis = coluna_quantizada - x_verdade` (erro de estimação, não erro lateral do robô).
/// - Estrutura ou verdade da fixture erradas => ensaio invalido (nao aprovado).
pub fn avaliar_visao(
    resultados: &[Option<Observacao>],
    verdades: &[u32],
    dominio: DominioGeometria,
    limiar: f64,
) -> StatusEnsaio {
    // 1. Estrutura: exatamente 20 resultados e 20 verdades.
    if resultados.len() != 20 || verdades.len() != 20 {
        return StatusEnsaio::Invalido;
    }

    // 2. Validaçao do domínio (sem overflow, sem wrap).
    if dominio.largura == 0
        || dominio.altura == 0
        || dominio.roi.largura == 0
        || dominio.roi.altura == 0
    {
        return StatusEnsaio::Invalido;
    }
    let x_fim = match dominio.roi.x0.checked_add(dominio.roi.largura) {
        Some(v) => v,
        None => return StatusEnsaio::Invalido,
    };
    let y_fim = match dominio.roi.y0.checked_add(dominio.roi.altura) {
        Some(v) => v,
        None => return StatusEnsaio::Invalido,
    };
    if x_fim > dominio.largura || y_fim > dominio.altura {
        return StatusEnsaio::Invalido;
    }
    if dominio.y_ref < dominio.roi.y0 || dominio.y_ref >= y_fim {
        return StatusEnsaio::Invalido;
    }

    // 3. Limiar de confiança válido.
    if !limiar.is_finite() || !(0.0..=1.0).contains(&limiar) {
        return StatusEnsaio::Invalido;
    }

    // 4. Verdades devem estar dentro do domínio da ROI (bordas inclusivas).
    for &v in verdades {
        if v < dominio.roi.x0 || v >= x_fim {
            return StatusEnsaio::Invalido;
        }
    }

    // 5. Cada observação deve ser Valida e bem-formada; calcula erro de estimação.
    let mut n_ok: usize = 0;
    let mut pico: i64 = 0;
    for (i, resultado) in resultados.iter().enumerate() {
        let Some(obs) = resultado else {
            return StatusEnsaio::Reprovado;
        };
        let Payload::Valida(linha) = obs.payload else {
            return StatusEnsaio::Reprovado;
        };
        if validar_linha(&linha, dominio, limiar).is_err() {
            return StatusEnsaio::Reprovado;
        }
        // Contrato 1B: o domínio do ângulo é estritamente aberto (-90, 90).
        // None é aceito (opcional, contrato preservado); NaN/infinito já são
        // rejeitados por validar_linha; as fronteiras -90 e 90 são rejeitadas
        // explicitamente aqui, sem tolerância indevida.
        if let Some(angulo) = linha.angulo_graus
            && !(-90.0 < angulo && angulo < 90.0)
        {
            return StatusEnsaio::Reprovado;
        }
        let (coluna, _) = match quantizar_erro(linha.x_centroide, dominio.largura) {
            Ok(v) => v,
            Err(_) => return StatusEnsaio::Reprovado,
        };
        let erro = i64::from(coluna) - i64::from(verdades[i]);
        let abs = erro.abs();
        if abs <= 15 {
            n_ok += 1;
        }
        if abs > pico {
            pico = abs;
        }
    }

    // 6. Critério de aprovação: pelo menos 19/20 dentro da tolerância e pico respeitado.
    if n_ok < 19 || pico > 30 {
        StatusEnsaio::Reprovado
    } else {
        StatusEnsaio::Aprovado
    }
}

/// Avalia a métrica de tempo de ciclo sobre 200 amostras.
///
/// Regras (contrato 1D, seção Tempo de ciclo):
/// - Exatamente 200 amostras; quantidade diferente => invalido (nao reprovado).
/// - Cada ciclo <= 50 ms, sem arredondamento e sem media.
/// - Qualquer ciclo acima do teto => reprovado.
pub fn avaliar_ciclos(duracoes: &[Duration]) -> StatusEnsaio {
    if duracoes.len() != 200 {
        return StatusEnsaio::Invalido;
    }
    let teto = Duration::from_millis(50);
    for duracao in duracoes {
        if *duracao > teto {
            return StatusEnsaio::Reprovado;
        }
    }
    StatusEnsaio::Aprovado
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_enum_eh_exaustivo() {
        let _ = [
            StatusEnsaio::Aprovado,
            StatusEnsaio::Reprovado,
            StatusEnsaio::Invalido,
        ];
    }

    #[test]
    fn ciclos_vazio_e_invalido() {
        assert!(matches!(avaliar_ciclos(&[]), StatusEnsaio::Invalido));
    }
}
