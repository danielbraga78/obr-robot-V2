#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entrada {
    Bytes(&'static [u8]),
    Fronteira,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enquadramento {
    Acumular,
    CrPendente,
    Descartar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoCodec {
    Mensagem(&'static [&'static str]),
    Formato,
    Framing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassoCodec {
    pub entrada: Entrada,
    pub eventos: &'static [ResultadoCodec],
    pub estado_apos: Enquadramento,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CasoCodec {
    pub id: &'static str,
    pub passos: &'static [PassoCodec],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sessao {
    Ausente,
    Aberta,
    Operacional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atuacao {
    Locked,
    Disabled,
    Armed,
    Running,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoMega {
    pub sessao: Sessao,
    pub atuacao: Atuacao,
    pub sid: Option<u64>,
    pub g: Option<u32>,
    pub q_consumido: Option<u32>,
    pub marca_id: u64,
    pub saida: (i16, i16, i16),
    pub ultimo_heartbeat_ms: Option<u64>,
    pub ultimo_move_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Troca {
        pi: &'static [u8],
        mega: &'static [u8],
    },
    IntencaoMove {
        vx: i16,
        wz: i16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassoSessao {
    pub t_ms: u64,
    pub acao: Acao,
    pub mega_apos: EstadoMega,
    pub pi_operacional: bool,
    pub q_despachado: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cenario {
    pub id: &'static str,
    pub fonte: &'static str,
    pub inicial: EstadoMega,
    pub liberacao_autorizada: bool,
    pub pi_apto: bool,
    pub passos: &'static [PassoSessao],
}

const ID1: u64 = 0x0000_0001_0000_0001;
const ID2: u64 = 0x0000_0001_0000_0002;
const SID1: u64 = 0x0000_0001_0000_0001;

const TOK_MOVE: &[&str] = &["V2", "MOVE", "0000000100000001", "4", "3", "180", "0", "20"];
const TOK_STOP: &[&str] = &["V2", "STOP", "0000000100000002"];

const A95: [u8; 95] = [b'A'; 95];
const OVERFLOW: &[u8] = b"A";
const BYTE_80: [u8; 2] = [0x80, b'\n'];
const BYTE_7F: [u8; 2] = [0x7f, b'\n'];
const BYTE_SPACE: [u8; 2] = [0x20, b'\n'];

const F01_STEPS: &[PassoCodec] = &[PassoCodec {
    entrada: Entrada::Bytes(b"V2,MOVE,0000000100000001,4,3,180,0,20\n"),
    eventos: &[ResultadoCodec::Mensagem(TOK_MOVE)],
    estado_apos: Enquadramento::Acumular,
}];
const F02_STEPS: &[PassoCodec] = &[PassoCodec {
    entrada: Entrada::Bytes(b"V2,MOVE,0000000100000001,4,3,180,0,20\r\n"),
    eventos: &[ResultadoCodec::Mensagem(TOK_MOVE)],
    estado_apos: Enquadramento::Acumular,
}];
const F03_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,MO"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"VE,0000000100000001,4,3,180,0,20\n"),
        eventos: &[ResultadoCodec::Mensagem(TOK_MOVE)],
        estado_apos: Enquadramento::Acumular,
    },
];
const F04_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\r"),
        eventos: &[],
        estado_apos: Enquadramento::CrPendente,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
];
const F05_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(&A95),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[ResultadoCodec::Formato],
        estado_apos: Enquadramento::Acumular,
    },
];
const F06_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(&A95),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\r"),
        eventos: &[],
        estado_apos: Enquadramento::CrPendente,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[ResultadoCodec::Formato],
        estado_apos: Enquadramento::Acumular,
    },
];
const F07_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(&A95),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(OVERFLOW),
        eventos: &[ResultadoCodec::Framing],
        estado_apos: Enquadramento::Descartar,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,STOP,0000000100000002\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,STOP,0000000100000002\n"),
        eventos: &[ResultadoCodec::Mensagem(TOK_STOP)],
        estado_apos: Enquadramento::Acumular,
    },
];
const F08_STEPS: &[PassoCodec] = &[PassoCodec {
    entrada: Entrada::Bytes(b"V2,\0STOP\n"),
    eventos: &[ResultadoCodec::Framing],
    estado_apos: Enquadramento::Acumular,
}];
const F09_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,\r"),
        eventos: &[],
        estado_apos: Enquadramento::CrPendente,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\r"),
        eventos: &[ResultadoCodec::Framing],
        estado_apos: Enquadramento::Descartar,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"X\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,\r"),
        eventos: &[],
        estado_apos: Enquadramento::CrPendente,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"X"),
        eventos: &[ResultadoCodec::Framing],
        estado_apos: Enquadramento::Descartar,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
];
const F10_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(&BYTE_80),
        eventos: &[ResultadoCodec::Framing],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(&BYTE_7F),
        eventos: &[ResultadoCodec::Framing],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(&BYTE_SPACE),
        eventos: &[ResultadoCodec::Framing],
        estado_apos: Enquadramento::Acumular,
    },
];
const F11_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,MOVE,0000000100000001,4"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Fronteira,
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
];
const F12_STEPS: &[PassoCodec] = &[
    PassoCodec {
        entrada: Entrada::Bytes(b"V2,MOVE,0000000100000001,4\r"),
        eventos: &[],
        estado_apos: Enquadramento::CrPendente,
    },
    PassoCodec {
        entrada: Entrada::Fronteira,
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
    PassoCodec {
        entrada: Entrada::Bytes(b"\n"),
        eventos: &[],
        estado_apos: Enquadramento::Acumular,
    },
];
const F13_STEPS: &[PassoCodec] = &[PassoCodec {
    entrada: Entrada::Bytes(b"V2,\n"),
    eventos: &[ResultadoCodec::Formato],
    estado_apos: Enquadramento::Acumular,
}];

const CASOS_CODEC: &[CasoCodec] = &[
    CasoCodec {
        id: "F01",
        passos: F01_STEPS,
    },
    CasoCodec {
        id: "F02",
        passos: F02_STEPS,
    },
    CasoCodec {
        id: "F03",
        passos: F03_STEPS,
    },
    CasoCodec {
        id: "F04",
        passos: F04_STEPS,
    },
    CasoCodec {
        id: "F05",
        passos: F05_STEPS,
    },
    CasoCodec {
        id: "F06",
        passos: F06_STEPS,
    },
    CasoCodec {
        id: "F07",
        passos: F07_STEPS,
    },
    CasoCodec {
        id: "F08",
        passos: F08_STEPS,
    },
    CasoCodec {
        id: "F09",
        passos: F09_STEPS,
    },
    CasoCodec {
        id: "F10",
        passos: F10_STEPS,
    },
    CasoCodec {
        id: "F11",
        passos: F11_STEPS,
    },
    CasoCodec {
        id: "F12",
        passos: F12_STEPS,
    },
    CasoCodec {
        id: "F13",
        passos: F13_STEPS,
    },
];

pub fn codec() -> &'static [CasoCodec] {
    CASOS_CODEC
}

const AUSENTE_LOCKED: EstadoMega = EstadoMega {
    sessao: Sessao::Ausente,
    atuacao: Atuacao::Locked,
    sid: None,
    g: None,
    q_consumido: None,
    marca_id: 0,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const ABERTA_LOCKED: EstadoMega = EstadoMega {
    sessao: Sessao::Aberta,
    atuacao: Atuacao::Locked,
    sid: Some(SID1),
    g: Some(1),
    q_consumido: None,
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_LOCKED: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Locked,
    sid: Some(SID1),
    g: Some(1),
    q_consumido: Some(1),
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_DISABLED_G2_Q2: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Disabled,
    sid: Some(SID1),
    g: Some(2),
    q_consumido: Some(2),
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_ARMED_G3_Q3: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Armed,
    sid: Some(SID1),
    g: Some(3),
    q_consumido: Some(3),
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_RUNNING_G3_Q4: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Running,
    sid: Some(SID1),
    g: Some(3),
    q_consumido: Some(4),
    marca_id: ID1,
    saida: (180, 0, 20),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: Some(40),
};
const OPERACIONAL_RUNNING_G3_Q5: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Running,
    sid: Some(SID1),
    g: Some(3),
    q_consumido: Some(5),
    marca_id: ID1,
    saida: (180, 0, 20),
    ultimo_heartbeat_ms: Some(110),
    ultimo_move_ms: Some(40),
};
const AUSENTE_DISABLED: EstadoMega = EstadoMega {
    sessao: Sessao::Ausente,
    atuacao: Atuacao::Disabled,
    sid: None,
    g: None,
    q_consumido: None,
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_DISABLED_G4_Q5: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Disabled,
    sid: Some(SID1),
    g: Some(4),
    q_consumido: Some(5),
    marca_id: ID2,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: Some(110),
    ultimo_move_ms: None,
};
const OPERACIONAL_LOCKED_G4_Q5: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Locked,
    sid: Some(SID1),
    g: Some(4),
    q_consumido: Some(5),
    marca_id: ID2,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: Some(110),
    ultimo_move_ms: None,
};
const AUSENTE_LOCKED_MARK2: EstadoMega = EstadoMega {
    sessao: Sessao::Ausente,
    atuacao: Atuacao::Locked,
    sid: None,
    g: None,
    q_consumido: None,
    marca_id: ID2,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_ARMED_G3_Q3_4D: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Armed,
    sid: Some(SID1),
    g: Some(3),
    q_consumido: Some(3),
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: None,
    ultimo_move_ms: None,
};
const OPERACIONAL_ARMED_G3_Q4_4D: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Armed,
    sid: Some(SID1),
    g: Some(3),
    q_consumido: Some(4),
    marca_id: ID1,
    saida: (0, 0, 0),
    ultimo_heartbeat_ms: Some(110),
    ultimo_move_ms: None,
};
const OPERACIONAL_RUNNING_G3_Q5_4D: EstadoMega = EstadoMega {
    sessao: Sessao::Operacional,
    atuacao: Atuacao::Running,
    sid: Some(SID1),
    g: Some(3),
    q_consumido: Some(5),
    marca_id: ID1,
    saida: (200, 0, 30),
    ultimo_heartbeat_ms: Some(110),
    ultimo_move_ms: Some(111),
};

const OPEN_PI: &[u8] = b"V2,OPEN,0000000100000001\n";
const OPENED: &[u8] = b"V2,OPENED,0000000100000001,0000000100000001\n";
const CONFIRM_PI: &[u8] = b"V2,CONFIRM,0000000100000001,1\n";
const ACK_CONFIRM: &[u8] = b"V2,ACK,CONFIRM,0000000100000001,1,1\n";
const RELEASE_PI: &[u8] = b"V2,RELEASE,0000000100000001,2,1\n";
const ACK_RELEASE: &[u8] = b"V2,ACK,RELEASE,0000000100000001,2,2\n";
const ENABLE_PI: &[u8] = b"V2,ENABLE,0000000100000001,3,2\n";
const ACK_ENABLE: &[u8] = b"V2,ACK,ENABLE,0000000100000001,3,3\n";
const MOVE_PI: &[u8] = b"V2,MOVE,0000000100000001,4,3,180,0,20\n";
const ACK_MOVE: &[u8] = b"V2,ACK,MOVE,0000000100000001,4,3\n";
const HEARTBEAT_PI: &[u8] = b"V2,HEARTBEAT,0000000100000001,5\n";
const ACK_HEARTBEAT: &[u8] = b"V2,ACK,HEARTBEAT,0000000100000001,5,3\n";

const CENARIO_42_PASSOS: &[PassoSessao] = &[
    PassoSessao {
        t_ms: 0,
        acao: Acao::Troca {
            pi: OPEN_PI,
            mega: OPENED,
        },
        mega_apos: ABERTA_LOCKED,
        pi_operacional: false,
        q_despachado: None,
    },
    PassoSessao {
        t_ms: 10,
        acao: Acao::Troca {
            pi: CONFIRM_PI,
            mega: ACK_CONFIRM,
        },
        mega_apos: OPERACIONAL_LOCKED,
        pi_operacional: true,
        q_despachado: Some(1),
    },
    PassoSessao {
        t_ms: 20,
        acao: Acao::Troca {
            pi: RELEASE_PI,
            mega: ACK_RELEASE,
        },
        mega_apos: OPERACIONAL_DISABLED_G2_Q2,
        pi_operacional: true,
        q_despachado: Some(2),
    },
    PassoSessao {
        t_ms: 30,
        acao: Acao::Troca {
            pi: ENABLE_PI,
            mega: ACK_ENABLE,
        },
        mega_apos: OPERACIONAL_ARMED_G3_Q3,
        pi_operacional: true,
        q_despachado: Some(3),
    },
    PassoSessao {
        t_ms: 40,
        acao: Acao::Troca {
            pi: MOVE_PI,
            mega: ACK_MOVE,
        },
        mega_apos: OPERACIONAL_RUNNING_G3_Q4,
        pi_operacional: true,
        q_despachado: Some(4),
    },
    PassoSessao {
        t_ms: 110,
        acao: Acao::Troca {
            pi: HEARTBEAT_PI,
            mega: ACK_HEARTBEAT,
        },
        mega_apos: OPERACIONAL_RUNNING_G3_Q5,
        pi_operacional: true,
        q_despachado: Some(5),
    },
];

const OPENED_4D: &[u8] = b"V2,OPENED,0000000100000001,0000000100000001\n";
const CONFIRM_4D: &[u8] = b"V2,CONFIRM,0000000100000001,1\n";
const ACK_CONFIRM_4D: &[u8] = b"V2,ACK,CONFIRM,0000000100000001,1,1\n";
const RELEASE_4D: &[u8] = b"V2,RELEASE,0000000100000001,2,1\n";
const ACK_RELEASE_4D: &[u8] = b"V2,ACK,RELEASE,0000000100000001,2,2\n";
const ENABLE_4D: &[u8] = b"V2,ENABLE,0000000100000001,3,2\n";
const ACK_ENABLE_4D: &[u8] = b"V2,ACK,ENABLE,0000000100000001,3,3\n";
const HEARTBEAT_4D: &[u8] = b"V2,HEARTBEAT,0000000100000001,4\n";
const ACK_HEARTBEAT_4D: &[u8] = b"V2,ACK,HEARTBEAT,0000000100000001,4,3\n";
const MOVE_4D: &[u8] = b"V2,MOVE,0000000100000001,5,3,200,0,30\n";
const ACK_MOVE_4D: &[u8] = b"V2,ACK,MOVE,0000000100000001,5,3\n";
const CENARIO_44_PASSOS: &[PassoSessao] = &[
    PassoSessao {
        t_ms: 0,
        acao: Acao::Troca {
            pi: OPEN_PI,
            mega: OPENED_4D,
        },
        mega_apos: ABERTA_LOCKED,
        pi_operacional: false,
        q_despachado: None,
    },
    PassoSessao {
        t_ms: 10,
        acao: Acao::Troca {
            pi: CONFIRM_4D,
            mega: ACK_CONFIRM_4D,
        },
        mega_apos: OPERACIONAL_LOCKED,
        pi_operacional: true,
        q_despachado: Some(1),
    },
    PassoSessao {
        t_ms: 96,
        acao: Acao::Troca {
            pi: RELEASE_4D,
            mega: ACK_RELEASE_4D,
        },
        mega_apos: OPERACIONAL_DISABLED_G2_Q2,
        pi_operacional: true,
        q_despachado: Some(2),
    },
    PassoSessao {
        t_ms: 100,
        acao: Acao::Troca {
            pi: ENABLE_4D,
            mega: ACK_ENABLE_4D,
        },
        mega_apos: OPERACIONAL_ARMED_G3_Q3,
        pi_operacional: true,
        q_despachado: Some(3),
    },
    PassoSessao {
        t_ms: 108,
        acao: Acao::IntencaoMove { vx: 100, wz: 50 },
        mega_apos: OPERACIONAL_ARMED_G3_Q3_4D,
        pi_operacional: true,
        q_despachado: None,
    },
    PassoSessao {
        t_ms: 109,
        acao: Acao::IntencaoMove { vx: 200, wz: 30 },
        mega_apos: OPERACIONAL_ARMED_G3_Q3_4D,
        pi_operacional: true,
        q_despachado: None,
    },
    PassoSessao {
        t_ms: 110,
        acao: Acao::Troca {
            pi: HEARTBEAT_4D,
            mega: ACK_HEARTBEAT_4D,
        },
        mega_apos: OPERACIONAL_ARMED_G3_Q4_4D,
        pi_operacional: true,
        q_despachado: Some(4),
    },
    PassoSessao {
        t_ms: 111,
        acao: Acao::Troca {
            pi: MOVE_4D,
            mega: ACK_MOVE_4D,
        },
        mega_apos: OPERACIONAL_RUNNING_G3_Q5_4D,
        pi_operacional: true,
        q_despachado: Some(5),
    },
];

const CLOSE_PI: &[u8] = b"V2,CLOSE,0000000100000001,6\n";
const ACK_CLOSE: &[u8] = b"V2,ACK,CLOSE,0000000100000001,6,4\n";
const STOP_PI: &[u8] = b"V2,STOP,0000000100000002\n";
const ACKG_STOP: &[u8] = b"V2,ACKG,STOP,0000000100000002,0000000100000001,4\n";
const ESTOP_PI: &[u8] = b"V2,E_STOP,0000000100000002\n";
const ACKG_ESTOP: &[u8] = b"V2,ACKG,E_STOP,0000000100000002,0000000100000001,4\n";
const ACK0_ESTOP: &[u8] = b"V2,ACK0,E_STOP,0000000100000002\n";

const CLOSE_BRANCH_STEPS: &[PassoSessao] = &[PassoSessao {
    t_ms: 120,
    acao: Acao::Troca {
        pi: CLOSE_PI,
        mega: ACK_CLOSE,
    },
    mega_apos: AUSENTE_DISABLED,
    pi_operacional: false,
    q_despachado: Some(6),
}];
const STOP_BRANCH_STEPS: &[PassoSessao] = &[PassoSessao {
    t_ms: 120,
    acao: Acao::Troca {
        pi: STOP_PI,
        mega: ACKG_STOP,
    },
    mega_apos: OPERACIONAL_DISABLED_G4_Q5,
    pi_operacional: true,
    q_despachado: None,
}];
const ESTOP_BRANCH_STEPS: &[PassoSessao] = &[PassoSessao {
    t_ms: 120,
    acao: Acao::Troca {
        pi: ESTOP_PI,
        mega: ACKG_ESTOP,
    },
    mega_apos: OPERACIONAL_LOCKED_G4_Q5,
    pi_operacional: true,
    q_despachado: None,
}];
const ESTOP_ZERO_BRANCH_STEPS: &[PassoSessao] = &[PassoSessao {
    t_ms: 120,
    acao: Acao::Troca {
        pi: ESTOP_PI,
        mega: ACK0_ESTOP,
    },
    mega_apos: AUSENTE_LOCKED_MARK2,
    pi_operacional: false,
    q_despachado: None,
}];

const CENARIOS: &[Cenario] = &[
    Cenario {
        id: "1A-4.2",
        fonte: "1A §4.2",
        inicial: AUSENTE_LOCKED,
        liberacao_autorizada: true,
        pi_apto: true,
        passos: CENARIO_42_PASSOS,
    },
    Cenario {
        id: "1A-4.4",
        fonte: "1A §4.4",
        inicial: AUSENTE_LOCKED,
        liberacao_autorizada: true,
        pi_apto: true,
        passos: CENARIO_44_PASSOS,
    },
    Cenario {
        id: "ramo-CLOSE",
        fonte: "1A §4.2 ramo CLOSE",
        inicial: OPERACIONAL_RUNNING_G3_Q5,
        liberacao_autorizada: false,
        pi_apto: false,
        passos: CLOSE_BRANCH_STEPS,
    },
    Cenario {
        id: "ramo-STOP",
        fonte: "1A §4.2 ramo STOP",
        inicial: OPERACIONAL_RUNNING_G3_Q5,
        liberacao_autorizada: false,
        pi_apto: false,
        passos: STOP_BRANCH_STEPS,
    },
    Cenario {
        id: "ramo-E_STOP",
        fonte: "1A §4.2 ramo E_STOP",
        inicial: OPERACIONAL_RUNNING_G3_Q5,
        liberacao_autorizada: false,
        pi_apto: false,
        passos: ESTOP_BRANCH_STEPS,
    },
    Cenario {
        id: "ramo-E_STOP-ausente",
        fonte: "1A §4.2 ramo E_STOP ausente",
        inicial: AUSENTE_LOCKED,
        liberacao_autorizada: false,
        pi_apto: false,
        passos: ESTOP_ZERO_BRANCH_STEPS,
    },
];

pub fn cenarios() -> &'static [Cenario] {
    CENARIOS
}
