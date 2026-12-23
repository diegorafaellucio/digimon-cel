//! ICSA03, grupos 81 e 84. As coordenadas de piso são as projeções de
//! (0,-150) e (1598,-959) de TRN2_REL. O relógio de cena roda a 20 Hz.
use super::*;
use crate::tela::{lerp, H, W};
const BLOCO: Pe = (456.783, 176.341);
const PONTA: Pe = (519.495, 347.377);
const PERIODO: i32 = 3 + 30;
pub(super) fn quebra(q: i32) -> bool {
    q % PERIODO == 3
}

fn tri(t: &mut Tela, c: Camera, v: [Pe; 3], cor: u32, op: u32) {
    crate::paisagem::pixels(
        v.map(|p| {
            let (x, y) = c.tela(p);
            [x, y, 0.]
        }),
        W,
        H,
        |i, _, _, _| {
            t.px[i] = lerp(t.px[i], cor, op);
        },
    )
}
fn quad(t: &mut Tela, c: Camera, [a, b, d, e]: [Pe; 4], cor: u32, op: u32) {
    tri(t, c, [a, b, d], cor, op);
    tri(t, c, [a, d, e], cor, op)
}
fn barra(t: &mut Tela, c: Camera, a: Pe, b: Pe, r: f32, cor: u32) {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let m = r / x.hypot(y).max(0.01);
    let ponto = |p: Pe, f: f32| (p.0 + f * y * m, p.1 - f * x * m);
    quad(
        t,
        c,
        [ponto(a, 1.), ponto(b, 1.), ponto(b, -1.), ponto(a, -1.)],
        cor,
        256,
    )
}
fn aro(t: &mut Tela, c: Camera, a: Pe, b: Pe, r: f32) {
    barra(t, c, a, b, r + 0.65, 0x173653);
    barra(t, c, a, b, r, 0x395775);
    barra(t, c, a, b, r * 0.63, 0x87b4c7);
    barra(
        t,
        c,
        (a.0 - 0.45, a.1 - 0.44),
        (b.0 - 0.45, b.1 - 0.44),
        r * 0.25,
        0xe9fffd,
    )
}
fn brilho(t: &mut Tela, c: Camera, (x, y): Pe, r: f32) {
    for k in [1., -1.] {
        tri(
            t,
            c,
            [(x - r, y), (x + r, y), (x, y + k * r * 0.26)],
            0xf5ffff,
            230,
        );
        tri(
            t,
            c,
            [(x, y - r * 1.32), (x, y + r * 1.32), (x + k * r * 0.22, y)],
            0xffffff,
            245,
        )
    }
}
// Peças 0 e 1 da referência. Faces envidraçadas com fraturas internas,
// moldura, travessas cruzadas e rebites. Ordem de trás para a frente.
fn bloco(t: &mut Tela, c: Camera, q: f32, ativo: bool, d: f32) {
    let vib = if ativo { (q * 0.62832).sin() * 1.8 } else { 0. };
    let ponto = |x: f32, y: f32, z: f32| {
        (
            403. - d + vib + 49. * x - 33. * y,
            143. - d + 17. * x + 24. * y - 0.8 * z,
        )
    };
    let base = [
        ponto(-1., 1., 0.),
        ponto(1., 1., 0.),
        ponto(1., -1., 0.),
        ponto(-1., -1., 0.),
    ];
    let topo = base.map(|(x, y)| (x, y - 83.));
    let (x, y) = c.tela(ponto(0., 0., 0.));
    t.sombra(x, y, 75. * c.zoom, 186.);
    quad(t, c, base, 0x244d73, 196);
    for (lado, a, b) in [(0, 3, 0), (1, 2, 3), (2, 0, 1), (3, 1, 2)] {
        let face =
            |u: f32, v: f32| passo(passo(base[a], base[b], u), passo(topo[a], topo[b], u), v);
        quad(
            t,
            c,
            [base[a], base[b], topo[b], topo[a]],
            [0x1e5479, 0x5cacf0, 0x96ebff, 0x559acf][lado],
            195,
        );
        for i in 0..8 {
            let u = i as f32 / 8.;
            let k = 0.22 + ((i * 27 + lado * 9) % 51) as f32 / 100.;
            tri(
                t,
                c,
                [face(u, 0.), face(u + 0.21, 0.), face(u + 0.08, k)],
                if i % 2 == 0 { 0x3864b0 } else { 0xb4fcff },
                113,
            );
            tri(
                t,
                c,
                [face(u, 1.), face(u + 0.22, 1.), face(u - 0.14, k)],
                0xeaffff,
                if i % 3 == 0 { 174 } else { 95 },
            );
        }
        for i in 0..14 {
            let u = ((i * 37 + lado * 13) % 96) as f32 / 100.;
            let v = ((i * 51 + lado * 19) % 93) as f32 / 100.;
            tri(
                t,
                c,
                [
                    face(u, v),
                    face(u + 0.12, v + 0.17),
                    face(u + 0.025, v - 0.03),
                ],
                0xe7ffff,
                155,
            )
        }
        if lado == 2 {
            for x in [0.07, 0.93] {
                aro(t, c, face(x, 0.02), face(0.5, 0.97), 1.1)
            }
        }
    }
    quad(t, c, topo, 0xc9fbff, 225);
    for i in 0..3 {
        aro(t, c, base[i], topo[i], 3.6);
        for p in [0.09, 0.91] {
            let (x, y) = passo(base[i], topo[i], p);
            for (r, col) in [(5., 0x1c4363), (3.7, 0x73b2cc), (2., 0xc9ecfd)] {
                quad(
                    t,
                    c,
                    [(x, y - r), (x + r, y), (x, y + r), (x - r, y)],
                    col,
                    256,
                )
            }
        }
    }
    for i in 0..4 {
        aro(t, c, topo[i], topo[(i + 1) % 4], 2.42);
        if i < 2 {
            aro(t, c, base[i], base[i + 1], 2.8)
        }
    }
    for i in 0..11 {
        let u = (i * 17 % 39) as f32 / 20. - 1.;
        let (x, y) = ponto(u, 1., 103.75);
        let r = (2.9 + 2.7 * (q * 0.14 + i as f32 * 1.57).sin()).max(0.);
        brilho(t, c, (x, y), r)
    }
    if ativo {
        for i in 0..17 {
            let f = (q + 7. * i as f32) % 17.;
            let (x, y) = passo(base[0], base[1], (i * 7 % 17) as f32 / 17.);
            let (x, y) = c.tela((x - f * 0.8, y - 0.09 * f * f));
            let r = (4. + f * 0.58) as i32;
            t.caixa(
                x as i32 - r,
                y as i32 - r,
                2 * r,
                2 * r,
                r,
                0xc3fcff,
                (202. - f * 11.) as u32,
            )
        }
    }
}
fn cabeca(id: u32) -> Pe {
    let y = -(crate::portes::corpo_luta(id).1 as f32);
    let d = 6453. + (-2623. * 1598. + 2614. * y - 1784. * 959.) / 4096.;
    (
        384. + 927. * (626. + (2313. * 1598. - 3399. * 959.) / 4096.) / d,
        320. + 927. * (-1044. + (2169. * 1598. + 3160. * y + 1477. * 959.) / 4096.) / d,
    )
}
fn lasca(t: &mut Tela, c: Camera, (x, y): Pe, h: f32, r: f32, ang: f32, op: u32) {
    let (s, k) = ang.sin_cos();
    let p = |a: f32, b: f32| (x + k * a + s * b, y + s * a - k * b);
    let b = p(0., 0.);
    let l = p(-r, h * 0.84);
    let d = p(r, h * 0.88);
    let v = p(-r * 0.15, h * 0.73);
    let a = p(-r * 0.68, h);
    let u = p(r * 0.62, h * 0.98);
    quad(t, c, [l, a, u, d], 0xddfeff, op);
    for (lado, meio, cor) in [
        (l, v, 0x3d75b1),
        (v, d, 0x78e5ff),
        (l, p(-r * 0.55, h * 0.8), 0x84edff),
        (v, p(0.29 * r, h * 0.78), 0xc1faff),
    ] {
        tri(t, c, [lado, meio, b], cor, op);
    }
    tri(t, c, [l, d, v], 0xf2ffff, op);
    tri(
        t,
        c,
        [b, p(0.6 * r, h * 0.77), p(0.33 * r, h * 0.63)],
        0xffffff,
        op,
    );
    tri(t, c, [l, p(-r * 0.88, h * 0.79), b], 0xeaffff, op);
}
fn estalactite(t: &mut Tela, c: Camera, id: u32, q: f32) {
    // TRN2_REL 0x5fc..0x6cc. Objeto 14 de y=100 em passos de 40.
    // Ao atingir o limite y>=200, #37 e três pulsos de três quadros
    // da peça 33. O ponto do efeito acompanha a altura do parceiro.
    let (x, y) = cabeca(id);
    let u = q % PERIODO as f32 - 3.;
    if u <= 0. {
        lasca(t, c, (x, y + u * 40.), 96., 21., -0.03, 255);
        if u < 0. {
            return;
        }
    }
    if u < 15. && u as i32 % 6 < 3 {
        lasca(t, c, (x, y - 3.), 96., 21., -0.03, (165. - u * 9.) as u32)
    }
    if u < 7. {
        for n in 0..10 {
            let ang = n as f32 * 0.62832;
            let (s, k) = ang.sin_cos();
            let r = (7. - u) * if n % 2 == 0 { 9. } else { 5. };
            tri(
                t,
                c,
                [
                    (x - s * 8., y + k * 8.),
                    (x + s * 8., y - k * 8.),
                    (x + k * r, y + s * r),
                ],
                0xedffff,
                (218. - u * 28.) as u32,
            )
        }
        brilho(t, c, (x, y), (7. - u) * 4.)
    }
    if u < 23. {
        for n in 0..29 {
            let lado = if n % 2 == 0 { 1. } else { -1. };
            let dx = lado * (1.7 + (n * 19 % 29) as f32 / 5.);
            let dy = -(2. + (n * 23 % 21) as f32 / 3.);
            let f = (x + dx * u, y + dy * u + 0.45 * u * u);
            if f.1 > PONTA.1 + 9. {
                continue;
            }
            let r = (5 + n * 11 % 15) as f32;
            let ang = n as f32 + u * 0.37;
            lasca(t, c, f, r, r * 0.35, ang, (280. - 11. * u).min(256.) as u32);
            if n % 4 == 0 {
                brilho(t, c, f, 3.1)
            }
        }
    }
}

pub(super) fn desenhar(t: &mut Tela, b: Sessao, a: &Atores, m: &Mundo) -> bool {
    let Some(s) = crate::paisagem::ARQS
        .iter()
        .position(|&n| n == "santuario3")
        .and_then(|i| m.obter(i))
    else {
        return false;
    };
    let empurra = b.posto == 1;
    let q = b.q - INICIO;
    let ativo = q >= 0. && q < b.duracao();
    let fim = (q - b.duracao()).max(0.);
    let d = if q < 0. {
        0.
    } else {
        ((q.min(b.duracao() - 0.01) / 120.).floor() + 1. - fim).max(0.)
    };
    let (cam, origem, alvo, fd) = if empurra {
        (
            Camera::nova(s, (453., 148.), 2.72),
            (519., 176.),
            (BLOCO.0 - d, BLOCO.1 - d),
            (553., 158.),
        )
    } else {
        (
            Camera::nova(s, (542., 320.), 2.48),
            (587., 342.),
            PONTA,
            (609., 312.),
        )
    };
    cam.pintar(s, t);
    if empurra {
        bloco(t, cam, q.max(0.), ativo, d)
    }
    let pe = passo(origem, alvo, b.q / INICIO);
    let (anim, u, ang) = if q < 0. {
        (4, b.q, direcao(origem, alvo))
    } else if !ativo {
        (205, ciclo(b.id, 1, fim), direcao(alvo, fd))
    } else if empurra {
        (
            204,
            ciclo(b.id, 0, if b.id == 5 { q % 20. } else { q }),
            direcao(pe, (411. - d, 145. - d)),
        )
    } else {
        (37, (q % PERIODO as f32 - 3.).max(0.), direcao(pe, fd))
    };
    t.z.fill(0.);
    ator(t, a, cam, 0, fd, 0, b.q, direcao(fd, pe));
    if empurra && ativo {
        // A raiz de #27 avança durante o esforço. Compensar a projeção
        // da pose sobre a face próxima sem deslocar o pé lógico do treino.
        let r = (crate::portes::corpo_luta(b.id).1 as f32 / 400.).clamp(0.5, 1.25);
        let (x, y) = cam.tela((pe.0 + 28. * r, pe.1 + 13. * r));
        let (sx, sy) = cam.tela(pe);
        t.sombra(sx, sy, cam.zoom * 20. * r, 145.);
        a.canion(b.id, anim, u, ang, x, y, cam.zoom, t)
    } else {
        ator(t, a, cam, b.id, pe, anim, u, ang);
    }
    if !empurra && ativo {
        estalactite(t, cam, b.id, q)
    }
    true
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn gelo_cadencia_e_pontos() {
        assert_eq!(
            (0..120).filter(|&q| quebra(q)).collect::<Vec<_>>(),
            [3, 36, 69, 102]
        );
        assert_eq!((0..1200).filter(|&q| quebra(q)).count(), 37);
        assert!(cabeca(3).1 > cabeca(5).1);
        for id in [3, 5] {
            assert!((280.0..320.0).contains(&cabeca(id).1))
        }
    }
    #[test]
    fn gelo_postos_e_resultados() {
        let dir = std::path::Path::new("recursos");
        let mut t = Tela::nova();
        let a = Atores::carregar(dir);
        let m = Mundo::novo(dir);
        let mut som = Som::silencioso();
        let fotos = std::env::var_os("DW_GELO").map(std::path::PathBuf::from);
        let k = Teclas {
            novas: OK,
            pressionadas: OK,
            ..Default::default()
        };
        for id in [3, 5] {
            for (i, evento) in [(1, 81), (2, 84)] {
                let mut j = Jogo::novo(dir, Default::default());
                j.f.original = true;
                j.f.amigo = id;
                j.f.minutos = 480.;
                j.f.criacao.atributos = [800, 600, 80, 60, 70, 70];
                j.preparar(true);
                j.pc.ativo = true;
                j.pc.posicao = Some((99, if i == 1 { (558., 170.) } else { (627., 314.) }));
                j.explorando = Some(99);
                let antes = j.f.criacao.atributos;
                assert!(!crate::campanha::cena_gelo(&mut j, 99, evento, false));
                assert!(crate::campanha::cena_gelo(&mut j, 99, evento, true));
                for _ in 0..2 {
                    crate::original::comandos(&mut j, k, &mut som)
                }
                let b = j.pc.ginasio.unwrap();
                assert_eq!((b.area, b.posto, b.id), (99, i, id));
                let copia = j.f.criacao.atributos;
                let fala = j.fala.clone();
                assert_eq!(j.f.minutos, 540.);
                assert_eq!(b.ganhos, std::array::from_fn(|n| copia[n] - antes[n]));
                assert_eq!(
                    b.ganhos.map(|v| v > 0),
                    [i == 1, false, false, true, i == 2, false]
                );
                eprintln!("Gelo {id} estação {evento} {:?} {fala}", b.ganhos);
                if let Some(p) = &fotos {
                    for n in 0..80 {
                        assert!(super::super::desenhar(&mut t, &j, &a, &m));
                        t.salvar(&p.join(format!("gelo-{id}-{i}-{n:03}.png")));
                        atualizar(&mut j, Default::default(), 0.05, &mut som)
                    }
                }
                // O interior não usa a paleta noturna do treino verde.
                assert!(super::super::desenhar(&mut t, &j, &a, &m));
                let dia = t.px.clone();
                crate::luz::pintar(&mut t, 99, 0.);
                assert!(t.px == dia);
                let mut anterior = None;
                for q in [7., 20., 22., 27., 79., 139., INICIO + TREINO + 8.] {
                    j.pc.ginasio.as_mut().unwrap().q = q;
                    assert!(super::super::desenhar(&mut t, &j, &a, &m));
                    let perto = &t.z[..590 * W];
                    assert!(perto.iter().filter(|&&z| z > 0.).count() > 500);
                    let ass =
                        t.px.iter()
                            .take(590 * W)
                            .step_by(13)
                            .map(|v| *v as u64)
                            .sum::<u64>();
                    assert_ne!(anterior, Some(ass));
                    anterior = Some(ass);
                }
                atualizar(
                    &mut j,
                    if i == 1 { k } else { Default::default() },
                    2.,
                    &mut som,
                );
                assert!(j.pc.ginasio.is_none());
                assert_eq!(j.f.criacao.atributos, copia);
                assert_eq!(j.f.minutos, 540.);
                assert_eq!(j.fala, fala);
                for posto in 0..6 {
                    j.pc.posto = posto;
                    assert_eq!(iniciar(&mut j, false, &mut som), matches!(posto, 1 | 2))
                }
            }
        }
    }
}
