// OMOC03, script 146. Coordenadas de mapa em pixels no piso e ângulos
// de perfil em radianos. As marchas usam a mesma tabela de OMOC02.
const FD_TIN: Pe = (375.854, 271.996);
const HAGU_TIN: Pe = (370.429, 193.225);
const LIDER_TIN: Pe = (455.648, 263.583);
const SAIDA_TIN: [Pe; 2] = [(1420., -1086.), (-1394., 774.)];
const CORAL_TIN: [Pe; 2] = [(248., -447.), (-747., 459.)];

fn tela_tin((x, z): Pe) -> Pe {
    let w = z + 4400.;
    let k = 927. / (0.56652882 * 3100. + 0.82404192 * w);
    (
        384. + k * x,
        320. + k * (0.82404192 * 3100. - 0.56652882 * w),
    )
}
fn piso_tin((x, y): Pe) -> Pe {
    let (u, v) = ((x - 384.) / 927., (y - 320.) / 927.);
    let k = 3100. / (0.56652882 + 0.82404192 * v);
    (k * u, -4400. + k * (0.82404192 - 0.56652882 * v))
}
fn marcha_tin(id: u32, a: Pe, b: Pe, q: f32) -> (Pe, bool) {
    let n = (b.0 - a.0).hypot(b.1 - a.1);
    let d = avanco_emon(id, q).0;
    if n <= d + 0.01 {
        return (tela_tin(b), false);
    }
    (tela_tin(interpolar_gc(a, b, d / n)), true)
}
fn prazo_tin(t: Pe) -> f32 {
    let (x, z) = piso_tin(t);
    (((x + 52.).hypot(z - 650.) - 0.01) / 20.).ceil().max(0.)
}

pub(crate) fn duracao_tinmon(
    i: u8,
    _bis: bool,
    formados: bool,
    entrada: bool,
    t: Pe,
    _p: Pe,
    _id: u32,
) -> f32 {
    match (i, entrada) {
        (0, true) => prazo_tin(t) + 5. + 35.,
        (1, true) => 10.,
        (3, true) => 40.,
        (4, true) if !formados => 100.,
        (4..=9, true) | (9, false) => 10.,
        (14 | 15 | 33..=35, true) => 1.,
        (15, false) | (26, true) => 15.,
        (16, true) => prazo_tin(t) + 5.,
        _ => 0.,
    }
}

pub(crate) fn sons_fala_tinmon(
    i: u8,
    _bis: bool,
    _formados: bool,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if de >= ate {
        return;
    }
    let (ator, anim, desloc) = match i {
        0 | 3 => (0, 16, 15),
        4..=9 => (123, 29, 10),
        _ => return,
    };
    for q in (de.max(0.) as u32 + 1)..=(ate as u32) {
        crate::atores::sons_brinquedos(ator, anim, q + desloc).for_each(&mut *tocar)
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sons_tinmon(
    i: u8,
    bis: bool,
    formados: bool,
    entrada: bool,
    de: f32,
    ate: f32,
    t: Pe,
    p: Pe,
    id: u32,
    tocar: &mut dyn FnMut(u8),
) {
    let fim = duracao_tinmon(i, bis, formados, entrada, t, p, id);
    if !entrada || fim <= 0. || de >= ate {
        return;
    }
    let marcha = prazo_tin(t) as u32;
    for q in de.max(0.) as u32..=ate.min(fim) as u32 {
        let k = (q as f32).max(0.001);
        if k <= de || k > ate {
            continue;
        }
        let mut emitir =
            |ator, a, f| crate::atores::sons_brinquedos(ator, a, f).for_each(&mut *tocar);
        match i {
            0 | 16 if q < marcha => emitir(0, 2, q),
            0 if (marcha + 5..marcha + 25).contains(&q) => emitir(0, 15, q - marcha - 5),
            0 if q == marcha + 25 => tocar(223),
            1 | 34 | 35 if q == 0 => tocar(226),
            3 | 14 | 33 if q == 0 => tocar(225),
            4..=9 if k == fim => tocar(226),
            // As três instâncias emitem o mesmo som no mesmo instante.
            4..=9 if k < fim - 10. => emitir(123, 2, q),
            4..=9 => emitir(123, 29, q - (fim as u32 - 10)),
            15 if q == 0 => tocar(12),
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn plano_tinmon(
    i: u8,
    bis: bool,
    formados: bool,
    entrada: bool,
    q: f32,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let q = q.max(0.);
    let u = q + if entrada { tempo.max(0.) } else { 0. };
    let resgate = i <= 15 && !bis;
    let esperando = (0..=3).contains(&i);
    let marcha = prazo_tin(t);
    let (pt, andando) = if matches!(i, 0 | 16) {
        marcha_tin(0, piso_tin(t), (-52., 650.), q)
    } else if resgate {
        (FD_TIN, false)
    } else {
        (t, false)
    };
    let surgiu = if i == 0 {
        q >= marcha + 5.
    } else {
        matches!(i,1..=15|19|20|33..=35)
    };
    // Gesto 29 sobre o tabuleiro. A imagem de HAGU ocuparia o mesmo
    // espaço do treinador (6,25 px entre pés). Afastar apenas a silhueta
    // até o #6C, que a leva ao encaixe original da máquina.
    let trilho = if i < 3 {
        0.
    } else if i == 3 {
        (q / 20.).min(1.)
    } else {
        1.
    };
    let mut h = tela_tin(interpolar_gc((-92., 657.), (-100., 1758.), trilho));
    h.0 -= 37. * (1. - trilho);
    let ligados = if i == 4 && entrada && !formados {
        q
    } else if formados || (4..=15).contains(&i) {
        90.
    } else {
        0.
    };
    let canto = (4..=9).contains(&i) && entrada && ligados >= 90.;
    let orientacao = if i == 33 || esperando && surgiu {
        h
    } else if matches!(i, 34 | 35) {
        let n = (i - 34) as usize;
        tela_tin(if formados { CORAL_TIN[n] } else { SAIDA_TIN[n] })
    } else if matches!(i, 4..=13) {
        HAGU_TIN
    } else {
        LIDER_TIN
    };
    let mut fd = AtorCanion::novo(0, pt, olhar_gc(pt, orientacao)).pose(0, u);
    if andando {
        fd.angulo = olhar_gc(t, FD_TIN);
        fd = fd.pose(2, q);
    } else if matches!(i, 0 | 16) && q < marcha + 5. {
        fd.angulo = 3.11552;
    } else if i == 0 {
        let r = (u - marcha - 5.).max(0.);
        fd = if r < 20. {
            fd.pose(15, r)
        } else {
            fd.pose(16, r - 20.)
        };
    } else if i == 3 && q >= 25. {
        fd = fd.pose(16, u - 25.)
    } else if i == 26 {
        fd = fd.pose(25, u)
    }
    let fc = AtorCanion::novo(id, p, olhar_gc(p, orientacao)).pose(0, u);
    let mut atores = vec![fd, fc];
    if surgiu {
        let (anim, v) = match i {
            0 => (29, (u - marcha - 5.).max(0.)),
            1 | 2 => (29, 35. + u),
            3 if q < 25. => (29, 45. + u),
            3 => (30, u - 25.),
            4..=15 if !bis => (30, 15. + u),
            _ => (29, u),
        };
        let a = if trilho < 1. {
            std::f32::consts::PI
        } else {
            0.
        };
        atores.push(AtorCanion::novo(122, h, a).pose(anim, v))
    }
    let coro = |pe: Pe, a: f32| {
        let mut ator = AtorCanion::novo(123, pe, a);
        ator = if canto {
            ator.pose(29, (u - if i == 4 && !formados { 90. } else { 0. }).max(0.))
        } else {
            ator.pose(0, u)
        };
        ator
    };
    atores.push(coro(
        LIDER_TIN,
        if i >= 17 && i < 33 || i >= 14 && i <= 16 {
            olhar_gc(LIDER_TIN, pt)
        } else {
            -1.0668
        },
    ));
    for n in 0..2 {
        let (pe, anda) = marcha_tin(123, SAIDA_TIN[n], CORAL_TIN[n], ligados);
        let pronto = tela_tin(CORAL_TIN[n]);
        let a = if i == 34 + n as u8 {
            olhar_gc(pe, pt)
        } else if ligados == 0. {
            [-2.07476, 1.0668][n]
        } else if anda {
            olhar_gc(pe, pronto)
        } else {
            olhar_gc(pe, (371., 314.))
        };
        atores.push(if anda && i == 4 {
            AtorCanion::novo(123, pe, a).pose(2, ligados)
        } else {
            coro(pe, a)
        });
    }
    let centro_dupla = (
        if esperando {
            (pt.0 + p.0 + 332.6 + LIDER_TIN.0) * 0.25
        } else {
            (pt.0 + p.0 + orientacao.0) / 3.
        },
        pt.1.max(p.1).max(orientacao.1) - 6.,
    );
    let afastamento = (pt.0 - p.0).abs().max((pt.0 - orientacao.0).abs());
    let alto = if i == 33 {
        102.
    } else {
        pt.1.min(p.1).min(orientacao.1) - 67.
    };
    let zoom_dupla = (610. / afastamento.max(1.))
        .min(387. / (centro_dupla.1 - alto).max(1.))
        .clamp(1.69, 3.16);
    let abertura = if i == 3 {
        q / 18.
    } else if i == 4 && bis {
        q / 10.
    } else if i == 15 && !entrada {
        1. - q / 15.
    } else if (4..=15).contains(&i) {
        1.
    } else {
        0.
    };
    let v = abertura.clamp(0., 1.);
    let (centro_largo, zoom_largo) = ((381., 340.), 1.695);
    PlanoCanion {
        centro: interpolar_gc(centro_dupla, centro_largo, v),
        zoom: zoom_dupla + (zoom_largo - zoom_dupla) * v,
        atores,
    }
}
// SLUS 80104498 e 800E1510. O suporte de ETCNA/GAND.TMD está presente
// desde OMOC03 / 254. A engrenagem móvel é um ator separado.
pub(crate) fn gand_tinmon(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera) {
    use crate::tela::{H, W};
    const B: &[u8; 15626] = include_bytes!("../recursos/dados/gand.dat");
    let (cx, cy) = cam.tela((370.4, 197.));
    if cx < -62. * cam.zoom
        || cy < -5. * cam.zoom
        || cx > W as f32 + 62. * cam.zoom
        || cy > H as f32 + 115. * cam.zoom
    {
        return;
    }
    // A profundidade é a altura local sobre o tabuleiro, com a mesma
    // convenção de z usada por paisagem e atores. Vidro por último.
    for vidro in [false, true] {
        for face in B[11044..].chunks_exact(29) {
            if (face[1] & 2 != 0) != vidro {
                continue;
            }
            let ler = |k: usize| {
                let v = &face[2 + 9 * k..];
                let f = |i: usize| i16::from_le_bytes([v[i], v[i + 1]]) as f32 / 64.;
                let (x, y) = cam.tela((f(0), f(2)));
                [x, y, f(4), v[6] as f32, v[7] as f32, v[8] as f32]
            };
            let (a, b, c) = (ler(0), ler(1), ler(2));
            let (dx, dy, ex, ey) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
            let det = dx * ey - dy * ex;
            if det < 0.01 {
                continue;
            }
            let x0 = a[0].min(b[0]).min(c[0]).max(0.) as usize;
            let x1 = a[0].max(b[0]).max(c[0]).ceil().min(W as f32) as usize;
            let y0 = a[1].min(b[1]).min(c[1]).max(0.) as usize;
            let y1 = a[1].max(b[1]).max(c[1]).ceil().min(H as f32) as usize;
            for y in y0..y1 {
                let py = y as f32 + 0.5 - a[1];
                for x in x0..x1 {
                    let px = x as f32 + 0.5 - a[0];
                    let u = (px * ey - py * ex) / det;
                    let v = (py * dx - px * dy) / det;
                    if u < -0.0001 || v < -0.0001 || u + v > 1.0001 {
                        continue;
                    }
                    let l = |i: usize| a[i] + u * (b[i] - a[i]) + v * (c[i] - a[i]);
                    let j = y * W + x;
                    let z = l(2);
                    if t.z[j] > z + 0.02 {
                        continue;
                    }
                    let col = if face[0] == 4 {
                        0x1ce7u16
                    } else {
                        let tx = l(3).round().clamp(0., 247.) as usize;
                        let ty = l(4).round().clamp(0., 87.) as usize;
                        let n = (B[132 + 124 * ty + tx / 2] >> ((tx % 2) * 4)) & 15;
                        let k = 4 + 32 * face[0] as usize + 2 * n as usize;
                        u16::from_le_bytes([B[k], B[k + 1]])
                    };
                    if col == 0 {
                        continue;
                    }
                    let luz = l(5) * (255. / (31. * 128.));
                    let canal = |i: u32| (((col >> i) & 31) as f32 * luz).min(255.) as u32;
                    let cor = (canal(0) << 16) | (canal(5) << 8) | canal(10);
                    t.px[j] = if vidro && col & 0x8000 != 0 {
                        crate::tela::lerp(t.px[j], cor, 164)
                    } else {
                        cor
                    };
                    t.z[j] = z;
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn tinmon_146_marcha_mecanismo_e_reprise() {
    let (t, p) = ((436.0154, 306.7136), (410., 322.));
    let a = |i, bis, formados, entrada| duracao_tinmon(i, bis, formados, entrada, t, p, 14);
    let inicio = a(0, false, false, true);
    assert!(inicio > 40.);
    for (i, n) in [
        (1, 10.),
        (2, 0.),
        (3, 40.),
        (4, 100.),
        (5, 10.),
        (9, 10.),
        (10, 0.),
        (14, 1.),
        (15, 1.),
        (26, 15.),
    ] {
        assert_eq!(a(i, false, false, true), n)
    }
    assert_eq!(a(4, true, true, true), 10.);
    assert_eq!(a(4, true, false, true), 100.);
    assert_eq!(a(9, true, true, false), 10.);
    assert_eq!(a(15, false, true, false), 15.);
    let plano = |i, bis, formados, q| plano_tinmon(i, bis, formados, true, q, 0., t, p, 14);
    let inicio_0 = plano(0, false, false, 0.);
    assert_eq!(inicio_0.atores.len(), 5);
    let a0 = plano(0, false, false, inicio);
    assert_eq!(a0.atores.len(), 6);
    assert!((a0.atores[0].pe.0 - FD_TIN.0).abs() < 0.002);
    assert_eq!(a0.atores[0].clipe, Some((16, 15.)));
    let a3 = plano(3, false, false, 40.);
    let e = a3.atores[2].pe;
    assert_eq!(a3.atores[2].clipe, Some((30, 15.)));
    assert!((e.0 - HAGU_TIN.0).abs() < 0.002 && (e.1 - HAGU_TIN.1).abs() < 0.002);
    let a4 = plano(4, false, false, 100.);
    let bis = plano(4, true, true, 10.);
    let nc = plano(4, true, false, 100.);
    for ator in &a4.atores[3..] {
        assert_eq!(a4.pose(123, ator.pe), Some((29, 10.)));
        assert_eq!(bis.pose(123, ator.pe), Some((29, 10.)));
        assert_eq!(nc.pose(123, ator.pe), Some((29, 10.)));
    }
    assert_eq!(a4.atores[0].pe, FD_TIN);
    assert_eq!(bis.atores[0].pe, t);
    assert_eq!(plano(33, false, true, 1.).atores[2].clipe, Some((29, 1.)));
    assert!(plano(21, false, false, 0.)
        .atores
        .iter()
        .all(|a| a.id != 122));
    assert_eq!(
        plano(26, false, false, 15.).atores[0].clipe,
        Some((25, 15.))
    );
    for (k, (x, y)) in [(429.854, 378.249), (263.785, 288.098)]
        .into_iter()
        .enumerate()
    {
        let a = a4.atores[4 + k].pe;
        assert!((a.0 - x).abs() < 0.002 && (a.1 - y).abs() < 0.002);
    }
}

#[cfg(test)]
#[test]
fn tinmon_146_som_na_espera_e_sem_triplicar_o_coral() {
    let (t, p) = ((436.0154, 306.7136), (410., 322.));
    let tocar = |i, bis, fp| {
        let limite = duracao_tinmon(i, bis, fp, true, t, p, 14);
        let mut v = vec![];
        for k in 0..limite as u32 {
            sons_tinmon(
                i,
                bis,
                fp,
                true,
                k as f32,
                (k + 1) as f32,
                t,
                p,
                14,
                &mut |som| v.push(som),
            )
        }
        v
    };
    assert!(tocar(0, false, false).ends_with(&[18, 18, 18, 223]));
    assert_eq!(tocar(3, false, false), [225]);
    let a = tocar(4, false, false);
    assert_eq!(a.len(), 26);
    assert_eq!(a.last(), Some(&226));
    assert_eq!(tocar(4, true, true), [230, 230, 226]);
    assert_eq!(tocar(14, false, true), [225]);
    assert_eq!(tocar(15, false, true), [12]);
    assert_eq!(tocar(34, false, true), [226]);
    let mut v = vec![];
    for (de, ate) in [(0., 6.), (6., 14.), (14., 30.)] {
        sons_fala_tinmon(9, true, true, de, ate, &mut |som| v.push(som))
    }
    assert_eq!(v, [230, 230, 230, 230]);
    v.clear();
    sons_fala_tinmon(0, false, false, 0., 60., &mut |som| v.push(som));
    assert_eq!(v, [18, 18]);
}
