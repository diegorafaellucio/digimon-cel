// MGEN10. A grade do mapa usa coordenadas XZ de 100 em 100.
// O avanço do #4 é medido no espaço do MAP antes da projeção.
fn piso_emgd(x: f32, z: f32) -> Pe {
    let (x, y, z) = (x - 374., 7372., z + 5616.);
    let k = 927. / (-0.03868058 * x + 0.77165976 * y + 0.63485827 * z);
    (
        384. + k * (0.99814905 * x + 0.06081512 * z),
        320. + k * (0.04692858 * x + 0.63603554 * y - 0.77023146 * z),
    )
}
fn recuo_emgd((x, y): Pe) -> f32 {
    let (x, y) = ((x - 384.) / 927., (y - 320.) / 927.);
    let k = 7372. / (0.77165976 + 0.63603554 * y);
    let dx = 374. - 43. + k * (-0.03868058 + 0.99814905 * x + 0.04692858 * y);
    let dz = -5616. - 1754. + k * (0.63485827 + 0.06081512 * x - 0.77023146 * y);
    (dx.hypot(dz) / 50.).ceil().clamp(1., 75.)
}
fn periodo_emgd(cena: CenaMonte, i: u8, entrada: bool, t: Pe) -> f32 {
    use CenaMonte::*;
    match (cena, i, entrada) {
        (Airdramon, 0, true) => 142.,
        (Airdramon, 3, false) => 31.,
        (Airdramon, 4, true) => 5.,
        (Airdramon, 4, false) => 35.,
        (Airdramon, 5, false) => 40.,
        (Recuperacao, 0, true) => 20.,
        (Recuperacao, 3, false) => 40.,
        (Devimon, 0, false) => 60.,
        (Devimon, 2, false) => 1.,
        (Devimon, 3, true) => 5.,
        (Devimon, 6, false) => 70.,
        (MetalGreymon, 0, true) => 20.,
        (MetalGreymon, 0 | 2, false) => 15.,
        (MetalGreymon, 6, false) => 1.,
        (MetalGreymon, 7, true) => 5.,
        (MetalGreymon, 10, false) => 167.,
        (Megadramon, 0, true) => 5.,
        (Megadramon, 6, false) => 1.,
        (Megadramon, 7, true) => 4.,
        (Megadramon, 7, false) => 65.,
        (Megadramon, 8, false) => 15.,
        (Megadramon, 9, true) => recuo_emgd(t),
        _ => 0.,
    }
}
fn duracao_monte(j: &crate::jogo::Jogo, cena: CenaMonte, i: u8, entrada: bool) -> f32 {
    periodo_emgd(
        cena,
        i,
        entrada,
        j.pc.origem_monte.map_or((394., 191.), |p| p.0),
    )
}
fn sons_emgd(
    c: CenaMonte,
    i: u8,
    entrada: bool,
    _id: u32,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaMonte::*;
    let marcas = |q: u32| {
        let t = (q as f32).max(0.001);
        de < t && t <= ate
    };
    for q in 0..=ate.clamp(0., 196.) as u32 {
        if !marcas(q) {
            continue;
        }
        match (c, i, entrada) {
            (Airdramon, 0, true) => {
                if matches!(q, 68 | 72) {
                    tocar(7);
                }
                if q == 77 || (79..137).contains(&q) && (q - 77) % 14 == 2 {
                    tocar(9);
                }
            }
            (Airdramon, 3, false) if q < 25 => {
                if let Some(s) = crate::atores::som_fatorial(_id, 4, q) {
                    tocar(s)
                }
            }
            (Airdramon, 4, false) if q == 14 => tocar(35),
            (Airdramon, 5, false) if q < 24 => {
                if let Some(s) = crate::atores::som_fatorial(_id, 4, q) {
                    tocar(s)
                }
                if let Some(s) = crate::atores::som_fatorial(0, 3, q) {
                    tocar(s)
                }
            }
            (MetalGreymon, 10, false) if q < 157 && matches!(q % 20, 2 | 12) => tocar(16),
            (Megadramon, 7, false) if q % 20 == 2 => tocar(62),
            (Megadramon, 9, true) if matches!(q % 12, 2 | 8) => tocar(18),
            _ => {}
        }
    }
}
fn sons_monte(
    j: &crate::jogo::Jogo,
    cena: CenaMonte,
    i: u8,
    m: MovimentoMonte,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    sons_emgd(cena, i, m.entrada, j.f.amigo, m.q, ate.min(m.fim), tocar);
}
fn sons_fala_monte(
    _: &crate::jogo::Jogo,
    _: CenaMonte,
    _: u8,
    _: f32,
    _: f32,
    _: &mut dyn FnMut(u8),
) {
}

fn plano_monte(j: &crate::jogo::Jogo, cena: CenaMonte, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    let (t, p) = j.pc.origem_monte.unwrap_or((t, p));
    let m = j.pc.cena_monte;
    palco_emgd(
        cena,
        i,
        j.f.amigo,
        t,
        p,
        m.map_or(0., |m| m.q.clamp(0., m.fim)),
        m.is_some_and(|m| m.entrada),
        m.is_some_and(|m| !m.entrada),
        j.pc.tempo_fala.max(0.) * 20.,
        j.f.campanha.flag(214),
    )
}

// Projeção dos pontos do corredor em MGEN98.
fn corredor_emtg(q: f32) -> Pe {
    const PASSOS: [f32; 21] = [
        0., 32., 41., 50., 60., 70., 120., 182., 199., 216., 250., 282., 291., 300., 310., 320.,
        370., 431., 448.5, 466., 500.,
    ];
    let v = q.max(0.);
    let k = v as usize % 20;
    let s = (v / 20.).floor() * 500. + PASSOS[k] + (PASSOS[k + 1] - PASSOS[k]) * v.fract();
    let z = 4382. + 3400. - s.min(3900.);
    (
        256.,
        448. + 618. * (0.49199498 * 4274. - 0.87059803 * z) / (0.87059803 * 4274. + 0.49199498 * z),
    )
}
fn voo_eair((x, z): Pe) -> Pe {
    let z = z + 11946.;
    let k = 1813. / (0.60118466 * 8602. + 0.79911013 * z);
    (
        384. + k * x,
        320. + k * (0.79911013 * 8602. - 0.60118466 * z),
    )
}

fn palco_emgd(
    c: CenaMonte,
    i: u8,
    id: u32,
    t: Pe,
    p: Pe,
    q: f32,
    entrada: bool,
    saida: bool,
    fala: f32,
    _monzaemon: bool,
) -> PlanoCanion {
    use CenaMonte::*;
    let u = if entrada {
        q
    } else {
        fala + if saida { q } else { 0. }
    };
    let alvo = (399.886, 145.353);
    let mut atores = Vec::with_capacity(4);

    let (centro, zoom) = match c {
        Airdramon => {
            // Na cena de TWNA o voo cruza o centro da vila enquanto a
            // câmera volta para a dupla. A carga é retomada após 2 ciclos.
            let v = if entrada && i == 0 { q } else { 142. };
            let casa = (20.316, 530.814);
            let altura = voo_eair((2084., -211.));
            let alvo = (444.570, 465.318);
            let inicial = (432., -2236.);
            let r = (v - 75.).max(0.);
            let corrida = if r <= 2. {
                crate::atores::avanco_corrida(131, r)
            } else {
                75. + crate::atores::avanco_corrida(131, r - 2.)
            };
            let voo = if v < 75. {
                interpolar_gc(casa, altura, (v - 40.) / 30.)
            } else {
                voo_eair(interpolar_gc((2084., -211.), inicial, corrida / 2613.38))
            };
            let acertou = (60.0..75.).contains(&v);
            let mut fd = t;
            let mut fc = if p.0 < 447. && p.1 < 414. {
                (t.0 + 69., t.1 + 12.)
            } else {
                p
            };
            let mut f = (0, u);
            let mut g = (0, u);
            let mut h = (0, u);
            if acertou {
                f = (17, v - 60.);
                g = (40, v - 60.);
            }
            if (75.0..137.).contains(&v) {
                h = (4, if r >= 2. { r - 2. } else { r });
            }
            if i == 3 && saida {
                fc = interpolar_gc(fc, (390.889, 439.106), q / 25.);
                if q < 25. {
                    g = (4, q);
                }
            }
            if i >= 4 {
                fc = (378., 439.106);
                if i == 4 && saida {
                    h = (29, q);
                    if q >= 30. {
                        f = (7, q - 30.);
                    }
                }
                if i == 5 {
                    h = (29, 20.);
                    f = (7, 5. + u);
                    if saida {
                        fd = interpolar_gc(fd, (435., 428.), q / 24.);
                        fc = interpolar_gc(fc, (405., 451.), q / 24.);
                        f = if q < 24. { (3, q) } else { (0, q - 24.) };
                        if q < 24. {
                            g = (4, q);
                        }
                    }
                }
            }
            let olho = if v < 40. { casa } else { voo };
            let ang = if (40.0..70.).contains(&v) {
                olhar_gc(casa, altura)
            } else if (75.0..137.).contains(&v) {
                olhar_gc(altura, alvo)
            } else {
                olhar_gc(voo, fd)
            };
            atores.push(AtorCanion::novo(131, voo, ang).pose(h.0, h.1));
            atores.push(AtorCanion::novo(0, fd, olhar_gc(fd, olho)).pose(f.0, f.1));
            atores.push(AtorCanion::novo(id, fc, olhar_gc(fc, olho)).pose(g.0, g.1));
            let cam = if v < 40. {
                interpolar_gc(t, casa, (v - 20.) / 20.)
            } else if v < 60. {
                interpolar_gc(casa, t, (v - 40.) / 20.)
            } else {
                interpolar_gc(t, (415., 446.), (v - 60.) / 17.)
            };
            (cam, 2.94)
        }
        Recuperacao => {
            // ROOM03/60 remove o NPC 5 e acrescenta Jijimon. O leito do
            // lado oeste só fica ocupado quando a flag 214 está ligada.
            if _monzaemon {
                atores.push(AtorCanion::novo(138, (125.945, 94.308), 0.33).pose(30, u));
            }
            atores.push(AtorCanion::novo(131, (300., 129.), -1.44).pose(30, u));
            atores.push(AtorCanion::novo(117, (168., 125.), 0.85).pose(0, u));
            atores.push(AtorCanion::novo(0, (219., 159.), -2.).pose(0, u));
            atores.push(AtorCanion::novo(id, (108., 163.), 1.7).pose(0, u));
            ((192., 141.), 3.34)
        }
        Devimon => {
            let v = if i == 0 && saida {
                q
            } else if i == 0 {
                0.
            } else {
                60.
            };
            let r = if i == 6 && saida { q } else { 0. };
            let trecho = if r < 20. { r / 20. } else { 1. };
            let base = interpolar_gc((351.023, 96.), (352.831, 105.), v / 20.);
            let pe = interpolar_gc(base, (30.991, 94.), trecho);
            let fd = if (t.0 - base.0).abs() < 57. {
                (base.0 - 72., t.1)
            } else {
                t
            };
            let fc = (fd.0 - 60., fd.1.max(88.) + 2.);
            if r < 60. {
                let clipe = if i == 0 || r > 0. { 28 } else { 0 };
                atores.push(
                    AtorCanion::novo(130, pe, if r > 0. { -1.65 } else { olhar_gc(pe, fd) })
                        .pose(clipe, u),
                );
            }
            atores.push(AtorCanion::novo(0, fd, olhar_gc(fd, pe)).pose(0, u));
            atores.push(AtorCanion::novo(id, fc, olhar_gc(fc, pe)).pose(0, u));
            let cam = interpolar_gc(
                ((fd.0 + 352.) / 2., 110.),
                (130., 110.),
                (r / 20.).min((70. - r) / 10.),
            );
            (cam, 3.64)
        }
        MetalGreymon => {
            let r = if i == 10 && saida { q } else { 0. };
            let pe = corredor_emtg(r);
            let lado = if t.0 < 256. { -1. } else { 1. };
            let fd = (256. + lado * 47., t.1);
            let fc = (256. - lado * 47., fd.1 + 3.);
            let f = match (i, saida) {
                (0, true) => (20, q),
                (1, _) => (20, 15. + u),
                (2, true) => (19, q),
                (3, _) => (19, 15. + u),
                _ => (0, u),
            };
            if r < 157. {
                let ang = if r > 0. { 0. } else { olhar_gc(pe, fd) };
                atores.push(AtorCanion::novo(136, pe, ang).pose(if r > 0. { 2 } else { 0 }, u));
            }
            atores.push(AtorCanion::novo(0, fd, olhar_gc(fd, pe)).pose(f.0, f.1));
            atores.push(AtorCanion::novo(id, fc, olhar_gc(fc, pe)).pose(0, u));
            let cam = interpolar_gc((256., 137.), (256., 235.), (r - 45.) / 112.);
            (
                if entrada && i == 0 {
                    interpolar_gc(t, cam, q / 15.)
                } else {
                    interpolar_gc(cam, t, (r - 157.) / 10.)
                },
                2.72,
            )
        }
        Praca => {
            // TWNB01, registro 11, tipo 1. Sem patrulha e sem gesto de fala.
            let chefe = (360.054, 551.507);
            let lado = if t.0 < chefe.0 { -1. } else { 1. };
            let fd = if (t.0 - chefe.0).abs() < 34. {
                (chefe.0 + lado * 59., t.1)
            } else {
                t
            };
            let fc = (fd.0 + lado * 56., fd.1.min(576.));
            atores.push(AtorCanion::novo(172, chefe, olhar_gc(chefe, fd)).pose(0, u));
            atores.push(AtorCanion::novo(0, fd, olhar_gc(fd, chefe)).pose(0, u));
            atores.push(AtorCanion::novo(id, fc, olhar_gc(fc, chefe)).pose(0, u));
            (((chefe.0 + fc.0) * 0.5, fd.1.max(556.)), 3.18)
        }
        Megadramon => {
            let inicio = (t.0, t.1);
            let recuo = (394.522, 230.404);
            let n = recuo_emgd(t);
            let correndo = i == 9 && entrada;
            let fd = if correndo {
                interpolar_gc(inicio, recuo, q / n)
            } else {
                inicio
            };
            // Posicionar o parceiro no lado livre do treinador durante a conversa.
            let lado = if t.0 < 394. { -1. } else { 1. };
            let mut fc = (inicio.0 + lado * 64., inicio.1 + 11.);
            let mut pe = alvo;
            let mut gesto = (0, u);
            let mut ang = -0.0766;
            let mut olho = olhar_gc(fd, alvo);
            let mut cam = ((alvo.0 + t.0) * 0.5, 191.);
            let mut zoom = 2.98;
            if i == 7 && saida {
                // O #4 volta ao primeiro quadro a cada 20 ciclos. O roteiro
                // o reemite três vezes e aguarda a célula do destino (0,0).
                let f = crate::atores::avanco_corrida(172, q) / 3217.14;
                let z = 1. - f.min(1.);
                pe = piso_emgd(30. * z, 3217. * z);
                ang = olhar_gc(alvo, piso_emgd(0., 0.));
                gesto = (4, q);
                let afasta = if q < 24. {
                    (q / 12.).min(1.)
                } else {
                    ((42. - q) / 18.).clamp(0., 1.)
                };
                let fora = if fd.0 < 394. { -1. } else { 1. };
                let passo = fora * afasta * (60. - (fd.0 - 394.).abs()).max(0.);
                let marca = (fd.0 + passo, fd.1);
                fc.0 += passo;
                if (fc.0 - 394.).abs() < 46. {
                    fc.0 = marca.0 + fora * 64.;
                }
                cam = interpolar_gc(cam, (394., 270.), q / 65.);
                zoom -= 0.39 * (q / 40.).min(1.);
                atores.push(AtorCanion::novo(0, marca, olhar_gc(marca, pe)).pose(0, u));
            } else {
                if i == 7 {
                    ang = olhar_gc(pe, fd);
                }
                if correndo {
                    olho = olhar_gc(t, recuo);
                }
                if i == 8 {
                    olho = olhar_gc(fd, piso_emgd(0., 0.));
                    cam = interpolar_gc(cam, fd, q / 15.);
                }
                atores.push(AtorCanion::novo(0, fd, olho).pose(if correndo { 3 } else { 0 }, u));
            }
            atores.push(AtorCanion::novo(id, fc, olhar_gc(fc, pe)).pose(0, u));
            if i != 8 {
                atores.push(AtorCanion::novo(172, pe, ang).pose(gesto.0, gesto.1));
            }
            (cam, zoom)
        }
    };
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}
#[cfg(test)]
mod testes_palco_emgd {
    use super::*;
    use CenaMonte::*;
    #[test]
    fn megadramon_recuo_e_trajeto() {
        let (x, y) = piso_emgd(30., 3217.);
        assert!((x - 399.886).abs() < 0.001 && (y - 145.353).abs() < 0.001);
        let inicio = (394., 191.);
        assert_eq!(periodo_emgd(Megadramon, 9, true, inicio), 13.);
        let plano =
            |i, q, e| palco_emgd(Megadramon, i, 42, inicio, (393., 242.), q, e, !e, 0., false);
        assert!(plano(9, 13., true).pose(0, (394.522, 230.404)).is_some());
        let fim = plano(7, 65., false);
        assert_eq!(fim.pose(172, piso_emgd(0., 0.)), Some((4, 65.)));
        assert!(plano(8, 0., false).atores.iter().all(|p| p.id != 172));
        let mut sons = vec![];
        for (a, b) in [(0., 20.), (20., 40.), (40., 60.), (60., 65.)] {
            sons_emgd(Megadramon, 7, false, 42, a, b, &mut |v| sons.push(v));
        }
        assert_eq!(sons, [62; 4]);
    }
    #[test]
    fn megadramon_demais_guardioes_e_trajetos() {
        let t = (256., 165.);
        let p = (200., 168.);
        let plano = |c, i, q, en| palco_emgd(c, i, 42, t, p, q, en, !en, 0., true);
        assert_eq!(plano(Airdramon, 0, 60., true).pose(0, t), Some((17, 0.)));
        assert_eq!(
            plano(Airdramon, 4, 18., false).atores[0].clipe,
            Some((29, 18.))
        );
        assert_eq!(
            plano(Recuperacao, 0, 0., false).atores[0].clipe,
            Some((30, 0.))
        );
        assert_eq!(plano(Devimon, 6, 61., false).atores.len(), 2);
        assert_eq!(plano(MetalGreymon, 10, 157., false).atores.len(), 2);
        assert!((corredor_emtg(157.).1 - 307.86).abs() < 0.01);
        let mut v = vec![];
        sons_emgd(MetalGreymon, 10, false, 42, 0., 167., &mut |s| v.push(s));
        assert_eq!(v, [16; 16]);
    }
    #[test]
    fn megadramon_praca_sem_marcha() {
        for i in 0..2 {
            let p = palco_emgd(
                Praca,
                i,
                42,
                (410., 550.),
                (469., 555.),
                0.,
                false,
                false,
                7.,
                false,
            );
            assert_eq!(p.pose(172, (360.054, 551.507)), Some((0, 7.)));
            assert_eq!(periodo_emgd(Praca, i, true, (0., 0.)), 0.);
        }
    }
}
