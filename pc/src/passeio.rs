//! Passeio pelo Atlas ou exploração com o parceiro da aventura.
include!("cascata.rs");
use crate::{
    atlas,
    atores::Atores,
    ilha::{Area, Ilha, Saida},
    janela::*,
    jogo::dist,
    paisagem::{Camera, Mundo, Surface},
    tela::*,
};
use crate::{
    colisao::*,
    jogo::{Jogo, Modo},
};
use std::{collections::VecDeque, path::Path};
type P = (f32, f32);
pub struct Passeio {
    pub id: usize,
    pub p: P,
    apoio: P,
    trilha: VecDeque<P>,
    ang: f32,
    ang2: f32,
    zoom: f32,
    tempo: f32,
    passos: f32,
    pub guia: bool,
    pub fundo: Vec<u32>,
    sossego: f32,
    perigo: f32,
    superficie: Option<Surface>,
    malha: Option<usize>,
    passagem: Option<Saida>,
    porta_fatorial: Option<PortaFatorial>,
    tiro: Option<Disparo>,
    aviso_meramon: bool,
    entrada_praca: bool,
    escurecer: f32,
    aviso: f32,
}
// Os saves identificam a cidade por TWNA01. Usar a grade da variante
// para restringir também o seguidor e preservar as antigas saídas do PC.
pub(crate) fn piso_vila(base: &Area, vila: Option<&Area>, p: P) -> bool {
    let Some(v) = vila else { return base.livre(p.0, p.1) };
    let grade = v.grade(p.0, p.1);
    // A escadaria da casa reformada ocupa a antiga parede norte.
    let escada = v.id >= 174 && grade.is_some_and(|(x,y)| (50.0..55.0).contains(&x) && (55.0..60.0).contains(&y));
    let expresso = matches!(v.id, 171..=173 | 177..=179);
    (escada || base.livre(p.0,p.1)) && v.livre(p.0,p.1)
        && !(expresso && crate::campanha::expresso::parede(grade))
}
fn parceiro(a: &Area, p: P) -> P {
    for (dx, dy) in [
        (-26., 8.),
        (26., 8.),
        (0., 25.),
        (0., -25.),
        (-16., 4.),
        (16., 4.),
    ] {
        if (1..=20).all(|i| a.livre(p.0 + dx * i as f32 / 20., p.1 + dy * i as f32 / 20.)) {
            return (p.0 + dx, p.1 + dy);
        }
    }
    p
}
include!("floresta.rs");
include!("obra.rs");
include!("lava.rs");
include!("maquinas_fabrica.rs");
include!("portas_fatorial.rs");
impl Passeio {
    pub(crate) fn abordar(&mut self, j: &mut Jogo, n: crate::elenco::Npc, oferta: bool) {
        // Os encontros do roteiro podem abrir uma escolha dentro da conversa.
        if j.f.original {
            if (self.id, n.id) == (218, 30) && j.f.campanha.kit_tokomon() {
                crate::bolsa::kit_inicial(&mut j.f);
                return j.dizer("Tokomon","Leve estes itens com você. Use os discos de recuperação e dê carne ao seu parceiro quando ele estiver com fome!");
            }
            if self.id == 204 && n.id == 44 && j.f.campanha.recrutou(46) {
                return crate::feira::iniciar(j, crate::campanha::PontoVerde::Tanemon);
            }
            if self.id == 204 && matches!(n.id, 44 | 164 | 147) {
                return crate::feira::colher(j, false);
            }
            if (self.id, n.id) == (49, 165) && crate::campanha::balcao::iniciar(j,self.p,self.apoio) {
                return;
            }
            if self.id==207 && n.id==143 {return crate::campanha::expresso::atender(j)}
            if self.id==207 && n.id==166 {return crate::campanha::expresso::leomon(j)}
            if self.id==215 && n.id==161 {
                return crate::campanha::vitrola::abrir(j)
            }
            if self.id==180 && matches!(n.id,49|128) && j.f.campanha.banca() {
                return crate::campanha::banca::atender(j);
            }
            if matches!(self.id,214|215) && j.f.campanha.cozinheiro()==Some(n.id) {
                return crate::campanha::restaurante::atender(j);
            }
            if crate::campanha::comercio::agir(j, self.id, n.id) {
                return;
            }
            if n.id==117 && crate::campanha::jijimon_copias(j,self.id) {return}
            if matches!(self.id,208|223) && matches!(n.id,178|179|131) {
                crate::campanha::torneio::cidade(j,match n.id{178=>81,179=>84,_=>83});
                return;
            }
            if crate::campanha::curling::falar(j, self.id, n.id)
                || crate::campanha::falar_praca_monte(j, self.id, n.id)
                || crate::campanha::falar_mansao(j, self.id, n)
                || crate::campanha::falar_brinquedo(j, self.id, n)
                || crate::campanha::falar_pantano(j, self.id, n)
                || crate::campanha::falar_lago(j, self.id, n)
                || crate::campanha::falar_garurumon(j, self.id, n.id)
                || crate::campanha::falar_raro(j, self.id, n.id)
                || crate::campanha::falar_gelo(j, self.id, n)
                || crate::campanha::falar_bosque(j, self.id, n.id)
                || crate::campanha::falar_savana(j, self.id, n.id)
                || crate::campanha::falar_canion(j, self.id, n)
                || crate::campanha::falar_tunel(j, self.id, n)
                || crate::campanha::falar_fabrica(j, self.id, n)
            {
                return;
            }
            if self.id == 209 && n.id == 139 && j.f.campanha.recrutou(17) {
                return crate::campanha::tesouros::gabumon(j);
            }
            if self.id == 213 && n.id == 156 {
                return crate::clinica::iniciar(j);
            }
            if self.id == 233 && n.id == 153 && j.f.campanha.asa() {
                j.pc.feira = crate::feira::Etapa::Socorrer;
                crate::original::continuacao(j);
                return;
            }
            if crate::original::encontro(j, self.id, n, oferta) {
                self.sossego = 4.;
                self.perigo = 0.;
                return;
            }
        }
        if n.combate {
            j.desafiar(n, self.id)
        } else {
            j.aviso(j.nome(n.id).to_string())
        }
    }
    // Somente o contato normal usa a seleção de grupo. Convites, desafios
    // de roteiro e a revanche sem ordens mantêm o elenco do seu evento.
    fn abordar_campo(
        &mut self,
        j: &mut Jogo,
        n: crate::elenco::Npc,
        npcs: &[crate::elenco::Npc],
        a: &Area,
    ) {
        self.abordar(j, n, false);
        // A conversa adia a criação da luta. Guardar o sorteio feito no
        // contato, usando o turno, posição e equipe visíveis nesse quadro.
        use crate::campanha::EventoBrinquedo;
        if j.f.original && matches!(j.pc.brinquedo, EventoBrinquedo::Duelo(148..=150, _)) {
            let outros =
                crate::grupo::no_campo(n, npcs, &j.f, self.p, self.apoio, a, j.tempo.to_bits());
            j.pc.brinquedo = EventoBrinquedo::Grupo(self.id, n, outros, self.apoio);
            return;
        }
        if !j.f.original || j.luta.is_none() || crate::campanha::adversario(self.id, n.id).is_some()
        {
            return;
        }
        let extras =
            crate::grupo::no_campo(n, npcs, &j.f, self.p, self.apoio, a, j.tempo.to_bits());
        if let Some(mut l) = j.luta.take() {
            l.reunir(j, &extras, self.apoio);
            j.luta = Some(l);
        }
    }
    pub fn abrir(dir: &Path, m: &Mundo, a: &Area, pos: Option<P>) -> Option<Self> {
        let p = pos
            .filter(|&(x, y)| a.livre(x, y))
            // Só a visita iniciada no Atlas não traz posição do disco.
            // O centro de MIST02 e MIST03 cai sob o casco de MoriShellmon.
            .unwrap_or_else(|| match (pos, a.id) {
                (None, 116) if a.livre(449., 435.) => (449., 435.),
                (None, 117) if a.livre(305., 339.) => (305., 339.),
                _ => a.inicio(),
            });
        if !a.livre(p.0, p.1) {
            return None;
        }
        let malha = atlas::indice_malha(&a.codigo).filter(|&i| m.obter(i).is_some());
        Some(Self {
            id: a.id,
            // Uma posição restaurada não identifica a porta de origem.
            entrada_praca: false,
            p,
            apoio: parceiro(a, p),
            trilha: VecDeque::new(),
            ang: 0.,
            ang2: 0.55,
            zoom: 2.5,
            tempo: 0.,
            passos: 0.,
            guia: false,
            fundo: Vec::new(),
            sossego: 2.0,
            perigo: 0.,
            superficie: if malha.is_none() {
                Some(a.superficie(dir)?)
            } else {
                None
            },
            malha,
            passagem: None,
            porta_fatorial: None,
            tiro: None,
            aviso_meramon: false,
            escurecer: 0.23,
            aviso: 0.,
        })
    }
    // O centro da passagem 51 fica sob o pedestal. Deixe a interação ao
    // alcance desde a borda do modelo, sem atravessar as asas da estátua.
    fn perto_estatua(&self) -> bool {
        self.id == 97 && distancia(self.p, (418., 140.)) <= 44.
    }
    fn porta(&self, a: &Area, j: &Jogo, ilha: &Ilha) -> Option<Saida> {
        if j.f.original {
            let c = &j.f.campanha;
            let grade = a.grade(self.p.0, self.p.1);
            let cel = a.celula(self.p.0, self.p.1);
            if matches!(self.id,115..=121|139) {
                // Algumas saídas do disco ficam além da parte visível da grade.
                let saida = a.saida(self.p.0,self.p.1);
                let gatilho = saida.map_or(cel, |s|s.gatilho);
                if self.id==139 && gatilho==111 && !c.vila_gekomon() {return None}
                if let Some((destino,k))=c.porta_nevoa(self.id,gatilho) {
                    return Some(Saida{x:self.p.0,y:self.p.1,destino,gatilho,chegada:ilha.area(destino)?.spawn(k)?});
                }
            }
            if self.id==204 && c.casa_reformada() && ilha.area(174)?.celula(self.p.0,self.p.1)==52 {
                return Some(Saida{x:self.p.0,y:self.p.1,destino:205,gatilho:52,chegada:ilha.area(205)?.spawn(0)?});
            }
            if matches!(self.id,204|207) {
                if let Some(s)=crate::campanha::expresso::porta(c,a,ilha,self.p){return Some(s)}
                if self.id==207 {return None}
            }
            if matches!(self.id, 180|214|215) {
                if let Some(s) = crate::campanha::restaurante::porta(c,a,ilha,self.p) {return Some(s)}
                if self.id!=180 {return None}
            }
            if matches!(self.id,180|208|223|235) {
                if let Some(s) = crate::campanha::curling::porta(c, a, ilha, self.p) { return Some(s); }
                // As rotas genéricas do Atlas não podem contornar os requisitos da arena.
                if self.id != 180 {return None}
            }
            if let Some((destino,k))=c.porta_copias(self.id,cel) {
                return Some(Saida{x:self.p.0,y:self.p.1,gatilho:cel,destino,chegada:ilha.area(destino)?.spawn(k)?});
            }
            if self.id==204 && c.recrutou(3) && crate::portas::perto(self.p).is_some_and(|(id,_)|id==30) {
                return Some(Saida{x:self.p.0,y:self.p.1,gatilho:113,destino:211,chegada:ilha.area(211)?.spawn(0)?});
            }
            if self.id == 204 && c.passagem_monte(grade) {
                return Some(Saida { x:self.p.0, y:self.p.1, gatilho:58, destino:166, chegada:ilha.area(166)?.spawn(0)? });
            }
            if self.perto_estatua() {
                return a.saidas.iter().find(|s| s.gatilho == 51).copied();
            }
            if let Some((destino, k)) = c
                .porta_brinquedo(
                    self.id,
                    crate::campanha::celula_brinquedo(self.id, cel, self.p),
                )
                .or_else(|| crate::campanha::balcao::porta(self.id, cel))
                .or_else(|| c.porta_mansao(self.id, cel, &j.f))
                .or_else(|| c.portal_gelo(self.id, cel))
            {
                return Some(Saida {
                    x: self.p.0,
                    y: self.p.1,
                    gatilho: cel,
                    destino,
                    chegada: ilha.area(destino)?.spawn(k)?,
                });
            }
            // A rede fixa também conhece a saída norte de SAIB02.
            // Não contornar a guarda pelo raio de proximidade da porta.
            if self.id == 68
                && self.saida_proxima(a).is_some_and(|s| s.destino == 67)
                && c.porta_mansao(68, 111, &j.f).is_none()
            {
                return None;
            }
            // Os portais do pântano não estão na rede fixa DWI1. O disco
            // descreve a faixa completa em vez de um ponto de saída.
            if let Some((destino, k)) = match (self.id, cel) {
                (98, 51) => Some((97, 1)),
                (132, 113) => Some((134, 1)),
                (80, 111) => Some((81, 0)),
                (81, 110) => Some((80, 1)),
                _ => None,
            } {
                return Some(Saida {
                    x: self.p.0,
                    y: self.p.1,
                    destino,
                    gatilho: cel,
                    chegada: ilha.area(destino)?.spawn(k)?,
                });
            }
            if self.id == 10 {
                // A área partida só permite retornar à cidade ou à margem.
                // MAPHEAD registra a saída sul na outra variante da ponte.
                return ilha
                    .area(9)?
                    .saidas
                    .iter()
                    .find(|s| {
                        s.destino != 11 && (s.gatilho == cel || dist(self.p, (s.x, s.y)) < 36.)
                    })
                    .copied();
            }
            if matches!(self.id, 43 | 128) && (cel == 112 || dist(self.p, (23., 258.)) < 34.) {
                return Some(Saida {
                    x: self.p.0,
                    y: self.p.1,
                    gatilho: 112,
                    destino: 37,
                    chegada: ilha.area(37)?.spawn(0)?,
                });
            }
            if matches!(self.id, 127 | 128) {
                let base = if self.id == 127 { 39 } else { 43 };
                return ilha
                    .area(base)?
                    .saidas
                    .iter()
                    .find(|s| s.gatilho == cel || dist(self.p, (s.x, s.y)) < 36.)
                    .copied();
            }
            let fabrica = match (self.id, cel) {
                (158, 81) => Some((c.computador(), 0)),
                (158, 82) => Some((162, 0)),
                (159 | 160, 110) => Some((158, 1)),
                (159 | 160, _) if dist(self.p, (614., 739.)) <= 34. => Some((158, 1)),
                (162, _) if dist(self.p, (341., 496.)) <= 32. => Some((158, 2)),
                _ => None,
            };
            if let Some((destino, k)) = fabrica {
                return Some(Saida {
                    x: self.p.0,
                    y: self.p.1,
                    destino,
                    chegada: ilha.area(destino)?.spawn(k)?,
                    gatilho: cel,
                });
            }
            if self.id == 180 && c.loja() && crate::campanha::comercio::porta(grade) {
                return Some(Saida {
                    x: self.p.0,
                    y: self.p.1,
                    gatilho: 54,
                    destino: 216,
                    chegada: (340.527, 222.902),
                });
            }
            if self.id == 131
                && (a.celula(self.p.0, self.p.1) == 110 || dist(self.p, (626., 603.)) < 36.)
            {
                return ilha
                    .area(75)?
                    .saidas
                    .iter()
                    .find(|s| s.destino == 70)
                    .copied();
            }
        }
        if j.f.original
            && self.id == 204
            && j.f.campanha.recrutou(38)
            && crate::campanha::tesouros::porta(a.grade(self.p.0, self.p.1))
        {
            return Some(Saida {
                x: self.p.0,
                y: self.p.1,
                gatilho: 54,
                destino: 209,
                chegada: ilha.area(209)?.spawn(0)?,
            });
        }
        if j.f.original
            && self.id == 180
            && j.f.campanha.recrutou(36)
            && crate::campanha::porta_clinica(a.grade(self.p.0, self.p.1))
        {
            return Some(Saida {
                x: self.p.0,
                y: self.p.1,
                gatilho: 56,
                destino: 213,
                chegada: (425.56, 220.697),
            });
        }
        let saida = if j.f.original {
            self.rota_tunel(a, j, ilha)?
        } else {
            self.saida_proxima(a)?
        };
        if j.f.original {
            match (self.id, saida.destino) {
                // O ponto estático de volta do Bosque cai na faixa 72,
                // que manda o jogador de volta no mesmo quadro. A entrada
                // norte de TROP06 fica logo abaixo das três saídas.
                (79, 17) if saida.gatilho == 110 && j.f.campanha.recrutou(36) => {
                    return Some(Saida {
                        chegada: ilha.area(17)?.spawn(1)?,
                        ..saida
                    })
                }
                (211,168) => return Some(Saida {destino:204, chegada:ilha.area(204)?.spawn(3)?, ..saida}),
                (204,218) if j.f.campanha.casa_reformada()=>return Some(Saida {destino:205, chegada:ilha.area(205)?.spawn(0)?, ..saida}),
                (205,168) =>return Some(Saida {destino:204, chegada:ilha.area(204)?.spawn(2)?, ..saida}),
                (166, _) if saida.gatilho == 52 => {
                    return Some(Saida { destino:204, chegada:crate::campanha::volta_monte(), ..saida });
                }
                (180, 9) if !j.f.campanha.recrutou(32) => return None,
                (1 | 180, 9) if !j.f.campanha.ponte_floresta() => {
                    return Some(Saida {
                        destino: 10,
                        ..saida
                    })
                }
                (37 | 88, 39) => {
                    return Some(Saida {
                        destino: j.f.campanha.plataforma(),
                        ..saida
                    })
                }
                (38 | 44, 43) => {
                    return Some(Saida {
                        destino: j.f.campanha.penhasco(),
                        ..saida
                    })
                }
                (216, 189) => {
                    return Some(Saida {
                        destino: 180,
                        ..saida
                    })
                }
                (216, 217) if !j.f.campanha.escada() => return None,
                (70, 75) if crate::campanha::comercio::feira(j.f.dia) => {
                    return Some(Saida {
                        destino: 131,
                        chegada: ilha.area(131)?.spawn(0)?,
                        ..saida
                    });
                }
                _ => {}
            }
        }
        if j.f.original && self.id == 17 && saida.destino == 79 && !j.f.campanha.recrutou(36) {
            return None;
        }
        if j.f.original && self.id == 209 && saida.destino == 168 {
            return Some(Saida {
                destino: 204,
                ..saida
            });
        }
        if j.f.original && self.id == 213 && saida.destino == 183 {
            return Some(Saida {
                destino: 180,
                chegada: crate::campanha::praca(),
                ..saida
            });
        }
        Some(saida)
    }
    fn saida_proxima(&self, a: &Area) -> Option<Saida> {
        a.saida(self.p.0, self.p.1).or_else(|| {
            a.saidas
                .iter()
                .filter(|e| dist(self.p, (e.x, e.y)) < 36.)
                .min_by(|a, b| dist(self.p, (a.x, a.y)).total_cmp(&dist(self.p, (b.x, b.y))))
                .copied()
        })
    }
    fn mover(
        &mut self,
        a: &Area,
        k: Teclas,
        dt: f32,
        amigo: u32,
        obs: &[(u32, P)],
        clinica: bool,
        loja: bool,
        pedra: bool,
        alas: [Option<&Area>; 2],
        banca:bool,
        vila:Option<&Area>,
        campanha:Option<&crate::campanha::Campanha>,
    ) -> (bool, bool) {
        let (dx, dy) = (k.dx(), k.dy());
        let origem = self.p;
        let antes = self.apoio;
        if dx != 0. || dy != 0. {
            self.ang = dx.atan2(dy)
        }
        let vel = if k.seg(CORRER) { 112. } else { 65. };
        let passo = dt * vel / dx.hypot(dy).max(1.);
        let caixa = self.malha == Some(crate::paisagem::CAIXA_TERRA);
        let sem_escada = matches!(
            self.malha,
            Some(crate::paisagem::LOJA_INICIAL | crate::paisagem::LOJA_CARTAS)
        );
        let livre = |x: f32, y: f32| {
            piso_vila(a, vila, (x,y))
                && !(a.id==204 && campanha.is_some_and(|c|c.bloqueio_estatua_kokatorimon(a.grade(x,y))))
                && !(a.id==67 && campanha.is_some_and(|c|c.grade_mansao(a.grade(x,y))))
                && !(a.id==139 && campanha.is_some_and(|c|c.barreira_pantano(a.grade(x,y))))
                && !crate::campanha::curling::parede(alas[0],(x,y))
                && !crate::campanha::restaurante::parede(alas[1],(x,y))
                && !(clinica && fachada(x, y))
                && !(loja && crate::campanha::comercio::parede(a.grade(x, y)))
                && !(banca && crate::campanha::banca::parede(a.grade(x,y)))
                && !(sem_escada && a.celula(x, y) == 52)
                && !(pedra && rocha(x, y))
                && !(caixa && (x - 706.).abs() < 15. && (y - 247.).abs() < 9.)
        };
        self.p = andar(origem, (dx * passo, dy * passo * 0.8), obs, livre);
        let mov = dist(origem, self.p) > 0.01;
        if mov {
            self.passos += dt * vel / 65.
        }
        self.apoio = acompanhar(
            self.p,
            origem,
            antes,
            amigo,
            &mut self.trilha,
            vel * dt * 1.28,
            obs,
            livre,
        );
        let segue = dist(antes, self.apoio) > 0.04;
        if segue {
            self.ang2 = (self.apoio.0 - antes.0).atan2(self.apoio.1 - antes.1)
        }
        (mov, segue)
    }
    pub fn quadro(
        &mut self,
        dir: &Path,
        m: &Mundo,
        ilha: &Ilha,
        t: &mut Tela,
        atores: &Atores,
        j: &mut Jogo,
        k: Teclas,
        dt: f32,
    ) -> bool {
        let amigo = j.f.amigo;
        let k = if self.em_porta_fatorial() { Teclas::default() } else { k };
        if self.malha.is_none() {
            if let Some(i) = ilha
                .area(self.id)
                .and_then(|a| atlas::indice_malha(&a.codigo))
                .filter(|&i| m.obter(i).is_some())
            {
                self.malha = Some(i);
                self.superficie = None;
            }
        }
        if j.luta.is_some() {
            if self.entrada_praca && j.f.original {
                if let Some(l) = j.luta.as_mut() { l.entrada_praca(); }
            }
            self.sossego = 4.;
            self.perigo = 0.;
            let cenario = if j.luta.as_ref().is_some_and(|l|l.competicao()) {
                Some(if matches!(self.id,208|223) {
                    crate::paisagem::ARENA_CIDADE
                }else{crate::paisagem::COLISEU})
            } else { self.malha };
            if let Some(s) = cenario
                .and_then(|i| m.obter(i))
                .or(self.superficie.as_ref())
            {
                crate::combate::desenhar(t, j, atores, s)
            }
            return false;
        }
        if k.nova(VOLTAR | PASSEIO) {
            if self.guia {
                self.guia = false
            } else if !j.f.original {
                return true;
            }
        }
        if j.f.original && j.modo == Modo::Atlas {
            // Acima, j.luta.is_some() já devolveu o quadro ao combate.
            if self.id == 204 {
                j.f.campanha.retorno_greymon();
                crate::campanha::retorno_monte(j,self.id);
            } else if self.id==225 {
                crate::campanha::retorno_desfecho(j);
            } else if matches!(self.id,247|254|222) {
                crate::campanha::retorno_monte(j,self.id);
            } else if matches!(self.id,68|221) {
                crate::campanha::retorno_skullgreymon(j,self.id);
            } else if self.id == 9 {
                j.f.campanha.retorno_ninjamon();
            } else if self.id == 117 {
                j.f.campanha.retorno_kokatorimon();
            } else if matches!(self.id,12|19|153) && j.f.campanha.retorno_raro(self.id) {
                j.pc.cena_raro = None;
                j.pc.origem_raro = None;
            } else if self.id == 95 && j.f.campanha.retorno_garurumon() {
                j.pc.cena_garurumon = None;
                j.pc.origem_garurumon = None;
            } else if self.id == 3 && j.f.campanha.retorno_etemon() {
                j.pc.cena_etemon = None;
                j.pc.origem_etemon = None;
            }
            crate::original::continuacao(j);
        }
        self.tempo += dt;
        self.aviso -= dt;
        if k.nova(GUIA | MENU) {
            self.guia = !self.guia
        }
        if k.nova(MAIS | MENOS) {
            self.zoom = (self.zoom + if k.nova(MAIS) { 0.5 } else { -0.5 }).clamp(2., 4.)
        }
        if let Some(s) = self.passagem {
            self.escurecer += self.porta_fatorial.as_mut().map_or(dt, |p| p.avancar(dt));
            if self.escurecer >= 0.23 {
                if let Some(mut novo) = ilha
                    .area(s.destino)
                    .and_then(|b| {
                        // O spawn do MAP cai na célula 51. A correção automática
                        // do ponto de passagem em rotas.bin sai da célula.
                        let chegada = if j.f.original && (self.id,s.gatilho,s.destino)==(142,110,143){
                            b.spawn(0).unwrap_or(s.chegada)
                        }else{s.chegada};
                        Self::abrir(dir,m,b,Some(chegada))
                    })
                {
                    // A chegada caminhável é ajustada à grade e não coincide
                    // com o spawn 2 do MAP. Identificar a travessia pelo evento.
                    novo.entrada_praca = j.f.original && (self.id, s.gatilho, s.destino) == (180, 51, 109);
                    if j.f.original {j.f.campanha.cruzou_nevoa(self.id,s.gatilho);}
                    if j.f.original && s.destino == 97 {
                        j.f.campanha.entrada_santuario(self.id,s.gatilho);
                    }
                    novo.zoom = self.zoom;
                    *self = novo;
                } else {
                    self.passagem = None;
                    self.porta_fatorial = None;
                    self.aviso = 2.;
                    self.escurecer = 0.23
                }
            }
        } else {
            self.escurecer = (self.escurecer - dt).max(0.)
        }
        let Some(a) = ilha.area(self.id) else {
            return true;
        };
        if self.id==141 && j.f.original && crate::campanha::audiencia_pantano(j) {
            self.recolocar(a,(311.268,278.976));
            self.apoio=(384.466,292.159);
            self.ang=2.55;
        }
        if let Some((area,alvo,apoio))=j.pc.retomada_canion.take() {
            if self.id==area {
                self.recolocar(a,alvo);
                if let Some(q)=apoio {self.apoio=q;}
                j.pc.posicao=Some((self.id,self.p));
            }
        }
        if std::mem::take(&mut j.pc.recuar_bosque) && self.id==82 {
            self.recolocar(a,(211.685,157.786));
        }
        use crate::campanha::CenaObra;
        let pedra = j.f.original && self.id == 29 && !j.f.campanha.rocha_removida() && j.pc.obra.pedra().is_none();
        if self.id == 29 {
            let versao = if pedra {
                Some(crate::paisagem::ROCHA_FECHADA)
            } else {
                atlas::indice_malha(&a.codigo)
            };
            if let Some(i) = versao.filter(|&i| m.obter(i).is_some()) {
                self.malha = Some(i)
            }
            if pedra && rocha(self.p.0, self.p.1) {
                self.recolocar(a, a.spawn(0).unwrap_or(a.inicio()));
            }
        }
        let mut vila=None;
        if j.f.original && self.id==204 {
            let variante=j.f.campanha.variante_vila();
            let versao=variante.map_or(0,|i|crate::paisagem::vila(i,j.f.campanha.recrutou(38)));
            if m.obter(versao).is_some(){
                self.malha=Some(versao);
                vila=variante.and_then(|i|ilha.area(168+i));
                let livre_vila = |p: P| piso_vila(a, vila, p)
                    && !j.f.campanha.bloqueio_estatua_kokatorimon(a.grade(p.0,p.1));
                if !livre_vila(self.p){
                    let retorno=if crate::campanha::expresso::parede(a.grade(self.p.0,self.p.1)){
                        crate::campanha::expresso::RETORNO
                    }else{a.spawn(2).unwrap_or(a.inicio())};
                    self.recolocar(a,retorno);
                }
                if !livre_vila(self.apoio) {
                    let p=self.p;
                    self.apoio=[(-26.,8.),(26.,8.),(0.,25.),(0.,-25.),(-20.,-13.),(20.,-13.)].into_iter()
                        .map(|(x,y)|(p.0+x,p.1+y)).find(|&q|livre_vila(q)).unwrap_or(p);
                    self.trilha.clear()
                }
            }
        }
        let praca = j.f.original && self.id == 180;
        let clinica = praca && j.f.campanha.recrutou(36);
        let loja = praca && j.f.campanha.loja();
        let mut alas=[None,None];
        let banca=praca && j.f.campanha.banca();
        if praca {
            let arena = j.f.campanha.recrutou(5);
            let restaurante = j.f.campanha.restaurante();
            if banca && crate::campanha::banca::parede(a.grade(self.p.0,self.p.1)) {
                self.recolocar(a,a.projetar(40.5,29.5));
            }
            let index = crate::paisagem::praca(clinica,loja,arena,restaurante,banca);
            if m.obter(index).is_some() {
                self.malha=Some(index);
                if arena { alas[0]=ilha.area(184); }
                if restaurante { alas[1]=ilha.area(182); }
            }
            if clinica && fachada(self.p.0,self.p.1) {
                self.recolocar(a,crate::campanha::praca());
            }
            if loja && crate::campanha::comercio::parede(a.grade(self.p.0,self.p.1)) {
                self.recolocar(a,(250.649,208.373));
            }
            if crate::campanha::curling::parede(alas[0],self.p) {
                self.recolocar(a,crate::campanha::curling::RETORNO);
            }
            if crate::campanha::restaurante::parede(alas[1],self.p) {
                self.recolocar(a,crate::campanha::restaurante::RETORNO);
            }
        }
        if j.f.original && self.id == 216 {
            use crate::paisagem::{LOJA_CARTAS, LOJA_ESCADA, LOJA_INICIAL};
            let index = match (j.f.campanha.escada(), j.f.campanha.maquina_cartas()) {
                (false, false) => Some(LOJA_INICIAL),
                (true, false) => Some(LOJA_ESCADA),
                (false, true) => Some(LOJA_CARTAS),
                (true, true) => atlas::indice_malha(&a.codigo),
            };
            if let Some(index) = index.filter(|&i| m.obter(i).is_some()) {
                self.malha = Some(index)
            }
        }
        if self.id == 234 && j.f.original {
            let i =
                j.f.campanha
                    .circulos()
                    .or_else(|| atlas::indice_malha("MIHA06"));
            if let Some(i) = i.filter(|&i| m.obter(i).is_some()) {
                self.malha = Some(i)
            }
        }
        if self.id == 142 && j.f.original {
            let i = if j.f.campanha.submarino() && crate::campanha::fuga_submarino(j).is_none() {
                Some(crate::paisagem::SUBMARINO)
            } else {
                atlas::indice_malha("OGRE10")
            };
            if let Some(i) = i.filter(|&i| m.obter(i).is_some()) {
                self.malha = Some(i)
            }
        }
        if self.id == 213 && j.pc.leito {
            j.pc.leito = false;
            if let Some(p) = a.spawn(1) {
                self.recolocar(a, p);
            }
        }
        if !j.f.visitou.contains(&a.id) {
            j.f.visitou.push(a.id)
        }
        let mut npcs = j.elenco.em(self.id, j.f.minutos as u32 / 60);
        npcs.retain(|n| n.disponivel(self.id, &j.f.derrotou));
        if j.f.original {
            crate::campanha::torneio::calendario(j);
            j.f.campanha.parceiro(j.f.amigo);
            j.f.campanha.turno_fabrica(self.id, j.f.minutos as u32);
            j.f.campanha
                .campo(self.id, a.celula(self.p.0, self.p.1), j.f.dia);
            j.f.campanha
                .povoar_hora(self.id, j.f.minutos as u32 / 60, &mut npcs);
            if self.id == 117 && j.modo == Modo::Atlas && self.passagem.is_none()
                && !self.guia && self.escurecer <= 0. {
                j.pc.passo_kokatorimon |= j.f.campanha.patrulhar_kokatorimon(a,self.p,dt,&mut npcs);
            }
            if matches!(self.id, 12 | 19) && j.modo == Modo::Atlas && self.passagem.is_none()
                && !self.guia && self.escurecer <= 0. {
                if let Some(slot) = j.f.campanha.patrulhar_raro(a, self.p, dt, &mut npcs) {
                    j.pc.passo_raro = Some(slot);
                }
            }
            if matches!(self.id,35|39|45..=48|116..=118|121|127|138|139|148..=150) {
                npcs.retain(|n| n.disponivel(self.id, &j.f.derrotou));
            }
            j.f.campanha.elenco_despedida(self.id, &mut npcs);
            crate::campanha::ocultar_mojyamon(j, &mut npcs);
        }
        if j.f.original
            && self.id == 17
            && self.passagem.is_none()
            && !self.guia
            && j.modo == Modo::Atlas
        {
            self.amida(j, a, ilha, dt);
        }
        if self.id == 28 && j.f.original {
            let i = if j.f.campanha.caixa_na_pilha() {
                Some(crate::paisagem::CAIXA_TERRA)
            } else {
                atlas::indice_malha(&a.codigo)
            };
            if let Some(i) = i.filter(|&i| m.obter(i).is_some()) {
                self.malha = Some(i);
            }
        }
        if j.f.original && j.f.campanha.passou_amida() {
            // Após o teste ele sai por uma das três portas. Não bloquear
            // o percurso durante o desafio, nem ficar depois da partida.
            let col = match j.f.campanha.celula_amida() {
                68 => 34.,
                70 => 66.,
                _ => 50.,
            };
            self.recolocar(a, a.projetar(col, 16.));
            self.ang = std::f32::consts::PI;
            npcs.push(crate::elenco::Npc {
                id: 156,
                p: a.projetar(col, 8.),
                ang: 0.,
                combate: false,
                pv: 500,
                bits: 0,
            });
        }
        let verde = if j.f.original {
            j.f.campanha
                .verde(a.grade(self.p.0, self.p.1), j.f.dia_fruta)
        } else {
            None
        };
        let maquina = if j.f.original {
            j.f.campanha.maquina()
        } else {
            None
        };
        let balcao = j.f.original
            && self.id == 209
            && j.f.campanha.recrutou(38)
            && a.celula(self.p.0, self.p.1) == 81;
        let comercio = j.f.original.then(|| j.f.campanha.dica_loja()).flatten();
        let canion = if j.f.original {
            j.f.campanha.dica_canion(
                self.id,
                a.celula(self.p.0, self.p.1),
                a.grade(self.p.0, self.p.1),
            )
        } else {
            None
        };
        let turno = j.f.original
            && self.id == 49
            && a.celula(self.p.0, self.p.1) == 81
            && !j.f.campanha.recrutou(47);
        let cardapio = j.f.original && matches!(self.id,214|215)
            && a.celula(self.p.0,self.p.1)==81 && j.f.campanha.cozinheiro().is_some();
        let na_banca=banca && crate::campanha::banca::balcao(a.grade(self.p.0,self.p.1));
        let embarque = j.f.original && self.id==207 && a.celula(self.p.0,self.p.1)==81;
        let evento_arena = a.celula(self.p.0,self.p.1);
        let arena = if j.f.original {
            crate::campanha::torneio::dica(self.id,evento_arena)
        } else {None};
        let ponto = if arena.is_some(){ arena }else if embarque {
            Some("X    Viajar com Birdramon")
        } else if na_banca {
            Some("X    Comprar ou vender itens")
        } else if cardapio {
            Some("X    Ver o cardápio")
        } else if turno {
            Some("X    Falar com Monochromon")
        } else if j.f.original {
            if let Some(dica) =
                j.f.campanha
                    .dica_brinquedo(
                        self.id,
                        crate::campanha::celula_brinquedo(
                            self.id,
                            a.celula(self.p.0, self.p.1),
                            self.p,
                        ),
                    )
                    .or_else(|| {
                        j.f.campanha
                            .dica_mansao(self.id, a.celula(self.p.0, self.p.1), &j.f)
                    })
                    .or_else(|| j.f.campanha.dica_lago())
                    .or_else(|| j.f.campanha.dica_gelo(self.perto_estatua()))
                    .or_else(|| j.f.campanha.dica_bosque())
                    .or_else(|| j.f.campanha.dica_savana())
            {
                Some(dica)
            } else if canion.is_some() {
                canion
            } else if comercio.is_some() {
                comercio
            } else if balcao {
                Some("X    Caça ao tesouro")
            } else if let Some(m) = maquina {
                Some(m.dica())
            } else if let Some(s) = j.f.campanha.ponto_obra() {
                Some(s)
            } else if self.id == 16 && a.celula(self.p.0, self.p.1) == 81 {
                Some("X    Ler a placa")
            } else {
                verde.map(|p| p.dica()).or_else(|| j.f.campanha.ponto())
            }
        } else {
            None
        };
        // Objetos largados no campo duram até a saída do mapa.
        j.f.no_chao.retain(|q| q.area == self.id);
        if j.f.original {
            j.f.campanha.baus_canion(self.id, &mut j.f.no_chao);
            if let Some(q) = j.f.campanha.bife_mansao(&j.f) {
                j.f.no_chao.push(q);
            }
            j.f.campanha.baus_brinquedos(self.id, &mut j.f.no_chao);
            j.f.coleta.amida(j.f.campanha.recrutou(36));
            j.f.coleta.povoar(self.id, &mut j.f.no_chao);
        }
        let queda = j
            .f
            .no_chao
            .iter()
            .enumerate()
            // Em GCAN02 o cogumelo na célula (19,31) alcança o painel.
            // Dentro do gatilho já liberado, X e a dica são do elevador.
            .filter(|_| self.id != 37 || canion.is_none())
            // A coleta de KODA01 pode cair ao alcance da saída estreita.
            // Na própria célula 111, manter o atalho para KODA02. Fora dela
            // o item continua disponível, mesmo se a mochila estiver cheia.
            .filter(|_| self.id != 80 || !j.f.original || a.celula(self.p.0,self.p.1)!=111)
            .filter(|(_, q)| distancia(self.p, q.pos) < 44.)
            // O prêmio de Tekkamon cai no acesso à cela. Uma mochila
            // cheia não pode prender o jogador do lado de fora.
            .filter(|(_, q)| {
                self.id != 68
                    || !j.f.original
                    || crate::bolsa::cabe_uma(&j.f, q.item)
                    || self.porta(a, j, ilha).is_none()
            })
            .min_by(|(_, a), (_, b)| distancia(self.p, a.pos).total_cmp(&distancia(self.p, b.pos)))
            .map(|(i, _)| i);
        // Em ROOM06 o balcão já separa as duas partes da grade. O raio
        // de Unimon no campo projetaria o jogador para fora do evento 81.
        let mut obs: Vec<_> = npcs
            .iter()
            .filter(|n| (self.id != 216 || n.id == 15) && !(self.id==211 && n.id==3) && !(self.id==207 && n.id==143))
            .map(|n| (n.id, n.p))
            .collect();
        if self.id == 97 && j.f.original {
            if let Some((id, p, _)) = j.f.campanha.estatua_gelo() {
                obs.push((id, p))
            }
        }
        let proximo = npcs
            .iter()
            .filter(|n| distancia(self.p, n.p) < (separacao(0, n.id) + 21.).max(48.))
            .min_by(|a, b| distancia(self.p, a.p).total_cmp(&distancia(self.p, b.p)))
            .copied();
        let servico = match a.codigo.as_str() {
            "TWNA01" => {
                let etapa = vila.map_or(0, |v| (v.id-168)%3);
                crate::portas::perto_na_vila(self.p, etapa).filter(|&(indice,_)| {
                    indice != 32 || proximo.is_none_or(|n| !matches!(n.id,147|164))
                })
            }
            "ROOM02" if a.celula(self.p.0,self.p.1)==81 => Some((30,self.p)),
            // A cabine usa a zona 120 do MAP, inclusive no pântano,
            // na mansão, na savana, no cânion e na floresta.
            _ if a.celula(self.p.0, self.p.1) == 120 => Some((31, self.p)),
            "TROP02" if dist(self.p, (250., 154.)) < 44. => Some((31, (250., 154.))),
            _ => None,
        };
        let treino = if self.id == 112 && j.f.original {
            crate::jogo::TREINO
                .iter()
                .position(|v| dist(self.p, v.0) < 48.)
        } else {
            None
        };
        let (anda, segue) = if j.modo == Modo::Atlas
            && !self.guia
            && self.escurecer <= 0.
            && self.tiro.is_none()
            && self.passagem.is_none()
        {
            // A casa reformada já devolve o treinador dentro de 57.
            // Ler a grade independentemente da disponibilidade do render.
            let mapa = if j.f.original && self.id == 204 {
                vila.or_else(|| j.f.campanha.variante_vila().and_then(|i| ilha.area(168 + i)))
            } else { None };
            let em_57 = |p: P| mapa.is_some_and(|v| v.celula(p.0, p.1) == 57);
            let disparar = |j:&mut crate::jogo::Jogo,p:P,area:usize| {
                (em_57(p) && (j.f.campanha.iniciar_greymon(57)
                    || crate::campanha::cena_monte(j,area,57,false)))
                    || (area == 9 && j.f.original && j.f.campanha.iniciar_ninjamon(a.celula(p.0,p.1)))
                    || (area == 14 && j.f.original && j.f.campanha.acionar_broto(a.celula(p.0,p.1)))
            };
            let antes = disparar(j,self.p,self.id);
            let anda = if antes {
                (false, false)
            } else {
                self.mover(a, k, dt, amigo, &obs, clinica, loja, pedra, alas,banca,vila,j.f.original.then_some(&j.f.campanha))
            };
            let iniciou = antes || disparar(j,self.p,self.id);
            self.sossego = (self.sossego - dt).max(0.);
            if !iniciou && j.veio != Modo::Titulo
                && self.sossego <= 0.
                && self.porta(a, j, ilha).is_none()
                && servico.is_none()
                && ponto.is_none()
                && queda.is_none()
                && proximo.is_some_and(|n| n.combate)
            {
                self.perigo += dt;
                if self.perigo >= 1.15 && !k.nova(OK | COMPARAR) {
                    self.abordar_campo(j, proximo.unwrap(), &npcs, a);
                    self.perigo = 0.;
                    self.sossego = 4.
                }
            } else {
                self.perigo = 0.
            }
            if iniciou {
                if self.id == 9 {
                    j.pc.origem_ninjamon = Some((self.p, self.apoio));
                }
                j.pc.resposta = None;
                self.sossego = 4.;
                if self.id == 14 {
                    crate::feira::iniciar(j, crate::campanha::PontoVerde::Broto);
                } else {
                    crate::original::continuacao(j);
                }
            } else if let Some(i) = queda.filter(|_| k.nova(OK)) {
                crate::bolsa::recolher(j, i);
                self.sossego = 2.;
            } else if j.f.original && k.nova(OK) && proximo.is_some_and(|n| n.id == 171)
                && crate::campanha::perguntar_nanimon(j, self.id)
            {
                // Em OMOC08 as caixas e Nanimon dividem a zona 81.
                self.sossego = 2.;
            } else if arena.is_some() && k.nova(OK) {
                crate::campanha::torneio::cidade(j,evento_arena);
                if j.pc.copa.is_none(){
                    match evento_arena {
                        54=>self.recolocar(a,(267.166,124.893)),
                        53=>self.recolocar(a,(417.365,257.093)),
                        _=>{}
                    }
                }
                self.sossego=3.;
            } else if embarque && k.nova(OK) {
                crate::campanha::expresso::atender(j);
            } else if na_banca && k.nova(OK) {
                crate::campanha::banca::atender(j);
            } else if cardapio && k.nova(OK) {
                crate::campanha::restaurante::atender(j);
            } else if turno && k.nova(OK) {
                crate::campanha::balcao::iniciar(j,self.p,self.apoio);
            } else if j.f.original
                && j.luta.is_none()
                && (crate::campanha::cena_nevoa(j,self.id,a.celula(self.p.0,self.p.1),k.nova(OK),proximo.is_some_and(|n|n.id==121))
                || crate::campanha::cena_pantano(j,self.id,a.celula(self.p.0,self.p.1),k.nova(OK))
                || crate::campanha::cena_copias(j,self.id)
                || crate::campanha::cena_final(j, self.id, a.celula(self.p.0,self.p.1),
                    k.nova(OK) && proximo.is_some_and(|n|matches!(n.id,116|174)))
                || (self.id!=204 && crate::campanha::cena_monte(
                    j, self.id, a.celula(self.p.0,self.p.1),
                    k.nova(OK) && self.porta(a,j,ilha).is_some_and(|s| j.f.campanha.guarda_monte(self.id,s.destino)))
                ) || crate::campanha::cena_mansao(
                    j,
                    self.id,
                    {
                        // Tekkamon ocupa o gatilho 51. O contato com seu raio
                        // na entrada da galeria também inicia o duelo.
                        if self.id == 68
                            && npcs.iter().any(|n| {
                                n.id == 90 && distancia(self.p, n.p) <= separacao(0, 90) + 2.
                            })
                        {
                            51
                        } else {
                            a.celula(self.p.0, self.p.1)
                        }
                    },
                    k.nova(OK),
                ) || crate::campanha::cena_brinquedo(
                    j,
                    self.id,
                    crate::campanha::celula_brinquedo(
                        self.id,
                        a.celula(self.p.0, self.p.1),
                        self.p,
                    ),
                    k.nova(OK),
                ) || crate::campanha::cena_lago(
                    j,
                    self.id,
                    a.celula(self.p.0, self.p.1),
                    k.nova(OK),
                ) || crate::campanha::cena_gelo(
                    j,
                    self.id,
                    if self.perto_estatua() {
                        51
                    } else if self.id == 97 && distancia(self.p, (418., 140.)) <= 52. {
                        // A faixa de recuo original cruza o raio do pedestal.
                        // Aceite também a primeira passada para fora dele.
                        52
                    } else {
                        a.celula(self.p.0, self.p.1)
                    },
                    k.nova(OK),
                )
                    || crate::campanha::cena_bosque(
                        j,
                        self.id,
                        a.celula(self.p.0, self.p.1),
                        k.nova(OK),
                    )
                    || crate::campanha::cena_savana(
                        j,
                        self.id,
                        a.celula(self.p.0, self.p.1),
                        k.nova(OK),
                    )
                    || crate::campanha::cena_canion(
                        j,
                        self.id,
                        a.celula(self.p.0, self.p.1),
                        &npcs,
                        canion.is_some(),
                        k.nova(OK),
                    )
                    || crate::campanha::cena_fabrica(
                        j,
                        self.id,
                        a.celula(self.p.0, self.p.1),
                        &npcs,
                    )
                    || self.acionar_obra(j, &npcs, a.celula(self.p.0, self.p.1), k.nova(OK)))
            {
                if self.id==119 && j.f.campanha.dissipando() {
                    self.recolocar(a,(190.306,191.123));
                    self.apoio=(219.404,173.830);
                    self.ang=-2.31;
                    self.ang2=-1.82;
                }
                if self.id==106 && a.celula(self.p.0,self.p.1)==51 && j.pc.copa.is_none() {
                    self.recolocar(a,(428.975,310.156));
                }
                self.sossego = 3.;
            } else if comercio.is_some() && k.nova(OK) {
                crate::campanha::comercio::ponto(j);
                self.sossego = 3.;
            } else if balcao && k.nova(OK) {
                crate::campanha::tesouros::abrir(j);
                self.sossego = 3.;
            } else if let Some(m) = maquina.filter(|_| k.nova(OK)) {
                m.abrir(j);
                self.sossego = 3.;
            } else if j.f.original && self.id == 16 && ponto.is_some() && k.nova(OK) {
                j.f.campanha.placa();
                crate::original::continuacao(j);
            } else if let Some(p) = verde.filter(|_| k.nova(OK)) {
                crate::feira::iniciar(j, p);
                self.sossego = 3.;
            } else if k.nova(OK | COMPARAR)
                && ponto.is_some()
                && !(matches!(self.id, 51..=68|97..=103|147..=151)
                    && self.porta(a, j, ilha).is_some())
            {
                if let Some(txt) = j.f.campanha.agir_no_ponto(k.nova(COMPARAR)) {
                    j.dizer(&j.f.jogador.clone(), &txt)
                }
            } else if k.nova(COMPARAR)
                && j.f.original
                && proximo.is_some_and(|n| {
                    matches!(
                        (self.id, n.id),
                        (1, 152) | (35, 157)
                    ) || matches!(self.id, 5 | 73)
                })
            {
                self.abordar(j, proximo.unwrap(), true);
            } else if k.nova(OK) {
                if let Some(s) = self.porta(a, j, ilha) {
                    if let Some(msg) =
                        j.f.campanha
                            .bloqueio_gelo(self.id, s.destino, j.dados.vacina(j.f.amigo))
                            .filter(|_| j.f.original)
                    {
                        j.dizer("Terra Gelada", msg);
                    } else if j.f.original
                        && (self.id, s.destino) == (35, 52)
                        && !j.dados.virus(j.f.amigo)
                    {
                        j.dizer("Mansão", "Uma força negra bloqueia a entrada. Só um parceiro do tipo Vírus consegue atravessar.");
                    } else if j.f.original && j.f.campanha.bloqueio_bosque(self.id, s.destino) {
                        if self.id == 82 {
                            crate::campanha::cena_bosque(j, self.id, 51, true);
                        } else {
                            crate::campanha::falar_bosque(j, self.id, 132);
                        }
                    } else if j.f.original
                        && matches!((self.id,s.destino),(36,44)|(44,36))
                        && !j.f.campanha.ponte_canion()
                    {
                        j.dizer(
                            "Grande Cânion",
                            "Procure a passagem invisível no centro da travessia.",
                        )
                    } else if j.f.original
                        && self.id == 71
                        && s.destino == 156
                        && !j.f.campanha.passagem_fatorial()
                    {
                        j.dizer(
                            "Savana Gear",
                            "A porta de ferro está trancada. Precisamos de outro caminho.",
                        )
                    } else if j.f.original
                        && ((self.id == 40 && s.destino == 45)
                            || (self.id == 46 && s.destino == 130))
                        && j.f.campanha.portao_ogro(self.id)
                    {
                        j.dizer("Fortaleza", "O portão está fechado.")
                    } else if j.f.original
                        && self.id == 155
                        && s.destino == 161
                        && j.f.campanha.fiscalizacao()
                    {
                        j.dizer("Guardromon", "Não pode passar sem uma autorização.")
                    } else if let Some(msg) =
                        j.f.campanha
                            .bloqueio_tunel(self.id, s.destino)
                            .filter(|_| j.f.original)
                    {
                        j.dizer("Túneis", msg)
                    } else {
                        self.porta_fatorial = PortaFatorial::nova(j.f.original, self.id, s);
                        self.passagem = Some(s)
                    }
                } else if let Some((indice, _)) = servico {
                    if indice==30 && j.f.original && !j.f.campanha.recrutou(3) {
                        j.dizer("Banco de itens","O banco ainda está fechado. Procure Agumon na Floresta Nativa.");
                    } else if indice == 32 && j.f.original {
                        crate::feira::colher(j, true)
                    } else {
                        crate::portas::acao(j, indice)
                    }
                } else if let Some(i) = treino {
                    crate::original::treinar(j, i);
                } else if let Some(n) = proximo {
                    self.abordar_campo(j, n, &npcs, a);
                } else {
                    self.aviso = 1.9
                }
            }
            anda
        } else if self.em_porta_fatorial() {
            (false, false)
        } else {
            self.mover(a, Teclas::default(), 0., amigo, &obs, clinica, loja, pedra, alas,banca,vila,j.f.original.then_some(&j.f.campanha))
        };
        let Some(s) = self
            .malha
            .and_then(|i| m.obter(i))
            .or(self.superficie.as_ref())
        else {
            return true;
        };
        // O roteiro desloca a câmera para a escultura ao cruzar a célula 51.
        // DG.SCN aproxima o guarda para o diálogo. Enquadrar os três sem
        // deslocar as posições salvas nem alterar a câmera livre do jogador.
        let cena_bosque =
            j.f.original && j.modo == Modo::Conversa && j.f.campanha.em_cena_bosque(self.id);
        let jantar = self.id == 224 && j.f.original && j.modo == Modo::Conversa;
        let lago = self.id == 81
            && j.f.original
            && j.modo == Modo::Conversa
            && a.celula(self.p.0, self.p.1) == 82;
        let estatua = self.id == 97 && j.f.original && j.modo == Modo::Conversa;
        let mina=j.f.original && j.modo==Modo::Conversa && matches!(self.id,29|32);
        let vulcao=self.id==31 && j.f.original && j.modo==Modo::Conversa;
        let (clipe_fogo,ciclo_fogo)=j.pc.meramon.unwrap_or((0,0.));
        let fuga_fogo=if clipe_fogo==4 {ciclo_fogo.min(56.)}else{0.};
        let despertar=estatua && j.pc.inverno==crate::campanha::EventoGelo::Despertar;
        let corrida=j.pc.angemon.filter(|a|a.clipe==4).map_or(0.,|a|a.ciclo);
        let palco = self.id == 141 && j.f.original && j.modo == Modo::Conversa;
        if j.modo == Modo::Conversa && j.f.campanha.fala_leomon().is_some() && j.pc.origem_leomon.is_none() {
            j.pc.origem_leomon = Some((self.p, self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_kokatorimon().is_some() && j.pc.origem_kokatorimon.is_none() {
            j.pc.origem_kokatorimon = Some((self.p, self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_etemon().is_some() {
            j.pc.origem_etemon.get_or_insert((self.p,self.apoio));
        }
        if self.id == 95 && j.modo == Modo::Conversa && j.f.campanha.fala_garurumon().is_some() {
            j.pc.origem_garurumon.get_or_insert((self.p,self.apoio));
        }
        if self.id == 234 && j.modo == Modo::Conversa && j.f.campanha.fala_vademon().is_some() {
            j.pc.origem_vademon.get_or_insert((self.p,self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_vegiemon().is_some() {
            j.pc.origem_vegiemon.get_or_insert((self.p,self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_raro().is_some() {
            j.pc.origem_raro.get_or_insert((self.p,self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_frigimon().is_some() {
            j.pc.origem_frigimon.get_or_insert((self.p,self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_skullgreymon().is_some() {
            j.pc.origem_skullgreymon.get_or_insert((self.p,self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_desfecho().is_some() {
            j.pc.origem_desfecho.get_or_insert((self.p,self.apoio));
        }
        if j.modo == Modo::Conversa && j.f.campanha.fala_monte().is_some() {
            j.pc.origem_monte.get_or_insert((self.p,self.apoio));
        }
        let palco_canion=crate::campanha::quadro_fantasia(j,self.id,self.p,self.apoio)
            .or_else(||crate::campanha::quadro_tinmon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_canion(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_waru(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_fabrica(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_ninjamon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_leomon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_kokatorimon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_etemon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_vademon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_garurumon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_raro(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_vegiemon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_desfecho(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_monte(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_skullgreymon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::quadro_frigimon(j,self.id,self.p,self.apoio))
            .or_else(||crate::campanha::plano_mojyamon(j,self.id,self.p,self.apoio));
        let final_jogo = crate::campanha::quadro_greymon(j,self.id)
            .or_else(||crate::campanha::quadro_copias(j,self.id))
            .or_else(||crate::campanha::quadro_pantano(j,self.id))
            .or_else(||crate::campanha::quadro_biyomon(j,self.id))
            .or_else(||crate::campanha::quadro_patamon(j,self.id))
            .or_else(||crate::campanha::curling::quadro_penguinmon(j,self.id))
            .or_else(||crate::campanha::quadro_horta(j,self.id))
            .or_else(||crate::campanha::quadro_bakemon(j,self.id))
            .or_else(||crate::campanha::quadro_besouro(j,self.id))
            .or_else(||crate::campanha::quadro_koda(j,self.id,self.p,self.apoio))
            .or_else(||palco_canion.as_ref().map(|plano|plano.quadro()));
        let iluminacao=self.id==102 && j.pc.inverno==crate::campanha::EventoGelo::Iluminacao;
        let refeicao=j.pc.refeicao.filter(|_|j.modo==Modo::Bolsa);
        let zoom = (if let Some((_,z,_))=&final_jogo {*z} else if refeicao.is_some() {
            self.zoom.max(4.5)
        } else if iluminacao {
            4.2
        } else if mina {
            if self.id==29 {3.34} else {2.72}
        } else if vulcao {
            2.65
        } else if despertar {
            2.65
        } else if estatua {
            2.85
        } else if lago || palco {
            2.
        } else {
            self.zoom
        })
        .max(W as f32 * 4. / s.w as f32)
        .max(H as f32 * 4. / s.h as f32);
        let higiene = if !self.guia && final_jogo.is_none() && self.porta_fatorial.is_none() {
            crate::higiene::quadro(j, a, self.p, self.apoio, self.ang2)
        } else {
            None
        };
        let cam = Camera::nova(
            s,
            if let Some((centro,_,_))=&final_jogo {
                *centro
            } else if iluminacao {
                (192.,389.)
            } else if mina {
                if self.id==29 {(192.,167.)}else{(224.,141.)}
            } else if vulcao {
                (571.-fuga_fogo*0.72,150.+fuga_fogo*1.28)
            } else if despertar {
                (346.-corrida*0.24, 144.+corrida*0.86)
            } else if estatua {
                (350., 165.)
            } else if palco {
                (320., 243.)
            } else if lago {
                (490., 310.)
            } else if let Some(r) = refeicao {
                r.foco(self.p,self.apoio)
            } else if let Some(h) = higiene {
                h.foco(self.p)
            } else {
                self.p
            },
            zoom,
        );
        let cam=if vulcao && clipe_fogo!=4 && ciclo_fogo>=20. {
            crate::campanha::tremor_meramon(cam,s.w,(ciclo_fogo-20.+0.001) as u32)
        } else {cam};
        cam.pintar(s, t);
            if self.id==146 && j.f.original {crate::campanha::gand_tinmon(t,&cam);}
        if self.id == 52 && j.f.campanha.fala_skullgreymon()
            .is_some_and(|(c,_)|c==crate::campanha::CenaSkullGreymon::Devimon) {
            crate::campanha::escada_skullgreymon(t,&cam);
        }
        if let Some(w)=j.pc.waru.filter(|_|self.id==151 && palco_canion.is_some()) {
            crate::campanha::efeito_waru(t,&cam,w,false);
        }
        if self.id == 49 && j.f.original {
            crate::campanha::balcao::portinhola(t, &cam);
        }
        if self.id == 204 && j.f.original && j.f.campanha.estatua_kokatorimon() {
            let (x,y) = cam.tela((144.,376.));
            let variante = 168 + j.f.campanha.variante_vila().unwrap_or(0);
            crate::atores::estatua_kokatorimon(t,x,y,cam.zoom,variante,j.f.minutos as u32/60);
        }
        if self.id == 158 && j.f.original && self.malha.is_some() {
            portas_fatorial(t, &cam, self.porta_fatorial);
        }
        if self.id==142 && self.malha == atlas::indice_malha("OGRE10") {
            if let Some(q)=crate::campanha::fuga_submarino(j) {
                crate::paisagem::submarino(dir,&cam,t,q);
            }
        }
        if self.id==29 {
            if let Some(q)=j.pc.obra.pedra() {
                crate::paisagem::pedra_tunel(dir,&cam,t,q);
            }
        }
        if self.id == 113 && (!j.f.original || crate::campanha::mostrar_tabuleta(j)) {
            crate::campanha::tabuleta(t, &cam, self.tempo);
        }
        if matches!(self.id, 30 | 31) {
            lava(t, &cam, self.id, self.tempo)
        }
        if j.f.original
            && ((self.id == 204 && j.f.campanha.recrutou(46))
                || (self.id == 14 && j.f.campanha.broto_disponivel()))
        {
            crate::planta::evento(t, &cam, self.id, j, self.tempo);
        }
        if self.id == 17 && j.f.original {
            self.portoes(t, &cam, a, j);
        }
        if matches!(self.id,168..=179|204) {
            cascata_da_vila(t, cam, self.tempo);
        }
        if self.malha == Some(3) {
            crate::interface::cachoeira(t, cam, self.tempo)
        }
        if self.malha.is_some() && matches!(self.id, 157 | 160 | 163 | 220) {
            maquinas_fabrica(
                t,
                &cam,
                self.id,
                self.tempo,
                !j.f.original || j.f.campanha.fabrica_ativa(),
            );
        }
        if self.id == 165 && !j.f.campanha.tem_vara_velha() {
            crate::pesca::vara_no_chao(t, &cam);
        }
        use crate::campanha::FaseSantuario;
        let fase = crate::campanha::fase_santuario(j);
        if self.id == 97 && !matches!(fase, FaseSantuario::Angemon | FaseSantuario::Anuncio) {
            if let Some((id, p, ang)) = j.f.campanha.estatua_gelo() {
                atores.estatua(id, ang, cam.tela(p), cam.zoom, t);
            }
        }
        if self.id == 102
            && j.f.campanha.brilho_gelo() && fase != FaseSantuario::Escuro
        {
            crate::campanha::feixe(t, &cam, self.tempo);
        }
        if self.id == 180 && j.f.original && j.f.campanha.recrutou(35) {
            // O comando FD4D antecede os cinco ciclos de espera do jornal.
            // Olhar para a placa na projeção da praça, inclusive na primeira fala.
            if matches!(j.pc.bosque, crate::campanha::EventoBosque::Jornal(_) | crate::campanha::EventoBosque::JornalEscolha(_)) {
                self.ang = (672. - self.p.0).atan2((296. - self.p.1) / 0.8);
            }
            crate::campanha::mural(t, &cam)
        }
        let mut atores_cena = vec![
            (0, self.p, self.ang, anda, 0.),
            (amigo, self.apoio, self.ang2, segue, 0.),
        ];
        if let Some(porta) = self.porta_fatorial {
            let (pe, ang) = porta.treinador(a, self.p);
            atores_cena[0] = (0, pe, ang, porta.q >= 20., 0.);
            // Aguardar no lado livre do corredor, sem mudar colisões nem o destino.
            let mut fc = self.apoio;
            if porta.cel == 81 && fc.0 < 107. {
                fc = (self.p.0 + 48., self.p.1 + 58.);
            }
            let (u, v) = porta.alvo();
            let alvo = a.projetar(u, v);
            atores_cena[1] = (amigo, fc, (alvo.0-fc.0).atan2((alvo.1-fc.1)/0.6), false, 0.);
        }
        let cena_livre=final_jogo.is_none();
        if let Some((_,_,cena))=final_jogo {
            if let Some(interlocutor)=crate::campanha::ator_besouro(j,self.id) {
                npcs.retain(|n|n.p!=interlocutor);
            } else {npcs.clear();}
            atores_cena=cena;
        }
        // ROOM07. A caixa cobre o rodapé da loja. Reunir os três no
        // corredor livre durante a aula, mantendo os pontos de interação.
        if self.id==217 && j.f.original && j.modo==Modo::Conversa && j.autor=="Ninjamon" {
            if let Some(n)=npcs.iter_mut().find(|n|n.id==175){
                n.p=(119.,166.);
                n.ang=1.32;
                atores_cena=vec![(0,(190.,167.),-1.59,false,0.),(amigo,(253.,165.),-1.54,false,0.)];
            }
        }
        // Sala reformada. Só afastar a dupla no enquadramento da conversa.
        // O jogador volta ao mesmo ponto ao encerrar a consulta.
        let consulta = self.id == 205 && j.f.original && j.modo == Modo::Conversa
            && j.autor == "Angemon" && npcs.iter().any(|n| n.id == 142);
        if consulta {
            atores_cena = vec![
                (0, (349., 214.), -2.30, false, 0.),
                (amigo, (235., 214.), 2.18, false, 0.),
            ];
        }
        if self.id == 97 && j.f.original && j.modo == Modo::Conversa {
            atores_cena = vec![
                (0, (354., 175.), 2.04, false, 0.),
                (amigo, (278., 185.), 1.9, false, 0.),
            ];
        }
        if self.id == 102 && j.pc.inverno == crate::campanha::EventoGelo::Iluminacao {
            atores_cena = vec![
                (0, (250., 376.), -1.87, false, 0.),
                (amigo, (116., 374.), 1.77, false, 0.),
            ];
        }
        if matches!(j.pc.tunel,crate::campanha::EventoTunel::Travessia(_)) && self.id==23 {
            atores_cena[1].1=(self.p.0-108.,self.p.1-8.);
            atores_cena[1].2=1.44;
        }
        if mina && self.id==29 {
            let u=match j.pc.obra {CenaObra::Empurrar(q)=>(q/30.).min(1.), CenaObra::Livre=>1.,_=>0.};
            npcs.retain(|n|n.id!=158);
            atores_cena=vec![
                (158,(169.,135.),1.02,false,0.),
                (0,(203.,177.),-2.24,false,0.),
                (amigo,(285.-34.*u,164.-9.*u),-2.47-u*1.04,u>0. && u<1.,0.)
            ];
        }
        if self.id==32 && j.f.original && j.modo==Modo::Conversa {
            let foco=if let CenaObra::Saida(q)=j.pc.obra {
                for n in npcs.iter_mut().filter(|n|n.id==158){
                    n.p=crate::campanha::correr_drimogemon(q);
                    n.ang=1.17646;
                }
                crate::campanha::correr_drimogemon((q/25.).floor()*25.).0
            }else if j.f.campanha.atalho_aberto(){132.379}else{60.101};
            let t=if let CenaObra::Saida(q)=j.pc.obra {(q/16.).min(1.)}else{0.};
            let olhar=|x:f32,y:f32|(foco-x).atan2(110.-y);
            let a=(205.-13.*t,143.+49.*t);
            let b=(278.-12.*t,138.+82.*t);
            atores_cena=vec![
                (0,a,olhar(a.0,a.1),t>0. && t<1.,0.),
                (amigo,b,olhar(b.0,b.1),t>0. && t<1.,0.)
            ];
            for n in npcs.iter_mut().filter(|n|n.id==158) {
                if let CenaObra::Saida(q)=j.pc.obra {
                    n.p.1+=12.*(1.-q/15.).max(0.);
                } else {
                    if j.f.campanha.atalho_aberto() {n.p.1+=12.;}
                    n.ang=1.03;
                }
            }
        }
        if vulcao {
            npcs.retain(|n|n.id!=133);
            let antes=matches!(j.pc.tunel,crate::campanha::EventoTunel::Duelo(31,_));
            let u=if antes {((ciclo_fogo-70.)/30.).clamp(0.,1.)}else{1.};
            let alvo=crate::campanha::corrida_meramon(fuga_fogo);
            let pos=(533.+148.*u,174.+u*2.);
            let lado=(452.+53.*u,150.-7.*u);
            let olhar=|p:(f32,f32)|(alvo.0-p.0).atan2(alvo.1-p.1);
            atores_cena=vec![(0,pos,olhar(pos),u>0. && u<1.,0.),(amigo,lado,olhar(lado),u>0. && u<1.,0.)];
            if !j.f.campanha.recrutou(9) && (antes || j.f.campanha.interlocutor_presente()) {
                let ang=if clipe_fogo==4 {-0.765}else if antes && ciclo_fogo<100. {-0.66}else{0.63};
                atores_cena.push((133,alvo,ang,false,0.));
            }
        }
        if despertar {
            let foco=crate::campanha::trajeto_angemon((corrida/20.).floor().min(3.)*20.);
            let olhar=|x:f32,y:f32|(foco.0-x).atan2(foco.1-y);
            atores_cena=vec![
                (0,(478.,165.),olhar(478.,165.),false,0.),
                (amigo,(253.,153.),olhar(253.,153.),false,0.)
            ];
            if fase==FaseSantuario::Angemon {
                let ang=if j.pc.angemon.is_some_and(|a|a.clipe==4) {-1.04}else{0.51};
                atores_cena.push((142,crate::campanha::trajeto_angemon(corrida),ang,false,0.));
            }
        }
        if cena_bosque {
            match self.id {
                85 => atores_cena.push((106, (383.848, 138.424), -1.06, false, 0.)),
                _ => {}
            }
        }
        if lago {
            atores_cena = vec![
                (126, (598., 316.475), -0.97, false, 0.),
                (0, (486., 326.), 1.52, false, 0.),
                (amigo, (400., 316.), 1.4, false, 0.),
            ];
        }
        // Somente os dois guardas caídos. O parceiro também pode ser Agumon.
        let mut vencidos = [None;2];
        for n in &npcs {
            if self.id==9 && n.id==162 && palco_canion.is_some() && j.f.campanha.fala_etemon().is_some() {continue;}
            if self.id==25 && j.f.original && n.id==3 && palco_canion.is_none() && j.f.campanha.ogremon_caidos() {
                let lado=usize::from(n.p.0>=445.);
                let (pe,ang)=crate::campanha::agumon_vencido(lado);
                vencidos[lado]=Some((pe,ang));
                atores_cena.push((3, pe, ang, false, 0.));
                continue;
            }
            if n.id == 171 {
                if let Some((pos, ang, mov)) = crate::campanha::fuga_nanimon(j, self.id) {
                    atores_cena.push((n.id, pos, ang, mov, 0.));
                    continue;
                }
            }
            let (x, y) = cam.tela(n.p);
            if x < -270. || x > 1550. || y < -200. || y > 1230. {
                continue;
            }
            let ang = if (mina && self.id==32 && n.id==158) || (self.id==117 && n.id==168 && j.f.original)
                || (j.f.original && j.f.campanha.animacao_raro(self.id, n.id, n.p).is_some()) {
                n.ang
            } else if consulta && n.id == 142 {
                0.82
            } else if (self.id == 145 && n.id == 138) || matches!(self.id,214|215) {
                n.ang
            } else if n.id != 146 && distancia(self.p, n.p) < 88. {
                (self.p.0 - n.p.0).atan2(self.p.1 - n.p.1)
            } else {
                n.ang
            };
            // O objeto 81 recebe a posição do diálogo. Ele repousa no
            // canteiro elevado da cidade modelada, acima da mureta.
            let elevacao =
                if self.id == 106 && n.id == 111 {
                    // O tampo de BETL02 fica 32 unidades acima do solo.
                    34.
                } else if self.id == 211 && n.id == 3 {
                    // ROOM02. Apoio do atendente entre a parede do cofre
                    // e o tampo de 42 unidades. O jogador fica no piso.
                    22.
                } else if self.id == 204 && n.id == 44 && j.f.original && j.f.campanha.recrutou(46) {
                    13. / 0.8
                } else {
                    0.
                };
            let recuo = if matches!(self.id,208|223) && n.id==178 {
                // Os pés ficam atrás do balcão e os chifres abaixo do painel.
                25.
            } else if self.id==106 && n.id==111 {
                3.
            } else if self.id==204 && n.id==147 && j.f.campanha.casa_reformada(){
                18.
            } else if self.id == 211 && n.id == 3 {
                // O apoio fica atrás da borda do balcão, sem encostar no cofre.
                8.
            } else if (self.id == 216 && matches!(n.id, 153 | 165))
                || (self.id == 49 && n.id == 165)
            {
                15.
            } else {
                0.
            };
            let px=if matches!(self.id,208|223)&&n.id==178 {n.p.0-8.}else{n.p.0};
            let pos = (px, n.p.1 - 0.8 * elevacao - recuo);
            atores_cena.push((n.id, pos, ang, false, elevacao))
        }
        let escala = if self.malha.is_none() {
            (a.escala(self.p.0, self.p.1) / 13.).clamp(0.56, 1.25) * zoom
        } else {
            zoom
        };
        // O fundo azul no vão da caverna é uma face vertical que
        // representa escuridão. Ela fica atrás da fila em FRZL15.
        // Preservar a profundidade das paredes e das estalactites.
        if self.id == 134 && crate::campanha::curling::marcha_penguinmon(j).is_some() {
            let (x0,y0) = cam.tela((109.,101.));
            let (x1,y1) = cam.tela((175.,150.));
            for linha in t.z.chunks_exact_mut(W).take(y1 as usize).skip(y0 as usize) {
                linha[x0 as usize..x1 as usize].fill(0.);
            }
        }
        if let Some(h) = higiene {
            atores_cena[1].1 = h.pe;
        }
        atores_cena.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
        let (x, y) = cam.tela(self.p);
        let oculto = t.z
            [(y - 18. * escala).clamp(0., 719.) as usize * W + x.clamp(0., 1279.) as usize]
            > 35.;
        let passageiro=|id:u32,altura:f32| palco_canion.is_some() && matches!(self.id,135|142)
            && (id==0 || id==j.f.amigo) && altura>0.;
        // O comerciante usa sombra e altura próprias quando retorna ao balcão.
        let dono_loja = |id: u32| self.id == 49 && id == 165 && j.f.original && j.f.campanha.flag(247);
        crate::higiene::chao(j, self.id, &cam, escala, t);
        for &(id, p, _, _, altura) in &atores_cena {
            if dono_loja(id) {continue;}
            if passageiro(id,altura) || self.id==151 && id==70 && j.pc.waru.is_some_and(|w|matches!(w.i,8|9)&&w.q<63.) {continue;}
            if jantar || self.id == 145 && id == 138 {
                continue;
            }
            let (x, y) = cam.tela(p);
            t.sombra(x, y, 12. * escala, 130.)
        }
        for (id, p, ang, mov, elevacao) in atores_cena {
            if dono_loja(id) {
                crate::campanha::balcao::loja_recrutada(t, atores, &cam, j.pc.exibicao);
                continue;
            }
            // Enquadramento do modelo de Whamon junto aos embarcadouros.
            let escala = if id == 146 {
                escala
                    * match self.id {
                        142 => 0.69,
                        152 | 204 => 0.64,
                        135 => 0.8,
                        _ => 1.,
                    }
            } else {
                escala
            };
            let (x, y) = cam.tela(p);
            if let Some(r) = refeicao.filter(|_| id==0 || (id==amigo && p==self.apoio)) {
                let (anim,q,a)=r.pose(id,p,if id==0 {self.apoio}else{self.p});
                atores.cuidado(id,anim,q,a,x,y,escala,t);
                continue;
            }
            if let Some(h) = higiene.filter(|h| id == amigo && p == h.pe) {
                h.desenhar(atores, x, y, escala, t);
                continue;
            }
            if id == 0 {
                if let Some(porta) = self.porta_fatorial.filter(|p| p.q >= 20.) {
                    atores.treinador_canion(2, porta.q - 20., ang, x, y, escala, t);
                    continue;
                }
            }
            if matches!(self.id, 12 | 19) && palco_canion.is_none() && j.f.original {
                if let Some((anim, q)) = j.f.campanha.animacao_raro(self.id, id, p) {
                    atores.canion(id, anim, q, ang, x, y, escala, t);
                    continue;
                }
            }
            if j.f.original && palco_canion.is_none() && id!=amigo
                && matches!((self.id,id),(66,177)|(67,157|177)|(221,148))
                && !(self.id==67 && j.f.campanha.flag(129)) {
                atores.canion(id,28,j.pc.exibicao*20.,ang,x,y,escala,t);
                continue;
            }
            if self.id==146 && id==122 && palco_canion.is_none() && j.f.original {
                atores.canion(id,29,j.pc.exibicao*20.,0.,x,y,escala,t);
                continue;
            }
            if self.id==247 && id==130 && palco_canion.is_none() && j.f.original {
                atores.canion(id,28,j.pc.exibicao*20.,ang,x,y,escala,t);
                continue;
            }
            if id==170 && matches!(self.id,133|134) && palco_canion.is_none() && j.f.original {
                if let Some(anim) = crate::campanha::gesto_mojyamon(&j.f.campanha, p) {
                    atores.canion(170,anim,j.pc.exibicao*20.,ang,x,y,escala,t);
                    continue;
                }
            }
            if self.id==117 && id==168 && palco_canion.is_none() && j.f.original {
                if let Some((anim,q)) = j.f.campanha.passo_kokatorimon() {
                    atores.canion(id,anim,q,ang,x,y,escala,t);
                    continue;
                }
            }
            if self.id==160 && id==161 && palco_canion.is_none() && j.f.original && j.f.campanha.flag(344) {
                atores.canion(161,43,17.,ang,x,y,escala,t);
                continue;
            }
            if id==3 && vencidos.contains(&Some((p,ang))) {
                atores.canion(id,43,20.,ang,x,y,escala,t);
                continue;
            }
            if self.id==145 && id==138 && j.f.original && palco_canion.is_none() {
                let (anim,q)=if j.f.campanha.flag(116){(28,24.)}else{(31,0.)};
                atores.canion(138,anim,q,ang,x,y,escala,t);
                continue;
            }
            if let Some(plano)=&palco_canion {
                let y=y-elevacao*escala;
                let (anim,q)=plano.pose(id,p).unwrap_or_else(||{
                    let q=j.pc.cena_canion.map(|m|m.q).or_else(||j.pc.cena_fabrica.map(|m|m.q)).or_else(||j.pc.cena_ninjamon.map(|m|m.q)).or_else(||j.pc.cena_leomon.map(|m|m.q)).or_else(||j.pc.cena_kokatorimon.map(|m|m.q)).or_else(||j.pc.cena_etemon.map(|m|m.q)).or_else(||j.pc.cena_vademon.map(|m|m.q)).or_else(||j.pc.cena_garurumon.map(|m|m.q)).or_else(||j.pc.cena_vegiemon.map(|m|m.q)).or_else(||j.pc.cena_raro.map(|m|m.q)).or_else(||j.pc.cena_frigimon.map(|m|m.q)).or_else(||j.pc.cena_desfecho.map(|m|m.q)).or_else(||j.pc.cena_monte.map(|m|m.q)).or_else(||j.pc.cena_skullgreymon.map(|m|m.q)).unwrap_or(j.pc.tempo_fala*20.);
                    (if mov {2}else{0},q)
                });
                if passageiro(id,elevacao) {
                    let z=if self.id==135 {82.}else{70.};
                    atores.a_bordo(id,anim,q,ang,x,y,escala,z,t);
                }
                else if id==0 && anim!=0 {atores.treinador_canion(anim,q,ang,x,y,escala,t);}
                else {atores.canion(id,anim,q,ang,x,y,escala,t);}
                continue;
            }
            if elevacao > 0. {
                atores.sobre_plataforma(id, self.tempo, ang, (x, y), escala, elevacao, t);
                continue;
            }
            if matches!(self.id,214|215) && crate::cozinheiros::especie(id).is_some() && id>=124 {
                let servindo = j.pc.pedido.is_some() && id!=161;
                let (anim,tempo) = crate::cozinheiros::gesto(id,if servindo {j.pc.tempo_fala}else{self.tempo},servindo);
                atores.desenhar(id,anim,tempo,ang,x,y,escala,W,H,&mut t.px,&mut t.z);
                continue;
            }
            if self.id == 134 && id == 57 && j.modo == Modo::Conversa && j.f.original {
                let (anim,q)=crate::campanha::curling::pose_penguinmon(j);
                atores.penguinmon(anim,q,ang,x,y,escala,t);
                continue;
            }
            if id==158 && j.f.original && matches!(self.id,27..=29|32) {
                let (clipe,q,angulo)=match j.pc.obra {
                    CenaObra::Saida(q)=>(4,q%25.,1.17646),
                    _ if self.id==28 || (self.id==32 && !j.f.campanha.atalho_aberto() && j.modo!=Modo::Conversa)=>(29,self.tempo*20.,ang),
                    _ if self.id==27 && matches!(j.pc.tunel,crate::campanha::EventoTunel::Duelo(27,_))=>(28,j.tempo*20.,ang),
                    _=>(0,self.tempo*20.,ang)
                };
                atores.drimogemon(clipe,q,angulo,x,y,escala,t);
                continue;
            }
            if self.id==204 && j.modo==Modo::Conversa {
                if let Some(g)=j.f.campanha.grey {
                    if id==129 {
                        let (anim,q,_)=g.rival();
                        atores.greymon(anim,q,ang,x,y,escala,t);
                        continue;
                    }
                    if id==0 {
                        let (anim,q)=g.treinador();
                        atores.treinador_greymon(anim,q,ang,x,y,escala,t);
                        continue;
                    }
                }
            }
            if matches!(self.id,79|82|83|86) && j.f.original {
                if let Some(etapa)=j.pc.koda {
                    // FC51 0500 e FC46 em KODA07. O terceiro canal de cada
                    // ATC contém o gesto 46 ou o ataque daquela espécie.
                    if id==j.f.amigo && etapa.acao==crate::campanha::AcaoKoda::Romper && etapa.q>=12. {
                        let tempo=((etapa.q-12.)*0.04).min(0.7999);
                        atores.desenhar(id,2,tempo,ang,x,y,escala,W,H,&mut t.px,&mut t.z);
                        continue;
                    }
                    if mov {
                        atores.desenhar(id,1,etapa.q/20.,ang,x,y,escala,W,H,&mut t.px,&mut t.z);
                        continue;
                    }
                }
                let pedregulho=self.id==86 && id==113 && j.modo==Modo::Atlas;
                let pose=if pedregulho {
                    Some((28,(self.tempo*20.-5.).clamp(0.,2.)))
                } else if j.modo==Modo::Conversa {
                    crate::campanha::pose_koda(j,id)
                } else {None};
                if let Some((anim,q))=pose {
                    if id==0 {atores.treinador_tyrannomon(anim,q,ang,x,y,escala,t);}
                    else {atores.tyrannomon(id,anim,q,ang,x,y,escala,t);}
                    continue;
                }
            }
            if matches!(self.id,107|108) && j.modo==Modo::Conversa {
                if id==0 {
                    if let Some(crate::campanha::MovimentoBesouro::Gesto(q))=j.pc.besouro {
                        atores.treinador_besouro(19,q,ang,x,y,escala,t);
                        continue;
                    }
                }
                if let Some((anim,q))=crate::campanha::gesto_besouro(j,self.id,id,p){
                    atores.besouro(id,anim,q,ang,x,y,escala,t);
                    continue;
                }
            }
            if vulcao && id==133 {
                let (anim,q)=match clipe_fogo {
                    28=>(28,ciclo_fogo),
                    4 if ciclo_fogo<56.=>(4,ciclo_fogo%10.),
                    _=>(0,j.tempo*20.)
                };
                atores.meramon(anim,q,ang,x,y,escala,t);
                continue;
            }
            if despertar && id==142 {
                let (anim,q)=match j.pc.angemon {
                    Some(a) if a.clipe==4=>(4,a.ciclo-(a.ciclo/20.).floor().min(3.)*20.),
                    Some(a)=>(a.clipe,a.ciclo),
                    None=>(0,j.tempo*20.)
                };
                atores.angemon(anim,q,ang,x,y,escala,t);
                continue;
            }
            if id == amigo && p == self.apoio && !mov && !anda && j.f.original
                && j.modo == Modo::Atlas && !self.guia && cena_livre
                && self.porta_fatorial.is_none() && (j.f.banheiro() || j.f.pede_comida()) {
                let anim = if j.f.banheiro() {16} else {15};
                let n = crate::atores::duracao_cuidado(amigo, anim);
                let q = (self.tempo*20.).rem_euclid(n+42.);
                if q<n {
                    atores.cuidado(id,anim,q,ang,x,y,escala,t);
                    continue;
                }
            }
            if self.id==72 && id==151 && j.modo==Modo::Conversa && j.f.original {
                let (anim,q)=crate::campanha::pose_patamon(j);
                atores.patamon(anim,q,ang,x,y,escala,t);
                continue;
            }
            if self.id==35 && id==157 && j.modo==Modo::Conversa && j.f.campanha.fala_bakemon().is_some() {
                let (anim,q)=crate::campanha::pose_bakemon(j);
                atores.bakemon(anim,q,ang,x,y,escala,t);
                continue;
            }
            atores.desenhar(
                id,
                mov as u8,
                if mov && self.id==134 && j.modo==Modo::Conversa {
                    (crate::campanha::curling::marcha_penguinmon(j).unwrap_or(0.)-if id==0 {10.} else {20.}).max(0.)/20.
                } else if let (171, Some(crate::campanha::VisitaNanimon::Fuga(_, t))) = (id, &j.pc.nanimon) {
                    t * 2.4
                } else if mov && self.id==226 && j.modo==Modo::Conversa { j.pc.tempo_fala }
                else if mov { self.passos } else { self.tempo },
                ang,
                x,
                y,
                escala,
                W,
                H,
                &mut t.px,
                &mut t.z,
            )
        }
        if let Some(r) = refeicao {
            r.alimento(t,cam.tela(self.p),cam.tela(self.apoio),escala);
        }
        if self.id==225 && j.modo==Modo::Conversa && j.f.original {
            crate::campanha::efeito_desfecho(j,&cam,t);
        }
        if self.id==9 && j.modo==Modo::Conversa && j.f.original {
            if let Some((etapa,q))=crate::campanha::efeito_ninjamon(j) {
                crate::campanha::fumaca_ninjamon(t,&cam,etapa,q);
            }
        }
        if self.id==160 && j.modo==Modo::Conversa && j.f.original {
            if let Some((cena,i))=j.f.campanha.fala_fabrica() {
                if let Some((alvo,q))=crate::campanha::faiscas_giromon(cena,i,j.pc.cena_fabrica) {
                    let (x,y)=cam.tela(alvo);
                    let f=(q/6.).clamp(0.,1.);
                    let luz=(255.*(1.-f)).round() as u32;
                    for n in 0..11 {
                        let a=n as f32*2.39996;
                        let r=(3.+f*(15.+(n*7%13) as f32))*escala;
                        let (dy,dx)=a.sin_cos();
                        for k in 0..4 {
                            let d=r*(1.-k as f32*0.07);
                            let cor=if k<2{0xfffbd1}else{0xffb521};
                            t.caixa((x+d*dx) as i32-2,(y+d*dy+f*f*12.*escala) as i32-2,4,4,2,cor,luz);
                        }
                    }
                }
            }
        }
        crate::luz::pintar(t, self.id, j.f.minutos);
        if matches!(self.id,88..=96|132..=136) {
            for i in 0..71 {
                let n = i as f32;
                let x = (n * 157.7 + 31. * (n + self.tempo * 0.55).sin() - 8. * self.tempo)
                    .rem_euclid(1280.);
                let y = (n * 229.1 + (24. + (i % 7) as f32 * 3.) * self.tempo) % 720.;
                let tam = 2 + (i % 3);
                t.caixa(
                    x as i32,
                    y as i32,
                    tam,
                    tam,
                    2,
                    0xecfeff,
                    110 + (i % 4) as u32 * 24,
                )
            }
        }
        if let Some(w)=j.pc.waru.filter(|_|self.id==151 && palco_canion.is_some()) {
            crate::campanha::efeito_waru(t,&cam,w,true);
        }
        // O prêmio cai aos pés do rival. O ícone só aparece após a
        // despedida para não cobrir Palmon e Kunemon durante a conversa.
        let esconder_premio = j.modo == Modo::Conversa
            && (j.f.campanha.interlocutor_presente() || j.f.campanha.fala_bosque().is_some()
                || j.f.campanha.fala_canion().is_some() || j.f.campanha.fala_ninjamon().is_some() || j.f.campanha.fala_leomon().is_some() || j.f.campanha.fala_kokatorimon().is_some() || j.f.campanha.fala_etemon().is_some() || j.f.campanha.fala_vademon().is_some() || j.f.campanha.fala_garurumon().is_some() || j.f.campanha.fala_vegiemon().is_some() || j.f.campanha.fala_raro().is_some() || j.f.campanha.fala_frigimon().is_some() || j.f.campanha.fala_skullgreymon().is_some() || j.f.campanha.fala_monte().is_some() || j.f.campanha.fala_desfecho().is_some());
        let esconder_premio=esconder_premio || self.id==151 && j.pc.waru.is_some();
        for q in j.f.no_chao.iter().filter(|_| !esconder_premio) {
            let (x, y) = cam.tela(q.pos);
            if !(-32. ..=1312.).contains(&x) || !(-32. ..=752.).contains(&y) {
                continue;
            }
            let cy = y as i32 - 28 + (3. * (self.tempo * 3.).sin()) as i32;
            // A projeção de uma queda atrás do treinador pode coincidir
            // com o rosto. Deslocar só a ficha visual, preservando o chão.
            let mut cx = x as i32;
            for p in [self.p, self.apoio] {
                let (px, py) = cam.tela(p);
                if (px - cx as f32).abs() < 60. && (py - cy as f32).abs() < 168. {
                    cx = px as i32
                        + if px > W as f32 - 106. || (x < px && px > 106.) {
                            -80
                        } else {
                            80
                        };
                }
            }
            t.sombra(x, y, 17., 156.);
            t.caixa(cx - 22, cy - 22, 44, 44, 22, SUN, 251);
            t.caixa(cx - 20, cy - 20, 40, 40, 20, INK, 249);
            crate::bolsa::icone(t, cx, cy, q.item, 17);
        }
        if let Some(tiro) = self.tiro {
            tiro.desenhar(t, &cam);
        }
        if oculto && j.modo != Modo::Conversa {
            crate::interface::ponto(t, x as i32, (y - 18. * escala) as i32, MINT)
        }
        if j.f.original {
            if matches!(self.id,115..=121) && j.f.campanha.ver_nevoa() {
                crate::campanha::bruma(t,self.tempo,j.f.campanha.nevoa_densa());
            }
            if self.id==141 && j.pc.pantano==crate::campanha::EventoPantano::Encantamento && !j.f.campanha.mais_falas() {
                crate::campanha::encantamento(t,&cam,j.pc.tempo_fala);
            }
            if self.id == 134 {
                if let Some(q) = crate::campanha::curling::marcha_penguinmon(j) {
                    let u = ((q-22.)/8.).clamp(0.,1.);
                    t.dim(INK,(256. * u * u * (3. - 2. * u)) as u32);
                }
            }
            if self.id==48 {crate::campanha::cortina_ogro(j,&cam,t);}
            self.fundo.clone_from(&t.px);
            if !self.em_porta_fatorial() {
                crate::icones::relogio(t, j);
                crate::icones::humor(t, j);
                if let Some(txt) = j.f.campanha.instrucao_obra() {
                    t.caixa(416, 23, 448, 47, 16, INK, 235);
                    t.centro(640, 46, &txt, 19, SUN)
                } else if let Some(txt) = j.f.campanha.dica_fabrica() {
                    t.caixa(340, 23, 600, 47, 16, INK, 235);
                    t.centro(640, 46, txt, 18, SUN)
                }
                if let Some(txt) = j.f.queixa() {
                    let (ax, ay) = cam.tela(self.apoio);
                    let x = (ax as i32).clamp(145, 1135);
                    let y = ((ay - 66. * escala) as i32).clamp(54, 573);
                    let w = txt.chars().count() as i32 * 10 + 40;
                    t.caixa(x - w / 2, y - 18, w, 37, 16, INK, 236);
                    t.centro(x, y, txt, 17, SUN);
                }
            }
        } else {
            for e in &a.saidas {
                let (x, y) = cam.tela((e.x, e.y));
                crate::interface::ponto(t, x as i32, y as i32, SUN)
            }
            t.caixa(23, 22, 399, 80, 17, INK, 227);
            t.texto(
                46,
                46,
                &format!(
                    "{}    •    {} / {} áreas visitadas",
                    if j.veio != Modo::Titulo {
                        "EXPLORAÇÃO"
                    } else {
                        "PASSEIO LIVRE"
                    },
                    j.f.visitou.len(),
                    ilha.areas().len()
                ),
                15,
                MINT,
            );
            t.texto(46, 76, &atlas::nome(&a.codigo), 23, WHITE);
            t.caixa(926, 22, 330, 46, 15, INK, 223);
            t.centro(
                1091,
                45,
                if j.veio == Modo::Campo {
                    "M   Rotas       Esc   Voltar à missão"
                } else {
                    "M   Rotas       Esc   Voltar ao Atlas"
                },
                17,
                WHITE,
            );
        }
        if self.em_porta_fatorial() {
            // Nenhum comando até concluir a passagem.
        } else if let Some(q) = queda.and_then(|i| j.f.no_chao.get(i)) {
            t.caixa(355, 626, 570, 54, 18, INK, 238);
            t.centro(
                640,
                653,
                &format!("X    Recolher {}", j.itens.nome(q.item)),
                19,
                SUN,
            )
        } else if j.f.original && proximo.is_some_and(|n| n.id == 171) {
            t.caixa(442, 626, 396, 54, 18, INK, 237);
            t.centro(640, 653, "X    Falar com Nanimon", 19, SUN)
        } else if let Some(txt) = ponto {
            t.caixa(270, 626, 740, 54, 18, INK, 237);
            t.centro(640, 653, txt, 18, SUN)
        } else if let Some(msg) = self
            .porta(a, j, ilha)
            .and_then(|s| j.f.campanha.bloqueio_tunel(self.id, s.destino))
            .filter(|_| j.f.original)
        {
            t.caixa(255, 626, 770, 54, 18, INK, 236);
            t.centro(640, 653, msg, 18, SUN)
        } else if let Some(s) = self.porta(a, j, ilha).and_then(|e| ilha.area(e.destino)) {
            // Quando a entrada fica no rodapé, a indicação não deve cobrir a dupla.
            let base = if [self.p, self.apoio].iter().any(|&p| {
                let (px,py) = cam.tela(p);
                py >= 606. && (318. ..962.).contains(&px)
            }) { 70 } else { 655 };
            t.caixa(378, base-28, 524, 56, 18, INK, 238);
            t.centro(
                640,
                base,
                &if self.id == 204 && s.id == 166 {
                    "X   Entrar no Monte Infinito".to_owned()
                } else {
                    format!("X   Ir para {}", atlas::nome(&s.codigo))
                },
                21,
                SUN,
            )
        } else if let Some((indice, _)) = servico {
            t.caixa(411, 629, 456, 52, 18, INK, 234);
            t.centro(
                640,
                655,
                &format!("X   {}", crate::portas::VILA[indice - 30].1),
                19,
                SUN,
            )
        } else if let Some(i) = treino {
            t.caixa(411, 629, 456, 52, 18, INK, 234);
            t.centro(
                640,
                655,
                &format!("X    {}", crate::original::placa_academia(j, i)),
                20,
                SUN,
            )
        } else if let Some(n) = proximo {
            t.caixa(373, 629, 534, 52, 18, INK, 234);
            let msg = if j.f.original
                && matches!(
                    (self.id, n.id),
                    (35, 157)
                ) {
                "X   Sim     •     C   Não".to_string()
            } else if self.id == 1 && n.id == 152 && !n.combate && j.veio != Modo::Titulo {
                "X   Conversar     •     C   Oferecer carne".to_owned()
            } else if j.f.original && n.combate {
                format!("X    Desafiar {}", j.nome(n.id))
            } else if n.combate {
                format!(
                    "X   Desafiar {}     •    {} PV    •    {} Bits",
                    j.nome(n.id),
                    n.pv,
                    n.bits
                )
            } else {
                format!("X   {}", j.nome(n.id))
            };
            t.centro(640, 655, &msg, 19, if n.combate { SUN } else { MINT });
            if self.perigo > 0. {
                t.barra(395, 673, 490, 5, self.perigo / 1.15, 0xff7965)
            }
        } else if !j.f.original && self.aviso > 0. {
            t.caixa(370, 627, 540, 56, 18, INK, 238);
            t.centro(
                640,
                655,
                if a.saidas.is_empty() {
                    "Área isolada. Esc para trocar de cenário."
                } else {
                    "Aproxime-se de uma saída marcada em amarelo."
                },
                19,
                WHITE,
            )
        }
        if !j.f.original && j.veio != Modo::Titulo {
            t.caixa(934, 612, 322, 84, 17, INK, 230);
            t.texto(953, 638, "CIDADE ARQUIVO", 15, MINT);
            t.texto(
                953,
                674,
                &format!(
                    "Prosperidade  {}   •   {} recrutas",
                    j.f.campanha.prosperidade(),
                    j.f.campanha.cidade().len()
                ),
                17,
                WHITE,
            );
            t.caixa(25, 612, 310, 84, 17, INK, 231);
            t.texto(
                46,
                637,
                &format!("{}    •    {} / {} PV", j.nome(amigo), j.f.pv, j.f.max),
                17,
                WHITE,
            );
            t.barra(46, 656, 264, 8, j.f.pv as f32 / j.f.max as f32, MINT);
            t.texto(46, 681, "F5   Salvar    •    B   Mochila", 15, LIGHT)
        }
        if self.guia {
            t.dim(INK, 145);
            t.painel(60, 48, 1160, 624);
            let z = (589. / s.w as f32).min(540. / s.h as f32);
            let (w, h) = ((s.w as f32 * z) as usize, (s.h as f32 * z) as usize);
            let (x0, y0) = (395 - w / 2, 360 - h / 2);
            for y in 0..h {
                for x in 0..w {
                    t.px[(y + y0) * W + x + x0] = s.pixels
                        [(y as f32 / z) as usize * s.w + (x as f32 / z) as usize]
                        & 0xffffff;
                }
            }
            t.texto(736, 122, &atlas::nome(&a.codigo), 26, WHITE);
            t.texto(
                736,
                168,
                &format!("{}   •   {} saídas", a.codigo, a.saidas.len()),
                19,
                LIGHT,
            );
            for (i, e) in a.saidas.iter().enumerate() {
                let x = (x0 as f32 + 4. * e.x * z) as i32;
                let y = (y0 as f32 + 4. * e.y * z) as i32;
                t.caixa(x - 13, y - 13, 27, 27, 13, SUN, 254);
                t.centro(x, y, &(i + 1).to_string(), 17, INK);
                if let Some(b) = ilha.area(e.destino) {
                    t.texto(
                        736,
                        222 + i as i32 * 42,
                        &format!("{}    {}", i + 1, atlas::nome(&b.codigo)),
                        21,
                        SUN,
                    )
                }
            }
            for n in &npcs {
                crate::interface::ponto(
                    t,
                    (x0 as f32 + 4. * n.p.0 * z) as i32,
                    (y0 as f32 + 4. * n.p.1 * z) as i32,
                    if n.combate { 0xff7878 } else { WHITE },
                )
            }
            crate::interface::ponto(
                t,
                (x0 as f32 + 4. * self.p.0 * z) as i32,
                (y0 as f32 + 4. * self.p.1 * z) as i32,
                MINT,
            );
            t.texto(736, 535, "O ponto turquesa mostra sua posição.", 18, MINT);
            t.texto(
                736,
                576,
                if a.saidas.is_empty() {
                    "Volte ao Atlas para trocar de área."
                } else {
                    "Use X perto de uma saída para atravessar."
                },
                18,
                WHITE,
            );
            if j.f.original {
                t.texto(
                    736,
                    615,
                    &format!(
                        "Prosperidade   {}    •    {} recrutados",
                        j.f.campanha.prosperidade(),
                        j.f.campanha.cidade().len()
                    ),
                    18,
                    LIGHT,
                );
            } else {
                t.texto(736, 615, "M   Voltar ao passeio", 18, LIGHT)
            }
        }
        t.dim(
            0x061426,
            (256. * (self.escurecer / 0.23).clamp(0., 1.)) as u32,
        );
        false
    }
}

#[test]
fn agumon_por_passeio_da_praca_e_da_academia() {
    use crate::original::{Fluxo, Pagina};
    let dir = Path::new("recursos");
    let ilha = Ilha::nova(dir);
    let m = Mundo::novo(dir);
    let atores = Atores::carregar(dir);
    let mut t = Tela::nova();
    let floresta = ilha.area(109).unwrap();
    // Reabrir o mapa sem uma travessia não recria a tomada da praça,
    // nem mesmo se o jogador salvou sobre a entrada nominal do MAP.
    for pos in [None, floresta.spawn(2), Some(floresta.inicio())] {
        assert!(!Passeio::abrir(dir, &m, floresta, pos).unwrap().entrada_praca);
    }
    for (origem, gatilho, praca) in [(180, 51, true), (112, 110, false)] {
        let mut j = Jogo::novo(dir, Default::default());
        Fluxo::iniciar(&mut j);
        j.f.original = true;
        j.f.amigo = 3;
        j.f.minutos = 480.;
        j.pc.tela = Pagina::Fora;
        j.veio = Modo::Campo;
        j.modo = Modo::Atlas;
        j.preparar(true);
        let area = ilha.area(origem).unwrap();
        let s = area.saidas.iter().find(|s| s.destino == 109 && s.gatilho == gatilho).unwrap();
        let mut cena = Passeio::abrir(dir, &m, area, Some((s.x, s.y))).unwrap();
        let mut quadro = |q: &mut Passeio, j: &mut Jogo, b, dt| {
            let k = Teclas { novas: b, pressionadas: b, ..Default::default() };
            j.explorando = Some(q.id);
            assert!(!q.quadro(dir, &m, &ilha, &mut t, &atores, j, k, dt));
        };
        quadro(&mut cena, &mut j, 0, 0.26);
        quadro(&mut cena, &mut j, OK, 0.04);
        quadro(&mut cena, &mut j, 0, 0.26);
        assert_eq!((cena.id, cena.p, cena.entrada_praca), (109, s.chegada, praca));
        quadro(&mut cena, &mut j, 0, 0.26);
        // Seguir pelo piso até o mesmo NPC nas duas rotas e confirmar.
        if !praca {
            quadro(&mut cena, &mut j, BAIXO | CORRER, 1.65);
        }
        quadro(&mut cena, &mut j, ESQ | CORRER, if praca { 2.3 } else { 0.25 });
        quadro(&mut cena, &mut j, OK, 0.04);
        quadro(&mut cena, &mut j, 0, 0.03);
        let luta = j.luta.as_ref().expect("Agumon de MAYO00");
        assert_eq!((luta.ativo().id, luta.ativo().max), (3, 400));
        let (p, _) = luta.apoio_luta(0).unwrap();
        let (r, _) = luta.apoio_luta(1).unwrap();
        // Na tomada do disco o parceiro começa à direita do rival.
        assert_eq!(p.0 > r.0, praca, "entrada de {origem}: {p:?} e {r:?}");
    }
}

#[test]
fn luz_campo_relogio_e_fundo() {
    use crate::original::{Fluxo, Pagina};
    let dir = Path::new("recursos");
    let ilha = Ilha::nova(dir);
    let m = Mundo::novo(dir);
    let atores = Atores::carregar(dir);
    let mut t = Tela::nova();
    let fotos=std::env::var_os("DW_FOTOS_CAMPANHA");
    for id in [204,112,205] {
        let mut j=Jogo::novo(dir, Default::default());
        Fluxo::iniciar(&mut j);
        j.f.original=true;
        j.f.amigo=3;
        j.pc.tela=Pagina::Fora;
        j.veio=Modo::Campo;
        j.modo=Modo::Atlas;
        j.preparar(true);
        j.explorando=Some(id);
        let area=ilha.area(id).unwrap();
        let mut c=Passeio::abrir(dir,&m,area,None).unwrap();
        c.escurecer=0.;
        let mut dia=vec![];
        for hora in [720,375,1050,1320,1440] {
            j.f.minutos=hora as f32;
            assert!(!c.quadro(dir,&m,&ilha,&mut t,&atores,&mut j,Teclas::default(),0.));
            if let Some(d)=&fotos {
                t.salvar(&Path::new(d).join(format!("luz-{id}-{hora}.png")));
            }
            assert_eq!(c.fundo.len(), W*H);
            if hora==720 {dia=c.fundo.clone();}
            else {
                let mudancas=c.fundo.iter().zip(&dia).filter(|(a,b)|a!=b).count();
                if id==205 {
                    // Os moradores entram e saem conforme o turno. Só o piso
                    // e a mobília precisam ficar idênticos no interior.
                    assert!(mudancas<W*H/15,"{hora} {mudancas}");
                    assert_eq!(&dia[0..W*80],&c.fundo[0..W*80]);
                }
                else {assert!(mudancas>W*H/2,"{id} {hora} {mudancas}");}
            }
            assert_eq!(j.f.minutos,hora as f32);
        }
    }
}
