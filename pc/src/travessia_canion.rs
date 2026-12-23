// O roteiro de GCAN usa espera de 1/20 s. Uma ação de abertura esconde
// a fala já carregada. Uma ação de saída só consome a fala ao terminar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcaoCanion {
    Aviso,
    Recuo(u8),
    Procurar,
    Caminhar,
    Trilha,
    Desabar,
    Fundo(bool),
    Virar,
    Passagem,
    Reunir,
    Saltar,
    Responder,
    Correr,
    Retirar,
    Restaurar,
    Giro,
    Cabine(usize, usize),
    Buscar,
    Ninho,
    Ouvir,
    Surgir,
    Pousar,
    Anunciar,
    Voar,
    Intimar,
    Espiar,
    Portao(bool),
    Formar(u8),
    Dispersar(u8),
    Sala,
    Sincronizar,
    FugirSala,
    Fumaca,
    Revelar,
    Escapar,
    Perseguir,
    RecuarCabine,
    Travada,
    Grito,
    Escuta(u8),
    Perguntar,
    Agradecer,
    PartidaShellmon,
    Mar(AcaoMar),
    Mina(AcaoMina),
}
#[derive(Clone, Copy, Debug)]
pub struct MovimentoCanion {
    pub acao: AcaoCanion,
    pub q: f32,
    pub abertura: bool,
}
impl MovimentoCanion {
    fn duracao(&self) -> f32 {
        use AcaoCanion::*;
        match self.acao {
            Aviso => 15.,
            Recuo(cel) => match cel {
                51 => 8.,
                52 => 14.,
                _ => 19.,
            },
            Procurar => 25.,
            Caminhar => 64.,
            Trilha => 183.,
            Desabar => 48.,
            Fundo(voa) => {
                if voa {
                    20.
                } else {
                    80.
                }
            }
            Virar => 35.,
            Passagem => 30.,
            Reunir => 42.,
            Saltar => 61.,
            Responder => 15.,
            Correr => 62.,
            Retirar => 25.,
            Restaurar => 10.,
            Giro => 5.,
            Cabine(48, 1) => 8.,
            Cabine(..) => 10.,
            Buscar => 221.,
            Ninho => 35.,
            Ouvir => 25.,
            Surgir => 114.,
            Pousar => 60.,
            Anunciar => 63.,
            Voar => 40.,
            Intimar | Espiar | Perguntar | Agradecer => 15.,
            Portao(true) => 88.,
            Portao(false) => 119.,
            Formar(n) | Dispersar(n) => {
                let fuga = matches!(self.acao, Dispersar(_));
                let fim = *tempos_formacao(n, fuga).iter().max().unwrap();
                f32::from(fim) + if fuga { 11. } else { 10. }
            }
            Sala => 45.,
            Sincronizar => 1.,
            FugirSala => 78.,
            Fumaca => 125.,
            Revelar => 50.,
            Escapar => 10.,
            Perseguir => 33.,
            RecuarCabine => 12.,
            Travada => 20.,
            Grito => 1.,
            Escuta(1 | 7) => 25.,
            Escuta(_) => 10.,
            PartidaShellmon => 80.,
            Mar(a) => a.ciclos(),
            Mina(a) => a.ciclos(),
        }
    }

    // Disparar cada marca uma única vez, mesmo com quadros longos.
    fn sons(&self, ate: f32, parceiro: u32, mut tocar: impl FnMut(u8)) {
        use AcaoCanion::*;
        // O impacto pode cair entre dois passos dentro do mesmo quadro.
        // Ordenar por instante e manter as duas vozes simultâneas do bando.
        let mut eventos = Vec::new();
        let mut som = |q: f32, slot: u8| {
            if self.q + 0.0001 < q && q <= ate + 0.0001 {
                eventos.push((q, slot));
            }
        };
        let passos = |q: f32,
                      fim: f32,
                      periodo: f32,
                      primeiro: f32,
                      segundo: f32,
                      slot: u8,
                      som: &mut dyn FnMut(f32, u8)| {
            let mut inicio = q;
            while inicio < fim {
                for marco in [primeiro, segundo] {
                    if inicio + marco <= fim {
                        som(inicio + marco, slot);
                    }
                }
                inicio += periodo;
            }
        };
        match self.acao {
            Aviso | Desabar => {
                for q in [9., 14., 19.] {
                    som(q, 18);
                }
                if self.acao == Desabar {
                    som(43., 27);
                }
            }
            Recuo(_) => passos(0., self.duracao(), 12., 2., 8., 18, &mut som),
            Caminhar | Reunir => passos(0., 42., 20., 3., 13., 18, &mut som),
            Trilha => passos(0., 143., 20., 3., 13., 18, &mut som),
            Fundo(false) => {
                for (anim, t) in [(43, 0.), (44, 40.)] {
                    for (q, slot) in crate::atores::sons_queda(parceiro, anim) {
                        let q = f32::from(q);
                        if q < 40. {
                            som(t + q.max(0.001), slot);
                        }
                    }
                }
            }
            Saltar => {
                som(10., 28);
                som(32., 15);
                for fim in [40., 51.] {
                    passos(10., fim, 12., 3., 9., 26, &mut som);
                }
                som(61., 32);
            }
            Correr => {
                for fim in [24., 62.] {
                    passos(0., fim, 12., 3., 9., 26, &mut som);
                }
            }
            Retirar => passos(0., 25., 20., 2., 12., 10, &mut som),
            Cabine(..) => som(self.duracao(), 30),
            Buscar => {
                for (a, b) in [(20., 43.), (63., 89.), (109., 138.), (158., 201.)] {
                    passos(a, b, 20., 3., 13., 18, &mut som);
                }
            }
            Ouvir => som(5., 33),
            Anunciar => {
                passos(29., 58., 20., 3., 13., 18, &mut som);
                som(63., 12);
            }
            Voar => som(7., 9),
            Formar(n) | Dispersar(n) => {
                let fuga = matches!(self.acao, Dispersar(_));
                let inicio = if fuga { 1. } else { 0. };
                for fim in tempos_formacao(n, fuga) {
                    passos(inicio, inicio + f32::from(fim), 12., 3., 9., 26, &mut som);
                }
            }
            Portao(entrou) => {
                som(3., 26);
                som(60., 26);
                passos(40., 57., 12., 2., 8., 18, &mut som);
                let (a, b, n) = if entrou {
                    (61., 71., 17)
                } else {
                    (111., 111., 8)
                };
                passos(
                    a,
                    if entrou { 71. } else { 119. },
                    12.,
                    2.,
                    8.,
                    18,
                    &mut som,
                );
                for (de, total) in [(40., 17), (b, n)] {
                    for (q, slot) in crate::atores::sons_corrida(parceiro, total) {
                        som(de + f32::from(q), slot);
                    }
                }
                if !entrou {
                    som(61., 57);
                    som(101., 58);
                }
            }
            FugirSala => {
                for fim in [78., 59.] {
                    passos(0., fim, 12., 3., 9., 26, &mut som);
                }
            }
            Fumaca => {
                som(26., 61);
                som(30., 59);
            }
            Revelar => som(50., 32),
            Escapar => som(0.001, 30),
            Perseguir => {
                passos(0., 33., 12., 2., 8., 18, &mut som);
                for (q, slot) in crate::atores::sons_corrida(parceiro, 33) {
                    som(f32::from(q).max(0.001), slot);
                }
            }
            RecuarCabine => som(3., 18),
            Grito => som(0.001, 60),
            Escuta(6 | 10) => som(10., 32),
            Mar(a) => a.sons(parceiro, &mut som),
            Mina(a) => a.sons(&mut som),
            PartidaShellmon => {
                passos(0., 80., 20., 6., 17., 16, &mut som);
                som(80., 12);
            }
            _ => {}
        }
        eventos.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, slot) in eventos {
            tocar(slot);
        }
    }
}

// A consulta ao roteiro é feita depois de carregar cada fala. As esperas
// marcadas como abertura não consomem a página quando acabam.
pub fn abrir_plano_canion(j: &mut crate::jogo::Jogo) {
    use AcaoCanion as A;
    use CenaCanion::*;
    let acao = match j.f.campanha.fala_canion() {
        Some((Perigo(_), 0)) => A::Aviso,
        Some((Ponte, 0)) => A::Procurar,
        Some((Queda, 0)) => A::Trilha,
        Some((Chao(voa), 0)) => A::Fundo(voa),
        Some((Bando, 0)) => A::Passagem,
        Some((Bando, 11)) => A::Correr,
        Some((Ninho, 0)) => A::Buscar,
        Some((Ninho, 3)) => A::Pousar,
        Some((Elevador, 0)) => A::Giro,
        Some((Formacao(n), 1)) => A::Dispersar(n),
        Some((Fortaleza, 0)) => A::Sala,
        Some((Fortaleza, 5)) => A::Sincronizar,
        Some((CabineOgro, 2)) => A::Travada,
        Some((Voz, 0)) => A::Grito,
        Some((ConviteMar, 0 | 12)) => A::Mar(AcaoMar::Praia),
        Some((Desembarque, 0)) => A::Mar(AcaoMar::Descer),
        Some((Atracar, 0)) => A::Mar(AcaoMar::Atracar),
        Some((NovaFortaleza, 16)) => A::Sincronizar,
        Some((Tunel, 0)) => A::Mina(AcaoMina::Formar),
        Some((Tunel, 6)) => A::Mina(AcaoMina::Cair),
        Some((Resgate, 0)) => A::Mar(AcaoMar::Encarar),
        Some((CaisVila, 0 | 3)) if j.f.campanha.etapa(83) == 1 => A::Mar(AcaoMar::Cais),
        _ => return,
    };
    j.pc.cena_canion = Some(MovimentoCanion {
        acao,
        q: 0.,
        abertura: !matches!(acao, A::Dispersar(_) | A::Mar(AcaoMar::Atracar)),
    });
}

fn concluir_passo_canion(j: &mut crate::jogo::Jogo, m: MovimentoCanion, s: &mut crate::som::Som) {
    use crate::jogo::Modo;
    use AcaoCanion::*;
    let area = j.pc.posicao.map(|p| p.0).or(j.explorando).unwrap_or(0);
    match m.acao {
        Recuo(cel) => {
            let alvo = match cel {
                51 => (325.158, 171.424),
                52 => (279.96, 137.37),
                _ => (403.015, 179.599),
            };
            j.pc.retomada_canion = Some((36, alvo, None));
        }
        Caminhar => j.pc.retomada_canion = Some((36, (408.408, 103.036), Some((386.177, 118.289)))),
        Trilha => {
            j.pc.retomada_canion = Some((43, (110.768, 92.459), Some((147.027, 101.97))));
            if m.abertura {
                s.efeito(31);
            }
        }
        Buscar => j.pc.retomada_canion = Some((129, (234.549, 292.884), Some((162.398, 304.013)))),
        Reunir => j.pc.retomada_canion = Some((area, (581.708, 122.189), Some((581.485, 148.374)))),
        Formar(_) => {
            if !duelo_formacao(j) {
                j.modo = Modo::Atlas;
            }
            return;
        }
        Mina(AcaoMina::Recuar) => j.pc.retomada_canion = Some((23, RECUO_MINA, None)),
        Mina(AcaoMina::Retomar) => {
            j.pc.retomada_canion = Some((25, CONFRONTO_MINA, Some(PARCEIRO_MINA)))
        }
        Mar(AcaoMar::Praia) => j.f.campanha.apresentar_whamon(),
        Mar(AcaoMar::Cais) => {
            j.f.campanha.apresentar_whamon();
            j.f.campanha.mudar(83, 2);
        }
        Mar(AcaoMar::Descer) => {
            j.pc.retomada_canion = Some((142, (482.050, 235.672), Some((455.134, 278.698))))
        }
        Mar(AcaoMar::RecuoCais) => {
            j.pc.retomada_canion = Some((204, (572.123, 257.492), Some((527.392, 259.715))))
        }
        RecuarCabine => j.pc.retomada_canion = Some((48, (408.128, 95.905), None)),
        Portao(false) => {
            j.pc.retomada_canion = Some((40, (357.824, 345.405), Some((364.144, 359.934))))
        }
        Perseguir => {
            j.pc.retomada_canion = Some((48, (420.293, 118.659), Some((376.023, 118.981))))
        }
        Cabine(destino, entrada) => {
            j.f.campanha.concluir_elevador(destino, entrada);
            j.modo = Modo::Atlas;
            return;
        }
        Surgir => {
            if !duelo_ninho(j) {
                j.modo = Modo::Atlas;
            }
            return;
        }
        _ => {}
    }
    if !m.abertura && !crate::original::continuacao(j) {
        j.modo = Modo::Atlas;
    }
}

pub fn animar_canion(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    use AcaoCanion as A;
    use CenaCanion::*;
    if matches!(j.f.campanha.fala_canion(), Some((Tunel, 7..=17)))
        || matches!(
            j.pc.cena_canion,
            Some(MovimentoCanion {
                acao: A::Mina(AcaoMina::Espanto),
                ..
            })
        )
    {
        j.pc.tempo_ogro = (j.pc.tempo_ogro + dt.max(0.) * 20.) % 16.;
    }
    if let Some(mut m) = j.pc.cena_canion {
        let proxima = (m.q + dt.max(0.) * 20.).min(m.duracao());
        m.sons(proxima, j.f.amigo, |n| s.efeito(n));
        if proxima + 0.0002 >= m.duracao() {
            j.pc.cena_canion = None;
            concluir_passo_canion(j, m, s);
        } else {
            m.q = proxima;
            j.pc.cena_canion = Some(m);
        }
        return true;
    }
    let Some((cena, i)) = j.f.campanha.fala_canion() else {
        return false;
    };
    let atual = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    if matches!((cena, i), (Voz, 7) | (Shellmon, 9)) {
        for q in [17., 25.] {
            if atual < q && j.pc.tempo_fala * 20. >= q {
                s.efeito(18);
            }
        }
    }
    if matches!((cena, i), (Ninho, 0 | 12 | 13)) {
        for q in [32., 40.] {
            if atual < q && j.pc.tempo_fala * 20. >= q {
                s.efeito(18);
            }
        }
    }
    if !k.nova(OK | CLICK | VOLTAR)
        && !(k.nova(COMPARAR) && matches!(cena, Elevador | CabineOgro) && i == 1)
    {
        return false;
    }
    let acao = match (cena, i) {
        (Guarda, 1) => A::Intimar,
        (Guarda, 3) => A::Portao(true),
        (Guarda, 4) => A::Espiar,
        (Guarda, 11) => A::Portao(false),
        (Guarda, 16) => A::Restaurar,
        (Formacao(n), 0) => A::Formar(n),
        (Fortaleza, 2) => {
            s.efeito(32);
            A::Responder
        }
        (Fortaleza, 6) => A::FugirSala,
        (Fortaleza, 7) => A::Fumaca,
        (Fortaleza, 8) => A::Revelar,
        (Fortaleza, 9) => A::Escapar,
        (Fortaleza, 10) => A::Perseguir,
        (Fortaleza, 11) => A::Restaurar,
        (CabineOgro, 1) => {
            if let Some((area, entrada)) = destino_elevador(j, k) {
                if area == 48 {
                    s.efeito(29);
                }
                A::Cabine(area, entrada)
            } else if matches!(j.pc.canion, EventoCanion::Viagem(37, 3))
                && k.nova(VOLTAR | COMPARAR)
            {
                j.pc.canion = EventoCanion::Fora;
                A::RecuarCabine
            } else {
                return false;
            }
        }
        (Voz, 0..=10) => A::Escuta(i + 1),
        (Shellmon, 2) => A::Perguntar,
        (Shellmon, 8) => A::Agradecer,
        (Shellmon, 10) => A::PartidaShellmon,
        (ConviteMar, 0) => A::Mar(AcaoMar::Apresentacao),
        (ConviteMar, 8) => A::Mar(AcaoMar::Reagir),
        (ConviteMar, 14) | (Desembarque, 0) => A::Mar(AcaoMar::Recusa),
        (ConviteMar, 15) => A::Mar(AcaoMar::Embarcar),
        (ConviteMar, 16) => A::Mar(AcaoMar::Navegar),
        (NovaFortaleza, 0) => A::Mar(AcaoMar::Avancar),
        (NovaFortaleza, 2 | 9 | 10) => A::Mar(AcaoMar::Entreolhar),
        (NovaFortaleza, 3 | 5) => A::Mar(AcaoMar::Gesto),
        (NovaFortaleza, 11) => A::Mar(AcaoMar::Trocar),
        (NovaFortaleza, 12 | 14) | (Resgate, 1) => A::Mar(AcaoMar::Olhar),
        (NovaFortaleza, 17) if atual < 47. => A::Mar(AcaoMar::EsperarBando),
        (NovaFortaleza, 18) => {
            j.f.campanha.perseguir_ogremon();
            A::Mar(AcaoMar::CorrerAtras)
        }
        (Resgate, 2) => A::Mar(AcaoMar::Bloquear),
        (Resgate, 4) => A::Mar(AcaoMar::Cercar),
        (Resgate, 5) => A::Mar(AcaoMar::Render),
        (Resgate, 8) => A::Mar(AcaoMar::Driblar),
        (Resgate, 9) => A::Mar(AcaoMar::Submergir),
        (Pressentimento, 0) => A::Mina(AcaoMina::Olhar),
        (Pressentimento, 1) => A::Mina(AcaoMina::Recuar),
        (Tunel, 6) => {
            j.pc.tempo_ogro = 0.;
            A::Mina(AcaoMina::Espanto)
        }
        (Tunel, 12) => A::Mina(AcaoMina::Responder),
        (Tunel, 14) => A::Mina(AcaoMina::Chamar),
        (Tunel, 15) => A::Mina(AcaoMina::Avancar),
        (Tunel, 18) => A::Mina(AcaoMina::Aproximar),
        (Tunel, 20) => A::Mina(AcaoMina::Partir),
        (Tunel, 21) => {
            j.f.campanha.creditar_ogremon();
            A::Mina(AcaoMina::Retomar)
        }
        (Resgate, 20) => A::Mar(AcaoMar::Credito),
        (CaisVila, 4) if k.nova(VOLTAR) => {
            j.pc.canion = EventoCanion::Fora;
            A::Mar(AcaoMar::RecuoCais)
        }
        (Perigo(cel), 0) => A::Recuo(cel),
        (Ponte, 1) => A::Caminhar,
        (Tremor, 0) => A::Trilha,
        (Queda, 0) => {
            s.efeito(31);
            A::Desabar
        }
        (Chao(_), 1) => A::Virar,
        (Bando, 1) => A::Reunir,
        (Bando, 2) => {
            s.efeito(32);
            return false;
        }
        (Bando, 4) => A::Saltar,
        (Bando, 5) if j.f.campanha.penhasco() == 128 => A::Responder,
        (Bando, 11) => A::Retirar,
        (Bando, 12) => A::Restaurar,
        (Elevador, 1) => {
            let Some((area, entrada)) = destino_elevador(j, k) else {
                return false;
            };
            s.efeito(29);
            A::Cabine(area, entrada)
        }
        (Ninho, 0) => A::Ninho,
        (Ninho, 1) => A::Ouvir,
        (Ninho, 2) => A::Surgir,
        (Ninho, 15) => A::Anunciar,
        (Ninho, 16) => {
            j.f.campanha.creditar_birdramon();
            A::Voar
        }
        _ => return false,
    };
    j.pc.cena_canion = Some(MovimentoCanion {
        acao,
        q: if acao == A::Mar(AcaoMar::EsperarBando) {
            atual
        } else {
            0.
        },
        abertura: false,
    });
    true
}

// A posição dos pés identifica cada ocorrência após a ordenação por profundidade.
// O companheiro também pode ser Agumon, como dois membros do bando.
#[derive(Clone, Copy)]
struct AtorCanion {
    id: u32,
    pe: Pe,
    angulo: f32,
    movimento: bool,
    elevacao: f32,
    clipe: Option<(u8, f32)>,
}
impl AtorCanion {
    fn novo(id: u32, pe: Pe, angulo: f32) -> Self {
        Self {
            id,
            pe,
            angulo,
            movimento: false,
            elevacao: 0.,
            clipe: None,
        }
    }
    fn andando(mut self) -> Self {
        self.movimento = true;
        self
    }
    fn altura(mut self, y: f32) -> Self {
        self.elevacao = y;
        self
    }
    fn pose(mut self, anim: u8, q: f32) -> Self {
        self.clipe = Some((anim, q));
        self
    }
}
pub struct PlanoCanion {
    centro: Pe,
    zoom: f32,
    atores: Vec<AtorCanion>,
}
impl PlanoCanion {
    pub fn quadro(&self) -> (Pe, f32, Vec<(u32, Pe, f32, bool, f32)>) {
        (
            self.centro,
            self.zoom,
            self.atores
                .iter()
                .map(|a| (a.id, a.pe, a.angulo, a.movimento, a.elevacao))
                .collect(),
        )
    }
    pub fn pose(&self, id: u32, p: Pe) -> Option<(u8, f32)> {
        self.atores
            .iter()
            .find(|a| a.id == id && a.pe == p)
            .and_then(|a| a.clipe)
    }
}
fn olhar_gc(a: Pe, b: Pe) -> f32 {
    (b.0 - a.0).atan2((b.1 - a.1) / 0.6)
}
fn interpolar_gc(a: Pe, b: Pe, f: f32) -> Pe {
    let u = f.clamp(0., 1.);
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

pub fn quadro_canion(j: &crate::jogo::Jogo, area: usize, t: Pe, p: Pe) -> Option<PlanoCanion> {
    if j.modo != crate::jogo::Modo::Conversa || !j.f.original {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_canion()?;
    let i = i as usize;
    let tempo = j.pc.tempo_fala * 20.;
    let m = j.pc.cena_canion;
    let id = j.f.amigo;
    use CenaCanion::*;
    Some(match cena {
        ConviteMar | Desembarque | NovaFortaleza | Resgate | CaisVila | Atracar | VoltaMar => {
            palco_whamon(j, cena, area, i as u8, m, tempo, t, p, id)
        }
        Tunel if area == 25 => palco_mina(i as u8, m, tempo, j.pc.tempo_ogro, t, p, id),
        Pressentimento if area == 23 => palco_recuo_mina(i as u8, m, t, p, id),
        Voz | Shellmon => palco_shellmon(cena, i as u8, m, tempo, t, id),
        Formacao(n) => palco_formacao(n, m, t, p, id),
        Guarda => palco_guarda(i as u8, m, tempo, t, p, id),
        Fortaleza => palco_fortaleza(i as u8, m, tempo, t, p, id),
        CabineOgro => palco_cabine(area, m, t, p, id),
        Ninho if area == 129 => palco_ninho(i, m, tempo, t, p, id),
        Bando if matches!(area, 43 | 128) => palco_bando(area, i, m, tempo, t, p, id),
        Perigo(_) | Ponte | Tremor | Queda | Chao(_) => palco_ponte(cena, i, m, tempo, t, p, id),
        Elevador => PlanoCanion {
            centro: t,
            zoom: 2.45,
            atores: vec![
                AtorCanion::novo(0, t, std::f32::consts::PI),
                AtorCanion::novo(id, p, olhar_gc(p, t)),
            ],
        },
        _ => return None,
    })
}

fn palco_ninho(
    i: usize,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    use AcaoCanion::*;
    let (acao, q) = m.map_or((None, tempo), |m| (Some(m.acao), m.q));
    let caminho = [
        t,
        (173.244, 250.750),
        (114.448, 274.423),
        (162.398, 304.013),
        (234.549, 292.884),
    ];
    let atras = [p, (196.938, 285.294), caminho[1], caminho[2], caminho[3]];
    let (mut rapaz, mut parceiro) = (caminho[4], atras[4]);
    if acao == Some(Buscar) {
        let tempos = [(20., 43.), (63., 89.), (109., 138.), (158., 201.)];
        let k = tempos.iter().position(|&(_, fim)| q < fim).unwrap_or(3);
        let (inicio, fim) = tempos[k];
        let fracao = (q - inicio) / (fim - inicio);
        rapaz = interpolar_gc(caminho[k], caminho[k + 1], fracao);
        parceiro = interpolar_gc(atras[k], atras[k + 1], fracao);
        let mut fd = AtorCanion::novo(0, rapaz, olhar_gc(caminho[k], caminho[k + 1]));
        let mut fc = AtorCanion::novo(id, parceiro, olhar_gc(atras[k], atras[k + 1]));
        if (inicio..fim).contains(&q) {
            fd = fd.pose(2, q - inicio);
            fc = fc.andando();
        }
        return PlanoCanion {
            centro: rapaz,
            zoom: 2.5,
            atores: vec![fd, fc],
        };
    }
    let entrada = (93.066, 152.324);
    // O ninho é pequeno para as asas abertas da versão de PC. Usar o
    // fundo do ninho para Birdramon e manter livres as duas bordas.
    // O encontro, a retomada e o disparo da luta continuam no ponto do disco.
    let chegada = (171.100, 240.597);
    let embarque = (142.811, 237.904);
    let lado = (210.998, 313.366);
    let apoio = (70.097, 309.031);
    let orla = (93.398, 321.013);
    if i >= 3 || acao == Some(Surgir) {
        let u = if acao == Some(Surgir) {
            (q - 20.) / 54.
        } else {
            1.
        };
        parceiro = interpolar_gc(parceiro, orla, u);
    }
    let mut ave = chegada;
    let mut centro = (185., 308.);
    let mut clipe = None;
    let mut passo = None;
    let visivel = i >= 3 || acao == Some(Surgir);
    match acao {
        Some(Surgir) => {
            ave = interpolar_gc(entrada, chegada, (q - 20.) / 54.);
            let alvo = (73.537, 295.064);
            centro = if q < 20. {
                interpolar_gc(centro, entrada, (q - 10.) / 10.)
            } else if q < 74. {
                ave
            } else {
                interpolar_gc(ave, alvo, (q - 74.) / 20.)
            };
            if (20. ..74.).contains(&q) {
                clipe = Some((4, q - 20.));
            }
        }
        Some(Pousar) if q >= 20. => clipe = Some((28, q - 20.)),
        Some(Anunciar) => {
            ave = interpolar_gc(chegada, embarque, q / 8.);
            if q < 8. {
                clipe = Some((2, q));
            }
            centro = interpolar_gc(centro, (embarque.0, 310.), (q - 8.) / 20.);
            rapaz = interpolar_gc(rapaz, lado, (q - 29.) / 29.);
            parceiro = interpolar_gc(parceiro, apoio, (q - 29.) / 29.);
            if (29. ..58.).contains(&q) {
                passo = Some(q - 29.);
            }
        }
        _ if i == 16 => {
            (ave, rapaz, parceiro) = (embarque, lado, apoio);
            centro = (embarque.0, 310.);
            if acao == Some(Voar) {
                // O movimento da raiz já está no #29. Acompanhar a subida só
                // com a câmera para que as pontas das asas fiquem no quadro.
                centro.1 -= 70. * (q / 20.).clamp(0., 1.);
                clipe = Some((29, q));
            }
        }
        _ => {}
    }
    let mut fd = AtorCanion::novo(
        0,
        rapaz,
        olhar_gc(rapaz, if visivel { ave } else { parceiro }),
    );
    let mut fc = AtorCanion::novo(
        id,
        parceiro,
        olhar_gc(parceiro, if visivel { ave } else { rapaz }),
    );
    if acao == Some(Surgir) && (20. ..74.).contains(&q) {
        fc.angulo = olhar_gc(atras[4], orla);
        fc = fc.andando();
    }
    if let Some(passo) = passo {
        fd.angulo = olhar_gc(caminho[4], lado);
        fc.angulo = olhar_gc(orla, apoio);
        fd = fd.pose(2, passo);
        fc = fc.andando();
    } else {
        fd = match acao {
            Some(Ouvir) => fd.pose(24, q),
            Some(Ninho) if q >= 20. => fd.pose(19, q - 20.),
            Some(Ninho) => fd.pose(16, tempo + q),
            Some(Surgir) => fd.pose(24, 25. + q),
            _ => match i {
                0 | 12 | 13 => fd.pose(16, tempo),
                1 | 14 | 15 => fd.pose(19, tempo + 15.),
                2 => fd.pose(24, tempo + 25.),
                6 => fd.pose(20, tempo),
                _ => fd,
            },
        }
    }
    let mut atores = vec![fd, fc];
    if visivel {
        let direcao = match clipe {
            Some((4, _)) => olhar_gc(entrada, chegada),
            Some((2, _)) => olhar_gc(chegada, embarque),
            _ => olhar_gc(ave, rapaz),
        };
        let mut bird = AtorCanion::novo(143, ave, direcao);
        if let Some((a, f)) = clipe {
            bird = bird.pose(a, f);
        }
        atores.push(bird);
    }
    PlanoCanion {
        centro,
        zoom: 2.5,
        atores,
    }
}

#[cfg(test)]
mod testes_travessia_canion {
    use super::*;
    use AcaoCanion::*;
    #[test]
    fn canion_sons_uma_vez_por_cruzamento() {
        for acao in [
            Formar(5),
            Dispersar(7),
            Portao(true),
            Portao(false),
            Fumaca,
            Revelar,
            Perseguir,
            PartidaShellmon,
            Correr,
            Saltar,
            Fundo(false),
            Caminhar,
            Trilha,
            Desabar,
            Buscar,
            Anunciar,
            Voar,
        ] {
            let mut referencia = vec![];
            for passo in [0.25, 0.6666667, 1., 2.35, 4.5, 260.] {
                let mut m = MovimentoCanion {
                    acao,
                    q: 0.,
                    abertura: false,
                };
                let mut sons = vec![];
                while m.q < m.duracao() {
                    let proximo = (m.q + passo).min(m.duracao());
                    m.sons(proximo, 3, |id| sons.push(id));
                    m.q = proximo;
                }
                assert!(!sons.is_empty());
                if referencia.is_empty() {
                    referencia = sons.clone();
                }
                assert_eq!(sons, referencia, "{acao:?} a {passo}");
            }
        }
    }
    #[test]
    fn canion_falas_mantem_os_tres_rostos_separados() {
        let t = (195., 276.);
        let p = (251., 282.);
        for (cena, i) in [(CenaCanion::Ponte, 2), (CenaCanion::Tremor, 1)] {
            let plano = palco_ponte(cena, i, None, 0., t, p, 5);
            let a = plano.atores[0].pe;
            let b = plano.atores[1].pe;
            assert!((b.0 - a.0).abs() >= 67.9);
        }
        for i in 3..=16 {
            let plano = palco_ninho(i, None, 0., t, p, 5);
            let a = plano.atores[0].pe;
            let b = plano.atores[1].pe;
            let c = plano.atores[2].pe;
            assert!(a.0 - b.0 > 125. && c.0 > b.0 + 62. && a.0 > c.0 + 60.);
            assert!(c.1 < b.1 - 60.);
        }
    }
    #[test]
    fn canion_birdramon_so_aparece_depois_do_ruido() {
        let plano = |i, m| palco_ninho(i, m, 0., (195., 276.), (251., 282.), 3);
        for i in 0..3 {
            assert_eq!(plano(i, None).atores.len(), 2);
        }
        for (acao, i, q, pose) in [
            (Surgir, 2, 36., (4, 16.)),
            (Pousar, 3, 42., (28, 22.)),
            (Voar, 16, 32., (29, 32.)),
        ] {
            let a = plano(
                i,
                Some(MovimentoCanion {
                    acao,
                    q,
                    abertura: false,
                }),
            );
            assert_eq!(a.atores.len(), 3);
            let ave = a.atores[2];
            assert_eq!(a.pose(143, ave.pe), Some(pose));
        }
    }
}
fn palco_ponte(
    c: CenaCanion,
    i: usize,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: (f32, f32),
    p: (f32, f32),
    id: u32,
) -> PlanoCanion {
    use AcaoCanion as A;
    use CenaCanion::*;
    let (acao, q) = m.map_or((None, 0.), |s| (Some(s.acao), s.q.max(0.)));
    let relogio = tempo.max(0.);
    let perto = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1) < 0.6;
    let enquadrar = |a: (f32, f32), b: (f32, f32), zoom: f32| {
        let meio = interpolar_gc(a, b, 0.45);
        PlanoCanion {
            centro: (meio.0, meio.1 + 24.),
            zoom,
            atores: Vec::with_capacity(2),
        }
    };
    match c {
        Perigo(cel) => {
            let (fim, duracao) = match cel {
                51 => ((325.158, 171.424), 8.),
                52 => ((279.960, 137.370), 14.),
                // FD52 acaba antes da câmera 0050 0AFD.
                _ => ((403.015, 179.599), 9.),
            };
            let recuo = matches!(acao, Some(A::Recuo(_)));
            let pe = if recuo {
                interpolar_gc(t, fim, q / duracao)
            } else {
                t
            };
            let ator = if recuo {
                let a = AtorCanion::novo(0, pe, olhar_gc(t, fim));
                if q < duracao && !perto(t, fim) {
                    a.pose(3, q)
                } else {
                    a
                }
            } else {
                let f = if matches!(acao, Some(A::Aviso)) {
                    q
                } else {
                    15. + relogio
                };
                AtorCanion::novo(0, pe, 2.615).pose(15, f.min(26.))
            };
            let mut plano = enquadrar(pe, p, 3.18);
            plano.atores.push(ator);
            plano.atores.push(AtorCanion::novo(id, p, olhar_gc(p, pe)));
            plano
        }
        Ponte => {
            // 125686. A marcha do parceiro começa vinte ciclos mais tarde.
            let fim = (408.408, 103.036);
            // Os pés do roteiro continuam como ponto de retomada no mapa.
            // Projetar o parceiro um pouco atrás para não cobrir o treinador.
            let r = crate::colisao::distancia_parceiro(id).clamp(36., 76.);
            let apoio = (fim.0 - r, fim.1 + r * 0.6);
            let marcha = matches!(acao, Some(A::Caminhar));
            let f = if marcha {
                q
            } else if i >= 2 {
                64.
            } else {
                0.
            };
            let a = interpolar_gc(t, fim, f / 64.);
            let b = interpolar_gc(p, apoio, (f - 20.) / 44.);
            let mut plano = enquadrar(a, b, 3.20);
            let mut treinador = AtorCanion::novo(0, a, 2.615);
            if marcha && f < 64. && !perto(t, fim) {
                treinador = AtorCanion::novo(0, a, olhar_gc(t, fim)).pose(2, f);
            } else if i == 0 {
                let gesto = if matches!(acao, Some(A::Procurar)) {
                    q - 10.
                } else {
                    15. + relogio
                };
                if gesto >= 0. {
                    treinador = treinador.pose(24, gesto.min(30.));
                }
            }
            let parceiro = if marcha && (20.0..64.).contains(&f) && !perto(p, apoio) {
                AtorCanion::novo(id, b, olhar_gc(p, apoio)).andando()
            } else {
                AtorCanion::novo(id, b, olhar_gc(b, a))
            };
            plano.atores.extend([treinador, parceiro]);
            plano
        }
        Tremor | Queda => {
            // GCAN08_1 139686 e 139888. Os mesmos destinos antes da
            // reação e do desabamento. Os 143 ciclos de marcha separam
            // o primeiro trecho curto, o avanço ao norte e a curva oeste.
            let u = (222.971, 155.226);
            let v = (219.229, 68.069);
            let fim = (110.768, 92.459);
            let folga = crate::colisao::distancia_parceiro(id).clamp(42., 76.);
            let apoio = (fim.0 + folga, 101.970);
            let trilha = matches!(acao, Some(A::Trilha));
            let f = if trilha {
                q
            } else if c == Queda || i > 0 {
                183.
            } else {
                0.
            };
            let trecho = |origem, destino, ciclo: f32| {
                if perto(origem, destino) {
                    (destino, destino)
                } else if ciclo < 28. {
                    (interpolar_gc(origem, u, ciclo / 28.), u)
                } else if ciclo < 96. {
                    (interpolar_gc(u, v, (ciclo - 28.) / 68.), v)
                } else {
                    (interpolar_gc(v, destino, (ciclo - 96.) / 47.), destino)
                }
            };
            let (a, rumo) = trecho(t, fim, f);
            let (b, segue) = trecho(p, apoio, f - 20.);
            let mut plano = enquadrar(a, b, 3.23);
            // Após a queda a caixa de sistema permanece sobre o penhasco
            // vazio. Não desenhar a dupla novamente no nível superior.
            if c == Queda && i >= 1 && !matches!(acao, Some(A::Desabar)) {
                return plano;
            }
            if matches!(acao, Some(A::Desabar)) {
                let gesto = if q < 40. {
                    (15, q.min(26.))
                } else {
                    (26, q - 40.)
                };
                // Eixo Y de mundo positivo para baixo. Cada passo de 1000
                // unidades equivale a cerca de 86 px junto à borda.
                if q < 48. {
                    plano.atores.push(
                        AtorCanion::novo(0, fim, olhar_gc(fim, apoio))
                            .pose(gesto.0, gesto.1)
                            .altura(-86. * (q - 43.).max(0.)),
                    );
                }
                if q < 47. {
                    plano.atores.push(
                        AtorCanion::novo(id, apoio, olhar_gc(apoio, fim))
                            .altura(-86. * (q - 42.).max(0.)),
                    );
                }
                return plano;
            }
            let marcha = trilha && f < 143. && !perto(t, fim);
            let ang = if f >= 183. {
                -1.687
            } else if f >= 163. {
                olhar_gc(a, b)
            } else if f >= 143. {
                olhar_gc(v, fim)
            } else {
                olhar_gc(a, rumo)
            };
            let mut treinador = AtorCanion::novo(0, a, ang);
            if marcha {
                treinador = treinador.pose(2, f);
            }
            let parceiro = if trilha && (20.0..163.).contains(&f) && !perto(p, apoio) {
                AtorCanion::novo(id, b, olhar_gc(b, segue)).andando()
            } else {
                AtorCanion::novo(id, b, olhar_gc(b, a))
            };
            plano.atores.extend([treinador, parceiro]);
            plano
        }
        Chao(voa) => {
            // GCAN07, entrada 1. Separar os pés no piso livre ao lado do
            // jogador para o parceiro grande não ocultar BOYS #18 e #19.
            let b = if (p.0 - t.0).abs() < 46. {
                (t.0 + if p.0 > t.0 { 50. } else { -50. }, t.1 - 4.)
            } else {
                p
            };
            let mut plano = enquadrar(t, b, 3.18);
            let fundo = matches!(acao, Some(A::Fundo(_)));
            let virar = matches!(acao, Some(A::Virar));
            let frente = -2.599;
            let ang = if (voa && i < 5 && (virar || i >= 2)) || (!voa && i == 2) {
                olhar_gc(t, b)
            } else {
                frente
            };
            let mut treinador = AtorCanion::novo(0, t, ang);
            if fundo {
                treinador = treinador.pose(18, 0.);
            } else if virar {
                if q >= 20. {
                    treinador = treinador.pose(19, q - 20.);
                }
            } else if i == 0 {
                treinador = treinador.pose(18, relogio.min(26.));
            } else if i == 2 {
                treinador = treinador.pose(19, (15. + relogio).min(60.));
            }
            let mut parceiro = AtorCanion::novo(id, b, olhar_gc(b, t));
            if fundo && !voa {
                parceiro = if q < 40. {
                    parceiro.pose(43, q)
                } else {
                    parceiro.pose(44, q - 40.)
                };
            }
            plano.atores.extend([treinador, parceiro]);
            plano
        }
        _ => unreachable!("cena fora da travessia do cânion"),
    }
}

// GCAN08_1 e GCAN08_2 usam a mesma câmera. A página é a do DG.SCN.
// O relógio de cada movimento começa em zero, em ciclos de 1/20 s.
fn palco_bando(
    area: usize,
    i: usize,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: (f32, f32),
    p: (f32, f32),
    id: u32,
) -> PlanoCanion {
    use AcaoCanion::*;
    let (acao, q) = match m {
        Some(mov) => (Some(mov.acao), mov.q.max(0.)),
        None => (None, 0.),
    };
    // Fixar a fase pela ação, inclusive quando a fila ainda mostra a página anterior.
    let pagina = match acao {
        Some(Passagem) => 0,
        Some(Reunir) => 1,
        Some(Saltar) => 4,
        Some(Responder) => 6,
        Some(Correr) => 11,
        Some(Retirar | Restaurar) => 12,
        _ => i,
    };
    let centro = (590.427, 142.649);
    let fd = (581.708, 122.189);
    let fc = (581.485, 148.374);
    let lider = (483.944, 64.361);
    let a9 = (597.209, 58.837);
    let a10 = (597.939, 183.491);
    // No cenário em relevo as três origens ficam atrás do paredão e a do
    // décimo ator já está fora do mapa. Enquadrar as vozes no início da trilha.
    let espia9 = (665., 56.28);
    let espia10 = (695.31, 149.55);
    let marcha = if matches!(acao, Some(Reunir)) {
        q / 42.
    } else if pagina >= 2 {
        1.
    } else {
        0.
    };
    let treinador = interpolar_gc(t, fd, marcha);
    // Deslocamento só de composição. A projeção ortográfica faria o
    // parceiro cobrir FD e o segundo Agumon, especialmente nas evoluções.
    let folga = (crate::portes::raio(id) + 15.).clamp(29., 60.);
    let parceiro = interpolar_gc(p, (fc.0 - folga, fc.1), marcha);
    let inicial = (t.1.max(p.1) + 12.).max(200.);
    let aberto = (508. / inicial).clamp(1.68, 2.48);
    let zoom = aberto + (2.58 - aberto) * marcha.clamp(0., 1.);
    let centro = match acao {
        Some(Passagem) => interpolar_gc(t, centro, q / 30.),
        Some(Restaurar) => interpolar_gc(centro, treinador, q / 10.),
        _ => centro,
    };
    let mut atores = Vec::with_capacity(5);
    let pos = pagina >= 5 || (matches!(acao, Some(Saltar)) && q >= 51.);
    let fim = pagina >= 11;
    let alvo = if pos {
        lider
    } else if pagina < 2 {
        fd
    } else {
        a9
    };
    let dir_t = olhar_gc(treinador, alvo);
    let dir_p = if matches!(acao, Some(Reunir)) {
        olhar_gc(p, (fc.0 - folga, fc.1))
    } else {
        olhar_gc(
            parceiro,
            if fim {
                lider
            } else if pos {
                a9
            } else {
                treinador
            },
        )
    };
    let mut rapaz = AtorCanion::novo(0, treinador, dir_t);
    let mut companheiro = AtorCanion::novo(id, parceiro, dir_p);
    if matches!(acao, Some(Reunir)) {
        rapaz = rapaz.pose(2, q);
        companheiro = companheiro.andando();
    } else if area == 128 && pagina == 6 {
        rapaz = rapaz.pose(
            20,
            if matches!(acao, Some(Responder)) {
                q
            } else {
                15. + tempo
            },
        );
    }
    atores.push(rapaz);
    atores.push(companheiro);

    // Avanço acumulado da raiz por amostra. Interpolar também a metade
    // do passo para evitar que os pés escorreguem nas taxas de tela altas.
    let passo = |q: f32, tabela: &[f32], distancia: f32| {
        let n = tabela.len() - 1;
        let inteiro = q.floor() as usize;
        let j = inteiro % n;
        let avanco =
            (inteiro / n) as f32 * tabela[n] + tabela[j] + q.fract() * (tabela[j + 1] - tabela[j]);
        (avanco / distancia).clamp(0., 1.)
    };
    let agum = [
        0., 30., 50., 75., 115., 195., 270., 300., 320., 345., 385., 465., 540.,
    ];
    let ogro = [
        0., 40., 80., 120., 210., 270., 330., 370., 410., 455., 500., 540., 580., 620., 710., 770.,
        830., 870., 910., 955., 1000.,
    ];
    let saltar = matches!(acao, Some(Saltar)) && q >= 10.;
    if matches!(acao, Some(Retirar)) {
        let destino = (555.526, 15.554);
        let pe = interpolar_gc(lider, destino, passo(q, &ogro, 1245.));
        atores.push(AtorCanion::novo(154, pe, olhar_gc(lider, destino)).pose(4, q));
    } else if saltar && q < 41. {
        // 086C anda (32,-7) em cada ciclo. O último resíduo se resolve no 31º.
        // A altura do mergulho já vem de EOGR #31 e não recebe arco adicional.
        let u = q - 10.;
        let penultimo = (483.64, 64.28);
        let pe = if u <= 30. {
            interpolar_gc((387.638, 44.831), penultimo, u / 30.)
        } else {
            interpolar_gc(penultimo, lider, u - 30.)
        };
        atores.push(AtorCanion::novo(154, pe, olhar_gc(lider, treinador)).pose(31, u));
    } else if (saltar || pagina >= 5) && pagina < 12 {
        atores.push(AtorCanion::novo(154, lider, olhar_gc(lider, treinador)));
    } else if (2..=4).contains(&pagina) {
        let espia = (481., 67.);
        atores.push(AtorCanion::novo(154, espia, olhar_gc(espia, treinador)));
    }
    // Os dois Agumon são ocorrências separadas. O primeiro sai bem antes
    // do segundo. O clipe, a posição e a retirada usam o relógio de cada um.
    for (entrada, pe, saida, ir, voltar, chega, sai, chefe) in [
        (espia9, a9, (526.196, 13.280), 1319., 1066., 30., 24., true),
        (
            espia10,
            a10,
            (575.199, 17.079),
            1937.,
            2741.,
            42.,
            62.,
            false,
        ),
    ] {
        if matches!(acao, Some(Correr)) {
            if q < sai {
                let loc = interpolar_gc(
                    pe,
                    saida,
                    passo(q, &agum, voltar) / passo(sai, &agum, voltar),
                );
                atores.push(AtorCanion::novo(3, loc, olhar_gc(pe, saida)).pose(4, q));
            }
        } else if saltar && q < 10. + chega {
            let u = q - 10.;
            let loc = interpolar_gc(entrada, pe, passo(u, &agum, ir) / passo(chega, &agum, ir));
            atores.push(AtorCanion::novo(3, loc, olhar_gc(entrada, pe)).pose(4, u));
        } else if (2..=10).contains(&pagina) {
            let loc = if saltar || pos { pe } else { entrada };
            let olha = if chefe && pagina == 10 {
                lider
            } else {
                treinador
            };
            atores.push(AtorCanion::novo(3, loc, olhar_gc(loc, olha)));
        }
    }
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}
