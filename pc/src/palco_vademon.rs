// MIHA06, seção 190 de DG.SCN. Os alvos são X,Z do roteiro, não os
// pixels do MAP. Projetar depois de percorrer a curva de marcha ou corrida.
const VA_FD2: Pe = (350., -50.);
const VA_FD3: Pe = (350., 50.);
const VA_FD: Pe = (-550., 50.);
const VA_FC: Pe = (-750., -50.);
const VA_TRAJETO: [Pe; 6] = [
    (0., 2350.),
    (225., 1066.),
    (-275., 1066.),
    (-63., 453.),
    (-126., 409.),
    (155., -1177.),
];
// Duração até tocar o destino a cada comando. No último a espera explícita
// 0067 de 20 quadros começa junto com a marcha de quatro quadros.
const VA_TEMPOS: [u32; 5] = [0, 29, 54, 87, 107];

fn va_projetar((x, z): Pe) -> Pe {
    let (x, z) = (x - 352., z + 5522.);
    let d = 1511. / (-0.04021865 * x + 0.63839611 * 4254. + 0.76865653 * z);
    (
        320. + d * (0.99863394 * x + 0.05225183 * z),
        384. + d * (0.03335737 * x + 0.769708 * 4254. - 0.63752402 * z),
    )
}
fn va_solo((x, y): Pe) -> Pe {
    let (u, v) = ((x - 320.) / 1511., (y - 384.) / 1511.);
    let f = 4254. / (0.63839611 + 0.769708 * v);
    (
        352. + f * (-0.04021865 + 0.99863394 * u + 0.03335737 * v),
        -5522. + f * (0.76865653 + 0.05225183 * u - 0.63752402 * v),
    )
}
fn va_dist(a: Pe, b: Pe) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn va_duracao_fc(id: u32, p: Pe) -> f32 {
    let d = va_dist(va_solo(p), VA_FC);
    let avanco = |v: f32| crate::atores::avanco_corrida(id, v);
    if avanco(200.) <= 0. {
        return (d / 20.).ceil();
    }
    (0..=200).find(|&n| avanco(n as f32) >= d).unwrap_or(200) as f32
}
fn va_tempo(i: u8, entrada: bool, id: u32, (t, p): (Pe, Pe)) -> f32 {
    match (i, entrada) {
        (2, true) => (va_dist(va_solo(t), VA_FD2) / 20.).ceil() + 20.,
        (3, true) => (va_dist(va_solo(t), VA_FD3) / 50.).ceil() + 20.,
        (3, false) => 18.,
        (4, false) | (14, false) => 20.,
        (5, false) => 1.,
        (6, false) => va_duracao_fc(id, p).max(20.) + VA_TEMPOS[4] as f32,
        (12, false) | (17, false) => 30.,
        (13, false) => 40.,
        (18, false) => 60.,
        (21, false) => 10.,
        _ => 0.,
    }
}
fn duracao_vademon(j: &crate::jogo::Jogo, i: u8, entrada: bool) -> f32 {
    va_tempo(
        i,
        entrada,
        j.f.amigo,
        j.pc.origem_vademon
            .unwrap_or(((196.299, 329.922), (150., 330.))),
    )
}

// 005A do banco de ambiente 2 e comandos sonoros dos MMD. Cada emissão
// de 054E reinicia o contador do clipe, inclusive na saída do visitante.
fn va_marcas_fala(i: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    let marcas = match i {
        5 | 6 => [12., 20.], // BOYS #16, 20 ciclos antes de abrir 5
        13 => [4., 9.],      // BOYS #15, 10 ciclos antes de abrir 13
        _ => return,
    };
    for q in marcas {
        if de < q && q <= ate {
            tocar(18);
        }
    }
}
fn sons_fala_vademon(_j: &crate::jogo::Jogo, i: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    va_marcas_fala(i, de, ate, tocar);
}
fn va_marcas(
    id: u32,
    p: Pe,
    fala: f32,
    i: u8,
    m: MovimentoVademon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    let ate = ate.min(m.fim);
    if i == 13 && !m.entrada {
        va_marcas_fala(i, fala + m.q, fala + ate, tocar);
        return;
    }
    for q in (m.q as u32)..=ate as u32 {
        let instante = (q as f32).max(0.001);
        if !(m.q < instante && instante <= ate) {
            continue;
        }
        match (i, m.entrada) {
            (2 | 3, true) if (q as f32) < m.fim - 20. => {
                if let Some(s) = crate::atores::som_leomon(0, i, q) {
                    tocar(s);
                }
            }
            (3, false) if q < 18 => {
                if let Some(s) = crate::atores::som_leomon(0, 3, q) {
                    tocar(s);
                }
            }
            (5, false) if q == 0 => tocar(153),
            (6, false) => {
                let espera = m.fim as u32 - VA_TEMPOS[4];
                if q < espera {
                    if (q as f32) < va_duracao_fc(id, p) {
                        if let Some(s) = crate::atores::som_leomon(id, 4, q) {
                            tocar(s);
                        }
                    }
                } else {
                    let u = q - espera;
                    if VA_TEMPOS[..3].contains(&u) {
                        tocar(153);
                    }
                    if u < VA_TEMPOS[1] {
                        if matches!(u % 18, 4 | 13) {
                            tocar(63);
                        }
                    } else if u < VA_TEMPOS[3] {
                        let inicio = if u < VA_TEMPOS[2] {
                            VA_TEMPOS[1]
                        } else {
                            VA_TEMPOS[2]
                        };
                        if matches!((u - inicio) % 22, 5 | 16) {
                            tocar(63);
                        }
                    }
                }
            }
            (12, false) if q == 0 => tocar(154),
            (12, false) if q == 29 => tocar(18),
            (18, false) => {
                if matches!(q, 0 | 20 | 40) {
                    tocar(153);
                }
                if q < 33 && matches!(q % 20, 4 | 13) {
                    tocar(63);
                }
                if q == 60 {
                    tocar(12);
                }
            }
            _ => {}
        }
    }
}
fn sons_vademon(
    j: &crate::jogo::Jogo,
    i: u8,
    m: MovimentoVademon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    va_marcas(
        j.f.amigo,
        j.pc.origem_vademon.map_or((150., 330.), |o| o.1),
        j.pc.tempo_fala * 20.,
        i,
        m,
        ate,
        tocar,
    )
}

fn va_entrada(u: f32, fd: Pe) -> AtorCanion {
    if u < 0. {
        return AtorCanion::novo(150, va_projetar(VA_TRAJETO[0]), 0.).pose(0, u.rem_euclid(32.));
    }
    let k = VA_TEMPOS[1..4].iter().filter(|&&t| u >= t as f32).count();
    let q = u - VA_TEMPOS[k] as f32;
    let (a, b) = (VA_TRAJETO[k], VA_TRAJETO[k + 1]);
    let d = va_dist(a, b);
    let (anim, avanco, lado) = if k == 0 {
        // Oscilação X da raiz de corrida EVED, nos extremos e
        // pontos de inflexão do período de 18 ciclos.
        let r = q.rem_euclid(18.);
        let x = if r < 4. {
            -7.5 * r
        } else if r < 9. {
            6. * (r - 9.)
        } else if r < 13. {
            7.5 * (r - 9.)
        } else {
            6. * (18. - r)
        };
        (4, crate::atores::avanco_corrida(150, q), x)
    } else {
        let r = q.rem_euclid(22.);
        let x = if r < 5. {
            2. * r
        } else if r < 11. {
            (11. - r) * 10. / 6.
        } else if r < 16. {
            -2. * (r - 11.)
        } else {
            (r - 22.) * 10. / 6.
        };
        (2, 20. * q, x)
    };
    let alvo = va_projetar(b);
    if avanco >= d {
        return AtorCanion::novo(150, alvo, olhar_gc(alvo, fd))
            .pose(0, (q - (d / 20.).ceil()).max(0.));
    }
    let (x, z) = interpolar_gc(a, b, avanco / d);
    let peso = lado * ((d - avanco) / if k == 0 { 80. } else { 20. }).min(1.) / d;
    let pe = va_projetar((x + (a.1 - b.1) * peso, z + (b.0 - a.0) * peso));
    AtorCanion::novo(150, pe, olhar_gc(va_projetar(a), alvo)).pose(anim, q)
}
fn va_saida(q: f32) -> AtorCanion {
    let (a, b) = (VA_TRAJETO[4], VA_TRAJETO[5]);
    let r = q % 20.;
    let avanco = crate::atores::avanco_corrida(150, 20.) * (q / 20.).floor()
        + crate::atores::avanco_corrida(150, r);
    let d = va_dist(a, b);
    let pos = va_projetar(interpolar_gc(a, b, avanco / d));
    let ator = AtorCanion::novo(150, pos, olhar_gc(va_projetar(a), va_projetar(b)));
    if avanco < d {
        ator.pose(4, r)
    } else {
        ator.pose(0, (q - 33.).max(0.))
    }
}

fn plano_vademon(j: &crate::jogo::Jogo, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    palco_vademon(
        j.f.amigo,
        i,
        j.pc.origem_vademon.unwrap_or((t, p)),
        j.pc.cena_vademon,
        j.pc.tempo_fala * 20.,
    )
}
fn palco_vademon(
    id: u32,
    i: u8,
    (t, p): (Pe, Pe),
    m: Option<MovimentoVademon>,
    fala: f32,
) -> PlanoCanion {
    let q = m.map_or(0., |m| m.q.clamp(0., m.fim));
    let entrada = m.is_some_and(|m| m.entrada);
    let saida = m.is_some_and(|m| !m.entrada);
    let tempo = fala.max(0.) + q;
    let alvo_fd = va_projetar(VA_FD);
    let alvo_fc = va_projetar(VA_FC);
    let local = va_projetar(VA_TRAJETO[4]);
    let mut fd = AtorCanion::novo(0, t, olhar_gc(t, (183., 312.))).pose(0, tempo);
    // A marcha do treinador cruza a linha da dupla. Manter o parceiro
    // à esquerda dele antes do FC4E e acima do painel de conversa.
    let largura = (crate::portes::raio(id) * 1.08 + 17.).clamp(34., 77.);
    let x_limite = if i >= 3 { t.0.min(alvo_fd.0) } else { t.0 };
    let inicio_fc = (p.0.min(x_limite - largura), p.1.min(t.1 + 9.).min(334.));
    let mut fc = AtorCanion::novo(id, inicio_fc, olhar_gc(inicio_fc, t)).pose(0, tempo);
    let mut zoom = 3.1;
    let mut centro = t;
    let mut visitante = None;
    if i == 2 || i == 3 {
        let b = if i == 2 { VA_FD2 } else { VA_FD3 };
        let a = va_solo(t);
        let ciclos = m.map_or(0., |m| m.fim - 20.);
        if entrada && q < ciclos {
            let desloc = if i == 2 { 20. } else { 50. };
            fd.pe = va_projetar(interpolar_gc(a, b, desloc * q / va_dist(a, b).max(1.)));
            fd.angulo = olhar_gc(t, va_projetar(b));
            fd = fd.pose(i, q);
        } else if saida {
            fd.pe = va_projetar(interpolar_gc(VA_FD3, VA_FD, q / 18.));
            fd.angulo = olhar_gc(va_projetar(VA_FD3), alvo_fd);
            fd = fd.pose(3, q);
        } else {
            fd.pe = va_projetar(b);
            fd.angulo = olhar_gc(fd.pe, if i == 2 { (486., 320.) } else { (259., 212.) });
            fd = fd.pose(24, if entrada { q - ciclos } else { 20. + fala });
        }
        fc.angulo = olhar_gc(fc.pe, fd.pe);
        centro = (fd.pe.0.min(fc.pe.0 + 154.), fd.pe.1);
        centro.0 = centro.0.max(fd.pe.0 - 148.);
    }
    if i >= 4 {
        fd.pe = alvo_fd;
        fd.angulo = olhar_gc(fd.pe, (259., 212.));
        fc.angulo = olhar_gc(fc.pe, fd.pe);
        centro = fd.pe;
        match i {
            4 if saida => fd = fd.pose(16, q),
            5 | 6 => fd = fd.pose(16, 20. + fala.max(0.)),
            _ => {}
        }
    }
    let camera = (234., 315.);
    if i == 6 && saida {
        // Panorâmica e FC4E iniciam juntas. O visitante se desloca
        // apenas após as duas confirmações C84A, FC4A.
        let espera = m.unwrap().fim - VA_TEMPOS[4] as f32;
        let u = q - espera;
        let a = va_solo(p);
        let d = va_dist(a, VA_FC);
        let mut passo = crate::atores::avanco_corrida(id, q);
        if crate::atores::avanco_corrida(id, 200.) == 0. {
            passo = 20. * q;
        }
        if passo < d && q < espera {
            let u = passo / d.max(1.);
            let pos = va_projetar(interpolar_gc(a, VA_FC, u));
            fc.pe = (
                pos.0 + (inicio_fc.0 - p.0) * (1. - u),
                pos.1 + (inicio_fc.1 - p.1) * (1. - u),
            );
            fc.angulo = olhar_gc(inicio_fc, alvo_fc);
            fc = fc.pose(4, q);
        } else {
            fc.pe = alvo_fc;
        }
        let ev = va_entrada(u, alvo_fd);
        fd.angulo = olhar_gc(fd.pe, ev.pe);
        if fc.pe == alvo_fc {
            fc.angulo = olhar_gc(fc.pe, ev.pe);
        }
        visitante = Some(ev);
        let pan = va_projetar((-183., 723.));
        let abrir = (q / 20.).min(1.);
        let fechar = ((u - 50.) / 57.).clamp(0., 1.);
        // Na tela panorâmica, abrir um pouco mais que a câmera de MIHA06
        // enquanto o visitante cruza a borda norte. Os pés continuam no MAP.
        zoom = 3.1 - 0.92 * abrir + 1.42 * fechar;
        centro = interpolar_gc(
            interpolar_gc(alvo_fd, (pan.0, pan.1 - 34.), abrir),
            camera,
            fechar,
        );
    } else if i >= 7 {
        fc.pe = alvo_fc;
        let mut ev = AtorCanion::novo(150, local, olhar_gc(local, alvo_fd)).pose(0, tempo);
        match i {
            12 if saida => {
                if q >= 10. {
                    ev = ev.pose(28, q - 10.);
                }
                if q >= 20. {
                    fd = fd.pose(15, q - 20.);
                }
            }
            13 => {
                ev = ev.pose(28, 20. + tempo);
                fd = fd.pose(15, 10. + tempo);
            }
            14 if saida => fd = fd.pose(19, q),
            15..=17 => {
                fd = fd.pose(19, 20. + tempo);
                if i == 17 && saida {
                    ev = ev.pose(22, q % 15.);
                }
            }
            18 if saida => ev = va_saida(q),
            _ => {}
        }
        centro = camera;
        zoom = 3.6;
        if i <= 18 {
            fd.angulo = olhar_gc(fd.pe, ev.pe);
            fc.angulo = olhar_gc(fc.pe, ev.pe);
            visitante = Some(ev);
        } else {
            let destino = va_projetar(VA_TRAJETO[5]);
            fc.angulo = olhar_gc(fc.pe, destino);
            fd.angulo = olhar_gc(fd.pe, destino);
            if i == 21 && saida {
                centro = interpolar_gc(camera, alvo_fd, q / 10.);
                zoom = 3.6 - 0.5 * (q / 10.);
            }
        }
    }
    if i >= 6 {
        fc.pe.0 = fc.pe.0.min(fd.pe.0 - largura);
    }
    let mut atores = vec![fd, fc];
    if let Some(ev) = visitante {
        atores.push(ev);
    }
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}

#[cfg(test)]
mod ensaio_palco_vademon {
    use super::*;

    const ORIGEM: (Pe, Pe) = ((196.299, 329.922), (151., 332.));
    fn movimento(i: u8, entrada: bool, q: f32) -> MovimentoVademon {
        MovimentoVademon {
            entrada,
            q,
            fim: va_tempo(i, entrada, 3, ORIGEM),
        }
    }
    fn plano(i: u8, q: f32) -> PlanoCanion {
        palco_vademon(3, i, ORIGEM, Some(movimento(i, false, q)), 0.)
    }
    #[test]
    fn vademon_camera_e_roteiro_de_miha06() {
        for (m, p) in [
            (VA_FD2, (381.979, 337.229)),
            (VA_FD3, (382.426, 323.978)),
            (VA_FD, (189.063, 317.839)),
            (VA_FC, (143.314, 329.567)),
            (VA_TRAJETO[0], (330.292, 81.827)),
            (VA_TRAJETO[4], (285.313, 275.704)),
        ] {
            assert!(va_dist(va_projetar(m), p) < 0.002);
            assert!(va_dist(va_solo(p), m) < 0.01);
        }
        for (i, alvo) in [(2, VA_FD2), (3, VA_FD3)] {
            let mut m = movimento(i, true, 0.);
            m.q = m.fim - 20.;
            let a = palco_vademon(3, i, ORIGEM, Some(m), 0.);
            assert_eq!(a.atores[0].clipe, Some((24, 0.)));
            assert_eq!(a.atores[0].pe, va_projetar(alvo));
        }
        assert_eq!(plano(3, 18.).atores[0].pe, va_projetar(VA_FD));
        for i in 0..=21 {
            let palco = palco_vademon(3, i, (ORIGEM.0, (196., 375.)), None, 3.);
            let lateral = (palco.centro.0 * palco.zoom - 640.).max(0.);
            let topo = (palco.centro.1 * palco.zoom - 410.4).max(0.);
            for a in palco.atores {
                assert!((48.0..1232.).contains(&(a.pe.0 * palco.zoom - lateral)));
                assert!((140.0..500.).contains(&(a.pe.1 * palco.zoom - topo)));
            }
        }
        assert_eq!(movimento(6, false, 0.).fim, 127.);
        for (k, t) in VA_TEMPOS.iter().enumerate() {
            let a = plano(6, 20. + *t as f32);
            assert_eq!(a.atores[2].id, 150);
            assert!(va_dist(a.atores[2].pe, va_projetar(VA_TRAJETO[k.min(4)])) < 0.01);
        }
        assert_eq!(plano(12, 15.).atores[2].clipe, Some((28, 5.)));
        assert_eq!(
            plano(13, 0.).atores[2].clipe,
            plano(12, 30.).atores[2].clipe
        );
        assert_eq!(
            plano(13, 0.).atores[0].clipe,
            plano(12, 30.).atores[0].clipe
        );
        assert_eq!(plano(17, 10.).atores[2].clipe, Some((22, 10.)));
        assert_eq!(plano(17, 25.).atores[2].clipe, Some((22, 10.)));
        assert_eq!(plano(18, 33.).atores[2].pe, va_projetar(VA_TRAJETO[5]));
        assert_eq!(plano(19, 0.).atores.len(), 2);
        assert_eq!(plano(21, 10.).centro, va_projetar(VA_FD));
    }
    #[test]
    fn vademon_marcas_sem_duplicar_na_troca_de_texto() {
        let sons = |i, passo: f32| {
            let mut m = movimento(i, false, 0.);
            let mut sons = vec![];
            while m.q < m.fim {
                let ate = (m.q + passo).min(m.fim);
                va_marcas(3, ORIGEM.1, 0., i, m, ate, &mut |s| sons.push(s));
                m.q = ate;
            }
            sons
        };
        for i in [3, 4, 5, 6, 12, 13, 14, 17, 18, 21] {
            assert_eq!(sons(i, 0.51), sons(i, 250.));
        }
        assert_eq!(sons(5, 1.), [153]);
        assert_eq!(sons(6, 1.).iter().filter(|&&s| s == 153).count(), 3);
        assert_eq!(sons(12, 1.), [154, 18]);
        assert_eq!(sons(18, 1.), [153, 63, 63, 153, 63, 153, 12]);
        for antecipar in [0., 3.7, 4., 6., 9., 15.] {
            let mut s = vec![];
            va_marcas_fala(13, 0., antecipar, &mut |a| s.push(a));
            va_marcas(
                3,
                ORIGEM.1,
                antecipar,
                13,
                movimento(13, false, 0.),
                40.,
                &mut |a| s.push(a),
            );
            assert_eq!(s, [18, 18]);
        }
    }
}
