//! Trocas do salão de ShogunGekomon. Os valores são os do disco USA,
//! já presentes em campanha.json (SLUS 8012ffd8 e 801269f4).
use super::{
    balcao_lago,
    comercio::carta,
    dados,
    EventoLago::{self, Entregar, Fora, Merito, Premios},
};
use crate::{
    bolsa,
    icones::Paint,
    janela::*,
    jogo::{Jogo, Modo},
    tela::*,
};

const LIMITE: u32 = 9_999;
const LINHAS: usize = 5;
const VARA: u8 = 117;
const CORAL: u32 = 0xff998f;
const VERDE: u32 = 0x194959;

pub(super) fn aberto(e: EventoLago) -> bool {
    matches!(e, Merito | Entregar | Premios)
}

fn premios() -> &'static [(u8, u32)] {
    &dados().lago.premios
}

// SLUS 80107200 percorre as cartas 1..64, sem os retratos especiais.
// O menu do PC só lista linhas preenchidas, na mesma ordem.
fn total(j: &Jogo) -> usize {
    match j.pc.lago {
        Entregar => j.f.campanha.album.ofertas_lago().len(),
        Premios => premios().len(),
        _ => 2,
    }
}

fn oferecer(j: &mut Jogo) {
    let c = &mut j.f.campanha;
    let Some(&(i, nome, valor, _)) = c.album.ofertas_lago().get(j.escolha) else {
        return;
    };
    // SHOP_REL.BIN 6848..68ac: uma carta, crédito saturado em 9999.
    // Evitamos desperdiçar uma cópia quando nenhum ponto entraria.
    let ganho = valor.min(LIMITE.saturating_sub(c.merito));
    if ganho == 0 {
        j.fala = "Você já tem 9.999 pontos. Escolha um prêmio antes de entregar outra carta.".into();
    } else if c.album.dar_carta(i) {
        c.merito += ganho;
        j.fala = if ganho < valor {
            format!(
                "Recebi {nome}! Você ganhou {} e atingiu o limite de 9.999.",
                pontos(ganho)
            )
        } else {
            format!("Recebi {nome}! Você ganhou {}.", pontos(ganho))
        };
        j.escolha = j.escolha.min(c.album.ofertas_lago().len());
    }
}

fn impedimento(j: &Jogo, id: u8, preco: u32) -> Option<&'static str> {
    if id == VARA && j.f.campanha.vara() == Some(1) {
        Some("Você já tem a Vara incrível.")
    } else if j.f.campanha.merito < preco {
        Some("Você ainda não tem pontos suficientes.")
    } else if !bolsa::cabe_uma(&j.f, id) {
        Some("Abra espaço na mochila para receber o prêmio.")
    } else {
        None
    }
}

fn resgatar(j: &mut Jogo) {
    let Some(&(id, preco)) = premios().get(j.escolha) else {
        return;
    };
    if let Some(msg) = impedimento(j, id, preco) {
        j.fala = msg.into();
        return;
    }
    // A loja exige a vaga mesmo para o item 117. Como o roteiro
    // DG.SCN 141/81 o retira e ativa 46, equipamos a vara diretamente.
    if id == VARA {
        j.f.campanha.marcar(46);
    } else if !bolsa::receber(&mut j.f, id, 1) {
        j.fala = "Mochila cheia. Você conservou seus pontos.".into();
        return;
    }
    j.f.campanha.merito -= preco;
    j.fala = format!("Você recebeu {} por {}!", j.itens.nome(id), pontos(preco));
}

fn inicio(sel: usize, n: usize) -> usize {
    sel.min(n.saturating_sub(1)) / LINHAS * LINHAS
}

fn clique(j: &mut Jogo, n: usize, (x, y): (i32, i32)) -> bool {
    if (909..1134).contains(&x) && (421..464).contains(&y) {
        j.escolha = n;
        return true;
    }
    if j.pc.lago == Merito {
        if !(118..404).contains(&y) {
            return false;
        }
        j.escolha = match x {
            146..=632 => 0,
            647..=1133 => 1,
            _ => return false,
        };
        return true;
    }
    let ini = inicio(j.escolha, n);
    if (421..464).contains(&y) {
        match x {
            146..=195 if ini > 0 => j.escolha = ini - LINHAS,
            560..=609 if ini + LINHAS < n => j.escolha = ini + LINHAS,
            647..=891 if j.escolha < n => return true,
            _ => {}
        }
        return false;
    }
    if !(146..610).contains(&x) || !(118..408).contains(&y) || (y - 118) % 58 >= 54 {
        return false;
    }
    let alvo = ini + ((y - 118) / 58) as usize;
    if alvo >= n {
        return false;
    }
    j.escolha = alvo;
    true
}

pub(super) fn avancar(j: &mut Jogo, k: Teclas) -> bool {
    let n = total(j);
    j.escolha = j.escolha.min(n);
    if k.nova(CIMA | ESQ | BAIXO | DIR) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { n } else { 1 }) % (n + 1);
        return true;
    }
    if k.nova(CLICK) {
        if !clique(j, n, k.mouse) {
            return true;
        }
    } else if !k.nova(OK | VOLTAR | COMPARAR) {
        return true;
    }
    j.pc.resposta = None;
    if k.nova(VOLTAR | COMPARAR) || j.escolha == n {
        if j.pc.lago == Merito {
            j.pc.lago = Fora;
            j.escolha = 0;
            j.modo = Modo::Atlas;
        } else {
            balcao_lago(j);
        }
        return true;
    }
    match j.pc.lago {
        Merito => {
            j.pc.lago = if j.escolha == 0 { Entregar } else { Premios };
            j.escolha = 0;
            j.fala = if j.pc.lago == Premios {
                "Qual prêmio deseja?"
            } else if total(j) == 0 {
                "Guarde suas cartas especiais. Volte quando tiver outras para trocar!"
            } else {
                "Escolha a carta que deseja entregar. Recebo uma cópia por vez."
            }
            .into();
        }
        Entregar => oferecer(j),
        Premios => resgatar(j),
        _ => {}
    }
    true
}

fn pontos(n: u32) -> String {
    if n == 1 {
        "1 ponto".into()
    } else {
        format!("{n} pontos")
    }
}

fn numero(n: u32) -> String {
    if n >= 1000 {
        format!("{}.{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}

fn pincel(t: &mut Tela, x: i32, y: i32, s: f32) -> Paint<'_> {
    Paint {
        tela: t,
        x: x as f32,
        y: y as f32,
        s,
    }
}

fn moeda(t: &mut Tela, x: i32, y: i32) {
    let mut p = pincel(t, x, y, 1.);
    p.dot(0., 2., 22., INK);
    p.dot(0., 2., 20., 0xb46126);
    p.dot(0., -1., 20., SUN);
    p.dot(0., -1., 16., 0xc9792b);
    p.dot(0., 0., 15., 0xffaa2e);
    p.line(-1., -12., -9., 0., 3.8, WHITE);
    p.line(-9., 0., 0., 10., 3.8, SUN);
    p.line(0., 10., 9., -1., 3.8, SUN);
    p.line(9., -1., -1., -12., 3.8, WHITE);
    p.star(-14., -13., 5.);
}

// O pequeno selo em forma de sapo identifica o balcão também nas subpáginas.
fn selo(t: &mut Tela) {
    let mut p = pincel(t, 184, 73, 1.);
    p.ellipse(0., 12., 33., 18., 0x164442);
    p.ellipse(0., 9., 32., 18., 0x4eb575);
    p.ellipse(0., 7., 31., 17., 0x99e96b);
    p.ellipse(0., 14., 21., 10., 0xffecad);
    for d in [-1., 1.] {
        let x = d * 16.;
        p.dot(x, -5., 14., 0x4eb575);
        p.dot(x, -6., 13., 0x99e96b);
        p.dot(x, -6., 10., INK);
        p.dot(x, -6., 8., WHITE);
        p.dot(x, -6., 5., INK);
        p.dot(x - 2., -8., 2., WHITE);
        p.ellipse(d * 21., 9., 5., 3., 0xff9179);
        p.line(0., 12., d * 9., 9., 2.5, INK);
    }
    p.line(-7., -14., -9., -23., 4., SUN);
    p.line(7., -14., 9., -23., 4., SUN);
    p.line(0., -13., 0., -27., 5., SUN);
    p.line(-6., -16., 6., -16., 6., SUN);
    p.line(-6., -13., 6., -13., 2., 0xf09429);
    p.dot(0., -17., 2.8, 0xf95552);
}

fn vara(p: &mut Paint<'_>) {
    // Ponteira flexível, linha de náilon, passadores, boia e carretilha.
    p.line(24., -26., 28., 22., 1.7, 0xc9fff7);
    p.line(28., 21., 24., 27., 2., WHITE);
    p.line(24., 27., 20., 24., 2., WHITE);
    p.line(26., -1., 28., 16., 3., INK);
    p.ellipse(27., 8., 7.8, 10., INK);
    p.ellipse(27., 8., 6., 8., WHITE);
    p.ellipse(27., 5., 6., 5., 0xfe5142);
    p.dot(25., 3., 1.7, WHITE);
    for (g, c) in [(3., INK), (0., 0xfaa641)] {
        p.line(-32., 31., -8., -3., 8. + g, c);
        p.line(-8., -3., 8., -20., 6. + g, c);
        p.line(8., -20., 24., -26., 3. + g, c);
    }
    p.line(-30., 25., -10., -5., 1.8, 0xffefb0);
    p.line(-9., -5., 7., -21., 1.7, 0xffefb0);
    for (x, y) in [(-10., 0.), (2., -13.), (14., -22.), (24., -26.)] {
        p.dot(x + 1., y + 2., 3.2, INK);
        p.dot(x + 1., y + 2., 1.6, MINT);
    }
    p.line(-31., 30., -20., 14., 9., 0x9e4742);
    p.line(-32., 28., -21., 12., 2., 0xfc8671);
    p.line(-35., 28., -29., 33., 4., SUN);
    p.line(-23., 10., -16., 15., 4., SUN);
    p.dot(-10., 14., 10., INK);
    p.dot(-10., 14., 8., 0x6098a7);
    p.dot(-10., 14., 5., 0x283e60);
    p.line(-10., 14., 0., 21., 3., SUN);
    p.dot(0., 21., 3., 0xfd7150);
    p.star(6., -24., 4.);
}

fn ilustrar(t: &mut Tela, x: i32, y: i32, id: u8, r: i32) {
    if !matches!(id, 84 | 91 | 93 | 94 | 96 | VARA) {
        return bolsa::icone(t, x, y, id, r);
    }
    let mut p = pincel(t, x, y, r as f32 / 40.);
    match id {
        VARA => vara(&mut p),
        84 => {
            let cores = [0xf36375, 0xff973d, SUN, 0x88ea8c, 0x53c6fc, 0xc69ffc];
            for (k, &cor) in cores.iter().enumerate() {
                let a = k as f32;
                let (u, v) = (-19. + a * 5.2, 20. - a * 10.);
                let r = 18. - a * 2.6;
                p.line(u, v, u + 12. - a * 1.6, v + 3., r * 2. + 3., INK);
                p.line(u, v - 1., u + 12. - a * 1.6, v + 2., r * 2., cor);
                p.dot(u - 0.57 * r, v - 0.48 * r, 0.2 * r, WHITE);
            }
            p.star(16., -24., 6.);
        }
        91 => {
            p.line(-3., -27., 5., -27., 21., INK);
            p.line(-3., -27., 5., -27., 16., 0xd98855);
            p.line(1., -20., 1., -5., 23., 0xd7fffb);
            p.dot(1., 9., 29., INK);
            p.dot(1., 9., 26., WHITE);
            p.dot(1., 9., 23., 0x4895ea);
            p.ellipse(1., 1., 20., 13., 0x73e0fb);
            p.ellipse(1., -3., 19., 6., 0xd7fffb);
            p.line(-12., -19., 14., -19., 6., 0x83bed8);
            p.line(-12., -21., 14., -21., 3., WHITE);
            p.dot(-13., 4., 5., WHITE);
            p.dot(-15., 13., 2., WHITE);
            p.star(9., 15., 6.);
        }
        93 => {
            p.line(-16., 29., 16., 29., 12., 0xfb8a56);
            for k in -3..=3 {
                let a = k as f32 * 0.34;
                let (u, v) = (34. * a.sin(), 12. - 38. * a.cos());
                p.line(0., 30., u, v, 18., 0x832c46);
                p.line(0., 26., u, v, 14., 0xfa545c);
                p.line(0., 25., u - 1., v - 3., 5., 0xff9a72);
                p.dot(u - 2., v - 3., 2.5, 0xffefbd);
            }
            p.dot(0., 27., 6., SUN);
        }
        94 | 96 => {
            let gelo = id == 96;
            let (cor, luz, esc) = if gelo {
                (0x42d7fc, 0xdaffff, 0x3976dd)
            } else {
                (0x66e598, 0xd2ff96, 0x258793)
            };
            // Facetas curvas de uma escama ou retas de um cristal.
            for k in -33..=33 {
                let v = k as f32;
                let r = if gelo {
                    22. * (1. - v.abs() / 34.).min(0.64) * 1.55
                } else {
                    24. * (1. - (v / 34.).powi(2)).sqrt() * (1. + v * 0.009)
                };
                p.line(-r, v, r, v, 3.8, INK);
            }
            for k in -33..=33 {
                let v = k as f32;
                let r = if gelo {
                    22. * (1. - v.abs() / 34.).min(0.64) * 1.55
                } else {
                    24. * (1. - (v / 34.).powi(2)).sqrt() * (1. + v * 0.009)
                };
                p.line(-r, v, r, v, 1.35, esc);
                p.line(-r, v, r * 0.43, v, 1.35, cor);
                p.line(-r * 0.8, v, -r * 0.53, v, 1.35, luz);
            }
            if gelo {
                for d in [-1., 1.] {
                    p.line(0., -6., 20. * d, -13., 1.7, luz);
                }
                p.line(0., -6., 0., 30., 2., luz);
            } else {
                for v in [0., 10., 20.] {
                    for d in [-1., 1.] {
                        p.line(0., v + 7., 16. * d, v, 3., esc);
                    }
                }
            }
            p.star(-9., -12., 6.);
        }
        _ => {}
    }
}

fn cabecalho(t: &mut Tela, j: &Jogo) {
    t.painel(126, 27, 1028, 456);
    selo(t);
    let titulo = match j.pc.lago {
        Entregar => "Oferecer cartas",
        Premios => "Trocar pontos",
        _ => "Mérito do pântano",
    };
    t.texto(235, 73, titulo, 33, WHITE);
    t.caixa(818, 47, 315, 52, 26, 0x27475a, 256);
    t.caixa(820, 49, 311, 48, 24, NAVY, 256);
    moeda(t, 851, 73);
    t.texto(889, 73, "Saldo", 19, LIGHT);
    t.centro(993, 73, &numero(j.f.campanha.merito), 25, SUN);
    t.texto(1044, 73, "/ 9.999", 17, LIGHT);
}

fn aquario(t: &mut Tela, x: i32, y: i32, verdinho: bool) {
    let mut p = pincel(t, x, y, 1.);
    let base = if verdinho { 0x266773 } else { 0x294c78 };
    p.dot(0., 0., 81., base);
    p.dot(0., 0., 73., lerp(base, WHITE, 12));
    for (u, v, r) in [
        (-123., 20., 9.),
        (-103., -36., 6.),
        (99., -50., 10.),
        (127., 17., 5.),
        (-85., 41., 4.),
        (87., 24., 3.),
    ] {
        p.dot(u, v, r, 0x4c9dae);
        p.dot(u, v, r - 1.5, base);
        p.dot(u - r * 0.33, v - r * 0.5, r * 0.22, 0xc3f4ff);
    }
    p.star(-141., -12., 6.);
    p.star(112., 40., 6.);
    p.star(128., -28., 4.);
}

fn moldura(t: &mut Tela, i: usize, x: i32, y: i32, w: i32, c: u32) {
    let h = w * 6 / 5;
    t.caixa(x - 5, y - 3, w + 10, h + 11, 7, INK, 225);
    t.caixa(x - 3, y - 3, w + 6, h + 6, 6, c, 256);
    carta(t, i, x as usize, y as usize, w as usize);
}

fn inicio_balcao(t: &mut Tela, j: &Jogo) {
    let ofertas = j.f.campanha.album.ofertas_lago();
    let qtd: u32 = ofertas.iter().map(|o| u32::from(o.3)).sum();
    let valor: u32 = ofertas.iter().map(|o| o.2 * u32::from(o.3)).sum();
    for (i, x) in [(0, 146), (1, 647)] {
        let sel = j.escolha == i;
        let cor = if sel { SUN } else { 0x305670 };
        let fundo = if i == 0 { VERDE } else { 0x183754 };
        let cx = x + 243;
        t.caixa(x, 118, 487, 286, 18, cor, 256);
        t.caixa(x + 4, 122, 479, 278, 15, fundo, 256);
        aquario(t, cx, 212, i == 0);
        let (titulo, legenda) = if i == 0 {
            // Uma carta da coleção ao centro e as duas capas laterais.
            for d in [-1, 1] {
                let (a, b) = (cx + 59 * d, 215);
                t.caixa(a - 51, b - 60, 102, 124, 7, INK, 215);
                t.caixa(a - 49, b - 60, 98, 120, 6, 0x83def0, 256);
                t.caixa(a - 45, b - 56, 90, 112, 4, 0x27416c, 256);
                t.caixa(a - 39, b - 49, 78, 98, 3, 0x3b6295, 256);
                for dy in [-39, 39] {
                    pincel(t, a + d * 29, b + dy, 1.).star(0., 0., 5.);
                }
            }
            let id = ofertas.first().map_or(4, |o| o.0);
            moldura(t, id, cx - 60, 140, 120, SUN);
            let info = match qtd {
                0 => "Sem cartas para troca".into(),
                1 => format!("1 carta  •  {}", pontos(valor)),
                _ => format!("{qtd} cartas  •  {}", pontos(valor)),
            };
            ("Oferecer cartas", info)
        } else {
            ilustrar(t, cx - 104, 223, 27, 39);
            ilustrar(t, cx + 104, 217, 96, 39);
            ilustrar(t, cx, 207, VARA, 83);
            let disponiveis = premios()
                .iter()
                .filter(|&&(id, p)| impedimento(j, id, p).is_none())
                .count();
            (
                "Trocar pontos",
                format!("{disponiveis} de {} prêmios disponíveis", premios().len()),
            )
        };
        t.caixa(x + 4, 305, 479, 95, 14, if sel { SUN } else { NAVY }, 256);
        t.caixa(x + 4, 305, 479, 18, 0, if sel { SUN } else { NAVY }, 256);
        t.centro(cx, 335, titulo, 26, if sel { INK } else { WHITE });
        t.centro(cx, 373, &legenda, 18, if sel { 0x584021 } else { LIGHT });
        if sel {
            t.caixa(x + 18, 134, 34, 34, 17, SUN, 256);
            t.centro(x + 35, 151, "X", 20, INK);
        }
    }
    t.texto(
        155,
        443,
        "Use as setas para escolher e X para confirmar.",
        18,
        LIGHT,
    );
    voltar(t, j.escolha == 2, "Sair");
}

fn voltar(t: &mut Tela, sel: bool, titulo: &str) {
    t.caixa(909, 421, 225, 43, 12, if sel { SUN } else { NAVY }, 256);
    t.caixa(922, 429, 30, 27, 7, if sel { INK } else { 0x31536c }, 256);
    t.centro(937, 442, "C", 17, WHITE);
    t.centro(1037, 442, titulo, 20, if sel { INK } else { WHITE });
}

fn seta(t: &mut Tela, x: i32, d: f32, acesa: bool) {
    t.caixa(
        x - 25,
        421,
        50,
        43,
        11,
        if acesa { VERDE } else { NAVY },
        256,
    );
    let mut p = pincel(t, x, 442, 1.);
    for v in [-7., 7.] {
        p.line(
            -3. * d,
            v,
            4. * d,
            0.,
            3.5,
            if acesa { MINT } else { 0x487086 },
        );
    }
}

fn rodape(t: &mut Tela, sel: usize, n: usize, carta: bool, permitido: bool) {
    let ini = inicio(sel, n);
    seta(t, 171, -1., ini > 0);
    seta(t, 585, 1., ini + LINHAS < n);
    let contador = if n == 0 {
        "Nenhuma carta".into()
    } else {
        format!("{} a {} de {n}", ini + 1, (ini + LINHAS).min(n))
    };
    t.centro(378, 442, &contador, 19, LIGHT);
    let c = if permitido { MINT } else { 0x517084 };
    t.caixa(647, 421, 245, 43, 12, c, 256);
    t.caixa(659, 429, 30, 27, 7, INK, 256);
    t.centro(674, 442, "X", 17, WHITE);
    t.centro(
        781,
        442,
        if carta { "Entregar uma" } else { "Receber" },
        19,
        INK,
    );
    voltar(t, sel == n, "Voltar");
}

fn categoria(valor: u32) -> (&'static str, u32) {
    match valor {
        100 => ("Ultra rara", SUN),
        30 => ("Muito rara", 0xffa6ce),
        10 => ("Rara", 0x87caff),
        5 => ("Comum", MINT),
        _ => ("Simples", LIGHT),
    }
}

fn descricao(id: u8) -> (&'static str, &'static str) {
    match id {
        3 => ("Recupera todos os PV", "do seu parceiro."),
        12 => ("Restaura todos os PV", "e trata condições em luta."),
        23 => ("Aumenta o ataque", "em 50 pontos."),
        24 => ("Aumenta a defesa", "em 50 pontos."),
        25 => ("Aumenta a inteligência", "em 50 pontos."),
        26 => ("Aumenta a velocidade", "em 50 pontos."),
        27 => ("Aumenta o máximo", "de PV em 500."),
        28 => ("Aumenta o máximo", "de PM em 500."),
        84 => ("Item de evolução", "para Airdramon."),
        91 => ("Item de evolução", "para Seadramon."),
        93 => ("Item de evolução", "para Shellmon."),
        94 => ("Item de evolução", "para Coelamon."),
        96 => ("Item de evolução", "para Frigimon."),
        VARA => ("Melhora a pesca no lago.", "Equipada ao receber."),
        _ => ("", ""),
    }
}

fn linha(t: &mut Tela, y: i32, sel: bool, nome: &str, qtd: u32, pontos: &str, ativo: bool) {
    let c = if sel {
        INK
    } else if ativo {
        WHITE
    } else {
        LIGHT
    };
    t.caixa(146, y, 464, 54, 11, if sel { SUN } else { NAVY }, 256);
    t.texto(
        212,
        y + 27,
        nome,
        if nome.chars().count() >= 18 { 18 } else { 20 },
        c,
    );
    t.centro(
        472,
        y + 27,
        &format!("×{qtd}"),
        17,
        if sel { 0x6c4316 } else { LIGHT },
    );
    t.caixa(510, y + 9, 87, 36, 10, INK, if sel { 241 } else { 169 });
    t.centro(553, y + 27, pontos, 18, if ativo { MINT } else { 0xffac95 });
}

fn detalhe(t: &mut Tela, titulo: &str) {
    t.caixa(625, 118, 509, 286, 16, 0x254c64, 256);
    t.caixa(627, 120, 505, 282, 15, NAVY, 256);
    t.centro(879, 150, titulo, 25, WHITE);
    t.caixa(650, 174, 460, 2, 1, 0x34536b, 256);
}

fn aviso(t: &mut Tela, texto: &str, cor: u32) {
    t.caixa(640, 350, 480, 42, 10, INK, 224);
    t.centro(
        880,
        371,
        texto,
        if texto.chars().count() > 36 { 17 } else { 19 },
        cor,
    );
}

fn cartas(t: &mut Tela, j: &Jogo) {
    let c = &j.f.campanha;
    let ofertas = c.album.ofertas_lago();
    let n = ofertas.len();
    let ini = inicio(j.escolha, n);
    for (k, &(id, nome, p, q)) in ofertas.iter().enumerate().skip(ini).take(LINHAS) {
        let y = 118 + (k - ini) as i32 * 58;
        linha(
            t,
            y,
            k == j.escolha,
            nome,
            q.into(),
            &format!("+{p}"),
            c.merito < LIMITE,
        );
        carta(t, id, 158, (y + 3) as usize, 40);
    }
    if let Some(&(id, nome, valor, q)) = ofertas.get(j.escolha) {
        detalhe(t, nome);
        let (grau, cor) = categoria(valor);
        moldura(t, id, 671, 192, 116, cor);
        t.texto(830, 205, &format!("Nº {id:02}   •   {grau}"), 18, cor);
        t.texto(830, 244, &format!("+{}", pontos(valor)), 25, SUN);
        t.texto(830, 282, &format!("No álbum    ×{q}"), 19, WHITE);
        t.texto(
            830,
            316,
            if q == 1 {
                "Última cópia"
            } else {
                "Uma cópia por troca"
            },
            18,
            if q == 1 { CORAL } else { LIGHT },
        );
        let ganho = valor.min(LIMITE.saturating_sub(c.merito));
        if ganho == 0 {
            aviso(t, "Saldo cheio. Escolha um prêmio.", CORAL);
        } else if ganho < valor {
            aviso(
                t,
                &format!("Só cabem {} até o limite.", pontos(ganho)),
                CORAL,
            );
        } else {
            aviso(
                t,
                &format!("Saldo após a troca    {} pts", numero(c.merito + ganho)),
                MINT,
            );
        }
    } else {
        if n == 0 {
            t.caixa(146, 118, 464, 286, 16, NAVY, 256);
            moldura(t, 4, 326, 141, 104, SUN);
            t.centro(378, 310, "Sem cartas para oferecer", 22, WHITE);
            t.centro(378, 350, "Tente a máquina de cartas na cidade.", 17, LIGHT);
        }
        detalhe(t, "Mérito por carta");
        for (k, v) in [100, 30, 10, 5, 1].into_iter().enumerate() {
            let (grau, cor) = categoria(v);
            let y = 202 + k as i32 * 31;
            t.texto(682, y, grau, 19, cor);
            t.centro(1015, y, &pontos(v), 18, WHITE);
        }
        aviso(t, "As cartas especiais ficam com você.", LIGHT);
    }
    rodape(t, j.escolha, n, true, j.escolha < n && c.merito < LIMITE);
}

fn itens(t: &mut Tela, j: &Jogo) {
    let n = premios().len();
    let ini = inicio(j.escolha, n);
    let qtd = |id| {
        if id == VARA {
            i32::from(j.f.campanha.vara() == Some(1))
        } else {
            bolsa::quantidade(&j.f, id)
        }
    };
    for (k, &(id, p)) in premios().iter().enumerate().skip(ini).take(LINHAS) {
        let y = 118 + (k - ini) as i32 * 58;
        let ok = impedimento(j, id, p).is_none();
        linha(
            t,
            y,
            k == j.escolha,
            j.itens.nome(id),
            qtd(id) as u32,
            &p.to_string(),
            ok,
        );
        ilustrar(t, 178, y + 27, id, 25);
    }
    let mut pode = false;
    if let Some(&(id, p)) = premios().get(j.escolha) {
        detalhe(t, j.itens.nome(id));
        let mut b = pincel(t, 730, 262, 1.);
        b.dot(0., 0., 77., 0x21435b);
        b.dot(0., 0., 68., 0x2b5369);
        b.star(-51., -47., 5.);
        b.star(52., 44., 4.);
        ilustrar(t, 730, 262, id, 70);
        let (l1, l2) = descricao(id);
        t.texto(830, 207, &pontos(p), 25, SUN);
        t.texto(830, 248, l1, 18, WHITE);
        t.texto(830, 274, l2, 18, WHITE);
        let local = if id == VARA {
            if qtd(id) > 0 {
                "Equipada".into()
            } else {
                "Equipamento".into()
            }
        } else {
            format!("Na mochila    ×{}", qtd(id))
        };
        t.texto(830, 317, &local, 18, LIGHT);
        if let Some(msg) = impedimento(j, id, p) {
            aviso(t, msg, CORAL);
        } else {
            pode = true;
            aviso(
                t,
                &format!(
                    "Saldo após a troca    {} pts",
                    numero(j.f.campanha.merito - p)
                ),
                MINT,
            );
        }
    } else {
        detalhe(t, "Voltar ao balcão");
        ilustrar(t, 880, 264, VARA, 77);
        aviso(t, "Os pontos ficam guardados.", LIGHT);
    }
    rodape(t, j.escolha, n, false, pode);
}

pub(super) fn desenhar(t: &mut Tela, j: &Jogo) {
    cabecalho(t, j);
    match j.pc.lago {
        Merito => inicio_balcao(t, j),
        Premios => itens(t, j),
        Entregar => cartas(t, j),
        _ => {}
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn partida() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.comida = 0;
        j.f.bolsa = bolsa::vazia();
        j.escolha = 0;
        j
    }

    fn tecla(j: &mut Jogo, b: u32) {
        assert!(super::super::avancar_lago(
            j,
            Teclas {
                novas: b,
                ..Default::default()
            }
        ));
    }

    #[test]
    fn fichas_e_precos_do_disco() {
        let mut j = partida();
        for i in 0..66 {
            assert!(j.f.campanha.album.receber(i));
        }
        let ofertas = j.f.campanha.album.ofertas_lago();
        assert_eq!(ofertas.len(), 64);
        for (k, &(id, _, p, n)) in ofertas.iter().enumerate() {
            assert_eq!((id, n), (k + 1, 1));
            assert_eq!(
                p,
                match id {
                    1..=5 => 100,
                    6..=25 => 30,
                    26..=50 => 10,
                    51..=60 => 5,
                    _ => 1,
                }
            );
        }
        assert_eq!(
            premios(),
            &[
                (3, 20),
                (12, 100),
                (23, 800),
                (24, 800),
                (25, 800),
                (26, 800),
                (27, 800),
                (28, 800),
                (84, 500),
                (91, 500),
                (93, 500),
                (94, 500),
                (96, 500),
                (117, 300)
            ]
        );
    }

    #[test]
    fn saldo_satura_sem_gastar_outra_carta() {
        let mut j = partida();
        for i in [0, 1, 1, 65] {
            assert!(j.f.campanha.album.receber(i));
        }
        j.f.campanha.merito = 9_998;
        j.pc.lago = Entregar;
        tecla(&mut j, OK);
        assert_eq!(j.f.campanha.merito, LIMITE);
        tecla(&mut j, OK);
        for i in [0, 1, 65] {
            assert_eq!(j.f.campanha.album.qtd(i), 1);
        }
        assert_eq!(j.f.campanha.merito, LIMITE);
    }

    #[test]
    fn sem_saldo_sem_vaga_ou_com_pilha_cheia_nao_ha_debito() {
        let mut j = partida();
        j.pc.lago = Premios;
        j.f.campanha.merito = 19;
        tecla(&mut j, OK);
        assert_eq!(j.f.campanha.merito, 19);
        assert_eq!(bolsa::quantidade(&j.f, 3), 0);
        let capacidade = j.f.campanha.espacos_mochila();
        for i in 0..capacidade {
            assert!(bolsa::receber(&mut j.f, i as u8, 1));
        }
        j.escolha = premios().len() - 1;
        j.f.campanha.merito = 400;
        tecla(&mut j, OK);
        assert_ne!(j.f.campanha.vara(), Some(1));
        assert_eq!(j.f.campanha.merito, 400);
        j.escolha = 0;
        assert!(bolsa::receber(&mut j.f, 3, 97));
        tecla(&mut j, OK);
        tecla(&mut j, OK);
        assert_eq!(bolsa::quantidade(&j.f, 3), 99);
        assert_eq!(j.f.campanha.merito, 380);
    }

    #[test]
    fn paginas_e_retorno_nao_trocam_itens() {
        let mut j = partida();
        j.f.campanha.merito = 500;
        j.pc.lago = Merito;
        tecla(&mut j, BAIXO);
        tecla(&mut j, OK);
        for i in [5, 10] {
            avancar(
                &mut j,
                Teclas {
                    novas: CLICK,
                    mouse: (585, 442),
                    ..Default::default()
                },
            );
            assert_eq!(j.escolha, i);
        }
        assert_eq!(j.f.campanha.merito, 500);
        tecla(&mut j, COMPARAR);
        assert_eq!(j.pc.lago, Merito);
        tecla(&mut j, OK);
        assert_eq!(total(&j), 0);
        tecla(&mut j, OK);
        assert_eq!(j.pc.lago, Merito);
        tecla(&mut j, VOLTAR);
        assert_eq!(j.pc.lago, Fora);
        assert_eq!(j.modo, Modo::Atlas);
    }
}
