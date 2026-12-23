// FRZL: o script comum 203/51 roda na neve e os dois diálogos no iglu.
// As marcações são contadas em ciclos de 20 Hz, a partir de zero.
struct RaizFrigimon {
    marcha: &'static [u8],
    queda: &'static [u8],
}
impl RaizFrigimon {
    fn obter(id: u32) -> Option<Self> {
        let bytes = include_bytes!("../recursos/dados/raizes-frigimon.dat");
        let mut dados = bytes.strip_prefix(b"FRI2")?;
        while dados.len() >= 4 {
            let (ator, n, m) = (dados[0] as u32, dados[1] as usize, dados[2] as usize);
            let fim = 4 + n * 4 + m * 8;
            if id == ator && n > 1 && m > 0 {
                return Some(Self {
                    marcha: dados.get(4..4 + n * 4)?,
                    queda: dados.get(4 + n * 4..fim)?,
                });
            }
            dados = dados.get(fim..)?;
        }
        None
    }
    fn ler(d: &[u8], i: usize) -> f32 {
        f32::from_le_bytes(d[4 * i..4 * i + 4].try_into().unwrap())
    }
    fn aproximar(&self, q: f32) -> f32 {
        let d = self.marcha;
        let n = d.len() / 4 - 1;
        let u = q.max(0.).rem_euclid(n as f32);
        let k = u as usize;
        let a = Self::ler(d, k);
        Self::ler(d, n) * (q / n as f32).floor() + a + (Self::ler(d, k + 1) - a) * u.fract()
    }
    fn cair(&self, q: f32) -> Pe {
        let d = self.queda;
        let n = d.len() / 8 - 1;
        let q = q.clamp(0., n as f32);
        let k = q as usize;
        let v = |i| (Self::ler(d, 2 * i), Self::ler(d, 2 * i + 1));
        interpolar_gc(v(k), v((k + 1).min(n)), q.fract())
    }
}

fn tempo_frigimon(cena: CenaFrigimon, i: u8, entrada: bool, id: u32) -> f32 {
    use CenaFrigimon::*;
    match (cena, i, entrada) {
        (Resgate, 0, true) => 4.,
        (Resgate, 0, false) => 102., // aproximação, #23 e três intervalos de 30
        (Abrigo, 0, true) => 15.,
        (Abrigo, 0, false) => 55.,
        (Abrigo, 1 | 3, false) => 5.,
        (Abrigo, 5, false) => 15.,
        (Abrigo, 6, false) => 45.,
        (Abrigo, 8, false) => 35.,
        (Abrigo, 12, false) => {
            // FD4E, pausa de 20 ciclos, FC4E, mais 20 e barreiras FD4A/FC4A.
            let mut q = 20;
            while q < 75 && crate::atores::avanco_corrida(id, q as f32) < 1240.8 {
                q += 1;
            }
            (q + 20) as f32
        }
        (Convite, 5 | 11, false) => 15.,
        (Convite, 6, false) => 5.,
        (Convite, 9, false) => 77., // 17 até o desvio, depois 3 × 20
        _ => 0.,
    }
}

fn duracao_frigimon(j: &crate::jogo::Jogo, cena: CenaFrigimon, i: u8, entrada: bool) -> f32 {
    tempo_frigimon(cena, i, entrada, j.f.amigo)
}

fn som_frigimon_intervalo(
    cena: CenaFrigimon,
    i: u8,
    id: u32,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaFrigimon::*;
    for q in de.max(0.) as u32 + 1..=ate.max(0.) as u32 {
        let som = match (cena, i) {
            (Resgate, 0) if q < 12 => crate::atores::som_fatorial(id, 2, q),
            (Resgate, 0) => {
                let u = q - 12;
                if u == 30 {
                    tocar(175);
                }
                if u == 60 {
                    tocar(66);
                }
                crate::atores::som_fatorial(id, 23, u)
            }
            (Abrigo, 0) if matches!(q, 49 | 54) => Some(18),
            (Abrigo, 12) => {
                if q <= 28 && matches!(q % 12, 2 | 8) {
                    tocar(18);
                }
                if q > 20 {
                    crate::atores::som_fatorial(id, 4, q - 20)
                } else {
                    None
                }
            }
            (Convite, 9) => {
                // O segundo trecho de #4 reinicia a passada.
                if q == 77 {
                    tocar(12);
                }
                let u = if q < 17 { q } else { q - 17 };
                if q < 50 && matches!(u % 20, 3 | 13) {
                    Some(16)
                } else {
                    None
                }
            }
            (Convite, 11) if matches!(q, 9 | 14) => Some(18),
            _ => None,
        };
        if let Some(slot) = som {
            tocar(slot);
        }
    }
}

fn sons_frigimon(
    j: &crate::jogo::Jogo,
    cena: CenaFrigimon,
    i: u8,
    m: MovimentoFrigimon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if !m.entrada {
        som_frigimon_intervalo(cena, i, j.f.amigo, m.q, ate.min(m.fim), tocar);
    }
}

fn sons_fala_frigimon(
    j: &crate::jogo::Jogo,
    cena: CenaFrigimon,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaFrigimon::*;
    match (cena, i) {
        (Resgate, 1) if de < 80. => {
            for (q, slot) in crate::atores::sons_queda(j.f.amigo, 43) {
                let q = (q as f32).max(0.001);
                if de < q && ate >= q {
                    tocar(slot);
                }
            }
        }
        (Abrigo, 1) | (Convite, 12) if de < 4. && ate >= 4. => tocar(18),
        _ => {}
    }
}

fn tela_iglu((x, z): Pe) -> Pe {
    let (u, v, w) = (x + 46., 2144., z + 2690.);
    let k = 463. / (0.00693222 * u + 0.61627476 * v + 0.78750071 * w);
    (
        192. + k * (0.99996126 * u - 0.00880248 * w),
        128. + k * (-0.00542474 * u + 0.78753122 * v - 0.61625088 * w),
    )
}

fn rumo_frigimon(a: Pe, b: Pe, d: f32) -> Pe {
    let f = (d / (a.0 - b.0).hypot(a.1 - b.1)).clamp(0., 1.);

    // A porta termina na borda da superfície. Fora do mapa o ator já
    // está em um corredor invisível, mas o controlador aguarda a barreira.
    tela_iglu(interpolar_gc(a, b, f))
}

fn frigimon_neve(id: u32, t: Pe, p: Pe, abertura: bool, i: u8, q: f32, fala: f32) -> PlanoCanion {
    let raiz = RaizFrigimon::obter(id);
    let grande = crate::portes::raio(id);
    let lado = if p.0 < t.0 && t.0 > 170. { -1. } else { 1. };
    let distancia = grande + 69.;
    let fim = (t.0 + lado * distancia, t.1 - 14.);
    let inicio = (fim.0 + lado * 31., fim.1 - 10.);
    let u = if i > 0 {
        12.
    } else if abertura {
        0.
    } else {
        q.min(12.)
    };
    let f = raiz
        .as_ref()
        .map_or(u / 12., |r| r.aproximar(u) / r.aproximar(12.).max(1.));
    let mut fc = interpolar_gc(inicio, fim, f);
    let ang = olhar_gc(fc, t);
    let (clipe, v) = if i == 1 {
        // O banco QDA2 inclui o esqueleto em repouso no mundo. A raiz
        // de queda varia de espécie para espécie, inclusive no eixo lateral.
        if let Some(r) = raiz {
            let (x, z) = r.cair(fala);
            let (s, c) = ang.sin_cos();
            let escala = 0.145 * crate::portes::fator(id);
            fc.0 += (x * c + z * s) * escala;
            fc.1 += (-x * s + z * c) * escala * 0.6;
        }
        (43, fala)
    } else if q >= 12. && !abertura {
        (23, q - 12.)
    } else if u > 0. {
        (2, u)
    } else {
        (0, fala)
    };
    let olhar = olhar_gc(t, fc);
    let fd = AtorCanion::novo(
        0,
        t,
        if abertura {
            olhar * (q / 4.).clamp(0., 1.)
        } else {
            olhar
        },
    )
    .pose(0, fala + q);
    let zoom = (4.1 - (grande - 26.).max(0.) * 0.03).max(3.1);
    let centro = ((fim.0 + t.0) * 0.5, t.1 - 1.);
    PlanoCanion {
        centro,
        zoom,
        atores: vec![fd, AtorCanion::novo(id, fc, ang).pose(clipe, v)],
    }
}

fn plano_frigimon(j: &crate::jogo::Jogo, cena: CenaFrigimon, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    let (t, p) = j.pc.origem_frigimon.unwrap_or((t, p));
    let m = j.pc.cena_frigimon;
    // Em FRZL06 a mata ocupa o lado oeste da trilha onde a dupla cai.
    let p = if j.f.campanha.local == Some(93) && t.0 < 380. {
        (t.0 + 40., p.1)
    } else {
        p
    };
    palco_frigimon(
        cena,
        i,
        j.f.amigo,
        t,
        p,
        m.map_or(0., |x| x.q.clamp(0., x.fim)),
        m.is_some_and(|x| x.entrada),
        m.is_some_and(|x| !x.entrada),
        j.pc.tempo_fala.max(0.) * 20.,
    )
}

fn palco_frigimon(
    cena: CenaFrigimon,
    i: u8,
    id: u32,
    t: Pe,
    p: Pe,
    q: f32,
    entrada: bool,
    saida: bool,
    fala: f32,
) -> PlanoCanion {
    use CenaFrigimon::*;
    if cena == Resgate {
        return frigimon_neve(id, t, p, entrada, i, q, fala);
    }
    let abrigo = cena == Abrigo;
    let partida = if abrigo && (i == 13 || i == 12 && saida) {
        if i == 13 {
            100.
        } else {
            q
        }
    } else {
        0.
    };
    let porta = (93., -1700.);
    let pos_eyuk = (-154., 301.);
    let desvio = (-540., -336.);
    let mut e = tela_iglu(pos_eyuk);
    let mut fd = tela_iglu((552., -415.));
    let mut fc = if abrigo { (107., 161.) } else { (299., 115.) };
    let mut gesto_fd = 0;
    let mut gesto_fc = 0;
    let mut gesto_eyuk = 0;
    let mut tempo_fd = fala + q;
    let mut tempo_fc = tempo_fd;
    let mut tempo_eyuk = tempo_fd;
    let mut ang_fd = olhar_gc(fd, e);
    let mut ang_fc = olhar_gc(fc, e);
    let mut ang_eyuk = olhar_gc(e, fd);
    let mut atores = vec![];
    let mut centro = (194., 153.);
    let mut zoom = 3.65;
    if abrigo {
        let (anim, instante) = match i {
            0 if entrada => (24, q),
            0 if !saida => (24, 15. + fala),
            0 if q >= 40. => (15, q - 40.),
            1 if !saida => (15, 15. + fala),
            5 if saida => (25, q),
            6 if !saida => (25, 15. + fala),
            6 if q >= 30. => (7, q - 30.),
            7 => (7, 15. + fala),
            8 if saida && q >= 20. => (19, q - 20.),
            9 => (19, 15. + fala),
            _ => (0, tempo_fd),
        };
        gesto_fd = anim;
        tempo_fd = instante;
        let virar = |yaw: f32| {
            let theta = yaw * std::f32::consts::PI / 2048.;
            let alvo = tela_iglu((552. - 100. * theta.sin(), -415. - 100. * theta.cos()));
            olhar_gc(fd, alvo)
        };
        ang_fd = match i {
            0 if saida && q < 20. => virar(1050.),
            0 if saida && q < 40. => virar(1561.),
            1 if saida => virar(1050.),
            3 if saida => virar(25.),
            4 | 7 | 9 => olhar_gc(fd, fc),
            5 if !saida => olhar_gc(fd, fc),
            6 if saida && q >= 30. => olhar_gc(fd, fc),
            8 if saida && q >= 20. => olhar_gc(fd, fc),
            _ => ang_fd,
        };
        if partida > 0. {
            fd = rumo_frigimon((552., -415.), porta, 50. * partida);
            ang_fd = olhar_gc(fd, tela_iglu(porta));
            gesto_fd = 3;
            tempo_fd = partida;
            let u = (partida - 20.).max(0.);
            if u > 0. {
                let progresso = crate::atores::avanco_corrida(id, u) / 1240.8;
                fc = interpolar_gc(fc, tela_iglu(porta), progresso);
                ang_fc = olhar_gc(fc, tela_iglu(porta));
                gesto_fc = 4;
                tempo_fc = u;
            }
            ang_eyuk = olhar_gc(e, fd);
        }
        if i == 13 {
            centro = (193., 130.);
            zoom = 4.35;
        }
    } else {
        match i {
            2 if saida => ang_eyuk = olhar_gc(e, fc),
            3 => ang_eyuk = olhar_gc(e, fc),
            5 if saida => {
                gesto_fd = 19;
                tempo_fd = q;
            }
            6 if !saida => {
                gesto_fd = 19;
                tempo_fd = 15. + fala;
            }
            6 if saida => {
                gesto_eyuk = 11;
                tempo_eyuk = q;
            }
            7..=9 => {
                gesto_eyuk = 11;
                tempo_eyuk = 5. + fala;
            }
            11 if saida => {
                gesto_fd = 15;
                tempo_fd = q;
            }
            12 => {
                gesto_fd = 15;
                tempo_fd = 15. + fala;
            }
            _ => {}
        }
        if i == 9 && saida {
            let (de, ate, u) = if q < 17. {
                (pos_eyuk, desvio, q)
            } else {
                (desvio, porta, q - 17.)
            };
            e = rumo_frigimon(de, ate, crate::atores::avanco_corrida(145, u));
            ang_eyuk = olhar_gc(tela_iglu(de), tela_iglu(ate));
            ang_fd = olhar_gc(fd, e);
            ang_fc = olhar_gc(fc, e);
            gesto_eyuk = 4;
            tempo_eyuk = u;
            centro = interpolar_gc(centro, (186., 194.), q / 28.);
            zoom -= 0.45 * (q / 28.).min(1.);
        }
    }
    if fd.1 < 326. {
        atores.push(AtorCanion::novo(0, fd, ang_fd).pose(gesto_fd, tempo_fd));
    }
    if fc.1 < 326. {
        atores.push(AtorCanion::novo(id, fc, ang_fc).pose(gesto_fc, tempo_fc));
    }
    if !(cena == Convite && i == 10) && e.1 < 326. {
        atores.push(AtorCanion::novo(145, e, ang_eyuk).pose(gesto_eyuk, tempo_eyuk));
    }
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}

#[cfg(test)]
mod testes_palco_frigimon {
    use super::*;
    use CenaFrigimon::*;

    #[test]
    fn frigimon_dupla_e_queda_com_as_dezessete_especies() {
        for id in [1, 2, 3, 5, 8, 9, 15, 16, 19, 21, 29, 30, 32, 43, 44, 47, 51] {
            let r = RaizFrigimon::obter(id).unwrap();
            assert!(r.aproximar(12.) > 60.);
            assert_eq!(r.cair(999.), r.cair(1000.));
            let obter =
                |i, q, fala| frigimon_neve(id, (280., 182.), (320., 175.), false, i, q, fala);
            let p = obter(0, 12., 0.);
            assert_eq!(p.atores[1].clipe, Some((23, 0.)));
            let de = obter(0, 102., 0.);
            assert_eq!(de.atores[1].clipe, Some((23, 90.)));
            let ate = obter(1, 0., 0.);
            assert_eq!(ate.atores[1].clipe, Some((43, 0.)));
            assert_eq!(de.atores[1].pe, ate.atores[1].pe);
            assert_eq!(obter(1, 0., 60.).atores.len(), 2);
        }
        assert_eq!(RaizFrigimon::obter(5).unwrap().cair(20.), (0., 200.));
        assert_eq!(RaizFrigimon::obter(3).unwrap().cair(20.), (0., 125.));
    }

    #[test]
    fn frigimon_ritmo_e_marcas_sonoras() {
        for (c, i, id, d) in [
            (Resgate, 0, 5, 102.),
            (Abrigo, 0, 5, 55.),
            (Abrigo, 12, 5, 48.),
            (Abrigo, 12, 3, 49.),
            (Convite, 6, 42, 5.),
            (Convite, 9, 42, 77.),
        ] {
            assert_eq!(tempo_frigimon(c, i, false, id), d);
            let ouvir = |delta: f32| {
                let mut de: f32 = 0.;
                let mut v = vec![];
                while de < d {
                    let ate = (de + delta).min(d);
                    som_frigimon_intervalo(c, i, id, de, ate, &mut |s| v.push(s));
                    de = ate;
                }
                v
            };
            let sons = ouvir(0.333);
            assert_eq!(sons, ouvir(d));
            if c == Resgate {
                assert_eq!(
                    sons.iter()
                        .filter(|&&s| s == 175 || s == 66)
                        .copied()
                        .collect::<Vec<_>>(),
                    [175, 66]
                );
            } else if c == Convite && i == 9 {
                assert_eq!(sons, [16, 16, 16, 16, 16, 12]);
            }
        }
    }

    #[test]
    fn frigimon_entrada_gesto_desvio_e_saida_pela_porta() {
        let pos = |c, i, q, saida, f| {
            palco_frigimon(c, i, 5, (164., 145.), (230., 150.), q, false, saida, f)
        };
        let perto = |p: Pe, r: Pe| (p.0 - r.0).hypot(p.1 - r.1) < 0.003;
        let p = pos(Abrigo, 0, 0., false, 0.);
        assert!(perto(p.atores[0].pe, (277.849, 170.074)));
        assert!(perto(p.atores[2].pe, (175.081, 108.584)));
        assert_eq!(pos(Abrigo, 13, 0., false, 0.).atores.len(), 1);
        assert_eq!(
            pos(Convite, 6, 5., true, 0.).atores[2].clipe,
            Some((11, 5.))
        );
        assert_eq!(
            pos(Convite, 7, 0., false, 0.).atores[2].clipe,
            Some((11, 5.))
        );
        assert!(perto(
            pos(Convite, 9, 17., true, 0.).atores[2].pe,
            (116.863, 163.107)
        ));
        assert_eq!(pos(Convite, 9, 77., true, 0.).atores.len(), 2);
        assert_eq!(pos(Convite, 10, 0., false, 0.).atores.len(), 2);
    }
}
