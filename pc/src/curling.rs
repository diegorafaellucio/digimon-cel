//! Seção 206 de DG.SCN. As bandeiras do recrutamento ficam no cartão.
//! A partida em si é transitória e deixa o relógio da exploração parado.
use super::{dados, encontro, Campanha, Npc, Posicao};
use crate::{
    atores::Atores,
    bolsa,
    ilha::{Area, Ilha, Saida},
    janela::*,
    jogo::{Jogo, Modo},
    paisagem::Mundo,
    pista::{Jogada, Pista},
    som::Som,
    tela::*,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Dados {
    arena: [Posicao; 2],
    peixes: [u8; 6],
    premios: [Vec<[u8; 2]>; 2],
    projecao: [f32; 9],
}

impl Campanha {
    pub(super) fn elenco_curling(&self, area: usize, ns: &mut Vec<Npc>) {
        if area == 235 {
            ns.retain(|n| !matches!(n.id, 176 | 149));
            if self.recrutou(57) {
                dados().curling.arena[usize::from(self.etapa(122) != 0)].inserir(ns, false, None);
            }
        }
    }
}

// O letreiro da arena fica entre a câmera e o ponto 6 do disco.
// Recuar a dupla para a linha diante do letreiro ao voltar à praça.
pub const RETORNO: (f32, f32) = (563.9, 375.2);
pub fn parede(arena: Option<&Area>, p: (f32, f32)) -> bool {
    arena.is_some_and(|a| {
        a.grade(p.0, p.1).is_some_and(|(x, y)| x >= 50. && y >= 65.) && !a.livre(p.0, p.1)
    })
}

// A praça única de PC usa o mesmo piso da variante TWNB05 na entrada
// sudeste, mas essa porta só está gravada nas variantes com Greymon.
pub fn porta(c: &Campanha, a: &Area, ilha: &Ilha, p: (f32, f32)) -> Option<Saida> {
    let perto = |x: f32, y: f32| (p.0 - x).hypot(p.1 - y) < 36.;
    let sala = if c.finalizou() { 223 } else { 208 };
    let (destino, entrada, gatilho) = match a.id {
        180 if c.recrutou(5) && ilha.area(184)?.celula(p.0, p.1) == 57 => (sala, 1, 57),
        208 | 223 | 235 => {
            let s = a
                .saida(p.0, p.1)
                .or_else(|| a.saidas.iter().find(|e| perto(e.x, e.y)).copied())?;
            match (a.id, s.gatilho) {
                (208 | 223, 51) if c.recrutou(57) => (235, 0, 51),
                (208 | 223, 52) => (180, 6, 52),
                (235, 51) => (sala, 0, 51),
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(Saida {
        x: p.0,
        y: p.1,
        destino,
        chegada: if destino == 180 {
            RETORNO
        } else {
            ilha.area(destino)?.spawn(entrada)?
        },
        gatilho,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Etapa {
    Convite,
    PedidoPeixe,
    Peixe,
    Entrar,
    Marcha,
    Explicar,
    Exemplo,
    Pedras,
    Mira,
    Potencia,
    Rival,
    Deslize,
    Placar,
    Desistir,
}
use Etapa::*;

pub struct Evento {
    etapa: Etapa,
    anterior: Etapa,
    arena: bool,
    metal: bool,
    escolha: usize,
    angulo: i32,
    forca: i32,
    giro: i32,
    tempo: f32,
    acumulado: f32,
    lance: Option<Jogada>,
    semente: u32,
    jogo: Option<Pista>,
}

// FRZL15. A marcha de entrada termina em 30 ciclos e a saída aguarda
// três períodos de 20 ciclos. A câmera é local à conversa.
pub fn marcha_penguinmon(j: &Jogo) -> Option<f32> {
    j.pc.curling
        .as_ref()
        .filter(|e| e.etapa == Marcha)
        .map(|e| e.tempo * 20.)
}
pub fn saida_penguinmon(j: &Jogo) -> bool {
    j.f.original
        && j.modo == Modo::Conversa
        && j.f.campanha.despedida == Some((134, None))
        && j.pc.tempo_fala * 20. + 0.0001 < 60.
}
pub fn transicao_penguinmon(j: &Jogo) -> bool {
    marcha_penguinmon(j).is_some() || saida_penguinmon(j)
}
fn passos_penguinmon(antes: f32, depois: f32, s: &mut Som) {
    for q in [2., 12., 22., 32., 42., 52.] {
        if antes < q && depois >= q {
            s.efeito(8);
        }
    }
}
pub fn aguardar_saida(j: &mut Jogo, dt: f32, s: &mut Som) -> bool {
    if !saida_penguinmon(j) {
        return false;
    }
    let antes = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt;
    passos_penguinmon(antes, (j.pc.tempo_fala * 20.).min(48.), s);
    true
}
pub fn pose_penguinmon(j: &Jogo) -> (u8, f32) {
    if let Some(q) = marcha_penguinmon(j) {
        (2, q)
    } else if saida_penguinmon(j) {
        (4, j.pc.tempo_fala * 20.)
    } else {
        (0, 0.)
    }
}
// Deslocamento da raiz Z no PENM. O motor reinicia o ciclo no quadro 20.
fn passo_pen(q: f32, corrida: bool) -> f32 {
    let v = if corrida {
        [
            0., 70., 140., 152., 164., 185.5, 207., 228.5, 250., 335., 420., 460., 500., 515.,
            530., 580., 630., 650., 670., 755., 840.,
        ]
    } else {
        [
            0., 35., 70., 80., 90., 100., 110., 130., 150., 185., 220., 255., 290., 300., 310.,
            320., 330., 350., 370., 405., 440.,
        ]
    };
    let i = q as usize % 20;
    (q / 20.).floor() * v[20] + v[i] + q.fract() * (v[i + 1] - v[i])
}
// Plano de diálogo. As posições da caminhada continuam as do campo.
// O treinador usa a entrada 2 do mapa, a volta da pista FRZL17.
pub fn quadro_penguinmon(
    j: &Jogo,
    area: usize,
) -> Option<(super::Pe, f32, Vec<(u32, super::Pe, f32, bool, f32)>)> {
    if area != 134 || !j.f.original || j.modo != Modo::Conversa {
        return None;
    }
    let presente = match j.f.campanha.despedida {
        Some((134, ator)) => ator == Some(57),
        _ if j.pc.curling.as_ref().is_some_and(|ev| !ev.arena) || j.autor == j.nome(57) => true,
        _ => return None,
    };
    let mut atores = vec![
        (0, (191.68, 177.329), -1.78, false, 0.),
        (j.f.amigo, (251., 176.), -1.65, false, 0.),
    ];
    if presente {
        atores.push((57, encontro(134, 57)?.ator.p, 1.36, false, 0.));
        if let Some(q) = marcha_penguinmon(j) {
            // DG.SCN 686924–686960. Cada participante parte dez ciclos
            // depois do anterior. O destino projetado do disco, (85,166),
            // fica dentro da parede oeste da malha de PC. Orientar a fila
            // para o vão da caverna sem deslocar as posições de exploração.
            for (i, (_, p, ang, mov, _)) in atores.iter_mut().enumerate() {
                let t = q - [10., 20., 0.][i];
                if t < 0. {
                    continue;
                }
                let (dx, dy) = (136. - p.0, 136. - p.1);
                let u = if i == 2 {
                    (passo_pen(t, false) / 660.).min(1.)
                } else {
                    (t * 1.60 / dx.hypot(dy)).min(1.)
                };
                *p = (p.0 + dx * u, p.1 + dy * u);
                *ang = dx.atan2(dy);
                *mov = true;
            }
        }
    } else if saida_penguinmon(j) {
        // 689220, de (1792,1185) até (-105,1821). O destino fica além
        // da saída do cenário, sem disparar o gatilho da viagem.
        let t = j.pc.tempo_fala * 20.;
        let (x, y) = encontro(134, 57)?.ator.p;
        let (dx, dy) = (-86.103 - x, 209.735 - y);
        let u = (passo_pen(t, true) / 2000.79).min(1.);
        let p = (x + dx * u, y + dy * u);
        for (_, pe, ang, _, _) in &mut atores {
            *ang = (p.0 - pe.0).atan2(p.1 - pe.1);
        }
        if u < 1. {
            atores.push((57, p, dx.atan2(dy), true, 0.));
        }
    }
    Some(((193., 201.), 3.85, atores))
}

fn peixes(j: &Jogo) -> Vec<u8> {
    dados()
        .curling
        .peixes
        .iter()
        .copied()
        .filter(|&i| bolsa::quantidade(&j.f, i) > 0)
        .collect()
}

// FRZL15, DG.SCN 206/6. A rotina 0 abre a seleção de itens descartáveis
// (SLUS 0x800FAA68). Só depois o roteiro compara o ID com os seis peixes.
fn ofertas(j: &Jogo, arena: bool) -> Vec<u8> {
    if arena {
        return peixes(j);
    }
    let mut lista = Vec::new();
    // A ordem pode estar incompleta ao restaurar um cartão antigo.
    for id in j.f.ordem_itens.iter().copied().chain(0..u8::MAX) {
        if bolsa::quantidade(&j.f, id) > 0 && bolsa::pode_descartar(j, id) && !lista.contains(&id) {
            lista.push(id);
        }
    }
    lista
}

fn dica_pesca(j: &mut Jogo, fala_treinador: Option<&str>) {
    let fila = &mut j.f.campanha.falas;
    if let Some(fala) = fala_treinador {
        fila.push_back((0, fala.into()));
    }
    fila.push_back((
        57,
        "Ah, que pena! Por que não vai pescar no Lago Olho de Dragão?".into(),
    ));
    crate::original::continuacao(j);
}

fn entregar(j: &mut Jogo) {
    let Some(item) = j.f.campanha.premio_curling else {
        return;
    };
    let nome = j.itens.nome(item).to_owned();
    let txt = if bolsa::receber(&mut j.f, item, 1) {
        j.f.campanha.premio_curling = None;
        format!("Você recebeu {nome}!")
    } else {
        format!("Sua mochila está cheia. Abra espaço para {nome} e fale comigo para receber seu prêmio.")
    };
    j.f.campanha.falas.push_back((255, txt));
}

pub fn falar(j: &mut Jogo, area: usize, id: u32) -> bool {
    if !matches!((area, id), (134, 57) | (235, 176 | 149)) {
        return false;
    }
    let arena = area == 235;
    if arena != j.f.campanha.recrutou(57) {
        return false;
    }
    j.pc.resposta = None;
    if arena && j.f.campanha.premio_curling.is_some() {
        entregar(j);
        return crate::original::continuacao(j);
    }
    let metal = id == 149;
    let c = &mut j.f.campanha;
    let gratis = !arena && !c.flags.contains(&357);
    if gratis {
        c.trecho(&encontro(134, 57).unwrap().falas[..7]);
    } else {
        let rival = if metal { 149 } else { 57 };
        if metal {
            c.falas.push_back((rival,"Oi, {jogador}! Estou cuidando da pista para Penguinmon. Se me vencer, tenho um prêmio especial.".into()));
        } else if arena && c.marcar(92) {
            c.falas.push_back((
                57,
                "Montei uma pista de gelo! Um peixe por partida. Se ganhar, leva um prêmio.".into(),
            ));
        }
        c.falas.push_back((
            rival,
            "Quer jogar uma partida de curling por um peixe?   [X] Sim    [C] Agora não".into(),
        ));
    }
    j.pc.curling = Some(Evento {
        etapa: if gratis { Entrar } else { Convite },
        anterior: Pedras,
        arena,
        metal,
        escolha: 0,
        angulo: -1024,
        forca: 0,
        giro: 0,
        tempo: 0.,
        acumulado: 0.,
        lance: None,
        semente: 0,
        jogo: None,
    });
    crate::original::continuacao(j)
}

fn premio(metal: bool, sorte: u32) -> u8 {
    dados().curling.premios[metal as usize]
        .iter()
        .find(|r| sorte % 50 <= r[0] as u32)
        .expect("Tabela 0 a 49")[1]
}

fn encerrar(j: &mut Jogo, arena: bool, metal: bool, resultado: u8) {
    let rival = if metal { 149 } else { 57 };
    let c = &mut j.f.campanha;
    if resultado == 0 {
        c.falas.push_back((
            rival,
            if metal {
                "Use a cabeça se quiser vencer! Até a próxima."
            } else {
                "Volte para outra partida! E não se esqueça de trazer um peixe."
            }
            .into(),
        ));
    } else {
        if resultado == 2 {
            c.falas.push_back((
                rival,
                "Placar perfeito! Você é profissional de curling?".into(),
            ));
            if c.marcar(372) {
                c.falas.push_back((
                    255,
                    "Parabéns! Você ganhou a medalha de curling perfeito.".into(),
                ));
            }
        }
        if !arena && !c.recrutou(57) {
            c.despedida = Some((134, Some(57)));
            c.enfileirar(encontro(134, 57).unwrap(), &[7, 8, 9, 10]);
        } else if arena {
            c.falas.push_back((
                rival,
                "Muito bem, {jogador}! Aqui está o prêmio que prometi.".into(),
            ));
            c.sortear();
            c.premio_curling = Some(premio(metal, c.sorte));
            entregar(j);
        }
    }
    crate::original::continuacao(j);
}

pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    let Some(mut ev) = j.pc.curling.take() else {
        return;
    };
    let confirma = k.nova(OK | CLICK);
    let cancela = k.nova(VOLTAR | COMPARAR);
    match ev.etapa {
        Convite if !ev.arena => {
            if cancela {
                s.efeito(1);
                j.dizer("Penguinmon", "Ah, assim não tem graça!");
                return;
            }
            if confirma {
                s.efeito(1);
                ev.mudar(PedidoPeixe);
                j.dizer("Penguinmon", "Me dê um peixe!");
            }
        }
        PedidoPeixe => {
            if confirma || cancela {
                s.efeito(1);
                if ofertas(j, false).is_empty() {
                    dica_pesca(j, Some("Não tenho nada agora..."));
                    return;
                }
                ev.mudar(Peixe);
            }
        }
        Convite | Entrar if confirma || cancela => {
            s.efeito(1);
            if !crate::original::continuacao(j) {
                if ev.etapa == Entrar {
                    let c = &mut j.f.campanha;
                    let primeira = c.marcar(357) && !ev.arena;
                    c.sortear();
                    ev.semente = c.sorte;
                    let (amostra, lance) = Pista::demonstracao(c.sorte, ev.metal);
                    ev.jogo = Some(amostra);
                    ev.escolha = lance.indice;
                    ev.angulo = lance.angulo;
                    ev.lance = Some(lance);
                    ev.mudar(if primeira { Marcha } else { Explicar });
                } else if cancela {
                    j.dizer(
                        if ev.metal {
                            "MetalMamemon"
                        } else {
                            "Penguinmon"
                        },
                        "Ah, que pena. Fica para outra hora!",
                    );
                    return;
                } else if peixes(j).is_empty() {
                    j.dizer(
                        if ev.metal {
                            "MetalMamemon"
                        } else {
                            "Penguinmon"
                        },
                        "Sem peixe não tem partida. Tente pescar no Lago Olho de Dragão!",
                    );
                    return;
                } else {
                    ev.mudar(Peixe)
                }
            }
        }
        Peixe => {
            let lista = ofertas(j, ev.arena);
            if cancela || lista.is_empty() {
                if !ev.arena {
                    s.efeito(1);
                    dica_pesca(j, None);
                    return;
                }
                j.modo = Modo::Atlas;
                return;
            }
            ev.escolha = ev.escolha.min(lista.len() - 1);
            if k.nova(CIMA | BAIXO) {
                ev.escolha =
                    (ev.escolha + if k.nova(CIMA) { lista.len() - 1 } else { 1 }) % lista.len();
                s.efeito(0);
            } else if confirma && !ev.arena && !dados().curling.peixes.contains(&lista[ev.escolha])
            {
                s.efeito(1);
                dica_pesca(j, Some("Ah, não adianta oferecer isso..."));
                return;
            } else if confirma && bolsa::mudar(&mut j.f, lista[ev.escolha], -1) {
                s.efeito(1);
                ev.escolha = 0;
                ev.mudar(Entrar);
                j.dizer(
                    if ev.metal {
                        "MetalMamemon"
                    } else {
                        "Penguinmon"
                    },
                    "Parece delicioso! Mas antes temos uma partida. Vamos entrar.",
                );
            }
        }
        Marcha => {
            let antes = ev.tempo * 20.;
            ev.tempo += dt;
            passos_penguinmon(antes, ev.tempo * 20., s);
            if ev.tempo * 20. + 0.0001 >= 30. {
                ev.mudar(Explicar);
            }
        }
        Explicar if confirma => {
            let l = ev.lance.take().unwrap();
            ev.lancar(l.indice, l.angulo, l.forca, s);
            ev.mudar(Exemplo);
        }
        Explicar | Exemplo if cancela || (ev.etapa == Exemplo && confirma) => ev.comecar(),
        Placar if confirma || cancela => {
            let r = ev.pista().resultado().unwrap();
            encerrar(j, ev.arena, ev.metal, r);
            return;
        }
        Desistir if confirma => {
            encerrar(j, ev.arena, ev.metal, 0);
            return;
        }
        Convite | Entrar | Placar => {}
        _ => ev.passo(k, dt, s),
    }
    j.pc.curling = Some(ev)
}

impl Evento {
    #[cfg(test)]
    pub(crate) fn tabuleiro(&self) -> &Pista {
        self.pista()
    }
    fn pista(&self) -> &Pista {
        self.jogo.as_ref().unwrap()
    }
    fn mudar(&mut self, e: Etapa) {
        self.etapa = e;
        self.tempo = 0.;
        self.giro = 0;
        self.acumulado = 0.;
    }
    fn comecar(&mut self) {
        self.jogo = Some(Pista::nova(self.semente, self.metal));
        self.lance = None;
        self.escolha = 0;
        self.angulo = -1024;
        self.mudar(Pedras)
    }
    fn turno(&mut self, s: &mut Som) {
        if let Some(r) = self.pista().resultado() {
            self.mudar(Placar);
            s.efeito(if r > 0 { 5 } else { 1 });
        } else if self.pista().vez == 1 {
            self.lance = self.jogo.as_mut().unwrap().ia();
            self.mudar(Rival);
        } else {
            self.escolha = self.pista().pedras[0]
                .iter()
                .position(|p| p.estado == -1)
                .unwrap_or(0);
            self.angulo = -1024;
            self.forca = 0;
            self.mudar(Pedras);
        }
    }
    fn lancar(&mut self, indice: usize, angulo: i32, forca: i32, s: &mut Som) {
        if self.jogo.as_mut().unwrap().lancar(indice, angulo, forca) {
            self.mudar(Deslize);
            s.efeito(1);
        }
    }
    fn passo(&mut self, k: Teclas, dt: f32, s: &mut Som) {
        let ok = k.nova(OK | CLICK);
        let voltar = k.nova(COMPARAR | VOLTAR);
        if self.etapa == Desistir {
            if voltar {
                self.mudar(self.anterior)
            }
            return;
        }
        if voltar && matches!(self.etapa, Pedras | Mira | Potencia) {
            if k.nova(VOLTAR) || self.etapa == Pedras {
                self.anterior = self.etapa;
                self.mudar(Desistir)
            } else {
                self.mudar(if self.etapa == Potencia { Mira } else { Pedras })
            }
            return;
        }
        if self.etapa == Pedras && k.nova(CIMA | BAIXO) {
            let prox = |i: &usize| self.pista().pedras[0][*i].estado == -1;
            let opt = if k.nova(CIMA) {
                (0..self.escolha).rev().find(prox)
            } else {
                (self.escolha + 1..5).find(prox)
            };
            if let Some(i) = opt {
                self.escolha = i;
                s.efeito(0)
            }
        }
        if ok {
            match self.etapa {
                Pedras => {
                    self.mudar(Mira);
                    s.efeito(1);
                    return;
                }
                Mira => {
                    self.forca = 0;
                    self.mudar(Potencia);
                    s.efeito(1);
                    return;
                }
                Potencia => {
                    self.lancar(self.escolha, self.angulo, self.forca.max(100), s);
                    return;
                }
                _ => {}
            }
        }
        self.tempo += dt;
        self.acumulado += dt.min(0.25);
        while self.acumulado + 1e-6 >= 1. / 30. {
            self.acumulado -= 1. / 30.;
            match self.etapa {
                Mira => {
                    let d = k.dx() as i32;
                    self.giro = if d == 0 {
                        0
                    } else if self.giro.signum() != d {
                        d
                    } else {
                        (self.giro + d).clamp(-80, 80)
                    };
                    self.angulo = (self.angulo + self.giro).clamp(-1462, -399)
                }
                Potencia => {
                    self.forca += 100;
                    if self.forca >= 3000 {
                        self.forca = 0;
                        self.mudar(Mira)
                    }
                }
                Rival if self.tempo >= 1.18 => {
                    if let Some(j) = self.lance.take() {
                        self.angulo = j.angulo;
                        self.lancar(j.indice, j.angulo, j.forca, s)
                    }
                }
                Exemplo => {
                    let p = self.jogo.as_mut().unwrap();
                    if p.movendo {
                        p.passo();
                    } else if self.tempo > 6.8 {
                        self.comecar()
                    }
                }
                Deslize => {
                    if self.jogo.as_mut().unwrap().passo() {
                        self.turno(s)
                    }
                }
                _ => {}
            }
        }
    }
}

// O desenho dos alvos e a matriz de projeção dos lançamentos pertencem a FRZL17.
const ZOOM: f32 = 1.30;
fn projeto(x: f32, z: f32) -> (f32, f32, f32) {
    let h = dados().curling.projecao;
    let u = 50. + x * 0.01;
    let v = 50. - z * 0.01;
    let d = h[6] * u + h[7] * v + h[8];
    let px = (h[0] * u + h[1] * v + h[2]) / d;
    let py = (h[3] * u + h[4] * v + h[5]) / d;
    (
        640. + (px - 192.) * ZOOM,
        (py - 31.) * ZOOM,
        0.75 * h[0] * ZOOM / d,
    )
}
fn rad(a: i32) -> f32 {
    a as f32 * std::f32::consts::TAU / 4096.
}

fn painel(t: &mut Tela, j: &Jogo, e: &Evento, atores: &Atores, lado: usize) {
    let p = e.pista();
    let rival = lado == 1;
    let x = if rival { 924 } else { 36 };
    let cor = if rival { 0xff8778 } else { 0x68ceff };
    let ativo = p.vez == lado && e.etapa != Placar;
    let id = if !rival {
        0
    } else if e.metal {
        149
    } else {
        57
    };
    let nome = if !rival { &j.f.jogador } else { j.nome(id) };
    t.caixa(x, 37, 320, 5, 3, cor, if ativo { 256 } else { 105 });
    t.caixa(x, 63, 92, 92, 46, cor, 58);
    crate::interface::retrato(
        t,
        atores,
        id,
        0,
        j.tempo,
        if rival { -0.38 } else { 0.38 },
        (x + 46) as f32,
        108.,
        88.,
    );
    t.texto(
        x + 111,
        85,
        nome,
        if nome.chars().count() > 10 { 22 } else { 27 },
        WHITE,
    );
    t.texto(x + 110, 132, &p.placar[lado].to_string(), 43, cor);
    t.texto(
        x + 175,
        136,
        if p.placar[lado] == 1 {
            "ponto"
        } else {
            "pontos"
        },
        18,
        LIGHT,
    );
    t.texto(
        x,
        194,
        if ativo {
            if rival {
                "VEZ DO RIVAL"
            } else {
                "SUA VEZ"
            }
        } else {
            "PEDRAS"
        },
        16,
        if ativo { cor } else { LIGHT },
    );
    t.texto(x + 269, 194, &format!("{} / 5", p.usadas[lado]), 17, LIGHT);
    for (i, q) in p.pedras[lado].iter().enumerate() {
        let y = 221 + 65 * i as i32;
        let selecionada = ativo
            && q.estado == -1
            && if rival {
                e.lance.is_some_and(|l| l.indice == i)
            } else {
                e.escolha == i
            };
        let livre = q.estado == -1;
        if selecionada {
            t.caixa(x - 3, y - 3, 326, 63, 15, SUN, 256)
        }
        t.caixa(
            x,
            y,
            320,
            57,
            12,
            if selecionada {
                0x255268
            } else if livre {
                0x1a3854
            } else {
                0x10253c
            },
            256,
        );
        if livre {
            crate::pedras::desenhar(
                t,
                q.tipo,
                rival,
                x + 36,
                y + 31,
                17,
                if selecionada { 0.48 * j.tempo } else { -0.43 },
            );
        } else {
            t.centro(x + 36, y + 29, &format!("{:02}", i + 1), 16, LIGHT);
        }
        t.texto(
            x + 73,
            y + 29,
            ["Normal", "Leve", "Pesada", "Com garras"][q.tipo],
            19,
            if livre { WHITE } else { 0x88a4b7 },
        );
        if selecionada {
            t.centro(x + 290, y + 28, ">", 20, SUN)
        } else if !livre {
            let pontos = ["0", "+2", "+1", "−2", "+2"][q.zona];
            t.centro(
                x + 282,
                y + 29,
                if q.estado < 0 { "—" } else { pontos },
                19,
                if q.zona == 3 { 0xff8778 } else { MINT },
            );
        }
    }
    if rival {
        t.texto(x, 583, "PONTUAÇÃO", 16, cor);
        for (linha, (v, txt, c)) in [
            ("+2", "Mãos amarelas", SUN),
            ("+1", "Anel azul", 0x68ceff),
            ("−2", "Círculo vermelho", 0xff8778),
        ]
        .iter()
        .enumerate()
        {
            let y = 617 + 29 * linha as i32;
            t.texto(x, y, v, 19, *c);
            t.texto(x + 49, y, txt, 18, WHITE)
        }
    } else {
        let (titulo, a, b) = match e.etapa {
            Explicar => (
                "Como jogar",
                "X    Ver demonstração",
                "C    Ir direto à partida",
            ),
            Exemplo => (
                "Demonstração",
                "Este lance não vale pontos.",
                "X    Ir direto à partida",
            ),
            Pedras => (
                "Escolha uma pedra",
                "Cima e baixo    Selecionar",
                "X    Confirmar",
            ),
            Mira => (
                "Ajuste a direção",
                "Esquerda e direita    Mirar",
                "X    Medir força       C    Voltar",
            ),
            Potencia => ("Defina a força", "X    Lançar              C    Voltar", ""),
            Deslize => (
                "Pedra em movimento",
                "O placar muda quando",
                "as pedras param.",
            ),
            Rival => ("Vez do rival", "Aguarde o lançamento.", ""),
            Desistir => ("Desistir da partida?", "X    Desistir", "C    Continuar"),
            Placar => (
                "Fim da partida",
                "O empate favorece o rival.",
                "X    Continuar",
            ),
            _ => return,
        };
        t.texto(x, 588, titulo, 22, MINT);
        t.texto(x, 633, a, 18, WHITE);
        t.texto(x, 670, b, 18, WHITE);
        if e.etapa == Potencia {
            t.barra(x, 656, 320, 18, e.forca as f32 / 2900., SUN)
        }
    }
}
pub fn cena(t: &mut Tela, j: &Jogo, atores: &Atores, m: &Mundo) -> bool {
    let Some(e) = &j.pc.curling else { return false };
    if e.etapa == Marcha {
        return false;
    }
    if e.etapa == Peixe {
        let lista = ofertas(j, e.arena);
        let linhas = lista.len().min(7);
        let inicio = e.escolha.saturating_sub(3).min(lista.len() - linhas);
        let altura = 170 + linhas as i32 * 54;
        let y = (720 - altura) / 2;
        t.dim(INK, 122);
        t.painel(381, y, 518, altura);
        let titulo = if e.arena {
            "Escolha um peixe"
        } else {
            "O que vai oferecer?"
        };
        t.texto(420, y + 44, titulo, 29, MINT);
        if lista.len() > linhas {
            t.centro(
                830,
                y + 44,
                &format!("{}/{}", e.escolha + 1, lista.len()),
                18,
                SUN,
            );
        }
        t.texto(420, y + 86, "A partida custa um peixe.", 18, LIGHT);
        for (i, &id) in lista[inicio..inicio + linhas].iter().enumerate() {
            let u = y + 133 + i as i32 * 54;
            let sel = inicio + i == e.escolha;
            t.caixa(
                406,
                u - 23,
                468,
                46,
                10,
                if sel { 0x245267 } else { NAVY },
                256,
            );
            if !e.arena {
                bolsa::icone(t, 434, u, id, 17);
            }
            t.texto(
                if e.arena { 425 } else { 465 },
                u,
                j.itens.nome(id),
                21,
                if sel { SUN } else { WHITE },
            );
            t.centro(
                826,
                u,
                &format!("× {}", bolsa::quantidade(&j.f, id)),
                18,
                LIGHT,
            );
        }
        t.centro(
            640,
            y + altura - 33,
            "X    Entregar             C    Cancelar",
            18,
            WHITE,
        );
        return true;
    }
    let Some(p) = &e.jogo else { return false };
    t.px.fill(INK);
    t.z.fill(0.);
    if let Some(f) = crate::atlas::indice_malha("FRZL17").and_then(|id| m.obter(id)) {
        let map: [usize; 496] =
            std::array::from_fn(|x| (((x as f32 - 247.5) / ZOOM + 192.) * 4.) as usize);
        for y in 0..H {
            let ini = ((((y as f32 + 0.5) / ZOOM + 31.) * 4.) as usize).min(f.h - 1) * f.w;
            for x in 0..496 {
                t.px[y * W + x + 392] = f.pixels[ini + map[x].min(f.w - 1)] & 0xffffff
            }
        }
    }
    for (x, c) in [(390, 0x729dda), (888, 0x729dda)] {
        t.caixa(x, 0, 2, 720, 0, c, 256)
    }
    let inimigo = if e.metal { 149 } else { 57 };
    for (i, id) in [0, inimigo].into_iter().enumerate() {
        let (x, y, _) = projeto(if i == 0 { -400. } else { 400. }, 1400.);
        let ang = if p.vez == i {
            let a = if i == 0 {
                e.angulo
            } else {
                e.lance.map_or(e.angulo, |l| l.angulo)
            };
            rad(a + 1024)
        } else {
            0.
        };
        t.sombra(x, y, 23., 115.);
        let clipe = if p.vez != i {
            None
        } else {
            let frames = e.tempo * 30.;
            match e.etapa {
                Pedras | Explicar => Some((0, frames / 16.)),
                Mira => Some((0, 1.)),
                Potencia => Some((1, frames / 40.)),
                Rival if frames < 12. => Some((0, frames / 12.)),
                // KAR_REL 1928–1A78. A pedra se solta no quarto quadro
                // de #30. Mostrar os três primeiros antes de Deslize.
                Rival if frames >= 33. - 1e-4 => Some((
                    2,
                    (frames - 33.).max(0.) / if id == 149 { 14. } else { 10. },
                )),
                Rival => Some((1, (frames - 12.) / 21.)),
                Deslize | Exemplo if p.movendo && frames < 14. => {
                    Some((2, (frames + 3.) / if id == 149 { 14. } else { 10. }))
                }
                _ => None,
            }
        };
        if let Some((etapa, fase)) = clipe {
            atores.curling(
                id,
                etapa,
                fase.clamp(0., 1.),
                ang,
                x,
                y,
                1.53,
                W,
                H,
                &mut t.px,
                &mut t.z,
            )
        } else {
            atores.desenhar(id, 0, j.tempo, ang, x, y, 1.53, W, H, &mut t.px, &mut t.z)
        }
    }
    if matches!(e.etapa, Mira | Potencia | Rival | Pedras) {
        let (indice, ang) = e
            .lance
            .map_or((e.escolha, e.angulo), |l| (l.indice, l.angulo));
        let (x, z) = p.origem(p.vez, ang);
        let (seno, cosseno) = rad(ang).sin_cos();
        if matches!(e.etapa, Mira | Potencia | Rival) {
            // Quinze marcas de 200 unidades. A linha reflete nas laterais,
            // mas os obstáculos só desviam a pedra durante o deslizamento.
            let mut anterior = (x as f32, z as f32);
            for k in 1..=15 {
                let d = 200. * k as f32;
                let u = 750. - ((x as f32 + cosseno * d + 750.).rem_euclid(3000.) - 1500.).abs();
                let v = z as f32 + seno * d;
                let (xx, yy, _) = projeto(u, v);
                if k == 15 {
                    let (a, b, _) = projeto(anterior.0, anterior.1);
                    let ang = (yy - b).atan2(xx - a);
                    for delta in [-0.60, 0.60] {
                        let (s, c) = (ang + delta).sin_cos();
                        for r in 0..=13 {
                            let (h, v) = ((xx - c * r as f32) as i32, (yy - s * r as f32) as i32);
                            t.caixa(h - 4, v - 4, 8, 8, 4, INK, 238);
                        }
                        for r in 0..=13 {
                            let (h, v) = ((xx - c * r as f32) as i32, (yy - s * r as f32) as i32);
                            t.caixa(h - 2, v - 2, 4, 4, 2, SUN, 256);
                        }
                    }
                    break;
                }
                anterior = (u, v);
                let (x, y) = (xx, yy);
                let (x, y) = (x as i32, y as i32);
                t.caixa(x - 5, y - 5, 10, 10, 5, INK, 162);
                t.caixa(
                    x - 3,
                    y - 3,
                    6,
                    6,
                    3,
                    if p.vez == 0 { SUN } else { 0xff8778 },
                    256,
                );
            }
        }
        let (x, y, r) = projeto(x as f32, z as f32);
        crate::pedras::desenhar(
            t,
            p.pedras[p.vez][indice].tipo,
            p.vez == 1,
            x as i32,
            (y + 13.) as i32,
            r as i32,
            rad(ang),
        );
    }
    let mut pecas: Vec<_> = p
        .pedras
        .iter()
        .enumerate()
        .flat_map(|(l, v)| v.iter().filter(|q| q.estado > 0).map(move |q| (l, q)))
        .collect();
    pecas.sort_by_key(|(_, q)| -q.z);
    for (lado, q) in pecas {
        let (x, y, r) = projeto(q.x as f32, q.z as f32);
        let (u, v, d) = (x.round() as i32, y.round() as i32, r.round() as i32);
        let ang = rad(q.angulo);
        if lado == 2 {
            crate::pedras::desenhar_obstaculo(t, q.tipo, u, v, d, ang)
        } else {
            crate::pedras::desenhar(t, q.tipo, lado == 1, u, v, d, ang)
        }
    }
    for lado in 0..2 {
        painel(t, j, e, atores, lado)
    }
    match e.etapa {
        Explicar => {
            t.painel(420, 265, 440, 181);
            t.centro(640, 299, "Cinco pedras para cada lado", 24, SUN);
            t.centro(
                640,
                346,
                "Passe a faixa amarela e mire nos alvos.",
                18,
                WHITE,
            );
            t.centro(640, 378, "Dá para empurrar as pedras do rival.", 18, WHITE);
            t.centro(640, 411, "Em caso de empate, o rival vence.", 18, LIGHT);
        }
        Placar | Desistir => {
            let titulo = if e.etapa == Desistir {
                "Desistir?"
            } else {
                match p.resultado() {
                    Some(2) => "Partida perfeita!",
                    Some(1) => "Vitória!",
                    _ => "Vitória do rival",
                }
            };
            t.painel(445, 264, 390, 144);
            t.centro(640, 307, titulo, 29, SUN);
            t.centro(
                640,
                364,
                &format!("{}    ×    {}", p.placar[0], p.placar[1]),
                34,
                WHITE,
            )
        }
        Potencia => {
            t.caixa(494, 212, 292, 52, 16, INK, 242);
            t.barra(511, 228, 258, 20, e.forca as f32 / 2900., SUN);
            for i in 1..10 {
                t.caixa(511 + i * 258 / 10, 228, 2, 20, 1, INK, 178)
            }
        }
        _ => {
            t.caixa(499, 20, 282, 44, 14, INK, 230);
            t.centro(640, 42, "Curling Digimon", 22, WHITE)
        }
    }
    true
}

#[cfg(test)]
mod testes_curling {
    use super::*;
    use std::path::Path;
    fn novo() -> Jogo {
        let mut j = Jogo::novo(Path::new("recursos"), Default::default());
        j.f.original = true;
        j.f.jogador = "Diego".into();
        j.f.campanha.sorte = 92821;
        j.f.comida = 0;
        j.f.bolsa = bolsa::vazia();
        j
    }

    fn revanche(j: &mut Jogo, teclas: &[u32]) {
        let mut som = Som::silencioso();
        j.f.campanha.marcar(357);
        assert!(falar(j, 134, 57));
        assert!(j.fala.contains("[X]"));
        for &novas in teclas {
            atualizar(
                j,
                Teclas {
                    novas,
                    ..Default::default()
                },
                1. / 30.,
                &mut som,
            );
        }
    }

    #[test]
    fn enseada_recusa_e_cancelamento_sao_distintos() {
        for botao in [VOLTAR, COMPARAR] {
            for cancelar_lista in [false, true] {
                let mut j = novo();
                assert!(bolsa::receber(&mut j.f, 65, 2));
                let teclas = [OK, OK, botao];
                let inicio = if cancelar_lista { 0 } else { 2 };
                revanche(&mut j, &teclas[inicio..]);
                assert!(j.pc.curling.is_none());
                assert_eq!(j.autor, "Penguinmon");
                assert!(j
                    .fala
                    .contains(if cancelar_lista { "Lago" } else { "graça" }));
                assert!(!crate::original::continuacao(&mut j));
                assert_eq!(bolsa::quantidade(&j.f, 65), 2);
                assert!(!j.f.campanha.recrutou(57));
            }
        }
    }

    #[test]
    fn enseada_sem_oferta_ou_item_errado_nao_debita() {
        for errado in [false, true] {
            let mut j = novo();
            assert!(bolsa::receber(&mut j.f, 118, 1)); // Pedra de Leomon
            if errado {
                assert!(bolsa::receber(&mut j.f, 38, 2));
                assert_eq!(ofertas(&j, false), [38]);
                revanche(&mut j, &[OK, OK, OK]);
            } else {
                assert!(ofertas(&j, false).is_empty());
                revanche(&mut j, &[OK, OK]);
            }
            assert!(j.pc.curling.is_none());
            assert_eq!(j.autor, "Diego");
            assert!(j.fala.contains(if errado { "oferecer" } else { "nada" }));
            assert!(crate::original::continuacao(&mut j));
            assert_eq!(j.autor, "Penguinmon");
            assert!(j.fala.contains("Lago"));
            assert_eq!(bolsa::quantidade(&j.f, 118), 1);
            assert_eq!(bolsa::quantidade(&j.f, 38), if errado { 2 } else { 0 });
        }
    }

    #[test]
    fn enseada_aceita_os_seis_peixes_e_respeita_a_ordem() {
        for id in 62..=67 {
            let mut j = novo();
            assert!(bolsa::receber(&mut j.f, id, 2));
            assert!(bolsa::receber(&mut j.f, 0, 1));
            j.f.ordem_itens = vec![0, 255, id, 0];
            assert_eq!(ofertas(&j, false), [0, id]);
            assert_eq!(ofertas(&j, true), [id]);
            revanche(&mut j, &[OK, OK, BAIXO, OK]);
            assert_eq!(j.pc.curling.as_ref().unwrap().etapa, Entrar);
            assert_eq!(bolsa::quantidade(&j.f, id), 1);
            assert_eq!(bolsa::quantidade(&j.f, 0), 1);
            assert!(!j.f.campanha.recrutou(57));
        }
    }

    #[test]
    fn medalhas_e_premios() {
        let mut j = novo();
        let c = &mut j.f.campanha;
        for e in &dados().encontros {
            if e.flag != 257 {
                c.marcar(e.flag);
            }
        }
        assert_eq!(c.prosperidade(), 99);
        encerrar(&mut j, false, false, 2);
        assert_eq!(j.f.campanha.prosperidade(), 99);
        assert!(j.f.campanha.medalhas().any(|(id, _)| id == 8));
        for id in [255, 57, 0, 57, 255] {
            assert_eq!(j.f.campanha.proxima_fala().unwrap().0, id);
            assert!(!j.f.campanha.recrutou(57));
        }
        assert!(!j.f.campanha.interlocutor_presente());
        assert!(j.f.campanha.proxima_fala().is_none());
        assert_eq!(j.f.campanha.prosperidade(), 100);
        assert_eq!(j.f.campanha.medalhas().count(), 1);
        let c = &mut j.f.campanha;
        for n in &dados().noticias {
            c.marcar(n.flag);
        }
        c.marcar(354);
        for _ in 0..2 {
            c.interagir(205, 117);
        }
        assert_eq!(c.nivel_treinador(), 1);
        assert_eq!(c.medalhas().count(), 2);
        for m in [true, false] {
            let mut v = vec![];
            for n in 0..50 {
                v.push(premio(m, n));
            }
            assert_eq!(v[0], if m { 103 } else { 85 });
            assert_eq!(v[49], if m { 40 } else { 5 });
            assert_eq!(
                v.iter().filter(|&&i| i == 11).count(),
                if m { 10 } else { 5 }
            );
        }
    }
    #[test]
    fn premio_unico_mesmo_sem_espaco() {
        let mut j = novo();
        j.f.campanha.marcar(257);
        for i in 20..30 {
            assert!(bolsa::receber(&mut j.f, i, 1));
        }
        encerrar(&mut j, true, true, 1);
        let item = j.f.campanha.premio_curling.unwrap();
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        assert_eq!(bolsa::quantidade(&j.f, item), 0);
        assert!(bolsa::mudar(&mut j.f, 20, -1));
        assert!(falar(&mut j, 235, 149));
        assert_eq!(bolsa::quantidade(&j.f, item), 1);
        assert!(j.f.campanha.premio_curling.is_none());
        entregar(&mut j);
        assert_eq!(bolsa::quantidade(&j.f, item), 1);
        assert_eq!(j.f.campanha.prosperidade(), 1);
    }
    #[test]
    fn fachada_curling_e_entrada_nas_quatro_pracas() {
        let dir = Path::new("recursos");
        let ilha = Ilha::nova(dir);
        let a = ilha.area(184).unwrap();
        let base = ilha.area(180).unwrap();
        let mut c = Campanha::default();
        c.marcar(205);
        let mut pontos = vec![];
        for col in 50..100 {
            for lin in 65..100 {
                let p = a.projetar(col as f32 + 0.5, lin as f32 + 0.5);
                if !base.livre(p.0, p.1) {
                    continue;
                }
                assert_eq!(parede(Some(a), p), !a.livre(p.0, p.1));
                if a.celula(p.0, p.1) == 57 {
                    assert_eq!(porta(&c, base, &ilha, p).unwrap().destino, 208);
                    pontos.push(p)
                }
            }
        }
        assert_eq!(pontos.len(), 15);
        assert!(base.livre(RETORNO.0, RETORNO.1) && !parede(Some(a), RETORNO));
        pontos.push(RETORNO);
        let m = Mundo::novo(dir);
        for i in 0..4 {
            let sup = m
                .obter(crate::paisagem::praca_arena(i & 1 == 1, i & 2 == 2))
                .expect("A fachada precisa estar instalada");
            assert_eq!((sup.w, sup.h), (3072, 2560));
            for &(x, y) in &pontos {
                let k = (x * 4.) as usize + ((y - 18.) * 4.) as usize * sup.w;
                assert!(
                    sup.altura[k] < 35,
                    "variante {i}, ponto ({x},{y}), altura {}",
                    sup.altura[k]
                );
                assert_ne!(sup.pixels[k], 0);
            }
        }
    }
    #[test]
    fn rivais_e_portas() {
        let ilha = Ilha::nova(Path::new("recursos"));
        let mut c = Campanha::default();
        let porta_praca = |c: &Campanha| {
            porta(c, ilha.area(180).unwrap(), &ilha, (605., 570.)).map(|p| p.destino)
        };
        assert_eq!(porta_praca(&c), None);
        c.marcar(205);
        assert_eq!(porta_praca(&c), Some(208));
        assert!(porta(&c, ilha.area(208).unwrap(), &ilha, (151., 208.)).is_none());
        c.marcar(50);
        c.marcar(257);
        assert_eq!(porta_praca(&c), Some(223));
        assert_eq!(
            porta(&c, ilha.area(235).unwrap(), &ilha, (287., 152.))
                .unwrap()
                .destino,
            223
        );
        for f in [false, true] {
            if f {
                c.marcar(227);
            }
            let mut aparicoes = 0;
            // As sementes 8..16 produzem exatamente os oito resultados
            // 0..7 do sorteio da visita. Amostras aleatórias não garantem
            // uma frequência exata num número pequeno de lançamentos.
            for i in 8..16 {
                c.local = None;
                c.sorte = i;
                let mut ns = Vec::new();
                c.povoar_hora(235, 9, &mut ns);
                assert_eq!(c.sorte % 8, i - 8);
                assert_eq!(ns.len(), 1);
                if ns[0].id == 149 {
                    aparicoes += 1
                }
                let id = ns[0].id;
                c.sortear();
                c.povoar_hora(235, 9, &mut ns);
                assert_eq!(ns[0].id, id)
            }
            assert_eq!(aparicoes, if f { 1 } else { 0 });
        }
    }
    #[test]
    fn desenho_pista() {
        let dir = Path::new("recursos");
        let mut j = novo();
        let mut s = Som::silencioso();
        assert!(falar(&mut j, 134, 57));
        for _ in 0..7 {
            atualizar(
                &mut j,
                Teclas {
                    novas: OK,
                    ..Default::default()
                },
                1. / 30.,
                &mut s,
            )
        }
        let mut t = Tela::nova();
        let a = Atores::carregar(dir);
        let m = Mundo::novo(dir);
        let ev = j.pc.curling.as_mut().unwrap();
        assert_eq!(ev.etapa, Marcha);
        for _ in 0..45 {
            atualizar(&mut j, Teclas::default(), 1. / 30., &mut s);
        }
        let ev = j.pc.curling.as_mut().unwrap();
        assert_eq!(ev.etapa, Explicar);
        ev.comecar();
        ev.etapa = Mira;
        ev.angulo = -941;
        assert!(cena(&mut t, &j, &a, &m));
        let (x, y, r) = projeto(0., -1718.);
        assert!((x - 640.).abs() < 1. && (y - 535.).abs() < 2. && r > 14.);
        assert!(t.px[360 * W + 640] != INK);
    }
}

// Partida completa por entradas. A mesma função atende o percurso do executável
// e o teste local. O ensaio nunca altera o placar nem reposiciona uma peça.
pub fn ensaiar(
    j: &mut Jogo,
    m: &Mundo,
    a: &Atores,
    t: &mut Tela,
    s: &mut Som,
    dst: &std::path::Path,
    modo: u8,
) {
    let passo = |j: &mut Jogo, s: &mut Som, b| {
        j.atualizar(
            Teclas {
                novas: b,
                pressionadas: b,
                ..Default::default()
            },
            1. / 30.,
            s,
            m,
        )
    };
    let foto = |j: &Jogo, t: &mut Tela, nome: &str| {
        assert!(cena(t, j, a, m));
        t.salvar(&dst.join(format!("classico-{nome}.png")));
    };
    let estado = |j: &Jogo| j.pc.curling.as_ref().unwrap().etapa;
    if modo == 0 {
        assert_eq!(estado(j), Marcha);
        for _ in 0..45 {
            passo(j, s, 0);
        }
    }
    assert_eq!(estado(j), Explicar);
    if modo == 0 {
        passo(j, s, OK);
        assert_eq!(estado(j), Exemplo);
        for _ in 0..230 {
            passo(j, s, 0)
        }
    } else {
        passo(j, s, COMPARAR);
    }
    assert_eq!(estado(j), Pedras);
    let tempo = j.f.minutos;
    for (i, (d, f)) in [(3, 19), (4, 15), (12, 12), (7, 22), (12, 15)]
        .into_iter()
        .enumerate()
    {
        let p = j.pc.curling.as_ref().unwrap().pista();
        assert_eq!(p.usadas[0], i);
        let (d, f) = match modo {
            0 => (0, 1),
            1 => (d, f),
            _ => (13, [15, 12, 18, 15][p.pedras[0][i].tipo]),
        };
        passo(j, s, OK);
        assert_eq!(estado(j), Mira);
        for _ in 0..d {
            passo(j, s, DIR)
        }
        if modo == 1 && i == 2 {
            foto(j, t, "curling-mira")
        }
        passo(j, s, OK);
        assert_eq!(estado(j), Potencia);
        for _ in 0..f {
            passo(j, s, 0)
        }
        if modo == 1 && i == 3 {
            foto(j, t, "curling-forca")
        }
        passo(j, s, OK);
        assert_eq!(estado(j), Deslize);
        for k in 0..850 {
            passo(j, s, 0);
            if modo == 1 && i == 1 && k == 4 {
                foto(j, t, "curling-lance")
            }
            if matches!(estado(j), Placar | Pedras) {
                break;
            }
        }
        if i < 4 {
            assert_eq!(estado(j), Pedras)
        }
    }
    assert_eq!(j.f.minutos, tempo);
    assert_eq!(estado(j), Placar);
    let p = j.pc.curling.as_ref().unwrap().pista();
    assert_eq!(p.usadas, [5, 5]);
    match modo {
        0 => assert_eq!(p.resultado(), Some(0)),
        1 => {
            assert_eq!(p.placar, [10, -1]);
            foto(j, t, "curling-perfeito")
        }
        _ => assert_eq!(p.placar, [5, 2]),
    }
    passo(j, s, OK);
    assert!(j.pc.curling.is_none())
}
