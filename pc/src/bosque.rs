// Bosque Antigo (KODA) e o jornal da praça que altera a clareira MIHA06.
#[derive(Deserialize)]
struct DueloBosque {
    #[serde(flatten)]
    ator: Posicao,
    flag: u16,
    ficha: Adversario,
    falas: Vec<FalaEvento>,
}
#[derive(Deserialize)]
struct Edicao {
    titulo: String,
    texto: String,
}
#[derive(Deserialize)]
struct Bosque {
    duelos: Vec<DueloBosque>,
    portao: Vec<FalaEvento>,
    guarda: Posicao,
    mestre: Posicao,
    edicoes: Vec<Edicao>,
    preco: i32,
}
#[derive(Default, Clone, Copy)]
pub enum EventoBosque {
    #[default]
    Fora,
    Combate(usize),
    Permissao,
    Pedra,
    Maquina,
    Jornal(usize),
    JornalEscolha(usize),
}

/// O índice de fala é o do vetor original, inclusive nos desvios de KODA07.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaBosque {
    Entrada,
    Portao,
    Tempo,
    Meteoro,
    Regresso,
    Mestre,
}

#[derive(Clone, Default)]
struct VisitaBosque {
    atual: Option<(CenaBosque, u8)>,
    proxima: Option<(CenaBosque, u8)>,
    guarda_saiu: bool,
    mestre_chegou: bool,
    vademon: Option<u8>,
    proxima_vademon: Option<u8>,
}

fn duelo_bosque(a: usize, id: u32) -> Option<&'static DueloBosque> {
    dados()
        .bosque
        .duelos
        .iter()
        .find(|n| (n.ator.area, n.ator.id) == (a, id))
}
impl Campanha {
    pub fn fala_bosque(&self) -> Option<(CenaBosque, u8)> {
        self.visita_bosque.atual
    }

    // 76/51, DG.SCN 223682. A passagem abre depois da despedida,
    // antes da corrida. MAPHEAD só escolhe os selvagens na próxima visita.
    pub fn saida_guarda(&mut self) {
        if self.local == Some(79) && self.fala_bosque() == Some((CenaBosque::Entrada, 25)) {
            self.marcar(144);
            self.visita_bosque.guarda_saiu = true;
            self.mudar(144, 0);
        }
    }

    fn continuar_bosque(&mut self, tem_fala: bool) {
        use CenaBosque::*;
        self.continuar_vademon(tem_fala);
        let anterior = self.fala_bosque();
        if !tem_fala {
            match anterior {
                Some((Entrada, 25)) => self.saida_guarda(),
                Some((Tempo, 1)) => {
                    self.marcar(188); // 80/51, 238224
                }
                Some((Meteoro, 21)) => {
                    self.marcar(313); // 82/5, 243804
                    self.mudar(313, 0);
                }
                _ => {}
            }
            self.visita_bosque.atual = None;
            self.visita_bosque.proxima = None;
            return;
        }
        let atual = self.visita_bosque.proxima.take();
        if let Some((cena, i)) = atual {
            // O aviso 14 também é acessível por 79/5 sem conceder passagem.
            if anterior == Some((Portao, 13)) && (cena, i) == (Portao, 14) {
                self.marcar(187); // 232824, guarda já afastado
                self.mudar(187, 0);
            }
            if anterior == Some((Regresso, 24)) && (cena, i) == (Regresso, 25) {
                // 235212 e 235216. Os dois pontos vêm de moradores().
                self.marcar(208);
                self.visita_bosque.mestre_chegou = true;
            }
            if !self.falas.is_empty() {
                let seguinte = if (cena, i) == (Meteoro, 23) { 5 } else { i + 1 };
                self.visita_bosque.proxima = Some((cena, seguinte));
            }
        }
        self.visita_bosque.atual = atual;
    }

    fn trecho(&mut self, falas: &[FalaEvento]) {
        self.falas
            .extend(falas.iter().map(|f| (f.ator, f.texto.clone())));
    }
    fn elenco_bosque(&self, a: usize, ns: &mut Vec<Npc>) {
        let s = &dados().bosque;
        match a {
            79 | 85 | 86 => {
                if a == 79 && self.visita_bosque.guarda_saiu {
                    ns.clear();
                    return;
                }
                let b = s.duelos.iter().find(|b| b.ator.area == a).unwrap();
                ns.retain(|n| n.id != b.ator.id);
                if a == 86 && self.fala_bosque() == Some((CenaBosque::Meteoro, 21)) {
                    return; // 243692 remove Meteormon antes da última fala
                }
                if !self.flags.contains(&b.flag) {
                    if a == 79 {
                        ns.clear()
                    }
                    b.ator.inserir(ns, false, Some(b.ficha));
                }
            }
            82 => {
                ns.retain(|n| !matches!(n.id, 132 | 124));
                // Em 233936 entra o mestre do índice 2. Ele fica junto à
                // chegada da marcha até que a próxima visita leia o índice 3.
                let volta = self.fala_bosque();
                if self.visita_bosque.mestre_chegou
                    || matches!(volta, Some((CenaBosque::Regresso, 10..=25)))
                {
                    if matches!(volta, Some((CenaBosque::Regresso, 10..=23))) {
                        encontro(82, 132).unwrap().ator.inserir(ns, false, None);
                    }
                    let mut mestre = s.mestre;
                    mestre.p = if volta == Some((CenaBosque::Regresso, 10)) {
                        (267.972, 338.710)
                    } else {
                        (264.856, 166.431)
                    };
                    mestre.inserir(ns, false, None);
                    return;
                }
                let n = if self.recrutou(8) {
                    s.mestre
                } else if self.flags.contains(&187) {
                    encontro(82, 132).unwrap().ator
                } else {
                    s.guarda
                };
                n.inserir(ns, false, None);
            }
            234 => ns.retain(|n| n.id != 150),
            _ => {}
        }
    }
    pub fn bloqueio_bosque(&self, a: usize, d: usize) -> bool {
        match (a, d) {
            (79, 80) => !self.flags.contains(&144),
            (82, 83) => !self.flags.contains(&187),
            _ => false,
        }
    }
    fn vitoria_bosque(&mut self, b: &DueloBosque) -> Option<String> {
        if self.local != Some(b.ator.area) || self.etapa(b.flag) != 1 || self.flag(b.flag) {
            return None;
        }
        match b.ator.area {
            79 => self.visita_bosque.proxima = Some((CenaBosque::Entrada, 4)),
            86 => self.visita_bosque.proxima = Some((CenaBosque::Meteoro, 13)),
            _ => {
                self.marcar(b.flag); // Saberdramon mantém sua revanche por visita.
            }
        }
        self.mudar(b.flag, 2);
        self.falas.extend(
            b.falas
                .iter()
                .filter(|f| f.desfecho)
                .map(|f| (f.ator, f.texto.clone())),
        );
        Some("Vitória no Bosque Antigo!".into())
    }
    pub fn dica_bosque(&self) -> Option<&'static str> {
        match (self.local, self.celula) {
            (Some(19), 81) => Some("X    Ler a placa"),
            (Some(81), 81) => Some("X    Máquina surpresa"),
            (Some(81), 82) => Some("X    Olhar o lago"),
            (Some(180), 82) if self.recrutou(35) => Some("X    Jornal de Shellmon"),
            _ => None,
        }
    }
    fn disponivel(&self, i: usize) -> bool {
        let p = self.prosperidade();
        match i {
            1 => true,
            2 => self.flags.contains(&118),
            3 => p >= 15,
            4 => p >= 20,
            5 => p >= 25,
            6 => p >= 35 && self.flags.contains(&128),
            7 => self.flags.contains(&226),
            8 => p >= 45 && self.flags.contains(&154),
            _ => false,
        }
    }
    fn ler_edicao(&mut self, i: usize) {
        match i {
            2 => {
                self.marcar(152);
            }
            6 if !self.flags.contains(&226) => {
                self.flags.retain(|&x| x != 266);
                self.marcar(356);
            }
            7 => {
                self.marcar(325);
            }
            8 => {
                self.marcar(153);
            }
            _ => {}
        }
    }
    pub fn em_cena_bosque(&self, area: usize) -> bool {
        match area {
            79 => matches!(self.fala_bosque(), Some((CenaBosque::Entrada, _))),
            82 => matches!(self.fala_bosque(), Some((CenaBosque::Regresso, 10..=25))),
            85 => self.etapa(97) == 2,
            86 => matches!(self.fala_bosque(), Some((CenaBosque::Meteoro, 13..=20))),
            _ => false,
        }
    }
    pub fn circulos(&self) -> Option<usize> {
        if self.flags.contains(&153) {
            Some(crate::paisagem::CIRCULO_3)
        } else if self.flags.contains(&152) {
            Some(crate::paisagem::CIRCULO_2)
        } else {
            None
        }
    }
}
pub fn falar_bosque(j: &mut crate::jogo::Jogo, a: usize, id: u32) -> bool {
    use EventoBosque::*;
    let c = &mut j.f.campanha;
    let s = &dados().bosque;
    j.pc.bosque = Fora;
    if let Some(b) = duelo_bosque(a, id) {
        if c.flag(b.flag) || (matches!(a, 79 | 86) && c.etapa(b.flag) == 2) {
            return false;
        }
        match a {
            79 => c.visita_bosque.proxima = Some((CenaBosque::Entrada, 0)),
            86 => c.visita_bosque.proxima = Some((CenaBosque::Meteoro, 0)),
            _ => {}
        }
        c.trecho(
            &b.falas[..match a {
                79 => 4,
                85 => 1,
                _ => 2,
            }],
        );
        j.pc.bosque = if a == 86 { Pedra } else { Combate(a) };
    } else {
        match (a, id) {
            (81, 165) => {
                let i = c.etapa(290) as usize % 2;
                let t = [
                    [
                        "Conheci alguém que queria ser comerciante. Ouvi dizer que abriu uma loja.",
                        "Ele é mais útil do que eu.",
                    ],
                    [
                        "Por que o tempo aqui é diferente dos outros lugares?",
                        "Viver aqui é fácil, mas...",
                    ],
                ];
                c.falas.extend(t[i].iter().map(|t| (165, (*t).to_string())));
                c.mudar(290, 1 - i as u8);
            }
            (81, 106) => {
                let noticias=["Ao norte há gelo e neve. Que loucura morar num lugar tão frio!", "A oeste fica uma cidade de ferro. As entradas estão fechadas, mas eu consigo voar até lá.", "Há grupos de Digimon com chifres ou garras. Ouvi dizer que eles escavam a madeira para morar.", "A noroeste há uma floresta com construções. Fica bem longe.", "Já passou do Grande Cânion? Aquilo parece um labirinto!", "Não consigo enxergar o meio da ilha. Só vejo nuvens."];
                let i = c.etapa(291) as usize % noticias.len();
                c.falas
                    .push_back((106, "Estive observando a ilha do céu.".into()));
                c.falas.push_back((106, noticias[i].into()));
                c.mudar(291, ((i + 1) % noticias.len()) as u8);
            }
            (82, 132) if !c.flags.contains(&187) => {
                // 79/5 em 233160 salta direto para o aviso. Só 79/51
                // oferece a escolha ao atravessar a faixa diante do guarda.
                c.visita_bosque.proxima = Some((CenaBosque::Portao, 14));
                c.trecho(&s.portao[14..16]);
            }
            (82, 132) if !c.recrutou(8) => {
                let e = encontro(82, 132).unwrap();
                // 79/6 em 233166 testa a entrada na zona acelerada antes
                // de verificar o resultado da luta contra Meteormon.
                let (inicio, fim) = if !c.flag(188) {
                    (0, 2)
                } else if !c.flag(313) {
                    (2, 6)
                } else {
                    (6, e.falas.len())
                };
                c.visita_bosque.proxima = Some((CenaBosque::Regresso, inicio as u8));
                c.trecho(&e.falas[inicio..fim]);
            }
            (82, 124) if c.recrutou(8) => {
                c.visita_bosque.proxima = Some((CenaBosque::Mestre, 0));
                c.falas.push_back((
                    124,
                    "Faz tempo que não fico de guarda aqui. Pode passar quando quiser.".into(),
                ));
            }
            _ => return false,
        }
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
fn abrir_jornal(j: &mut crate::jogo::Jogo, i: usize, chegada: bool) {
    j.pc.bosque = EventoBosque::Jornal(i);
    j.pc.resposta = None;
    j.escolha = 0;
    j.dizer(
        "Jornal de Shellmon",
        &dados().bosque.edicoes[i - 1]
            .texto
            .replace("{jogador}", &j.f.jogador),
    );
    if chegada {
        j.pc.tempo_fala = -0.25;
    } else if i == 8 {
        j.f.campanha.ler_edicao(i);
    }
}
pub fn cena_bosque(j: &mut crate::jogo::Jogo, a: usize, cel: u8, ok: bool) -> bool {
    let c = &mut j.f.campanha;
    match (a, cel) {
        (79, 51) if !c.flags.contains(&144) && (ok || c.etapa(144) == 0) => {
            return falar_bosque(j, a, 132)
        }
        (19, 81) if ok => c.falas.push_back((
            253,
            "Leste    Floresta Nativa         Oeste    Savana Gear".into(),
        )),
        (81, 81) if ok => {
            j.pc.bosque = EventoBosque::Maquina;
            let preco = dados().bosque.preco;
            j.pc.resposta = None;
            j.dizer(
                "Máquina surpresa",
                &format!("Um item por {preco} Bits.   [X] Comprar    [C] Sair"),
            );
            return true;
        }
        (81, 82) if ok => {
            let lento = c.etapa(292) == 0;
            c.mudar(292, u8::from(lento));
            let f = if lento {
                [
                    "O tempo passa devagar aqui. Meio dia aqui vale um dia lá fora.",
                    "É perfeito para quem quer descansar.",
                ]
            } else {
                [
                    "Adiante fica a Zona de Tempo Acelerado. Lá passam dois dias no tempo de um.",
                    "Seu Digimon cresce mais depressa e também vive menos.",
                ]
            };
            c.falas.extend(f.into_iter().map(|t| (126, t.into())));
        }
        (82, 51) if !c.flags.contains(&187) && (ok || c.etapa(187) == 0) => {
            c.mudar(187, 1);
            c.visita_bosque.proxima = Some((CenaBosque::Portao, 0));
            c.trecho(&dados().bosque.portao[..5]);
            j.pc.bosque = EventoBosque::Permissao;
        }
        (83, 51) if !c.flag(188) => {
            c.visita_bosque.proxima = Some((CenaBosque::Tempo, 0));
            c.falas
                .push_back((0, "Esta zona de tempo é completamente diferente.".into()));
            c.falas.push_back((
                0,
                "Não podemos perder tempo. Vamos procurar o meteorito!".into(),
            ));
        }
        (180, 82) if ok && c.recrutou(35) => {
            let i = (1..=8).rev().find(|&i| c.disponivel(i)).unwrap();
            abrir_jornal(j, i, true);
            return true;
        }
        (234, 51 | 52) => {
            if !c.iniciar_vademon(cel) {
                return false;
            }
            j.pc.bosque = EventoBosque::Fora;
        }
        _ => return false,
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
pub fn avancar_bosque(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    use EventoBosque::*;
    if let Jornal(i) | JornalEscolha(i) = j.pc.bosque {
        return avancar_jornal(j, i, k);
    }
    let confirmar = k.nova(OK | CLICK | COMPARAR | VOLTAR);
    let c = &mut j.f.campanha;
    if confirmar && !c.mais_falas() && c.etapa(97) == 2 {
        c.mudar(97, 0);
    }
    if !confirmar || c.mais_falas() {
        return false;
    }
    // O comando de cancelamento da seleção comum retoma o texto logo
    // depois das opções. Nos dois eventos esse destino é o primeiro ramo.
    let outra = k.nova(COMPARAR);
    let s = &dados().bosque;
    match std::mem::take(&mut j.pc.bosque) {
        Fora => return false,
        Permissao => {
            if outra {
                c.visita_bosque.proxima = Some((CenaBosque::Portao, 16));
                c.trecho(&s.portao[16..])
            } else {
                c.visita_bosque.proxima = Some((CenaBosque::Portao, 5));
                c.trecho(&s.portao[5..16])
            }
        }
        Pedra => {
            let f = &duelo_bosque(86, 113).unwrap().falas;
            // 241880 contém 0126 e 0868. O segundo ramo volta a 01F8.
            let ramo = if outra { 22usize..24 } else { 2..5 };
            c.visita_bosque.proxima = Some((CenaBosque::Meteoro, ramo.start as u8));
            for i in ramo.chain(5..13) {
                let autor = if matches!(i, 4 | 7 | 23) { 254 } else { f[i].ator };
                c.falas.push_back((autor, f[i].texto.clone()));
            }
            j.pc.bosque = Combate(86);
        }
        Combate(a) => {
            c.visita_bosque.atual = None;
            let b = s.duelos.iter().find(|b| b.ator.area == a).unwrap();
            j.modo = crate::jogo::Modo::Atlas;
            if c.local == Some(a) && !c.flags.contains(&b.flag) {
                c.mudar(b.flag, 1);
                let n = b.ator;
                j.desafiar(
                    Npc {
                        id: n.id,
                        p: n.p,
                        ang: n.ang,
                        combate: true,
                        pv: b.ficha.pv,
                        bits: b.ficha.bits,
                    },
                    a,
                )
            }
            return true;
        }
        Maquina => {
            if outra || k.nova(VOLTAR) {
                j.modo = crate::jogo::Modo::Atlas;
                return true;
            }
            let msg = if j.f.dinheiro < s.preco {
                "Não há Bits suficientes."
            } else {
                let (item, texto) = match c.sorteio(100) {
                    0..=29 => (38, "Saiu um pedaço de carne!"),
                    30..=59 => (0, "Saiu um recuperador de PV!"),
                    60..=79 => (68, "Saiu carne estragada!"),
                    _ => (4, "Saiu um recuperador de PM!"),
                };
                if crate::bolsa::receber(&mut j.f, item, 1) {
                    j.f.dinheiro -= s.preco;
                    texto
                } else {
                    "Não há espaço na bolsa."
                }
            };
            j.dizer("Máquina surpresa", msg);
            return true;
        }
        Jornal(_) | JornalEscolha(_) => unreachable!(),
    }
    crate::original::continuacao(j)
}
pub fn jornal(t: &mut crate::tela::Tela, j: &crate::jogo::Jogo) -> bool {
    use crate::tela::*;
    let i = match j.pc.bosque {
        EventoBosque::Jornal(i) | EventoBosque::JornalEscolha(i) => i,
        _ => return false,
    };
    if j.pc.tempo_fala < 0. { return true; }
    let e = &dados().bosque.edicoes[i - 1];
    t.caixa(0, 0, 1280, 720, 0, INK, 148);
    t.painel(219, 106, 842, 508);
    t.texto(266, 158, "JORNAL DE SHELLMON", 24, MINT);
    t.caixa(846, 137, 169, 42, 18, NAVY, 256);
    t.centro(930, 158, &format!("EDIÇÃO  {i:02} / 08"), 18, SUN);
    t.caixa(241, 203, 798, 314, 12, 0xfff3d6, 256);
    t.texto(278, 257, &e.titulo, 36, INK);
    t.caixa(279, 296, 723, 3, 0, 0x237476, 256);
    t.caixa(279, 302, 723, 1, 0, 0x237476, 256);
    let mut linha = String::new();
    let mut y = 346;
    for palavra in j.fala.split_whitespace() {
        if linha.chars().count() + palavra.chars().count() > 49 {
            t.texto(278, y, &linha, 24, NAVY);
            linha.clear();
            y += 37;
        }
        linha.push_str(palavra);
        linha.push(' ');
    }
    t.texto(278, y, &linha, 24, NAVY);
    if matches!(j.pc.bosque, EventoBosque::JornalEscolha(_)) {
        let opcoes = opcoes_jornal(i);
        for (n, &opcao) in opcoes.iter().enumerate() {
            let x = centro_jornal(n, opcoes.len());
            let ativo = n == j.escolha;
            t.caixa(x - 113, 537, 226, 51, 10, if ativo { SUN } else { NAVY }, 256);
            t.centro(x, 563, opcao.texto(), 23, if ativo { INK } else { WHITE });
        }
        return true;
    }
    if i > 1 { t.texto(267, 563, "<   Anterior", 19, LIGHT); }
    for n in 1..=8 {
        let cor = if n == i {
            SUN
        } else if j.f.campanha.disponivel(n) {
            MINT
        } else {
            0x34536c
        };
        t.caixa(
            464 + n as i32 * 21,
            557,
            if n == i { 16 } else { 11 },
            11,
            5,
            cor,
            256,
        )
    }
    if i < 8 && (i + 1..=8).any(|n| j.f.campanha.disponivel(n)) {
        t.texto(689, 563, "Próxima   >", 19, LIGHT);
    }
    t.texto(855, 563, "X   Ler    C   Fechar", 19, WHITE);
    true
}
pub fn mural(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera) {
    let (x, y) = cam.tela((672., 296.));
    if x < -140. || x > 1420. || y < -50. || y > 900. {
        return;
    }
    let z = cam.zoom;
    let mut r = |a: f32, b: f32, w: f32, h: f32, cor| {
        t.caixa(
            (x + a * z) as i32,
            (y + b * z) as i32,
            (w * z) as i32,
            (h * z) as i32,
            2,
            cor,
            256,
        )
    };
    for u in [-15., 11.] {
        r(u, -17., 4., 17., 0x553738)
    }
    r(-21., -32., 42., 26., 0x553738);
    r(-19., -30., 38., 22., 0x27646c);
    r(-23., -34., 46., 4., 0xa44e31);
    r(-22., -35., 44., 2., 0xf2aa50);
    for u in [-16., 1.] {
        r(u, -27., 15., 16., 0xffefc6);
        r(u + 2., -25., 10., 3., 0xc66440);
        for d in 0..3 {
            r(u + 2., -20. + d as f32 * 3., 9., 1., 0x785d54)
        }
    }
}
