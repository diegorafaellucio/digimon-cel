// SLUS USA 800DE058, 800DE0D0, 800DE480, 800DE5E8 e 800DF390.
// Os índices são os clipes MMD, os tempos em ciclos de 20 Hz.
const SONS_CUIDADOS: &[u8; 2744] = include_bytes!("../recursos/som/sons-cuidados.dat");
fn faixa_cuidado(id: u32, anim: u8) -> Option<[u8; 6]> {
    if id > 65 || id == 62 || anim >= 18 {
        return None;
    }
    const C: &[u8; 7128] = include_bytes!("../recursos/dados/ciclos-cuidados.dat");
    let i = (18 * id as usize + anim as usize) * 6;
    (C[i] != 0).then(|| C[i..i + 6].try_into().unwrap())
}

// 800DF4DC mede a distância no plano XZ da ilha. As unidades do
// terreno do PC já são 0,145 vezes as unidades da tabela do disco.
pub(crate) fn distancia_cuidado(id: u32) -> f32 {
    const DIST: &[u8; 65] = include_bytes!("../recursos/som/oferta-cuidados.dat");
    let k = DIST.get(id.wrapping_sub(1) as usize).copied().unwrap_or(10);
    (160. + 20. * f32::from(k)) * 0.145
}

// 800C1D6C..800C1DF4. Para 1xxx diferente de 0 e FF, o jogo
// decrementa antes de saltar. [espécie, clipe, início, fim, vezes]
// em ciclos com índice zero. As outras repetições estão em ciclos-cuidados.
const CICLOS_FINITOS: [[u8; 5]; 13] = [
    [3, 15, 10, 25, 5],
    [3, 16, 11, 18, 3],
    [5, 15, 10, 30, 5],
    [5, 16, 10, 30, 5],
    [6, 15, 6, 20, 3],
    [6, 16, 6, 20, 3],
    [8, 15, 8, 32, 5],
    [8, 16, 10, 20, 5],
    [9, 15, 10, 30, 5],
    [9, 16, 20, 34, 5],
    [17, 15, 10, 25, 5],
    [17, 16, 11, 18, 3],
    [32, 13, 8, 20, 2],
];
fn ciclo_finito(id: u32, anim: u8) -> Option<(f32, f32, f32)> {
    CICLOS_FINITOS
        .iter()
        .find(|c| c[0] as u32 == id && c[1] == anim)
        .map(|&[_, _, a, b, n]| (a as f32, b as f32, (n - 1) as f32 * (b - a) as f32))
}

fn quadro_finito(id: u32, anim: u8, q: f32) -> f32 {
    let Some((a, b, extra)) = ciclo_finito(id, anim) else {
        return q;
    };
    if q >= b + extra {
        q - extra
    } else if q >= b {
        a + (q - a).rem_euclid(b - a)
    } else {
        q
    }
}

pub(crate) fn duracao_cuidado(id: u32, anim: u8) -> f32 {
    match anim {
        2 if id <= 65 && id != 62 => {
            const PASSOS: &[u8; 36140] = include_bytes!("../recursos/dados/passos-brinquedos.dat");
            f32::from(PASSOS[id as usize * 260 + 1])
        }
        4 => dados_corrida(id).map_or(0., |d| d.periodo as f32),
        _ => faixa_cuidado(id, anim).map_or(0., |f| {
            f32::from(f[3]) + ciclo_finito(id, anim).map_or(0., |(_, _, extra)| extra)
        }),
    }
}

pub(crate) fn sons_cuidado(id: u32, anim: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    if id > 65 || id == 62 || !(de.is_finite() && ate.is_finite() && ate > de) {
        return;
    }
    let dentro = |q: f32| de < q.max(0.001) && q.max(0.001) <= ate;
    if matches!(anim, 2 | 4) {
        let d = dados_corrida(id);
        for k in de.max(0.) as u32..=ate.min(de + 2048.) as u32 {
            if !dentro(k as f32) {
                continue;
            }
            if anim == 2 {
                sons_brinquedos(id, 2, k).for_each(&mut *tocar);
            } else if let Some(d) = &d {
                for e in d.efeitos.chunks_exact(2) {
                    if k as usize % d.periodo == e[0] as usize {
                        tocar(e[1]);
                    }
                }
            }
        }
        return;
    }
    let Some([_, a, b, _, _, _]) = faixa_cuidado(id, anim) else {
        return;
    };
    let repetir = matches!(anim, 15 | 16) && b > a;
    for e in SONS_CUIDADOS.chunks_exact(4) {
        if (e[0] as u32, e[1]) != (id, anim) {
            continue;
        }
        let q = f32::from(e[2]);
        if let Some((ini, fim, extra)) = ciclo_finito(id, anim) {
            if q >= ini && q < fim {
                let mut marca = q;
                while marca <= q + extra {
                    if dentro(marca) {
                        tocar(e[3]);
                    }
                    marca += fim - ini;
                }
            } else if dentro(if q >= fim { q + extra } else { q }) {
                tocar(e[3]);
            }
        } else if repetir && e[2] >= a && e[2] < b {
            let ciclo = f32::from(b - a);
            let n = ((de - q) / ciclo).floor().max(0.);
            for k in 0..=1 + ((ate - de).min(2048.) / ciclo) as u32 {
                if dentro(q + ciclo * (n + k as f32)) {
                    tocar(e[3]);
                }
            }
        } else if (!repetir || e[2] < a) && dentro(q) {
            tocar(e[3]);
        }
    }
}

impl Atores {
    pub(crate) fn cuidado(
        &self,
        id: u32,
        anim: u8,
        q: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        self.cuidado_alto(id, anim, q, ang, x, y, escala, 0., t)
    }
    // A altura compensa apenas a oclusão. O chamador já descontou a
    // elevação na projeção de y, como em a_bordo.
    pub(crate) fn cuidado_alto(
        &self,
        id: u32,
        anim: u8,
        q: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        altura: f32,
        t: &mut crate::tela::Tela,
    ) {
        if !altura.is_finite() || !q.is_finite() {
            return;
        }
        let q = q.max(0.);
        let Some([slot, a, b, n, lo, hi]) = faixa_cuidado(id, anim) else {
            return self.a_bordo(
                id,
                if matches!(anim, 2 | 4) { anim } else { 0 },
                q,
                ang,
                x,
                y,
                escala,
                altura,
                t,
            );
        };
        let q = quadro_finito(id, anim, q);
        // BOYS segura a comida em #5 na repetição de uma amostra.
        let q = if b > a && q >= b as f32 {
            a as f32 + (q - a as f32).rem_euclid((b - a) as f32)
        } else {
            q.min((n - 1) as f32)
        };
        // O banco de brinquedos contém KUNE #13 até o último
        // quadro. A encenação antiga repete o miolo indefinidamente.
        // Usar o canal real para permitir a saída após duas passagens.
        let slot = if (id, anim) == (32, 13) { 211 } else { slot };
        if slot == 255 {
            return self.a_bordo(id, anim, q, ang, x, y, escala, altura, t);
        }
        let pos = f32::from(u16::from_le_bytes([lo, hi])) + q;
        self.render_apoio(
            id,
            slot,
            pos,
            ang,
            x,
            y,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Encontro,
            altura,
            false,
        )
    }
}

#[test]
fn cuidados_repeticoes_finitas() {
    assert_eq!(duracao_cuidado(3, 15), 97.);
    assert_eq!(duracao_cuidado(3, 16), 45.);
    assert_eq!(duracao_cuidado(32, 13), 39.);
    assert_eq!(quadro_finito(3, 16, 18.), 11.);
    assert_eq!(quadro_finito(3, 16, 32.), 18.);
    assert_eq!(quadro_finito(32, 13, 38.), 26.);
    for (id, anim, esp) in [
        (32, 13, vec![(9, 231), (21, 231)]),
        (3, 16, vec![(3, 89), (32, 26)]),
    ] {
        let mut eventos = Vec::new();
        for k in 1..100 {
            sons_cuidado(id, anim, (k - 1) as f32, k as f32, &mut |s| {
                eventos.push((k, s))
            });
        }
        assert_eq!(eventos, esp);
    }
}

#[cfg(test)]
mod testes_cuidados {
    use super::*;

    #[test]
    fn cuidados_tempos_e_tons() {
        assert_eq!(duracao_cuidado(0, 5), 21.);
        assert_eq!(
            [8, 10, 11, 12, 13].map(|c| duracao_cuidado(3, c)),
            [51., 51., 51., 41., 41.]
        );
        assert_eq!(
            [8, 10, 11, 12, 13].map(|c| duracao_cuidado(5, c)),
            [51., 41., 43., 41., 31.]
        );
        assert_eq!(duracao_cuidado(62, 8), 0.);
        assert!((distancia_cuidado(3) - 52.2).abs() < 0.005);
        assert!((distancia_cuidado(5) - 66.7).abs() < 0.005);
        for (id, c, esp) in [
            (0, 5, vec![243]),
            (3, 8, vec![184, 184, 184]),
            (3, 10, vec![89, 244]),
            (5, 10, vec![245]),
            (3, 11, vec![26, 129, 129]),
            (3, 12, vec![88]),
            (3, 13, vec![231]),
        ] {
            let mut res = vec![];
            for q in 0..250 {
                sons_cuidado(id, c, q as f32 / 4., (q + 1) as f32 / 4., &mut |v| {
                    res.push(v)
                });
            }
            assert_eq!(res, esp);
        }
        assert_eq!(SONS_CUIDADOS.len() / 4, 686);
    }
    #[test]
    fn cuidados_64_parceiros_e_treinador() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let mut t = crate::tela::Tela::nova();
        let mut total = 0;
        for id in (0..=65).filter(|&i| i != 62) {
            let m = a.obter(id).unwrap();
            let gestos: &[u8] = if id == 0 {
                &[5]
            } else {
                &[8, 10, 11, 12, 13, 15, 16]
            };
            for &anim in gestos {
                let [b, _, _, n, lo, hi] = faixa_cuidado(id, anim).unwrap();
                assert!(n > 1);
                let q = n as f32 * 0.42;
                let (w, h) = (crate::tela::W, crate::tela::H);
                t.px.fill(0);
                t.z.fill(0.);
                a.cuidado(
                    id,
                    anim,
                    q,
                    0.94,
                    w as f32 * 0.5,
                    h as f32 * 0.7,
                    3.,
                    &mut t,
                );
                let poses = match (b, anim) {
                    (255, 11) => m.kokatorimon.get(),
                    (255, 12) => m.berco.get(),
                    (255, 13) => m.brinquedos.get(),
                    _ => m.cuidados.get(),
                }
                .and_then(|v| v.as_ref())
                .unwrap_or_else(|| panic!("ausente {id}/{anim}"));
                if b != 255 {
                    let fim = u16::from_le_bytes([lo, hi]) as usize + n as usize;
                    assert!(fim <= poses.quadros[(b - 201) as usize]);
                }
                assert!(
                    t.px.iter().filter(|&&p| p != 0).take(80).count() == 80,
                    "invisível {id}/{anim}"
                );
                total += 1;
            }
        }
        assert_eq!(total, 449);
    }

    #[test]
    fn cuidados_previa_e_altura() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let mut t = crate::tela::Tela::nova();
        let pasta = std::env::var_os("DW_PREVIA_CUIDADOS").map(std::path::PathBuf::from);
        for (id, c) in [
            (0, 5),
            (3, 8),
            (5, 10),
            (3, 11),
            (3, 12),
            (3, 13),
            (14, 15),
            (14, 16),
            (38, 8),
        ] {
            t.px.fill(0x183248);
            t.z.fill(0.);
            let n = duracao_cuidado(id, c);
            for i in 0..4 {
                let q = (n - 1.) * [0., 0.25, 0.60, 0.92][i];
                let x = i as f32 * 320. + 160.;
                let y = 460.;
                let escala = if id == 5 || id == 38 { 3.6 } else { 5.6 };
                t.sombra(x, y, 70., 133.);
                a.cuidado(id, c, q, 1.05, x, y, escala, &mut t);
                t.centro(
                    x as i32,
                    546,
                    &format!("{} / {}    q {:.1}", id, c, q),
                    22,
                    0xfff8db,
                );
            }
            if let Some(pasta) = &pasta {
                t.salvar(&pasta.join(format!("cuidados-{id}-{c}.png")));
            }
        }
        t.px.fill(0);
        t.z.fill(200.);
        a.cuidado(3, 10, 24., 0.5, 640., 450., 4., &mut t);
        let baixo = t.px.iter().filter(|&&p| p != 0).count();
        a.cuidado_alto(3, 10, 24., 0.5, 640., 450., 4., 200., &mut t);
        assert!(t.px.iter().filter(|&&p| p != 0).count() > baixo + 100);
    }
}
