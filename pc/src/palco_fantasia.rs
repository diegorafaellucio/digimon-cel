// OMOC02, DG.SCN 403472–404290. Cada gesto percorre a sua própria faixa.
// As coordenadas do piso vêm do MAP. A transformação em si pertence ao controlador.
const POLTRONA_EMON: Pe = (448.039, 240.950);
const ZIPER_FD: Pe = (491.164, 266.745);
const ZIPER_FC: Pe = (436.552, 254.905);
const PASSOS_EMON: &[u8; 36140] = include_bytes!("../recursos/dados/passos-brinquedos.dat");

fn tela_emon((x, z): Pe) -> Pe {
    let (x, z) = (x + 1800., z + 2600.);
    let k = 772. / (0.46725672 * x + 0.57109154 * 2600. + 0.67492637 * z);
    (
        320. + k * (0.82219219 * x - 0.56920998 * z),
        256. + k * (-0.32507101 * x + 0.82088638 * 2600. - 0.46954701 * z),
    )
}

fn chao_emon((x, y): Pe) -> Pe {
    let (u, v) = ((x - 320.) / 772., (y - 256.) / 772.);
    let k = 2600. / (0.57109154 + 0.82088638 * v);
    (
        -1800. + k * (0.46725672 + 0.82219219 * u - 0.32507101 * v),
        -2600. + k * (0.67492637 - 0.56920998 * u - 0.46954701 * v),
    )
}

// Deslocamentos #2 em oitavos de unidade. A fantasia não anda em #2,
// usamos os 25 pontos de #28, arquivados no índice 138.
fn avanco_emon(id: u32, q: f32) -> Pe {
    let b = &PASSOS_EMON[260 * id.min(138) as usize..];
    let n = b[2].saturating_sub(1) as usize;
    if n == 0 {
        return (0., 0.);
    }
    let q = q.max(0.);
    let ciclos = if b[1] == 0 {
        0.
    } else {
        (q / n as f32).floor()
    };
    let u = (q - ciclos * n as f32).min(n as f32);
    let ler = |k: usize, c: usize| {
        let j = 4 + 4 * k + 2 * c;
        i16::from_le_bytes([b[j], b[j + 1]]) as f32 / 8.
    };
    let f = |c| {
        ler(n, c) * ciclos
            + ler(u as usize, c) * (1. - u.fract())
            + ler((u as usize + 1).min(n), c) * u.fract()
    };
    (f(0), f(1))
}
fn queda_emon(q: f32) -> Pe {
    let (s, c) = (592. * std::f32::consts::PI / 2048.).sin_cos();
    let d = avanco_emon(138, q).0;
    (1057. - d * s, 162. - d * c)
}

fn marcha_emon(id: u32, ori: Pe, dest: Pe, q: f32) -> Pe {
    let a = chao_emon(ori);
    let (x, z) = (dest.0 - a.0, dest.1 - a.1);
    let n = x.hypot(z);
    let (d, l) = avanco_emon(id, q);
    if d >= n || n < 0.1 {
        return tela_emon(dest);
    }
    tela_emon((a.0 + (d * x - l * z) / n, a.1 + (d * z + l * x) / n))
}
fn prazo_emon(id: u32, ori: Pe, dest: Pe) -> f32 {
    let a = chao_emon(ori);
    let n = (dest.0 - a.0).hypot(dest.1 - a.1);
    for k in 0..=240 {
        if avanco_emon(id, k as f32).0 >= n {
            return k as f32;
        }
    }
    240.
}

// FC51 0500 aproxima Numemon da fantasia até o contato, sem atravessá-la.
// Usa o mesmo quadrado XZ de SLUS 800D50DC, somando os raios 130 + 180.
fn contato_emon(p: Pe) -> f32 {
    let dest = queda_emon(24.);
    for k in 1..=240 {
        let a = chao_emon(marcha_emon(11, p, dest, k as f32));
        if (a.0 - dest.0).abs().max((a.1 - dest.1).abs()) <= 310. {
            return (k - 1) as f32;
        }
    }
    240.
}

pub(crate) fn duracao_fantasia(i: u8, entrada: bool, t: Pe, p: Pe, id: u32) -> f32 {
    match (i, entrada) {
        (0, true) => 15.,
        (0, false) => 50. + prazo_emon(0, t, (1079., -180.)),
        (2, true) => contato_emon(p) + 5.,
        (2, false) | (3, true) => 10.,
        (4, false) => prazo_emon(id, p, (900., 90.)) + 50.,
        _ => 0.,
    }
}

pub(crate) fn sons_fala_fantasia(i: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    if i == 0 {
        for q in [17., 25.] {
            if de < q && ate >= q {
                tocar(18)
            }
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn sons_fantasia(
    i: u8,
    entrada: bool,
    de: f32,
    ate: f32,
    t: Pe,
    p: Pe,
    id: u32,
    tocar: &mut dyn FnMut(u8),
) {
    let fim = duracao_fantasia(i, entrada, t, p, id);
    if fim <= 0. || de >= ate {
        return;
    }
    for q in 0..=ate.min(fim).max(0.) as u32 {
        let k = (q as f32).max(0.001);
        if de >= k || ate < k || k >= fim {
            continue;
        }
        let mut emitir = |a, b, c| crate::atores::sons_brinquedos(a, b, c).for_each(&mut *tocar);
        match (i, entrada) {
            (0, false) if q < 40 => {
                emitir(0, 15, q);
                emitir(138, 28, q)
            }
            (0, false) if k < fim - 10. => emitir(0, 2, q - 40),
            (2, true) if k < fim - 5. => emitir(11, 2, q),
            (4, false) if k < fim - 50. => emitir(id, 2, q),
            (4, false) if k < fim - 30. => emitir(id, 25, q - (fim as u32 - 50)),
            (4, false) => emitir(id, 13, q - (fim as u32 - 30)),
            _ => {}
        }
    }
}

pub(crate) fn plano_fantasia(
    i: u8,
    entrada: bool,
    q: f32,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let q = q.max(0.);
    let tempo = tempo.max(0.);
    let pausa = if entrada { tempo } else { 0. };
    let tr = if i == 0 {
        if entrada {
            0.
        } else {
            q
        }
    } else {
        300.
    };
    let pe_urso = if tr == 0. {
        POLTRONA_EMON
    } else {
        tela_emon(queda_emon(tr))
    };
    let urso = AtorCanion::novo(138, pe_urso, -0.30706)
        .pose(if i == 0 && entrada { 31 } else { 28 }, tr.min(24.));
    // O controle PC permite ativar o gatilho de dentro do futuro ponto
    // de queda. Nesse caso o salto de surpresa abre espaço para a fantasia.
    // O ajuste é visual, some antes do destino FD4E e não toca a colisão.
    let recuo = if (t.0 - 437.).abs() < 35. && (t.1 - 273.).abs() < 33. {
        let f = ((tr - 2.) / 12.).clamp(0., 1.);
        let d = (473. - t.0).clamp(0., 44.);
        d * f * f * (3. - 2. * f)
    } else {
        0.
    };
    let a = (t.0 + recuo, t.1);
    let pe_t = if tr <= 40. {
        a
    } else if tr >= 290. {
        ZIPER_FD
    } else {
        let u = marcha_emon(0, t, (1079., -180.), tr - 40.);
        let resto = (1. - (tr - 40.) / prazo_emon(0, t, (1079., -180.)).max(1.)).clamp(0., 1.);
        (u.0 + recuo * resto, u.1)
    };
    let andou = tr >= 40. && tr < 40. + prazo_emon(0, t, (1079., -180.));
    let mut fd = if i == 0 && entrada {
        AtorCanion::novo(0, t, olhar_gc(t, pe_urso)).pose(16, q + tempo)
    } else if tr < 40. {
        AtorCanion::novo(0, pe_t, olhar_gc(pe_t, pe_urso)).pose(15, tr.min(26.))
    } else if andou {
        AtorCanion::novo(0, pe_t, olhar_gc(a, ZIPER_FD)).pose(2, tr - 40.)
    } else {
        AtorCanion::novo(0, pe_t, olhar_gc(pe_t, pe_urso)).pose(0, tempo)
    };
    let mut pe_p = p;
    let mut fc = AtorCanion::novo(id, p, olhar_gc(p, pe_urso)).pose(0, q + pausa);
    if i == 2 || i == 3 {
        let dur = contato_emon(p);
        let r = if i == 2 && entrada { q.min(dur) } else { dur };
        pe_p = marcha_emon(11, p, queda_emon(24.), r);
        if r >= dur {
            fd.angulo = olhar_gc(pe_t, pe_p)
        }
        let a = if i == 3 { 14 } else { 11 };
        fc = AtorCanion::novo(a, pe_p, olhar_gc(pe_p, pe_urso));
        fc = if r < dur {
            fc.pose(2, r)
        } else if i == 3 {
            AtorCanion::novo(14, pe_p, olhar_gc(pe_p, pe_t)).pose(0, q + pausa)
        } else {
            fc.pose(0, (q - dur).max(0.) + pausa)
        };
    } else if i == 5 || i == 4 && !entrada {
        let dur = prazo_emon(id, p, (900., 90.));
        let r = if i == 5 { dur + 50. + tempo } else { q };
        pe_p = if r >= dur {
            ZIPER_FC
        } else {
            marcha_emon(id, p, (900., 90.), r)
        };
        let destino = if r >= dur { pe_urso } else { ZIPER_FC };
        fc = AtorCanion::novo(id, pe_p, olhar_gc(pe_p, destino));
        fc = if r < dur {
            fc.pose(2, r)
        } else if r < dur + 20. {
            fc.pose(25, r - dur)
        } else {
            fc.pose(13, r - dur - 20.)
        };
        fd.angulo = olhar_gc(pe_t, pe_p)
    }
    let mut atores = vec![fd, fc];
    if i != 3 {
        atores.push(urso)
    }
    // A posição dos pés continua no piso, mesmo na câmera fechada.
    let cx = (pe_t.0 + pe_p.0 + pe_urso.0) / 3.;
    let cy = pe_t.1.max(pe_p.1).max(pe_urso.1);
    let zoom = (440. / (pe_p.0 - cx).abs().max((pe_t.0 - cx).abs()).max(1.)).clamp(2.35, 3.85);
    PlanoCanion {
        centro: (cx, (cy - 8.).min(pe_urso.1 + 35.)),
        zoom,
        atores,
    }
}

#[cfg(test)]
#[test]
fn fantasia_145_marcha_e_efeitos() {
    let (t, p) = ((433., 273.), (407., 281.));
    assert_eq!(avanco_emon(11, 20.), (344., 0.));
    assert_eq!(avanco_emon(138, 24.), (370., 0.));
    let z = tela_emon(queda_emon(24.));
    assert!((z.0 - 437.116).abs() < 0.02 && (z.1 - 275.395).abs() < 0.02);
    let dur = duracao_fantasia(0, false, t, p, 11);
    assert_eq!(dur, 68.);
    let fim = plano_fantasia(0, false, dur, 0., t, p, 11);
    assert!((fim.atores[0].pe.0 - ZIPER_FD.0).abs() < 0.01);
    let inicio = plano_fantasia(1, true, 0., 0., t, p, 11);
    assert_eq!(inicio.atores.len(), 3);
    let novo = plano_fantasia(3, true, 10., 0., t, p, 11);
    assert_eq!(novo.atores.len(), 2);
    assert_eq!(novo.atores[1].id, 14);
    let mut sons = vec![];
    sons_fantasia(0, false, 0., dur, t, p, 11, &mut |id| sons.push(id));
    assert_eq!(sons, vec![18, 7, 18, 18, 34, 18, 18]);
    let mut pausa = vec![];
    sons_fala_fantasia(0, 0., 17., &mut |id| pausa.push(id));
    sons_fala_fantasia(0, 17., 60., &mut |id| pausa.push(id));
    assert_eq!(pausa, vec![18, 18]);
}
