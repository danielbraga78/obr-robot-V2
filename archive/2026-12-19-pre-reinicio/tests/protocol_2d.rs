#[path = "fixtures/protocol_2d.rs"]
mod fixture;

use fixture::{Acao, Atuacao, Cenario, Enquadramento, Entrada, EstadoMega, ResultadoCodec, Sessao};

#[derive(Debug, PartialEq, Eq)]
enum EventoObservado {
    Mensagem(Vec<String>),
    Formato,
    Framing,
}

fn validar_id(token: &str) -> bool {
    token.len() == 16
        && token
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
        && u64::from_str_radix(token, 16).is_ok_and(|valor| valor != 0)
}

fn validar_decimal(token: &str) -> bool {
    token
        .parse::<u32>()
        .is_ok_and(|valor| valor != 0 && valor.to_string() == token)
}

fn validar_v(token: &str) -> bool {
    token
        .parse::<i16>()
        .is_ok_and(|valor| (-1000..=1000).contains(&valor) && valor.to_string() == token)
}

fn validar_conteudo(conteudo: &[u8]) -> bool {
    let Ok(texto) = std::str::from_utf8(conteudo) else {
        return false;
    };
    let campos: Vec<_> = texto.split(',').collect();
    if campos.first() != Some(&"V2") {
        return false;
    }

    match campos.as_slice() {
        ["V2", "OPEN", id] => validar_id(id),
        ["V2", "CONFIRM" | "HEARTBEAT" | "DISABLE" | "CLOSE", sid, q] => {
            validar_id(sid) && validar_decimal(q)
        }
        ["V2", "RELEASE" | "ENABLE", sid, q, g] => {
            validar_id(sid) && validar_decimal(q) && validar_decimal(g)
        }
        ["V2", "MOVE", sid, q, g, vx, "0", wz] => {
            validar_id(sid)
                && validar_decimal(q)
                && validar_decimal(g)
                && validar_v(vx)
                && validar_v(wz)
        }
        ["V2", "STOP" | "E_STOP", id] => validar_id(id),
        ["V2", "OPENED", id, sid] => validar_id(id) && validar_id(sid),
        ["V2", "ACK", tipo, sid, q, g] => {
            matches!(
                *tipo,
                "CONFIRM" | "HEARTBEAT" | "RELEASE" | "ENABLE" | "DISABLE" | "MOVE" | "CLOSE"
            ) && validar_id(sid)
                && validar_decimal(q)
                && validar_decimal(g)
        }
        ["V2", "ACK0", parada, id] => matches!(*parada, "STOP" | "E_STOP") && validar_id(id),
        ["V2", "ACKG", parada, id, sid, g] => {
            matches!(*parada, "STOP" | "E_STOP")
                && validar_id(id)
                && validar_id(sid)
                && validar_decimal(g)
        }
        ["V2", "ERR0", "OPEN", id, causa] => {
            validar_id(id)
                && matches!(
                    *causa,
                    "SESSION" | "SEQ" | "GEN" | "STATE" | "FORMAT" | "REPLAY" | "EXHAUSTED"
                )
        }
        ["V2", "ERR0", parada, id, causa] => {
            matches!(*parada, "STOP" | "E_STOP")
                && validar_id(id)
                && matches!(
                    *causa,
                    "SESSION" | "SEQ" | "GEN" | "STATE" | "FORMAT" | "REPLAY" | "EXHAUSTED"
                )
        }
        ["V2", "ERR", tipo, sid, q, causa] => {
            matches!(
                *tipo,
                "CONFIRM" | "HEARTBEAT" | "RELEASE" | "ENABLE" | "DISABLE" | "MOVE" | "CLOSE"
            ) && validar_id(sid)
                && validar_decimal(q)
                && matches!(
                    *causa,
                    "SESSION" | "SEQ" | "GEN" | "STATE" | "FORMAT" | "REPLAY" | "EXHAUSTED"
                )
        }
        ["V2", "EVT", "FRAMING" | "FORMAT" | "IDENTITY"] => true,
        ["V2", "EVT", sid, g, estado, razao] => {
            validar_id(sid)
                && validar_decimal(g)
                && matches!(*estado, "DISABLED" | "ARMED" | "RUNNING" | "LOCKED")
                && matches!(
                    *razao,
                    "ERROR" | "STOP" | "E_STOP" | "LEASE_TIMEOUT" | "SESSION_TIMEOUT"
                )
        }
        _ => false,
    }
}

fn emitir_linha(buffer: &[u8], eventos: &mut Vec<EventoObservado>) {
    if buffer.is_empty() {
        return;
    }
    if validar_conteudo(buffer) {
        let texto = std::str::from_utf8(buffer).expect("gramática válida é ASCII");
        eventos.push(EventoObservado::Mensagem(
            texto.split(',').map(str::to_owned).collect(),
        ));
    } else {
        eventos.push(EventoObservado::Formato);
    }
}

fn invalidar_linha(
    estado: &mut Enquadramento,
    buffer: &mut Vec<u8>,
    eventos: &mut Vec<EventoObservado>,
) {
    buffer.clear();
    *estado = Enquadramento::Descartar;
    eventos.push(EventoObservado::Framing);
}

fn processar_bytes(
    bytes: &[u8],
    estado: &mut Enquadramento,
    buffer: &mut Vec<u8>,
    eventos: &mut Vec<EventoObservado>,
) {
    for &byte in bytes {
        match *estado {
            Enquadramento::Acumular => match byte {
                b'\n' => {
                    emitir_linha(buffer, eventos);
                    buffer.clear();
                }
                b'\r' => *estado = Enquadramento::CrPendente,
                0x21..=0x7e if buffer.len() < 95 => buffer.push(byte),
                _ => invalidar_linha(estado, buffer, eventos),
            },
            Enquadramento::CrPendente if byte == b'\n' => {
                emitir_linha(buffer, eventos);
                buffer.clear();
                *estado = Enquadramento::Acumular;
            }
            Enquadramento::CrPendente => invalidar_linha(estado, buffer, eventos),
            Enquadramento::Descartar if byte == b'\n' => {
                buffer.clear();
                *estado = Enquadramento::Acumular;
            }
            Enquadramento::Descartar => {}
        }
    }
}

fn mesmo_evento(observado: &EventoObservado, esperado: &ResultadoCodec) -> bool {
    match (observado, esperado) {
        (EventoObservado::Formato, ResultadoCodec::Formato)
        | (EventoObservado::Framing, ResultadoCodec::Framing) => true,
        (EventoObservado::Mensagem(observados), ResultadoCodec::Mensagem(esperados)) => observados
            .iter()
            .map(String::as_str)
            .eq(esperados.iter().copied()),
        _ => false,
    }
}

fn replay_chunks(chunks: &[&[u8]]) -> (Vec<EventoObservado>, Enquadramento) {
    let mut estado = Enquadramento::Acumular;
    let mut buffer = Vec::new();
    let mut eventos = Vec::new();
    for chunk in chunks {
        processar_bytes(chunk, &mut estado, &mut buffer, &mut eventos);
    }
    (eventos, estado)
}

fn conferir_codec(caso: &fixture::CasoCodec) -> Result<(), String> {
    let mut estado = Enquadramento::Acumular;
    let mut buffer = Vec::new();
    for (indice, passo) in caso.passos.iter().enumerate() {
        let mut eventos = Vec::new();
        match passo.entrada {
            Entrada::Bytes(bytes) => processar_bytes(bytes, &mut estado, &mut buffer, &mut eventos),
            Entrada::Fronteira => {
                buffer.clear();
                estado = Enquadramento::Acumular;
            }
        }
        if estado != passo.estado_apos {
            return Err(format!(
                "{} passo {indice}: estado {:?}, esperado {:?}",
                caso.id, estado, passo.estado_apos
            ));
        }
        if eventos.len() != passo.eventos.len()
            || !eventos
                .iter()
                .zip(passo.eventos)
                .all(|(observado, esperado)| mesmo_evento(observado, esperado))
        {
            return Err(format!(
                "{} passo {indice}: eventos {:?}, esperado {:?}",
                caso.id, eventos, passo.eventos
            ));
        }
    }
    Ok(())
}

fn conteudo(frame: &[u8]) -> &[u8] {
    let sem_lf = frame
        .strip_suffix(b"\n")
        .expect("frame deve terminar em LF");
    sem_lf.strip_suffix(b"\r").unwrap_or(sem_lf)
}

fn celulas(frame: &[u8]) -> Vec<String> {
    std::str::from_utf8(conteudo(frame))
        .expect("frame documental ASCII")
        .split(',')
        .map(str::to_owned)
        .collect()
}

fn correlacao_valida(pi: &[u8], mega: &[u8], estado: &EstadoMega) -> bool {
    if !pi.ends_with(b"\n") || !mega.ends_with(b"\n") {
        return false;
    }
    let p = celulas(pi);
    let m = celulas(mega);
    match p.get(1).map(String::as_str) {
        Some("OPEN") => {
            p.len() == 3
                && m.len() == 4
                && m[1] == "OPENED"
                && m[2] == p[2]
                && estado.sid.is_some_and(|sid| m[3] == format!("{sid:016X}"))
                && estado.sessao == Sessao::Aberta
                && estado.atuacao == Atuacao::Locked
                && estado.saida == (0, 0, 0)
        }
        Some("CONFIRM" | "HEARTBEAT" | "RELEASE" | "ENABLE" | "DISABLE" | "MOVE") => {
            p.len() >= 4
                && m.len() == 6
                && m[1] == "ACK"
                && m[2] == p[1]
                && m[3] == p[2]
                && m[4] == p[3]
                && estado.sid.is_some_and(|sid| m[3] == format!("{sid:016X}"))
                && estado.g.is_some_and(|g| m[5] == g.to_string())
                && validar_conteudo(conteudo(pi))
                && validar_conteudo(conteudo(mega))
        }
        Some("CLOSE") => {
            p.len() == 4
                && m.len() == 6
                && m[1] == "ACK"
                && m[2] == "CLOSE"
                && m[3] == p[2]
                && m[4] == p[3]
                && m[5] == "4"
                && estado.sessao == Sessao::Ausente
                && estado.atuacao == Atuacao::Disabled
                && estado.sid.is_none()
                && estado.saida == (0, 0, 0)
                && estado.ultimo_heartbeat_ms.is_none()
                && estado.ultimo_move_ms.is_none()
                && validar_conteudo(conteudo(pi))
                && validar_conteudo(conteudo(mega))
        }
        Some("STOP" | "E_STOP") if m.get(1).is_some_and(|tipo| tipo == "ACKG") => {
            p.len() == 3
                && m.len() == 6
                && m[2] == p[1]
                && m[3] == p[2]
                && estado.sid.is_some_and(|sid| m[4] == format!("{sid:016X}"))
                && estado.g.is_some_and(|g| m[5] == g.to_string())
                && estado.saida == (0, 0, 0)
                && estado.q_consumido == Some(5)
                && validar_conteudo(conteudo(pi))
                && validar_conteudo(conteudo(mega))
        }
        Some("STOP" | "E_STOP") if m.get(1).is_some_and(|tipo| tipo == "ACK0") => {
            p.len() == 3
                && m.len() == 4
                && m[2] == p[1]
                && m[3] == p[2]
                && estado.sessao == Sessao::Ausente
                && estado.atuacao == Atuacao::Locked
                && estado.sid.is_none()
                && estado.g.is_none()
                && estado.q_consumido.is_none()
                && estado.saida == (0, 0, 0)
                && validar_conteudo(conteudo(pi))
                && validar_conteudo(conteudo(mega))
        }
        _ => false,
    }
}

fn validar_estado(estado: &EstadoMega) -> bool {
    if estado.sessao == Sessao::Ausente
        && (estado.sid.is_some()
            || estado.g.is_some()
            || estado.q_consumido.is_some()
            || estado.ultimo_heartbeat_ms.is_some()
            || estado.ultimo_move_ms.is_some())
    {
        return false;
    }
    if estado.atuacao != Atuacao::Running && estado.saida != (0, 0, 0) {
        return false;
    }
    if estado.atuacao == Atuacao::Running {
        return estado.sessao == Sessao::Operacional && estado.ultimo_move_ms.is_some();
    }
    true
}

#[test]
fn inventario_codec() {
    let casos = fixture::codec();
    let ids: Vec<_> = casos.iter().map(|caso| caso.id).collect();
    let esperados = [
        "F01", "F02", "F03", "F04", "F05", "F06", "F07", "F08", "F09", "F10", "F11", "F12", "F13",
    ];
    assert_eq!(ids, esperados);
    for caso in casos {
        assert_eq!(
            caso.passos.last().unwrap().estado_apos,
            Enquadramento::Acumular,
            "{}",
            caso.id
        );
        assert!(
            conferir_codec(caso).is_ok(),
            "{}: {:?}",
            caso.id,
            conferir_codec(caso)
        );
    }
    assert!(
        matches!(casos[0].passos[0].eventos, [ResultadoCodec::Mensagem(tokens)] if *tokens == ["V2", "MOVE", "0000000100000001", "4", "3", "180", "0", "20"])
    );
}

#[test]
fn replay_codec_independente() {
    for caso in fixture::codec() {
        conferir_codec(caso).unwrap_or_else(|erro| panic!("{erro}"));
    }

    let frame = b"V2,MOVE,0000000100000001,4,3,180,0,20\n";
    for corte in 1..frame.len() {
        let (eventos, estado) = replay_chunks(&[&frame[..corte], &frame[corte..]]);
        assert_eq!(estado, Enquadramento::Acumular, "corte {corte}");
        assert_eq!(
            eventos,
            [EventoObservado::Mensagem(celulas(frame))],
            "corte {corte}"
        );
    }
    let dois_frames = [frame.as_slice(), frame.as_slice()].concat();
    let (eventos, estado) = replay_chunks(&[&dois_frames]);
    assert_eq!(estado, Enquadramento::Acumular);
    assert_eq!(
        eventos,
        [
            EventoObservado::Mensagem(celulas(frame)),
            EventoObservado::Mensagem(celulas(frame))
        ]
    );

    let (observados, estado) = replay_chunks(&[&frame[..5], &frame[5..]]);
    let expectativa_descartando = [EventoObservado::Formato];
    assert_ne!(observados, expectativa_descartando);
    assert_eq!(estado, Enquadramento::Acumular);

    let mut estado = Enquadramento::Descartar;
    let mut buffer = Vec::new();
    let mut eventos = Vec::new();
    processar_bytes(
        b"V2,STOP,0000000100000002\n",
        &mut estado,
        &mut buffer,
        &mut eventos,
    );
    assert!(
        eventos.is_empty(),
        "sufixo dentro da linha descartada não pode executar STOP"
    );
    assert_eq!(estado, Enquadramento::Acumular);

    let (eventos, estado) = replay_chunks(&[b"V2,\n"]);
    assert_eq!(eventos, [EventoObservado::Formato]);
    assert_eq!(estado, Enquadramento::Acumular);
}

#[test]
fn bytes_e_comprimentos() {
    let exemplos = [
        ("V2,OPEN,0000000100000001", 24),
        ("V2,HEARTBEAT,0000000100000001,4294967295", 40),
        ("V2,CONFIRM,0000000100000001,4294967295", 38),
        ("V2,DISABLE,0000000100000001,4294967295", 38),
        ("V2,CLOSE,0000000100000001,4294967295", 36),
        ("V2,ENABLE,0000000100000001,4294967295,4294967295", 48),
        ("V2,RELEASE,0000000100000001,4294967295,4294967295", 49),
        (
            "V2,MOVE,FFFFFFFFFFFFFFFF,4294967295,4294967295,-1000,0,-1000",
            60,
        ),
        ("V2,STOP,0000000100000001", 24),
        ("V2,E_STOP,0000000100000001", 26),
        ("V2,OPENED,0000000100000001,FFFFFFFFFFFFFFFF", 43),
        (
            "V2,ACK,HEARTBEAT,FFFFFFFFFFFFFFFF,4294967295,4294967295",
            55,
        ),
        ("V2,ACK0,E_STOP,0000000100000001", 31),
        (
            "V2,ACKG,E_STOP,0000000100000001,FFFFFFFFFFFFFFFF,4294967295",
            59,
        ),
        ("V2,ERR0,E_STOP,0000000100000001,EXHAUSTED", 41),
        ("V2,ERR0,OPEN,0000000100000001,EXHAUSTED", 39),
        ("V2,ERR,HEARTBEAT,FFFFFFFFFFFFFFFF,4294967295,EXHAUSTED", 54),
        ("V2,EVT,FRAMING", 14),
        ("V2,EVT,IDENTITY", 15),
        (
            "V2,EVT,FFFFFFFFFFFFFFFF,4294967295,DISABLED,SESSION_TIMEOUT",
            59,
        ),
        (
            "V2,EVT,FFFFFFFFFFFFFFFF,4294967295,LOCKED,SESSION_TIMEOUT",
            57,
        ),
    ];
    for (conteudo, esperado) in exemplos {
        assert_eq!(conteudo.len(), esperado, "{conteudo}");
        assert!(validar_conteudo(conteudo.as_bytes()), "{conteudo}");
        assert!(conteudo.len() <= 95);
        let linha_lf = [conteudo.as_bytes(), b"\n"].concat();
        let linha_crlf = [conteudo.as_bytes(), b"\r\n"].concat();
        assert_eq!(linha_lf.len(), esperado + 1);
        assert_eq!(linha_crlf.len(), esperado + 2);
    }

    let move_maximo = exemplos[7].0.as_bytes();
    assert_eq!(move_maximo.len(), 60);
    assert_eq!([move_maximo, b"\n"].concat().len(), 61);
    assert_eq!([move_maximo, b"\r\n"].concat().len(), 62);

    let frame_move = b"V2,MOVE,0000000100000001,4,3,180,0,20\n";
    let f02 = match fixture::codec()[1].passos[0].entrada {
        Entrada::Bytes(frame) => frame,
        Entrada::Fronteira => panic!("F02 precisa conter bytes"),
    };
    assert_eq!(conteudo(frame_move).len(), 37);
    assert_eq!(conteudo(f02).len(), 37);
    assert_eq!(f02.len(), frame_move.len() + 1);
    assert_eq!(&f02[f02.len() - 2..], b"\r\n");

    for cenario in fixture::cenarios() {
        for passo in cenario.passos {
            if let Acao::Troca { pi, mega } = passo.acao {
                assert!(pi.ends_with(b"\n") && !pi.ends_with(b"\r\n"));
                assert!(mega.ends_with(b"\n") && !mega.ends_with(b"\r\n"));
                assert!(conteudo(pi).len() <= 60);
                assert!(conteudo(mega).len() <= 59);
            }
        }
    }
}

#[test]
fn gramatica_independente() {
    for caso in fixture::codec() {
        for passo in caso.passos {
            for evento in passo.eventos {
                if let ResultadoCodec::Mensagem(tokens) = evento {
                    let conteudo = tokens.join(",");
                    assert!(validar_conteudo(conteudo.as_bytes()), "{conteudo}");
                }
            }
        }
    }
    for cenario in fixture::cenarios() {
        for passo in cenario.passos {
            if let Acao::Troca { pi, mega } = passo.acao {
                assert!(
                    validar_conteudo(conteudo(pi)),
                    "{}",
                    String::from_utf8_lossy(conteudo(pi))
                );
                assert!(
                    validar_conteudo(conteudo(mega)),
                    "{}",
                    String::from_utf8_lossy(conteudo(mega))
                );
            }
        }
    }
    let outras_producoes = [
        b"V2,DISABLE,0000000100000001,6".as_slice(),
        b"V2,ACK,DISABLE,0000000100000001,6,3".as_slice(),
        b"V2,ACK0,STOP,0000000100000002".as_slice(),
        b"V2,ERR0,OPEN,0000000100000002,REPLAY".as_slice(),
        b"V2,ERR0,E_STOP,0000000100000002,REPLAY".as_slice(),
        b"V2,ERR,MOVE,0000000100000001,5,FORMAT".as_slice(),
        b"V2,EVT,FRAMING".as_slice(),
        b"V2,EVT,FORMAT".as_slice(),
        b"V2,EVT,IDENTITY".as_slice(),
        b"V2,EVT,0000000100000001,3,LOCKED,SESSION_TIMEOUT".as_slice(),
        b"V2,MOVE,0000000100000001,4,3,-1000,0,1000".as_slice(),
        b"V2,MOVE,0000000100000001,4,3,0,0,0".as_slice(),
    ];
    for producao in outras_producoes {
        assert!(
            validar_conteudo(producao),
            "{}",
            String::from_utf8_lossy(producao)
        );
    }

    let base = "V2,MOVE,0000000100000001,4,3,180,0,20";
    for vx in ["1001", "+1", "01", "-0", "1.0", "1E2", ""] {
        let mut campos: Vec<_> = base.split(',').collect();
        campos[5] = vx;
        assert!(!validar_conteudo(campos.join(",").as_bytes()), "vx={vx:?}");
    }
    assert!(!validar_conteudo(b"V2,MOVE,0000000100000001,4,3,180,1,20"));
    assert!(!validar_conteudo(
        b"V2,MOVE,0000000100000001,4,3,180,0,20,extra"
    ));
    assert!(!validar_conteudo(b"V2,STOP"));
    assert!(!validar_conteudo(b"V2,MOVE,000000010000000g,4,3,180,0,20"));
    assert!(!validar_conteudo(b"V2,MOVE,0000000000000000,4,3,180,0,20"));
    assert!(!validar_conteudo(b"V2,MOVE,0000000100000001,0,3,180,0,20"));
    assert!(!validar_conteudo(b"V2,MOVE,0000000100000001,01,3,180,0,20"));
    assert!(!validar_conteudo(
        b"V2,MOVE,0000000100000001,4294967296,3,180,0,20"
    ));
    assert!(!validar_conteudo(b"V2,MOVE,0000000100000001,4,0,180,0,20"));
    assert!(!validar_conteudo(b"V2,move,0000000100000001,4,3,180,0,20"));
    assert!(!validar_conteudo(b"V2,ACK,NOPE,0000000100000001,4,3"));
}

fn extrair_fluxo_42(markdown: &str) -> Result<Vec<(String, String)>, String> {
    let linhas: Vec<_> = markdown.lines().collect();
    let inicio_secao = linhas
        .iter()
        .position(|linha| linha.starts_with("### 4.2 "))
        .ok_or("título §4.2 não encontrado")?;
    let fim_secao = linhas
        .iter()
        .enumerate()
        .skip(inicio_secao + 1)
        .find(|(_, linha)| linha.starts_with("### 4.3 "))
        .map(|(indice, _)| indice)
        .ok_or("título §4.3 não encontrado")?;
    let inicio_bloco = linhas[inicio_secao..fim_secao]
        .iter()
        .position(|linha| linha.trim() == "```text")
        .map(|indice| inicio_secao + indice + 1)
        .ok_or("bloco text de §4.2 não encontrado")?;
    let fim_bloco = linhas[inicio_bloco..fim_secao]
        .iter()
        .position(|linha| linha.trim() == "```")
        .map(|indice| inicio_bloco + indice)
        .ok_or("fechamento do bloco text de §4.2 não encontrado")?;

    let mut trocas = Vec::new();
    for linha in &linhas[inicio_bloco..fim_bloco] {
        let linha = linha.trim();
        let (direcao, bytes) = if let Some(bytes) = linha.strip_prefix("Pi") {
            ("Pi", bytes)
        } else if let Some(bytes) = linha.strip_prefix("Mega") {
            ("Mega", bytes)
        } else {
            return Err(format!("rótulo de direção inesperado: {linha}"));
        };
        let mensagem = bytes.trim();
        if mensagem.is_empty() {
            return Err("linha de mensagem vazia em §4.2".into());
        }
        if direcao == "Pi" {
            trocas.push((format!("{mensagem}\n"), String::new()));
        } else {
            let Some((_, resposta)) = trocas.last_mut() else {
                return Err("resposta Mega sem requisição Pi".into());
            };
            if !resposta.is_empty() {
                return Err("mais de uma resposta Mega para uma requisição".into());
            }
            *resposta = format!("{mensagem}\n");
        }
    }
    if trocas.len() != 6 || trocas.iter().any(|(_, mega)| mega.is_empty()) {
        return Err(format!(
            "§4.2: esperado 12 linhas/seis pares, obtido {}",
            trocas.len()
        ));
    }
    Ok(trocas)
}

fn limpar_celula(celula: &str) -> String {
    celula.trim().trim_matches('`').to_owned()
}

fn extrair_tabela_44(markdown: &str) -> Result<Vec<(String, String)>, String> {
    let linhas: Vec<_> = markdown.lines().collect();
    let inicio_secao = linhas
        .iter()
        .position(|linha| linha.starts_with("### 4.4 "))
        .ok_or("título §4.4 não encontrado")?;
    let header = "| Pi → Mega (conteúdo) | Mega → Pi (conteúdo) |";
    let inicio_tabela = linhas[inicio_secao..]
        .iter()
        .position(|linha| linha.trim() == header)
        .map(|indice| inicio_secao + indice)
        .ok_or("cabeçalho da tabela §4.4 não encontrado")?;

    let mut pares = Vec::new();
    let mut intencoes = 0;
    let mut iniciou = false;
    for linha in &linhas[inicio_tabela + 1..] {
        let linha = linha.trim();
        if !linha.starts_with('|') {
            if iniciou {
                break;
            }
            continue;
        }
        iniciou = true;
        let celulas: Vec<_> = linha.split('|').collect();
        if celulas.len() < 4 {
            return Err(format!(
                "linha de tabela com número inesperado de células: {linha}"
            ));
        }
        let pi = limpar_celula(celulas[1]);
        let mega = limpar_celula(celulas[2]);
        if pi.chars().all(|c| c == '-' || c == ':') {
            continue;
        }
        if pi.is_empty() {
            return Err("célula Pi vazia em §4.4".into());
        }
        if mega == "—" {
            intencoes += 1;
            continue;
        }
        if mega.is_empty() {
            return Err("célula Mega vazia fora da linha de intenção".into());
        }
        pares.push((format!("{pi}\n"), format!("{mega}\n")));
    }
    if pares.len() != 6 || intencoes != 1 {
        return Err(format!(
            "§4.4: esperado seis pares e uma linha de intenções, obtido {} pares e {intencoes} intenções",
            pares.len()
        ));
    }
    Ok(pares)
}

fn instante_do_comando(cenario: &Cenario, comando: &str) -> Option<u64> {
    cenario.passos.iter().find_map(|passo| match passo.acao {
        Acao::Troca { pi, .. } if celulas(pi).get(1).map(String::as_str) == Some(comando) => {
            Some(passo.t_ms)
        }
        Acao::Troca { .. } | Acao::IntencaoMove { .. } => None,
    })
}

fn trocas(cenario: &Cenario) -> Vec<(Vec<u8>, Vec<u8>)> {
    cenario
        .passos
        .iter()
        .filter_map(|passo| match passo.acao {
            Acao::Troca { pi, mega } => Some((pi.to_vec(), mega.to_vec())),
            Acao::IntencaoMove { .. } => None,
        })
        .collect()
}

#[test]
fn rastreio_1a() {
    let contrato = include_str!("../docs/FASE-1A-PROTOCOLO-USB.md");
    let fluxo_42 = extrair_fluxo_42(contrato).expect("extração estrita da §4.2");
    let esperado_42 = trocas(&fixture::cenarios()[0]);
    assert_eq!(fluxo_42.len(), 6);
    assert_eq!(
        fluxo_42
            .iter()
            .map(|(pi, mega)| (pi.as_bytes(), mega.as_bytes()))
            .collect::<Vec<_>>(),
        esperado_42
            .iter()
            .map(|(pi, mega)| (pi.as_slice(), mega.as_slice()))
            .collect::<Vec<_>>()
    );

    let tabela_44 = extrair_tabela_44(contrato).expect("extração estrita da tabela §4.4");
    let esperado_44 = trocas(&fixture::cenarios()[1]);
    assert_eq!(tabela_44.len(), 6);
    assert_eq!(
        tabela_44
            .iter()
            .map(|(pi, mega)| (pi.as_bytes(), mega.as_bytes()))
            .collect::<Vec<_>>(),
        esperado_44
            .iter()
            .map(|(pi, mega)| (pi.as_slice(), mega.as_slice()))
            .collect::<Vec<_>>()
    );
    let intencoes: Vec<_> = fixture::cenarios()[1]
        .passos
        .iter()
        .filter_map(|passo| match passo.acao {
            Acao::IntencaoMove { vx, wz } => Some((passo.t_ms, vx, wz, passo.q_despachado)),
            Acao::Troca { .. } => None,
        })
        .collect();
    assert_eq!(intencoes, [(108, 100, 50, None), (109, 200, 30, None)]);
}

fn conferir_cenario(cenario: &Cenario) -> Result<(), String> {
    let mut anterior = cenario.inicial;
    let mut ultimo_t = None;
    for (indice, passo) in cenario.passos.iter().enumerate() {
        if ultimo_t.is_some_and(|t| passo.t_ms < t) {
            return Err(format!(
                "{} passo {indice}: tempo fora de ordem",
                cenario.id
            ));
        }
        ultimo_t = Some(passo.t_ms);
        if !validar_estado(&passo.mega_apos) {
            return Err(format!(
                "{} passo {indice}: estado Mega incoerente",
                cenario.id
            ));
        }
        match passo.acao {
            Acao::IntencaoMove { vx, wz } => {
                if !passo.pi_operacional
                    || passo.q_despachado.is_some()
                    || passo.mega_apos != anterior
                    || !(-1000..=1000).contains(&vx)
                    || !(-1000..=1000).contains(&wz)
                {
                    return Err(format!(
                        "{} passo {indice}: intenção virou despacho",
                        cenario.id
                    ));
                }
            }
            Acao::Troca { pi, mega } => {
                if !correlacao_valida(pi, mega, &passo.mega_apos) {
                    return Err(format!(
                        "{} passo {indice}: correlação incorreta",
                        cenario.id
                    ));
                }
                let pi_tokens = celulas(pi);
                let tipo = pi_tokens.get(1).map(String::as_str).unwrap_or("");
                let tipos_sessao = [
                    "CONFIRM",
                    "HEARTBEAT",
                    "RELEASE",
                    "ENABLE",
                    "DISABLE",
                    "MOVE",
                    "CLOSE",
                ];
                if tipos_sessao.contains(&tipo) {
                    let sid_anterior =
                        anterior
                            .sid
                            .map(|sid| format!("{sid:016X}"))
                            .ok_or_else(|| {
                                format!("{} passo {indice}: SID prévio ausente", cenario.id)
                            })?;
                    if pi_tokens.get(2) != Some(&sid_anterior) {
                        return Err(format!(
                            "{} passo {indice}: SID da requisição não corresponde",
                            cenario.id
                        ));
                    }
                    if tipo != "CONFIRM" {
                        let q_novo: u32 = pi_tokens
                            .get(3)
                            .and_then(|q| q.parse().ok())
                            .ok_or_else(|| format!("{} passo {indice}: Q ausente", cenario.id))?;
                        if anterior.q_consumido.is_some_and(|q| q_novo <= q) {
                            return Err(format!(
                                "{} passo {indice}: Q não é crescente",
                                cenario.id
                            ));
                        }
                    }
                }
                if matches!(tipo, "RELEASE" | "ENABLE" | "MOVE") {
                    let g_anterior = anterior.g.ok_or_else(|| {
                        format!("{} passo {indice}: G prévia ausente", cenario.id)
                    })?;
                    if pi_tokens.get(4) != Some(&g_anterior.to_string()) {
                        return Err(format!(
                            "{} passo {indice}: G da requisição não corresponde",
                            cenario.id
                        ));
                    }
                }
                if tipo == "OPEN" || matches!(tipo, "STOP" | "E_STOP") {
                    let id = pi_tokens
                        .get(2)
                        .and_then(|id| u64::from_str_radix(id, 16).ok())
                        .ok_or_else(|| format!("{} passo {indice}: ID inválido", cenario.id))?;
                    if id <= anterior.marca_id || passo.mega_apos.marca_id != id {
                        return Err(format!(
                            "{} passo {indice}: marca global/ID incoerente",
                            cenario.id
                        ));
                    }
                }
                let q_esperado = match tipo {
                    "CONFIRM" => Some(1),
                    "RELEASE" | "ENABLE" | "MOVE" | "HEARTBEAT" | "DISABLE" | "CLOSE" => {
                        pi_tokens.get(3).and_then(|q| q.parse().ok())
                    }
                    _ => None,
                };
                if passo.q_despachado != q_esperado {
                    return Err(format!(
                        "{} passo {indice}: Q despachado incorreto",
                        cenario.id
                    ));
                }
                if matches!(tipo, "ENABLE" | "MOVE") && !cenario.pi_apto {
                    return Err(format!("{} passo {indice}: Pi sem aptidão", cenario.id));
                }
                if tipo == "RELEASE" && !cenario.liberacao_autorizada {
                    return Err(format!(
                        "{} passo {indice}: RELEASE sem autorização",
                        cenario.id
                    ));
                }
                if tipo == "OPEN" && passo.pi_operacional {
                    return Err(format!(
                        "{} passo {indice}: OPENED virou sessão operacional",
                        cenario.id
                    ));
                }
                if tipo == "CONFIRM" && !passo.pi_operacional {
                    return Err(format!(
                        "{} passo {indice}: ACK CONFIRM não habilitou sessão Pi",
                        cenario.id
                    ));
                }
                if matches!(tipo, "STOP" | "E_STOP") && passo.mega_apos.saida != (0, 0, 0) {
                    return Err(format!(
                        "{} passo {indice}: parada não zerou antes do ACK",
                        cenario.id
                    ));
                }
                if tipo == "HEARTBEAT" && passo.mega_apos.ultimo_heartbeat_ms != Some(passo.t_ms) {
                    return Err(format!(
                        "{} passo {indice}: heartbeat não atualizou o relógio de sessão",
                        cenario.id
                    ));
                }
                if tipo == "MOVE" && passo.mega_apos.ultimo_move_ms != Some(passo.t_ms) {
                    return Err(format!(
                        "{} passo {indice}: MOVE não iniciou/renovou lease",
                        cenario.id
                    ));
                }
            }
        }
        anterior = passo.mega_apos;
    }
    Ok(())
}

#[test]
fn correlacao_e_roteiro() {
    let cenarios = fixture::cenarios();
    assert_eq!(cenarios.len(), 6);
    for cenario in cenarios {
        conferir_cenario(cenario).unwrap_or_else(|erro| panic!("{erro}"));
    }

    let fluxo = &cenarios[0];
    assert_eq!(
        fluxo.inicial,
        EstadoMega {
            sessao: Sessao::Ausente,
            atuacao: Atuacao::Locked,
            sid: None,
            g: None,
            q_consumido: None,
            marca_id: 0,
            saida: (0, 0, 0),
            ultimo_heartbeat_ms: None,
            ultimo_move_ms: None
        }
    );
    assert_eq!(
        fluxo
            .passos
            .iter()
            .map(|passo| passo.t_ms)
            .collect::<Vec<_>>(),
        [0, 10, 20, 30, 40, 110]
    );
    assert_eq!(
        fluxo
            .passos
            .iter()
            .map(|passo| passo.q_despachado)
            .collect::<Vec<_>>(),
        [None, Some(1), Some(2), Some(3), Some(4), Some(5)]
    );
    assert_eq!(
        fluxo.passos[1].mega_apos,
        EstadoMega {
            sessao: Sessao::Operacional,
            atuacao: Atuacao::Locked,
            sid: Some(0x0000_0001_0000_0001),
            g: Some(1),
            q_consumido: Some(1),
            marca_id: 0x0000_0001_0000_0001,
            saida: (0, 0, 0),
            ultimo_heartbeat_ms: None,
            ultimo_move_ms: None
        }
    );
    assert_eq!(
        fluxo.passos[3].mega_apos,
        EstadoMega {
            sessao: Sessao::Operacional,
            atuacao: Atuacao::Armed,
            sid: Some(0x0000_0001_0000_0001),
            g: Some(3),
            q_consumido: Some(3),
            marca_id: 0x0000_0001_0000_0001,
            saida: (0, 0, 0),
            ultimo_heartbeat_ms: None,
            ultimo_move_ms: None
        }
    );
    assert_eq!(fluxo.passos[4].mega_apos.saida, (180, 0, 20));
    assert_eq!(fluxo.passos[5].mega_apos.ultimo_heartbeat_ms, Some(110));
    assert_eq!(fluxo.passos[5].mega_apos.ultimo_move_ms, Some(40));

    let atipico = &cenarios[1];
    assert_eq!(
        atipico
            .passos
            .iter()
            .map(|passo| passo.t_ms)
            .collect::<Vec<_>>(),
        [0, 10, 96, 100, 108, 109, 110, 111]
    );
    assert_eq!(
        atipico.passos[3].mega_apos,
        EstadoMega {
            sessao: Sessao::Operacional,
            atuacao: Atuacao::Armed,
            sid: Some(0x0000_0001_0000_0001),
            g: Some(3),
            q_consumido: Some(3),
            marca_id: 0x0000_0001_0000_0001,
            saida: (0, 0, 0),
            ultimo_heartbeat_ms: None,
            ultimo_move_ms: None
        }
    );
    assert_eq!(atipico.passos[4].q_despachado, None);
    assert_eq!(atipico.passos[5].q_despachado, None);
    assert_eq!(atipico.passos[6].q_despachado, Some(4));
    assert_eq!(atipico.passos[6].mega_apos.ultimo_heartbeat_ms, Some(110));
    assert_eq!(atipico.passos[6].mega_apos.ultimo_move_ms, None);
    assert_eq!(atipico.passos[7].q_despachado, Some(5));
    assert_eq!(atipico.passos[7].mega_apos.saida, (200, 0, 30));
    assert_eq!(atipico.passos[7].mega_apos.ultimo_move_ms, Some(111));

    for cenario in &cenarios[2..5] {
        assert_eq!(cenario.passos[0].t_ms, 120);
        assert_eq!(cenario.inicial, fluxo.passos[5].mega_apos);
        assert_eq!(cenario.passos[0].mega_apos.saida, (0, 0, 0));
    }
    assert_eq!(cenarios[2].passos[0].mega_apos.sessao, Sessao::Ausente);
    assert_eq!(cenarios[2].passos[0].mega_apos.atuacao, Atuacao::Disabled);
    assert_eq!(cenarios[2].passos[0].mega_apos.sid, None);
    assert_eq!(cenarios[2].passos[0].mega_apos.g, None);
    assert_eq!(cenarios[2].passos[0].mega_apos.q_consumido, None);
    let (close_pi, close_ack) = match cenarios[2].passos[0].acao {
        Acao::Troca { pi, mega } => (pi, mega),
        Acao::IntencaoMove { .. } => panic!("CLOSE esperado"),
    };
    let estado_close = cenarios[2].passos[0].mega_apos;
    assert!(correlacao_valida(close_pi, close_ack, &estado_close));
    assert!(validar_estado(&estado_close));
    assert_eq!(estado_close.ultimo_heartbeat_ms, None);
    assert_eq!(estado_close.ultimo_move_ms, None);

    let mut heartbeat_residual = estado_close;
    heartbeat_residual.ultimo_heartbeat_ms = Some(110);
    assert!(!validar_estado(&heartbeat_residual));
    assert!(!correlacao_valida(close_pi, close_ack, &heartbeat_residual));

    let mut move_residual = estado_close;
    move_residual.ultimo_move_ms = Some(40);
    assert!(!validar_estado(&move_residual));
    assert!(!correlacao_valida(close_pi, close_ack, &move_residual));

    assert!(!correlacao_valida(
        b"V2,CLOSE,0000000100000001\n",
        close_ack,
        &cenarios[2].passos[0].mega_apos
    ));
    assert_eq!(cenarios[3].passos[0].mega_apos.g, Some(4));
    assert_eq!(cenarios[3].passos[0].mega_apos.q_consumido, Some(5));
    assert_eq!(cenarios[3].passos[0].mega_apos.atuacao, Atuacao::Disabled);
    assert_eq!(cenarios[4].passos[0].mega_apos.atuacao, Atuacao::Locked);
    assert_eq!(cenarios[4].passos[0].mega_apos.g, Some(4));
    assert_eq!(cenarios[5].inicial, fluxo.inicial);
    assert_eq!(cenarios[5].passos[0].mega_apos.atuacao, Atuacao::Locked);
    assert_eq!(
        cenarios[5].passos[0].mega_apos.marca_id,
        0x0000_0001_0000_0002
    );

    let open_pi = match fluxo.passos[0].acao {
        Acao::Troca { pi, .. } => pi,
        Acao::IntencaoMove { .. } => panic!("OPEN esperado"),
    };
    let open_wrong_attempt = b"V2,OPENED,0000000100000002,0000000100000001\n";
    assert!(!correlacao_valida(
        open_pi,
        open_wrong_attempt,
        &fluxo.passos[0].mega_apos
    ));
    let (heartbeat_pi, heartbeat_ack) = match fluxo.passos[5].acao {
        Acao::Troca { pi, mega } => (pi, mega),
        Acao::IntencaoMove { .. } => panic!("HEARTBEAT esperado"),
    };
    assert!(correlacao_valida(
        heartbeat_pi,
        heartbeat_ack,
        &fluxo.passos[5].mega_apos
    ));
    assert!(!correlacao_valida(
        heartbeat_pi,
        b"V2,ACK,HEARTBEAT,0000000100000001,4,3\n",
        &fluxo.passos[5].mega_apos
    ));
    assert!(!correlacao_valida(
        heartbeat_pi,
        b"V2,ACK,MOVE,0000000100000001,5,3\n",
        &fluxo.passos[5].mega_apos
    ));
    assert!(!correlacao_valida(
        heartbeat_pi,
        b"V2,ACK,HEARTBEAT,0000000100000002,5,3\n",
        &fluxo.passos[5].mega_apos
    ));
    assert!(!correlacao_valida(
        heartbeat_pi,
        b"V2,EVT,FRAMING\n",
        &fluxo.passos[5].mega_apos
    ));
}

#[test]
fn transicoes_ramos_e_deadlines_com_oraculos_fixos() {
    let cenarios = fixture::cenarios();
    let fluxo_42 = &cenarios[0];
    let antes_release = fluxo_42.passos[1].mega_apos;
    let depois_release = fluxo_42.passos[2].mega_apos;
    assert!(fluxo_42.liberacao_autorizada);
    assert_eq!(antes_release.atuacao, Atuacao::Locked);
    assert_eq!(depois_release.sessao, Sessao::Operacional);
    assert_eq!(depois_release.atuacao, Atuacao::Disabled);
    assert_eq!(depois_release.g, Some(2));
    assert_eq!(depois_release.q_consumido, Some(2));
    assert_eq!(depois_release.saida, (0, 0, 0));
    assert_eq!(depois_release.ultimo_move_ms, None);

    let (close_pi, close_ack) = match cenarios[2].passos[0].acao {
        Acao::Troca { pi, mega } => (pi, mega),
        Acao::IntencaoMove { .. } => panic!("CLOSE esperado"),
    };
    assert_eq!(
        close_pi, b"V2,CLOSE,0000000100000001,6\n",
        "Q=6 é o valor fixado no plano, não uma expectativa derivada do frame"
    );
    assert_eq!(close_ack, b"V2,ACK,CLOSE,0000000100000001,6,4\n");
    assert_eq!(cenarios[2].passos[0].q_despachado, Some(6));

    let (stop_pi, stop_ack) = match cenarios[3].passos[0].acao {
        Acao::Troca { pi, mega } => (pi, mega),
        Acao::IntencaoMove { .. } => panic!("STOP esperado"),
    };
    assert_eq!(stop_pi, b"V2,STOP,0000000100000002\n");
    assert_eq!(
        stop_ack,
        b"V2,ACKG,STOP,0000000100000002,0000000100000001,4\n"
    );
    assert_eq!(
        cenarios[3].passos[0].mega_apos.marca_id,
        0x0000_0001_0000_0002
    );
    assert_eq!(cenarios[3].passos[0].mega_apos.q_consumido, Some(5));

    let (estop_pi, estop_ack) = match cenarios[4].passos[0].acao {
        Acao::Troca { pi, mega } => (pi, mega),
        Acao::IntencaoMove { .. } => panic!("E_STOP esperado"),
    };
    assert_eq!(estop_pi, b"V2,E_STOP,0000000100000002\n");
    assert_eq!(
        estop_ack,
        b"V2,ACKG,E_STOP,0000000100000002,0000000100000001,4\n"
    );
    assert_eq!(
        cenarios[4].passos[0].mega_apos.marca_id,
        0x0000_0001_0000_0002
    );

    let (estop_ausente_pi, estop_ausente_ack) = match cenarios[5].passos[0].acao {
        Acao::Troca { pi, mega } => (pi, mega),
        Acao::IntencaoMove { .. } => panic!("E_STOP ausente esperado"),
    };
    assert_eq!(estop_ausente_pi, b"V2,E_STOP,0000000100000002\n");
    assert_eq!(estop_ausente_ack, b"V2,ACK0,E_STOP,0000000100000002\n");
    assert_eq!(
        cenarios[5].passos[0].mega_apos.marca_id,
        0x0000_0001_0000_0002
    );

    let roteiro_44 = &cenarios[1];
    let heartbeat_ms = instante_do_comando(roteiro_44, "HEARTBEAT")
        .expect("a ação HEARTBEAT deve fornecer seu timestamp");
    let move_ms =
        instante_do_comando(roteiro_44, "MOVE").expect("a ação MOVE deve fornecer seu timestamp");
    const PRAZO_SESSAO_MS: u64 = 400;
    const PRAZO_LEASE_MS: u64 = 150;
    let vencimento_sessao_planejado_ms = 510;
    let vencimento_lease_planejado_ms = 261;
    assert_eq!(
        heartbeat_ms.checked_add(PRAZO_SESSAO_MS),
        Some(vencimento_sessao_planejado_ms),
        "oráculo documental: heartbeat em 110 ms, prazo de sessão 400 ms"
    );
    assert_eq!(
        move_ms.checked_add(PRAZO_LEASE_MS),
        Some(vencimento_lease_planejado_ms),
        "oráculo documental: MOVE em 111 ms, lease 150 ms"
    );
    // Isto confere apenas a aritmética dos timestamps do roteiro; não executa watchdogs.
}

#[test]
fn dados_portaveis() {
    let codigo = include_str!("fixtures/protocol_2d.rs");
    for proibido in [
        "std::", "use std", "alloc::", "Vec<", "String", "std::fs", "std::io",
    ] {
        assert!(
            !codigo.contains(proibido),
            "fixture compartilhada contém {proibido}"
        );
    }
    assert!(!codigo.contains("extern crate"));
}
