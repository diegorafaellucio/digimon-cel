// TROP01/5, MIHA01/5 e FACT02/9. O palco recebe ciclos de 20 Hz.
// A aproximação dos personagens em tela preserva os pés da partida.
fn raro_tempo(c: CenaRaro, i: u8, entrada: bool) -> f32 {
    use CenaRaro::*;
    if entrada {
        return match (c, i) {
            (Piximon, 2) | (Mamemon, 0 | 6) => 1.,
            (Piximon, 5) | (Mamemon, 2) | (MetalMamemon, 4) => 4., // giros, FD4A
            _ => 0.,
        };
    }
    if i == c.escolha() {
        return 1.;
    }
    if i == c.anuncio() {
        return 10.;
    }
    if i + 1 == c.anuncio() || i == c.recusa() {
        // A última 054E/094E não é seguida por espera, mas por 054A/094A.
        // Mamemon ainda precisa de 41 passos para terminar a marcha.
        return match c {
            Piximon => 100.,
            Mamemon => 141.,
            MetalMamemon => 71.,
        };
    }
    match (c, i) {
        (Mamemon, 0 | 3 | 4) => 20.,
        (Mamemon, 2) => 60.,
        _ => 0.,
    }
}
fn duracao_raro(j: &crate::jogo::Jogo, c: CenaRaro, i: u8, entrada: bool) -> f32 {
    if !entrada && c == CenaRaro::Mamemon && (i + 1 == c.anuncio() || i == c.recusa()) {
        return raro_duracao_mamemon(j.f.campanha.xz_raro().unwrap_or(raro_xz(c).0));
    }
    raro_tempo(c, i, entrada)
}

fn raro_xz(c: CenaRaro) -> (Pe, Pe) {
    use CenaRaro::*;
    match c {
        Piximon => ((-768., -1235.), (-2444., -3233.)),
        Mamemon => ((2848., 1443.), (3800., -3100.)),
        MetalMamemon => ((-1702., -115.), (-3120., 1836.)),
    }
}
fn raro_tela(c: CenaRaro, (x, z): Pe) -> Pe {
    use CenaRaro::*;
    match c {
        Piximon => {
            let (u, v, w) = (x - 5000., 4000., z + 11000.);
            let k = 1406. / (-0.38314554 * u + 0.37332129 * v + 0.84488503 * w);
            (
                512. + k * (0.91072879 * u + 0.41300492 * w),
                192. + k * (0.15418353 * u + 0.92770211 * v - 0.33999445 * w),
            )
        }
        Mamemon => {
            let (u, v, w) = (x + 830., 2160., z + 15010.);
            let k = 1532. / (0.09219037 * v + 0.9957414 * w);
            (640. + k * u, 192. + k * (0.9957414 * v - 0.09219037 * w))
        }
        MetalMamemon => {
            let (u, v, w) = (x + 5346., 2954., z - 276.);
            let k = 772. / (0.70574958 * u + 0.68203521 * v + 0.19169117 * w);
            (
                320. + k * (0.26211692 * u - 0.96503612 * w),
                384. + k * (-0.65818861 * u + 0.73131934 * v - 0.17877297 * w),
            )
        }
    }
}
// MIHA01. Nos primeiros 100 ciclos há dez trechos de 323 unidades.
// O restante após a última emissão 054E vem diretamente de SHL1.
fn raro_duracao_mamemon(origem: Pe) -> f32 {
    let alvo = raro_xz(CenaRaro::Mamemon).1;
    let total = (alvo.0 - origem.0).hypot(alvo.1 - origem.1);
    let resto = total - 10. * crate::atores::avanco_corrida(137, 10.);
    let mut q = 0;
    while q < 200 && crate::atores::avanco_corrida(137, q as f32) < resto {
        q += 1;
    }
    100. + q as f32
}
fn raro_correr(c: CenaRaro, a: Pe, q: f32) -> AtorCanion {
    let b = raro_xz(c).1;
    let id = c.id();
    let (periodo, repeticoes) = if c == CenaRaro::MetalMamemon {
        (20., 3.)
    } else {
        (10., 10.)
    };
    let voltas = (q / periodo).floor().min(repeticoes);
    let u = q - voltas * periodo;
    let d =
        crate::atores::avanco_corrida(id, periodo) * voltas + crate::atores::avanco_corrida(id, u);
    let total = (b.0 - a.0).hypot(b.1 - a.1);
    let pe = raro_tela(c, interpolar_gc(a, b, d / total));
    let ang = olhar_gc(raro_tela(c, a), raro_tela(c, b));
    let ator = AtorCanion::novo(id, pe, ang);
    if d < total {
        ator.pose(4, u)
    } else {
        ator.pose(0, q - 60.)
    }
}
fn raro_marcas(c: CenaRaro, i: u8, m: MovimentoRaro, ate: f32, tocar: &mut dyn FnMut(u8)) {
    use CenaRaro::*;
    let de = m.q;
    let ate = ate.min(m.fim);
    if m.entrada {
        if de < 0.001 && ate >= 0.001 {
            match (c, i) {
                (Piximon, 2) => tocar(162),
                (Mamemon, 0 | 6) => tocar(163),
                _ => {}
            }
        }
        return;
    }
    if c == Mamemon && i == 3 && de < 20. && ate >= 20. {
        tocar(163);
    }
    if i + 1 != c.anuncio() && i != c.recusa() {
        return;
    }
    for n in de as u16 + 1..=ate as u16 {
        match c {
            // #4 até q60. Depois, #0 repete o bater das asas a cada 16 ciclos.
            Piximon if (n < 60 && n % 10 == 8) || (n >= 60 && (n - 60) % 16 == 8) => tocar(9),
            Mamemon
                if (n < 100 && n % 10 == 3) || (n >= 100 && matches!((n - 100) % 14, 3 | 10)) =>
            {
                tocar(26)
            }
            MetalMamemon if n < 71 && matches!(n % 20, 3 | 10 | 17) => tocar(26),
            _ => {}
        }
    }
    if i + 1 == c.anuncio() && de < m.fim && ate >= m.fim {
        tocar(12);
    }
}
fn sons_raro(
    _j: &crate::jogo::Jogo,
    c: CenaRaro,
    i: u8,
    m: MovimentoRaro,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    raro_marcas(c, i, m, ate, tocar)
}
fn sons_fala_raro(
    _j: &crate::jogo::Jogo,
    c: CenaRaro,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaRaro::*;
    if i == c.anuncio() {
        return;
    }
    if c == Piximon {
        for q in de as u32 + 1..=ate as u32 {
            if q % 16 == 8 {
                tocar(9);
            }
        }
    }
    if i == c.escolha() && c != MetalMamemon {
        let inicio = if c == Mamemon { 20. } else { 0. };
        for q in [32., 40.] {
            if de + inicio < q && q <= ate + inicio {
                tocar(18);
            }
        }
    }
}

fn plano_raro(j: &crate::jogo::Jogo, c: CenaRaro, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    let (fd, _) = j.pc.origem_raro.unwrap_or((t, p));
    palco_raro(
        c,
        i,
        j.f.amigo,
        fd,
        j.f.campanha.xz_raro().unwrap_or(raro_xz(c).0),
        j.pc.cena_raro,
        j.pc.tempo_fala.max(0.) * 20.,
    )
}
fn palco_raro(
    c: CenaRaro,
    i: u8,
    id: u32,
    origem: Pe,
    inicio: Pe,
    m: Option<MovimentoRaro>,
    fala: f32,
) -> PlanoCanion {
    use CenaRaro::*;
    let q = m.map_or(0., |m| m.q.clamp(0., m.fim));
    let saida = m.is_some_and(|m| !m.entrada);
    let correndo = saida && (i + 1 == c.anuncio() || i == c.recusa());
    let anunciado = i == c.anuncio();
    let tempo = fala + q;
    let volta = if anunciado { (q / 10.).min(1.) } else { 0. };
    let porta = raro_tela(c, inicio);
    let porte = crate::portes::raio(id);
    let espaco = (porte * 1.2 + 27.).clamp(57., 107.);
    let (fd, fc, base) = match c {
        Piximon => ((417., 164.), (417. + espaco, 174.), (436., 166.)),
        Mamemon => ((931., 263.), (931. - espaco, 248.), (921., 265.)),
        MetalMamemon => ((498., 340.), (498. - espaco, 323.), (491., 354.)),
    };
    let offset = raro_tela(c, raro_xz(c).0);
    let ajustar = |p: Pe| (p.0 + (porta.0 - offset.0), p.1 + (porta.1 - offset.1));
    let (fd, fc, base) = (ajustar(fd), ajustar(fc), ajustar(base));
    let raro = if correndo {
        raro_correr(c, inicio, q)
    } else {
        let (clipe, instante) = match (c, i) {
            (Mamemon, 2) if saida => (29, q),
            (Mamemon, 3) if saida => (28, q),
            (Mamemon, 3) => (29, 60. + tempo),
            _ => (0, tempo),
        };
        AtorCanion::novo(c.id(), porta, olhar_gc(porta, fd)).pose(clipe, instante)
    };
    let olhar = if anunciado {
        raro_tela(c, raro_xz(c).1)
    } else {
        raro.pe
    };
    let (anim, u) = match (c, i) {
        (Piximon, 4) => (16, tempo),
        (Mamemon, 0) if saida => (16, q),
        (Mamemon, 1) => (16, 20. + tempo),
        (Mamemon, 2) if saida && q >= 40. => (20, q - 40.),
        (Mamemon, 3) if !saida => (20, 20. + tempo),
        (Mamemon, 4) if saida => (19, q),
        (Mamemon, 5) => (19, 20. + tempo),
        _ => (0, tempo),
    };
    let fd = interpolar_gc(fd, origem, volta);
    let mut atores = vec![
        AtorCanion::novo(0, fd, olhar_gc(fd, olhar)).pose(anim, u),
        AtorCanion::novo(id, fc, olhar_gc(fc, olhar)).pose(0, tempo),
    ];
    if !anunciado && !(correndo && m.is_some_and(|a| q >= a.fim)) {
        atores.push(raro);
    }
    let pano = if correndo {
        (q / 20.).min(1.) * ((m.map_or(0., |m| m.fim) - q) / 20.).clamp(0., 1.)
    } else {
        0.
    };
    let centro = interpolar_gc(base, interpolar_gc(base, olhar, 0.28), pano);
    let zoom = (4.1 - (porte - 36.).max(0.) * 0.022).max(3.2) - pano * 0.78;
    PlanoCanion {
        centro: interpolar_gc(centro, origem, volta),
        zoom: zoom + (3.1 - zoom) * volta,
        atores,
    }
}

#[cfg(test)]
mod testes_palco_raro {
    use super::*;
    use CenaRaro::*;
    fn acao(q: f32, fim: f32) -> MovimentoRaro {
        MovimentoRaro {
            q,
            fim,
            entrada: false,
        }
    }
    #[test]
    fn raros_correm_ate_os_alvos_de_cada_mapa() {
        let perto = |a: Pe, b: Pe| (a.0 - b.0).hypot(a.1 - b.1) < 0.004;
        for (c, ini, alvo, fim) in [
            (Piximon, (368.491, 133.358), (51.612, 181.988), 100.),
            (Mamemon, (979.807, 250.574), (1228.233, 325.758), 141.),
            (MetalMamemon, (548.011, 355.214), (136.779, 466.730), 71.),
        ] {
            assert!(perto(raro_correr(c, raro_xz(c).0, 0.).pe, ini));
            let mut antes = ini;
            for q in 1..=fim as u32 {
                let ator = raro_correr(c, raro_xz(c).0, q as f32);
                assert!((antes.0 - ator.pe.0).hypot(antes.1 - ator.pe.1) < 12.);
                antes = ator.pe;
            }
            assert!(perto(antes, alvo));
            for i in [c.anuncio() - 1, c.recusa()] {
                assert_eq!(raro_tempo(c, i, false), fim);
                let antes = palco_raro(c, i, 5, ini, raro_xz(c).0, Some(acao(fim - 1., fim)), 0.);
                let depois = palco_raro(c, i, 5, ini, raro_xz(c).0, Some(acao(fim, fim)), 0.);
                assert_eq!(antes.atores[2].id, c.id());
                assert_eq!(depois.atores.len(), 2);
                let teste = |passo: f32| {
                    let mut v = Vec::new();
                    let mut t = 0.;
                    while t < fim {
                        raro_marcas(c, i, acao(t, fim), t + passo, &mut |s| v.push(s));
                        t += passo;
                    }
                    v
                };
                let sons = teste(0.31);
                assert_eq!(sons, teste(fim));
                assert_eq!(sons.contains(&12), i < c.anuncio());
            }
        }
    }
    #[test]
    fn raros_mamemon_percurso_da_patrulha() {
        let (ini, alvo) = raro_xz(Mamemon);
        assert_eq!(raro_duracao_mamemon(ini), 141.);
        for k in 0..=10 {
            let p = interpolar_gc(ini, (1526., 2716.), k as f32 / 10.);
            let fim = raro_duracao_mamemon(p);
            let pe = raro_tela(Mamemon, p);
            let antes = palco_raro(Mamemon, 6, 5, pe, p, None, 1.);
            let partida = palco_raro(Mamemon, 6, 5, pe, p, Some(acao(0., fim)), 1.);
            assert_eq!(antes.atores[2].pe, pe);
            assert_eq!(partida.atores[2].pe, pe);
            assert_eq!(raro_correr(Mamemon, p, fim).pe, raro_tela(Mamemon, alvo));
            assert_ne!(
                raro_correr(Mamemon, p, fim - 1.).pe,
                raro_tela(Mamemon, alvo)
            );
        }
    }
    #[test]
    fn raros_mamemon_gestos_apos_a_luta() {
        let m = |i, q| {
            palco_raro(
                Mamemon,
                i,
                5,
                (987., 285.),
                raro_xz(Mamemon).0,
                Some(acao(q, 60.)),
                0.,
            )
        };
        assert_eq!(m(2, 25.).atores[2].clipe, Some((29, 25.)));
        assert_eq!(m(2, 41.).atores[0].clipe, Some((20, 1.)));
        assert_eq!(m(3, 9.).atores[2].clipe, Some((28, 9.)));
        assert_eq!(m(4, 5.).atores[0].clipe, Some((19, 5.)));
        assert_eq!(raro_tempo(Mamemon, 2, false), 60.);
    }
}
