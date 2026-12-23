// TROP03, DG.SCN 65894..68922. Os intervalos do roteiro contam 20 ciclos por segundo.
const VEG_RAIZ: Pe = (148.054, 325.531);
const VEG_FRENTE: Pe = (192.613, 333.249);
const VEG_RECUO: Pe = (283.878, 327.550);
const VEG_VOLTA: Pe = (158.305, 283.802);
const VEG_APOIO: Pe = (194.391, 293.396);
const VEG_CHEGADA: Pe = (149.093, 335.301);
const VEG_ULTIMO: Pe = (418.330, 326.842);
const VEG_SALTOS: [f32; 6] = [225., 279., 299., 319., 339., 359.];

fn retomada_vegiemon(i: u8) -> Option<(Pe, Option<Pe>)> {
    match i {
        6..=9 => Some((VEG_RECUO, None)),
        27 => Some((VEG_VOLTA, Some(VEG_APOIO))),
        _ => None,
    }
}
pub(crate) fn chuva_vegiemon(j: &crate::jogo::Jogo) -> Option<f32> {
    let m = j.pc.cena_vegiemon?;
    (m.entrada && j.f.campanha.fala_vegiemon() == Some((CenaVegiemon::Broto, 10))).then_some(m.q)
}

fn duracao_vegiemon(_j: &crate::jogo::Jogo, cena: CenaVegiemon, i: u8, entrada: bool) -> f32 {
    if cena != CenaVegiemon::Broto {
        return 0.;
    }
    match (entrada, i) {
        (true, 0 | 2) => 25.,
        // 50+100, 30+40, 5, fim do salto de 24 passos, 20+10,
        // cinco saltos com 20 de espera e cinco ciclos para se virar.
        (true, 10) => 384.,
        (true, 17 | 18 | 22 | 26) => 1.,
        (false, 2) => 40.,
        (false, 3 | 11 | 13 | 20) => 20.,
        (false, 6..=9) => 34.,
        (false, 24 | 27) => 10.,
        // 68798. Em q100 o teste P101 < 10 falha e segue direto a
        // 064A em 68828. A última emissão de 064E não espera mais 10.
        (false, 26) => 100.,
        _ => 0.,
    }
}
fn veg_sons_fala(i: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    let (inicio, qs): (_, &[f32]) = match i {
        3 | 14..=20 => (20., &[32., 40.]),
        12 | 13 => (20., &[9., 14., 19.]),
        _ => return,
    };
    for &q in qs {
        if de + inicio < q && q <= ate + inicio {
            tocar(18)
        }
    }
}
fn sons_fala_vegiemon(
    _j: &crate::jogo::Jogo,
    cena: CenaVegiemon,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if cena == CenaVegiemon::Broto {
        veg_sons_fala(i, de, ate, tocar)
    }
}
fn veg_efeitos(i: u8, m: MovimentoVegiemon, ate: f32, tocar: &mut dyn FnMut(u8)) {
    let ate = ate.min(m.fim);
    let mut marcas = Vec::with_capacity(12);
    let mut som = |q: f32, slot| {
        if m.q < q && q <= ate {
            marcas.push((q, slot));
        }
    };
    match (m.entrada, i) {
        (true, 0 | 2) => {
            som(3., 18);
            som(13., 18);
        }
        (true, 10) => {
            som(50., 160);
            for (n, q) in VEG_SALTOS.into_iter().enumerate() {
                som(if n == 0 { 220. } else { q }, 161);
                som(q + 7., 9);
                som(q + 18., 34);
            }
            for q in [278., 283., 288.] {
                som(q, 18);
            }
        }
        (true, 17 | 18 | 22 | 26) | (false, 13) => som(0.001, 122),
        (false, 11) => {
            for q in [9., 14., 19.] {
                som(q, 18);
            }
        }
        (false, 6..=9) => {
            for q in [4., 14., 24., 34.] {
                som(q, 18);
            }
        }
        (false, 26) => {
            som(2., 18);
            som(8., 18);
            // Cada reemissão de #4, a cada dez ciclos, substitui a marca 10.
            for q in [3., 13., 23., 33.] {
                som(q, 8);
            }
            som(100., 12);
        }
        _ => {}
    }
    marcas.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, slot) in marcas {
        tocar(slot);
    }
}
fn sons_vegiemon(
    j: &crate::jogo::Jogo,
    cena: CenaVegiemon,
    i: u8,
    m: MovimentoVegiemon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if cena == CenaVegiemon::Broto {
        if !m.entrada && i == 26 {
            for (q, slot) in crate::atores::sons_corrida(j.f.amigo, 18) {
                if m.q < q as f32 && q as f32 <= ate {
                    tocar(slot);
                }
            }
        }
        veg_efeitos(i, m, ate, tocar);
    }
}

fn veg_projetar(x: f32, z: f32) -> Pe {
    let v = z + 6400.;
    let k = 833. / (0.7739573 * 4400. + 0.6332378 * v);
    (
        320. + k * (x - 200.),
        384. + k * (0.6332378 * 4400. - 0.7739573 * v),
    )
}
fn veg_brotando(q: f32, fd: Pe) -> Option<AtorCanion> {
    if q < 220. {
        return None;
    }
    // Quatro 066C, três ciclos de movimento cada. O salto vem das
    // articulações de EVEG #28. A altura não é aplicada duas vezes.
    let mut pe = VEG_RAIZ;
    for (t, destino) in [
        (299., (162.521, 295.566)),
        (319., (118.978, 326.539)),
        (339., (140.528, 383.887)),
        (359., VEG_CHEGADA),
    ] {
        pe = interpolar_gc(pe, destino, (q - t) / 3.);
    }
    let angulo = if q < 379. { 1.5239 } else { olhar_gc(pe, fd) };
    let u = q - VEG_SALTOS
        .into_iter()
        .rev()
        .find(|&p| q >= p)
        .unwrap_or(220.);
    let (c, t) = if q < 225. {
        (0, u)
    } else if (249.0..279.).contains(&q) {
        (0, q - 249.)
    } else {
        (28, u)
    };
    Some(AtorCanion::novo(147, pe, angulo).pose(c, t))
}
fn veg_corrida(q: f32) -> AtorCanion {
    let raiz = crate::atores::avanco_corrida(147, 10.) * (q / 10.).floor()
        + crate::atores::avanco_corrida(147, q % 10.);
    let d = (1936.0_f32).hypot(83.);
    let f = (raiz / d).min(1.);
    let pe = veg_projetar(-1025. + 1936. * f, -2349. + 83. * f);
    let a = AtorCanion::novo(147, pe, olhar_gc(VEG_CHEGADA, VEG_ULTIMO));
    if f < 1. {
        a.pose(4, q % 10.)
    } else {
        a.pose(0, q - 33.)
    }
}

fn plano_vegiemon(j: &crate::jogo::Jogo, cena: CenaVegiemon, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    let id = j.f.amigo;
    let fala = 20. * j.pc.tempo_fala.max(0.);
    if cena != CenaVegiemon::Broto {
        return veg_canteiros(cena, i, id, fala, (7..19).contains(&j.f.campanha.hora));
    }
    veg_selva(
        i,
        id,
        j.pc.origem_vegiemon.unwrap_or((t, p)),
        fala,
        j.pc.cena_vegiemon,
    )
}

fn veg_canteiros(cena: CenaVegiemon, i: u8, id: u32, q: f32, dia: bool) -> PlanoCanion {
    let fruta = cena == CenaVegiemon::Planta;
    let fd = if fruta { (564., 239.) } else { (515., 243.) };
    let fc = if fruta { (627., 241.) } else { (599., 243.) };
    let tanemon = (493.409, 203.64);
    let alvo = if fruta { (535., 196.) } else { tanemon };
    let mut atores = vec![
        AtorCanion::novo(0, fd, olhar_gc(fd, alvo)).pose(0, q),
        AtorCanion::novo(id, fc, olhar_gc(fc, alvo)).pose(0, q),
    ];
    if dia || !fruta {
        let sono = !dia && i == 5;
        atores.push(
            AtorCanion::novo(44, tanemon, if sono { 0.6 } else { olhar_gc(tanemon, fd) })
                .altura(13.)
                .pose(0, if sono { 1. } else { q }),
        );
    }
    PlanoCanion {
        centro: (if fruta { 548. } else { 526. }, 234.),
        zoom: 3.94,
        atores,
    }
}
fn veg_selva(
    i: u8,
    id: u32,
    (t, _p): (Pe, Pe),
    fala: f32,
    m: Option<MovimentoVegiemon>,
) -> PlanoCanion {
    let entrada = m.is_some_and(|m| m.entrada);
    let saida = m.is_some_and(|m| !m.entrada);
    let q = m.map_or(0., |m| m.q.clamp(0., m.fim));
    let tempo = fala + q;
    let chuva = entrada && i == 10;
    let partindo = i == 26 && saida;
    let recusa = saida && (6..=9).contains(&i);
    let chegando = entrada && matches!(i, 0 | 2);
    let parceiro = (
        VEG_FRENTE.0 + crate::portes::raio(id).clamp(28., 60.) + 43.,
        306.,
    );
    let (fd, fc, anim, cont) = if chegando {
        (
            interpolar_gc(t, VEG_FRENTE, q / 20.),
            parceiro,
            if q < 20. { 2 } else { 0 },
            q,
        )
    } else if recusa {
        (
            interpolar_gc(VEG_FRENTE, VEG_RECUO, (q - 1.) / 33.),
            parceiro,
            2,
            (q - 1.).max(0.),
        )
    } else if partindo || i == 27 {
        let r = if partindo { q } else { 100. };
        let fd = interpolar_gc(VEG_FRENTE, VEG_VOLTA, r / 12.);
        let fc = interpolar_gc(parceiro, VEG_APOIO, r / 18.);
        (fd, fc, if r < 12. { 3 } else { 0 }, r)
    } else {
        let (c, t) = match i {
            2 if saida && q >= 20. => (16, q - 20.),
            3 if saida => (22, q),
            3 => (16, 20. + tempo),
            4 => (22, 20. + tempo),
            10 if chuva && q >= 269. => (15, q - 269.),
            10 | 11 if !chuva => (15, if i == 11 && saida { q } else { 115. + tempo }),
            12 | 13 if !(i == 13 && saida) => (15, 20. + tempo),
            13 if saida => (16, q),
            14..=20 if !(i == 20 && saida) => (16, 20. + tempo),
            20 if saida => (19, q),
            21..=24 if !(i == 24 && saida) => (19, 20. + tempo),
            24 if saida => (20, q),
            25 => (20, 10. + tempo),
            _ => (0, tempo),
        };
        (VEG_FRENTE, parceiro, c, t)
    };
    let veg = if chuva {
        veg_brotando(q, fd)
    } else if partindo {
        (q < 100.).then(|| veg_corrida(q))
    } else if (10..=26).contains(&i) {
        Some(AtorCanion::novo(147, VEG_CHEGADA, olhar_gc(VEG_CHEGADA, fd)).pose(28, 25.))
    } else {
        None
    };
    let alvo = if i == 27 {
        VEG_ULTIMO
    } else {
        veg.as_ref().map_or(VEG_RAIZ, |a| a.pe)
    };
    let olhar = if chegando && q < 20. {
        olhar_gc(t, VEG_FRENTE)
    } else if recusa {
        olhar_gc(fd, VEG_RECUO)
    } else if partindo && q < 12. {
        olhar_gc(VEG_FRENTE, VEG_VOLTA)
    } else if i <= 9 || chuva {
        -std::f32::consts::FRAC_PI_2
    } else {
        olhar_gc(fd, alvo)
    };
    let segue = partindo && q < 18.;
    let mut atores = vec![
        AtorCanion::novo(0, fd, olhar).pose(anim, cont),
        AtorCanion::novo(
            id,
            fc,
            if segue {
                olhar_gc(parceiro, VEG_APOIO)
            } else {
                olhar_gc(fc, alvo)
            },
        )
        .pose(if segue { 4 } else { 0 }, if segue { q } else { tempo }),
    ];
    if let Some(a) = veg {
        atores.push(a)
    }
    let volta = if i == 27 {
        (q / 10.).min(1.)
    } else if recusa {
        (q / 34.).min(1.)
    } else {
        0.
    };
    let centro = if partindo {
        interpolar_gc((206., 337.), (210., 293.), q / 16.)
    } else if i == 27 {
        (210., 293.)
    } else if chuva {
        let foco = ((q / 24.).min(1.) * ((384. - q) / 30.).min(1.)).max(0.);
        (206. - foco * 15., 337. - foco * 9.)
    } else {
        (206., 337.)
    };
    let zoom = if chuva {
        3.8 + 0.68 * (q / 28.).min(1.) * ((220. - q) / 30.).clamp(0., 1.)
            - 0.52 * ((q - 206.) / 16.).clamp(0., 1.) * ((384. - q) / 17.).min(1.)
    } else {
        3.8
    };
    PlanoCanion {
        centro: interpolar_gc(centro, fd, volta),
        zoom: zoom + (3.1 - zoom) * volta,
        atores,
    }
}

#[cfg(test)]
mod testes_palco_vegiemon {
    use super::*;
    fn m(q: f32, fim: f32, entrada: bool) -> MovimentoVegiemon {
        MovimentoVegiemon { q, fim, entrada }
    }
    #[test]
    fn vegiemon_broto_seis_saltos_e_retomada() {
        let origem = ((229.938, 359.19), (277., 328.));
        let proximo = |a: Pe, b: Pe| (a.0 - b.0).hypot(a.1 - b.1) < 0.005;
        let chuva = |q| veg_selva(10, 5, origem, 0., Some(m(q, 384., true)));
        assert!(proximo(veg_projetar(-1045., -2253.), VEG_RAIZ));
        assert!(proximo(veg_projetar(-715., -2329.), VEG_FRENTE));
        assert_eq!(chuva(219.).atores.len(), 2);
        assert_eq!(chuva(220.).atores[2].clipe, Some((0, 0.)));
        assert_eq!(chuva(249.).atores[2].clipe, Some((0, 0.)));
        assert_eq!(chuva(269.).atores[0].clipe, Some((15, 0.)));
        for q in VEG_SALTOS {
            assert_eq!(chuva(q).atores[2].clipe, Some((28, 0.)));
        }
        assert_eq!(chuva(384.).atores[2].pe, VEG_CHEGADA);
        let antes = veg_selva(26, 5, origem, 0., Some(m(99., 100., false)));
        assert_eq!(antes.atores.len(), 3);
        assert!(proximo(antes.atores[2].pe, VEG_ULTIMO));
        let fim = veg_selva(26, 5, origem, 0., Some(m(100., 100., false)));
        assert_eq!(fim.atores.len(), 2);
        assert!(proximo(fim.atores[0].pe, VEG_VOLTA));
        assert!(proximo(fim.atores[1].pe, VEG_APOIO));
        let anuncio = veg_selva(27, 5, origem, 0., None);
        for i in 0..2 {
            assert_eq!(fim.atores[i].pe, anuncio.atores[i].pe);
        }
        assert_eq!(
            retomada_vegiemon(27),
            Some((fim.atores[0].pe, Some(fim.atores[1].pe)))
        );
        assert!(proximo(veg_corrida(36.).pe, VEG_ULTIMO));
        for i in 6..=9 {
            let recuo = veg_selva(i, 5, origem, 0., Some(m(34., 34., false)));
            assert_eq!(retomada_vegiemon(i), Some((recuo.atores[0].pe, None)));
        }
        for cena in [CenaVegiemon::Tanemon, CenaVegiemon::Planta] {
            let h = veg_canteiros(cena, 1, 5, 0., true);
            assert_eq!(h.atores[2].id, 44);
            assert!(h.atores[0].pe.0 > 510.);
        }
    }
    #[test]
    fn vegiemon_chuva_passos_e_efeitos_por_intervalo() {
        let medir = |passo: f32| {
            let mut v = vec![];
            let mut a = m(0., 384., true);
            while a.q < a.fim {
                let ate = (a.q + passo).min(a.fim);
                veg_efeitos(10, a, ate, &mut |n| v.push(n));
                a.q = ate;
            }
            v
        };
        let v = medir(1.);
        assert_eq!(v, medir(384.));
        assert_eq!(v, medir(0.31));
        assert_eq!(v[0], 160);
        for (n, total) in [(160, 1), (161, 6), (9, 6), (34, 6), (18, 3)] {
            assert_eq!(v.iter().filter(|&&e| e == n).count(), total);
        }
        let mut f = vec![];
        for (i, a, b) in [
            (14, 0., 10.),
            (15, 10., 12.),
            (18, 12., 21.),
            (19, 21., 60.),
        ] {
            veg_sons_fala(i, a, b, &mut |s| f.push(s));
        }
        assert_eq!(f, [18, 18]);
        let mut aviso = vec![];
        veg_efeitos(26, m(0., 100., false), 99., &mut |s| aviso.push(s));
        assert!(!aviso.contains(&12));
        veg_efeitos(26, m(99., 100., false), 100., &mut |s| aviso.push(s));
        assert_eq!(aviso, [18, 8, 18, 8, 8, 8, 12]);
    }
}
