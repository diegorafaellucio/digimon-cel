//! Mochila da história. Os IDs e contadores pertencem à Ficha, sem criar cópias
//! para as pilhas que também participam de trocas, do banco e das batalhas.
use super::*;

const VAZIO: u8 = 0xff;
const ESPACOS: usize = 10;

#[derive(Default, Clone, Copy)]
pub(super) enum Controle {
    #[default]
    Escolha,
    Acoes(usize),
    Mover(usize),
    Descartar(i32),
    Confirmar(i32, bool),
    TrocarPilha(u8, i32, bool),
}

fn presentes(f: &Ficha) -> impl Iterator<Item = u8> + '_ {
    [CARNE]
        .into_iter()
        .chain(
            f.bolsa
                .0
                .keys()
                .copied()
                .filter(|&id| id != CARNE && id != VAZIO),
        )
        .filter(|&id| quantidade(f, id) > 0)
}

pub(super) fn tem_espaco(f: &Ficha) -> bool {
    presentes(f).count() < f.campanha.espacos_mochila()
}

pub(crate) fn sincronizar(f: &mut Ficha) {
    let mut ordem = std::mem::take(&mut f.ordem_itens);
    let mut usados = [false; 256];
    // Só as posições são persistidas. Itens consumidos fora da janela deixam
    // um espaço livre. Uma partida antiga com mais de dez tipos recebe páginas
    // de transição, sem aumentar o limite de tipos aceitos em novas compras.
    ordem.resize(ordem.len().max(f.campanha.espacos_mochila()).min(260), VAZIO);
    for id in &mut ordem {
        if *id == VAZIO || quantidade(f, *id) == 0 || usados[*id as usize] {
            *id = VAZIO;
        } else {
            usados[*id as usize] = true
        }
    }
    for id in presentes(f) {
        if usados[id as usize] {
            continue;
        }
        if let Some(slot) = ordem.iter_mut().find(|x| **x == VAZIO) {
            *slot = id
        } else {
            ordem.push(id)
        }
        usados[id as usize] = true;
    }
    // Compactar apenas o excedente de versões antigas. Manter os espaços
    // que o jogador decidiu deixar vazios em todas as páginas desbloqueadas.
    let n = usados
        .into_iter()
        .filter(|&b| b)
        .count()
        .max(f.campanha.espacos_mochila())
        .div_ceil(ESPACOS)
        .max(1)
        * ESPACOS;
    if ordem.len() > n {
        let extras = ordem.split_off(n);
        for (slot, id) in ordem
            .iter_mut()
            .filter(|x| **x == VAZIO)
            .zip(extras.into_iter().filter(|&i| i != VAZIO))
        {
            *slot = id
        }
    }
    ordem.resize(n, VAZIO);
    f.ordem_itens = ordem;
}

fn selecionado(j: &Jogo) -> u8 {
    j.f.ordem_itens.get(j.escolha).copied().unwrap_or(VAZIO)
}

pub(super) fn descartavel(j: &Jogo, id: u8) -> bool {
    j.itens
        .itens
        .get(id as usize)
        .is_some_and(|p| p.descartavel)
}

fn usavel(j: &Jogo, id: u8) -> bool {
    if let Some(alvo) = j.itens.itens.get(id as usize).and_then(|p| p.evolui) {
        return descartavel(j, id) && j.f.validar_item_evolucao(alvo).is_ok();
    }
    !matches!(
        efeito(id),
        Efeito::Batalha | Efeito::Equipamento | Efeito::Venda
    )
}

fn navegar(j: &mut Jogo, k: Teclas) {
    let n = j.f.ordem_itens.len();
    let i = j.escolha;
    // A lista do disco intercala as colunas. Na primeira linha ficam
    // primeira e segunda pilhas, nas linhas seguintes terceira e quarta etc.
    if k.nova(ESQ | DIR) {
        j.escolha = i ^ 1;
    } else if k.nova(CIMA | BAIXO) {
        j.escolha = if k.nova(CIMA) {
            (i + n - 2) % n
        } else {
            (i + 2) % n
        };
    }
}

fn xy(i: usize) -> (i32, i32) {
    (
        207 + (i % 2) as i32 * 432,
        69 + ((i % ESPACOS) / 2) as i32 * 54,
    )
}

fn recebendo_banana(j: &Jogo) -> bool {
    j.f.campanha.fala_etemon() == Some((crate::campanha::CenaEtemon::Vendedor, 9))
}

fn recebendo_presente(j: &Jogo) -> bool {
    j.f.campanha.fala_leomon() == Some((crate::campanha::CenaLeomon::Pedra, 4))
        || recebendo_banana(j) || j.f.campanha.recebendo_chave().is_some()
}

// Durante a escolha da tabuleta, banana ou das chaves só se pode liberar um espaço.
// Não ofereça usar, mover, ordenar ou descartar parte de uma pilha.
fn escolher_pilha(j: &mut Jogo, k: Teclas, s: &mut Som) {
    use crate::janela::{CLICK, COMPARAR};
    use Controle::{Escolha, TrocarPilha};
    if !k.nova(OK | VOLTAR | MENU | COMPARAR | CLICK | CIMA | BAIXO | ESQ | DIR) {
        return;
    }
    let voltar = k.nova(VOLTAR | MENU | COMPARAR);
    let (x, y) = k.mouse;
    j.itens.recado("", false);
    if let TrocarPilha(id, n, sim) = j.itens.controle {
        let (u, v) = xy(j.escolha);
        let clique = k.nova(CLICK) && (u + 27..u + 189).contains(&x);
        let resposta = if voltar {
            Some(false)
        } else if k.nova(OK) {
            Some(sim)
        } else if clique && (v + 69..v + 120).contains(&y) {
            Some(true)
        } else if clique && (v + 123..v + 174).contains(&y) {
            Some(false)
        } else {
            None
        };
        if let Some(confirmou) = resposta {
            j.itens.controle = Escolha;
            if confirmou {
                if crate::campanha::terminar_tabuleta(j, Some((id, n)))
                    || crate::campanha::terminar_banana(j, Some((id, n)))
                    || crate::campanha::terminar_chave(j, Some((id,n))) {
                    return;
                }
                j.itens.recado("Nenhum item descartado. Libere espaço na mochila e tente de novo.", true);
            }
            s.efeito(0);
        } else if k.nova(CIMA | BAIXO | ESQ | DIR) {
            j.itens.controle = TrocarPilha(id, n, !sim);
            s.efeito(0);
        }
        return;
    }
    if voltar || (k.nova(CLICK) && (793..1095).contains(&x) && (499..567).contains(&y)) {
        if !crate::campanha::terminar_tabuleta(j, None) && !crate::campanha::terminar_chave(j,None) {
            crate::campanha::terminar_banana(j, None);
        }
        s.efeito(0);
        return;
    }
    if k.nova(CLICK) {
        let inicio = j.escolha / ESPACOS * ESPACOS;
        let Some(i) = (inicio..inicio + ESPACOS).find(|&i| {
            let (u, v) = xy(i);
            (u..u + 412).contains(&x) && (v..v + 51).contains(&y)
        }) else { return };
        j.escolha = i;
    } else if !k.nova(OK) {
        navegar(j, k);
        s.efeito(0);
        return;
    }
    let id = selecionado(j);
    let n = quantidade(&j.f, id);
    if !descartavel(j, id) || !(1..=99).contains(&n) {
        j.itens.recado("Essa pilha não pode ser descartada. Escolha outra ou pressione C para sair.", true);
        s.efeito(0);
    } else {
        j.itens.controle = TrocarPilha(id, n, false);
        s.efeito(1);
    }
}

pub(super) fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) {
    use Controle::*;
    if recebendo_presente(j) {
        return escolher_pilha(j, k, s);
    }
    if !k.nova(CIMA | BAIXO | ESQ | DIR | OK | MENU | VOLTAR) {
        return;
    }
    sincronizar(&mut j.f);
    j.escolha = j.escolha.min(j.f.ordem_itens.len() - 1);
    let id = selecionado(j);
    let ctrl = j.itens.controle;
    j.itens.recado("", false);
    if k.nova(MENU | VOLTAR) {
        j.itens.controle = match ctrl {
            Escolha => {
                j.modo = Modo::Menu;
                j.escolha = 0;
                Escolha
            }
            Mover(de) => {
                j.escolha = de;
                Escolha
            }
            Descartar(_) => Acoes(3),
            Confirmar(n, _) if quantidade(&j.f, id) > 1 => Descartar(n),
            Confirmar(..) => Acoes(3),
            Acoes(_) | TrocarPilha(..) => Escolha,
        };
        s.efeito(0);
        return;
    }
    let ok = k.nova(OK);
    let passo = if k.nova(CIMA) {
        -1
    } else if k.nova(BAIXO) {
        1
    } else {
        0
    };
    let mut som = if ok { 1 } else { 0 };
    j.itens.controle = match ctrl {
        Escolha | Mover(_) if !ok => {
            navegar(j, k);
            ctrl
        }
        Escolha if id == VAZIO => {
            som = 0;
            Escolha
        }
        Escolha => Acoes(0),
        Acoes(i) if !ok => Acoes((i as i32 + passo).rem_euclid(4) as usize),
        Acoes(0) => {
            let fome = j.f.pede_comida();
            match usar(j, id, s) {
                Ok(msg) => {
                    if matches!(efeito(id), Efeito::Refeicao(..)) || matches!(id,52..=61 | 67) {
                        crate::refeicao::oferecer(j,id,fome);
                    }
                    j.itens.recado(msg, false);
                    som = 2
                }
                Err(msg) => {
                    j.itens.recado(msg, true);
                    som = 0
                }
            }
            Escolha
        }
        Acoes(1) => Mover(j.escolha),
        Acoes(2) => {
            j.f.ordem_itens.sort_unstable();
            j.escolha = 0;
            Escolha
        }
        Acoes(_) if !descartavel(j, id) => {
            j.itens
                .recado("Este item é importante e não pode ser descartado.", true);
            som = 0;
            Escolha
        }
        Acoes(_) => {
            if quantidade(&j.f, id) == 1 {
                Confirmar(1, false)
            } else {
                Descartar(1)
            }
        }
        Mover(de) => {
            if de < j.f.ordem_itens.len() {
                j.f.ordem_itens.swap(de, j.escolha)
            }
            Escolha
        }
        Descartar(n) if ok => Confirmar(n, false),
        Descartar(n) => {
            let delta = if k.nova(DIR) {
                1
            } else if k.nova(ESQ) {
                -1
            } else {
                -10 * passo
            };
            Descartar((n + delta).clamp(1, quantidade(&j.f, id).max(1)))
        }
        Confirmar(n, sim) if !ok => Confirmar(n, !sim),
        Confirmar(_, false) | TrocarPilha(..) => Escolha,
        Confirmar(n, true) => {
            if descartavel(j, id) && mudar(&mut j.f, id, -n) {
                j.itens.recado(
                    format!("Descarte de {} × {n} concluído.", j.itens.nome(id)),
                    false,
                );
                j.escolha = j.escolha.min(j.f.ordem_itens.len() - 1);
            }
            Escolha
        }
    };
    if j.modo != Modo::Evoluir && j.pc.refeicao.is_none() {
        s.efeito(som);
    }
}

// Janela preta translúcida com filete claro sobre azul, como as caixas do
// jogo. A interface ocupa o quadro central 4:3, com ícones quadrados.
const ESCRITA: u32 = 0xf7fdff;
const AZUL: u32 = 0x63ebff;
fn moldura(t: &mut Tela, x: i32, y: i32, w: i32, h: i32, opaco: bool) {
    let cor = if opaco { 0x243643 } else { 0x020610 };
    let a = if opaco { 256 } else { 180 };
    t.caixa(x + 6, y + 6, w - 12, h - 12, 3, cor, a);
    for (d, c) in [(0, 0x010510), (2, 0x88edff), (4, 0x1a6384), (5, 0x00091a)] {
        let (x, y, w, h) = (x + d, y + d, w - 2 * d, h - 2 * d);
        t.caixa(x + 3, y, w - 6, 2, 0, c, 256);
        t.caixa(x + 3, y + h - 2, w - 6, 2, 0, c, 256);
        t.caixa(x, y + 3, 2, h - 6, 0, c, 256);
        t.caixa(x + w - 2, y + 3, 2, h - 6, 0, c, 256);
        for a in [x + 1, x + w - 4] {
            for b in [y + 1, y + h - 4] {
                t.caixa(a, b, 3, 3, 1, c, 256)
            }
        }
    }
}
fn marca(t: &mut Tela, x: i32, y: i32, w: i32, c: u32) {
    t.caixa(x, y, w, 51, 1, c, 95);
    t.caixa(x, y, w, 2, 0, c, 192);
    t.caixa(x, y + 49, w, 2, 0, c, 171);
    t.caixa(x, y, 2, 51, 0, c, 171);
    t.caixa(x + w - 2, y, 2, 51, 0, c, 171);
}
fn legenda_sombra(t: &mut Tela, x: i32, y: i32, txt: &str, tam: i32, c: u32) {
    t.texto(x + 2, y + 2, txt, tam, 0x000108);
    t.texto(x, y, txt, tam, c);
}
fn descrever(j: &Jogo, id: u8) -> String {
    use Controle::*;
    if !j.itens.mensagem.is_empty() {
        return j.itens.mensagem.clone();
    }
    match j.itens.controle {
        Mover(de) => {
            return format!(
                "Mover {} para o espaço escolhido.",
                j.itens
                    .nome(j.f.ordem_itens.get(de).copied().unwrap_or(VAZIO))
            )
        }
        Descartar(_) => {
            return "Escolha a quantidade. Esquerda/direita ajustam 1, cima/baixo ajustam 10."
                .into()
        }
        Confirmar(n, _) => return format!("Descartar {} × {n}?", j.itens.nome(id)),
        TrocarPilha(item, n, _) => return format!(
            "Descartar {} ×{n} para {}?", j.itens.nome(item),
            if recebendo_banana(j) { "comprar a banana" }
            else if j.f.campanha.recebendo_chave().is_some() { "receber a chave" }
            else { "receber a Pedra de Leomon" }
        ),
        Escolha if recebendo_presente(j) => {
            return "Escolha uma pilha para descartar. X abre a confirmação.".into()
        }
        _ => {}
    }
    if id == VAZIO {
        return "Espaço vazio".into();
    }
    if !descartavel(j, id) {
        return "Item importante para a aventura.".into();
    }
    if let Some(alvo) = j.itens.itens.get(id as usize).and_then(|p| p.evolui) {
        return match crate::criacao::estagio_item(alvo) {
            Some(3) => format!("Evolui um Rookie para {}.", j.nome(alvo)),
            Some(4) => format!("Evolui um Champion para {}.", j.nome(alvo)),
            _ => "Este item não tem uma evolução disponível.".into(),
        };
    }
    let (_, a, b) = legenda(id);
    match id {
        83 => "O Anel elétrico não tem uma evolução disponível.".into(),
        121 => "Recupera 1000 PM. Também pode salvar um broto na selva.".into(),
        13 => "Cura lesão e tem 20% de chance de curar doença.".into(),
        14 => "Cura lesão ou doença.".into(),
        9 => "Recupera até 1500 PV e PM. Em combate, remove condições.".into(),
        11 => "Revive o parceiro com metade dos PV durante o combate.".into(),
        12 => "Restaura os PV e, em combate, remove condições.".into(),
        PILOTO | 32 => format!("{a} {b}"),
        _ => a,
    }
}

pub(super) fn desenhar(t: &mut Tela, j: &Jogo) {
    use Controle::*;
    let id = selecionado(j);
    let ctrl = j.itens.controle;
    let ini = (j.escolha / ESPACOS) * ESPACOS;
    moldura(t, 185, 49, 910, 328, false);
    for i in ini..ini + ESPACOS {
        let (x, y) = xy(i);
        if j.escolha == i {
            marca(t, x, y, 412, 0xeeffff)
        } else if matches!(ctrl,Mover(de) if de==i) {
            marca(t, x, y, 412, 0x72d8ff)
        }
        let Some(&item) = j.f.ordem_itens.get(i) else {
            continue;
        };
        if item == VAZIO {
            continue;
        }
        if !arte::item(&mut t.px, item as usize, x + 28, y + 25) {
            icone(t, x + 28, y + 25, item, 25)
        }
        let c = match j.itens.itens.get(item as usize).map(|p| p.cor) {
            _ if recebendo_presente(j) && !descartavel(j, item) => 0x9ea8b2,
            Some(1) => 0xff648d,
            Some(2) => 0x7bff7e,
            _ => AZUL,
        };
        let nome = j.itens.nome(item);
        let tam = (455 / nome.chars().count().max(1) as i32).clamp(17, 27);
        legenda_sombra(t, x + 61, y + 24, nome, tam, c);
        let n = quantidade(&j.f, item);
        let tam = if n > 99 { 19 } else { 25 };
        let txt = n.to_string();
        legenda_sombra(
            t,
            x + 400 - (txt.len() as i32 * tam * 64 / 100),
            y + 24,
            &txt,
            tam,
            ESCRITA,
        );
    }
    if j.f.ordem_itens.len() > ESPACOS {
        let info = format!(
            "{} / {}",
            ini / ESPACOS + 1,
            j.f.ordem_itens.len() / ESPACOS
        );
        moldura(t, 975, 381, 120, 46, true);
        t.centro(1035, 404, &info, 21, ESCRITA);
    }
    let aviso = descrever(j, id);
    let tam = (1350 / aviso.chars().count().max(1) as i32).clamp(17, 27);
    moldura(t, 185, 591, 910, 84, false);
    legenda_sombra(
        t,
        222,
        632,
        &aviso,
        tam,
        if j.itens.erro { 0xff9892 } else { ESCRITA },
    );
    let (x, y) = xy(j.escolha);
    let (x, y) = (x + 10, y + 53);
    match ctrl {
        Escolha if recebendo_presente(j) => {
            moldura(t, 185, 499, 588, 68, true);
            if recebendo_banana(j) {
                icone(t, 224, 533, 109, 23);
                legenda_sombra(t, 264, 533, "Banana dourada por 50.000 Bits", 23, ESCRITA);
            } else {
                icone(t, 224, 533, 118, 23);
                legenda_sombra(t, 264, 533, "Abrir espaço para a Pedra de Leomon", 23, ESCRITA);
            }
            moldura(t, 793, 499, 302, 68, true);
            t.centro(944, 533, if recebendo_banana(j) { "C    Cancelar" } else { "C    Pegar depois" }, 23, AZUL);
        }
        Acoes(sel) => {
            moldura(t, x, y, 192, 248, true);
            for (i, txt) in ["Usar", "Mover", "Ordenar", "Descartar"]
                .into_iter()
                .enumerate()
            {
                let yy = y + 16 + i as i32 * 54;
                if i == sel {
                    marca(t, x + 17, yy, 158, 0xdeefff)
                }
                let habilitado = match i {
                    0 => usavel(j, id),
                    3 => descartavel(j, id),
                    _ => true,
                };
                legenda_sombra(
                    t,
                    x + 29,
                    yy + 25,
                    txt,
                    25,
                    if habilitado { ESCRITA } else { 0x9ea8b2 },
                );
            }
        }
        Descartar(q) => {
            moldura(t, x, y, 278, 123, true);
            legenda_sombra(t, x + 27, y + 32, "Quantidade", 24, ESCRITA);
            marca(t, x + 17, y + 56, 244, 0xdeefff);
            t.centro(
                x + 139,
                y + 81,
                &format!("<   {q} / {}   >", quantidade(&j.f, id)),
                26,
                ESCRITA,
            );
        }
        Confirmar(_, sim) | TrocarPilha(_, _, sim) => {
            moldura(t, x, y, 196, 140, true);
            let foco = if sim { 0 } else { 1 };
            marca(t, x + 17, y + 16 + foco * 54, 162, 0xdeefff);
            for (i, txt) in ["Sim", "Não"].into_iter().enumerate() {
                legenda_sombra(t, x + 32, y + 41 + 54 * i as i32, txt, 25, ESCRITA);
            }
        }
        _ => {}
    }
}

// Arte vetorial própria da V4, adaptada ao tamanho das células do PC.
mod arte {
    use std::sync::OnceLock;

    const N: usize = 300;
    const K: f32 = N as f32 / 100.;
    const INK: u32 = 0x101932;
    const LIGHT: u32 = 0xfff6cb;
    const MINT: u32 = 0x57f2d5;

    type Pt = (f32, f32);
    struct Art(Vec<u32>);

    impl Art {
        fn stroke(&mut self, a: Pt, b: Pt, w: f32, color: u32) {
            let r = w * 0.5;
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let inv = 1. / (dx * dx + dy * dy).max(1e-6);
            let lo = |v: f32| ((v - r) * K) as usize;
            let hi = |v: f32| (((v + r) * K).ceil() as usize).min(N);
            for y in lo(a.1.min(b.1))..hi(a.1.max(b.1)) {
                let py = (y as f32 + 0.5) / K - a.1;
                for x in lo(a.0.min(b.0))..hi(a.0.max(b.0)) {
                    let px = (x as f32 + 0.5) / K - a.0;
                    let t = ((px * dx + py * dy) * inv).clamp(0., 1.);
                    let (u, v) = (px - dx * t, py - dy * t);
                    if u * u + v * v <= r * r {
                        self.0[y * N + x] = color;
                    }
                }
            }
        }

        fn shape(&mut self, p: &[Pt], top: u32, bottom: u32, edge: f32) {
            let lo = p.iter().fold(100f32, |v, pt| v.min(pt.1));
            let hi = p.iter().fold(0f32, |v, pt| v.max(pt.1));
            let mut cuts = Vec::with_capacity(8);
            for y in (lo * K) as usize..((hi * K).ceil() as usize).min(N) {
                let py = (y as f32 + 0.5) / K;
                let t = (py - lo) / (hi - lo).max(1e-5);
                let ch = |s: u32| {
                    let a = ((top >> s) & 255) as f32;
                    let b = ((bottom >> s) & 255) as f32;
                    ((a + (b - a) * t.clamp(0., 1.)) as u32) << s
                };
                let color = ch(16) | ch(8) | ch(0);
                cuts.clear();
                let mut a = p[p.len() - 1];
                for &b in p {
                    if (a.1 > py) != (b.1 > py) {
                        let x = a.0 + (b.0 - a.0) * (py - a.1) / (b.1 - a.1);
                        cuts.push((((x * K) - 0.5).ceil() as usize).min(N));
                    }
                    a = b;
                }
                cuts.sort_unstable();
                for pair in cuts.chunks_exact(2) {
                    self.0[y * N + pair[0]..y * N + pair[1]].fill(color);
                }
            }
            if edge > 0. {
                for i in 0..p.len() {
                    self.stroke(p[i], p[(i + 1) % p.len()], edge, INK);
                }
            }
        }

        // A pair is a straight line, Q adds a quadratic, C adds a cubic.
        fn path(commands: &str) -> Vec<Pt> {
            let mut it = commands.split_ascii_whitespace();
            let read = |it: &mut std::str::SplitAsciiWhitespace<'_>| {
                it.next().unwrap().parse::<f32>().unwrap()
            };
            let mut p = vec![(read(&mut it), read(&mut it))];
            while let Some(token) = it.next() {
                let a = p[p.len() - 1];
                if token == "Q" || token == "C" {
                    let b = (read(&mut it), read(&mut it));
                    let c = (read(&mut it), read(&mut it));
                    let d = if token == "C" {
                        Some((read(&mut it), read(&mut it)))
                    } else {
                        None
                    };
                    for i in 1..=16 {
                        let t = i as f32 / 16.;
                        let s = 1. - t;
                        if let Some(d) = d {
                            let f = |a, b, c, d| {
                                s * s * s * a
                                    + 3. * s * s * t * b
                                    + 3. * s * t * t * c
                                    + t * t * t * d
                            };
                            p.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
                        } else {
                            let f = |a, b, c| s * s * a + 2. * s * t * b + t * t * c;
                            p.push((f(a.0, b.0, c.0), f(a.1, b.1, c.1)));
                        }
                    }
                } else {
                    p.push((token.parse().unwrap(), read(&mut it)));
                }
            }
            p
        }
        fn line(&mut self, cmd: &str, w: f32, color: u32) {
            for pair in Self::path(cmd).windows(2) {
                self.stroke(pair[0], pair[1], w, color);
            }
        }
        fn g(&mut self, cmd: &str, top: u32, bottom: u32, edge: f32) {
            self.shape(&Self::path(cmd), top, bottom, edge);
        }
        fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: u32, edge: f32) {
            let p = std::array::from_fn::<_, 40, _>(|i| {
                let a = std::f32::consts::TAU * (i as f32 / 40.);
                (x + rx * a.cos(), y + ry * a.sin())
            });
            self.shape(&p, color, color, edge);
        }
        fn star(&mut self, x: f32, y: f32, r: f32, color: u32) {
            let mut p = Self::path(
                "0 -1 Q .075 -.12 .8 0 Q .075 .1 0 1 Q -.075 .1 -.8 0 Q -.075 -.12 0 -1",
            );
            for v in &mut p {
                v.0 = x + r * v.0;
                v.1 = y + r * v.1;
            }
            self.shape(&p, LIGHT, color, 0.);
            self.shape(
                &[
                    (x - r * 0.19, y),
                    (x, y - r * 0.36),
                    (x + r * 0.19, y),
                    (x, y + r * 0.36),
                ],
                0xffffff,
                0xfff8de,
                0.,
            );
        }
    }
    pub(super) fn item(out: &mut [u32], id: usize, x: i32, y: i32) -> bool {
        static ART: [OnceLock<Art>; 128] = [const { OnceLock::new() }; 128];
        if !matches!(id,0..=12|15..=21|23..=31|38..=40|44..=46|48..=53|56..=57|60..=114|125..=127) {
            return false;
        }
        let img = ART[id].get_or_init(|| {
            let mut a = Art(vec![0; N * N]);
            let colors = [
                0xff9455, 0xffcb4e, 0x61e298, 0x55dfeb, 0xe0e5ff, 0xffc254, 0x65f38f, 0xffae4e,
            ];
            let c = colors[id % 8];
            match id {
                0..=12 => {
                    disk(&mut a, c);
                    if id <= 3 {
                        a.line("49 61 49 80", 8., 0xd9444f);
                        a.line("39 70 59 70", 8., 0xd9444f);
                    }
                }
                15..=21 => {
                    a.oval(50., 50., 43., 43., c, 6.);
                    a.oval(50., 50., 19., 19., INK, 3.);
                    a.oval(50., 50., 10., 10., 0x6789a3, 0.);
                    a.line("21 39 Q 28 22 46 19", 7., LIGHT);
                    a.line("75 60 Q 70 73 56 77", 4., LIGHT);
                }
                23..=31 => {
                    for n in [24., 38., 52., 66., 80.] {
                        a.stroke((n, 8.), (n, 92.), 6., LIGHT);
                        a.stroke((8., n), (92., n), 6., LIGHT);
                    }
                    a.g("14 14 86 14 86 86 14 86", c, 0x425080, 6.);
                    a.g("31 31 68 31 68 68 31 68", LIGHT, c, 4.);
                    a.star(48., 46., 11., 0xffffff);
                }
                38..=40 | 68 => {
                    a.line("20 80 80 20", 14., LIGHT);
                    for (x, y) in [(14., 73.), (26., 84.), (75., 14.), (86., 25.)] {
                        a.oval(x, y, 7., 7., LIGHT, 3.);
                    }
                    a.g(
                        "14 47 47 14 Q 60 5 84 43 Q 93 53 84 58 51 89 Q 36 86 13 58",
                        0xffb16b,
                        if id == 68 { 0x8740a5 } else { 0xb53b45 },
                        5.,
                    );
                    a.line("26 48 Q 38 49 56 72", 6., LIGHT);
                    a.line("45 27 55 22", 6., 0xffdead);
                }
                44..=46 | 69 => {
                    a.g("37 46 64 46 75 81 Q 65 99 30 88 24 73", LIGHT, 0xdca665, 5.);
                    a.g(
                        "5 55 C 4 1 82 -18 94 46 Q 95 67 9 64",
                        [0xffba64, 0x76dfff, 0xff8262, 0xffe863][(id - 44) % 4],
                        if id == 45 { 0x3459c9 } else { 0xb03143 },
                        5.,
                    );
                    a.oval(30., 32., 9., 8., LIGHT, 1.);
                    a.oval(68., 40., 8., 10., LIGHT, 1.);
                    a.line("41 74 41 80", 4., INK);
                    a.line("55 74 55 80", 4., INK);
                }
                109 | 127 => {
                    let metal = id == 127;
                    let brilho = if metal { 0xdaf6ff } else { 0xffef78 };
                    let base = if metal { 0x527798 } else { 0xf28c14 };
                    a.g(
                        "7 66 Q 61 76 69 24 65 11 76 6 82 22 C 107 69 45 109 8 76",
                        brilho,
                        base,
                        5.,
                    );
                    a.line("24 76 Q 65 80 80 40", 4., brilho);
                    a.line("66 12 77 7", 6., INK);
                    a.star(36., 32., 16., brilho);
                }
                71..=114 | 125..=126 => {
                    let borda = if id < 99 || id == 126 { MINT } else { 0xffd869 };
                    a.g("50 5 88 28 88 72 50 95 12 72 12 28", borda, c, 6.);
                    a.g("50 16 78 33 78 67 50 84 22 67 22 33", 0x28547e, INK, 3.);
                    for y in [33., 53.] {
                        a.stroke((33., y + 13.), (50., y), 7., borda);
                        a.stroke((50., y), (67., y + 13.), 7., borda);
                    }
                }
                62..=67 => {
                    a.g(
                        "10 9 35 25 Q 83 27 93 73 Q 76 96 40 76 24 60 24 40 6 34 21 27",
                        0xa0ebf7,
                        0x31668c,
                        5.,
                    );
                    a.line("42 42 Q 69 45 74 58", 6., LIGHT);
                    a.oval(70., 69., 7., 7., INK, 2.);
                    a.oval(68., 67., 2., 2., LIGHT, 0.);
                }
                _ => {
                    let c = match id {
                        48 => 0x38c5e3,
                        49 | 51 | 56 => 0xff5867,
                        52 => 0xab755c,
                        57 | 61 => 0xa2bfff,
                        _ => c,
                    };
                    a.oval(48., 56., 35., 35., c, 6.);
                    a.line("23 54 Q 22 45 34 38", 7., LIGHT);
                    a.line("47 31 55 10", 6., INK);
                    a.g("51 23 Q 59 0 84 8 76 30", MINT, 0x1daa6a, 4.);
                }
            }
            a
        });
        blit(out, &img.0, x, y, 52);
        true
    }

    fn disk(a: &mut Art, c: u32) {
        a.g("10 8 78 8 92 23 92 86 86 92 10 92", c, 0x4b6985, 6.);
        a.g("28 9 70 9 70 37 28 37", 0xf6fffc, 0x91adc0, 4.);
        a.line("58 16 58 30", 10., INK);
        a.g("21 51 80 51 80 90 21 90", LIGHT, c, 4.);
        a.line("34 64 67 64", 5., INK);
        a.line("34 76 58 76", 5., INK);
    }

    fn blit(out: &mut [u32], px: &[u32], x: i32, y: i32, size: i32) {
        let (left, top) = (x - size / 2, y - size / 2);
        let rows = (out.len() / 1280) as i32;
        for py in top.max(0)..(top + size).min(rows) {
            for px_out in left.max(0)..(left + size).min(1280) {
                let v = (py - top) as usize;
                let u = (px_out - left) as usize;
                let idx = py as usize * 1280 + px_out as usize;
                let old = out[idx];
                let mut rb = 0;
                let mut g = 0;
                for j in 0..3 {
                    let sy = (v * 6 + 2 * j + 1) * N / (6 * size as usize);
                    for k in 0..3 {
                        let sx = (u * 6 + 2 * k + 1) * N / (6 * size as usize);
                        let c = px[sy * N + sx];
                        let c = if c == 0 { old } else { c };
                        rb += c & 0xff00ff;
                        g += c & 0x00ff00;
                    }
                }
                out[idx] =
                    ((rb & 0xfff0000) / 9 & 0xff0000) | ((g / 9) & 0xff00) | ((rb & 0xfff) / 9);
            }
        }
    }
}
