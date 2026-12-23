// Tampo articulado de GCAN11. A abertura usa os objetos 9..20, o
// fechamento 21..32 e o tampo em repouso 33..35. As amostras do MAP
// ficam em 0,4,8,12,16 ciclos. O PC interpola a rotação entre elas.
fn graus_tampo(q: f32) -> f32 {
    // Inclinações ajustadas aos extremos das figuras 9..20. No original
    // os X mínimos da borda livre são 112,81,58,33,8 e o eixo fica em 23.
    const A: [f32; 5] = [0., 49.34, 66.84, 83.55, 99.70];
    let u = (q * 0.25).clamp(0., 4.);
    let i = u as usize;
    A[i] + (A[(i + 1).min(4)] - A[i]) * u.fract()
}

fn fase_tampo(turno: &Turno, id: u32) -> f32 {
    let Some(MovimentoLoja {
        acao: AcaoLoja::Troca,
        q,
        ..
    }) = turno.movimento
    else {
        return 0.;
    };
    let (a, b) = fila_loja(turno);
    let [abrir, _, fechar] = etapas_loja(id, a, b);
    // Os dois comandos 1564 reiniciam as animações de 12 objetos
    // após as barreiras de marcha. No fechamento há mais 60 ciclos.
    (q - abrir).min(16. + fechar - q).clamp(0., 16.)
}

type CantoLoja = (f32, f32, f32);
// Rasterizar paralelogramos no mesmo espaço de tela/altura dos terrenos.
// O Z absoluto de cada amostra deixa o jogador passar na frente da tábua.
fn lamina_loja(t: &mut Tela, a: CantoLoja, b: CantoLoja, c: CantoLoja, cor: u32) {
    let u = (b.0 - a.0, b.1 - a.1, b.2 - a.2);
    let v = (c.0 - a.0, c.1 - a.1, c.2 - a.2);
    let det = u.0 * v.1 - u.1 * v.0;
    if !det.is_finite() || det.abs() < 0.001 {
        return;
    }
    let inv = det.recip();
    let x0 = (a.0 + u.0.min(0.) + v.0.min(0.)).floor().max(0.) as usize;
    let x1 = (a.0 + u.0.max(0.) + v.0.max(0.)).ceil().min(W as f32) as usize;
    let y0 = (a.1 + u.1.min(0.) + v.1.min(0.)).floor().max(0.) as usize;
    let y1 = (a.1 + u.1.max(0.) + v.1.max(0.)).ceil().min(H as f32) as usize;
    for y in y0..y1 {
        let dy = y as f32 + 0.5 - a.1;
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - a.0;
            let f = (dx * v.1 - dy * v.0) * inv;
            let g = (dy * u.0 - dx * u.1) * inv;
            if !(0.0..=1.).contains(&f) || !(0.0..=1.).contains(&g) {
                continue;
            }
            let z = a.2 + f * u.2 + g * v.2;
            let k = y * W + x;
            if z + 0.08 >= t.z[k] {
                t.z[k] = z;
                t.px[k] = cor;
            }
        }
    }
}

fn pino_loja(t: &mut Tela, (x, y, z): CantoLoja, r: f32) {
    let x0 = (x - r - 1.).floor().max(0.) as usize;
    let y0 = (y - r - 1.).floor().max(0.) as usize;
    let x1 = (x + r + 1.).ceil().min(W as f32) as usize;
    let y1 = (y + r + 1.).ceil().min(H as f32) as usize;
    for j in y0..y1 {
        for i in x0..x1 {
            let d = (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y);
            let k = j * W + i;
            if d > r + 0.5 || z < t.z[k] {
                continue;
            }
            let c = if d < r * 0.4 {
                0x674437
            } else if d > r * 0.8 {
                0x292839
            } else if (j as f32) < y {
                0xffebad
            } else {
                0xb47b38
            };
            let op = ((r + 0.5 - d) * 256.).clamp(0., 256.) as u32;
            t.px[k] = crate::tela::lerp(t.px[k], c, op);
            if op > 128 {
                t.z[k] = z;
            }
        }
    }
}
fn desenhar_tampo(t: &mut Tela, cam: &Camera, q: f32) {
    if !cam.zoom.is_finite() || cam.zoom <= 0. {
        return;
    }
    let (s, c) = graus_tampo(q).to_radians().sin_cos();
    // Adaptar à marcenaria de canion11.mesh. O pino esquerdo se apoia na
    // caixa e a quina livre, quando fechada, encontra o balcão em 113,147.
    let projetar = |x: f32, y: f32, z: f32| {
        let (u, v) = cam.tela((x, y - 0.8 * z));
        (u, v, z)
    };
    let apoio =
        |x: f32, v: f32, z: f32| projetar(45. + x + v * 16., 161. - 0.218 * x + v * 13.6, z);
    let pt = |u: f32, v: f32, z: f32| {
        let d = 0.94 * (u * c - z * s);
        apoio(d, v, 23. + u * s + z * c)
    };
    // Sombra projetada no piso, sem escurecer itens sobre as caixas.
    let frac = c.max(0.);
    let (x, y) = cam.tela((56. + 34. * frac, 169. - 6. * frac));
    t.sombra(x, y, cam.zoom * (10. + 36. * frac), 84.);
    let placa = |t: &mut Tela, u0: f32, u1: f32, v0: f32, v1: f32, z: f32, cor: u32| {
        lamina_loja(t, pt(u0, v0, z), pt(u1, v0, z), pt(u0, v1, z), cor)
    };
    let frente = |t: &mut Tela, x: f32, d: f32, v: f32, base: f32, altura: f32, cor: u32| {
        lamina_loja(
            t,
            pt(x, v, base),
            pt(x + d, v, base),
            pt(x, v, base + altura),
            cor,
        )
    };
    // Colunas fixas, barras de canto e terminações de bronze.
    for v in [0., 1.] {
        lamina_loja(
            t,
            apoio(-2., v, 0.),
            apoio(3., v, 0.),
            apoio(-2., v, 24.),
            0x253747,
        );
        lamina_loja(
            t,
            apoio(0., v, 0.),
            apoio(2., v, 0.),
            apoio(0., v, 24.),
            0x60818a,
        );
        for z in [1., 19.] {
            lamina_loja(
                t,
                apoio(-3., v, z),
                apoio(4., v, z),
                apoio(-3., v, z + 1.8),
                0xdf9848,
            );
        }
    }
    let luz = ((c - 0.42 * s) * 229. + 27.).clamp(0., 256.) as u32;
    let cor = |sombra, luz_direta| crate::tela::lerp(sombra, luz_direta, luz);
    const L: f32 = 73.;
    placa(t, 0., L, 0., 1., -4., 0x283445);
    frente(t, 0., L, 0., -4., 6.5, 0x2b3443);
    for u in [0., L] {
        lamina_loja(t, pt(u, 0., -4.), pt(u, 1., -4.), pt(u, 0., 2.5), 0x4c5666);
    }
    placa(t, 0., L, 0., 1., 2.5, cor(0x333849, 0xc48550));
    // Seis tábuas claras, encaixes e dois filetes finos de latão.
    for i in 0..6 {
        let u = i as f32 * 11.6 + 2.;
        let madeira = if i % 2 == 0 {
            cor(0x495068, 0xffe5b4)
        } else {
            cor(0x41475d, 0xeccb92)
        };
        placa(t, u, u + 11.15, 0.06, 0.945, 2.55, madeira);
        placa(t, u, u + 0.8, 0.08, 0.925, 2.6, cor(0x62667d, 0xffefd1));
        let v = 0.23 + 0.122 * ((i * 5) % 4) as f32;
        placa(
            t,
            u + 1.8,
            u + 9.5,
            v,
            v + 0.026,
            2.59,
            cor(0x36394b, 0xc89256),
        );
    }
    for v in [0., 0.942] {
        placa(t, 0., L, v, v + 0.058, 2.63, cor(0x775738, 0xe59c49));
    }
    frente(t, 0., L, 1., -4., 6.5, 0x1c293a);
    frente(t, 0.2, L - 0.4, 1., -3., 3.3, 0x385569);
    frente(t, 0., L, 1., 1., 1.5, cor(0xb87339, 0xffca6e));
    for u in [3., 66.] {
        placa(t, u, u + 3.75, 0., 1., 2.7, cor(0x263443, 0x4d6772));
        placa(t, u, u + 0.85, 0., 1., 2.74, cor(0x5a6571, 0xc4d6cf));
        frente(t, u, 3.75, 1., -3.5, 6., 0x23384c);
        for v in [0.13, 0.87] {
            pino_loja(t, pt(u + 1.9, v, 3.1), cam.zoom * 1.22);
        }
    }
    // Eixo e mancais aparentes em todas as fases.
    lamina_loja(
        t,
        apoio(-2., -0.14, 21.3),
        apoio(-2., 1.15, 21.3),
        apoio(-2., -0.14, 25.),
        0x53677a,
    );
    for v in [-0.10, 1.09] {
        pino_loja(t, apoio(-2., v, 24.), 3.18 * cam.zoom);
    }
}
pub fn portinhola(t: &mut Tela, cam: &Camera) {
    desenhar_tampo(t, cam, 0.);
}

#[cfg(test)]
mod teste_portinhola {
    use super::*;
    #[test]
    fn monochromon_abre_e_fecha_em_gcan11() {
        let mut t = Turno::default();
        let (p, f) = fila_loja(&t);
        let [a, _, c] = etapas_loja(3, p, f);
        assert_eq!(fase_tampo(&t, 3), 0.);
        for &(q, k) in &[
            (a - 1., 0.),
            (a, 0.),
            (a + 4., 4.),
            (a + 16., 16.),
            (c, 16.),
            (c + 4., 12.),
            (c + 16., 0.),
            (c + 60., 0.),
        ] {
            t.movimento = Some(MovimentoLoja {
                acao: AcaoLoja::Troca,
                q,
                fim: c + 60.,
            });
            assert_eq!(fase_tampo(&t, 3), k);
        }
        let cam = Camera {
            x: 0.,
            y: 0.,
            zoom: 3.,
        };
        let mut tela = Tela::nova();
        portinhola(&mut tela, &cam);
        let meio = 3 * 143 * W + 3 * 90;
        assert!(tela.z[meio] > 19.);
        tela.z.fill(0.);
        desenhar_tampo(&mut tela, &cam, 16.);
        assert_eq!(tela.z[meio], 0.);
        assert!(tela.z.iter().copied().fold(0.0, f32::max) > 90.);
        tela.z.fill(125.);
        tela.px.fill(0x643753);
        desenhar_tampo(&mut tela, &cam, 8.);
        assert!(tela.px.iter().all(|&c| c == 0x643753));
    }
}
