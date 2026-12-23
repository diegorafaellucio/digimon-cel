//! Plano XZ da batalha em unidades do MAP. Os pés dos atores, as trajetórias
//! e a escolha de distância usam o mesmo estado. Não se alteram as coordenadas
//! de origem que identificam os adversários no save.
use super::camera_combate::Camera;
use super::{Duelo, Jogo, Ordem, BOLHA, P};

#[path = "origem_megalo.rs"]
mod origem_megalo;
#[path = "origem_agua.rs"]
mod origem_agua;
#[path = "origem_magma.rs"]
mod origem_magma;
#[path = "origem_perfume.rs"]
mod origem_perfume;
#[path = "origem_toss.rs"]
mod origem_toss;
#[path = "origem_nuvem.rs"]
mod origem_nuvem;
#[path = "origem_giga.rs"]
mod origem_giga;
#[path = "origem_vento.rs"]
mod origem_vento;
#[path = "origem_giro.rs"]
mod origem_giro;
#[path = "origem_agulha.rs"]
mod origem_agulha;
#[path = "origem_mergulho.rs"]
mod origem_mergulho;
#[path = "feixe.rs"]
mod feixe;
#[path = "origem_feixe.rs"]
mod origem_feixe;
#[path = "furacao.rs"]
mod furacao;
#[path = "laser.rs"]
mod laser;
#[path = "tremar_pedras.rs"]
pub(crate) mod pedras;
#[path = "guindaste.rs"]
mod guindaste;
pub(crate) use guindaste::Guindaste;
#[path = "origem_guindaste.rs"]
mod origem_guindaste;
#[path = "meltdown.rs"]
mod meltdown;
#[path = "aurora.rs"]
mod aurora;
#[path = "origem_aurora.rs"]
mod origem_aurora;
#[path = "aurora_cena.rs"]
mod aurora_cena;
#[path = "arremesso.rs"]
mod arremesso;
#[path = "origem_arremesso.rs"]
mod origem_arremesso;
#[path = "fumaca_arremesso.rs"]
mod fumaca_arremesso;
#[path = "arremesso_cena.rs"]
pub(crate) mod arremesso_cena;
#[path = "lagrima.rs"]
mod lagrima;
#[path = "respingo.rs"]
mod respingo;
#[path = "lagrima_cena.rs"]
pub(crate) mod lagrima_cena;
#[path = "tremar.rs"]
mod tremar;
#[path = "origem_tremar.rs"]
mod origem_tremar;
#[path = "tremar_cena.rs"]
mod tremar_cena;
#[path = "tempestade.rs"]
mod tempestade;
#[path = "temporal.rs"]
pub(crate) mod temporal;
#[path = "origem_tempestade.rs"]
mod origem_tempestade;
#[path = "tempestade_cena.rs"]
mod tempestade_cena;
#[path = "veneno.rs"]
mod veneno;
#[path = "po_veneno.rs"]
mod po_veneno;
#[path = "origem_veneno.rs"]
mod origem_veneno;
#[path = "origem_laser.rs"]
mod origem_laser;
#[path = "mergulho.rs"]
mod mergulho;
#[path = "estatica.rs"]
mod estatica;
#[path = "origem_estatica.rs"]
mod origem_estatica;
#[path = "agulha.rs"]
mod agulha;
#[path = "giro.rs"]
mod giro;
#[path = "vento.rs"]
mod vento;
#[path = "toss.rs"]
mod toss;
#[path = "origem_odor.rs"]
mod origem_odor;

#[path = "postura.rs"]
mod postura;
use postura::Postura;

const S: f32 = 0.145 * 3.;
fn delta(a: P, b: P) -> P {
    (b.0 - a.0, b.1 - a.1)
}
fn mais(a: P, b: P, k: f32) -> P {
    (a.0 + b.0 * k, a.1 + b.1 * k)
}
fn norma(v: P) -> f32 {
    v.0.hypot(v.1)
}
fn unitario(v: P) -> P {
    let d = norma(v);
    if d < 0.0001 {
        (1., 0.)
    } else {
        (v.0 / d, v.1 / d)
    }
}
fn dist2(a: P, b: P) -> i32 {
    let (x, y) = delta(a, b);
    (x * x + y * y).round() as i32
}
fn tela(p: P) -> P {
    (640. + p.0 * S, 420. + p.1 * S * 0.6)
}
fn plano(p: P) -> P {
    ((p.0 - 640.) / S, (p.1 - 420.) / (S * 0.6))
}

#[derive(Default, Clone, Copy)]
struct Corpo {
    p: P,
    raio: i32,
    altura: i32,
    especie: u32,
    anda: bool,
    marcha: usize,
    preparo: Option<Preparo>,
    invulneravel: i32,
    mover_na_pausa: bool,
    carga_maxima: bool,
    pronto_antes: Option<bool>,
    bloqueio: u8,
    reacao: u8,
    recuo: Option<Recuo>,
    retido: bool,
    postura: Postura,
    anterior: Option<P>,
    marcha_mira: Option<(P, i32)>,
    osso_antes: Option<[i32; 3]>,
    indice_mapa: usize,
}
#[derive(Clone, Copy)]
struct Recuo {
    clipe: u8,
    rumo: i32,
    indice: usize,
    resto: [i32; 2],
}
#[derive(Clone, Copy)]
struct Preparo {
    golpe: usize,
    alvo: usize,
    passos: u16,
    ritmo_minimo: i32,
    carregando: bool,
}
#[derive(Clone, Copy)]
struct Disparo {
    alvo: usize,
    tecnica: usize,
    origem: P,
    destino: P,
    longe: bool,
}
#[derive(Default)]
pub(super) struct Pista {
    corpos: [Corpo; 4],
    camera_praca: Option<Camera>,
    total: usize,
    min: P,
    max: P,
    disparo: Option<Disparo>,
    efeito: EfeitoFisico,
    explosoes: [Option<(u32,P)>;4],
    nevascas: [Option<u32>;4],
    // A origem dos dois clarões persiste depois do fim da ação.
    residuos_lagrima: [Vec<lagrima_cena::Gotas>;4],
    rastros_arremesso: [arremesso_cena::Rastro;4],
    contatos_arremesso: [Option<u32>;4],
    fagulhas: [Option<guindaste::Faiscas>;4],
    contatos_lagrima: [Option<u32>;4],
    contatos_tremar: [Option<u32>;4],
    temporais: [Vec<tempestade_cena::Cena>;4],
    contato_tempestade: [Option<u32>;4],
    po: [Vec<po_veneno::PoVeneno>;4],
    contato_po: [Option<u32>;4],
    // As últimas brasas continuam mesmo quando o clipe já acabou.
    brasas: [Option<(u32,[i32;3])>;4],
    flashes: [Option<(u32,[i32;3])>;4],
    ventos: [Option<vento::Rajada>;4],
    giros: [Option<giro::Disparos>;4],
    agulhas: [Option<agulha::Lancamento>;4],
    feixes: [Option<feixe::Lancamento>;4],
    estaticas: [Option<estatica::Descarga>;4],
    mergulhos: [Option<mergulho::Investida>;4],
    furacoes: [Option<furacao::Vendaval>;4],
    perfumes: [Perfume;4],
    eletricas: [Option<Eletrica>;4],
    arremessos: [toss::Rajada;4],
    resposta: Option<simultaneo::Resposta>,
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
enum Passo {
    Avanca,
    Recua,
    Pronto,
}

impl Pista {
    fn mundo_praca(p: P) -> [i32; 2] {
        [1805 + p.0.floor() as i32, 1676 + p.1.floor() as i32]
    }
    fn passo_valido(&self, i: usize, p: P) -> bool {
        let c = self.corpos[i];
        self.camera_praca.is_none_or(|cam| {
            cam.passo_valido(
                Self::mundo_praca(c.p),
                Self::mundo_praca(p),
                c.raio,
                [320, 90],
            )
        })
    }
    fn iniciar_recuo(&mut self, alvo: usize, autor: usize) {
        if self.camera_praca.is_none() {
            return;
        }
        let Some(contato) = self.efeito.impacto[alvo] else {
            return;
        };
        let p = self.corpos[alvo].p;
        let frente = delta(p, self.corpos[autor].p);
        let mut v = delta(p, contato);
        if norma(v) < 0.5 {
            v = frente;
        }
        let costas = v.0 * frente.0 + v.1 * frente.1 < 0.;
        if costas {
            v = (-v.0, -v.1);
        }
        self.corpos[alvo].recuo = Some(Recuo {
            clipe: if costas { 41 } else { 40 },
            rumo: reacao::angulo(v.0.round(), v.1.round()),
            indice: 0,
            resto: [0; 2],
        });
    }
    // SLUS 800D5340. Ao reagir, testa-se a aresta voltada para o
    // deslocamento em cada eixo. A marcha ignora o treinador, o recuo não.
    fn recuo_livre(&self, i: usize, q: P) -> bool {
        let c = self.corpos[i];
        let [x, z] = Self::mundo_praca(c.p);
        let [nx, nz] = Self::mundo_praca(q);
        let bloqueia = |[ox, oz]: [i32; 2], raio: i32| {
            let (a, b) = (nx - ox, nz - oz);
            let r = c.raio;
            a.abs() <= raio + r
                && b.abs() <= raio + r
                && (nx < x && (a - r).abs() <= raio
                    || nx > x && (a + r).abs() <= raio
                    || nz < z && (b - r).abs() <= raio
                    || nz > z && (b + r).abs() <= raio)
        };
        let o = self.corpos[1 - i];
        self.passo_valido(i, q)
            && !bloqueia(Self::mundo_praca(o.p), o.raio)
            && !bloqueia([1822, 1692], 100)
    }
    fn reagir(&self, i: usize, c: &mut Corpo) {
        let Some(r) = c.recuo.as_mut() else {
            return;
        };
        let mut resto = r.resto;
        let Some([x, z]) =
            reacao::movimento(c.especie as u16, r.clipe, r.indice, r.rumo, &mut resto)
        else {
            c.recuo = None;
            return;
        };
        // A animação continua mesmo quando o passo é barrado. Não guardar
        // a fração desse deslocamento para empurrar o ator no ciclo seguinte.
        r.indice += 1;
        let q = (c.p.0 + x as f32, c.p.1 + z as f32);
        if self.recuo_livre(i, q) {
            c.p = q;
            r.resto = resto;
        }
    }
    // A câmera gráfica acompanha o par. Os cálculos da IA continuam no
    // espaço do mapa, inclusive quando a janela desliza para manter o HUD livre.
    fn apresentar(&self, p: P) -> P {
        if self.camera_praca.is_none() {
            return tela(p);
        }
        let (a, b) = (self.corpos[0].p, self.corpos[1].p);
        let acompanhar = |u: f32, v: f32, t: f32, mi: f32, ma: f32| {
            let e = (u.min(v) + u.max(v)) * 0.5;
            let folga = ((ma - mi - (u - v).abs()) * 0.5).max(0.);
            let centro = (ma + mi) * 0.5;
            t + (centro - e).signum() * ((centro - e).abs() - folga).max(0.)
        };
        tela((
            acompanhar(a.0, b.0, p.0, self.min.0, self.max.0),
            acompanhar(a.1, b.1, p.1, self.min.1, self.max.1),
        ))
    }
    fn limitar(&self, p: P) -> P {
        if self.camera_praca.is_some() {
            return p;
        }
        (
            p.0.clamp(self.min.0, self.max.0),
            p.1.clamp(self.min.1, self.max.1),
        )
    }
    fn soma(&self, i: usize, o: usize) -> i32 {
        self.corpos[i].raio + self.corpos[o].raio
    }
    fn distancia(&self, i: usize, o: usize) -> i32 {
        dist2(self.corpos[i].p, self.corpos[o].p)
    }
    // BTL_tickMeleeAttack / BTL_tickRangedAttack. A distância da tabela
    // é quadrática e só determina quando o ator pode iniciar a animação.
    fn decidir(&self, j: &Jogo, i: usize, p: Preparo) -> Passo {
        let Some(g) = j.regras.golpes.get(p.golpe) else {
            return Passo::Pronto;
        };
        let r2 = self.soma(i, p.alvo).pow(2);
        let d = self.distancia(i, p.alvo);
        match g.alcance {
            1 if d > r2 => Passo::Avanca,
            2 | 3 if p.passos <= 80 => {
                let t = r2 + g.distancia2.max(0);
                let faixa = t * 3 / 10;
                if d > t + faixa {
                    Passo::Avanca
                } else if d < t - faixa {
                    Passo::Recua
                } else {
                    Passo::Pronto
                }
            }
            _ => Passo::Pronto,
        }
    }
    fn manter_distancia(&self, i: usize, o: usize) -> Passo {
        let contato = (self.soma(i, o) + 200).pow(2);
        let d = self.distancia(i, o);
        let (perto, longe) = if self.corpos[i].anda {
            (160000, 320000)
        } else {
            (0, 480000)
        };
        if d < contato + perto {
            Passo::Recua
        } else if d > contato + longe {
            Passo::Avanca
        } else {
            Passo::Pronto
        }
    }
    // A velocidade do atributo entra no relógio de ações. O passo no PC
    // aproxima o deslocamento do clipe de caminhada, ausente no ATC.
    fn andar(
        &self,
        i: usize,
        o: usize,
        dir: Passo,
        vivos: [bool; 4],
        lento: bool,
        marcha_mira: Option<(P, i32)>,
    ) -> P {
        let p = self.corpos[i].p;
        if dir == Passo::Pronto {
            return p;
        }
        let v = delta(p, self.corpos[o].p);
        let eixo = if let Some((_, rumo)) = marcha_mira {
            let [x, z] = reacao::girar(0, -1, rumo);
            (x as f32 / 4096., z as f32 / 4096.)
        } else {
            unitario(v)
        };
        let passo = passo_especie(self.corpos[i].especie, lento, self.corpos[i].marcha);
        // collisionGrace libera a última passada na direção do alvo do
        // soco. Nunca atravessar o centro do adversário em uma investida.
        let alcance = if self.total == 2
            && self.corpos[i]
                .preparo
                .is_some_and(|p| p.alvo == o && p.golpe == 43)
        {
            self.corpos[i].raio.max(self.corpos[o].raio) as f32
        } else {
            self.soma(i, o) as f32
        };
        let avanco = if dir == Passo::Avanca {
            passo.min((norma(v) - alcance).max(0.))
        } else {
            -passo
        };
        // Desviar em volta do flanco esquerdo ou direito quando outro
        // combatente ocupa a linha de aproximação. Sem consumir sorte.
        let lado = if (i + o) % 2 == 0 { 1. } else { -1. };
        let mut melhor = p;
        let mut valor = f32::NEG_INFINITY;
        for giro in [0., 0.53, -0.53, 1.05, -1.05, 1.57, -1.57, 2.1, -2.1] {
            let (s, c) = (giro * lado as f32).sin_cos();
            let d = (eixo.0 * c - eixo.1 * s, eixo.1 * c + eixo.0 * s);
            let q = self.limitar(mais(p, d, avanco));
            if !self.passo_valido(i, q) {
                continue;
            }
            let mut nota = c * avanco.abs() - (avanco.abs() - norma(delta(p, q))).max(0.) * 2.;
            for (k, vivo) in vivos.iter().enumerate().take(self.total) {
                if k == i || k == o || !*vivo {
                    continue;
                }
                let folga = norma(delta(q, self.corpos[k].p)) - self.soma(i, k) as f32;
                nota -= (-folga).max(0.) * 14. + (22. - folga).max(0.) * 0.65;
            }
            if nota > valor {
                melhor = q;
                valor = nota;
            }
        }
        melhor
    }
    // Projeção dos pares para fora da interseção, inclusive junto às bordas.
    fn separar(&mut self, vivos: [bool; 4]) {
        self.separar_ate(vivos, None)
    }
    fn separar_ate(&mut self, vivos: [bool; 4], contato: Option<f32>) {
        for _ in 0..12 {
            let mut mudou = false;
            for i in 0..self.total {
                if !vivos[i] {
                    continue;
                }
                for o in i + 1..self.total {
                    if !vivos[o] {
                        continue;
                    }
                    let (a, b) = (self.corpos[i].p, self.corpos[o].p);
                    let v = delta(a, b);
                    let sobra = contato.unwrap_or(self.soma(i, o) as f32) - norma(v);
                    if sobra <= 0.0001 {
                        continue;
                    }
                    mudou = true;
                    let u = unitario(v);
                    let pa = self.limitar(mais(a, u, -0.5 * sobra));
                    let pb = self.limitar(mais(b, u, sobra - norma(delta(a, pa))));
                    self.corpos[o].p = pb;
                    self.corpos[i].p =
                        self.limitar(mais(a, u, -(sobra - norma(delta(b, pb))).max(0.)));
                }
            }
            if !mudou {
                break;
            }
        }
    }
}

impl Duelo {
    // A tomada do disco começa na entrada 2 de MAYO00, vinda de TWNB01.
    // A entrada da academia tem outra posição e outra rolagem.
    pub(crate) fn entrada_praca(&mut self) {
        if self.ilha != Some(109)
            || self.pista.total != 2
            || self.rivais[0].id != 3
            || self.quadro > 30
            || self.pista.camera_praca.is_some()
            || self.competicao()
        {
            return;
        }
        if let Some(cam) = Camera::mapa(109) {
            self.pista.camera_praca = Some(cam);
            self.pista.corpos[0].p = (217., 15.);
            self.pista.corpos[1].p = (-217., -15.);
            self.pista.corpos[1].postura = Postura {
                clipe: 33,
                quadro: 9,
            };
        }
    }
    fn modo_rival(&mut self, i: usize) -> u8 {
        if let Some(cam) = self.pista.camera_praca {
            let c = self.pista.corpos[i];
            let osso = c
                .osso_antes
                .unwrap_or_else(|| c.postura.osso(c.especie, c.p, self.pista.corpos[0].p));
            cam.modo(osso, [320, 90], || self.aleatorio(2) == 1)
        } else {
            self.aleatorio(2) as u8
        }
    }
    pub(super) fn abrir_pista(&mut self, j: &Jogo) {
        let total = self.lados.len();
        let gelo = self.ilha == Some(102);
        let (pisos, min, max) = match (total, gelo) {
            (2, _) => (
                [(486., 357.), (794., 423.), (0., 0.), (0., 0.)],
                (335., 315.),
                (925., 485.),
            ),
            (3, true) => (
                [(539., 439.), (746., 347.), (958., 528.), (0., 0.)],
                (490., 304.),
                (991., 550.),
            ),
            (3, false) => (
                [(424., 425.), (738., 347.), (993., 528.), (0., 0.)],
                (320., 302.),
                (1060., 562.),
            ),
            (_, true) => (
                [(534., 446.), (681., 302.), (983., 381.), (894., 570.)],
                (490., 295.),
                (994., 570.),
            ),
            (_, false) => (
                [(390., 447.), (618., 310.), (1075., 384.), (922., 570.)],
                (320., 295.),
                (1080., 570.),
            ),
        };
        let p = &mut self.pista;
        p.total = total;
        p.camera_praca = None;
        p.resposta = None;
        p.min = plano(min);
        p.max = plano(max);
        for (i, &pos) in pisos.iter().enumerate().take(total) {
            let id = if i == 0 {
                j.f.amigo
            } else {
                self.rivais[i - 1].id
            };
            let (raio, altura) = crate::portes::corpo_luta(id);
            p.corpos[i] = Corpo {
                p: plano(pos),
                especie: id,
                // O primeiro rival na tela pode ter iniciado o encontro
                // sem ser a primeira entidade do mapa. Preservar a ordem
                // de criação na seleção de alvos do EFE 310.
                indice_mapa: if i==0 {0} else {
                    let r=&self.rivais[i-1];
                    j.regras.npcs.iter().enumerate()
                        .filter(|(_,n)| Some(n.area)==self.ilha && n.id==id)
                        .min_by(|(_,a),(_,b)| {
                            let dist=|v:[f32;2]| norma(delta((v[0],v[1]),r.pos));
                            dist(a.p).total_cmp(&dist(b.p))
                        }).map_or(i,|(k,_)|k+1)
                },
                raio: raio.max(1),
                altura: altura.max(1),
                ..Default::default()
            };
        }
        p.separar([true; 4]);
    }
    pub(crate) fn apoio_luta(&self, i: usize) -> Option<(P, bool)> {
        if i >= self.pista.total {
            return None;
        }
        let c = self.pista.corpos[i];
        // A passada de contato pode aproximar mais as raízes do que
        // permitem as malhas de PC. Abrir só os apoios na projeção,
        // sem alterar o vetor de mira nem as colisões da simulação.
        let mut apoio = c.p;
        if self.pista.total == 2 {
            let v = delta(self.pista.corpos[1 - i].p, c.p);
            let minimo = (self.pista.soma(0, 1) as f32 * 1.13).min(320.);
            let ajuste = (minimo - norma(v)).max(0.) * 0.5;
            apoio = mais(apoio, unitario(v), ajuste);
        }
        Some((
            self.pista.apresentar(apoio),
            c.anda && self.vivo(i) && self.fase < 3,
        ))
    }
    fn destino_atual(&self, d: Disparo, f: &EfeitoFisico, i: usize) -> P {
        if (matches!(d.tecnica,10|50) && f.idade<=21) || (d.tecnica==16 && f.idade<=41) {
            self.pista.corpos[d.alvo].p
        } else if self.camera_da_praca()
            && d.tecnica == 2
            && self.pista.corpos[i].especie == 3
            && f.idade < 11
        {
            self.pista.corpos[1 - i].p
        } else {
            d.destino
        }
    }
    pub(crate) fn mira_luta(&self) -> Option<P> {
        let t = self.pista.disparo?;
        (t.longe && self.fase > 0 && self.fase < 3 && t.tecnica == self.atual).then(|| {
            self.pista
                .apresentar(self.destino_atual(t, &self.pista.efeito, self.atacante()))
        })
    }
    pub(super) fn mover_combatentes(&mut self, j: &Jogo) {
        if !j.f.original {
            return;
        }
        if self.pista.total != self.lados.len() {
            self.abrir_pista(j)
        }
        if self.quadro % 3 == 0 {
            return;
        }
        let vivos = std::array::from_fn(|i| i < self.lados.len() && self.vivo(i));
        let mut proximas = self.pista.corpos;
        let mut jab = false;
        for i in 0..self.lados.len() {
            let c = &mut proximas[i];
            c.anterior = Some(c.p);
            c.marcha_mira = None;
            c.anda = false;
            c.marcha = 0;
            c.pronto_antes = None;
            c.invulneravel = (c.invulneravel - 1).max(0);
            // O último ciclo dos clipes 37 e 40 ainda pertence à reação.
            c.retido = self.camera_da_praca() && (c.bloqueio > 0 || c.reacao > 0);
            c.bloqueio = c.bloqueio.saturating_sub(1);
            c.reacao = c.reacao.saturating_sub(1);
            let atacando =
                self.fase != 0 && (self.atacante() == i || self.pista.resposta.is_some())
                    && !self.projetil_liberado(i);
            let ocupado =
                atacando || c.retido || c.bloqueio > 0 || c.reacao > 0 || self.condicao(i) >= 2;
            if !vivos[i] {
                self.lados[i].distracao.limpar();
            }
            if self.lados[i].distracao.consumir(ocupado) || c.bloqueio > 0 {
                continue;
            }
            if !vivos[i] || self.condicao(i) == 3 || self.lados[i].estado.transformando() {
                c.preparo = None;
                continue;
            }
            if c.retido {
                self.pista.reagir(i, c);
                continue;
            }
            if atacando {
                continue;
            }
            // O contador da pausa pode chegar a 1 durante uma defesa
            // ou recuo. Só o primeiro ciclo livre encerra a espera.
            if self.lados[i].pausa_livre && self.lados[i].espera == 1 {
                self.lados[i].espera = 0;
                c.mover_na_pausa = false;
            }
            let o = self.atacar_quem(i);
            if c.preparo.is_some_and(|p| {
                p.alvo != o || !vivos[p.alvo] || self.condicao(i) == 4 && p.golpe != BOLHA
            }) {
                c.preparo = None;
            }
            if !vivos[o] {
                continue;
            }
            // A IA decide o alcance com as posições do começo do ciclo.
            // Uma passada que cruza o limite só libera o ataque no próximo.
            let praca = self.pista.camera_praca.is_some();
            let mut carregando = false;
            if praca {
                if let Some(p) = c.preparo.as_mut() {
                    carregando = p.carregando;
                    p.carregando = self.lados[i].ritmo < p.ritmo_minimo;
                    c.pronto_antes =
                        Some(!carregando && self.pista.decidir(j, i, *p) == Passo::Pronto);
                }
            }
            let livre = i == 0 && !self.armado && self.lados[i].estado.obedece();
            let acao = if livre && self.ordem == Ordem::Afastar {
                self.pista.manter_distancia(i, o)
            } else if livre && self.ordem == Ordem::Defender {
                Passo::Pronto
            } else if self.lados[i].espera > 0 && c.mover_na_pausa {
                if c.carga_maxima {
                    Passo::Recua
                } else {
                    self.pista.manter_distancia(i, o)
                }
            } else if let Some(p) = c
                .preparo
                .filter(|p| carregando || self.lados[i].ritmo < p.ritmo_minimo)
            {
                if c.carga_maxima {
                    Passo::Recua
                } else if p.ritmo_minimo == 1 {
                    Passo::Pronto
                } else {
                    self.pista.manter_distancia(i, o)
                }
            } else if let Some(p) = c.preparo.as_mut() {
                let passo = self.pista.decidir(j, i, *p);
                if passo != Passo::Pronto {
                    p.passos = p.passos.saturating_add(1);
                }
                passo
            } else {
                Passo::Pronto
            };
            let (pv, max) = if i == 0 {
                (j.f.pv, j.f.max)
            } else {
                (self.rivais[i - 1].pv, self.rivais[i - 1].max)
            };
            let soco = acao == Passo::Avanca && c.preparo.is_some_and(|p| p.golpe == 43);
            jab |= soco;
            // A passada de Water Blit também segue o rumo Q12, inclusive
            // ao recuar. No eixo X o componente Z pode ser uma fração.
            let agua = c.preparo.is_some_and(|p|p.golpe==20) && acao!=Passo::Pronto;
            if praca && ((soco && c.especie == 3) || agua) {
                // Uma passada mantém o rumo enquanto a mira não sai do
                // lugar. Não recalcular o ângulo com os pés arredondados.
                let alvo = self.pista.corpos[o].p;
                c.marcha_mira = Some(
                    self.pista.corpos[i]
                        .marcha_mira
                        .filter(|(a, _)| *a == alvo)
                        .unwrap_or_else(|| {
                            let v = delta(c.p, alvo);
                            (alvo, reacao::angulo(v.0, v.1))
                        }),
                );
            }
            c.p = self
                .pista
                .andar(i, o, acao, vivos, pv * 5 <= max, c.marcha_mira);
            if acao != Passo::Pronto {
                c.marcha = self.pista.corpos[i].marcha.wrapping_add(1);
            }
            c.anda = norma(delta(self.pista.corpos[i].p, c.p)) > 0.3;
        }
        // Em duelo, conservar a distância já atingida enquanto o par
        // se afasta. Uma segunda investida não pode atravessar o alvo.
        // Em grupo a separação continua a usar os raios inteiros.
        let contato = if self.pista.total == 2 {
            let d = norma(delta(self.pista.corpos[0].p, self.pista.corpos[1].p));
            if jab {
                Some(proximas[0].raio.max(proximas[1].raio) as f32)
            } else {
                Some(d.min(self.pista.soma(0, 1) as f32))
            }
        } else {
            None
        };
        if self.camera_da_praca() && self.quadro > 30 {
            // A decisão lê a junta do ciclo anterior. Guardar os dois
            // apoios antes das passadas ou da separação visual dos atores.
            let ant = self.pista.corpos[1];
            let c = &mut proximas[1];
            c.osso_antes = Some(ant.postura.osso(ant.especie, ant.p, self.pista.corpos[0].p));
            let lento = self.rivais[0].pv * 5 <= self.rivais[0].max;
            c.postura = if let Some(r) = ant.recuo {
                Postura {
                    clipe: r.clipe,
                    quadro: (r.indice + 2).min(41),
                }
            } else if ant.bloqueio > 0 {
                Postura {
                    clipe: 37,
                    quadro: 11usize.saturating_sub(c.bloqueio as usize).clamp(1, 9),
                }
            } else if self.fase != 0 && (self.atacante() == 1 || self.pista.resposta.is_some()) {
                Postura::default()
            } else {
                let clipe = match (c.marcha > 0, lento) {
                    (true, true) => 35,
                    (true, false) => 36,
                    (false, true) => 34,
                    (false, false) => 33,
                };
                ant.postura.proxima(c.especie, clipe)
            };
        }
        self.pista.corpos = proximas;
        self.pista.separar_ate(vivos, contato);
        // Antes do primeiro deslocamento vale a proximidade do encontro
        // no campo, inclusive para o primeiro comando de troca de mira.
        if proximas.iter().any(|c| c.anda) {
            self.proximidade
                .sort_by_key(|&i| self.pista.distancia(0, i));
        }
    }

    pub(crate) fn pose_reacao(&self, i: usize) -> Option<(u8, f32)> {
        self.pista.camera_praca?;
        let c = self.pista.corpos.get(i)?;
        if c.bloqueio > 0 {
            Some((37, 9u8.saturating_sub(c.bloqueio) as f32))
        } else {
            let r = c.recuo?;
            Some((r.clipe, r.indice.saturating_sub(1) as f32))
        }
    }

    pub(super) fn camera_da_praca(&self) -> bool {
        self.pista.camera_praca.is_some()
    }

    pub(super) fn preparar_golpe(&mut self, j: &Jogo, i: usize, o: usize) -> Option<usize> {
        if !j.f.original || self.pista.total == 0 {
            return self.tecnica(j, i);
        }
        self.pista.resposta = None;
        let d = self.selecionar_disparo(j, i, o, false)?;
        self.pista.efeito = EfeitoFisico {
            idade: 1,
            sorte: self.semente ^ self.quadro,
            ..Default::default()
        };
        self.pista.disparo = Some(d);
        Some(d.tecnica)
    }

    fn selecionar_disparo(
        &mut self,
        j: &Jogo,
        i: usize,
        o: usize,
        paralelo: bool,
    ) -> Option<Disparo> {
        if self.pista.corpos[i].retido
            || self.pista.corpos[i].bloqueio > 0
            || self.lados[i].distracao.pausado()
        {
            return None;
        }
        let pendente = self.pista.corpos[i].preparo.take();
        let p = match pendente {
            Some(p)
                if p.alvo == o
                    && !self.contra.is_some_and(|(a, _)| a == i)
                    && !(i == 0 && self.armado && p.golpe != self.lados[0].especial) =>
            {
                p
            }
            _ => {
                let campo = self.carga_no_campo(j);
                let modo = if !campo {
                    0
                } else if i == 0 {
                    u8::from(!matches!(self.ordem, Ordem::Livre | Ordem::Alvo))
                } else {
                    self.modo_rival(i)
                };
                self.pista.corpos[i].carga_maxima = modo == 2;
                // BTL_tickChargeupState inverte os modos de deslocamento
                // quando o slot sorteado é uma pausa, sem golpe pendente.
                self.pista.corpos[i].mover_na_pausa = campo && modo != 1;
                let golpe = self.tecnica(j, i)?;
                self.pista.corpos[i].mover_na_pausa = false;
                let ritmo_minimo = match j.regras.golpes.get(golpe) {
                    Some(g) if campo && golpe != 45 && golpe != BOLHA && !g.especial => {
                        match modo {
                            2 => 100,
                            1 => g.poder.min(100),
                            _ => 1,
                        }
                    }
                    _ => i32::MIN,
                };
                Preparo {
                    golpe,
                    alvo: o,
                    passos: 0,
                    ritmo_minimo,
                    carregando: self.lados[i].ritmo < ritmo_minimo,
                }
            }
        };
        if self.lados[i].ritmo < p.ritmo_minimo
            || (paralelo && !paralelizavel(p.golpe, self.pista.corpos[i].especie))
            || (p.golpe != 45
                && !self.pista.corpos[i]
                    .pronto_antes
                    .unwrap_or_else(|| self.pista.decidir(j, i, p) == Passo::Pronto))
        {
            self.pista.corpos[i].preparo = Some(p);
            return None;
        }
        if self.camera_da_praca() {
            // A troca de clipe descarta o resto da marcha em Q15.
            let c = &mut self.pista.corpos[i];
            c.p = (c.p.0.floor(), c.p.1.floor());
        }
        Some(Disparo {
            alvo: o,
            tecnica: p.golpe,
            origem: self.pista.corpos[i].p,
            destino: self.pista.corpos[o].p,
            longe: j
                .regras
                .golpes
                .get(p.golpe)
                .is_some_and(|g| matches!(g.alcance, 2 | 3)),
        })
    }
}

impl Duelo {
    pub(crate) fn raio_onda(&self) -> f32 {
        self.pista.efeito.onda.max(100.) * S
    }
    pub(super) fn mudar_ordem_pista(&mut self) {
        self.pista.corpos[0].preparo = None
    }
}
fn passo_especie(id: u32, lento: bool, indice: usize) -> f32 {
    type Passos = (u32, Vec<f32>, Vec<f32>);
    static T: std::sync::OnceLock<Vec<Passos>> = std::sync::OnceLock::new();
    let dados = T.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/passos.json")).unwrap()
    });
    if let Some((_, normal, devagar)) = dados.iter().find(|r| r.0 == id) {
        let passos = if lento { devagar } else { normal };
        return passos[indice % passos.len()].max(0.);
    }
    if lento {
        21.
    } else {
        44.44
    }
}
#[derive(serde::Deserialize)]
struct Perfil {
    id: usize,
    janela: [i32; 2],
    #[serde(default)]
    disparo: i32,
    contato: [i32; 2],
    origens: Vec<[i32; 5]>,
    volume: [i32; 3],
    #[serde(default)]
    raios: Vec<i32>,
    #[serde(default)]
    intervalo: i32,
    #[serde(default)]
    vida: i32,
    #[serde(default)]
    modulo_auxiliar:i32,
    #[serde(default)]
    limite_auxiliar:usize,
    #[serde(default)]
    modulo_visual:i32,
}
fn perfil(id: usize) -> &'static Perfil {
    #[derive(serde::Deserialize)]
    struct Dados {
        tecnicas: Vec<Perfil>,
    }
    static T: std::sync::OnceLock<Dados> = std::sync::OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../recursos/dados/impactos.json")).unwrap())
        .tecnicas
        .iter()
        .find(|p| p.id == id)
        .expect("Técnica sem volume")
}
fn deslocamento(id: u32, g: usize, idade: i32) -> Option<(f32, f32, f32)> {
    static T: std::sync::OnceLock<Vec<[i32; 6]>> = std::sync::OnceLock::new();
    let tab = T.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/ancoras.json")).unwrap()
    });
    let linha = tab
        .iter()
        .find(|v| v[0] == g as i32 && v[1] == id as i32 && v[2] == idade)?;
    Some((linha[3] as f32, linha[4] as f32, linha[5] as f32))
}

// 44 e 48 têm o mesmo nome no disco. Só 44 usa a janela 11..=14.
// A vaga de cada movimento é 46 + posição no repertório da própria ficha.
fn amostras_chute(especie: u32) -> Option<i32> {
    static CLIPES: std::sync::OnceLock<Vec<[u32; 3]>> = std::sync::OnceLock::new();
    CLIPES.get_or_init(|| serde_json::from_str(include_str!(
        "../recursos/dados/clipes-chute.json"
    )).unwrap()).iter().find(|c| c[0] == especie).map(|c| c[2] as i32)
}
// O mesmo Digimon pode usar mais de um movimento. Ninjamon 58, por
// exemplo, usa o clipe 49 para o chute e o 52 para Danger Sting.
fn amostras_tecnica(g: usize, especie: u32) -> Option<i32> {
    match g {
        9 => crate::atores::CLIPES_GIRO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        24 => crate::atores::CLIPES_GUINDASTE.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        7 => crate::atores::CLIPES_MELTDOWN.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        22 => crate::atores::CLIPES_AURORA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        23 => crate::atores::CLIPES_LAGRIMA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        40 => crate::atores::CLIPES_TREMAR.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        14 => crate::atores::CLIPES_TEMPESTADE.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        32 => crate::atores::CLIPES_VENENO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        5 => crate::atores::CLIPES_LASER.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        12 => crate::atores::CLIPES_ESTATICA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        15 => crate::atores::CLIPES_FURACAO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        47 => crate::atores::CLIPES_MERGULHO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        1 => crate::atores::CLIPES_FEIXE.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        19 => crate::atores::CLIPES_AGULHA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        13 => crate::atores::CLIPES_VENTO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        18 => crate::atores::CLIPES_INVERNO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        16 => crate::atores::CLIPES_GIGA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        10 => crate::atores::CLIPES_NUVEM.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        50 => crate::atores::CLIPES_ARREMESSO.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        54 => crate::atores::CLIPES_TOSS.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        36 => crate::atores::CLIPES_PERFUME.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        4 => crate::atores::CLIPES_MAGMA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        20 => crate::atores::CLIPES_AGUA.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        49 => crate::atores::CLIPES_ODOR.iter().find(|c| c[0]==especie).map(|c| c[2] as i32),
        11 | 17 | 38 | 46 => {
            type Clipes = std::sync::OnceLock<Vec<[u32; 3]>>;
            static FERROES: Clipes = Clipes::new();
            static SOCOS: Clipes = Clipes::new();
            static GELO: Clipes = Clipes::new();
            static RAIOS: Clipes = Clipes::new();
            let (cache, dados) = if g == 11 {
                (&RAIOS, include_str!("../recursos/dados/clipes-megalo.json"))
            } else if g == 17 {
                (&GELO, include_str!("../recursos/dados/clipes-estatua.json"))
            } else if g == 38 {
                (&FERROES, include_str!("../recursos/dados/clipes-ferrao.json"))
            } else {
                (&SOCOS, include_str!("../recursos/dados/clipes-megaton.json"))
            };
            cache.get_or_init(|| serde_json::from_str(dados).unwrap())
                .iter().find(|c| c[0] == especie).map(|c| c[2] as i32)
        }
        44 | 48 if (g == 48) == matches!(especie, 26 | 33 | 36 | 75 | 148) => amostras_chute(especie),
        _ => None,
    }
}
fn fim_clipe(g: usize, especie: u32) -> i32 {
    // A idade começa em 1. Em MAYO00 Greymon volta à marcha em 23,
    // Unimon em 61 e Kabuterimon em 31. O último ciclo ainda é do golpe.
    let espera = matches!((g, especie), (1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 46 | 49, _) | (44, 5) | (48, 33 | 75));
    amostras_tecnica(g, especie).unwrap() + 1 + i32::from(espera)
}
fn paralelizavel(g: usize, especie: u32) -> bool {
    matches!(g, 2 | 43) || amostras_tecnica(g, especie).is_some()
}

// ETCHI/EFEDAT.EFE usa um teste de segmento para os golpes de perto e caixas
// tridimensionais para as partículas. Valores no verificador de impactos.
#[derive(Default)]
struct Nevasca {
    liberada: bool,
    contatos: u8,
    ossos: [Option<[i32;3]>;4],
}
impl Nevasca {
    // EFE 274. O filho começa em q10, mesmo que a pose se encerre
    // antes da varredura da arena. Sua idade 47 corresponde a q56.
    fn passo(&mut self, q:i32, interrompido:bool, alvos:u8, marcados:u8) -> u8 {
        if q==10 {self.liberada=!interrompido;}
        if q>=75 {self.liberada=false;}
        self.contatos=if self.liberada && q==56 {alvos & !marcados} else {0};
        self.contatos
    }
    fn ponto(osso:[i32;3], rumo:i32)->[i32;3] {
        Perfume::ponto(osso,rumo)
    }
}

#[derive(Default)]
struct EfeitoFisico {
    idade: i32,
    encerrado: bool,
    recuperou: bool,
    atingidos: u8,
    contato_pendente: u8,
    resto_gelo: [i32;2],
    particulas: Vec<Chama>,
    nuvens: Vec<Nuvem>,
    gelo: Vec<Gelo>,
    ordem_gelo:[usize;4],
    cobertura: u8,
    defesas: u8,
    onda: f32,
    primeiro: Option<i32>,
    reagir: bool,
    impacto: [Option<P>; 4],
    centro_chama: Option<(P, f32)>,
    passo_agua: P,
    bomba: Option<Bomba>,
    nevasca: Nevasca,
    guindaste: Option<Box<guindaste::Guindaste>>,
    som_pinca: bool,
    centro_meltdown: Option<[i32;3]>,
    aurora: aurora::Aurora,
    geada: [Option<[i32;3]>;4],
    arremesso: arremesso::Arremesso,
    lagrima: lagrima::Lagrima,
    gotas: lagrima_cena::Gotas,
    tremar: tremar::Tremar,
    rumo_tremar: i32,
    fila_tremar: [Option<usize>;3],
    tempestade: tempestade::Tempestade,
    veneno: veneno::Veneno,
    laser: laser::Laser,
    ossos_area: [Option<[i32;3]>;4],
    contatos_area: u8,
    vento_em_voo: bool,
    giro_em_voo: bool,
    agulha_em_voo: bool,
    feixe_em_voo: bool,
    som_do_feixe: bool,
    som_da_agulha: bool,
    som_mergulho: bool,
    som_furacao: bool,
    sons_giro: u8,
    fila_giro: [Option<usize>;3],
    som_do_vento: bool,
    perfume_liberado: bool,
    nuvem_em_voo: bool,
    toss_em_voo: bool,
    interrompido: bool,
    pareado: bool,
    sorte: u32,
}
// EFEDAT.EFE 292. A névoa e a onda permanecem visíveis depois da
// interrupção ou saída da pose. Cada lançador tem seu próprio relógio.
#[derive(Default)]
struct Perfume {
    nevoa: Vec<(u32,[i32;3],[i32;2])>,
    onda: Option<(u32,[i32;3])>,
    contatos: [Option<(u32,[i32;3])>;4],
}
impl Perfume {
    fn emitir(&mut self, quadro:u32, q:i32, c:Corpo, (dx,dz):P, sorte:&mut u32)->[i32;3] {
        let (x,y,z)=origem_perfume::origem(c.especie as usize,q,reacao::angulo(dx,dz)).unwrap();
        let pos=[c.p.0.round() as i32+x,y,c.p.1.round() as i32+z];
        let passo=std::array::from_fn(|_|aleatorio_efeito(sorte,8)-4);
        self.nevoa.push((quadro,pos,passo));
        pos
    }
    // API 08. Projetar a junta 1 da pose disponível, com o avanço
    // de 25 unidades em 512 rumos. A posição não restringe o acerto.
    fn ponto(osso:[i32;3], rumo:i32) -> [i32;3] {
        let a=rumo & 4088;
        let [dx,dz]=reacao::girar(0,-25,a);
        let eixo=|v:i32,positivo:i32| if a==positivo {25} else {(v>>12).min(24)};
        [osso[0]+eixo(dx,3072),osso[1],osso[2]+eixo(dz,2048)]
    }
    fn alvo(c:Corpo, olhar:P)->[i32;3] {
        let (dx,dz)=delta(c.p,olhar);
        let [x,y,z]=c.postura.osso(c.especie,c.p,olhar);
        let [ax,az]=Pista::mundo_praca((0.,0.));
        Self::ponto([x-ax,y,z-az],reacao::angulo(dx,dz))
    }
}

// EFEDAT.EFE 260. A origem é a junta no último ciclo de preparação.
// Nos 19 avanços o destino é lido novamente. As duas divisões com
// sinal precisam truncar separadamente, inclusive em diagonais.
struct Bomba {
    pos: [i32; 3],
    anterior: [i32; 3],
    altura: i32,
}
impl Bomba {
    fn preparar(c: Corpo, destino: P) -> Self {
        let v = delta(c.p,destino);
        let (x,y,z)=origem_magma::origem(c.especie as usize,reacao::angulo(v.0,v.1)).unwrap();
        let pos=[c.p.0.round() as i32+x,y,c.p.1.round() as i32+z];
        Self {pos,anterior:pos,altura:y}
    }
    fn avancar(&mut self, i:i32, alvo:P) {
        self.avancar_em_xz(i,alvo);
        self.pos[1]=self.altura+i*(self.altura/(-19)-95)+5*i*(i-1);
    }
    fn avancar_em_xz(&mut self, i:i32, alvo:P) {
        self.anterior=self.pos;
        for (k,t) in [(0,alvo.0),(2,alvo.1)] {
            let p=self.pos[k];
            let meio=p+8*(t.round() as i32-p)/9;
            self.pos[k]+=(meio-p)/(20-i);
        }
    }
}

// EFE 266. A junta e os pés são os do primeiro ciclo, inclusive se o
// personagem continuar andando ou se o clipe acabar antes do lançamento.
struct Eletrica {
    inicio:u32,
    origem:[i32;3],
    voo:Bomba,
    cancelado:Option<i32>,
    fim:Option<u32>,
}
impl Eletrica {
    fn criar(id:u32,pe:P,rumo:i32,quadro:u32)->Self {
        let (x,y,z)=origem_nuvem::origem(id as usize,rumo).unwrap();
        let pos=[pe.0.round() as i32+x,y,pe.1.round() as i32+z];
        Self {inicio:quadro,origem:pos,voo:Bomba{pos,anterior:pos,altura:y},cancelado:None,fim:None}
    }
    fn mover(&mut self,i:i32,alvo:P) {
        self.voo.avancar_em_xz(i,alvo);
        let y=self.origem[1];
        self.voo.pos[1]=y+i*(y/(-19)-66)+7*i*(i-1)/2;
    }
    fn atingir(&mut self,q:u32,alvo:Corpo,vivo:bool)->bool {
        if self.fim.is_some() {return false;}
        self.fim=Some(q);
        vivo && alvo.invulneravel==0 && alvo.reacao==0
    }
    fn contagens(q:i32,cancelado:Option<i32>)->[usize;6] {
        let limite=cancelado.unwrap_or(21);
        let carga=(2..=12).filter(|&i|i<limite && q>=i && q<i+12).count();
        let raios=if q>=3 && q<limite {9} else {0};
        let ativo=cancelado.is_none();
        let nucleo=usize::from(ativo && (21..=39).contains(&q));
        let arcos=if ativo && (40..=47).contains(&q) {4} else {0};
        let fragmentos=if ativo && (40..=48).contains(&q) {7} else {0};
        [carga,raios,nucleo,15*nucleo,arcos,fragmentos]
    }
}
impl Duelo {
    pub(super) fn iniciar_nuvem_eletrica(&mut self) {
        let d=self.pista.disparo.unwrap();
        let i=self.atacante();
        let (dx,dz)=delta(d.origem,d.destino);
        self.pista.eletricas[i]=Some(Eletrica::criar(self.pista.corpos[i].especie,d.origem,reacao::angulo(dx,dz),self.quadro));
    }
}

// Odor Spray. A caixa cresce enquanto o centro percorre uma parábola.
// A emissão ocorre em ciclos alternados. Os três ciclos de dissipação
// mantêm a imagem no ar mesmo quando a caixa de contato já expirou.
struct Nuvem {
    pos: [i32; 3],
    velocidade: [i32; 3],
    rumo: i32,
    idade: i32,
}
impl Nuvem {
    fn nova(c: Corpo, rumo: i32, ciclo: i32, velocidade: [i32; 3]) -> Self {
        let (x,y,z) = origem_odor::origem(c.especie as usize, ciclo, rumo).unwrap();
        Self {
            pos: [c.p.0.floor() as i32+x,y,c.p.1.floor() as i32+z],
            velocidade, rumo, idade: 0,
        }
    }
    fn mover(&mut self) {
        let [x,y,z] = self.velocidade;
        let [dx,dz] = reacao::girar(x,z,self.rumo);
        self.pos[0] += dx >> 14;
        self.pos[1] += y >> 2;
        self.pos[2] += dz >> 14;
        self.velocidade = [x,y-8,z+6];
        self.idade += 1;
    }
    fn toca(&self, c: Corpo, r: i32) -> bool {
        let [x,y,z] = self.pos;
        let alcance = (r + (c.raio >> 1)) as f32;
        let h = c.altura >> 1;
        (x as f32-c.p.0).abs() <= alcance && (y+h).abs() <= h+r
            && (z as f32-c.p.1).abs() <= alcance
    }
}
impl EfeitoFisico {
    fn passo_odor(&mut self, perfil:&Perfil, corpos:&[Corpo;4], alvos:u8) -> (u8,bool) {
        self.cobertura = 0;
        self.nuvens.retain(|n| n.idade < perfil.vida);
        let mut novos = 0;
        for n in &mut self.nuvens {
            n.mover();
            let Some(&r) = perfil.raios.get((n.idade-1) as usize) else { continue; };
            // Uma entidade por chamada da nuvem, no máximo uma entrada
            // por entidade a cada ciclo. A defesa contínua não sorteia
            // de novo o dano, o custo nem a condição de paralisia.
            for (k,&c) in corpos.iter().enumerate() {
                let bit = 1 << k;
                if (alvos & !self.cobertura & bit) == 0 || !n.toca(c,r) {continue;}
                // BTL_REL +13B98 ignora a vítima já marcada. Se houve
                // dano, a mesma nuvem ainda pode encontrar outro rival.
                if self.atingidos & bit != 0 && self.defesas & bit == 0 { continue; }
                self.cobertura |= bit;
                if self.atingidos & bit == 0 && c.invulneravel == 0 {
                    self.impacto[k] = Some((n.pos[0] as f32,n.pos[2] as f32));
                    novos |= bit;
                }
                break;
            }
        }
        let fim = (self.interrompido || self.idade >= perfil.janela[1]) && self.nuvens.is_empty();
        (novos,fim)
    }
}
// EFEDAT 272. O gelo nasce em três faixas. A segue a caixa do disco.
// B (cristais grandes) e C (névoa menor) só aparecem na imagem.
struct Gelo {
    tipo:u8,
    pos:[i32;3],
    rumo:i32,
    velocidade:[i32;3],
    idade:i32,
    escala:i32,
    giro:i32,
    u:i32,
}
impl Gelo {
    fn mover(&mut self) {
        let [x,y,z]=self.velocidade;
        let [dx,dz]=reacao::girar(x,z,self.rumo);
        self.pos[0]+=dx>>14;
        self.pos[1]+=y>>2;
        self.pos[2]+=dz>>14;
        self.velocidade=[x,y-if self.tipo==1 {1} else {8},z+6];
        self.idade+=1;
    }
    fn toca(&self,c:Corpo,r:i32)->bool {
        let [x,y,z]=self.pos;
        let h=c.altura>>1;
        let a=(r+(c.raio>>1)) as f32;
        (x as f32-c.p.0).abs()<=a && (z as f32-c.p.1).abs()<=a && (y+h).abs()<=h+r+60
    }
}
impl EfeitoFisico {
    fn emitir_gelo(&mut self,especie:u32,pe:P,rumo:i32) {
        let q=self.idade;
        let p=perfil(16);
        if self.interrompido || !(p.janela[0]..=p.janela[1]).contains(&q) {return;}
        let (x,y,z)=origem_giga::origem(especie as usize,q,rumo).unwrap();
        let pos=[pe.0.floor() as i32+x,y,pe.1.floor() as i32+z];
        let mut sorte=|k|aleatorio_efeito(&mut self.sorte,k);
        // A quarta chamada de B, no ciclo 40, encontra as três vagas
        // ocupadas. Nesse caso não se consomem os cinco sorteios.
        let n=self.gelo.iter().filter(|g|g.tipo==1).count();
        if q%p.modulo_auxiliar==0 && n<p.limite_auxiliar {
            let velocidade=[sorte(110)-55,sorte(30)+10,sorte(40)-160];
            let escala=sorte(1200)+1600;
            let giro=sorte(32768);
            self.gelo.push(Gelo{tipo:1,pos,rumo,velocidade,idade:0,escala,giro,u:if n==1 {96}else{64}});
        }
        let tipo=if q%p.modulo_visual==0 {2}else{0};
        let velocidade=[sorte(60)-30,sorte(40)+60,sorte(40)-160];
        self.gelo.push(Gelo{tipo,pos,rumo,velocidade,idade:0,escala:4096,giro:0,u:0});
    }
    fn passo_gelo(&mut self,p:&Perfil,corpos:&[Corpo;4],alvos:u8)->(u8,bool) {
        self.cobertura=0;
        let mut ordem=[0,1,2,3];
        ordem.sort_unstable_by_key(|&k|(corpos[k].indice_mapa,k));
        self.gelo.retain(|g|g.idade<p.vida);
        for g in &mut self.gelo {
            g.mover();
            if g.tipo!=0 || !(p.contato[0]..=p.contato[1]).contains(&g.idade) {continue;}
            let raio=p.raios[(g.idade-1) as usize];
            // API 5B escolhe a primeira entidade elegível, inclusive aliados.
            // A mesma partícula continua em voo depois do contato.
            for k in ordem {
                let c=corpos[k];
                let bit=1<<k;
                if alvos & !self.cobertura & !(self.atingidos & !self.defesas) & bit==0 {continue;}
                if self.defesas & bit==0 && (c.invulneravel>0 || c.reacao>0) {continue;}
                if !g.toca(c,raio) {continue;}
                self.ordem_gelo[self.cobertura.count_ones() as usize]=k;
                self.cobertura|=bit;
                self.impacto[k]=Some((g.pos[0] as f32,g.pos[2] as f32));
                break;
            }
        }
        let fim=(self.interrompido || self.idade>=p.janela[1]) && self.gelo.is_empty();
        (self.cobertura & !self.atingidos,fim)
    }
}
struct Chama {
    p: P,
    y: f32,
    altura_inicial: f32,
    rumo: f32,
    passo: Option<P>,
    idade: i32,
}
fn dentro_da_altura(y: f32, altura: i32, margem: i32) -> bool {
    y >= -(altura + margem) as f32
}
fn segmento(a: P, b: P, c: P, r: f32) -> bool {
    // Recorte do segmento nos dois intervalos fechados do quadrado.
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    for (x, y, m) in [(a.0, b.0, c.0), (a.1, b.1, c.1)] {
        let d = y - x;
        if d.abs() < 0.0001 {
            if (m - x).abs() > r {
                return false;
            }
        } else {
            let lo = (m - r - x) / d;
            let hi = (m + r - x) / d;
            t0 = t0.max(lo.min(hi));
            t1 = t1.min(lo.max(hi));
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}
fn contato(q: &Chama, c: Corpo, volume: [i32; 3]) -> bool {
    let r = c.raio >> 1;
    let h = c.altura >> 1;
    (q.p.0 - c.p.0).abs() <= (r + volume[0]) as f32
        && (q.y + h as f32).abs() <= (h + volume[1]) as f32
        && (q.p.1 - c.p.1).abs() <= (r + volume[2]) as f32
}
fn ancora(c: Corpo, g: usize, idade: i32, u: P) -> (P, f32) {
    if matches!(g, 38 | 48) {
        // Esses clipes ancoram o segmento na raiz. O deslocamento já
        // foi aplicado aos pés, com as colisões próprias desta partida.
        let &[_, _, x, y, z] = perfil(g).origens.iter().find(|o| o[0] == c.especie as i32).unwrap();
        return (mais(mais(c.p, u, -z as f32), (u.1, -u.0), x as f32), y as f32);
    }
    // Em Megaton a raiz já foi aplicada aos pés. A tabela local ainda
    // conserva o movimento relativo das juntas, inclusive a de Andromon.
    // Fallback apenas para modelos que não têm ponto de emissão no disco.
    let (x, y, z) = deslocamento(c.especie, g, idade)
        .unwrap_or_else(|| (0., -0.55 * c.altura as f32, -(c.raio as f32)));
    (mais(mais(c.p, u, -z), (u.1, -u.0), x), y)
}
pub(super) fn aleatorio_efeito(s: &mut u32, n: i32) -> i32 {
    *s = s.wrapping_mul(1103515245).wrapping_add(12345);
    ((*s >> 16) as i32 & 32767) % n
}
impl Chama {
    // Juntas do MMD em Q12, compostas já no rumo do disparo.
    // Descartar a fração só no final deslocava a boca em até vários pontos.
    fn agumon(origem: P, angulo: i32) -> Self {
        const BOCA: &[u8; 4096 * 6] = include_bytes!("../recursos/dados/boca-agumon.bin");
        let pos = 6 * (angulo & 4095) as usize;
        let [x, y, z] = std::array::from_fn(|j| {
            let k = pos + 2 * j;
            i16::from_le_bytes([BOCA[k], BOCA[k + 1]]) as f32
        });
        let [dx, dz] = reacao::girar(0, -280, angulo);
        let passo = ((dx >> 15) as f32, (dz >> 15) as f32);
        Self {
            p: (origem.0.floor() + x, origem.1.floor() + z),
            y,
            altura_inicial: y,
            rumo: passo.1.atan2(passo.0),
            passo: Some(passo),
            idade: 1,
        }
    }
    // Ice Statue avança e perde a altura na emissão. Megalo Spark
    // conserva a altura da junta e só testa a caixa no ciclo seguinte.
    fn projetil(c: Corpo, vetor: P, idade: i32, g: usize) -> Self {
        let angulo = reacao::angulo(vetor.0, vetor.1);
        // A água usa a junta do ciclo 20 e dá o primeiro passo antes
        // da primeira comparação, sem perder a altura como o gelo.
        let (ox,altura,oz,velocidade) = if matches!(g,11 | 20) {
            let origem = if g==20 {origem_agua::origem} else {origem_megalo::origem};
            let (x,y,z) = origem(c.especie as usize,angulo).unwrap();
            (x,y as f32,z,-480)
        } else {
            let (x,_,z) = deslocamento(c.especie,g,idade).unwrap();
            let [ox,oz] = reacao::girar(x as i32, z as i32, angulo);
            (ox >> 12,0.,oz >> 12,-2000)
        };
        let [dx,dz] = reacao::girar(0,velocidade,angulo);
        let passo = ((dx >> 15) as f32,(dz >> 15) as f32);
        let base = (c.p.0.floor() + ox as f32,c.p.1.floor() + oz as f32);
        Self {
            p: if g==11 {base} else {mais(base,passo,1.)}, y: altura, altura_inicial: altura,
            rumo: passo.1.atan2(passo.0), passo: Some(passo), idade: 1,
        }
    }
    fn andar(&mut self, sorte: &mut u32, inferno: bool) {
        if let Some(passo) = self.passo {
            self.p = mais(self.p, passo, 1.);
            self.idade += 1;
            return;
        }
        const Y: [i32; 11] = [110, 90, 72, 56, 42, 30, 20, 12, 6, 2, 0];
        let mut x = 0.;
        if inferno {
            if self.idade <= 11 {
                x = (aleatorio_efeito(sorte, 176) - 88) as f32;
                self.y = (self.altura_inicial + 100.) * Y[self.idade as usize - 1] as f32 / 110.
                    - 100.
                    + (aleatorio_efeito(sorte, 30) - 15) as f32;
            } else {
                let rad = std::f32::consts::TAU / 4096.;
                if self.idade == 12 {
                    self.rumo += (aleatorio_efeito(sorte, 1934) - 967) as f32 * rad
                }
                self.rumo += (aleatorio_efeito(sorte, 60) - 30) as f32 * rad;
            }
        }
        let (sn, cs) = self.rumo.sin_cos();
        self.p.0 += ((cs * 280. - sn * x) / 8.).floor();
        self.p.1 += ((sn * 280. + cs * x) / 8.).floor();
        self.idade += 1;
    }
}
impl Duelo {
    pub(super) fn fisico(&self) -> bool {
        self.pista.disparo.is_some_and(|d| d.tecnica == self.atual)
            && (matches!(self.atual, 3 | 37)
                || paralelizavel(self.atual, self.pista.corpos[self.atacante()].especie))
    }
    // Avançar a raiz antes do contato, inclusive durante a recuperação.
    // Um obstáculo descarta o passo inteiro e não atrasa o clipe.
    fn avancar_raiz_tecnica(&mut self) {
        let f = &self.pista.efeito;
        if !matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 46 | 48) || f.interrompido { return; }
        type Passos = std::collections::HashMap<u32, Vec<[i32; 2]>>;
        static CHUTE: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static FERRAO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static MEGATON: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static ESTATUA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static MEGALO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static AGUA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static MAGMA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static PERFUME: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static TOSS: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static NUVEM: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static GIGA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static INVERNO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static VENTO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static GIRO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static AGULHA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static MERGULHO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static FEIXE: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static FURACAO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static LASER: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static ESTATICA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static VENENO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static TEMPESTADE: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static TREMAR: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static LAGRIMA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static ARREMESSO: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static AURORA: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static MELTDOWN: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        static GUINDASTE: std::sync::OnceLock<Passos> = std::sync::OnceLock::new();
        let tabela = if self.atual==24 {
            GUINDASTE.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-guindaste.json"
            )).unwrap())
        } else if self.atual==7 {
            MELTDOWN.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-meltdown.json"
            )).unwrap())
        } else if self.atual==22 {
            AURORA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-aurora.json"
            )).unwrap())
        } else if self.atual==50 {
            ARREMESSO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-arremesso.json"
            )).unwrap())
        } else if self.atual==23 {
            LAGRIMA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-lagrima.json"
            )).unwrap())
        } else if self.atual==40 {
            TREMAR.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-tremar.json"
            )).unwrap())
        } else if self.atual==14 {
            TEMPESTADE.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-tempestade.json"
            )).unwrap())
        } else if self.atual==32 {
            VENENO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-veneno.json"
            )).unwrap())
        } else if self.atual==12 {
            ESTATICA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-estatica.json"
            )).unwrap())
        } else if self.atual==5 {
            LASER.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-laser.json"
            )).unwrap())
        } else if self.atual==15 {
            FURACAO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-furacao.json"
            )).unwrap())
        } else if self.atual==1 {
            FEIXE.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-feixe.json"
            )).unwrap())
        } else if self.atual==47 {
            MERGULHO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-mergulho.json"
            )).unwrap())
        } else if self.atual==19 {
            AGULHA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-agulha.json"
            )).unwrap())
        } else if self.atual==9 {
            GIRO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-giro.json"
            )).unwrap())
        } else if self.atual==13 {
            VENTO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-vento.json"
            )).unwrap())
        } else if self.atual==18 {
            INVERNO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-inverno.json"
            )).unwrap())
        } else if self.atual==16 {
            GIGA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-giga.json"
            )).unwrap())
        } else if self.atual == 10 {
            NUVEM.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-nuvem.json"
            )).unwrap())
        } else if self.atual == 54 {
            TOSS.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-toss.json"
            )).unwrap())
        } else if self.atual == 36 {
            PERFUME.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-perfume.json"
            )).unwrap())
        } else if self.atual == 4 {
            MAGMA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-magma.json"
            )).unwrap())
        } else if self.atual == 20 {
            AGUA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-agua.json"
            )).unwrap())
        } else if self.atual == 11 {
            MEGALO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-megalo.json"
            )).unwrap())
        } else if self.atual == 17 {
            ESTATUA.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-estatua.json"
            )).unwrap())
        } else if self.atual == 46 {
            MEGATON.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-megaton.json"
            )).unwrap())
        } else if self.atual == 38 {
            FERRAO.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-ferrao.json"
            )).unwrap())
        } else {
            CHUTE.get_or_init(|| serde_json::from_str(include_str!(
                "../recursos/dados/passos-chute-48.json"
            )).unwrap())
        };
        let i = self.atacante();
        let c = self.pista.corpos[i];
        let Some(&[x,z]) = tabela[&c.especie].get(f.idade as usize) else { return; };
        if x == 0 && z == 0 { return; }
        let d = self.pista.disparo.unwrap();
        let u = unitario(delta(d.origem, d.destino));
        let mut resto = f.resto_gelo;
        let p = if matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54) {
            // A rotação da passada acompanha a aproximação ao ponto de
            // mira. Somar o resto Q12 antes de descartar a parte fracionária.
            // Charm Perfume mantém o rumo inicial mesmo quando o
            // movimento lateral de Seadramon afasta a raiz da linha de mira.
            let destino=if (matches!(self.atual,10|50) && f.idade<21) || matches!(self.atual,9|16) || (self.atual==13 && f.idade<14) || (self.atual==19 && f.idade<12) {self.pista.corpos[d.alvo].p} else {d.destino};
            let v = delta(if matches!(self.atual,5|14|15|18|7|22|23|24|32|36|40|47|54) {d.origem} else {c.p},destino);
            let rumo=if self.atual==12 {
                self.pista.estaticas[i].as_ref().unwrap().rumo
            } else if self.atual==1 {
                self.pista.feixes[i].as_ref().unwrap().rumo
            } else {reacao::angulo(v.0,v.1)};
            let passo = reacao::girar(x,z,rumo);
            let [dx,dz] = std::array::from_fn(|k|{
                let soma = passo[k] + resto[k];
                resto[k] = soma & 4095;
                (soma >> 12) as f32
            });
            (c.p.0+dx,c.p.1+dz)
        } else {
            mais(mais(c.p, u, -z as f32), (u.1, -u.0), x as f32)
        };
        if self.pista.limitar(p) != p || !self.pista.passo_valido(i, p) { return; }
        for k in 0..self.pista.total {
            if k == i || !self.vivo(k) { continue; }
            // No 26º ciclo do ferrão de Ninjamon, 220 unidades barram
            // o avanço e 221 o liberam. Permitir o recuo de quem já
            // começa mais perto que a soma dos dois raios.
            let bloqueia = |alvo: P| {
                // A investida testa o quadrado inclusivo da soma dos raios.
                // O retorno antes da gravação também descarta a nova fração.
                if self.atual==12 {
                    // 33base+ começa 21 unidades dentro da soma. Os primeiros
                    // passos afastam Unimon, mas a volta à borda é barrada.
                    let soma=self.pista.soma(i,k);
                    return mergulho::bloqueado(p,alvo,soma)
                        && !(mergulho::bloqueado(c.p,alvo,soma)
                            && norma(delta(p,alvo))>norma(delta(c.p,alvo)));
                }
                if self.atual==47 {return mergulho::bloqueado(p,alvo,self.pista.soma(i,k));}
                let antes = norma(delta(c.p, alvo));
                let depois = norma(delta(p, alvo));
                let raios = self.pista.soma(i,k) as f32;
                depois < antes && (depois < raios || (matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 46) && depois == raios))
            };
            let outro = self.pista.corpos[k];
            if bloqueia(outro.p) { return; }
            // O recuo de Agumon só abre espaço após a passada de Coelamon.
            if matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 46) && i < k && outro.anterior.is_some_and(bloqueia) { return; }
        }
        self.pista.efeito.resto_gelo = resto;
        self.pista.corpos[i].p = p;
    }
    // Um projétil pode tocar um alvo diferente da mira. O disparo não persegue
    // quem se moveu, e o PM foi cobrado antes de qualquer possível contato.
    fn passo_do_efeito(&mut self) -> (u8, bool) {
        self.avancar_raiz_tecnica();
        let d = self.pista.disparo.unwrap();
        let i = self.atacante();
        let corpos = self.pista.corpos;
        let autor = corpos[i];
        let alvos = (0..self.lados.len())
            // A API 11 de Charm Perfume exclui apenas o autor. Em
            // TROP03 um RedVegiemon pode atingir o outro RedVegiemon.
            .filter(|&k| k!=i && (matches!(d.tecnica,1|5|9|12|13|14|15|16|18|19|7|22|23|24|32|36|40|47|50|54) || (k==0)!=(i==0)) && self.vivo(k))
            .fold(0u8, |m, k| m | (1 << k));
        let f = &mut self.pista.efeito;
        let perfil = perfil(d.tecnica);
        f.idade += 1;
        let u = unitario(delta(d.origem, d.destino));
        let mut atingiu = 0;
        let emitir = (perfil.janela[0]..=perfil.janela[1]).contains(&f.idade);
        if d.tecnica==10 {
            let idade=f.idade-perfil.disparo+1;
            if idade<=0 {return (0,false);}
            let Some(e)=self.pista.eletricas[i].as_mut() else {return (0,true);};
            if e.cancelado.is_some() || e.fim.is_some() {return (0,true);}
            let k=d.alvo;
            if idade<perfil.contato[0] {
                f.nuvem_em_voo=true;
                // API 0E lê a matriz de raiz pronta, antes da atualização
                // dos pés. A última leitura ocorre no ciclo 39.
                e.mover(idade,corpos[k].anterior.unwrap_or(corpos[k].p));
                return (0,false);
            }
            f.nuvem_em_voo=false;
            if !e.atingir(self.quadro,corpos[k],alvos & (1<<k)!=0) {return (0,true);}
            let [x,_,z]=e.voo.pos;
            f.impacto[k]=Some((x as f32,z as f32));
            return (1<<k,true);
        }
        if d.tecnica==54 {
            let rajada=&mut self.pista.arremessos[i];
            if f.idade==1 { *rajada=toss::Rajada::default(); }
            let mut ids=[0,1,2,3];
            ids.sort_unstable_by_key(|&k|(alvos&(1<<k)==0,corpos[k].indice_mapa,k));
            let ordem=&ids[..alvos.count_ones() as usize];
            if !f.interrompido && f.idade<=perfil.disparo {
                let (dx,dz)=delta(d.origem,d.destino);
                let o=toss::Rajada::origem(autor.especie,autor.p,f.idade,reacao::angulo(dx,dz));
                rajada.preparar(f.idade,o,&mut f.sorte);
                if !emitir {return (0,false);}
                rajada.lancar(o,ordem,&corpos,&mut f.sorte);
            }
            let (mask,fim)=rajada.avancar(self.quadro,ordem,&corpos,perfil);
            f.toss_em_voo=!fim;
            for b in &rajada.bolas {
                if let Some(k)=b.vitima {
                    if b.fim==Some(self.quadro) {
                        f.impacto[k]=Some((b.pos[0] as f32,b.pos[2] as f32));
                    }
                }
            }
            return (mask,fim);
        }
        if d.tecnica==12 {
            let Some(r)=self.pista.estaticas[i].as_mut() else {return (0,true);};
            return r.passo(self.quadro,f,&corpos,i,d.alvo,alvos);
        }
        if d.tecnica==15 {
            let Some(r)=self.pista.furacoes[i].as_mut() else {return (0,true);};
            return r.passo(self.quadro,f,&corpos,i,alvos);
        }
        if d.tecnica==47 {
            let Some(r)=self.pista.mergulhos[i].as_mut() else {return (0,true);};
            return r.passo(self.quadro,f,&corpos,i,alvos);
        }
        if d.tecnica==1 {
            let Some(r)=self.pista.feixes[i].as_mut() else {return (0,true);};
            return r.passo(self.quadro,f,&corpos,i,d.alvo,alvos);
        }
        if d.tecnica==19 {
            let Some(r)=self.pista.agulhas[i].as_mut() else {return (0,true);};
            return r.passo(self.quadro,f,&corpos,i,d.alvo,alvos);
        }
        if d.tecnica==9 {
            let Some(r)=self.pista.giros[i].as_mut() else {return (0,true);};
            return r.passo(self.quadro,f,&corpos,i,d.alvo,alvos);
        }
        if d.tecnica==13 {
            let Some(v)=self.pista.ventos[i].as_mut() else {return (0,true);};
            return v.passo(self.quadro,f,&corpos,i,d.alvo,alvos);
        }
        if d.tecnica==24 {
            let (dx,dz)=delta(d.origem,d.destino);
            let result=f.avancar_guindaste(&corpos,i,d.alvo,alvos,reacao::angulo(dx,dz));
            if result.0!=0 {
                let (_,pos)=f.guindaste.as_ref().unwrap().impacto.unwrap();
                self.pista.fagulhas[i]=Some(guindaste::Faiscas::nova(self.quadro,pos,&mut f.sorte));
            }
            return result;
        }
        if d.tecnica==7 {
            let bits=f.avancar_meltdown(&corpos,i,alvos);
            if f.idade==7 {
                if let Some(p)=f.centro_meltdown {self.pista.brasas[i]=Some((self.quadro,p));}
            }
            return (bits,f.idade>=47 || (f.interrompido && f.centro_meltdown.is_none()));
        }
        if d.tecnica==22 {
            let (dx,dz)=delta(d.origem,d.destino);
            let bits=f.avancar_aurora(&corpos,i,alvos,reacao::angulo(dx,dz));
            return (bits,f.aurora.fim.is_some());
        }
        if d.tecnica==50 {
            let (dx,dz)=delta(autor.p,corpos[d.alvo].p);
            let bits=f.avancar_arremesso(&corpos,i,alvos,reacao::angulo(dx,dz),&mut self.pista.rastros_arremesso[i]);
            for k in 0..4 {
                if bits & (1<<k)!=0 {self.pista.contatos_arremesso[k]=Some(self.quadro);}
            }
            return (bits,f.arremesso.fim.is_some());
        }
        if d.tecnica==23 {
            let bits = f.avancar_lagrima(&corpos,i,d.alvo,alvos);
            for k in 0..4 {
                if bits & (1<<k) != 0 {self.pista.contatos_lagrima[k] = Some(self.quadro);}
            }
            let fim=f.lagrima.fim.is_some();
            if fim && !f.gotas.respingos.is_empty() {
                self.pista.residuos_lagrima[i].push(std::mem::take(&mut f.gotas));
            }
            return (bits,fim);
        }
        if d.tecnica==40 {
            let (dx,dz) = delta(d.origem,d.destino);
            let bits = f.avancar_tremar(&corpos,i,alvos,reacao::angulo(dx,dz));
            for k in 0..4 {
                if bits & (1<<k) != 0 {
                    self.pista.contatos_tremar[k] = Some(self.quadro);
                }
            }
            return (bits,f.tremar.fim.is_some());
        }
        if matches!(d.tecnica,5|14|32) {
            let q=f.idade;
            // 07diag+ conserva a direção inicial, inclusive quando o alvo
            // se desloca durante a preparação. A junta só sai em q21.
            let (dx,dz)=delta(d.origem,d.destino);
            let rumo_inicial=reacao::angulo(dx,dz);
            let origem=if d.tecnica==5 && q==21 && !f.interrompido {
                let (x,y,z)=origem_laser::origem(autor.especie as usize,rumo_inicial).unwrap();
                let [px,pz]=Pista::mundo_praca(autor.p);
                let pos=[px+x,y,pz+z];
                self.pista.flashes[i]=Some((self.quadro,pos));
                pos
            } else {[0;3]};
            let mut marcas=0;
            let mut elegiveis=[None;4];
            // A API 08 lê a junta do ciclo anterior e o rumo atual.
            let contato=match d.tecnica {5=>35,14=>48,_=>60};
            if q==contato-1 || q==contato {
                for (k,c) in corpos.iter().enumerate() {
                    if alvos & (1<<k)==0 {continue;}
                    if c.invulneravel>0 || c.reacao>0 {marcas|=1<<k;}
                    let olhar=if k==0 {autor.p} else {corpos[0].p};
                    let osso=*f.ossos_area[k].get_or_insert_with(||c.postura.osso(c.especie,c.p,olhar));
                    let (dx,dz)=delta(c.p,olhar);
                    elegiveis[k]=Some((osso,reacao::angulo(dx,dz)));
                }
            }
            let (mask,fim,impactos)=if d.tecnica==14 {
                let m=f.tempestade.passo(q,f.interrompido,marcas,elegiveis);
                let fim=f.tempestade.fim.is_some();
                let (tx,tz)=delta(autor.p,corpos[d.alvo].p);
                let rumo=if f.recuperou || f.interrompido {reacao::angulo(tx,tz)} else {rumo_inicial};
                tempestade_cena::Cena::atualizar(
                    &mut self.pista.temporais[i],q,f.interrompido,fim,
                    f.recuperou,autor,rumo,f.sorte,
                );
                if m!=0 {self.pista.contato_tempestade[i]=Some(self.quadro);}
                (m,fim,f.tempestade.impactos)
            } else if d.tecnica==32 {
                let m=f.veneno.passo(q,f.interrompido,marcas,elegiveis);
                if f.veneno.emissao {
                    let (x,y,z)=origem_veneno::origem(autor.especie as usize,q,rumo_inicial).unwrap();
                    let [px,pz]=Pista::mundo_praca(autor.p);
                    self.pista.po[i].extend(po_veneno::PoVeneno::emitir([px+x,y,pz+z],&mut f.sorte));
                }
                if m!=0 {self.pista.contato_po[i]=Some(self.quadro);}
                (m,f.veneno.fim.is_some(),f.veneno.impactos)
            } else {
                let m=f.laser.passo(q,f.interrompido,origem,rumo_inicial,marcas,elegiveis);
                (m,f.laser.fim.is_some(),f.laser.impactos)
            };
            f.contatos_area=mask;
            if mask!=0 {
                let [ax,az]=Pista::mundo_praca((0.,0.));
                for k in 0..4 {
                    if mask&(1<<k)==0 {continue;}
                    let [x,_,z]=impactos[k];
                    f.impacto[k]=Some(((x-ax) as f32,(z-az) as f32));
                }
            }
            return (mask,fim);
        }
        if d.tecnica==18 {
            let mut marcados=0;
            for (k,c) in corpos.iter().enumerate() {
                if c.invulneravel!=0 || c.reacao>0 {marcados|=1<<k;}
            }
            let mask=f.nevasca.passo(f.idade,f.interrompido,alvos,marcados);
            if f.idade==10 && f.nevasca.liberada {
                self.pista.nevascas[i]=Some(self.quadro);
            }
            // API 08 usa a junta do alvo no último quadro montado e
            // seu rumo atual. A posição da neve não limita o alcance.
            if f.idade==55 || mask!=0 {
                for (k,c) in corpos.iter().enumerate() {
                    if alvos & (1<<k)==0 {continue;}
                    let olhar=if k==0 {autor.p} else {corpos[0].p};
                    let osso=f.nevasca.ossos[k].get_or_insert_with(||{
                        let [x,y,z]=c.postura.osso(c.especie,c.p,olhar);
                        let [ax,az]=Pista::mundo_praca((0.,0.));
                        [x-ax,y,z-az]
                    });
                    if mask & (1<<k)!=0 {
                        let (dx,dz)=delta(c.p,olhar);
                        let [x,_,z]=Nevasca::ponto(*osso,reacao::angulo(dx,dz));
                        f.impacto[k]=Some((x as f32,z as f32));
                    }
                }
            }
            return (mask,f.idade>=56 || (f.interrompido && !f.nevasca.liberada));
        }
        if d.tecnica == 36 {
            let v=&mut self.pista.perfumes[i];
            if emitir && !f.interrompido {
                if f.idade==perfil.janela[0] { *v=Perfume::default(); }
                let [x,y,z]=v.emitir(self.quadro,f.idade,autor,delta(d.origem,d.destino),&mut f.sorte);
                if f.idade==perfil.disparo {
                    v.onda=Some((self.quadro,[x,y-350,z]));
                    f.perfume_liberado=true;
                }
            }
            let idade=f.idade-perfil.disparo+1;
            if idade<perfil.contato[0] {return (0,false);}
            if !f.perfume_liberado {return (0,true);}
            f.perfume_liberado=false;
            // Uma única passagem no ciclo 36. A marca de um alvo não
            // impede o próximo. O raio do desenho não é uma caixa.
            for (k,&c) in corpos.iter().enumerate() {
                if alvos & (1<<k)==0 || c.invulneravel!=0 {continue;}
                let olhar=if k==0 {autor.p} else {corpos[0].p};
                let pos=Perfume::alvo(c,olhar);
                f.impacto[k]=Some((pos[0] as f32,pos[2] as f32));
                v.contatos[k]=Some((self.quadro,pos));
                atingiu|=1<<k;
            }
            return (atingiu,true);
        }
        if d.tecnica == 4 {
            let idade=f.idade-perfil.janela[0]+1;
            if idade==0 && !f.interrompido {
                f.bomba=Some(Bomba::preparar(autor,d.destino));
            }
            if idade<=0 {return (0,false);}
            let Some(b)=f.bomba.as_mut() else {return (0,true);};
            let k=d.alvo;
            if idade<perfil.contato[0] {
                b.avancar(idade,corpos[k].p);
                return (0,false);
            }
            // API 09. A animação explode na última posição, mas a fila
            // pertence ao alvo inicial, mesmo se outro passar por baixo.
            let [x,_,z]=b.pos;
            f.bomba=None;
            self.pista.explosoes[i]=Some((self.quadro,(x as f32,z as f32)));
            if alvos & (1<<k)==0 || corpos[k].invulneravel!=0 {return (0,true);}
            f.impacto[k]=Some((x as f32,z as f32));
            return (1<<k,true);
        }
        if d.tecnica==16 {
            if emitir && !f.interrompido {
                let (x,z)=delta(autor.p,corpos[d.alvo].p);
                f.emitir_gelo(autor.especie,autor.p,reacao::angulo(x,z));
            }
            return f.passo_gelo(perfil,&corpos,alvos);
        }
        if d.tecnica == 49 {
            if emitir && !f.interrompido && (f.idade-perfil.janela[0])%perfil.intervalo==0 {
                let v = delta(autor.p,d.destino);
                let rumo = reacao::angulo(v.0,v.1);
                let velocidade = [aleatorio_efeito(&mut f.sorte,60)-30,
                    aleatorio_efeito(&mut f.sorte,40)+60,aleatorio_efeito(&mut f.sorte,40)-160];
                f.nuvens.push(Nuvem::nova(autor,rumo,f.idade,velocidade));
            }
            return f.passo_odor(perfil,&corpos,alvos);
        }
        let por_alvo = matches!(d.tecnica, 38 | 44 | 46 | 48);
        if por_alvo || matches!(d.tecnica, 37 | 43) {
            if emitir {
                let (fim, y) = ancora(autor, d.tecnica, f.idade, u);
                for (k, &corpo) in corpos.iter().enumerate() {
                    if alvos & (1 << k) != 0
                        && corpo.invulneravel == 0
                        && (!por_alvo || f.atingidos & (1 << k) == 0)
                        && dentro_da_altura(y, corpo.altura, perfil.volume[1])
                        && segmento(autor.p, fim, corpo.p, corpo.raio as f32)
                    {
                        // O segmento registra um ponto na superfície do alvo,
                        // medido na direção dos pés do atacante (BTL 1BC6C).
                        let dir = unitario(delta(corpo.p, autor.p));
                        let r = corpo.raio as f32;
                        f.impacto[k] = Some(mais(
                            corpo.p,
                            ((dir.0 * r).floor(), (dir.1 * r).floor()),
                            1.,
                        ));
                        atingiu |= 1 << k;
                        // BTL_REL +141B0 sai na primeira colisão da chamada 59.
                        // O golpe pode encontrar outro rival no ciclo seguinte.
                        if por_alvo { break; }
                    }
                }
            }
            let completos = if por_alvo {
                (atingiu | f.atingidos) & alvos == alvos
            } else {
                atingiu != 0
            };
            return (atingiu, completos || f.idade >= perfil.janela[1]);
        }
        let area = d.tecnica == 3;
        let projetil = matches!(d.tecnica, 11 | 17 | 20);
        if emitir && projetil {
            let tiro=Chama::projetil(autor,delta(autor.p,d.destino),f.idade,d.tecnica);
            if d.tecnica==20 {f.passo_agua=tiro.passo.unwrap();}
            f.particulas.push(tiro);
        } else if emitir && self.pista.camera_praca.is_some() && autor.especie == 3 && d.tecnica == 2 {
            // O pescoço ainda acompanha o alvo antes de expelir a chama.
            // Depois da emissão, o vetor da partícula permanece constante.
            let alvo = corpos[1 - i].anterior.unwrap_or(d.destino);
            let v = delta(autor.p, (alvo.0.floor(), alvo.1.floor()));
            self.pista.disparo.as_mut().unwrap().destino = alvo;
            f.particulas
                .push(Chama::agumon(autor.p, reacao::angulo(v.0, v.1)));
        } else if emitir {
            let (mut base, y) = ancora(autor, d.tecnica, f.idade, u);
            if self.pista.camera_praca.is_some() {
                // A transformação da âncora é armazenada em um VECTOR
                // inteiro antes da primeira consulta de colisão.
                base = (base.0.floor(), base.1.floor());
            }
            for _ in 0..if area { 2 } else { 1 } {
                f.particulas.push(Chama {
                    p: base,
                    y,
                    altura_inicial: y,
                    rumo: u.1.atan2(u.0),
                    passo: None,
                    idade: 1,
                });
            }
        }
        // O leque continua além do primeiro alvo. Uma vez que um ator foi
        // atingido, não consome as próximas chamas do mesmo disparo.
        f.particulas.retain_mut(|chama| {
            if chama.idade > perfil.contato[1] {
                if d.tecnica==20 {f.centro_chama=None;}
                return false;
            }
            if chama.passo.is_some() {
                f.centro_chama = Some((chama.p, chama.y));
            }
            if d.tecnica == 11 && emitir { return true; }
            if area && chama.idade >= 11 {
                f.onda = f.onda.max(norma(delta(chama.p, d.destino)));
            }
            for (k, &corpo) in corpos.iter().enumerate() {
                if alvos & (1 << k) != 0
                    && corpo.invulneravel == 0
                    && (atingiu | f.atingidos) & (1 << k) == 0
                    && contato(chama, corpo, perfil.volume)
                {
                    // Último centro da partícula antes de removê-la.
                    f.impacto[k] = Some(chama.p);
                    atingiu |= 1 << k;
                    return false;
                }
            }
            // No Water Blit ainda se vê o 29º avanço. A rotina do
            // disco apaga o efeito na idade 30 sem testar outra caixa.
            if projetil && d.tecnica!=20 && chama.idade == perfil.contato[1] {
                // Não deixar um passo extra ativo durante a recuperação.
                f.centro_chama = None;
                return false;
            }
            chama.andar(&mut f.sorte, area);
            true
        });
        let feito = (atingiu | f.atingidos) & alvos == alvos
            || (f.idade >= perfil.janela[1] && f.particulas.is_empty());
        (atingiu & !f.atingidos, feito)
    }
    pub(super) fn animar_efeito(&mut self, j: &mut Jogo, s: &mut super::Som) -> bool {
        if !self.fisico() || self.pista.efeito.encerrado {
            return false;
        }
        if self.quadro % 3 == 0 {
            return true;
        }
        let por_alvo = matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 44 | 46 | 48 | 49);
        if matches!(self.atual,16|49) {
            let f = &self.pista.efeito;
            for (k,c) in self.pista.corpos.iter_mut().enumerate() {
                if f.cobertura & f.defesas & (1 << k) != 0 {c.bloqueio=12;}
            }
        }
        // O bloco 265 pode atingir adversários diferentes no mesmo
        // ciclo. Aplicar as reações antes de mover as outras bolas.
        // O 303 escolhe um alvo a cada ciclo e uma defesa libera a marca.
        // O 271 procura todos os alvos livres na ordem de entidades.
        // No EFE 296 a ordem é a das pedras. A colisão do ciclo anterior
        // precisa ser resolvida antes de avaliar a próxima defesa.
        if matches!(self.atual,9|12|15|40|47) {
            let mask=std::mem::take(&mut self.pista.efeito.contato_pendente);
            let i=self.atacante();
            let fila=if self.atual==15 {
                let mut ids=[0,1,2,3];
                ids.sort_unstable_by_key(|&k|(mask&(1<<k)==0,self.pista.corpos[k].indice_mapa,k));
                std::array::from_fn(|i|(mask&(1<<ids[i])!=0).then_some(ids[i]))
            } else if matches!(self.atual,12|47) {
                [(mask!=0).then(||mask.trailing_zeros() as usize),None,None]
            } else if self.atual==40 {
                std::mem::take(&mut self.pista.efeito.fila_tremar)
            } else {std::mem::take(&mut self.pista.efeito.fila_giro)};
            for k in fila.into_iter().flatten() {
                if mask & (1<<k)==0 || self.sem_alvo || !self.vivo(k) {continue;}
                let anterior=self.acertou;
                self.impacto(j,s,i,k);
                if self.acertou {
                    self.pista.corpos[k].invulneravel=j.regras.golpes[self.atual].invulnerabilidade;
                    if self.carga_no_campo(j) {self.reacao_de_campo(k,i,self.atual,true);}
                } else {
                    self.reacao_de_campo(k,i,self.atual,false);
                    self.pista.corpos[k].invulneravel=0;
                    self.pista.efeito.defesas|=1<<k;
                }
                if k!=if i==0 {self.ativo} else {0} {self.acertou=anterior;}
            }
        }
        // O bloco do efeito 310 pode gerar duas defesas seguidas.
        // Resolver a fila anterior na ordem das bolas antes de mover as
        // restantes. Uma marca de dano protege a vítima, uma guarda não.
        if self.atual==54 {
            let mask=std::mem::take(&mut self.pista.efeito.contato_pendente);
            if mask!=0 && !self.sem_alvo {
                let i=self.atacante();
                let rajada=&self.pista.arremessos[i];
                let mut alvos=[None;5];
                for (destino,b) in alvos.iter_mut().zip(&rajada.bolas) {
                    if b.fim==Some(rajada.ultimo_quadro) {*destino=b.vitima;}
                }
                for k in alvos.into_iter().flatten() {
                    if mask & (1<<k)==0 || !self.vivo(k) {continue;}
                    let anterior=self.acertou;
                    self.impacto(j,s,i,k);
                    if self.acertou {
                        self.pista.corpos[k].invulneravel=j.regras.golpes[54].invulnerabilidade;
                        if self.carga_no_campo(j){self.reacao_de_campo(k,i,54,true);}
                    } else {
                        self.reacao_de_campo(k,i,54,false);
                        self.pista.corpos[k].invulneravel=0;
                    }
                    if k!=if i==0 {self.ativo} else {0} {self.acertou=anterior;}
                }
            }
        }
        // Para o gelo, uma guarda no ciclo anterior permite que a
        // mesma partícula registre cobertura novamente neste ciclo.
        if self.atual==16 {
            let mask=std::mem::take(&mut self.pista.efeito.contato_pendente);
            let i=self.atacante();
            let n=self.pista.efeito.cobertura.count_ones() as usize;
            for k in self.pista.efeito.ordem_gelo.into_iter().take(n) {
                if mask & (1<<k)==0 || self.sem_alvo || !self.vivo(k) {continue;}
                let anterior=self.acertou;
                self.impacto(j,s,i,k);
                if self.acertou {
                    self.pista.corpos[k].invulneravel=j.regras.golpes[16].invulnerabilidade;
                    if self.carga_no_campo(j) {self.reacao_de_campo(k,i,16,true);}
                } else {
                    self.reacao_de_campo(k,i,16,false);
                    self.pista.efeito.defesas|=1<<k;
                }
                if k!=if i==0 {self.ativo} else {0} {self.acertou=anterior;}
            }
        }
        let (contatos, fim) = self.passo_do_efeito();
        let i = self.atacante();
        // Fora do duelo simultâneo a fila também só entrega o dano
        // no ciclo seguinte. Ao errar, preservar o restante do clipe.
        let (mask, terminou) = if por_alvo {
            self.sons_clipe_tecnica(j, s);
            let f = &mut self.pista.efeito;
            if contatos != 0 && !self.sem_alvo {
                f.atingidos |= contatos;
                f.primeiro.get_or_insert(f.idade - 1);
            }
            let fim_clipe = if matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 46 | 49) {
                fim_clipe(self.atual, self.pista.corpos[i].especie)
            } else {
                amostras_chute(self.pista.corpos[i].especie).unwrap() + 1
            };
            if matches!(self.atual,1|4|5|9|10|12|13|14|15|16|18|19|20|7|22|23|24|32|36|40|47|49|50|54) && f.idade >= fim_clipe {f.recuperou=true;}
            (std::mem::replace(&mut f.contato_pendente, contatos),
                f.idade >= fim_clipe && (!matches!(self.atual,1|4|5|9|10|11|12|13|14|15|16|18|19|20|7|22|23|24|32|36|40|47|49|50|54) || (fim && contatos == 0)))
        } else {
            (contatos, fim)
        };
        let alvo = if i == 0 { self.ativo } else { 0 };
        let n = self.pista.efeito.idade;
        let perfil = perfil(self.atual);
        if mask != 0 && !self.sem_alvo {
            let mut ordem=[0,1,2,3];
            if matches!(self.atual,5|14|18|7|22|23|24|32|50) {
                ordem.sort_unstable_by_key(|&k|(k>=self.lados.len(),self.pista.corpos[k].indice_mapa,k));
            }
            for &k in &ordem[..self.lados.len()] {
                if mask & (1 << k) == 0 {
                    continue;
                }
                let acerto = self.acertou;
                self.impacto(j, s, i, k);
                if self.acertou {
                    self.pista.corpos[k].invulneravel =
                        j.regras.golpes[self.atual].invulnerabilidade;
                }
                if matches!(self.atual,1|5|10|13|14|16|18|19|7|22|23|24|32|36|50) && self.acertou && self.carga_no_campo(j) {
                    self.reacao_de_campo(k,i,self.atual,true);
                }
                if matches!(self.atual,1|5|10|13|14|16|18|19|7|22|23|24|32|36|49|50) && !self.acertou {
                    self.reacao_de_campo(k,i,self.atual,false);
                    self.pista.efeito.defesas |= 1 << k;
                }
                if k != alvo {
                    self.acertou = acerto
                }
            }
            self.pista.efeito.primeiro.get_or_insert(n - 1); // Tempo desde a entrada no primeiro quadro do clipe.
            self.pista.efeito.atingidos |= mask;
        }
        let f = &mut self.pista.efeito;
        // O relógio visual do clipe não decide a colisão. Enquanto as chamas
        // estiverem em voo, a animação sustenta a fase de expansão.
        self.tempo = if por_alvo && f.primeiro == Some(n - 1) {
            0.39
        } else if let Some(impacto) = f.primeiro {
            let atraso = i32::from(por_alvo);
            (0.4 + 0.05 * (n - 1 - atraso - impacto) as f32).min(if por_alvo { 0.81 } else { 0.60 })
        } else if n <= perfil.janela[0] {
            (0.30 * n as f32 / perfil.janela[0] as f32).min(0.30)
        } else {
            (0.30 + 0.008 * (n - perfil.janela[0]) as f32).min(0.39)
        };
        if terminou {
            f.encerrado = true;
            if f.atingidos == 0 {
                self.acertou = false;
                self.msg = if self.sem_alvo {
                    "Confusão   •   O golpe passou longe do alvo."
                } else {
                    "O golpe passou fora do alcance."
                }
                .into();
            }
            self.tempo = if por_alvo { 0.81 } else { self.tempo.max(0.4) };
        }
        true
    }
}

#[path = "reacao.rs"]
mod reacao;

#[path = "simultaneo.rs"]
mod simultaneo;

#[cfg(test)]
#[path = "testes_movimento.rs"]
mod testes_movimento;
