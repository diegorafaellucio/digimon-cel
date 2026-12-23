// MAYO08A, DG.SCN 53544..55220. Cada marcador é contado a 20 Hz.
// A fala inicial é do sistema, nenhuma instância de EIGA está visível.
const NIN_FD: Pe = (161.878, 566.846);
const NIN_FC: Pe = (213.230, 566.846);
const NIN_FIM: Pe = (171.201, 461.262);
const NIN_A: Pe = (187.509, 525.609);
const NIN_B: Pe = (186.028, 525.609);
const NIN_CAM: Pe = (198.610, 479.940);
const NIN_DIALOGO: Pe = (199., 543.);
const NIN_BOTOES: [(i32, &str, &str); 2] = [(168, "X", "Claro"), (648, "C", "Outra hora")];

#[derive(Clone, Copy, Debug)]
pub struct MovimentoNinjamon {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) passos: [f32; 2],
    inicio_gesto: f32,
}

fn solo_ninjamon(p: Pe) -> Pe {
    // Inversa da projeção do piso do MAP. Converter antes de medir a corrida.
    let v = p.1 - 384.;
    let z = (2400. * 207.71618 - v * 17012.6256) / (2400. * 0.6832769 + v * 0.73015935);
    ((p.0 - 320.) * (17012.6256 + 0.73015935 * z) / 2400., z)
}
fn percurso_ninjamon(id: u32, a: Pe, b: Pe) -> f32 {
    let ((x, z), (u, w)) = (solo_ninjamon(a), solo_ninjamon(b));
    let d = (x - u).hypot(z - w);
    if id == 0 {
        return (d / 50.).ceil().max(1.);
    }
    (1..=160)
        .find(|&q| crate::atores::avanco_corrida(id, q as f32) >= d)
        .map(|q| q as f32)
        .unwrap_or_else(|| (d / 40.).ceil().max(1.))
}
fn transicao_ninjamon(i: u8, id: u32, (t, p): (Pe, Pe), gesto: f32) -> Option<MovimentoNinjamon> {
    let mut passos = [0., 0.];
    let fim = match i {
        0 => {
            passos = [
                percurso_ninjamon(0, t, NIN_FD),
                percurso_ninjamon(id, p, NIN_FC),
            ];
            20. + passos[0].max(passos[1]) + 80. + 20.
        }
        1 => 40.,
        6 => 20.,
        8 => 90.,
        9 => 10.,
        _ => return None,
    };
    Some(MovimentoNinjamon {
        q: 0.,
        fim,
        passos,
        inicio_gesto: gesto,
    })
}

pub fn abrir_plano_ninjamon(j: &mut crate::jogo::Jogo) {
    let Some(i) = j.f.campanha.fala_ninjamon() else {
        return;
    };
    if i == 0 {
        j.pc.gesto_ninjamon = 0.;
    }
    if i == 1 {
        j.pc.gesto_ninjamon = 20.;
    }
    if i == 6 {
        let fim = percurso_ninjamon(j.f.amigo, NIN_FC, NIN_FIM);
        j.pc.cena_ninjamon = Some(MovimentoNinjamon {
            q: 0.,
            fim,
            passos: [1., fim],
            inicio_gesto: 0.,
        });
        j.pc.gesto_ninjamon = 0.;
    }
    if i == 7 {
        j.pc.gesto_ninjamon = 20.;
    }
}

pub fn opcoes_ninjamon(t: &mut crate::tela::Tela) {
    for (x, k, nome) in NIN_BOTOES {
        t.caixa(x, 578, 464, 79, 15, 0x081624, 180);
        t.caixa(x, 574, 464, 79, 15, 0x36617c, 255);
        t.caixa(x + 2, 576, 460, 75, 13, 0x18344f, 255);
        t.caixa(x + 16, 593, 45, 41, 10, 0x0a1c30, 255);
        t.centro(x + 38, 613, k, 20, 0xffd262);
        t.texto(x + 78, 613, nome, 21, 0xfff8ed);
    }
}
fn escolha_ninjamon(k: crate::janela::Teclas) -> Option<bool> {
    use crate::janela::*;
    if k.nova(CLICK) {
        let (x, y) = k.mouse;
        if !(574..653).contains(&y) {
            return None;
        }
        return NIN_BOTOES
            .iter()
            .position(|&(a, _, _)| (a..a + 464).contains(&x))
            .map(|i| i == 1);
    }
    if k.nova(OK) {
        Some(false)
    } else if k.nova(COMPARAR | VOLTAR) {
        Some(true)
    } else {
        None
    }
}

fn sons_ninjamon(i: u8, id: u32, m: MovimentoNinjamon, ate: f32, tocar: &mut dyn FnMut(u8)) {
    let de = m.q;
    let entrou = |q: f32| de < q && q <= ate;
    let clipe = |n: u32, c: u8, base: f32, dur: f32, tocar: &mut dyn FnMut(u8)| {
        let a = (de - base).max(0.).floor() as u32;
        let b = (ate - base).min(dur).floor() as u32;
        for q in a..=b {
            if (q as f32) < dur && entrou(base + (q as f32).max(0.001)) {
                if let Some(slot) = crate::atores::som_ninjamon(n, c, q) {
                    tocar(slot);
                }
            }
        }
    };
    match i {
        0 => {
            clipe(0, 3, 20., m.passos[0], tocar);
            clipe(id, 4, 20., m.passos[1], tocar);
            for (q, slot) in [(m.fim - 100., 111), (m.fim - 20., 111), (m.fim - 10., 112)] {
                if entrou(q) {
                    tocar(slot);
                }
            }
        }
        1 => {
            clipe(175, 28, -m.inicio_gesto, 35., tocar);
            clipe(0, 15, 0., 27., tocar);
        }
        6 if m.passos[1] > 0. => clipe(id, 4, 0., m.fim, tocar),
        8 => {
            if entrou(30.) {
                tocar(111);
            }
            if entrou(90.) {
                tocar(12);
            }
        }
        _ => {}
    }
}
pub fn efeito_ninjamon(j: &crate::jogo::Jogo) -> Option<(u8, f32)> {
    let m = j.pc.cena_ninjamon?;
    match j.f.campanha.fala_ninjamon()? {
        0 => {
            let q = m.q - (m.fim - 100.);
            if (0.0..80.).contains(&q) {
                Some((0, q))
            } else if (80.0..90.).contains(&q) {
                Some((1, q - 80.))
            } else {
                None
            }
        }
        8 if (30.0..80.).contains(&m.q) => Some((2, m.q - 30.)),
        _ => None,
    }
}

fn proxima_ninjamon(j: &mut crate::jogo::Jogo) {
    if !crate::original::continuacao(j) {
        j.modo = crate::jogo::Modo::Atlas;
    }
}
pub fn animar_ninjamon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    let Some(i) = j.f.campanha.fala_ninjamon() else {
        return false;
    };
    let dq = dt.max(0.) * 20.;
    if let Some(mut m) = j.pc.cena_ninjamon {
        let fim = (m.q + dq).min(m.fim);
        sons_ninjamon(i, j.f.amigo, m, fim, &mut |n| s.efeito(n));
        m.q = fim;
        if m.q >= m.fim {
            j.pc.cena_ninjamon = None;
            // Na página 6 a marcha acontece antes da fala e o gesto 19 depois dela.
            if i != 6 || m.passos[1] == 0. {
                if i == 9 {
                    j.pc.retomada_canion = Some((9, NIN_FD, Some(NIN_FIM)));
                    j.pc.origem_ninjamon = None;
                }
                proxima_ninjamon(j);
            }
        } else {
            j.pc.cena_ninjamon = Some(m);
        }
        return true;
    }
    j.pc.tempo_fala += dt.max(0.);
    let a = j.pc.gesto_ninjamon;
    if i == 1 {
        for q in [26, 30] {
            if a < (q as f32) && a + dq >= q as f32 {
                if let Some(n) = crate::atores::som_ninjamon(175, 28, q) {
                    s.efeito(n);
                }
            }
        }
    }
    j.pc.gesto_ninjamon = (a + dq).min(61.);
    if !k.nova(OK | CLICK | COMPARAR | VOLTAR) {
        return true;
    }
    if i == 4 || i == 5 {
        let segunda = if i == 4 {
            let Some(b) = escolha_ninjamon(k) else {
                return true;
            };
            b
        } else {
            false
        };
        s.efeito(1);
        if let Some(n) = j.f.campanha.desafiar_ninjamon(segunda) {
            j.modo = crate::jogo::Modo::Atlas;
            j.desafiar(n, 9);
        } else if segunda {
            proxima_ninjamon(j);
        }
        return true;
    }
    s.efeito(1);
    let orig = j.pc.origem_ninjamon.unwrap_or((NIN_FD, NIN_FC));
    j.pc.cena_ninjamon = transicao_ninjamon(i, j.f.amigo, orig, j.pc.gesto_ninjamon);
    if j.pc.cena_ninjamon.is_none() {
        proxima_ninjamon(j);
    }
    true
}

fn volta_fc_ninjamon(id: u32, q: f32, fim: f32) -> Pe {
    if q >= fim {
        return NIN_FIM;
    }
    let f = (crate::atores::avanco_corrida(id, q) / 1043.57).clamp(0., 1.);
    let mut p = interpolar_gc(NIN_FC, NIN_FIM, f);
    // A linha reta do MAP cruza o ator 6. Contornar só no desenho.
    p.0 += 58. * (std::f32::consts::PI * f).sin();
    p
}
pub fn quadro_ninjamon(j: &crate::jogo::Jogo, area: usize, t: Pe, p: Pe) -> Option<PlanoCanion> {
    if area != 9 || j.modo != crate::jogo::Modo::Conversa || !j.f.original {
        return None;
    }
    let i = j.f.campanha.fala_ninjamon()?;
    let m = j.pc.cena_ninjamon;
    let q = m.map_or(0., |m| m.q);
    let id = j.f.amigo;
    let mut fd = AtorCanion::novo(0, NIN_FD, 3.1025);
    let mut fc = AtorCanion::novo(id, NIN_FC, 3.1152);
    let mut ninja = AtorCanion::novo(175, NIN_A, -0.0333);
    let mut mostrar = i != 9;
    let mut centro = NIN_DIALOGO;
    let mut zoom = 2.25;
    if i == 0 {
        let (t, p) = j.pc.origem_ninjamon.unwrap_or((t, p));
        mostrar = false;
        centro = (t.0, t.1 - 26.);
        let u = m.map_or(-1., |m| q - (m.fim - 100.));
        if q < 20. {
            fd = AtorCanion::novo(0, t, 3.1025);
            if m.is_some() {
                fd = fd.pose(16, q);
            }
            fc = AtorCanion::novo(id, p, 3.1152);
        } else if let Some(m) = m {
            fd = marcha_mar(0, t, NIN_FD, q - 20., m.passos[0], 3, (NIN_FD.0, 0.));
            fc = marcha_mar(id, p, NIN_FC, q - 20., m.passos[1], 4, (NIN_FC.0, 0.));
            centro = interpolar_gc(
                centro,
                (NIN_FD.0, NIN_FD.1 - 26.),
                (q - 20.) / m.passos[0].max(m.passos[1]),
            );
        }
        if u >= 0. {
            centro = interpolar_gc(centro, NIN_CAM, u / 20.);
            centro = interpolar_gc(centro, NIN_DIALOGO, (u - 80.) / 20.);
            if u >= 80. {
                mostrar = true;
                ninja = ninja.pose(28, u - 80.);
            }
        }
    } else if i <= 5 {
        if i == 1 {
            let gesto = m.map_or(j.pc.gesto_ninjamon, |m| m.inicio_gesto + q);
            ninja = ninja.pose(28, gesto.min(34.));
            if m.is_some() {
                fd = fd.pose(15, q.min(26.));
            }
        } else {
            fd = fd.pose(15, 26.);
        }
        if i > 1 || q >= 20. {
            ninja.angulo = olhar_gc(NIN_A, if i == 1 && q >= 30. { NIN_FC } else { NIN_FD });
        }
    } else {
        let marcha = m.filter(|m| i == 6 && m.passos[1] > 0.);
        let fim = marcha.map_or(0., |m| m.fim);
        let pe = volta_fc_ninjamon(id, q, fim);
        fc = AtorCanion::novo(id, pe, olhar_gc(pe, NIN_B));
        fd.angulo = olhar_gc(NIN_FD, NIN_B);
        ninja = AtorCanion::novo(175, NIN_B, olhar_gc(NIN_B, NIN_FD));
        if marcha.is_some() {
            let prox = volta_fc_ninjamon(id, q + 0.5, fim);
            fc.angulo = olhar_gc(pe, prox);
            fc = fc.pose(4, q);
            if q < 1. {
                ninja.pe = interpolar_gc(NIN_A, NIN_B, q);
                ninja = ninja.pose(4, q);
            }
        } else if i == 6 && m.is_some() {
            fd = fd.pose(19, q);
        } else if i == 7 || i == 8 {
            fd = fd.pose(19, (j.pc.gesto_ninjamon + q).min(60.));
        }
        if i == 8 && m.is_some() {
            if q >= 20. {
                ninja = ninja.pose(28, q - 20.);
            }
            mostrar = q < 40.;
        }
        if i == 9 {
            centro = interpolar_gc(NIN_DIALOGO, NIN_FD, q / 10.);
            zoom += 0.25 * (q / 10.).min(1.);
        }
    }
    // Dar espaço ao rosto de EIGA e ao chifre de Greymon no enquadramento.
    let abrir = if i == 0 {
        m.map_or(0., |a| ((a.q - (a.fim - 100.)) / 20.).clamp(0., 1.))
    } else if i <= 5 {
        1.
    } else if i == 6 {
        m.filter(|a| a.passos[1] > 0.)
            .map_or(0., |a| (1. - a.q / 8.).max(0.))
    } else {
        0.
    };
    if abrir > 0. {
        fc.pe.0 += 32. * abrir;
        if i <= 5 {
            fc.angulo = olhar_gc(fc.pe, NIN_A);
        }
    }
    let mut atores = vec![fd, fc];
    if mostrar {
        atores.push(ninja);
    }
    Some(PlanoCanion {
        centro,
        zoom,
        atores,
    })
}

#[cfg(test)]
mod teste_palco_ninja {
    use super::*;
    #[test]
    fn ninjamon_folhas_duas_nuvens_e_anuncio() {
        let mut r = vec![];
        for i in [0, 8] {
            let mut m = transicao_ninjamon(i, 5, (NIN_FD, NIN_FC), 0.).unwrap();
            let mut sons = vec![];
            while m.q < m.fim {
                let fim = (m.q + 1.75).min(m.fim);
                sons_ninjamon(i, 5, m, fim, &mut |n| sons.push(n));
                m.q = fim;
            }
            let m = transicao_ninjamon(i, 5, (NIN_FD, NIN_FC), 0.).unwrap();
            let mut lote = Vec::new();
            sons_ninjamon(i, 5, m, m.fim, &mut |n| lote.push(n));
            assert_eq!(sons, lote);
            r.extend(sons.into_iter().filter(|n| matches!(n, 111 | 112 | 12)));
        }
        assert_eq!(r, [111, 111, 112, 111, 12]);
    }
    #[test]
    fn ninjamon_parceiro_contorna_rival() {
        for id in [3, 5] {
            let fim = percurso_ninjamon(id, NIN_FC, NIN_FIM);
            assert_eq!(fim, 24.);
            assert_eq!(volta_fc_ninjamon(id, 0., fim), NIN_FC);
            assert_eq!(volta_fc_ninjamon(id, fim, fim), NIN_FIM);
            for q in 0..=24 {
                let pe = volta_fc_ninjamon(id, q as f32, fim);
                assert!((pe.0 - NIN_B.0).hypot(pe.1 - NIN_B.1) > 42.);
            }
        }
    }
    #[test]
    fn ninjamon_botoes_e_intervalo() {
        use crate::janela::*;
        let clique = |x, y| {
            escolha_ninjamon(Teclas {
                novas: CLICK,
                mouse: (x, y),
                ..Default::default()
            })
        };
        assert_eq!(clique(168, 574), Some(false));
        assert_eq!(clique(630, 652), Some(false));
        assert_eq!(clique(640, 612), None);
        assert_eq!(clique(648, 612), Some(true));
        assert_eq!(clique(700, 653), None);
    }
}
