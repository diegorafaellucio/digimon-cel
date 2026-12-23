//! Restaurante da praça. MAPHEAD escolhe o plantão quando se entra
//! na sala. A confirmação do prato é o único ponto que altera a ficha.
use super::{Campanha, Npc};
use crate::{
    cardapio, cozinheiros,
    ilha::{Area, Ilha, Saida},
    janela::*,
    jogo::{Jogo, Modo},
    som::Som,
    tela::*,
};

pub const RETORNO: (f32, f32) = (565.110, 187.689);

pub fn parede(piso: Option<&Area>, p: (f32, f32)) -> bool {
    piso.is_some_and(|a| {
        a.grade(p.0, p.1).is_some_and(|(x, y)| x >= 60. && y < 40.) && !a.livre(p.0, p.1)
    })
}

pub fn porta(c: &Campanha, a: &Area, ilha: &Ilha, p: (f32, f32)) -> Option<Saida> {
    match a.id {
        180 if c.restaurante() && ilha.area(182)?.celula(p.0, p.1) == 55 => {
            let destino = if c.flags.contains(&241) { 215 } else { 214 };
            let s = ilha.area(182)?.saidas.iter().find(|s| s.gatilho == 55)?;
            Some(Saida {
                x: p.0,
                y: p.1,
                destino,
                gatilho: 55,
                chegada: s.chegada,
            })
        }
        214 | 215 => {
            let s = a.saida(p.0, p.1)?;
            (s.gatilho == 51).then_some(Saida { destino: 180, ..s })
        }
        _ => None,
    }
}
impl Campanha {
    pub fn cozinheiro(&self) -> Option<u32> {
        self.chef
    }
    pub(super) fn salao(&mut self, area: usize, ns: &mut Vec<Npc>) {
        if !matches!(area, 214 | 215) {
            return;
        }
        if self.chef.is_none() && self.restaurante() {
            let s = self.sorte;
            self.sortear();
            self.chef =
                cozinheiros::turno(self.hora * 60, s, self.sorte, |f| self.flags.contains(&f));
        }
        cozinheiros::elenco(area, self.chef, ns);
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Etapa {
    BoasVindas,
    Escolha,
    Confirmar,
}
pub struct Pedido {
    id: u32,
    opcao: usize,
    etapa: Etapa,
}
pub fn atender(j: &mut Jogo) {
    let Some(id) = j.f.campanha.chef else { return };
    if cardapio::pratos(id).is_empty() {
        return;
    }
    j.pc.resposta = None;
    let novo = cozinheiros::boas_vindas(id).is_some_and(|f| j.f.campanha.marcar(f));
    let fala = match id {
        133 => "Hoje eu cuido do fogo! O que vai querer?",
        132 => "Tanto tempo procurando comida e agora sou eu que preparo os pratos!",
        144 => "Bem-vindo! Deixe a refeição do seu parceiro comigo.",
        145 => "Quer provar uma das minhas sobremesas geladas?",
        _ => "O que vai pedir hoje?",
    };
    j.dizer(&j.nome(id).to_owned(), fala);
    j.pc.pedido = Some(Pedido {
        id,
        opcao: 0,
        etapa: if novo {
            Etapa::BoasVindas
        } else {
            Etapa::Escolha
        },
    });
}

fn servir(j: &mut Jogo, p: &Pedido, s: &mut Som) {
    let prato = &cardapio::pratos(p.id)[p.opcao];
    let nome = j.nome(p.id).to_owned();
    match prato.pedir(j.f.dinheiro, j.f.pede_comida(), j.f.campanha.sorte) {
        Err(aviso) => {
            s.efeito(1);
            j.dizer(&nome, aviso)
        }
        Ok(e) => {
            if p.id == 174 {
                j.f.campanha.sortear()
            }
            let antes = j.f.criacao.atributos;
            j.f.dinheiro -= prato.bits;
            j.f.servir(&e);
            let valores = ["PV", "PM", "ATQ", "DEF", "VEL", "INT"]
                .into_iter()
                .enumerate()
                .filter_map(|(i, sigla)| {
                    let n = j.f.criacao.atributos[i] - antes[i];
                    (n != 0).then(|| format!("{sigla} {n:+}"))
                })
                .collect::<Vec<_>>()
                .join("   ");
            s.efeito(2);
            j.dizer(
                &nome,
                &format!("{} comeu {}. {}", j.f.parceiro, prato.nome, valores),
            )
        }
    }
}

const TOPO: i32 = 222;
const LINHA: i32 = 72;
pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) {
    let Some(mut p) = j.pc.pedido.take() else {
        return;
    };
    let cancelar = k.nova(VOLTAR | COMPARAR);
    let confirmar = k.nova(OK | CLICK);
    if cancelar {
        s.efeito(1);
        if p.etapa == Etapa::Confirmar {
            p.etapa = Etapa::Escolha
        } else {
            j.modo = Modo::Atlas;
            return;
        }
    } else {
        match p.etapa {
            Etapa::BoasVindas if confirmar => {
                p.etapa = Etapa::Escolha;
                s.efeito(1);
            }
            Etapa::Escolha => {
                let n = cardapio::pratos(p.id).len();
                if k.nova(CIMA | BAIXO) {
                    p.opcao = (p.opcao + if k.nova(CIMA) { n - 1 } else { 1 }) % n;
                    s.efeito(0)
                }
                let (x, y) = k.mouse;
                let clique = k.nova(CLICK)
                    && (66..512).contains(&x)
                    && (TOPO..TOPO + LINHA * n as i32).contains(&y);
                if clique {
                    p.opcao = ((y - TOPO) / LINHA) as usize
                }
                if k.nova(OK) || clique {
                    p.etapa = Etapa::Confirmar;
                    s.efeito(1)
                }
            }
            Etapa::Confirmar
                if k.nova(OK)
                    || (k.nova(CLICK)
                        && (66..300).contains(&k.mouse.0)
                        && (505..568).contains(&k.mouse.1)) =>
            {
                servir(j, &p, s);
                return;
            }
            _ => {}
        }
    }
    j.pc.pedido = Some(p)
}

fn tigela(t: &mut Tela, x: f32, y: f32) {
    let mut p = crate::icones::Paint {
        tela: t,
        x,
        y,
        s: 1.,
    };
    for i in [-9., 0., 9.] {
        p.line(i, -15., i - 2., -20., 2.4, WHITE);
        p.line(i - 2., -20., i + 1., -25., 2.4, WHITE);
    }
    p.ellipse(0., 21., 14., 4., 0x042031);
    p.ellipse(0., 18., 12., 4., 0xffce58);
    p.ellipse(0., 1., 26., 20., INK);
    p.ellipse(0., 0., 24., 18., 0xe34e3d);
    p.ellipse(-3., 0., 20., 15., 0xff8550);
    p.ellipse(0., -2., 26., 11., 0xb73332);
    p.ellipse(0., -4., 27., 11., WHITE);
    p.ellipse(0., -4., 23., 8., 0x913826);
    p.ellipse(0., -2., 21., 6., 0xffb83c);
    p.ellipse(7., -3., 8., 5., WHITE);
    p.dot(7., -3., 3.3, 0xff8822);
    for (u, v) in [(-14., -3.), (-7., -5.), (-5., 0.)] {
        p.ellipse(u, v, 3.4, 2.3, 0x458747);
    }
    p.line(-14., 9., -8., 12., 2.6, 0xffe4a8);
}

pub fn painel(t: &mut Tela, j: &Jogo) -> bool {
    let Some(p) = j.pc.pedido.as_ref() else {
        return false;
    };
    if p.etapa == Etapa::BoasVindas {
        return false;
    }
    let menu = cardapio::pratos(p.id);
    let prato = &menu[p.opcao];
    let confirma = p.etapa == Etapa::Confirmar;
    t.painel(40, 94, 494, 506);
    tigela(t, 97., 153.);
    t.texto(140, 136, "Cardápio", 31, WHITE);
    t.texto(140, 172, j.nome(p.id), 19, MINT);
    t.caixa(346, 132, 158, 42, 15, 0x213d53, 256);
    t.centro(425, 153, &format!("{} Bits", j.f.dinheiro), 19, SUN);
    t.caixa(68, 201, 438, 2, 0, 0x335369, 256);
    for (i, item) in menu.iter().enumerate() {
        let y = TOPO + LINHA * i as i32;
        let sel = i == p.opcao;
        let cor = if sel { SUN } else { LIGHT };
        if sel {
            t.caixa(63, y - 3, 448, 68, 16, SUN, 256)
        }
        t.caixa(66, y, 442, 62, 13, if sel { 0x205160 } else { NAVY }, 256);
        t.caixa(
            81,
            y + 16,
            30,
            30,
            15,
            if sel { SUN } else { 0x29465e },
            256,
        );
        t.centro(
            96,
            y + 31,
            &(i + 1).to_string(),
            17,
            if sel { INK } else { LIGHT },
        );
        t.texto(125, y + 31, item.nome, 20, if sel { WHITE } else { LIGHT });
        t.centro(
            448,
            y + 31,
            &format!("{} B", item.bits),
            18,
            if j.f.dinheiro < item.bits {
                0xff957c
            } else {
                cor
            },
        );
    }
    let info = if confirma {
        format!("Pedir {}?", prato.nome)
    } else if prato.variacoes().len() > 1 {
        "O efeito deste prato é uma surpresa.".into()
    } else {
        let e = prato.variacoes()[0];
        let mut partes = vec![format!("Peso +{} kg", e.peso)];
        for (n, v) in ["PV", "PM", "ATQ", "DEF", "VEL", "INT"]
            .into_iter()
            .zip(e.ganhos)
        {
            if v != 0 {
                partes.push(format!("{n} {v:+}"))
            }
        }
        partes.join("    ")
    };
    t.centro(287, 467, &info, 19, if confirma { SUN } else { MINT });
    t.caixa(68, 504, 438, 2, 0, 0x335369, 256);
    t.caixa(70, 531, 32, 32, 9, if confirma { SUN } else { MINT }, 256);
    t.centro(86, 547, "X", 17, INK);
    t.texto(
        113,
        547,
        if confirma { "Confirmar" } else { "Escolher" },
        19,
        WHITE,
    );
    t.caixa(319, 531, 32, 32, 9, LIGHT, 256);
    t.centro(335, 547, "C", 17, INK);
    t.texto(
        363,
        547,
        if confirma { "Voltar" } else { "Sair" },
        19,
        WHITE,
    );
    true
}
