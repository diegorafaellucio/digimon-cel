// Encenação das salas da fábrica. O texto avança só ao terminar as
// esperas do DG.SCN. As ações de entrada não consomem uma segunda fala.
#[derive(Clone, Copy, Debug)]
struct AcaoFabrica {
    duracao: f32,
    sons: fn(u32, u8, bool, f32, f32, &mut dyn FnMut(u8)),
}
#[derive(Clone, Copy, Debug)]
pub struct MovimentoFabrica {
    pub(crate) q: f32,
    acao: AcaoFabrica,
    entrada: bool,
}

fn movimento_fabrica(cena: CenaFabrica, i: u8, entrada: bool, id: u32) -> Option<MovimentoFabrica> {
    use CenaFabrica::*;
    let acao = match cena {
        Andromon | Guarda(_) | Turno => acao_guardas(cena, i, entrada, id),
        Pane | Restaurado => acao_giromon(cena, i, entrada, id),
        Doente => None,
        Nevoa => Some(AcaoFabrica {
            duracao: match (i, entrada) {
                (0, true) => 20. + 30.,
                (0, false) => 45.,
                (1, false) => 20.,
                (3, false) => 1.,
                _ => return None,
            },
            sons: sons_nevoa_fabril,
        }),
        Numemon => Some(AcaoFabrica {
            duracao: match (i, entrada) {
                (0, true) => 20.,
                (1, false) => 40.,
                (2, false) => 50.,
                (4, true) => 36.,
                (11, false) => 15.,
                (13, false) => 60.,
                (14, false) => 10.,
                _ => return None,
            },
            sons: sons_numemon,
        }),
    }?;
    Some(MovimentoFabrica {
        q: 0.,
        acao,
        entrada,
    })
}

pub fn abrir_plano_fabrica(j: &mut crate::jogo::Jogo) {
    let Some((cena, i)) = j.f.campanha.fala_fabrica() else {
        return;
    };
    if matches!((cena, i), (CenaFabrica::Pane, 6) | (CenaFabrica::Nevoa, 0)) {
        j.pc.tempo_fabrica = 0.;
    }
    j.pc.cena_fabrica = movimento_fabrica(cena, i, true, j.f.amigo);
}

fn concluir_fabrica(j: &mut crate::jogo::Jogo, cena: CenaFabrica, i: u8) {
    use CenaFabrica::*;
    match (cena, i) {
        (Pane, 5) => {
            // A luta precisa conservar a última página para receber a vitória.
            let k = crate::janela::Teclas {
                novas: crate::janela::OK,
                ..Default::default()
            };
            if avancar_tunel(j, k) {
                return;
            }
        }
        (Pane, 7) => j.pc.retomada_canion = Some((160, GIRO_FD, Some(GIRO_FC))),
        (Nevoa, 3) => j.pc.retomada_canion = Some((220, NEVOA_FD, Some(NEVOA_FC))),
        (Numemon, 14) => j.pc.retomada_canion = Some((220, ESGOTO_FD, Some(ESGOTO_FC))),
        _ => {}
    }
    if !crate::original::continuacao(j) {
        j.modo = crate::jogo::Modo::Atlas;
    }
}
pub fn animar_fabrica(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    use CenaFabrica::*;
    let Some((cena, i)) = j.f.campanha.fala_fabrica() else {
        return false;
    };
    let mut delta = dt.max(0.) * 20.;
    let de = j.pc.tempo_fabrica;
    if cena == Pane && i == 6 {
        j.pc.tempo_fabrica = (de + delta).min(31.);
        delta = (delta - (j.pc.tempo_fabrica - de)).max(0.);
    }
    if cena == Nevoa
        && (i > 0
            || matches!(
                j.pc.cena_fabrica,
                Some(MovimentoFabrica { entrada: false, .. })
            ))
    {
        j.pc.tempo_fabrica += delta;
        som_clipe_esgoto(j.f.amigo, 23, de, j.pc.tempo_fabrica, &mut |n| s.efeito(n));
    }
    if let Some(mut m) = j.pc.cena_fabrica {
        let fim = (m.q + delta).min(m.acao.duracao);
        (m.acao.sons)(j.f.amigo, i, m.entrada, m.q, fim, &mut |n| s.efeito(n));
        if fim + 0.0001 >= m.acao.duracao {
            j.pc.cena_fabrica = None;
            if !m.entrada {
                concluir_fabrica(j, cena, i);
            }
        } else {
            m.q = fim;
            j.pc.cena_fabrica = Some(m);
        }
        return true;
    }
    let q = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    let ate = j.pc.tempo_fala * 20.;
    sons_leitura_guardas(cena, i, q, ate, &mut |n| s.efeito(n));
    if cena == Numemon && i == 3 && q < 5. && ate >= 5. {
        if let Some(n) = crate::atores::voz_numemon(j.f.amigo, 45) {
            s.efeito(n);
        }
    }
    if cena == Nevoa && i == 2 {
        som_clipe_esgoto(0, 16, 20. + q, 20. + ate, &mut |n| s.efeito(n));
    }
    if !k.nova(OK | CLICK | VOLTAR) {
        return false;
    }
    if let Some(m) = movimento_fabrica(cena, i, false, j.f.amigo) {
        if (cena, i) == (Pane, 7) {
            j.f.campanha.concluir_pane();
        }
        j.pc.cena_fabrica = Some(m);
        return true;
    }
    false
}
pub fn quadro_fabrica(j: &crate::jogo::Jogo, area: usize, t: Pe, p: Pe) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    use CenaFabrica::*;
    let (cena, i) = j.f.campanha.fala_fabrica()?;
    let (m, tempo, id) = (j.pc.cena_fabrica, j.pc.tempo_fala * 20., j.f.amigo);
    Some(match (area, cena) {
        (155, Turno | Guarda(_)) | (157, Andromon) => palco_guardas(j, cena, i, m, tempo, t, p, id),
        (159, Restaurado) | (160, Pane) => palco_giromon(j, cena, i, m, tempo, t, p, id),
        (220, Numemon | Nevoa | Doente) => {
            palco_esgoto(cena, i, m, tempo, j.pc.tempo_fabrica, t, p, id)
        }
        _ => return None,
    })
}

const NEVOA_FD: Pe = (522.196, 282.702);
const NEVOA_FC: Pe = (477.803, 307.233);
const ESGOTO_FD: Pe = (570.510, 321.287);
const ESGOTO_FC: Pe = (492.712, 300.331);
const NUMEMON_INICIO: Pe = (728.974, 364.256);
const NUMEMON_FINAL: Pe = (635.035, 338.742);
fn som_clipe_esgoto(id: u32, anim: u8, a: f32, b: f32, tocar: &mut dyn FnMut(u8)) {
    if b < 0. || b <= a {
        return;
    }
    for q in a.max(0.).floor() as u32..=b.floor() as u32 {
        let t = (q as f32).max(0.001);
        if a < t && t <= b {
            if let Some(n) = crate::atores::som_fatorial(id, anim, q) {
                tocar(n);
            }
        }
    }
}
fn sons_nevoa_fabril(id: u32, i: u8, entrada: bool, a: f32, b: f32, tocar: &mut dyn FnMut(u8)) {
    if entrada && i == 0 {
        for n in [0, id] {
            som_clipe_esgoto(n, 2, a - 20., b - 20., tocar);
        }
    }
}
fn sons_numemon(id: u32, i: u8, entrada: bool, a: f32, b: f32, tocar: &mut dyn FnMut(u8)) {
    let cruzou = |q: f32| a < q && q <= b;
    match (i, entrada) {
        (1, false) if cruzou(20.) => tocar(80),
        (2, false) => {
            if cruzou(10.) {
                tocar(79);
                tocar(80);
            }
            for q in [4, 27, 37] {
                if cruzou(10. + q as f32) {
                    if let Some(n) = crate::atores::voz_numemon(id, q) {
                        tocar(n);
                    }
                }
            }
        }
        (4, true) => {
            for n in [0, id, 135] {
                som_clipe_esgoto(n, 2, a, b.min(30.999), tocar);
            }
        }
        (13, false) => {
            for q in 0..6 {
                let base = q as f32 * 10.;
                som_clipe_esgoto(
                    135,
                    4,
                    a - base,
                    (b - base).min(9.999).min(54. - base),
                    tocar,
                );
            }
            if cruzou(60.) {
                tocar(12);
            }
        }
        _ => {}
    }
}
fn fuga_numemon(q: f32) -> AtorCanion {
    // 567366 reemite a marcha a cada dez ciclos. O ponto na parede faz
    // parte da cena. Não mover o jogador nem disparar a porta do mapa.
    let r = (q / 10.).floor().clamp(0., 6.);
    let local = q - 10. * r;
    let f = ((r * 590. + crate::atores::avanco_corrida(135, local)) / 3040.50).min(1.);
    let (x, z) = (2795. - 2932. * f, -771. + 805. * f);
    let d = 1081. / (-0.42274025 * x + 0.77502380 * z + 8107.218631);
    let pe = (
        448. + d * (0.87789557 * x + 0.47885213 * z - 989.627737),
        256. + d * (0.22492230 * x - 0.41235755 * z - 462.215329),
    );
    let ator = AtorCanion::novo(135, pe, -2.21605);
    if f < 1. {
        ator.pose(4, local)
    } else {
        ator
    }
}
fn palco_esgoto(
    cena: CenaFabrica,
    i: u8,
    m: Option<MovimentoFabrica>,
    tempo: f32,
    relogio: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    use CenaFabrica::*;
    let q = m.map(|a| a.q);
    let entrada = m.filter(|a| a.entrada).map(|a| a.q);
    let saida = m.filter(|a| !a.entrada).map(|a| a.q);
    let mut num = AtorCanion::novo(135, NUMEMON_INICIO, -1.9944);
    let mut atores = Vec::with_capacity(3);
    let (centro, zoom) = if cena == Nevoa {
        let u = entrada.unwrap_or(50.) - 20.;
        let mut fd = marcha_mar(0, t, NEVOA_FD, u, 30., 2, NUMEMON_INICIO);
        let mut fc = marcha_mar(id, p, NEVOA_FC, u, 30., 2, NEVOA_FD);
        if i >= 1 || saida.is_some() {
            fc = fc.pose(23, relogio);
            if relogio >= 40. {
                fd.angulo = olhar_gc(fd.pe, fc.pe);
            }
        }
        if i == 1 && saida.is_some() {
            fd = fd.pose(16, saida.unwrap());
        }
        if i == 2 {
            fd = fd.pose(16, 20. + tempo);
        }
        atores.extend([fd, fc, num]);
        ((559., 350.), 2.)
    } else if cena == Doente {
        let fd = interpolar_gc(t, (666., 342.), 0.75);
        let fc = (fd.0 - 71., fd.1 - 32.);
        num.angulo = olhar_gc(num.pe, fd);
        atores.extend([
            AtorCanion::novo(0, fd, olhar_gc(fd, num.pe)),
            AtorCanion::novo(id, fc, olhar_gc(fc, num.pe)),
            num,
        ]);
        ((665., 365.), 2.35)
    } else if i < 4 {
        let f = if i == 1 {
            saida.unwrap_or(0.) / 20.
        } else if i >= 2 {
            1.
        } else {
            0.
        };
        let fd = t;
        let fc = if (t.0 - p.0).hypot(t.1 - p.1) < 60. {
            (t.0 - 64., t.1 - 22.)
        } else {
            p
        };
        if i == 3 || i == 2 && saida.is_some() {
            num.angulo = olhar_gc(num.pe, fd);
        }
        // O #15 do ENUM não contém dados. A máquina mantém a pose até #28.
        if i == 3 {
            num = num.pose(28, 40. + tempo);
        } else if i == 2 && saida.is_some_and(|u| u >= 10.) {
            num = num.pose(28, saida.unwrap() - 10.);
        }
        atores.extend([
            AtorCanion::novo(0, fd, olhar_gc(fd, num.pe)),
            AtorCanion::novo(id, fc, olhar_gc(fc, num.pe)),
            num,
        ]);
        (
            interpolar_gc(
                (fd.0, fd.1.max(fc.1).max(num.pe.1) + 18.),
                (574.299, 369.),
                f,
            ),
            1.86,
        )
    } else {
        let u = entrada.unwrap_or(36.);
        num = marcha_mar(135, NUMEMON_INICIO, NUMEMON_FINAL, u, 31., 2, ESGOTO_FD);
        if i == 13 && saida.is_some() {
            num = fuga_numemon(saida.unwrap());
        }
        if i == 14 {
            num = fuga_numemon(60.);
        }
        let mut fd = marcha_mar(0, t, ESGOTO_FD, u, 31., 2, num.pe);
        let mut fc = marcha_mar(id, p, ESGOTO_FC, u, 31., 2, num.pe);
        // Deixar Numemon passar ao fundo e devolver os pontos do MAP
        // durante a volta da câmera, antes de entregar o comando ao jogador.
        let abrir = match i {
            13 => (saida.unwrap_or(0.) / 7.).min(1.),
            14 => 1. - q.unwrap_or(0.) / 10.,
            _ => 0.,
        };
        if abrir > 0. {
            fd.pe.1 += 54. * abrir;
            fc.pe.1 += 67. * abrir;
            fd.angulo = olhar_gc(fd.pe, num.pe);
            fc.angulo = olhar_gc(fc.pe, num.pe);
        }
        if i == 11 && saida.is_some() {
            fd = fd.pose(19, saida.unwrap());
        }
        if i == 12 {
            fd = fd.pose(19, 15. + tempo);
        }
        atores.extend([fd, fc]);
        if i < 14 {
            atores.push(num);
        }
        let fim = if i == 14 { q.unwrap_or(0.) / 10. } else { 0. };
        let passagem = if i == 14 {
            1.
        } else if i == 13 {
            (saida.unwrap_or(0.) / 22.).min(1.)
        } else {
            0.
        };
        (
            interpolar_gc(
                (574.299 - 70. * passagem, 351. + 21. * passagem),
                ESGOTO_FD,
                fim,
            ),
            2.05 - 0.25 * passagem + 0.7 * fim,
        )
    };
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}

#[cfg(test)]
mod testes_palco_fabrica {
    use super::*;
    #[test]
    fn fatorial_numemon_saida_com_seis_ordens_e_anuncio_unico() {
        for (tempo, pe) in [(0., NUMEMON_FINAL), (60., (303.679, 189.087))] {
            let p = fuga_numemon(tempo).pe;
            assert!((p.0 - pe.0).hypot(p.1 - pe.1) < 0.02, "{p:?}");
        }
        let mut sons = vec![];
        for t in [0., 17., 34., 51.] {
            sons_numemon(5, 13, false, t, (t + 17.).min(60.), &mut |n| sons.push(n));
        }
        assert_eq!(sons.iter().filter(|n| **n == 12).count(), 1);
        assert_eq!(sons.last(), Some(&12));
        let cena = palco_esgoto(
            CenaFabrica::Numemon,
            14,
            None,
            0.,
            0.,
            NEVOA_FD,
            NEVOA_FC,
            5,
        );
        assert!(cena.atores.iter().all(|a| a.id != 135));
    }
}
