//! Somente modelo de referência C8; não testa o controle ou transporte produtivo.
#[path = "fixtures/oracle_c8_2c.rs"]
mod fixture;

use fixture::{
    DOMINIO_C8, EstadoObservacaoC8, EventoOracleC8 as E, FormatoQuadro, MotivoC8 as M, OracleError,
    OracleResultado as R, ProtecaoC8 as P, QuadroEstrutural, RegistroOracleC8,
};

const T0: u64 = 1_000_000;
type Linha = (u64, i64, E, Vec<u64>);

fn quadro(t: u64) -> QuadroEstrutural {
    QuadroEstrutural {
        epoca_fonte: "fonte-1".into(),
        timestamp_captura_us: t,
        formato: FormatoQuadro::Gray8,
        largura: 4,
        altura: 2,
        stride: 4,
        canais: 1,
        comprimento_dados: 8,
    }
}

fn movimento(q: u32) -> E {
    E::MoveAceito {
        sid: 7,
        q,
        geracao: 2,
        vx: 100,
        wz: 0,
        roda_esquerda: 100,
        roda_direita: 100,
    }
}

// IDs não representam timestamps ou ordinais. Toda referência existe na inserção.
fn nominal() -> Vec<Linha> {
    vec![
        (1, -100_000, E::ConfirmAceito { sid: 7, q: 1 }, vec![]),
        (
            2,
            -90_000,
            E::EnableAceito {
                sid: 7,
                q: 2,
                geracao: 1,
            },
            vec![1],
        ),
        (20, -80_000, E::Captura(quadro(T0 - 80_000)), vec![]),
        (21, -70_000, E::Entrega, vec![20]),
        (
            22,
            -70_000,
            E::Observacao(EstadoObservacaoC8::Valida),
            vec![21],
        ),
        (23, -60_000, movimento(3), vec![2, 22]),
        (3, 0, E::Captura(quadro(T0)), vec![]),
        (4, 25_000, E::Entrega, vec![3]),
        (
            5,
            25_000,
            E::Observacao(EstadoObservacaoC8::Valida),
            vec![4],
        ),
        (6, 30_000, movimento(4), vec![2, 5]),
        (7, 90_000, E::HeartbeatAceito { sid: 7, q: 5 }, vec![1]),
        (8, 100_000, movimento(6), vec![2, 5]),
        (9, 190_000, E::HeartbeatAceito { sid: 7, q: 7 }, vec![1]),
        (10, 199_000, movimento(8), vec![2, 5]),
        (11, 200_000, E::StopSolicitado { correlacao: 99 }, vec![5]),
        (12, 250_000, E::StopEmissao { correlacao: 99 }, vec![11]),
        (13, 260_000, E::StopAceite { correlacao: 99 }, vec![12]),
        (14, 260_000, E::ZeroLogico { vx: 0, wz: 0 }, vec![13]),
        (
            15,
            300_000,
            E::ZeroRodas {
                esquerda: 0,
                direita: 0,
            },
            vec![14],
        ),
    ]
}

fn linha(v: &mut [Linha], id: u64) -> &mut Linha {
    v.iter_mut().find(|l| l.0 == id).unwrap()
}

fn montar(mut v: Vec<Linha>, base: u64) -> Result<RegistroOracleC8, OracleError> {
    v.sort_by_key(|l| l.1); // estável: empate conserva ordem explícita do autor.
    let mut r = RegistroOracleC8::novo();
    for (i, (id, dt, evento, refs)) in v.into_iter().enumerate() {
        let t = base
            .checked_add_signed(dt)
            .expect("tempo da fixture representável");
        r.inserir(evento, id, t, DOMINIO_C8, i as u64 + 1, &refs)?;
    }
    Ok(r)
}

fn resultado(v: Vec<Linha>) -> R {
    montar(v, T0).expect("trace montado sem erros").validar_c8()
}

#[test]
fn c8_basico_completa() {
    let r = montar(nominal(), T0).unwrap();
    assert_eq!(r.trace().len(), 19);
    assert_eq!(r.validar_c8(), R::SucessoNominal);
}

#[test]
fn move_na_geracao_pre_enable_nao_pode_ser_nominal() {
    let mut v = nominal();
    for (_, _, evento, _) in &mut v {
        if let E::MoveAceito { geracao, .. } = evento {
            *geracao = 1;
        }
    }
    assert_eq!(resultado(v), R::Rejeitado(M::SequenciaSessaoInvalida));
}

#[test]
fn enable_recebe_g1_e_move_usa_g2_resultante() {
    let mut v = nominal();
    for (_, _, evento, _) in &mut v {
        if let E::MoveAceito { geracao, .. } = evento {
            *geracao = 2;
        }
    }
    assert_eq!(resultado(v), R::SucessoNominal);
}

#[test]
fn primeiro_enable_nao_inventa_transicoes_nem_faz_wrap() {
    for (recebida, movimento) in [(0, 1), (2, 3), (u32::MAX, 0), (u32::MAX, 1)] {
        let mut v = nominal();
        let E::EnableAceito { geracao, .. } = &mut linha(&mut v, 2).2 else {
            unreachable!()
        };
        *geracao = recebida;
        for (_, _, evento, _) in &mut v {
            if let E::MoveAceito { geracao, .. } = evento {
                *geracao = movimento;
            }
        }
        assert_eq!(resultado(v), R::Rejeitado(M::SequenciaSessaoInvalida));
    }
}

#[test]
fn c8_requer_movimento_antes_do_ultimo_quadro() {
    let mut v = nominal();
    v.retain(|l| !(l.1 < 0 && matches!(l.2, E::MoveAceito { .. })));
    assert_eq!(
        resultado(v),
        R::Rejeitado(M::MovimentoInicialNaoDemonstrado)
    );
}

#[test]
fn captura_nao_entrega_define_t0() {
    let r = montar(nominal(), T0).unwrap();
    assert_eq!(r.t0_us(), Some(T0));
    assert_eq!(r.t_stop_us(), Some(T0 + 250_000));
    assert_eq!(r.t_zero_us(), Some(T0 + 300_000));
}

#[test]
fn limites_fechados_de_emissao_e_zero() {
    for (stop, zero, esperado) in [
        (200_000, 200_000, R::SucessoNominal),
        (250_000, 300_000, R::SucessoNominal),
        (250_001, 300_000, R::Rejeitado(M::PrazoEmissaoExcedido)),
        (250_000, 300_001, R::Rejeitado(M::PrazoZeroRodasExcedido)),
    ] {
        let mut v = nominal();
        linha(&mut v, 12).1 = stop;
        linha(&mut v, 13).1 = stop;
        linha(&mut v, 14).1 = stop;
        linha(&mut v, 15).1 = zero;
        assert_eq!(resultado(v), esperado, "stop={stop}, zero={zero}");
    }
}

#[test]
fn nao_antecipa_stop_antes_de_expirar() {
    let mut v = nominal();
    linha(&mut v, 11).1 = 199_999;
    linha(&mut v, 12).1 = 199_999;
    assert_eq!(resultado(v), R::Rejeitado(M::OrdemTemporalInvalida));
}

#[test]
fn solicitacao_apos_expiracao_com_emissao_no_intervalo_e_nominal() {
    let mut v = nominal();
    linha(&mut v, 11).1 = 200_001;
    linha(&mut v, 12).1 = 210_000;
    let r = montar(v, T0).expect("trace cronológico completo");
    assert_eq!(r.trace().len(), 19);
    assert_eq!(r.validar_c8(), R::SucessoNominal);
}

fn corte_com_zero_sem_stop() -> Vec<Linha> {
    let mut v = nominal();
    v.retain(|l| !(11..=13).contains(&l.0));
    let indice_zero = v.iter().position(|l| l.0 == 14).unwrap();
    v.insert(indice_zero, (16, 240_000, E::CorteLocal, vec![10]));
    linha(&mut v, 14).1 = 240_000;
    linha(&mut v, 14).3 = vec![16]; // Zero lógico causado pelo corte declarado.
    v
}

#[test]
fn corte_com_zero_causal_sem_emissao_nao_exige_t_stop() {
    let r = montar(corte_com_zero_sem_stop(), T0).expect("cadeia de corte completa");
    assert_eq!(r.trace().len(), 17);
    assert_eq!(r.t_stop_us(), None);
    assert_eq!(r.t_zero_us(), Some(T0 + 300_000));
    assert_eq!(r.validar_c8(), R::ProtecaoConcorrente(P::CorteLocal));
}

#[test]
fn corte_nao_herda_teto_nominal_c8_das_rodas() {
    let mut v = corte_com_zero_sem_stop();
    linha(&mut v, 15).1 = 350_000;
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::CorteLocal));
}

#[test]
fn corte_nao_supre_evidencia_zero_ou_ack_de_stop() {
    for (id, evento, motivo) in [
        (
            14,
            E::ZeroLogico { vx: 1, wz: 0 },
            M::ZeroLogicoNaoDemonstrado,
        ),
        (
            15,
            E::ZeroRodas {
                esquerda: 0,
                direita: 1,
            },
            M::ZeroRodasNaoDemonstrado,
        ),
    ] {
        let mut v = corte_com_zero_sem_stop();
        linha(&mut v, id).2 = evento;
        assert_eq!(resultado(v), R::Rejeitado(motivo));
    }
    let mut v = corte_com_zero_sem_stop();
    v.push((17, 250_000, E::StopAck { correlacao: 99 }, vec![14]));
    assert_eq!(resultado(v), R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
    let mut v = corte_com_zero_sem_stop();
    linha(&mut v, 14).1 = 240_001;
    assert_eq!(resultado(v), R::Rejeitado(M::OrdemTemporalInvalida));
}

#[test]
fn solicitacao_pode_coincidir_com_teto_de_emissao_mas_nao_antecipar_expiracao() {
    let mut v = nominal();
    linha(&mut v, 11).1 = 250_000;
    assert_eq!(resultado(v), R::SucessoNominal);
    let mut v = nominal();
    linha(&mut v, 11).1 = 199_999;
    assert_eq!(resultado(v), R::Rejeitado(M::OrdemTemporalInvalida));
}

#[test]
fn entrega_atrasada_nao_estende_prazo() {
    let mut v = nominal();
    linha(&mut v, 4).1 = 29_000;
    linha(&mut v, 5).1 = 29_000;
    linha(&mut v, 12).1 = 275_000; // 250 ms da entrega, mas 275 da captura.
    linha(&mut v, 13).1 = 280_000;
    linha(&mut v, 14).1 = 280_000;
    assert_eq!(resultado(v), R::Rejeitado(M::PrazoEmissaoExcedido));
}

#[test]
fn move_novo_exige_observacao_ainda_fresca() {
    for (dt, esperado) in [
        (199_999, R::SucessoNominal),
        (200_000, R::Rejeitado(M::MovimentoInicialNaoDemonstrado)),
        (200_001, R::Rejeitado(M::MovimentoInicialNaoDemonstrado)),
    ] {
        let mut v = nominal();
        linha(&mut v, 10).1 = dt;
        assert_eq!(resultado(v), esperado, "idade={dt}");
    }
}

#[test]
fn heartbeat_nao_renova_lease() {
    let mut v = nominal();
    v.retain(|l| l.0 != 8 && l.0 != 10);
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::LeaseExpirada));
}

#[test]
fn move_nao_renova_sessao() {
    for ultimo_move in [150_000, 199_000] {
        let mut v = nominal();
        v.retain(|l| l.0 != 7 && l.0 != 9);
        linha(&mut v, 10).1 = ultimo_move;
        assert_eq!(resultado(v), R::ProtecaoConcorrente(P::SessaoExpirada));
    }
}

#[test]
fn vence_primeiro_lease_mesmo_se_sessao_tambem_venceu_depois() {
    let mut v = nominal();
    v.retain(|l| ![7, 8, 9, 10].contains(&l.0));
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::LeaseExpirada));
}

#[test]
fn move_no_vencimento_nao_salva_lease() {
    let mut v = nominal();
    linha(&mut v, 8).1 = 180_000; // 150 ms exatos desde MOVE de 30 ms.
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::LeaseExpirada));
}

#[test]
fn corte_antes_do_zero_e_concorrencia_nao_causalidade() {
    for dt in [240_000, 270_000, 300_000] {
        let mut v = nominal();
        // No empate, inserido antes das rodas por posição explícita.
        v.insert(14, (16, dt, E::CorteLocal, vec![10]));
        assert_eq!(resultado(v), R::ProtecaoConcorrente(P::CorteLocal));
    }
}

#[test]
fn corte_apos_zero_nao_retroage_inclusive_empate_por_ordinal() {
    for dt in [300_000, 300_001] {
        let mut v = nominal();
        v.push((16, dt, E::CorteLocal, vec![10]));
        assert_eq!(resultado(v), R::SucessoNominal);
    }
}

#[test]
fn corte_sem_zero_nao_inventa_parada_nominal() {
    let mut v = nominal();
    v.retain(|l| !(11..=15).contains(&l.0));
    v.push((16, 240_000, E::CorteLocal, vec![10]));
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::CorteLocal));
}

#[test]
fn protecao_apos_zero_nao_retroage() {
    let mut v = nominal();
    v.push((16, 700_000, E::HeartbeatAceito { sid: 7, q: 9 }, vec![1]));
    assert_eq!(resultado(v), R::SucessoNominal);
}

#[test]
fn referencias_existentes_mas_sem_causalidade_sao_rejeitadas() {
    for id in [4, 5, 6, 11, 12, 13, 14, 15] {
        let mut v = nominal();
        linha(&mut v, id).3 = vec![1];
        assert_eq!(
            resultado(v),
            R::Rejeitado(M::CausalidadeAusenteOuIncorreta),
            "id={id}"
        );
    }
}

#[test]
fn correlacao_divergente_nao_e_stop_comprovado() {
    let mut v = nominal();
    linha(&mut v, 13).2 = E::StopAceite { correlacao: 98 };
    assert_eq!(resultado(v), R::Rejeitado(M::CorrelacaoStopDivergente));
}

#[test]
fn correlacao_zero_ou_divergente_em_cada_etapa_nao_e_nominal() {
    for id in [11, 12, 13, 16] {
        for correlacao in [0, 98] {
            let mut v = nominal();
            v.push((16, 260_001, E::StopAck { correlacao: 99 }, vec![14]));
            linha(&mut v, id).2 = match id {
                11 => E::StopSolicitado { correlacao },
                12 => E::StopEmissao { correlacao },
                13 => E::StopAceite { correlacao },
                16 => E::StopAck { correlacao },
                _ => unreachable!(),
            };
            assert_eq!(
                resultado(v),
                R::Rejeitado(M::CorrelacaoStopDivergente),
                "id={id}, correlação={correlacao}"
            );
        }
    }
}

#[test]
fn nominal_certifica_prefixo_nao_retomada_no_sufixo_apos_zero() {
    let mut v = nominal();
    // Este MOVE seria inelegível (observação expirada). O resultado histórico
    // do prefixo não é uma autorização nem uma validação da retomada posterior.
    v.push((17, 300_001, movimento(9), vec![2, 5]));
    assert_eq!(resultado(v), R::SucessoNominal);
}

#[test]
fn comecar_parado_nao_demonstra_c8() {
    let mut v = nominal();
    linha(&mut v, 6).2 = E::MoveAceito {
        sid: 7,
        q: 4,
        geracao: 2,
        vx: 0,
        wz: 0,
        roda_esquerda: 0,
        roda_direita: 0,
    };
    assert_eq!(
        resultado(v),
        R::Rejeitado(M::MovimentoInicialNaoDemonstrado)
    );
}

#[test]
fn zero_precisa_ser_demonstrado_nas_duas_camadas() {
    for (id, evento, motivo) in [
        (
            14,
            E::ZeroLogico { vx: 1, wz: 0 },
            M::ZeroLogicoNaoDemonstrado,
        ),
        (
            15,
            E::ZeroRodas {
                esquerda: 0,
                direita: 1,
            },
            M::ZeroRodasNaoDemonstrado,
        ),
    ] {
        let mut v = nominal();
        linha(&mut v, id).2 = evento;
        assert_eq!(resultado(v), R::Rejeitado(motivo));
    }
}

#[test]
fn metadados_estruturais_e_estado_perceptivo_nao_sao_presumidos() {
    let mut v = nominal();
    let E::Captura(q) = &mut linha(&mut v, 3).2 else {
        unreachable!()
    };
    q.formato = FormatoQuadro::Outro;
    assert_eq!(resultado(v), R::Rejeitado(M::QuadroEstruturalInvalido));
    for estado in [
        EstadoObservacaoC8::Ausente,
        EstadoObservacaoC8::Ambigua,
        EstadoObservacaoC8::Invalida {
            motivo: "layout".into(),
        },
    ] {
        let mut v = nominal();
        linha(&mut v, 5).2 = E::Observacao(estado);
        assert_eq!(resultado(v), R::Rejeitado(M::ObservacaoNaoValida));
    }
}

#[test]
fn overflow_nao_vira_janela_estendida() {
    let base = u64::MAX - 250_000;
    let mut v = nominal();
    for (_, dt, evento, _) in &mut v {
        if let E::Captura(q) = evento {
            q.timestamp_captura_us = base.checked_add_signed(*dt).unwrap();
        }
    }
    linha(&mut v, 12).1 = 200_000;
    linha(&mut v, 13).1 = 210_000;
    linha(&mut v, 14).1 = 210_000;
    linha(&mut v, 15).1 = 220_000;
    assert_eq!(
        montar(v, base).unwrap().validar_c8(),
        R::Rejeitado(M::AritmeticaTemporalInrepresentavel)
    );
}

#[test]
fn renovacao_de_sessao_com_deadline_max_e_max_mais_um_no_oraculo() {
    let base = u64::MAX - 600_000;
    for (heartbeat, esperado) in [
        (200_000, R::SucessoNominal),
        (200_001, R::Rejeitado(M::AritmeticaTemporalInrepresentavel)),
    ] {
        let mut v = nominal();
        linha(&mut v, 9).1 = heartbeat;
        linha(&mut v, 9).2 = E::HeartbeatAceito { sid: 7, q: 9 };
        for (_, dt, evento, _) in &mut v {
            if let E::Captura(q) = evento {
                q.timestamp_captura_us = base.checked_add_signed(*dt).unwrap();
            }
        }
        assert_eq!(montar(v, base).unwrap().validar_c8(), esperado);
    }
}

#[test]
fn renovacao_de_lease_com_deadline_max_e_max_mais_um_no_oraculo() {
    let base = u64::MAX - 349_000;
    for (movimento, esperado) in [
        (199_000, R::SucessoNominal),
        (199_001, R::Rejeitado(M::AritmeticaTemporalInrepresentavel)),
    ] {
        let mut v = nominal();
        v.retain(|l| l.0 != 7 && l.0 != 9);
        linha(&mut v, 10).1 = movimento;
        linha(&mut v, 15).1 = 290_000;
        for (_, dt, evento, _) in &mut v {
            if let E::Captura(q) = evento {
                q.timestamp_captura_us = base.checked_add_signed(*dt).unwrap();
            }
        }
        assert_eq!(montar(v, base).unwrap().validar_c8(), esperado);
    }
}

#[test]
fn classificacao_preserva_lease_vencido_quando_renovacao_de_sessao_excede_dominio() {
    let base = u64::MAX - 600_000;
    let mut v = nominal();
    v.retain(|l| l.0 != 10); // Último MOVE +100 ms: lease vence na emissão +250 ms.
    linha(&mut v, 9).1 = 200_001; // Nova sessão venceria em MAX+1.
    for (_, dt, evento, _) in &mut v {
        if let E::Captura(q) = evento {
            q.timestamp_captura_us = base.checked_add_signed(*dt).unwrap();
        }
    }
    assert_eq!(
        montar(v, base).unwrap().validar_c8(),
        R::ProtecaoConcorrente(P::LeaseExpirada)
    );
}

#[test]
fn classificacao_preserva_sessao_vencida_quando_lease_excede_dominio() {
    let base = u64::MAX - 300_000;
    let mut v = nominal();
    v.retain(|l| ![7, 9, 11, 12, 13, 14, 15].contains(&l.0));
    // Sem eventos intermediários: sessão vence em MAX antes de avaliar o corte;
    // lease desde +199 ms não tem deadline representável.
    v.push((16, 300_000, E::CorteLocal, vec![10]));
    for (_, dt, evento, _) in &mut v {
        if let E::Captura(q) = evento {
            q.timestamp_captura_us = base.checked_add_signed(*dt).unwrap();
        }
    }
    assert_eq!(
        montar(v, base).unwrap().validar_c8(),
        R::ProtecaoConcorrente(P::SessaoExpirada)
    );
}

#[test]
fn trace_recusa_dominio_referencia_futura_e_regressao_sem_mutacao() {
    let mut r = RegistroOracleC8::novo();
    assert_eq!(
        r.inserir(E::Entrega, 1, 1, "outro", 1, &[]),
        Err(OracleError::DominioC8Invalido)
    );
    assert!(r.inserir(E::Entrega, 1, 1, DOMINIO_C8, 1, &[99]).is_err());
    assert_eq!(r.trace().len(), 0);
    r.inserir(E::Captura(quadro(10)), 1, 10, DOMINIO_C8, 1, &[])
        .unwrap();
    assert!(r.inserir(E::Entrega, 2, 9, DOMINIO_C8, 2, &[1]).is_err());
    assert!(r.inserir(E::Entrega, 2, 10, DOMINIO_C8, 1, &[1]).is_err());
    assert_eq!(r.trace().len(), 1);
}

#[test]
fn evidencia_incompleta_nao_passa() {
    assert_eq!(RegistroOracleC8::novo().validar_c8(), R::Indeterminado);
    let mut v = nominal();
    v.retain(|l| l.0 != 15);
    assert_eq!(resultado(v), R::Indeterminado);
}

#[test]
fn ack_e_posterior_ao_zero_logico_nao_substitui_execucao_stop() {
    let mut v = nominal();
    v.push((16, 260_001, E::StopAck { correlacao: 99 }, vec![14]));
    assert_eq!(resultado(v), R::SucessoNominal);

    let mut v = nominal();
    // Referência existente à emissão não prova que já ocorreu zero lógico.
    v.push((16, 255_000, E::StopAck { correlacao: 99 }, vec![12]));
    assert_eq!(resultado(v), R::Rejeitado(M::CausalidadeAusenteOuIncorreta));

    let mut v = nominal();
    linha(&mut v, 13).2 = E::StopAck { correlacao: 99 };
    assert_eq!(resultado(v), R::Indeterminado);
}

#[test]
fn trace_recusa_zero_antes_de_stop_ou_ack_antes_do_zero_causal() {
    let mut v = nominal();
    linha(&mut v, 15).1 = 255_000;
    assert!(matches!(montar(v, T0), Err(OracleError::Trace(_))));
    let mut v = nominal();
    v.push((16, 255_000, E::StopAck { correlacao: 99 }, vec![14]));
    assert!(matches!(montar(v, T0), Err(OracleError::Trace(_))));
}

#[test]
fn captura_do_ultimo_quadro_aceito_e_nao_do_primeiro() {
    // ID=20 foi aceito primeiro, mas só ID=3 é o último antes do silêncio.
    let r = montar(nominal(), T0).unwrap();
    assert_eq!(r.t0_us(), Some(T0));
    assert_eq!(r.validar_c8(), R::SucessoNominal);
}

#[test]
fn captura_nao_aceita_nao_e_escolhida_como_novo_t0() {
    let mut v = nominal();
    v.push((24, 40_000, E::Captura(quadro(T0 + 40_000)), vec![]));
    let r = montar(v, T0).unwrap();
    assert_eq!(r.validar_c8(), R::Indeterminado);
    // Perfil conservador: não tenta inferir descarte/aceitação de cadeia incompleta.
    assert_eq!(r.t0_us(), None);
}

#[test]
fn entrega_expirada_nao_instala_observacao_ativa() {
    let mut v = nominal();
    v.retain(|l| ![6, 7, 8, 9, 10].contains(&l.0));
    linha(&mut v, 4).1 = 200_000;
    linha(&mut v, 5).1 = 200_000;
    assert_eq!(resultado(v), R::Rejeitado(M::OrdemTemporalInvalida));
}

#[test]
fn sid_q_e_geracao_nao_sao_apenas_decoracao() {
    for evento in [
        E::MoveAceito {
            sid: 8,
            q: 8,
            geracao: 2,
            vx: 100,
            wz: 0,
            roda_esquerda: 100,
            roda_direita: 100,
        },
        movimento(7), // HEARTBEAT anterior já consumiu Q=7.
        E::MoveAceito {
            sid: 7,
            q: 8,
            geracao: 3,
            vx: 100,
            wz: 0,
            roda_esquerda: 100,
            roda_direita: 100,
        },
    ] {
        let esperado = match evento {
            E::MoveAceito { sid: 8, .. } => M::SessaoDivergente,
            _ => M::SequenciaSessaoInvalida,
        };
        let mut v = nominal();
        linha(&mut v, 10).2 = evento;
        assert_eq!(resultado(v), R::Rejeitado(esperado));
    }
}

#[test]
fn sessao_expira_antes_de_heartbeat_no_empate() {
    let mut v = nominal();
    linha(&mut v, 1).1 = -210_000; // vence exatamente no heartbeat de 190 ms.
    v.retain(|l| l.0 != 7);
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::SessaoExpirada));
}

#[test]
fn renovacao_um_micro_antes_do_vencimento_mantem_sessao() {
    let mut v = nominal();
    linha(&mut v, 1).1 = -209_999;
    v.retain(|l| l.0 != 7);
    assert_eq!(resultado(v), R::SucessoNominal);
}

#[test]
fn empate_real_de_sessao_e_lease_na_execucao_prioriza_sessao() {
    let mut v = nominal();
    v.retain(|l| l.0 != 7 && l.0 != 9);
    linha(&mut v, 1).1 = -140_000; // sessão vence em +260 ms.
    linha(&mut v, 10).1 = 110_000; // lease vence também em +260 ms.
    assert_eq!(resultado(v), R::ProtecaoConcorrente(P::SessaoExpirada));
}

#[test]
fn lease_vence_antes_do_zero_logico_mas_nao_apos_cancelamento() {
    for (zero, esperado) in [
        (259_999, R::SucessoNominal),
        (260_000, R::ProtecaoConcorrente(P::LeaseExpirada)),
        (260_001, R::ProtecaoConcorrente(P::LeaseExpirada)),
    ] {
        let mut v = nominal();
        linha(&mut v, 10).1 = 110_000; // último lease vence aos 260 ms.
        linha(&mut v, 10).2 = movimento(7);
        linha(&mut v, 9).2 = E::HeartbeatAceito { sid: 7, q: 8 };
        linha(&mut v, 13).1 = zero;
        linha(&mut v, 14).1 = zero;
        assert_eq!(resultado(v), esperado, "zero={zero}");
    }
}
