#[path = "fixtures/frames_2c.rs"]
mod fixture;

use fixture::FilaFrames;

const DOMINIO: fixture::DominioFonte = fixture::DominioFonte(7);

fn amostra(
    dominio: fixture::DominioFonte,
    epoca: u64,
    sequencia_id: &str,
    indice: u32,
) -> fixture::Amostra {
    fixture::gerar_amostra(dominio, fixture::EpocaFonte(epoca), sequencia_id, indice)
        .expect("sequência e índice válidos")
}

#[test]
fn ausencia_temporaria_nao_e_fim_e_permite_entrega_posterior() {
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));
    fila.informar_ausencia_temporaria();
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Aguardando);

    let quadro = amostra(DOMINIO, 1, "c1-normal", 0);
    fila.entregar(quadro.clone()).unwrap();
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Quadro(quadro));
}

#[test]
fn fim_e_distinto_de_espera_e_preserva_quadros_enfileirados() {
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));
    let quadro = amostra(DOMINIO, 1, "c1-normal", 0);
    fila.entregar(quadro.clone()).unwrap();
    fila.informar_fim();

    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Quadro(quadro));
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Fim);
    assert_eq!(
        fila.entregar(amostra(DOMINIO, 1, "c1-normal", 1)),
        Err(fixture::ErroEntrega::FonteEncerrada)
    );
}

#[test]
fn erro_de_fonte_e_distinto_de_espera_e_fim() {
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));
    fila.informar_erro(fixture::ErroFonte::FalhaSimulada);

    assert_eq!(
        fila.consumir(),
        fixture::EstadoCaptura::Erro(fixture::ErroFonte::FalhaSimulada)
    );
}

#[test]
fn trocar_epoca_descarta_e_rejeita_frames_antigos() {
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));
    let amostra_antiga = amostra(DOMINIO, 1, "c1-normal", 0);
    fila.entregar(amostra_antiga.clone()).unwrap();

    assert_eq!(fila.trocar_epoca(DOMINIO, fixture::EpocaFonte(4)), Ok(1));
    assert!(
        fila.esta_vazia(),
        "a mudança deve descartar frames pendentes"
    );
    assert_eq!(
        fila.entregar(amostra_antiga),
        Err(fixture::ErroEntrega::EpocaDivergente)
    );
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Aguardando);

    let quadro_novo = amostra(DOMINIO, 4, "c1-normal", 0);
    fila.entregar(quadro_novo.clone()).unwrap();
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Quadro(quadro_novo));
}

#[test]
fn rejeita_dominio_diferente_mesmo_com_epoca_igual() {
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));
    let quadro = amostra(fixture::DominioFonte(8), 1, "c1-normal", 0);

    assert_eq!(
        fila.entregar(quadro),
        Err(fixture::ErroEntrega::DominioDivergente)
    );
    assert!(fila.esta_vazia());
}

#[test]
fn troca_de_dominio_nao_reutiliza_epoca_na_instancia() {
    let outro_dominio = fixture::DominioFonte(8);
    let amostra_antiga = amostra(DOMINIO, 1, "c1-normal", 0);
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));
    fila.entregar(amostra_antiga.clone()).unwrap();

    assert_eq!(
        fila.trocar_epoca(outro_dominio, fixture::EpocaFonte(1)),
        Err(fixture::ErroTrocaEpoca::IdentidadeJaUsada),
        "o ID de época é único na instância mesmo ao trocar domínio"
    );
    assert_eq!(
        fila.consumir(),
        fixture::EstadoCaptura::Quadro(amostra_antiga.clone()),
        "a tentativa rejeitada deve preservar a fila e a ativação anterior"
    );

    assert_eq!(
        fila.trocar_epoca(outro_dominio, fixture::EpocaFonte(2)),
        Ok(0)
    );
    assert_eq!(
        fila.entregar(amostra_antiga),
        Err(fixture::ErroEntrega::DominioDivergente)
    );

    let nova = amostra(outro_dominio, 2, "c1-normal", 0);
    fila.entregar(nova.clone()).unwrap();
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Quadro(nova));
}

#[test]
fn identidade_de_epoca_nao_pode_ser_reaplicada_na_mesma_fonte() {
    let antiga = amostra(DOMINIO, 1, "c1-normal", 0);
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));

    assert_eq!(fila.trocar_epoca(DOMINIO, fixture::EpocaFonte(2)), Ok(0));
    let atual = amostra(DOMINIO, 2, "c1-normal", 0);
    fila.entregar(atual.clone()).unwrap();

    assert_eq!(
        fila.trocar_epoca(DOMINIO, fixture::EpocaFonte(1)),
        Err(fixture::ErroTrocaEpoca::IdentidadeJaUsada)
    );
    assert_eq!(
        fila.entregar(antiga),
        Err(fixture::ErroEntrega::EpocaDivergente)
    );
    assert_eq!(
        fila.consumir(),
        fixture::EstadoCaptura::Quadro(atual),
        "a tentativa rejeitada não deve alterar a identidade nem limpar a fila"
    );
}

#[test]
fn replay_reutiliza_conteudo_2b_com_uma_nova_epoca_de_ativacao() {
    let original = amostra(DOMINIO, 1, "c1-normal", 0);
    let replay = amostra(DOMINIO, 999, "c1-normal", 0);

    assert_eq!(
        original.origem.quadro.dados, replay.origem.quadro.dados,
        "a seleção do mesmo ID 2B deve reproduzir todos os bytes"
    );
    assert_eq!(
        original.origem.quadro.envelope.timestamp_captura_us,
        replay.origem.quadro.envelope.timestamp_captura_us
    );
    assert_eq!(original.origem.quadro.envelope.epoca_fonte, 1);
    assert_eq!(replay.origem.quadro.envelope.epoca_fonte, 999);
}

#[test]
fn quadro_gerado_compara_diretamente_com_receita_2b() {
    let sequencia = fixture::vision_2b::catalogo()
        .iter()
        .find(|sequencia| sequencia.id == "c3-normal")
        .expect("c3-normal faz parte do catálogo 2B");
    let esperado_2b = fixture::vision_2b::gerar(sequencia, 3).unwrap();
    let gerado_2c = amostra(DOMINIO, 900, sequencia.id, 3);
    let mut esperado = esperado_2b;
    esperado.quadro.envelope.epoca_fonte = 900;

    assert_eq!(gerado_2c.origem, esperado);
}

#[test]
fn preserva_todos_os_bytes_e_padding_e_distingue_quadros() {
    let c3_indice_0 = amostra(DOMINIO, 10, "c3-normal", 0);
    let c3_indice_1 = amostra(DOMINIO, 10, "c3-normal", 1);
    let bytes_0 = c3_indice_0.origem.quadro.dados.clone();
    let bytes_1 = c3_indice_1.origem.quadro.dados.clone();
    assert_ne!(
        bytes_0, bytes_1,
        "índices distintos devem gerar bytes distintos"
    );

    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(10));
    fila.entregar(c3_indice_0.clone()).unwrap();
    fila.entregar(c3_indice_1.clone()).unwrap();

    let consumido_0 = match fila.consumir() {
        fixture::EstadoCaptura::Quadro(amostra) => amostra,
        estado => panic!("esperado quadro 0; recebido {estado:?}"),
    };
    let consumido_1 = match fila.consumir() {
        fixture::EstadoCaptura::Quadro(amostra) => amostra,
        estado => panic!("esperado quadro 1; recebido {estado:?}"),
    };
    assert_eq!(consumido_0, c3_indice_0);
    assert_eq!(consumido_1, c3_indice_1);
    assert_eq!(consumido_0.origem.quadro.dados, bytes_0);
    assert_eq!(consumido_1.origem.quadro.dados, bytes_1);
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Aguardando);

    let quadro = &consumido_1.origem.quadro;
    let largura = usize::try_from(quadro.largura).unwrap();
    let stride = usize::try_from(quadro.stride).unwrap();
    let altura = usize::try_from(quadro.altura).unwrap();
    assert_eq!(quadro.dados.len(), altura * stride);
    for y in 0..altura {
        let inicio_padding = y * stride + largura;
        let fim_linha = (y + 1) * stride;
        assert_eq!(&quadro.dados[inicio_padding..fim_linha], &[0xA5; 8]);
    }
}

#[test]
fn consumidor_recebe_quadro_malformado_sem_validacao_ou_reparo() {
    let mut malformado = amostra(DOMINIO, 1, "c1-normal", 0);
    malformado.origem.quadro.dados.truncate(1);
    let esperado = malformado.clone();
    let mut fila = FilaFrames::nova(DOMINIO, fixture::EpocaFonte(1));

    fila.entregar(malformado).unwrap();
    assert_eq!(fila.consumir(), fixture::EstadoCaptura::Quadro(esperado));
}

#[test]
fn erros_de_selecao_e_geracao_sao_explicitos() {
    assert_eq!(
        fixture::gerar_amostra(DOMINIO, fixture::EpocaFonte(999), "nao-existe", 0),
        Err(fixture::ErroFixture::SequenciaDesconhecida)
    );
    assert!(matches!(
        fixture::gerar_amostra(DOMINIO, fixture::EpocaFonte(1), "c1-normal", u32::MAX),
        Err(fixture::ErroFixture::Geracao(fixture::ErroGeracao::Indice))
    ));
}
