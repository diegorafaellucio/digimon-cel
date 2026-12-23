//! Pesca nas duas margens do Lago Olho de Dragão. A simulação avança a
//! 30 Hz. Zonas, horários, iscas e resistência vêm da versão americana.
//! As distâncias são aproximadas na projeção da câmera fixa de cada MAP.
use crate::{
    atores::Atores,
    bolsa,
    icones::Paint,
    janela::*,
    jogo::{Jogo, Modo},
    paisagem::{Camera, Mundo},
    som::Som,
    tela::*,
};
use serde::Deserialize;
use std::sync::OnceLock;
type P = (f32, f32);
include!("ensaio_pesca.rs");
#[derive(Deserialize)]
struct Peixe {
    item: u8,
    min: i32,
    max: i32,
    pausa_min: i32,
    pausa_max: i32,
    atrai: i32,
}
#[derive(Deserialize)]
struct Isca {
    item: u8,
    chances: [u32; 6],
}
#[derive(Deserialize)]
struct Zona {
    peso: u32,
    pontos: Vec<P>,
}
#[derive(Deserialize)]
struct Lago {
    id: usize,
    margem: Vec<P>,
    zonas: Vec<Zona>,
    horas: Vec<u32>,
    rota: Vec<P>,
    coleta: f32,
}
#[derive(Deserialize)]
struct Vara {
    tensao: i32,
    velocidade: f32,
}
#[derive(Deserialize)]
struct Especial {
    chance: u32,
    intervalo: u32,
    velocidade: f32,
}
#[derive(Deserialize)]
struct Premio {
    item: u8,
    chance: u32,
}
#[derive(Deserialize)]
struct Anzol {
    apos: u32,
    intervalo: u32,
    acertos: u32,
    total: u32,
    premios: Vec<Premio>,
}
#[derive(Deserialize)]
struct Regras {
    populacao: usize,
    vida: [i32; 2],
    raio: f32,
    atracao: f32,
    intervalo: u32,
    seadramon: Especial,
    grande: i32,
    beliscar: [[i32; 2]; 2],
    fisgar: [i32; 2],
    puxao: [i32; 2],
    tensao: [[i32; 2]; 4],
    tamanho_tensao: [i32; 2],
    anzol_vazio: Anzol,
}
#[derive(Deserialize)]
struct Tabela {
    mapas: [Lago; 2],
    peixes: [Peixe; 7],
    iscas: Vec<Isca>,
    varas: [Vara; 2],
    regras: Regras,
}
fn dados() -> &'static Tabela {
    static T: OnceLock<Tabela> = OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/pesca.json"))
            .expect("Tabelas de pesca")
    })
}
fn misturar(a: P, b: P, v: f32) -> P {
    (a.0 + (b.0 - a.0) * v, a.1 + (b.1 - a.1) * v)
}
fn dist(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn sortear(seed: &mut u32, max: u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed % max
}
fn entre(seed: &mut u32, [a, b]: [i32; 2]) -> i32 {
    a + sortear(seed, (b - a + 1) as u32) as i32
}
fn real(seed: &mut u32) -> f32 {
    sortear(seed, 10000) as f32 / 10000.
}
fn ponto(seed: &mut u32, z: &Zona) -> P {
    // Triangulação em leque em torno do primeiro vértice.
    let p = &z.pontos;
    let area = |w: &[P]| {
        ((w[0].0 - p[0].0) * (w[1].1 - p[0].1) - (w[0].1 - p[0].1) * (w[1].0 - p[0].0)).abs()
    };
    let mut valor = real(seed) * p[1..].windows(2).map(area).sum::<f32>();
    for w in p[1..].windows(2) {
        valor -= area(w);
        if valor <= 0. {
            return misturar(p[0], misturar(w[0], w[1], real(seed)), real(seed).sqrt());
        }
    }
    p[0]
}
impl Lago {
    fn origem(&self) -> P {
        if self.id == 6 {
            (730., 142.)
        } else {
            (387., 237.)
        }
    }
    fn agua(&self, (x, y): P) -> bool {
        if self.id == 6 {
            if !(0.0..1069.).contains(&x) || !(102.0..256.).contains(&y) {
                return false;
            }
            if y < 134. {
                return true;
            }
            self.margem.windows(2).any(|w| {
                y >= w[0].1
                    && y <= w[1].1
                    && x <= misturar(w[0], w[1], (y - w[0].1) / (w[1].1 - w[0].1)).0
            })
        } else {
            y < 640.
                && self.margem.windows(2).any(|w| {
                    x >= w[0].0
                        && x <= w[1].0
                        && y >= misturar(w[0], w[1], (x - w[0].0) / (w[1].0 - w[0].0)).1
                })
        }
    }
    fn distancia(&self, a: P, b: P) -> f32 {
        let (sx, sy) = if self.id == 6 { (5.6, 18.) } else { (7.5, 10.) };
        ((a.0 - b.0) * sx).hypot((a.1 - b.1) * sy)
    }
    fn alvo(&self, angulo: f32, carga: i32, vara: usize) -> P {
        let (x, y) = self.origem();
        let r = 100. + (dados().varas[vara].velocidade - 100.) * ((carga + 5).min(20) as f32 / 20.);
        let mut destino = if self.id == 6 {
            (x - r * 1.25 * angulo.cos(), y + r * 0.28 * angulo.sin())
        } else {
            (x + r * angulo.sin(), y + r * angulo.cos())
        };
        for _ in 0..96 {
            if self.agua(destino) {
                break;
            }
            destino = misturar(destino, (x, y), 0.02)
        }
        if self.agua(destino) {
            destino
        } else if self.id == 6 {
            (660., 144.)
        } else {
            (387., 300.)
        }
    }
    // A ilhota de MAYO06 ocupa pixels acima da superfície. Deslocar a projeção
    // da água nessa faixa sem deslocar zonas de captura, distâncias ou margens.
    fn projetar(&self, (x, y): P) -> P {
        if self.id != 6 {
            return (x, y);
        }
        let faixa = (((x - 528.).abs() - 46.) / 32.).clamp(0., 1.);
        let fundo = ((175. - y) / 73.).clamp(0., 1.);
        (
            x,
            y + 40. * (1. - faixa * faixa * (3. - 2. * faixa)) * fundo,
        )
    }
}
#[derive(Clone, Copy)]
struct Sombra {
    tipo: usize,
    tamanho: i32,
    p: P,
    ate: P,
    vida: i32,
}
fn novo(seed: &mut u32, l: &Lago, quantos: &mut [u32; 6]) -> Sombra {
    // Repor primeiro a espécie mais distante da sua fração do cardume.
    let tipo = (0..6)
        .min_by(|&a, &b| (quantos[a] * l.zonas[b].peso).cmp(&(quantos[b] * l.zonas[a].peso)))
        .unwrap();
    quantos[tipo] += 1;
    let z = &l.zonas[tipo];
    let p = &dados().peixes[tipo];
    Sombra {
        tipo,
        tamanho: entre(seed, [p.min, p.max]),
        p: ponto(seed, z),
        ate: ponto(seed, z),
        vida: entre(seed, dados().regras.vida),
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fase {
    Iscas,
    Mira,
    Forca,
    Ar,
    Espera,
    Belisca,
    Fisgar,
    Recolher,
    Vazio,
}
use Fase::*;
pub struct Pesca {
    lago: &'static Lago,
    vara: usize,
    cardume: Vec<Sombra>,
    quantos: [u32; 6],
    seed: u32,
    quadro: u32,
    fracao: f32,
    fase: Fase,
    iscas: Vec<u8>,
    linha: usize,
    angulo: f32,
    carga: i32,
    alvo: P,
    tempo: i32,
    indice: usize,
    tensao: i32,
    limite: i32,
    pausa: i32,
    puxando: bool,
    folga: i32,
    aviso: &'static str,
}
pub fn disponivel(j: &Jogo) -> bool {
    matches!(j.pc.posicao, Some((6 | 8, _))) && j.f.campanha.vara().is_some()
}
pub fn iniciar(j: &mut Jogo) {
    let Some((a, _)) = j.pc.posicao else { return };
    let Some(lago) = dados().mapas.iter().find(|l| l.id == a) else {
        return;
    };
    let Some(vara) = j.f.campanha.vara() else {
        return;
    };
    let iscas: Vec<u8> = dados()
        .iscas
        .iter()
        .filter(|r| bolsa::quantidade(&j.f, r.item) > 0)
        .map(|v| v.item)
        .collect();
    if iscas.is_empty() {
        j.aviso("Leve um alimento para usar como isca.");
        return;
    }
    let mut seed = j.f.campanha.sorteio(u32::MAX).max(1);
    let mut quantos = [0; 6];
    let mut cardume: Vec<_> = (0..dados().regras.populacao)
        .map(|_| novo(&mut seed, lago, &mut quantos))
        .collect();
    if lago.horas.contains(&((j.f.minutos as u32 / 60) % 24)) {
        cardume.push(Sombra {
            tipo: 6,
            tamanho: 300,
            p: lago.rota[0],
            ate: lago.rota[1],
            vida: 1,
        });
    }
    let angulo = if a == 6 { -0.41 } else { 0. };
    j.pc.pesca = Some(Pesca {
        lago,
        vara,
        cardume,
        quantos,
        seed,
        quadro: 0,
        fracao: 0.,
        fase: Iscas,
        iscas,
        linha: 0,
        angulo,
        carga: 0,
        alvo: lago.alvo(angulo, 10, vara),
        tempo: 0,
        indice: 0,
        tensao: 0,
        limite: dados().varas[vara].tensao,
        pausa: 0,
        puxando: false,
        folga: 0,
        aviso: "",
    });
    j.pc.tela = crate::original::Pagina::Fora;
    j.pc.resposta = None;
    j.escolha = 0;
    j.dizer("Pesca", "Escolha uma isca.");
}
impl Pesca {
    fn isca(&self) -> u8 {
        self.iscas[self.linha]
    }
    fn chance(&self, i: usize) -> u32 {
        if i == 6 {
            return dados().regras.seadramon.chance;
        }
        dados()
            .iscas
            .iter()
            .find(|r| r.item == self.isca())
            .map_or(0, |r| r.chances[i])
    }
    fn entrar(&mut self, f: Fase, tempo: i32) {
        self.fase = f;
        self.tempo = tempo
    }
    fn mover(&mut self) {
        let r = &dados().regras;
        for (i, p) in self.cardume.iter_mut().enumerate() {
            if i == self.indice && matches!(self.fase, Belisca | Fisgar | Recolher) {
                continue;
            }
            if p.tipo == 6 {
                let v = (r.seadramon.velocidade / 12.).min(dist(p.p, p.ate));
                if v < 0.1 {
                    p.vida = (p.vida + 1) % self.lago.rota.len() as i32;
                    if p.vida == 0 {
                        p.p = self.lago.rota[0];
                        p.vida = 1
                    }
                    p.ate = self.lago.rota[p.vida as usize]
                } else {
                    p.p = misturar(p.p, p.ate, v / dist(p.p, p.ate))
                }
                continue;
            }
            p.vida -= 1;
            if p.vida <= 0 {
                self.quantos[p.tipo] -= 1;
                *p = novo(&mut self.seed, self.lago, &mut self.quantos);
                continue;
            }
            let perto = self.fase == Espera
                && self.lago.distancia(p.p, self.alvo) < r.atracao
                && dados().peixes[p.tipo].atrai == self.iscas[self.linha] as i32;
            let q = if perto { self.alvo } else { p.ate };
            if dist(p.p, q) < 1. {
                p.ate = ponto(&mut self.seed, &self.lago.zonas[p.tipo]);
                continue;
            }
            let proximo = misturar(p.p, q, (if perto { 1.6 } else { 0.73 }) / dist(p.p, q));
            if self.lago.agua(proximo) {
                p.p = proximo
            } else {
                p.ate = ponto(&mut self.seed, &self.lago.zonas[p.tipo])
            }
        }
    }
    fn tentar(&mut self, s: &mut Som) {
        let r = &dados().regras;
        for i in (0..self.cardume.len()).rev() {
            let p = self.cardume[i];
            if self.quadro
                % if p.tipo == 6 {
                    r.seadramon.intervalo
                } else {
                    r.intervalo
                }
                != 0
            {
                continue;
            }
            if self.lago.distancia(p.p, self.alvo) > r.raio {
                continue;
            }
            if sortear(&mut self.seed, 100) >= self.chance(p.tipo) {
                continue;
            }
            self.indice = i;
            let ticks = entre(
                &mut self.seed,
                r.beliscar[usize::from(p.tamanho >= r.grande)],
            );
            self.entrar(Belisca, ticks);
            s.efeito(0);
            break;
        }
    }
    fn forca(&self) -> i32 {
        self.carga.min(15)
    }
    fn proxima_pausa(&mut self) {
        let p = &dados().peixes[self.cardume[self.indice].tipo];
        self.pausa = entre(
            &mut self.seed,
            if self.puxando {
                dados().regras.puxao
            } else {
                [p.pausa_min, p.pausa_max]
            },
        );
    }
    fn puxar(&mut self, j: &mut Jogo, apertado: bool, s: &mut Som) -> bool {
        let r = &dados().regras;
        let peixe = self.cardume[self.indice];
        self.pausa -= 1;
        if self.pausa <= 0 {
            self.puxando = !self.puxando;
            self.proxima_pausa()
        }
        let par = r.tensao[usize::from(self.puxando) + 2 * usize::from(apertado)];
        let [min, max] = r.tamanho_tensao;
        self.tensao += par[0] + (par[1] - par[0]) * (peixe.tamanho - min) / (max - min);
        if self.tensao <= -self.limite {
            j.dizer("Pesca", "A linha ficou frouxa e o peixe escapou.");
            return true;
        }
        if self.tensao >= self.limite {
            self.folga += 1;
            self.tensao = self.limite;
            if self.folga >= (3 - 2 * (peixe.tamanho - min) / (max - min)) * 5 {
                j.dizer("Pesca", "A linha arrebentou. Solte X durante os puxões.");
                return true;
            }
        } else {
            self.folga = 0
        }
        let origem = self.lago.origem();
        let distancia = self.lago.distancia(origem, self.alvo).max(1.);
        let ganho = if apertado {
            if self.puxando {
                2.
            } else {
                27. - peixe.tamanho as f32 * 0.047
            }
        } else if self.puxando {
            -12.
        } else {
            -0.6
        };
        self.alvo = misturar(self.alvo, origem, ganho / distancia);
        self.cardume[self.indice].p = self.alvo;
        if distancia <= self.lago.coleta + peixe.tamanho as f32 || !self.lago.agua(self.alvo) {
            s.efeito(4);
            if peixe.tipo == 6 {
                crate::campanha::guardiao_lago(j)
            } else {
                // FISH_REL.BIN +8EC8 separa Seadramon. +90E8..90FC conta
                // o peixe antes da tentativa de guardá-lo em +9110.
                let total = &mut j.f.campanha.peixes_pescados;
                *total = total.saturating_add(1);
                let item = dados().peixes[peixe.tipo].item;
                let msg = if bolsa::receber(&mut j.f, item, 1) {
                    format!(
                        "Você pescou {}!   •   {} cm",
                        j.itens.nome(item),
                        peixe.tamanho
                    )
                } else {
                    "Mochila cheia. O peixe voltou para o lago.".into()
                };
                j.dizer("Pesca", &msg)
            }
            return true;
        }
        false
    }
    fn tick(&mut self, j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
        self.quadro += 1;
        self.mover();
        if matches!(self.fase, Mira | Forca) {
            self.angulo = (self.angulo + k.dx() * 0.035).clamp(-1.13, 1.13);
            if self.fase == Forca {
                self.carga = (self.carga + 1).min(15)
            }
            self.alvo = self.lago.alvo(
                self.angulo,
                if self.fase == Mira { 10 } else { self.forca() },
                self.vara,
            );
        }
        let r = &dados().regras;
        match self.fase {
            Ar => {
                self.tempo -= 1;
                if self.tempo <= 0 {
                    self.entrar(Espera, 0);
                    s.efeito(1)
                }
            }
            Espera => self.tentar(s),
            Belisca => {
                self.tempo -= 1;
                if self.tempo <= 0 {
                    if !bolsa::mudar(&mut j.f, self.isca(), -1) {
                        j.dizer("Pesca", "Você ficou sem isca.");
                        return true;
                    }
                    self.entrar(
                        Fisgar,
                        r.fisgar[usize::from(self.cardume[self.indice].tamanho >= r.grande)],
                    );
                    s.efeito(4)
                }
            }
            Fisgar => {
                self.tempo -= 1;
                if self.tempo <= 0 {
                    self.entrar(Vazio, 0);
                    self.aviso = "O peixe levou a isca."
                }
            }
            Vazio if k.seg(OK) => {
                let origem = self.lago.origem();
                let falta = self.lago.distancia(origem, self.alvo);
                if falta <= self.lago.coleta || !self.lago.agua(self.alvo) {
                    j.dizer("Pesca", "A isca se foi. Tente outra vez.");
                    return true;
                }
                self.alvo = misturar(self.alvo, origem, 24. / falta);
                self.tempo += 1;
                let v = &r.anzol_vazio;
                if self.tempo as u32 >= v.apos
                    && self.tempo as u32 % v.intervalo == 0
                    && sortear(&mut self.seed, v.total) < v.acertos
                {
                    let mut n = sortear(&mut self.seed, 100);
                    for p in &v.premios {
                        if n < p.chance {
                            let msg = if bolsa::receber(&mut j.f, p.item, 1) {
                                format!("Algo no anzol! Você encontrou {}.", j.itens.nome(p.item))
                            } else {
                                "Não há espaço na mochila.".into()
                            };
                            j.dizer("Pesca", &msg);
                            return true;
                        }
                        n -= p.chance
                    }
                }
            }
            Recolher => return self.puxar(j, k.seg(OK), s),
            _ => {}
        }
        false
    }
}
pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    let Some(mut p) = j.pc.pesca.take() else {
        return;
    };
    if k.nova(VOLTAR | MENU | COMPARAR) {
        j.modo = Modo::Atlas;
        j.escolha = 0;
        return;
    }
    if p.fase == Iscas && k.nova(CIMA | BAIXO | ESQ | DIR) {
        let n = p.iscas.len();
        p.linha = (p.linha + if k.nova(CIMA | ESQ) { n - 1 } else { 1 }) % n;
        s.efeito(0)
    }
    if k.nova(OK) {
        match p.fase {
            Iscas => p.entrar(Mira, 0),
            Mira => {
                p.carga = 0;
                p.aviso = "";
                p.entrar(Forca, 0)
            }
            Forca => {
                p.entrar(Ar, 18);
                s.efeito(5)
            }
            Espera | Belisca => {
                p.aviso = if p.fase == Belisca {
                    "Cedo demais. Espere a boia afundar."
                } else {
                    "Isca recuperada."
                };
                p.entrar(Mira, 0)
            }
            Fisgar => {
                p.entrar(Recolher, 0);
                p.tensao = 0;
                p.puxando = false;
                p.proxima_pausa();
                s.efeito(1)
            }
            _ => {}
        }
    }
    p.fracao += dt.clamp(0., 0.1) * 30.;
    while p.fracao >= 1. {
        p.fracao -= 1.;
        if p.tick(j, k, s) {
            return;
        }
    }
    j.pc.pesca = Some(p)
}

// Ícone da opção extra, com os mesmos tons do relógio e do menu principal.
fn canico(p: &mut Paint) {
    p.line(-38., 41., 15., -39., 10., INK);
    p.line(-38., 41., 15., -39., 6., SUN);
    p.line(-42., 47., -25., 21., 15., INK);
    p.line(-42., 47., -25., 21., 9., 0xc57641);
    p.dot(-13., 25., 13., INK);
    p.dot(-13., 25., 10., MINT);
    p.dot(-13., 25., 5., 0x224962);
    p.line(15., -39., 37., -28., 4., WHITE);
    p.line(37., -28., 37., 14., 2., WHITE);
    p.dot(37., 17., 14., INK);
    p.dot(37., 17., 11., WHITE);
    p.ellipse(37., 12., 10., 7., 0xf65c4f);
    p.dot(34., 10., 2., WHITE);
    p.star(-24., -26., 8.);
}
pub fn icone(t: &mut Tela, sel: bool) {
    t.painel(970, 205, 156, 188);
    t.caixa(974, 209, 148, 180, 18, if sel { SUN } else { NAVY }, 256);
    t.caixa(
        978,
        213,
        140,
        172,
        14,
        if sel { 0x205064 } else { NAVY },
        256,
    );
    canico(&mut Paint {
        tela: t,
        x: 1048.,
        y: 277.,
        s: 1.12,
    });
    t.centro(1048, 356, "Pescar", 30, if sel { SUN } else { WHITE })
}
pub fn encontro(t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) {
    use crate::campanha::EventoLago::{Guardiao, Viajar};
    if !matches!(j.pc.lago, Guardiao | Viajar) {
        return;
    }
    let Some(s) = crate::atlas::indice_malha("MAYO06").and_then(|i| m.obter(i)) else {
        return;
    };
    let cam = Camera::nova(s, (760., 142.), 2.82);
    cam.pintar(s, t);
    let (x, y) = cam.tela((730., 142.));
    for (id, u, v, ang, z) in [
        (j.f.amigo, x + 95., y - 34., -1.35, cam.zoom),
        (0, x, y, -1.54, cam.zoom),
        (134, x - 262., y + 25., 1.15, 2.95),
    ] {
        t.sombra(u, v, if id == 134 { 118. } else { 35. }, 105.);
        if id == 134 {
            let mut p = Paint {
                tela: t,
                x: u,
                y: v - 18.,
                s: 1.,
            };
            for k in 0..82 {
                let w = k as f32 * std::f32::consts::TAU / 82.;
                p.ellipse(110. * w.cos(), 29. * w.sin(), 4., 1.4, 0x8ceadf)
            }
        }
        a.desenhar(
            id,
            if id == 134 { 2 } else { 0 },
            j.tempo,
            ang,
            u,
            v,
            z,
            W,
            H,
            &mut t.px,
            &mut t.z,
        );
    }
}
pub fn vara_no_chao(t: &mut Tela, c: &Camera) {
    let (x, y) = c.tela((273., 547.));
    canico(&mut Paint {
        tela: t,
        x,
        y: y - 19.,
        s: 0.32 * c.zoom,
    });
}
impl Pesca {
    pub fn cena(&self, t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) {
        let id = if self.lago.id == 6 {
            "MAYO06"
        } else {
            "MAYO10"
        };
        if let Some(s) = crate::atlas::indice_malha(id).and_then(|i| m.obter(i)) {
            let cam = self.camera(s);
            cam.pintar(s, t);
            let (x, y) = cam.tela(self.lago.origem());
            let norte = self.lago.id == 6;
            for (id, x, y, ang) in [
                (
                    j.f.amigo,
                    x + if norte { 162. } else { 141. },
                    y - 18.,
                    if norte { -1.45 } else { -0.32 },
                ),
                (0, x, y, if norte { -1.56 } else { 0. }),
            ] {
                t.sombra(x, y, 13. * cam.zoom, 105.);
                a.desenhar(
                    id,
                    0,
                    self.quadro as f32 / 30.,
                    ang,
                    x,
                    y,
                    cam.zoom,
                    W,
                    H,
                    &mut t.px,
                    &mut t.z,
                );
            }
            self.agua(t, &cam);
            if j.f.minutos < 360. || j.f.minutos > 1170. {
                t.dim(0x10295b, 88)
            }
        }
        self.desenhar(t, j)
    }
    fn camera(&self, s: &crate::paisagem::Surface) -> Camera {
        if self.lago.id == 6 {
            let foco = if self.fase == Iscas {
                (460., 153.)
            } else {
                let (x, y) = self.alvo;
                (x + ((730. - x) * 0.46).min(186.), y)
            };
            Camera::nova(s, foco, 2.82)
        } else {
            Camera::nova(s, (395., 396_f32.max(self.alvo.1 - 136.)), 1.68)
        }
    }
    fn agua(&self, t: &mut Tela, c: &Camera) {
        let norte = self.lago.id == 6;
        let frame = self.quadro as f32;
        let mut p = Paint {
            tela: t,
            x: 0.,
            y: 0.,
            s: 1.,
        };
        for (i, q) in self.cardume.iter().enumerate() {
            if !self.lago.agua(q.p) {
                continue;
            }
            let (x, y) = c.tela(self.lago.projetar(q.p));
            if !(0.0..W as f32).contains(&x) || !(0.0..H as f32).contains(&y) {
                continue;
            }
            let lado = if q.ate.0 >= q.p.0 { 1. } else { -1. };
            let r = if q.tipo == 6 {
                52.
            } else {
                (q.tamanho as f32 * 0.079 + 5.) * c.zoom / 2.
            };
            // A sombra debaixo da superfície não cobre os canos, a costa ou os atores.
            let livre = |xx: f32| {
                let k = p.tela.px[y as usize * W + xx.clamp(0., (W - 1) as f32) as usize];
                let (r, g, b) = ((k >> 16) & 255, (k >> 8) & 255, k & 255);
                b > r + 15 && g > r && b + 16 > g
            };
            if !livre(x) || !livre(x - r) || !livre(x + r) {
                continue;
            }
            let balanco = (frame * 0.19 + i as f32).sin() * r * 0.18;
            let cor = if q.tipo == 6 { 0x0b3150 } else { 0x16445b };
            p.ellipse(x, y, r, r * 0.34, cor);
            for d in [-1., 1.] {
                p.line(
                    x - lado * r * 0.6,
                    y,
                    x - lado * r * 1.35,
                    y + d * r * 0.31 + balanco,
                    r * 0.24,
                    cor,
                );
            }
            if q.tipo == 6 {
                p.line(
                    x - r * 1.24,
                    y + balanco,
                    x - r * 1.82,
                    y + balanco * 1.7,
                    8.,
                    cor,
                );
                p.line(x + r * 0.64, y, x + r * 1.12, y - 5., 12., cor);
                p.ellipse(x + r * 1.12, y - 6., 11., 7., cor);
            }
            if self.fase != Iscas
                && self.chance(q.tipo) == 0
                && self.lago.distancia(q.p, self.alvo) < 490.
            {
                for d in [-1., 1.] {
                    p.line(
                        x - 5.,
                        y - 14. - d * 5.,
                        x + 5.,
                        y - 14. + d * 5.,
                        3.,
                        0xff968a,
                    )
                }
            }
        }
        let (x, y) = c.tela(self.lago.origem());
        let mao = (x - if norte { 23. } else { -14. }, y - 16. * c.zoom);
        let mut linha = c.tela(self.lago.projetar(self.alvo));
        let puxar = if self.fase == Forca {
            self.forca() as f32 / 15.
        } else {
            0.
        };
        let lado = if norte {
            -1.
        } else if linha.0 > x {
            1.
        } else {
            -1.
        };
        let ponta = if norte {
            (mao.0 - 104. + puxar * 74., mao.1 - 68. - puxar * 56.)
        } else {
            (
                mao.0 + lado * (82. - puxar * 43.),
                mao.1 + 46. - puxar * 102.,
            )
        };
        p.line(mao.0, mao.1, ponta.0, ponta.1, 6., INK);
        p.line(mao.0, mao.1, ponta.0, ponta.1, 3., SUN);
        p.dot(mao.0, mao.1, 6., 0x276978);
        if self.fase == Iscas {
            return;
        }
        if self.fase == Ar {
            let a = 1. - self.tempo as f32 / 18.;
            linha = misturar(ponta, linha, a);
            linha.1 -= 4. * a * (1. - a) * 100.
        }
        if matches!(self.fase, Mira | Forca) {
            for i in 1..16 {
                let a = i as f32 / 16.;
                let (u, v) = misturar(ponta, linha, a);
                p.dot(u, v - a * (1. - a) * 246., 2.7, WHITE)
            }
            p.ellipse(linha.0, linha.1, 25., 11., INK);
            p.ellipse(linha.0, linha.1, 22., 8., MINT);
            p.ellipse(linha.0, linha.1, 15., 5., 0x1a6680);
        } else {
            if self.fase == Belisca {
                linha.1 += (frame * 1.2).sin() * 6.
            }
            let (u, v) = linha;
            let esticada = self.fase == Recolher;
            let mut ant = ponta;
            for i in 1..=18 {
                let a = i as f32 / 18.;
                let mut w = misturar(ponta, linha, a);
                w.1 += a * (1. - a) * if esticada { 14. } else { 84. };
                p.line(ant.0, ant.1, w.0, w.1, 1.6, WHITE);
                ant = w;
            }
            if self.fase != Ar {
                let tamanho = 16. + (frame * 0.13).sin() * 3.;
                for i in 0..18 {
                    let a = i as f32 * 0.34907;
                    p.dot(
                        u + a.cos() * tamanho,
                        v + a.sin() * tamanho * 0.39,
                        1.36,
                        0x98ebed,
                    )
                }
            }
            if self.fase == Fisgar {
                p.dot(u, v - 32., 20., SUN);
                p.line(u, v - 42., u, v - 32., 5., INK);
                p.dot(u, v - 23., 2.5, INK)
            }
        }
        if self.fase != Fisgar {
            let (u, v) = linha;
            p.dot(u, v - 7., 10., INK);
            p.dot(u, v - 7., 8., WHITE);
            p.ellipse(u, v - 10., 8., 6., 0xfe5645);
            p.dot(u - 2., v - 13., 2., WHITE);
        }
    }
    pub fn desenhar(&self, t: &mut Tela, j: &Jogo) {
        let nome = if self.vara == 1 {
            "Vara incrível"
        } else {
            "Vara antiga"
        };
        if self.fase == Iscas {
            t.dim(INK, 74);
            let n = self.iscas.len().min(5);
            let ini = self.linha.saturating_sub(n - 1);
            let y = 310 - 32 * n as i32;
            t.painel(66, y, 426, 152 + 64 * n as i32);
            t.texto(101, y + 42, "Escolha a isca", 29, WHITE);
            t.texto(101, y + 78, nome, 18, MINT);
            t.centro(
                423,
                y + 80,
                &format!("{}/{}", self.linha + 1, self.iscas.len()),
                17,
                LIGHT,
            );
            for (i, &id) in self.iscas.iter().enumerate().skip(ini).take(n) {
                let sel = i == self.linha;
                let dy = y + 123 + 64 * (i - ini) as i32;
                let cor = if sel { INK } else { WHITE };
                t.caixa(87, dy - 27, 384, 56, 12, if sel { SUN } else { NAVY }, 256);
                bolsa::icone(t, 122, dy, id, 22);
                t.texto(156, dy, j.itens.nome(id), 19, cor);
                t.centro(
                    427,
                    dy,
                    &format!("×{}", bolsa::quantidade(&j.f, id)),
                    18,
                    cor,
                )
            }
            t.texto(
                98,
                y + 64 * n as i32 + 122,
                "Setas   Escolher       X   Usar       C   Sair",
                16,
                LIGHT,
            );
            return;
        }
        let tensao = self.fase == Recolher;
        let indicador = if tensao {
            (self.tensao as f32 / self.limite as f32 + 1.) / 2.
        } else {
            self.forca() as f32 / 15.
        };
        t.painel(38, 36, 330, 106);
        t.texto(
            61,
            68,
            if tensao {
                "Tensão da linha"
            } else if self.fase == Forca {
                "Força do lançamento"
            } else {
                nome
            },
            21,
            WHITE,
        );
        if tensao || self.fase == Forca {
            t.barra(
                60,
                96,
                282,
                16,
                indicador,
                if tensao && !(0.2..0.8).contains(&indicador) {
                    0xff795d
                } else {
                    MINT
                },
            );
            t.caixa(198, 91, 3, 26, 1, WHITE, 220)
        } else {
            bolsa::icone(t, 79, 106, self.isca(), 17);
            t.texto(107, 105, j.itens.nome(self.isca()), 17, MINT)
        }
        let txt = match self.fase {
            Mira => "Esquerda e direita    Mirar       X    Preparar lançamento",
            Forca => "X    Lançar a isca",
            Ar => "Aguarde a boia tocar na água",
            Espera => "Espere a boia afundar       X    Recolher a isca",
            Belisca => "Mordeu! Espere a boia afundar",
            Fisgar => "X    Fisgue agora!",
            Recolher if self.puxando => "Puxão! Solte X para aliviar a linha",
            Recolher => "Segure X para recolher e solte para aliviar a tensão",
            Vazio => "A isca se foi.    Segure X para recolher o anzol",
            _ => "",
        };
        let base =
            if self.lago.id == 8 && self.alvo.1 > 552. || self.lago.id == 6 && self.alvo.1 > 210. {
                78
            } else {
                654
            };
        t.caixa(
            if base == 78 { 378 } else { 184 },
            base - 31,
            if base == 78 { 886 } else { 912 },
            63,
            19,
            INK,
            241,
        );
        t.centro(
            if base == 78 { 761 } else { 581 },
            base,
            txt,
            21,
            if matches!(self.fase, Belisca | Fisgar) {
                SUN
            } else {
                WHITE
            },
        );
        t.texto(
            if base == 78 { 1155 } else { 966 },
            base,
            "C    Sair",
            18,
            LIGHT,
        );
        if self.fase == Mira && base != 78 && !self.aviso.is_empty() {
            t.caixa(370, 565, 540, 44, 14, INK, 234);
            t.centro(640, 587, self.aviso, 18, SUN)
        }
    }
}
