// DG.SCN guarda o número da ocorrência do MAP, inclusive para os dois Agumon.
// A formação da missão nunca é sorteada pelo mecanismo de encontros comuns.
#[derive(Deserialize)]
struct Bandido {
    #[serde(flatten)]
    pos: Posicao,
    ficha: Adversario,
}
impl Bandido {
    fn npc(&self) -> Npc {
        Npc {
            id: self.pos.id,
            p: self.pos.p,
            ang: self.pos.ang,
            combate: false,
            pv: self.ficha.pv,
            bits: self.ficha.bits,
        }
    }
}
#[derive(Deserialize)]
struct Emboscada {
    area: usize,
    grupo: [Bandido; 3],
    falas: Vec<FalaEvento>,
}
#[derive(Deserialize)]
struct BauMapa {
    area: usize,
    item: u8,
    flag: u16,
    p: (f32, f32),
}
#[derive(Deserialize)]
struct Canion {
    baus: Vec<BauMapa>,
    grupos: Vec<Emboscada>,
    guarda: Bandido,
    alto: Posicao,
    gelo: Posicao,
    porto: Posicao,
    vila: Posicao,
    barco: (f32, f32),
    cais: Vec<(usize, usize)>,
}
#[derive(Default, Clone, Copy)]
pub enum EventoCanion {
    #[default]
    Fora,
    Guarda,
    Viagem(usize, usize),
    Cais,
    Descer,
    Subir,
    Cobertura,
    Balsa,
}

/// A página corrente segue os índices de DG.SCN, mesmo depois da batalha.
/// Perigo guarda a célula do recuo. Chao distingue os parceiros voadores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaCanion {
    RumorPonte,
    RumorBando,
    Perigo(u8),
    Ponte,
    Tremor,
    Queda,
    Chao(bool),
    Bando,
    Ninho,
    Elevador,
    Guarda,
    Sentinela,
    Formacao(u8),
    Fortaleza,
    CabineOgro,
    Voz,
    Shellmon,
    ConviteMar,
    Desembarque,
    NovaFortaleza,
    Resgate,
    CaisVila,
    VoltaMar,
    Atracar,
    Pressentimento,
    Tunel,
    Vencido(u8),
    Patrulha,
    Jornalista,
}

#[derive(Default, Clone)]
struct VisitaCanion {
    atual: Option<(CenaCanion, u8)>,
    proxima: Option<(CenaCanion, u8)>,
    em_formacao: bool,
    caidos: bool,
    praca: Option<[u32; 2]>,
}

// OGRE00 66526, OGRE01 198086, OGRE02 199222. A posição de origem
// identifica a ocorrência derrotada, mesmo que a formação a desloque.
fn vigias_ogro(area: usize) -> [Npc; 3] {
    let posicoes = match area {
        45 => [
            (139, (119.031, 160.120), 1.5752),
            (139, (236.481, 143.794), 1.5749),
            (139, (176.623, 213.460), 1.5760),
        ],
        46 => [
            (139, (215.100, 142.502), 1.1668),
            (139, (106.375, 178.379), 1.7202),
            (3, (103.537, 109.078), 1.6670),
        ],
        47 => [
            (3, (368.091, 157.368), -1.2627),
            (3, (388.728, 177.416), -1.2310),
            (3, (427.751, 181.015), -1.2095),
        ],
        _ => unreachable!(),
    };
    posicoes.map(|(id, p, ang)| {
        let f = ficha_vigia(area, id).unwrap();
        Npc {
            id,
            p,
            ang,
            combate: true,
            pv: f.pv,
            bits: f.bits,
        }
    })
}

// Índices 46..52 do MAP convertidos com a tabela da espécie no SLUS
// em 0x9ceb4 + 52 * id + 35. Os Agumon de 46..48 têm a mesma ficha.
fn ficha_vigia(area: usize, id: u32) -> Option<Adversario> {
    match (area, id) {
        (39 | 127, 80) => Some(Adversario {
            pv: 1000,
            pm: 2100,
            atq: 360,
            def: 180,
            vel: 100,
            int: 50,
            bits: 300,
            golpes: [2, 46, 42, 18],
            pesos: [40, 20, 30, 10],
        }),
        (45 | 46, 139) => Some(Adversario {
            pv: 1100,
            pm: 1400,
            atq: 390,
            def: 200,
            vel: 70,
            int: 100,
            bits: 100,
            golpes: [44, 46, 40, 42],
            pesos: [40, 30, 10, 20],
        }),
        (46..=48, 3) => Some(bando(48)?.grupo[1].ficha),
        _ => None,
    }
}

// 147484, 147620 e 147756. O Agumon que grita fica no próprio lugar.
pub fn formacao_ogro(evento: u8) -> [Npc; 3] {
    let mut ns = vigias_ogro(47);
    match evento {
        5 => {
            ns[1].p = (326.100, 199.478);
            ns[2].p = (330.919, 254.750);
        }
        6 => {
            ns[0].p = (249.256, 182.027);
            ns[2].p = (389.060, 256.825);
        }
        7 => {
            ns[1].p = (463.106, 235.034);
            ns[0].p = (355.194, 210.102);
        }
        _ => {}
    }
    ns
}

fn bando(area: usize) -> Option<&'static Emboscada> {
    dados().canion.grupos.iter().find(|b| b.area == area)
}

// 400134–400186. O Gabumon da ocorrência 6 sai. O de índice 7 toma
// sua nova posição e WaruSeadramon ocupa o lugar deixado por 7.
fn formar_na_caverna(grupo: &mut [Npc; 3]) {
    grupo[1].p = (312.115, 282.800);
    grupo[2].p = (255.586, 230.305);
}

// TUNN02 98862, 99516 e 100778. A ordem vem dos registradores 251..=253,
// não da ordem em que as ocorrências aparecem no MAP.
fn formar_no_tunel(grupo: &mut [Npc; 3], pagina: u8) {
    grupo[0].p = (391.294, 337.750);
    grupo[1].p = (501.788, 339.327);
    for n in &mut grupo[..2] {
        n.ang = (410.292 - n.p.0).atan2(323.926 - n.p.1);
    }
    let lider = &mut grupo[2];
    lider.p = match pagina {
        0..=5 => (460.717, 358.052),
        6..=18 => (461.965, 409.526),
        _ => (462.191, 390.244),
    };
    lider.ang = match pagina {
        0..=5 => (410.292 - lider.p.0).atan2(323.926 - lider.p.1),
        6..=17 => 0.02148,
        _ => (460.717 - lider.p.0).atan2(358.052 - lider.p.1),
    };
}

impl Campanha {
    pub fn fala_canion(&self) -> Option<(CenaCanion, u8)> {
        self.visita_canion.atual
    }

    fn trecho_canion(&mut self, cena: CenaCanion, inicio: u8, texto: &[(u32, &str)]) {
        self.visita_canion.proxima = Some((cena, inicio));
        self.falas
            .extend(texto.iter().map(|&(id, t)| (id, t.to_owned())));
    }

    fn continuar_canion(&mut self, tem_fala: bool) {
        use CenaCanion::*;
        // Ao avançar sem o plano animado, respeitar os mesmos marcos.
        self.apresentar_whamon();
        if tem_fala {
            let pagina = self.visita_canion.proxima.take();
            if let Some((cena, i)) = pagina {
                if (cena, i) == (Fortaleza, 10) && self.etapa(175) == 3 {
                    // 150672, Ogremon já sumiu, mas FD ainda não chegou à cabine.
                    self.marcar(176);
                }
                if !self.falas.is_empty() {
                    self.visita_canion.proxima = Some((cena, i + 1));
                }
            }
            self.visita_canion.atual = pagina;
            return;
        }
        // Passeio só consulta a fila depois de sair do combate. Sem
        // epílogo, a luta terminou em fuga ou derrota, sem recompensa.
        match self.fala_canion() {
            Some((Ponte, 2)) => {
                self.marcar(103);
            }
            Some((Queda, 1)) => {
                self.mudar(142, 1);
                self.embarque = Some((42, 1));
            }
            Some((Bando, 10)) if self.etapa(198) == 1 => self.mudar(198, 2),
            Some((Bando, 12)) if self.etapa(198) == 3 => {
                self.mudar(198, 0);
                self.marcar(198);
                if self.local == Some(128) {
                    self.marcar(142);
                }
                self.marcar(155);
            }
            Some((Ninho, 2)) if self.etapa(221) == 2 => self.mudar(221, 3),
            Some((Ninho, 16)) => {
                self.creditar_birdramon();
                if self.flag(221) {
                    self.embarque = Some((204, 0));
                }
            }
            Some((Elevador, 5)) if self.local == Some(41) => {
                self.marcar(155);
            }
            Some((Guarda, 3)) if self.flag(198) && self.local == Some(40) => {
                // 134570, só depois da corrida de FD e FC.
                if self.marcar(200) {
                    self.embarque = Some((45, 0));
                }
            }
            Some((Guarda, 9)) => self.mudar(199, 0),
            Some((Fortaleza, 4)) if self.etapa(175) == 1 => self.mudar(175, 2),
            Some((Fortaleza, 11)) if self.etapa(175) == 3 && self.flag(176) => {
                self.mudar(175, 0);
                self.marcar(175);
            }
            Some((Voz, 10)) if self.local == Some(39) => {
                self.marcar(182);
            }
            Some((Shellmon, 11)) if self.despedida == Some((127, None)) => {
                self.marcar(235);
                self.despedida = None;
            }
            Some((ConviteMar, 16)) if self.local == Some(135) && !self.flag(224) => {
                // 376810, 8E4B 3C01. A chegada 60 não é uma visita pelo cais.
                self.mudar(352, 60);
                self.embarque = Some((142, 1));
            }
            Some((NovaFortaleza, 15)) if self.etapa(150) == 1 => self.mudar(150, 2),
            Some((CenaCanion::Tunel, 5)) if self.etapa(234) == 1 => self.mudar(234, 2),
            Some((CenaCanion::Tunel, 21)) => self.creditar_ogremon(),
            Some((NovaFortaleza, 18)) => {
                self.perseguir_ogremon();
                if self.etapa(150) == 4 {
                    self.mudar(150, 0);
                    self.embarque = Some((142, 0));
                }
            }
            Some((Resgate, 21)) if self.local == Some(142) && self.flag(150) => {
                // 398788–398796. O anúncio ainda não havia dado os dois pontos.
                if self.marcar(224) {
                    self.embarque = Some((135, 0));
                }
            }
            _ => {}
        }
        // Encerrar uma conversa não reinicia o elenco escolhido no MAPHEAD.
        self.visita_canion.atual = None;
        self.visita_canion.proxima = None;
        self.visita_canion.em_formacao = false;
    }

    /// 101048–101060. O aviso já fechou, falta recentralizar a câmera.
    pub fn creditar_ogremon(&mut self) {
        if self.local == Some(25)
            && self.fala_canion() == Some((CenaCanion::Tunel, 21))
            && self.etapa(234) == 3
        {
            self.marcar(234);
            self.mudar(234, 0);
            self.visita_canion.caidos = true;
        }
    }

    /// 99508 inicia #43 para 9 e 10. 100984 retira apenas o líder.
    pub fn ogremon_caidos(&self) -> bool {
        self.local == Some(25)
            && (self.visita_canion.caidos
                || matches!(self.fala_canion(), Some((CenaCanion::Tunel, 6..=21))))
    }

    /// 375122 e 477436. Só a primeira apresentação tem essas páginas.
    /// O fim da tomada de abertura chama este método antes de mostrar o texto.
    pub fn apresentar_whamon(&mut self) {
        match self.fala_canion() {
            Some((CenaCanion::ConviteMar, 0)) if self.local == Some(135) => {
                self.marcar(352);
            }
            Some((CenaCanion::CaisVila, 0)) if self.local == Some(204) => {
                self.marcar(83);
            }
            _ => {}
        }
    }

    /// A flag 150 precede a corrida por dez ciclos. O embarque só é
    /// publicado depois de terminar essa corrida e consumir a página 18.
    pub fn perseguir_ogremon(&mut self) {
        if self.local == Some(143)
            && self.fala_canion() == Some((CenaCanion::NovaFortaleza, 18))
            && self.etapa(150) == 3
        {
            self.marcar(150);
            self.mudar(150, 4);
        }
    }

    /// Não basta uma viagem qualquer para 142 para iniciar o desembarque.
    /// O comando de passagem leva também o código da cena de chegada.
    pub fn concluir_whamon(&mut self, area: usize, entrada: usize) {
        use CenaCanion::*;
        match (self.fala_canion(), self.local, area, entrada) {
            (Some((CaisVila, 4)), Some(204), 142, 2) if self.flag(224) => self.mudar(352, 61),
            (Some((CaisVila, 4)), Some(204), 152, 1) if self.flag(224) => {}
            (Some((VoltaMar, 1)), Some(142 | 152), 204, 0) => {}
            _ => return,
        }
        self.visita_canion = VisitaCanion::default();
        self.embarque = Some((area, entrada));
    }

    /// 361836. O anúncio continua na tela até o início do voo, mas a
    /// viagem para a vila fica para o fim dos 40 ciclos do clipe 29.
    pub fn creditar_birdramon(&mut self) {
        if self.local == Some(129)
            && self.fala_canion() == Some((CenaCanion::Ninho, 16))
            && self.etapa(221) == 4
        {
            self.marcar(221);
            self.mudar(221, 0);
        }
    }

    fn iniciar_ninho(&mut self) -> bool {
        if self.local != Some(129) || self.flag(221) || self.etapa(221) != 0 {
            return false;
        }
        self.mudar(221, 1);
        self.visita_canion.proxima = Some((CenaCanion::Ninho, 0));
        self.enfileirar_trecho(&encontro(129, 143).unwrap().falas, 0..3);
        true
    }

    fn adversario_ninho(&mut self) -> Option<Npc> {
        if self.local != Some(129)
            || self.fala_canion() != Some((CenaCanion::Ninho, 2))
            || self.flag(221)
            || self.etapa(221) != 1
        {
            return None;
        }
        let ficha = encontro(129, 143)?.ficha?;
        self.mudar(221, 2);
        // GCAN10 360798. O combate se inicia no fim da aproximação.
        Some(Npc {
            id: 143,
            p: (182.100, 277.597),
            ang: 1.28,
            combate: false,
            pv: ficha.pv,
            bits: ficha.bits,
        })
    }

    fn vitoria_ninho(&mut self) -> Option<String> {
        if self.local != Some(129) || self.flag(221) || self.etapa(221) != 2 {
            return None;
        }
        self.mudar(221, 4);
        self.visita_canion.proxima = Some((CenaCanion::Ninho, 3));
        self.enfileirar_trecho(&encontro(129, 143)?.falas, 3..17);
        Some("Birdramon quer conversar.".into())
    }

    pub fn concluir_elevador(&mut self, area: usize, entrada: usize) {
        if matches!(
            self.fala_canion(),
            Some((CenaCanion::Elevador | CenaCanion::CabineOgro, 1))
        ) {
            self.visita_canion = VisitaCanion::default();
            self.embarque = Some((area, entrada));
        }
    }

    pub fn baus_canion(&self, a: usize, chao: &mut Vec<crate::bolsa::Queda>) {
        for b in dados().canion.baus.iter().chain(&dados().mansao.baus) {
            if b.area == a && !self.flags.contains(&b.flag) && !chao.iter().any(|q| q.pos == b.p) {
                chao.push(crate::bolsa::Queda {
                    area: a,
                    item: b.item,
                    pos: b.p,
                })
            }
        }
    }
    pub fn abrir_bau(&mut self, q: &crate::bolsa::Queda) {
        if q.area == 151 && q.item == 27 && q.pos == dados().brinquedos.bau {
            self.marcar(668);
            return;
        }
        if let Some(b) = dados()
            .canion
            .baus
            .iter()
            .chain(&dados().mansao.baus)
            .find(|b| b.area == q.area && b.item == q.item && b.p == q.pos)
        {
            self.marcar(b.flag);
        }
    }
    pub fn portao_ogro(&self, a: usize) -> bool {
        !self.flags.contains(&(if a == 40 { 200 } else { 175 }))
    }
    pub fn ponte_canion(&self) -> bool {
        self.flags.contains(&103)
    }
    pub fn passagem_fatorial(&self) -> bool {
        self.flags.contains(&328)
    }
    pub fn submarino(&self) -> bool {
        // A vitória em OGRE11 ainda deixa o submarino no ancoradouro.
        // A fuga ocorre ao fechar a página 9, antes de FD lamentar o engano.
        !self.flag(224) && !matches!(self.fala_canion(), Some((CenaCanion::Resgate, 10..=21)))
    }
    pub fn plataforma(&self) -> usize {
        if self.flags.contains(&180) {
            39
        } else {
            127
        }
    }
    pub fn penhasco(&self) -> usize {
        if self.flags.contains(&142) {
            128
        } else {
            43
        }
    }
    fn perseguicao(&self, a: usize) -> bool {
        let tem = |f| self.flags.contains(&f);
        match a {
            43 | 128 => tem(197) && !tem(198),
            48 => tem(200) && !tem(175),
            // 175 já controla a carona em FRZL16. OGRE11 testa apenas 150.
            143 => !tem(150),
            25 => self.perseguicao_tunel(),
            _ => false,
        }
    }
    fn inicio_canion(&mut self, area: usize) {
        self.visita_canion = VisitaCanion::default();
        if area != 142 {
            self.mudar(352, 0);
        }
        self.mudar(83, 0);
        for f in [98, 124, 143, 198, 221, 234, 175, 150, 199] {
            self.mudar(f, 0)
        }
        if area == 43 || area == 128 {
            self.flags.retain(|&f| f != 98)
        }
        if self.local == Some(48) && area == 37 {
            self.marcar(180);
            self.flags.retain(|&f| f != 181)
        }
        if self.local == Some(37) && area == 48 {
            self.marcar(181);
            self.flags.retain(|&f| f != 180)
        }
    }
    fn evento_bando(a: usize) -> u16 {
        match a {
            43 | 128 => 198,
            48 => 175,
            143 => 150,
            25 => 234,
            _ => 0,
        }
    }
    fn bando_ativo(&self, a: usize) -> Option<&'static Emboscada> {
        (self.local == Some(a) && self.etapa(Self::evento_bando(a)) == 1 && self.perseguicao(a))
            .then(|| bando(a))
            .flatten()
    }
    pub fn grupo_roteiro(&self, a: usize, id: u32) -> Option<[Npc; 3]> {
        if (a, id) == (47, 3) && self.local == Some(47) && self.visita_canion.em_formacao {
            return Some(vigias_ogro(47));
        }
        let g = &self.bando_ativo(a)?.grupo;
        if g[0].pos.id != id {
            return None;
        }
        let mut grupo: [Npc; 3] = std::array::from_fn(|i| g[i].npc());
        if matches!(a, 43 | 128) {
            // 140498–140520. Os dois Agumon têm posições distintas.
            grupo[0].p = (483.944, 64.361);
            grupo[1].p = (597.209, 58.837);
            grupo[2].p = (597.939, 183.491);
        } else if a == 143 {
            formar_na_caverna(&mut grupo);
        } else if a == 25 {
            formar_no_tunel(&mut grupo, 5);
        }
        Some(grupo)
    }
    fn ficha_canion(&self, a: usize, id: u32) -> Option<Adversario> {
        if (a, id) == (40, 3) {
            return Some(dados().canion.guarda.ficha);
        }
        if let Some(ficha) = ficha_vigia(a, id) {
            return Some(ficha);
        }
        self.bando_ativo(a)?
            .grupo
            .iter()
            .find(|n| n.pos.id == id)
            .map(|n| n.ficha)
    }
    // TWNB01..12 saltam para 0x26B6 no corpo de TWNB13. O 155 recém-
    // chegado tem prioridade (10016). Na segunda passagem, PStat 110=0
    // permite pular 154 se 235 e 78 já estavam ligados (10250–10352).
    // Preservar os outros moradores e congelar o sorteio até sair da praça.
    fn dupla_da_praca(&mut self, a: usize, ns: &mut Vec<Npc>) {
        ns.retain(|n| !matches!(n.id, 154 | 155));
        let ordem = match self.visita_canion.praca {
            Some(atores) => atores,
            None => {
                let ogro = if self.flag(234) { 154 } else { 0 };
                let ordem = if !self.flag(235) {
                    [ogro, 0]
                } else if !self.flag(78) {
                    [155, ogro]
                } else if self.sorte & 1 == 0 {
                    [155, 0]
                } else {
                    [ogro, 155]
                };
                let mut atores = [0; 2];
                for (vaga, id) in atores.iter_mut().zip(
                    ordem
                        .into_iter()
                        .filter(|&id| id != 0)
                        .take(3usize.saturating_sub(ns.len())),
                ) {
                    *vaga = id;
                }
                self.visita_canion.praca = Some(atores);
                atores
            }
        };
        for id in ordem {
            if ns.len() >= 3 {
                break;
            }
            let (p, ang) = match id {
                154 => ((375.605, 461.231), std::f32::consts::FRAC_PI_2),
                155 => ((686.642, 379.174), -std::f32::consts::FRAC_PI_2),
                _ => continue,
            };
            Posicao {
                area: a,
                id,
                p,
                ang,
            }
            .inserir(ns, false, None);
        }
    }

    fn elenco_canion(&mut self, a: usize, ns: &mut Vec<Npc>) {
        if matches!(a, 180..=192) {
            return self.dupla_da_praca(a, ns);
        }
        let c = &dados().canion;
        let tem = |f| self.flags.contains(&f);
        match a {
            // MAPHEAD 3372 e 7190 omite os selvagens mesmo após 198.
            // Os bandidos são atores da cena, não NPCs abordáveis.
            43 | 128 if tem(197) => ns.clear(),
            45..=47 => {
                ns.retain(|n| !matches!(n.id, 3 | 139));
                if !tem(175) {
                    ns.extend(vigias_ogro(a));
                }
            }
            48 => {
                // Só 5 e 6 são guardas de campo. 7..9 aparecem na cena
                // da célula 52 e 10 só reaparece no alto, junto à cabine.
                ns.retain(|n| n.id != 154 && (n.id != 3 || (n.combate && !tem(175))));
                if self.perseguicao(a) {
                    ns.extend(bando(a).unwrap().grupo.iter().map(Bandido::npc));
                }
            }
            143 => {
                ns.clear();
                if self.perseguicao(143) {
                    let g = &bando(143).unwrap().grupo;
                    match self.fala_canion() {
                        Some((CenaCanion::NovaFortaleza, 18)) => {}
                        Some((CenaCanion::NovaFortaleza, 12..=17)) => {
                            let mut grupo = std::array::from_fn(|i| g[i].npc());
                            formar_na_caverna(&mut grupo);
                            ns.extend(grupo);
                        }
                        _ => {
                            // OGRE11.MAP 128684. O primeiro Gabumon é
                            // diferente do que permanece para o combate.
                            let mut seis = g[1].npc();
                            seis.p = (365.211, 233.158);
                            seis.ang = -1.954;
                            ns.extend([g[0].npc(), seis, g[1].npc()]);
                        }
                    }
                }
            }
            25 if self.perseguicao(a) || self.ogremon_caidos() => {
                ns.clear();
                let b = bando(a).unwrap();
                let mut grupo = std::array::from_fn(|i| b.grupo[i].npc());
                let pagina = match self.fala_canion() {
                    Some((CenaCanion::Tunel, i)) => Some(i),
                    _ if self.ogremon_caidos() => Some(21),
                    _ => None,
                };
                if let Some(i) = pagina {
                    formar_no_tunel(&mut grupo, i);
                }
                if pagina == Some(21) {
                    ns.extend([grupo[0], grupo[1]]);
                } else {
                    ns.extend(grupo);
                }
            }
            39 => {
                ns.retain(|n| n.id != 155);
                if tem(175) && tem(180) && !tem(235) {
                    c.alto.inserir(ns, false, None)
                }
            }
            40 => {
                ns.retain(|n| n.id != 3);
                if !tem(200) && self.etapa(199) != 2 {
                    ns.push(c.guarda.npc())
                }
            }
            135 | 142 | 152 | 204 => {
                ns.retain(|n| n.id != 146);
                match a {
                    135 if tem(175) && !tem(224) => c.gelo.inserir(ns, false, None),
                    142 => {
                        ns.retain(|n| n.id != 154);
                        let mut w = encontro(142, 146).unwrap().ator;
                        w.p = c.barco;
                        w.ang = 1.42307;
                        w.inserir(ns, false, None);
                        if matches!(self.fala_canion(), Some((CenaCanion::Resgate, 0..=9))) {
                            // OGRE10.MAP 203206. O fugitivo aqui não é um adversário.
                            Posicao {
                                area: 142,
                                id: 154,
                                p: (459.810, 268.564),
                                ang: -1.3904,
                            }
                            .inserir(ns, false, None);
                        }
                    }
                    152 => c.porto.inserir(ns, false, None),
                    204 if tem(224) => {
                        let mut w = c.vila;
                        if tem(225) {
                            // TWNA04/07/10/13, com a horta de Vegiemon.
                            w.p = (708.462, 184.994);
                        }
                        w.inserir(ns, false, None);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    fn briga(&mut self, a: usize) -> Npc {
        let b = bando(a).unwrap();
        self.mudar(Self::evento_bando(a), 1);
        match a {
            25 => {
                self.visita_canion.proxima = Some((CenaCanion::Tunel, 0));
                self.enfileirar_trecho(&encontro(25, 154).unwrap().falas, 0..6);
                return self.grupo_roteiro(25, 3).unwrap()[0];
            }
            43 | 128 => {
                self.visita_canion.proxima = Some((CenaCanion::Bando, 0));
                self.enfileirar_trecho(&b.falas, 0..11);
                return self.grupo_roteiro(a, 154).unwrap()[0];
            }
            48 => {
                self.visita_canion.proxima = Some((CenaCanion::Fortaleza, 0));
                self.enfileirar_trecho(&b.falas, 0..5);
            }
            143 => {
                self.visita_canion.proxima = Some((CenaCanion::NovaFortaleza, 0));
                self.enfileirar_trecho(&b.falas, 0..16);
            }
            _ => unreachable!(),
        }
        b.grupo[0].npc()
    }
    pub fn vitoria_bando(&mut self, a: usize, ids: [u32; 3]) -> Option<String> {
        if a == 47 && self.local == Some(47) && ids == [3; 3] && self.visita_canion.em_formacao {
            let (cena @ CenaCanion::Formacao(_), 0) = self.fala_canion()? else {
                return None;
            };
            self.visita_canion.em_formacao = false;
            // Página automática sem texto para remover os três antes de devolver o controle.
            self.trecho_canion(cena, 1, &[(255, "")]);
            return Some("Os três guardas recuaram.".into());
        }
        let b = self.bando_ativo(a)?;
        if !ids.into_iter().eq(b.grupo.iter().map(|n| n.pos.id)) {
            return None;
        }
        if matches!(a, 43 | 128) {
            if self.fala_canion() != Some((CenaCanion::Bando, 10)) {
                return None;
            }
            self.mudar(198, 3);
            self.visita_canion.proxima = Some((CenaCanion::Bando, 11));
            self.enfileirar_trecho(&b.falas, 11..13);
            return Some("O bando recuou.".into());
        }
        if a == 48 {
            if self.fala_canion() != Some((CenaCanion::Fortaleza, 4)) {
                return None;
            }
            self.mudar(175, 3);
            self.visita_canion.proxima = Some((CenaCanion::Fortaleza, 5));
            self.enfileirar_trecho(&b.falas, 5..12);
            return Some("O bando foi derrotado!".into());
        }
        if a == 143 {
            if self.fala_canion() != Some((CenaCanion::NovaFortaleza, 15)) {
                return None;
            }
            self.mudar(150, 3);
            self.visita_canion.proxima = Some((CenaCanion::NovaFortaleza, 16));
            self.enfileirar_trecho(&b.falas, 16..19);
            return Some("Vá atrás de Ogremon!".into());
        }
        if a == 25 {
            if self.fala_canion() != Some((CenaCanion::Tunel, 5)) {
                return None;
            }
            self.mudar(234, 3);
            self.visita_canion.proxima = Some((CenaCanion::Tunel, 6));
            self.enfileirar_trecho(&encontro(25, 154).unwrap().falas, 6..22);
            return Some("O bando foi derrotado!".into());
        }
        None
    }
    fn rumor(&mut self) -> bool {
        // TWNA02 e variantes, roteiro 162/5. Só a primeira pista vale.
        let pontos = self.prosperidade();
        if self.flag(175) && !self.flag(224) {
            if !self.flag(210) && !self.flag(250) && pontos >= 40 {
                self.falas.extend([
                    (43, "Você já viu o Guardião do Lago?".into()),
                    (43, "Se ainda não viu, espere do lado sul.".into()),
                ]);
            } else if !self.flag(250) && pontos >= 25 {
                self.falas.push_back((
                    43,
                    "Acorde bem cedo e caminhe pela névoa. Algo bom vai acontecer!".into(),
                ));
            } else {
                self.falas.extend([
                    (43, "Sabia que existe uma praia gelada lá no norte?".into()),
                    (
                        43,
                        "Dizem que um Digimon enorme costuma aparecer por lá.".into(),
                    ),
                ]);
            }
        } else if !self.flag(175) && self.flag(198) {
            self.falas.push_back((
                43,
                "Os bandidos foram derrotados? Ouvi falar de um bando por aí.".into(),
            ));
        } else if self.flag(103) && !self.flag(198) {
            self.marcar(197);
            self.trecho_canion(
                CenaCanion::RumorBando,
                0,
                &[
                    (43, "Já esteve no Grande Cânion?"),
                    (43, "Dizem que há bandidos por lá."),
                    (0, "São perigosos?"),
                    (43, "Eles armam emboscadas e roubam os viajantes."),
                    (0, "Vamos fazer alguma coisa!"),
                ],
            );
        } else if pontos >= 6 {
            self.marcar(124);
            self.trecho_canion(
                CenaCanion::RumorPonte,
                0,
                &[
                    (43, "Já esteve no Grande Cânion?"),
                    (43, "Dizem que lá existe uma ponte invisível."),
                ],
            );
        } else {
            return false;
        }
        true
    }
    fn grito(&mut self) {
        // 131216–132162. A voz não se identifica do alto.
        self.trecho_canion(CenaCanion::Voz, 0, &[
            (254, "Socorro!"),
            (0, "Uma voz lá de cima... Tem alguém aí?"),
            (254, "Tem alguém aí?"),
            (0, "Tem, sim!"),
            (254, "Me ajude! O chão está subindo!"),
            (0, "Só pode ser brincadeira."),
            (254, "É verdade! Estou ouvindo o barulho de uma máquina."),
            (0, "Uma máquina? Deve ser lá do esconderijo do Ogremon."),
            (254, "Você deve ter feito alguma coisa errada lá, não foi?"),
            (0, "Fiz tanta coisa... Pode ser o elevador. Vou voltar ao esconderijo para conferir."),
            (254, "Obrigada!"),
        ]);
    }

    fn guarda_ogro(&mut self) -> EventoCanion {
        let cena = CenaCanion::Guarda;
        if self.flag(198) {
            let (a, b) = if self.flag(199) {
                (
                    "Você me enganou da última vez. Agora eu te pego!",
                    "Desta vez você não escapa!",
                )
            } else {
                (
                    "Você é do bando do Ogremon! Este é o esconderijo!",
                    "Da outra vez você deu sorte! Renda-se!",
                )
            };
            self.trecho_canion(
                cena,
                0,
                &[(0, a), (3, "Do que você está falando?"), (0, b), (3, "Ah!")],
            );
            return EventoCanion::Fora;
        }
        if self.marcar(199) {
            self.trecho_canion(
                cena,
                4,
                &[
                    (3, "Quem é você? Vá embora!"),
                    (0, "É aqui que você mora?"),
                    (3, "Não posso te contar!"),
                    (0, "Você é o guarda daqui?"),
                    (3, "Quer brigar? Vou acabar com você!"),
                    (0, "[X] Então vamos lutar    [C] Não me intimide"),
                ],
            );
        } else {
            self.trecho_canion(
                cena,
                7,
                &[
                    (0, "Vai, me deixe entrar."),
                    (3, "Quer brigar comigo? Vou te derrubar!"),
                    (0, "[X] Vamos lutar    [C] Não me intimide"),
                ],
            );
        }
        EventoCanion::Guarda
    }

    fn vitoria_guarda(&mut self) -> Option<String> {
        if self.local != Some(40)
            || self.etapa(199) != 1
            || self.fala_canion() != Some((CenaCanion::Guarda, 9))
        {
            return None;
        }
        self.mudar(199, 2);
        self.trecho_canion(
            CenaCanion::Guarda,
            11,
            &[
                (3, "Ah!"),
                (0, "Ah, não! Ei!"),
                (254, "Ha, ha, ha!"),
                (0, "Quem é?"),
                (
                    254,
                    "Não fiz nada de errado. Não entre na minha casa sem permissão!",
                ),
                (0, "É melhor eu ir embora."),
            ],
        );
        Some("O esconderijo continua fechado.".into())
    }

    fn iniciar_formacao(&mut self, n: Npc) -> bool {
        if self.local != Some(47) || self.flag(175) || self.fala_canion().is_some() {
            return false;
        }
        let Some(i) = vigias_ogro(47)
            .iter()
            .position(|a| a.id == n.id && a.p == n.p)
        else {
            return false;
        };
        let texto = ["Formação C!", "Formação A!", "Formação B!"][i];
        self.trecho_canion(CenaCanion::Formacao(5 + i as u8), 0, &[(3, texto)]);
        true
    }

    fn sentinela(&mut self, a: usize, n: Npc) -> bool {
        if !n.combate || self.local != Some(a) {
            return false;
        }
        let texto = match (a, n.id) {
            (39, 80) => "Estou incomodando?",
            (127, 80) => "Estou no caminho?",
            (45, 139) if !self.flag(175) => {
                let Some(i) = vigias_ogro(a).iter().position(|v| v.p == n.p) else {
                    return false;
                };
                ["Ah, não!", "Tenho que ir!", "Espere um pouco!"][i]
            }
            (46, 139 | 3) if !self.flag(175) => "Atacar!",
            (48, 3) if !self.flag(175) => "Ah!",
            _ => return false,
        };
        self.trecho_canion(CenaCanion::Sentinela, 0, &[(n.id, texto)]);
        true
    }

    pub fn dica_canion(
        &self,
        a: usize,
        cel: u8,
        grade: Option<(f32, f32)>,
    ) -> Option<&'static str> {
        match (a, cel) {
            (38, 82) | (37 | 41 | 129, 81) => Some("X    Elevador"),
            (43 | 128, 81 | 82) | (38, 81) => Some("X    Ler a placa"),
            (135, 81) if self.flags.contains(&175) && !self.recrutou(24) => {
                Some("X    Falar com Whamon")
            }
            // A caverna permite desistir mesmo antes de recuperar o tesouro.
            (142 | 152, 81) => Some("X    Voltar à cidade"),
            (204, _)
                if self.recrutou(24)
                    && grade.is_some_and(|(x, y)| {
                        dados().canion.cais.contains(&(x as usize, y as usize))
                    }) =>
            {
                Some("Cais de Whamon")
            }
            _ => None,
        }
    }
}

pub fn falar_canion(j: &mut crate::jogo::Jogo, a: usize, n: Npc) -> bool {
    use EventoCanion::*;
    let c = &mut j.f.campanha;
    let mut fx = Fora;
    match (a, n.id) {
        (204, 43) if c.rumor() => {}
        (127, 155) if !c.flag(235) && c.flag(181) && c.flag(182) => {
            c.despedida = Some((127, Some(155)));
            c.visita_canion.proxima = Some((CenaCanion::Shellmon, 0));
            c.enfileirar_trecho(&encontro(127, 155).unwrap().falas, 0..12);
        }
        (40, 3) if !c.flag(200) && c.etapa(199) == 0 => fx = c.guarda_ogro(),
        (47, 3) if c.iniciar_formacao(n) => {}
        _ if c.sentinela(a, n) => {
            j.pc.tunel = EventoTunel::Duelo(a, n);
        }
        // 98752 e 98782. A única ordem de batalha está no evento de piso 51.
        (25, 3)
            if c.local == Some(a)
                && c.fala_canion().is_none()
                && (c.visita_canion.caidos || c.perseguicao(a)) =>
        {
            let (evento, texto) = if n.p == (391.294, 337.750) || n.p == (376.762, 409.011) {
                (9, "Eu me rendo!")
            } else if n.p == (501.788, 339.327) || n.p == (540.554, 340.238) {
                (10, "O chefe foi embora.")
            } else {
                return false;
            };
            c.trecho_canion(CenaCanion::Vencido(evento), 0, &[(3, texto)]);
        }
        (180..=192, 154 | 155)
            if c.local == Some(a)
                && c.fala_canion().is_none()
                && c.visita_canion.praca.is_some_and(|ids| ids.contains(&n.id)) =>
        {
            if n.id == 154 {
                // TWNB/12 em 487458. Não há nova recompensa.
                c.trecho_canion(CenaCanion::Patrulha, 0, &[
                    (154, "Ei, {jogador}. Estou patrulhando a cidade à procura de gente suspeita."),
                    (154, "Que foi? Não estou incomodando você, estou?!"),
                ]);
            } else if c.marcar(78) {
                // 482354. A apresentação de Shellmon e o quadro em 82 são independentes.
                c.trecho_canion(CenaCanion::Jornalista, 0, &[
                    (155, "Olhe! É o meu mural de notícias."),
                    (155, "Nossa cidade precisa de informação. Resolvi fazer um jornal! O que acha?"),
                    (155, "Pode contar comigo para buscar as notícias."),
                ]);
            } else {
                c.trecho_canion(
                    CenaCanion::Jornalista,
                    3,
                    &[(155, "Você está lendo meu jornal.")],
                );
            }
        }
        _ => return false,
    }
    j.pc.canion = fx;
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
// FRZL16/81, OGRE10/81, FACT01/81 e TWNA02–13/55. A grade
// inicia a conversa. O modelo no mar não tem um segundo evento de fala.
fn barco(j: &mut crate::jogo::Jogo, a: usize) -> bool {
    use CenaCanion::*;
    use EventoCanion::*;
    let especie = j.nome(j.f.amigo).to_owned();
    let c = &mut j.f.campanha;
    if c.local != Some(a) || c.fala_canion().is_some() {
        return false;
    }
    j.pc.canion = match a {
        135 if c.flag(175) && !c.flag(224) => {
            if c.flag(352) {
                c.trecho_canion(
                    ConviteMar,
                    12,
                    &[
                        (146, "Quem está aí?"),
                        (0, "[X] Vim ajudar    [C] Ainda não estou pronto"),
                    ],
                );
            } else {
                // 375400 copia a espécie do parceiro para PStat 103.
                let apresentacao =
                    format!("Este é {{parceiro}}, meu parceiro. Ele é um {especie}.");
                c.trecho_canion(ConviteMar, 0, &[
                    (146, "Tem alguém aí?"),
                    (0, "Você não consegue enxergar?"),
                    (146, "Sou Whamon. Costumo viver no mar."),
                    (146, "Não tenho olhos, mas consigo sentir quase tudo."),
                    (0, "Sou humano. Meu nome é {jogador}."),
                    (0, &apresentacao),
                    (146, "Sinto uma força enorme."),
                    (146, "Posso contar o que aconteceu? Há uma caverna na praia aqui perto. É onde costumo descansar."),
                    (146, "Uns bandidos me expulsaram e deixei lá um tesouro muito importante."),
                    (0, "Bandidos? Não gostei disso..."),
                    (146, "Por favor, expulse os bandidos. Preciso de ajuda para recuperar a caverna."),
                    (0, "[X] Vou te ajudar    [C] Agora não posso"),
                ]);
            }
            Balsa
        }
        204 if c.flag(224) && c.etapa(83) == 0 => {
            // A recusa recua para fora da faixa. Não reabrir enquanto ainda nela.
            c.mudar(83, 1);
            let inicio = if c.flag(83) { 3 } else { 0 };
            let falas = [
                (146, "Vou te levar pelo oceano. É o meu trabalho."),
                (
                    146,
                    "Posso te levar a lugares que só dá para visitar pelo mar.",
                ),
                (146, "Pois bem..."),
                (146, "Aonde vamos? Cidade Fatorial ou Caverna da Praia?"),
                (
                    0,
                    "[X] Cidade Fatorial    [C] Caverna da Praia    [Esc] Ficar",
                ),
            ];
            c.trecho_canion(CaisVila, inicio, &falas[inicio as usize..]);
            Cais
        }
        142 | 152 => {
            c.trecho_canion(
                VoltaMar,
                0,
                &[
                    (146, "Vai voltar para a cidade?"),
                    (0, "[X] Vou voltar    [C] Vou ficar"),
                ],
            );
            Viagem(204, 0)
        }
        _ => return false,
    };
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

/// 477904–477910 e 398920/424322. O retorno usa a entrada 0 de
/// todas as variantes da vila. A escolha não consome Bits nem itens.
pub fn destino_whamon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
) -> Option<(usize, usize)> {
    use crate::janela::*;
    use CenaCanion::*;
    use EventoCanion::*;
    if !k.nova(OK | CLICK | COMPARAR) || k.nova(VOLTAR) {
        return None;
    }
    let c = &j.f.campanha;
    let resultado = match (c.fala_canion(), c.local, j.pc.canion) {
        (Some((CaisVila, 4)), Some(204), Cais) if c.flag(224) => {
            if k.nova(COMPARAR) {
                (142, 2)
            } else {
                (152, 1)
            }
        }
        (Some((VoltaMar, 1)), Some(142 | 152), Viagem(204, 0)) if !k.nova(COMPARAR) => (204, 0),
        _ => return None,
    };
    j.pc.canion = Fora;
    Some(resultado)
}

pub fn cena_canion(
    j: &mut crate::jogo::Jogo,
    a: usize,
    cel: u8,
    _ns: &[Npc],
    ponto: bool,
    ok: bool,
) -> bool {
    use EventoCanion::*;
    let c = &mut j.f.campanha;
    let mut fx = Fora;
    if a == 204 && !ponto && cel != 55 && c.etapa(83) != 0 {
        c.mudar(83, 0);
    }
    if a == 143 && cel != 51 && c.etapa(150) == 2 {
        // Fuga ou derrota. Para um novo duelo é preciso reentrar na célula.
        c.mudar(150, 0);
    }
    if a == 25 && cel != 51 && c.etapa(234) == 2 {
        c.mudar(234, 0);
    }
    if a == 36 && !matches!(cel, 51..=53) {
        c.mudar(124, 0);
    }
    match (a, cel) {
        (36, 51..=53) if !c.flag(124) && c.etapa(124) != cel => {
            c.mudar(124, cel);
            c.trecho_canion(CenaCanion::Perigo(cel), 0, &[(0, "Ah, não! É perigoso!")]);
        }
        (36, 51..=53) if c.flag(124) && !c.flag(103) => {
            c.trecho_canion(
                CenaCanion::Ponte,
                0,
                &[
                    (0, "Será que tem mesmo uma ponte invisível aqui?"),
                    (0, "O quê?"),
                    (0, "Ei! Dá para andar por cima!"),
                ],
            );
        }
        (43 | 128, 52) => {
            c.marcar(98);
            return false;
        }
        (43, 54) => {
            c.flags.retain(|&f| f != 143);
            return false;
        }
        (43, 53) if !c.flag(143) && !c.flag(142) => {
            if c.flag(141) {
                c.marcar(142);
                c.trecho_canion(
                    CenaCanion::Queda,
                    0,
                    &[(0, "O quê? Não pode ser!"), (255, "{jogador}    Aaaah!")],
                );
            } else {
                c.marcar(143);
                c.marcar(141);
                c.trecho_canion(
                    CenaCanion::Tremor,
                    0,
                    &[
                        (0, "O quê?"),
                        (0, "Senti o chão tremer. Será que foi impressão minha?"),
                    ],
                );
            }
        }
        (43 | 128, 51) if c.perseguicao(a) && !c.flag(98) && c.etapa(198) == 0 => {
            let g = c.briga(a);
            j.pc.tunel = EventoTunel::Duelo(a, g)
        }
        (48, 52 | 53) if c.perseguicao(a) && c.etapa(175) == 0 => {
            let g = c.briga(a);
            j.pc.tunel = EventoTunel::Duelo(a, g)
        }
        (143, 51) if c.perseguicao(a) && c.etapa(150) == 0 => {
            let g = c.briga(a);
            j.pc.tunel = EventoTunel::Duelo(a, g)
        }
        (25, 51)
            if c.local == Some(a)
                && c.perseguicao(a)
                && c.etapa(234) == 0
                && c.fala_canion().is_none() =>
        {
            let g = c.briga(a);
            j.pc.tunel = EventoTunel::Duelo(a, g)
        }
        (42, _) if c.etapa(142) == 1 => {
            c.mudar(142, 0);
            let voa = matches!(
                j.f.amigo,
                6 | 7 | 12 | 19 | 20 | 21 | 28 | 33 | 37 | 41 | 45 | 31 | 51 | 54 | 55
            );
            if voa {
                c.trecho_canion(
                    CenaCanion::Chao(true),
                    0,
                    &[
                        (0, "Ai!"),
                        (0, "Depois de uma queda dessas, você parece bem."),
                        (0, "{parceiro}, está tudo bem?"),
                        (0, "Uau, você está bem!"),
                        (0, "Você voou? Assim não vale! Bem, acho que vale..."),
                        (0, "Vamos lá!"),
                    ],
                );
            } else {
                c.trecho_canion(
                    CenaCanion::Chao(false),
                    0,
                    &[
                        (0, "Ai!"),
                        (0, "Depois de uma queda dessas, até que ele parece bem."),
                        (0, "{parceiro}, está tudo bem?"),
                        (0, "Deve ter doído... Desculpe."),
                        (0, "Vamos lá!"),
                    ],
                );
            }
        }
        (142, _) if c.flag(150) && !c.flag(224) => {
            // 400662, retorno forçado após o duelo. Recuperar também um
            // cartão antigo que já gravou 150, mas ainda não recebeu 224.
            c.mudar(352, 0);
            c.visita_canion.proxima = Some((CenaCanion::Resgate, 0));
            c.enfileirar_trecho(&encontro(142, 146).unwrap().falas, 0..22);
        }
        (142, _) if c.etapa(352) == 60 => {
            c.mudar(352, 0);
            c.trecho_canion(
                CenaCanion::Desembarque,
                0,
                &[(0, "Ouço uma voz lá no fundo. Essa voz é...!")],
            );
        }
        (142, _) if c.etapa(352) == 61 => {
            c.mudar(352, 0);
            // Apenas uma tomada, sem texto. O ator se aproxima da praia.
            c.trecho_canion(CenaCanion::Atracar, 0, &[(255, "")]);
        }
        (204, _) if (ponto || cel == 55) && c.flag(224) => return barco(j, a),
        (39, 51)
            if c.flags.contains(&175)
                && c.flags.contains(&180)
                && !c.flags.contains(&182)
                && !c.recrutou(35) =>
        {
            c.grito()
        }
        (48, 51) if c.flag(175) => {
            let textos = [
                (0, "Será que é o elevador que está levantando o chão?"),
                (0, "[X] Subir no elevador    [C] Ficar"),
            ];
            let inicio = usize::from(!c.flag(182) || c.flag(235));
            c.trecho_canion(CenaCanion::CabineOgro, inicio as u8, &textos[inicio..]);
            fx = Viagem(37, 3);
        }
        (129, 51) if c.iniciar_ninho() => {}
        _ if !ok || !ponto => return false,
        (135 | 142 | 152, 81) => return barco(j, a),
        (43 | 128, 81) => c.falas.push_back((
            0,
            "Leste • Elevador     Oeste • Cuidado com o precipício".into(),
        )),
        (43 | 128, 82) => c
            .falas
            .push_back((0, "Cuidado com os desabamentos!".into())),
        (38, 81) => c.falas.push_back((0, "Noroeste • Terra Gelada".into())),
        (37, 81) => {
            c.trecho_canion(
                CenaCanion::CabineOgro,
                0,
                &[
                    (255, "Elevador"),
                    (0, "[X] Descer à fortaleza    [C] Ficar"),
                ],
            );
            fx = Viagem(48, 1);
        }
        (38, 82) | (41 | 129, 81) => {
            let menu = match a {
                38 => (Descer, "[X] Subir à cobertura    [C] Descer    [Esc] Ficar"),
                41 => (
                    Subir,
                    "[X] Ir à cobertura    [C] Subir um andar    [Esc] Ficar",
                ),
                _ => (
                    Cobertura,
                    "[X] Descer um andar    [C] Descer dois andares    [Esc] Ficar",
                ),
            };
            fx = menu.0;
            c.trecho_canion(CenaCanion::Elevador, 0, &[(255, "Elevador"), (0, menu.1)]);
        }
        _ => c.falas.push_back((0, "Não acontece nada.".into())),
    }
    j.pc.canion = fx;
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
/// Ao fechar a fala 2, o plano do ninho primeiro mostra a aproximação.
/// Sem o plano visual, o mesmo caminho atende ao ensaio de diálogo.
pub fn duelo_ninho(j: &mut crate::jogo::Jogo) -> bool {
    let Some(n) = j.f.campanha.adversario_ninho() else {
        return false;
    };
    j.modo = crate::jogo::Modo::Atlas;
    j.desafiar(n, 129);
    true
}

/// Fazer o combate começar só depois da ordem e do reposicionamento.
pub fn duelo_formacao(j: &mut crate::jogo::Jogo) -> bool {
    let c = &mut j.f.campanha;
    if c.local != Some(47)
        || c.visita_canion.em_formacao
        || c.flag(175)
        || !matches!(c.fala_canion(), Some((CenaCanion::Formacao(5..=7), 0)))
    {
        return false;
    }
    c.visita_canion.em_formacao = true;
    j.modo = crate::jogo::Modo::Atlas;
    j.desafiar(vigias_ogro(47)[0], 47);
    true
}

/// Seleciona a viagem, mas só a publica depois do movimento da cabine.
/// Esc e elevador emperrado continuam no fluxo normal de diálogo.
pub fn destino_elevador(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
) -> Option<(usize, usize)> {
    use crate::janela::*;
    use EventoCanion::*;
    let c = &j.f.campanha;
    if c.fala_canion() == Some((CenaCanion::CabineOgro, 1)) {
        if !k.nova(OK | CLICK) || k.nova(VOLTAR | COMPARAR) {
            return None;
        }
        let destino = match j.pc.canion {
            Viagem(37, 3) if c.local == Some(48) && c.flag(175) => (37, 3),
            Viagem(48, 1) if c.local == Some(37) && c.flag(176) => (48, 1),
            _ => return None,
        };
        j.pc.canion = Fora;
        return Some(destino);
    }
    if c.fala_canion() != Some((CenaCanion::Elevador, 1))
        || k.nova(VOLTAR)
        || !k.nova(OK | CLICK | COMPARAR)
    {
        return None;
    }
    let destino = match (j.pc.canion, k.nova(COMPARAR)) {
        (Descer | Cobertura, true) if c.flag(155) => (41, 2),
        (Descer, false) => (129, 0),
        (Subir, false) if c.flag(155) => (129, 0),
        (Subir, true) if c.flag(155) => (38, 2),
        (Cobertura, false) => (38, 2),
        _ => return None,
    };
    j.pc.canion = Fora;
    Some(destino)
}

pub fn avancar_canion(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::*;
    use EventoCanion::*;
    if j.f.campanha.mais_falas() || !k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        return false;
    }
    if j.f.campanha.fala_canion() == Some((CenaCanion::Ninho, 2)) {
        return duelo_ninho(j);
    }
    if matches!(
        j.f.campanha.fala_canion(),
        Some((CenaCanion::Formacao(_), 0))
    ) {
        return duelo_formacao(j);
    }
    if let Some((area, entrada)) = destino_whamon(j, k) {
        j.f.campanha.concluir_whamon(area, entrada);
        j.modo = crate::jogo::Modo::Atlas;
        return true;
    }
    if matches!(
        j.f.campanha.fala_canion(),
        Some((CenaCanion::CaisVila, 4) | (CenaCanion::VoltaMar, 1))
    ) {
        j.pc.canion = Fora;
        j.f.campanha.proxima_fala();
        j.modo = crate::jogo::Modo::Atlas;
        return true;
    }
    if let Some((area, entrada)) = destino_elevador(j, k) {
        j.f.campanha.concluir_elevador(area, entrada);
        j.modo = crate::jogo::Modo::Atlas;
        return true;
    }
    if j.f.campanha.fala_canion() == Some((CenaCanion::CabineOgro, 1)) {
        j.pc.canion = Fora;
        if !k.nova(VOLTAR | COMPARAR) && !j.f.campanha.flag(176) {
            j.f.campanha.trecho_canion(
                CenaCanion::CabineOgro,
                2,
                &[(0, "Não acontece nada... Isso não é bom.")],
            );
            return crate::original::continuacao(j);
        }
        j.f.campanha.proxima_fala();
        j.modo = crate::jogo::Modo::Atlas;
        return true;
    }
    let fx = std::mem::take(&mut j.pc.canion);
    if k.nova(VOLTAR) && !matches!(fx, Guarda | Balsa) {
        return false;
    }
    let segunda = k.nova(COMPARAR | VOLTAR);
    let c = &mut j.f.campanha;
    let dest = match fx {
        Fora => return false,
        Guarda if !segunda => {
            c.mudar(199, 1);
            j.modo = crate::jogo::Modo::Atlas;
            j.desafiar(dados().canion.guarda.npc(), 40);
            return true;
        }
        Guarda => {
            c.trecho_canion(CenaCanion::Guarda, 10, &[(0, "Continue de guarda, então!")]);
            return crate::original::continuacao(j);
        }
        Viagem(_, _) if segunda => {
            j.modo = crate::jogo::Modo::Atlas;
            return true;
        }
        Viagem(a, b) => (a, b),
        Balsa if matches!(c.fala_canion(), Some((CenaCanion::ConviteMar, 11 | 13))) => {
            if segunda {
                c.trecho_canion(CenaCanion::ConviteMar, 14, &[(146, "Entendo.")]);
            } else {
                c.trecho_canion(
                    CenaCanion::ConviteMar,
                    15,
                    &[(146, "Então subam nas minhas costas."), (0, "Vamos!")],
                );
            }
            return crate::original::continuacao(j);
        }
        Balsa | Cais => return false,
        Descer | Cobertura => {
            c.trecho_canion(
                CenaCanion::Elevador,
                2,
                &[(0, "O quê?"), (0, "Não acontece nada.")],
            );
            return crate::original::continuacao(j);
        }
        Subir => {
            // 41/81, 135790 ou 136190. Remover a pedra não faz a
            // cabine partir, é preciso apertar o botão outra vez.
            c.trecho_canion(
                CenaCanion::Elevador,
                2,
                &[
                    (0, "Não acontece nada."),
                    (0, "Tem uma pedra presa na máquina. Será que é isso?"),
                    (255, "Retirei a pedra!"),
                    (0, "Agora deve funcionar!"),
                ],
            );
            return crate::original::continuacao(j);
        }
    };
    c.embarque = Some(dest);
    j.modo = crate::jogo::Modo::Atlas;
    true
}

#[cfg(test)]
mod testes_canion {
    use super::*;
    use crate::janela::{Teclas, COMPARAR, OK, VOLTAR};
    use crate::jogo::Jogo;
    use CenaCanion::*;

    fn jogo() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j
    }

    fn acionar(j: &mut Jogo, area: usize, celula: u8) -> bool {
        j.f.campanha.campo(area, celula, 1);
        cena_canion(j, area, celula, &[], celula >= 81, celula >= 81)
    }

    fn tecla(novas: u32) -> Teclas {
        Teclas {
            novas,
            ..Default::default()
        }
    }

    #[test]
    fn convite_do_gelo_recusa_repeticao_e_volta_antes_da_luta() {
        let mut j = jogo();
        j.f.amigo = 3;
        assert!(!acionar(&mut j, 135, 81));
        j.f.campanha.marcar(175);
        assert!(!acionar(&mut j, 135, 0));
        assert!(acionar(&mut j, 135, 81));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((ConviteMar, 0)));
        c.apresentar_whamon();
        assert!(c.flag(352) && !c.flag(235));
        for i in 1..=11 {
            let (ator, texto) = c.proxima_fala().unwrap();
            assert_eq!(c.fala_canion(), Some((ConviteMar, i)));
            if i == 5 {
                assert_eq!(ator, 0);
                assert!(texto.contains("{parceiro}") && texto.contains("Agumon"));
            }
            assert!(c.travessia().is_none());
        }
        assert!(avancar_canion(&mut j, tecla(COMPARAR)));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((ConviteMar, 14)));
        assert!(c.proxima_fala().is_none());
        assert!(c.travessia().is_none());
        assert!(acionar(&mut j, 135, 81));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((ConviteMar, 12)));
        assert_eq!(c.proxima_fala().unwrap().0, 0);
        assert_eq!(c.fala_canion(), Some((ConviteMar, 13)));
        assert!(avancar_canion(&mut j, tecla(OK)));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((ConviteMar, 15)));
        assert_eq!(c.proxima_fala().unwrap().0, 0);
        assert_eq!(c.fala_canion(), Some((ConviteMar, 16)));
        assert!(c.travessia().is_none());
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.travessia(), Some((142, 1)));
        assert!(c.travessia().is_none());
        // A viagem pendente sobrevive à serialização sem usar um cartão real.
        *c = serde_json::from_slice(&serde_json::to_vec(&*c).unwrap()).unwrap();
        assert!(acionar(&mut j, 142, 0));
        assert_eq!(j.f.campanha.fala_canion(), Some((Desembarque, 0)));
        assert!(j.f.campanha.proxima_fala().is_none());
        assert!(!acionar(&mut j, 142, 0));
        assert!(j.f.campanha.submarino());
        assert!(acionar(&mut j, 142, 81));
        assert_eq!(j.f.campanha.fala_canion(), Some((VoltaMar, 0)));
        assert!(j.f.campanha.proxima_fala().is_some());
        assert!(avancar_canion(&mut j, tecla(OK)));
        assert_eq!(j.f.campanha.travessia(), Some((204, 0)));
        assert!(!acionar(&mut j, 204, 55));
        assert!(acionar(&mut j, 135, 81));
        assert_eq!(j.f.campanha.fala_canion(), Some((ConviteMar, 12)));
        assert!(!j.f.campanha.flag(150) && !j.f.campanha.flag(224));
    }

    #[test]
    fn tunel_separa_o_gatilho_os_dois_agumon_e_o_credito() {
        let mut j = jogo();
        assert!(!acionar(&mut j, 25, 51));
        j.f.campanha.marcar(150);
        assert!(!j.f.campanha.flag(224));
        let antes = j.f.campanha.prosperidade();
        assert!(!acionar(&mut j, 25, 0));
        let mut ns = vec![];
        j.f.campanha.povoar_hora(25, 12, &mut ns);
        assert_eq!(ns.len(), 3);
        assert_eq!(ns[2].p, (483.403, 397.318));
        assert!(!falar_canion(&mut j, 25, ns[2]));
        assert!(acionar(&mut j, 25, 51));
        assert!(j.fala.contains("deixem tudo"));
        let c = &mut j.f.campanha;
        let ids = [3, 3, 154];
        for i in 0..=5 {
            assert_eq!(c.fala_canion(), Some((CenaCanion::Tunel, i)));
            assert!(!c.ogremon_caidos());
            if i < 5 {
                assert!(c.vitoria_bando(25, ids).is_none());
                assert!(c.proxima_fala().is_some());
            }
        }
        let g = c.grupo_roteiro(25, 3).unwrap();
        assert_eq!(g.map(|n| n.id), ids);
        assert_eq!(g.map(|n| n.pv), [500, 500, 3600]);
        assert_eq!(g.map(|n| n.bits), [200, 200, 50]);
        assert_eq!(
            g.map(|n| n.p),
            [(391.294, 337.750), (501.788, 339.327), (460.717, 358.052)]
        );
        let mut derrota = c.clone();
        assert!(derrota.proxima_fala().is_none());
        assert!(!derrota.ogremon_caidos() && !derrota.flag(234));
        assert!(derrota.vitoria_bando(25, ids).is_none());
        assert!(c.vitoria_bando(25, [154, 3, 3]).is_none());
        assert!(c.vitoria_bando(25, ids).is_some());
        assert!(c.vitoria_bando(25, ids).is_none());
        for i in 6..=21 {
            c.creditar_ogremon();
            let (ator, _) = c.proxima_fala().unwrap();
            assert_eq!(c.fala_canion(), Some((CenaCanion::Tunel, i)));
            assert_eq!(c.prosperidade(), antes);
            assert!(c.ogremon_caidos() && !c.flag(234));
            c.povoar_hora(25, 21, &mut ns);
            assert_eq!(ns.len(), if i == 21 { 2 } else { 3 });
            assert_eq!([ns[0].p, ns[1].p], [g[0].p, g[1].p]);
            if i <= 18 {
                assert_eq!(ns[2].p, (461.965, 409.526));
            } else if i <= 20 {
                assert_eq!(ns[2].p, (462.191, 390.244));
            } else {
                assert_eq!(ator, 255);
            }
        }
        let mut sem_camera = c.clone();
        assert!(sem_camera.proxima_fala().is_none());
        assert_eq!(sem_camera.prosperidade(), antes + 2);
        c.creditar_ogremon();
        c.creditar_ogremon();
        assert!(c.proxima_fala().is_none());
        assert!(c.flag(234) && c.flag(150) && c.recrutou(34));
        assert!(c.travessia().is_none());
        assert!(!acionar(&mut j, 25, 51));
        for (indice, evento, msg) in [
            (1, 10, "O chefe"),
            (0, 9, "Eu me rendo"),
            (1, 10, "O chefe"),
        ] {
            let mut atores = vec![g[2]];
            j.f.campanha.povoar_hora(25, 12, &mut atores);
            assert_eq!(atores.len(), 2);
            assert!(atores.iter().all(|n| n.id == 3 && !n.combate));
            assert!(falar_canion(&mut j, 25, atores[indice]));
            assert_eq!(j.f.campanha.fala_canion(), Some((Vencido(evento), 0)));
            assert!(j.fala.contains(msg));
            assert!(j.f.campanha.proxima_fala().is_none());
            assert_eq!(j.f.campanha.prosperidade(), antes + 2);
        }
        let c = &mut j.f.campanha;
        c.entrar(24);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut ns = crate::elenco::Elenco::novo(&dir).em(25, 12);
        c.povoar_hora(25, 12, &mut ns);
        assert!(!c.ogremon_caidos());
        assert_eq!(ns.len(), 3);
        assert!(ns.iter().all(|n| n.id == 80));
        j.f.campanha = derrota;
        assert!(!acionar(&mut j, 25, 51));
        assert!(!acionar(&mut j, 25, 0));
        assert!(acionar(&mut j, 25, 51));
    }

    #[test]
    fn pressentimento_do_monte_nao_concede_travessia() {
        let mut j = jogo();
        let c = &mut j.f.campanha;
        c.marcar(238);
        c.marcar(150);
        c.entrar(7);
        assert!(!oferecer_atalho(&mut j, 7));
        j.f.campanha.entrar(23);
        assert!(oferecer_atalho(&mut j, 23));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((Pressentimento, 0)));
        assert_eq!(c.proxima_fala().unwrap().0, 0);
        assert_eq!(c.fala_canion(), Some((Pressentimento, 1)));
        assert!(c.proxima_fala().is_none() && c.travessia().is_none());
        c.marcar(234);
        assert!(oferecer_atalho(&mut j, 23));
        assert!(matches!(j.pc.tunel, EventoTunel::Travessia(23)));
    }

    #[test]
    fn praca_jornalista_e_patrulha_mantem_os_outros_moradores() {
        let mut j = jogo();
        let c = &mut j.f.campanha;
        c.marcar(234);
        c.marcar(235);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let base = crate::elenco::Elenco::novo(&dir).em(180, 12);
        let mut ns = base.clone();
        c.povoar_hora(180, 12, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [16, 155, 154]);
        let shell = ns[1];
        let ogro = ns[2];
        let antes = c.prosperidade();
        assert!(!c.flag(78));
        assert!(falar_canion(&mut j, 180, shell));
        let c = &mut j.f.campanha;
        assert!(c.flag(78));
        assert_eq!(c.fala_canion(), Some((Jornalista, 0)));
        for i in 1..=2 {
            assert_eq!(c.proxima_fala().unwrap().0, 155);
            assert_eq!(c.fala_canion(), Some((Jornalista, i)));
        }
        assert!(c.proxima_fala().is_none());
        c.sorte = 2;
        for _ in 0..2 {
            c.povoar_hora(180, 12, &mut ns);
            assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [16, 155, 154]);
        }
        assert!(falar_canion(&mut j, 180, shell));
        assert_eq!(j.f.campanha.fala_canion(), Some((Jornalista, 3)));
        assert!(j.f.campanha.proxima_fala().is_none());
        assert!(falar_canion(&mut j, 180, ogro));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((Patrulha, 0)));
        assert_eq!(c.proxima_fala().unwrap().0, 154);
        assert_eq!(c.fala_canion(), Some((Patrulha, 1)));
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.prosperidade(), antes);
        for (sorte, esperado) in [(2, vec![16, 155]), (3, vec![16, 154, 155])] {
            c.entrar(204);
            c.entrar(180);
            c.sorte = sorte;
            ns = base.clone();
            c.povoar_hora(180, 12, &mut ns);
            assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), esperado);
        }
        c.entrar(204);
        c.entrar(180);
        c.sorte = 3;
        c.marcar(237);
        c.marcar(232);
        ns = base;
        c.povoar_hora(180, 12, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [16, 157, 152]);
        assert!(!falar_canion(&mut j, 180, ogro));
    }

    #[test]
    fn nova_fortaleza_dois_gabumon_antes_do_guarda_costas() {
        let mut j = jogo();
        j.f.campanha.marcar(175);
        assert!(!acionar(&mut j, 143, 0));
        assert!(acionar(&mut j, 143, 51));
        let c = &mut j.f.campanha;
        let ids = [154, 139, 112];
        for i in 0..=15 {
            assert_eq!(c.fala_canion(), Some((NovaFortaleza, i)));
            let mut ns = vec![];
            c.povoar_hora(143, 12, &mut ns);
            assert_eq!(
                ns.iter().map(|n| n.id).collect::<Vec<_>>(),
                if i < 12 { [154, 139, 139] } else { ids }
            );
            if i == 11 {
                assert_eq!(ns[1].p, (365.211, 233.158));
                assert_eq!(ns[2].p, (255.586, 230.305));
            }
            if i == 12 {
                assert_eq!(ns[1].p, (312.115, 282.800));
                assert_eq!(ns[2].p, (255.586, 230.305));
            }
            if i < 15 {
                assert!(c.vitoria_bando(143, ids).is_none());
                assert!(c.proxima_fala().is_some());
            }
        }
        let g = c.grupo_roteiro(143, 154).unwrap();
        assert_eq!(g.map(|n| n.id), ids);
        assert_eq!(g.map(|n| n.pv), [4400, 1800, 4500]);
        assert_eq!(g.map(|n| n.bits), [100, 100, 2800]);
        assert_eq!(g[1].p, (312.115, 282.800));
        let mut derrota = c.clone();
        assert!(derrota.proxima_fala().is_none());
        assert!(derrota.vitoria_bando(143, ids).is_none());
        assert!(!derrota.flag(150) && derrota.travessia().is_none());
        assert!(c.vitoria_bando(143, [154, 139, 139]).is_none());
        assert!(c.vitoria_bando(143, ids).is_some());
        assert!(c.vitoria_bando(143, ids).is_none());
        for i in 16..=18 {
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_canion(), Some((NovaFortaleza, i)));
            let mut ns = vec![];
            c.povoar_hora(143, 12, &mut ns);
            assert_eq!(ns.len(), if i == 18 { 0 } else { 3 });
            assert!(!c.flag(150) && c.travessia().is_none());
        }
        c.perseguir_ogremon();
        c.perseguir_ogremon();
        assert!(c.flag(150) && !c.flag(224) && c.submarino());
        assert!(c.travessia().is_none());
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.travessia(), Some((142, 0)));
        assert!(c.travessia().is_none());
        j.f.campanha = derrota;
        assert!(!acionar(&mut j, 143, 51));
        assert!(!acionar(&mut j, 143, 0));
        assert!(acionar(&mut j, 143, 51));
    }

    #[test]
    fn retorno_da_luta_e_credito_so_depois_do_anuncio() {
        let mut j = jogo();
        j.f.campanha.marcar(175);
        j.f.campanha.marcar(150);
        let antes = j.f.campanha.prosperidade();
        assert!(acionar(&mut j, 142, 0));
        let c = &mut j.f.campanha;
        for i in 0..=21 {
            assert_eq!(c.fala_canion(), Some((Resgate, i)));
            assert_eq!(c.submarino(), i <= 9);
            let mut ns = Vec::new();
            c.povoar_hora(142, 12, &mut ns);
            assert_eq!(ns.iter().filter(|n| n.id == 146).count(), 1);
            assert_eq!(ns.iter().any(|n| n.id == 154), i <= 9);
            assert!(!c.flag(224) && !c.flag(672));
            assert_eq!(c.prosperidade(), antes);
            assert!(c.travessia().is_none());
            assert_eq!(c.proxima_fala().is_some(), i < 21);
        }
        assert_eq!(c.travessia(), Some((135, 0)));
        assert!(c.recrutou(24) && !c.recrutou(34));
        assert_eq!(c.prosperidade(), antes + 2);
        *c = serde_json::from_slice(&serde_json::to_vec(&*c).unwrap()).unwrap();
        assert!(!acionar(&mut j, 135, 81));
        assert!(!acionar(&mut j, 143, 51));
        assert!(!acionar(&mut j, 142, 0));
        assert!(!j.f.campanha.submarino());
        assert_eq!(j.f.campanha.prosperidade(), antes + 2);
    }

    #[test]
    fn balsa_cancelamento_dois_destinos_e_retorno_sem_cobranca() {
        let mut j = jogo();
        let saldo = j.f.dinheiro;
        j.f.campanha.marcar(224);
        // A variante da vila 204 informa o cais pelo argumento ponto.
        j.f.campanha.campo(204, 0, 1);
        assert!(cena_canion(&mut j, 204, 0, &[], true, false));
        let c = &mut j.f.campanha;
        c.apresentar_whamon();
        assert!(c.flag(83));
        for i in 0..=4 {
            assert_eq!(c.fala_canion(), Some((CaisVila, i)));
            if i != 4 {
                assert!(c.proxima_fala().is_some());
            }
        }
        assert!(avancar_canion(&mut j, tecla(VOLTAR)));
        assert!(j.f.campanha.travessia().is_none());
        assert!(!acionar(&mut j, 204, 55));
        for (k, area, entrada) in [(OK, 152, 1), (COMPARAR, 142, 2)] {
            assert!(!acionar(&mut j, 204, 0));
            assert!(acionar(&mut j, 204, 55));
            assert_eq!(j.f.campanha.fala_canion(), Some((CaisVila, 3)));
            assert!(destino_whamon(&mut j, tecla(k)).is_none());
            assert_eq!(j.f.campanha.proxima_fala().unwrap().0, 0);
            assert!(avancar_canion(&mut j, tecla(k)));
            assert_eq!(j.f.campanha.travessia(), Some((area, entrada)));
            if area == 142 {
                assert!(acionar(&mut j, 142, 0));
                assert_eq!(j.f.campanha.fala_canion(), Some((Atracar, 0)));
                assert!(j.f.campanha.proxima_fala().is_none());
                assert!(!acionar(&mut j, 142, 0));
            }
            for escolha in [COMPARAR, OK] {
                assert!(acionar(&mut j, area, 81));
                assert_eq!(j.f.campanha.fala_canion(), Some((VoltaMar, 0)));
                assert_eq!(j.f.campanha.proxima_fala().unwrap().0, 0);
                assert!(avancar_canion(&mut j, tecla(escolha)));
                assert_eq!(
                    j.f.campanha.travessia(),
                    (escolha == OK).then_some((204, 0))
                );
            }
        }
        assert_eq!(j.f.dinheiro, saldo);
    }

    #[test]
    fn ovo_mistico_no_bau_so_marca_672_quando_cabe() {
        use crate::bolsa;
        let mut j = jogo();
        j.f.campanha.marcar(150);
        j.f.campanha.marcar(224);
        j.f.campanha.baus_canion(143, &mut j.f.no_chao);
        assert_eq!(j.f.no_chao.len(), 1);
        assert_eq!(j.f.no_chao[0].item, 110);
        assert_eq!(j.f.no_chao[0].pos, (486.676, 154.516));
        assert!(bolsa::receber(&mut j.f, 110, 99));
        bolsa::recolher(&mut j, 0);
        assert!(!j.f.campanha.flag(672));
        assert_eq!(j.f.no_chao.len(), 1);
        assert!(bolsa::mudar(&mut j.f, 110, -1));
        bolsa::recolher(&mut j, 0);
        assert_eq!(bolsa::quantidade(&j.f, 110), 99);
        assert!(j.f.campanha.flag(672));
        j.f.campanha.baus_canion(143, &mut j.f.no_chao);
        assert!(j.f.no_chao.is_empty());
    }

    #[test]
    fn guarita_recusa_derrota_vitoria_e_ingresso_em_visitas_separadas() {
        let mut j = jogo();
        let n = dados().canion.guarda.npc();
        j.f.campanha.entrar(40);
        assert!(falar_canion(&mut j, 40, n));
        assert!(j.f.campanha.flag(199));
        assert_eq!(j.f.campanha.fala_canion(), Some((Guarda, 4)));
        for i in 5..=9 {
            assert!(j.f.campanha.proxima_fala().is_some());
            assert_eq!(j.f.campanha.fala_canion(), Some((Guarda, i)));
        }
        assert!(avancar_canion(&mut j, tecla(COMPARAR)));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((Guarda, 10)));
        assert!(c.proxima_fala().is_none());
        assert!(c.vitoria(40, 3).is_none());
        assert!(c.portao_ogro(40) && c.travessia().is_none());
        assert!(falar_canion(&mut j, 40, n));
        assert_eq!(j.f.campanha.fala_canion(), Some((Guarda, 7)));
        while j.f.campanha.mais_falas() {
            j.f.campanha.proxima_fala();
        }
        assert!(avancar_canion(&mut j, tecla(OK)));
        assert!(j.luta.is_some());
        let c = &mut j.f.campanha;
        let mut derrota = c.clone();
        assert!(derrota.proxima_fala().is_none());
        assert!(derrota.vitoria(40, 3).is_none());
        assert!(derrota.portao_ogro(40));
        assert!(c.vitoria(40, 3).is_some());
        assert!(c.vitoria(40, 3).is_none());
        for i in 11..=16 {
            assert_ne!(c.proxima_fala().unwrap().0, 154);
            assert_eq!(c.fala_canion(), Some((Guarda, i)));
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.portao_ogro(40) && c.travessia().is_none());
        let mut ns = Vec::new();
        c.elenco_canion(40, &mut ns);
        assert!(ns.is_empty());
        for repetiu in [false, true] {
            let mut c = if repetiu {
                j.f.campanha.clone()
            } else {
                Campanha::default()
            };
            c.entrar(41);
            c.marcar(198);
            c.entrar(40);
            c.guarda_ogro();
            for i in 0..=3 {
                assert!(c.proxima_fala().is_some());
                assert_eq!(c.fala_canion(), Some((Guarda, i)));
                assert!(c.portao_ogro(40) && c.travessia().is_none());
            }
            assert!(c.proxima_fala().is_none());
            assert_eq!(c.flag(199), repetiu);
            assert!(c.flag(200));
            assert_eq!(c.travessia(), Some((45, 0)));
            assert!(c.travessia().is_none());
        }
    }

    #[test]
    fn guardas_separados_do_bando_e_da_copia() {
        let mut c = Campanha::default();
        c.marcar(200);
        for (area, ids) in [(45, [139; 3]), (46, [139, 139, 3]), (47, [3; 3])] {
            let mut ns = Vec::new();
            c.povoar_hora(area, 21, &mut ns);
            assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), ids);
            for n in ns.iter().copied() {
                assert!(n.combate);
                let f = c.adversario(area, n.id).unwrap();
                assert_eq!((f.pv, f.bits), (1100, if n.id == 139 { 100 } else { 400 }));
                if area != 47 {
                    assert!(c.sentinela(area, n));
                    assert_eq!(c.proxima_fala().unwrap().0, n.id);
                    assert_eq!(c.fala_canion(), Some((Sentinela, 0)));
                    assert!(c.proxima_fala().is_none());
                }
            }
            c.marcar(175);
            c.elenco_canion(area, &mut ns);
            assert!(ns.is_empty());
            c.flags.retain(|&f| f != 175);
        }
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let elenco = crate::elenco::Elenco::novo(&dir);
        let mut ns = elenco.em(48, 8);
        c.povoar_hora(48, 8, &mut ns);
        assert_eq!(ns.iter().filter(|n| n.id == 3 && n.combate).count(), 2);
        assert_eq!(ns.iter().filter(|n| n.id == 3 && !n.combate).count(), 2);
        for n in ns {
            assert_eq!(c.sentinela(48, n), n.combate);
            while c.proxima_fala().is_some() {}
            assert!(c.grupo_roteiro(48, n.id).is_none());
        }
        for a in [39, 127] {
            let mut ns = elenco.em(a, 22);
            c.povoar_hora(a, 22, &mut ns);
            let n = *ns.iter().find(|n| n.id == 80).unwrap();
            assert!(c.sentinela(a, n));
            assert_eq!(c.proxima_fala().unwrap().0, 80);
            assert_eq!(c.fala_canion(), Some((Sentinela, 0)));
            let f = c.adversario(a, 80).unwrap();
            assert_eq!((f.pv, f.pm, f.bits), (1000, 2100, 300));
            assert_eq!(f.golpes, [2, 46, 42, 18]);
            assert!(c.proxima_fala().is_none());
        }
    }

    #[test]
    fn tres_formacoes_preservam_as_ocorrencias_ao_encerrar() {
        for (i, n) in vigias_ogro(47).into_iter().enumerate() {
            let mut j = jogo();
            j.f.campanha.entrar(47);
            let evento = i as u8 + 5;
            assert!(falar_canion(&mut j, 47, n));
            assert_eq!(j.f.campanha.fala_canion(), Some((Formacao(evento), 0)));
            let ns = formacao_ogro(evento);
            assert_eq!(ns[i].p, n.p);
            assert_eq!(
                ns.iter()
                    .zip(vigias_ogro(47))
                    .filter(|(a, b)| a.p != b.p)
                    .count(),
                2
            );
            assert!(j.f.campanha.vitoria_bando(47, [3; 3]).is_none());
            assert!(duelo_formacao(&mut j));
            assert!(!duelo_formacao(&mut j));
            let c = &mut j.f.campanha;
            let grupo = c.grupo_roteiro(47, 3).unwrap();
            assert_eq!(grupo.map(|n| n.p), vigias_ogro(47).map(|n| n.p));
            assert!(c.vitoria_bando(47, [3, 3, 139]).is_none());
            assert!(c.vitoria_bando(47, [3; 3]).is_some());
            assert!(c.vitoria_bando(47, [3; 3]).is_none());
            assert!(c.proxima_fala().unwrap().1.is_empty());
            assert_eq!(c.fala_canion(), Some((Formacao(evento), 1)));
            assert!(c.proxima_fala().is_none());
            assert!(!c.flag(175) && !c.flag(176));
        }
    }

    #[test]
    fn elevador_e_fuga_em_marcos_distintos() {
        let mut j = jogo();
        j.f.campanha.marcar(200);
        assert!(acionar(&mut j, 48, 52));
        let c = &mut j.f.campanha;
        assert_eq!(c.fala_canion(), Some((Fortaleza, 0)));
        assert!(c.vitoria_bando(48, [154, 3, 3]).is_none());
        while c.mais_falas() {
            c.proxima_fala();
        }
        let mut derrota = c.clone();
        assert!(derrota.proxima_fala().is_none());
        assert!(derrota.grupo_roteiro(48, 154).is_none());
        assert!(!derrota.flag(175) && !derrota.flag(176));
        assert!(c.vitoria_bando(48, [154, 3, 3]).is_some());
        for i in 5..=11 {
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_canion(), Some((Fortaleza, i)));
            assert_eq!(c.flag(176), i >= 10);
            assert!(!c.flag(175));
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.flag(175));
        assert!(acionar(&mut j, 48, 51));
        assert_eq!(j.f.campanha.fala_canion(), Some((CabineOgro, 1)));
        assert!(avancar_canion(&mut j, tecla(COMPARAR)));
        assert!(j.f.campanha.travessia().is_none());
        assert!(acionar(&mut j, 48, 51));
        assert!(avancar_canion(&mut j, tecla(OK)));
        assert_eq!(j.f.campanha.travessia(), Some((37, 3)));
        assert!(acionar(&mut j, 37, 81));
        assert_eq!(j.f.campanha.fala_canion(), Some((CabineOgro, 0)));
        assert!(j.f.campanha.flag(180) && !j.f.campanha.flag(181));
        assert!(j.f.campanha.proxima_fala().is_some());
        assert!(avancar_canion(&mut j, tecla(OK)));
        assert_eq!(j.f.campanha.travessia(), Some((48, 1)));
        j.f.campanha.entrar(48);
        assert!(!j.f.campanha.flag(180) && j.f.campanha.flag(181));
    }

    #[test]
    fn voz_anonima_e_credito_so_ao_fechar_anuncio() {
        let mut j = jogo();
        j.f.campanha.marcar(175);
        let n = dados().canion.alto;
        let mut atores = Vec::new();
        n.inserir(&mut atores, false, None);
        let n = atores[0];
        assert!(!acionar(&mut j, 39, 51));
        assert!(!falar_canion(&mut j, 39, n));
        j.f.campanha.marcar(180);
        assert!(acionar(&mut j, 39, 51));
        for i in 0..=10 {
            let c = &mut j.f.campanha;
            assert_eq!(c.fala_canion(), Some((Voz, i)));
            assert!(!c.flag(182));
            assert_eq!(c.proxima_fala().is_some(), i < 10);
        }
        assert!(j.f.campanha.flag(182));
        assert!(!acionar(&mut j, 39, 51));
        j.f.campanha.entrar(127);
        assert!(!falar_canion(&mut j, 127, n));
        j.f.campanha.entrar(37);
        j.f.campanha.entrar(48);
        j.f.campanha.entrar(127);
        let n = encontro(127, 155).unwrap().ator;
        n.inserir(&mut atores, false, None);
        assert!(falar_canion(&mut j, 127, atores[0]));
        let c = &mut j.f.campanha;
        let antes = c.prosperidade();
        for i in 0..12 {
            assert_eq!(c.fala_canion(), Some((Shellmon, i)));
            assert_eq!(c.interlocutor_presente(), i < 11);
            assert_eq!(c.prosperidade(), antes);
            assert_eq!(c.proxima_fala().is_some(), i < 11);
        }
        assert!(c.recrutou(35));
        assert_eq!(c.prosperidade(), antes + 2);
        assert!(!falar_canion(&mut j, 127, atores[0]));
    }

    #[test]
    fn tres_recuos_e_descoberta_so_ao_fechar() {
        for celula in 51..=53 {
            let mut j = jogo();
            assert!(acionar(&mut j, 36, celula));
            assert_eq!(j.f.campanha.fala_canion(), Some((Perigo(celula), 0)));
            assert!(j.f.campanha.proxima_fala().is_none());
            assert!(!acionar(&mut j, 36, celula));
            assert!(!acionar(&mut j, 36, 0));
            assert!(acionar(&mut j, 36, celula));
            let c = &mut j.f.campanha;
            assert!(c.proxima_fala().is_none());
            c.entrar(204);
            for f in [203, 231, 209, 246] {
                c.marcar(f);
            }
            assert_eq!(c.prosperidade(), 5);
            assert!(!c.rumor());
            c.marcar(204);
            assert!(c.rumor() && c.flag(124) && !c.flag(197));
            for i in 0..2 {
                assert_eq!(c.proxima_fala().unwrap().0, 43);
                assert_eq!(c.fala_canion(), Some((RumorPonte, i)));
            }
            assert!(c.proxima_fala().is_none());
            assert!(acionar(&mut j, 36, celula));
            let c = &mut j.f.campanha;
            for i in 0..3 {
                assert_eq!(c.fala_canion(), Some((Ponte, i)));
                assert!(!c.ponte_canion());
                assert_eq!(c.proxima_fala().is_some(), i != 2);
            }
            assert!(c.ponte_canion() && !c.flag(197));
            assert!(!acionar(&mut j, 36, celula));
            let c = &mut j.f.campanha;
            c.entrar(204);
            assert!(c.rumor() && c.flag(197));
            for (i, ator) in [43, 43, 0, 43, 0].into_iter().enumerate() {
                assert_eq!(c.proxima_fala().unwrap().0, ator);
                assert_eq!(c.fala_canion(), Some((RumorBando, i as u8)));
            }
            assert!(c.proxima_fala().is_none());
        }
    }

    #[test]
    fn tremor_so_rearma_em_54_e_queda_unica() {
        for (amigo, voa, paginas) in [(5, false, 5), (21, true, 6)] {
            let mut j = jogo();
            j.f.amigo = amigo;
            assert!(acionar(&mut j, 43, 53));
            let c = &mut j.f.campanha;
            assert!(c.flag(141) && c.flag(143) && !c.flag(142));
            assert_eq!(c.fala_canion(), Some((Tremor, 0)));
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_canion(), Some((Tremor, 1)));
            assert!(c.proxima_fala().is_none());
            c.entrar(44);
            assert!(!acionar(&mut j, 43, 53));
            assert!(!acionar(&mut j, 43, 54));
            assert!(!j.f.campanha.flag(143));
            assert!(acionar(&mut j, 43, 53));
            let c = &mut j.f.campanha;
            assert_eq!(c.penhasco(), 128);
            assert_eq!(c.fala_canion(), Some((Queda, 0)));
            assert_eq!(c.proxima_fala().unwrap().0, 255);
            assert!(c.travessia().is_none());
            assert!(c.proxima_fala().is_none());
            assert_eq!(c.travessia(), Some((42, 1)));
            assert!(c.travessia().is_none());
            assert!(acionar(&mut j, 42, 0));
            for i in 0..paginas {
                assert_eq!(j.f.campanha.fala_canion(), Some((Chao(voa), i)));
                assert_eq!(j.f.campanha.proxima_fala().is_some(), i + 1 < paginas);
            }
            assert!(!acionar(&mut j, 42, 0));
        }
    }

    #[test]
    fn emboscada_em_ambas_as_variantes_e_fuga_sem_credito() {
        for a in [43, 128] {
            let mut j = jogo();
            assert!(!acionar(&mut j, a, 51));
            j.f.campanha.marcar(197);
            assert!(!acionar(&mut j, a, 52));
            assert!(j.f.campanha.flag(98));
            assert!(!acionar(&mut j, a, 51));
            j.f.campanha.entrar(44);
            assert!(acionar(&mut j, a, 51));
            let c = &mut j.f.campanha;
            assert!(!c.flag(98));
            let ids = [154, 3, 3];
            assert!(c.vitoria_bando(a, ids).is_none());
            while c.mais_falas() {
                c.proxima_fala();
            }
            let mut perdeu = c.clone();
            assert!(perdeu.proxima_fala().is_none());
            assert!(perdeu.grupo_roteiro(a, 154).is_none());
            assert!(!perdeu.flag(155) && !perdeu.flag(198));
            perdeu.entrar(44);
            perdeu.entrar(a);
            assert_eq!(perdeu.etapa(198), 0);
            let ns = c.grupo_roteiro(a, 154).unwrap();
            assert_eq!(ns.map(|n| n.id), ids);
            assert_eq!(ns.map(|n| n.bits), [50, 300, 300]);
            assert_ne!(ns[1].p, ns[2].p);
            assert!(c.vitoria_bando(a, [3, 3, 154]).is_none());
            assert!(c.vitoria_bando(a, ids).is_some());
            assert!(c.vitoria_bando(a, ids).is_none());
            assert_eq!(c.proxima_fala().unwrap().0, 154);
            assert_eq!(c.fala_canion(), Some((Bando, 11)));
            assert_eq!(c.proxima_fala().unwrap().0, 0);
            assert_eq!(c.fala_canion(), Some((Bando, 12)));
            assert!(!c.flag(198) && !c.flag(155));
            assert!(c.proxima_fala().is_none());
            assert!(c.flag(198) && c.flag(155));
            assert_eq!(c.flag(142), a == 128);
            let mut campo = ns.to_vec();
            c.elenco_canion(a, &mut campo);
            assert!(campo.is_empty());
            assert!(!acionar(&mut j, a, 51));
        }
    }

    #[test]
    fn ninho_sem_ator_em_campo_retorno_e_credito_unicos() {
        let mut j = jogo();
        let c = &mut j.f.campanha;
        let mut ns = vec![];
        c.povoar_hora(129, 12, &mut ns);
        assert!(!ns.iter().any(|n| n.id == 143));
        assert!(c.vitoria(129, 143).is_none());
        assert!(acionar(&mut j, 129, 51));
        let c = &mut j.f.campanha;
        assert!(c.adversario_ninho().is_none());
        assert!(c.proxima_fala().is_some());
        assert!(c.proxima_fala().is_some());
        let n = c.adversario_ninho().unwrap();
        assert_eq!((n.id, n.pv, n.bits), (143, 3700, 1000));
        assert!(c.adversario_ninho().is_none());
        let mut perdeu = c.clone();
        assert!(perdeu.proxima_fala().is_none());
        assert!(!perdeu.iniciar_ninho() && !perdeu.flag(221));
        assert!(perdeu.travessia().is_none());
        perdeu.entrar(38);
        perdeu.entrar(129);
        assert!(perdeu.iniciar_ninho());
        assert!(c.vitoria(129, 143).is_some());
        assert!(c.vitoria(129, 143).is_none());
        for i in 3..=16 {
            let (ator, _) = c.proxima_fala().unwrap();
            assert_eq!(c.fala_canion(), Some((Ninho, i)));
            assert_eq!(ator == 255, i == 16);
            assert_eq!(c.prosperidade(), 0);
            assert!(c.travessia().is_none());
        }
        c.creditar_birdramon();
        c.creditar_birdramon();
        assert_eq!(c.prosperidade(), 2);
        assert!(c.travessia().is_none());
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.travessia(), Some((204, 0)));
        assert!(c.travessia().is_none());
        assert!(!c.iniciar_ninho());
    }

    #[test]
    fn cabine_cancelada_bloqueada_e_apos_remover_pedra() {
        let mut j = jogo();
        for a in [38, 129, 41] {
            assert!(acionar(&mut j, a, if a == 38 { 82 } else { 81 }));
            assert_eq!(j.f.campanha.fala_canion(), Some((Elevador, 0)));
            assert!(destino_elevador(&mut j, tecla(OK)).is_none());
            assert!(j.f.campanha.proxima_fala().is_some());
            assert!(!avancar_canion(&mut j, tecla(VOLTAR)));
            assert!(j.f.campanha.proxima_fala().is_none());
            assert!(!j.f.campanha.flag(155));
            assert!(acionar(&mut j, a, if a == 38 { 82 } else { 81 }));
            assert!(j.f.campanha.proxima_fala().is_some());
            assert!(avancar_canion(&mut j, tecla(COMPARAR)));
            assert_eq!(j.f.campanha.fala_canion(), Some((Elevador, 2)));
            while j.f.campanha.mais_falas() {
                j.f.campanha.proxima_fala();
            }
            assert!(!j.f.campanha.flag(155));
            assert!(j.f.campanha.proxima_fala().is_none());
            assert_eq!(j.f.campanha.flag(155), a == 41);
            assert!(j.f.campanha.travessia().is_none());
        }
        for (a, k, destino) in [
            (38, OK, (129, 0)),
            (38, COMPARAR, (41, 2)),
            (129, OK, (38, 2)),
            (129, COMPARAR, (41, 2)),
            (41, OK, (129, 0)),
            (41, COMPARAR, (38, 2)),
        ] {
            assert!(acionar(&mut j, a, if a == 38 { 82 } else { 81 }));
            assert!(j.f.campanha.proxima_fala().is_some());
            assert_eq!(destino_elevador(&mut j, tecla(k)), Some(destino));
            assert!(j.f.campanha.travessia().is_none());
            j.f.campanha.concluir_elevador(destino.0, destino.1);
            assert_eq!(j.f.campanha.travessia(), Some(destino));
            assert!(j.f.campanha.travessia().is_none());
        }
    }
}
