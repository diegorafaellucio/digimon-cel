//! Tremar, EFE 296. Apenas desenho. O simulador fornece os mesmos blocos que atingem os atores.
use super::*;
const S: f32 = 0.145 * 3.;
const ANG: f32 = 2. * PI / 4096.;
#[inline]
fn eixo(p: P, x: f32, z: f32, y: f32) -> P {
    (p.0 + S * x, p.1 + S * (0.6 * z + 0.8 * y))
}

// As fitas se estendem até a borda da janela. Desenhar o HUD depois.
fn faixa(t: &mut Tela, vertices: [P; 4], cor: u32, a: f32) {
    if a < 1. {
        return;
    }
    let [p, q, r, s] = vertices;
    let baixo = p.1.max(q.1).max(r.1).max(s.1).ceil().min(H as f32) as i32;
    let alto = p.1.min(q.1).min(r.1).min(s.1).floor().max(0.) as i32;
    for y in alto..baixo {
        let v = y as f32 + 0.5;
        let (mut x0, mut x1) = (W as f32, 0f32);
        for (u, w) in [(s, p), (p, q), (q, r), (r, s)] {
            if (u.1 <= v) != (w.1 <= v) {
                let x = u.0 + (w.0 - u.0) * (v - u.1) / (w.1 - u.1);
                x0 = x0.min(x);
                x1 = x1.max(x);
            }
        }
        let x0 = x0.max(0.);
        let x1 = x1.min(W as f32);
        if x1 <= x0 {
            continue;
        }
        let l = x0 as usize;
        let r = x1.ceil() as usize - 1;
        let linha = &mut t.px[y as usize * W..][..W];
        let cobrir = |c: u32, k: f32| lerp(c, cor, (k * a).min(256.) as u32);
        linha[l] = cobrir(linha[l], x1.min(l as f32 + 1.) - x0);
        if r > l {
            linha[r] = cobrir(linha[r], x1 - r as f32);
            let peso = a.min(256.) as u32;
            for px in &mut linha[l + 1..r] {
                *px = lerp(*px, cor, peso);
            }
        }
    }
}

#[inline]
fn texel(u: usize, v: usize) -> u32 {
    let tom = (TIM[v * 56 + (u >> 1)] >> ((u & 1) * 4)) & 15;
    COR[tom as usize
        + if u < 64 {
            0
        } else if u < 80 {
            16
        } else {
            32
        }]
}

fn transformar(p: P, vertice: [i16; 3], sen: f32, cos: f32, altura: f32) -> (P, f32) {
    let [x, y, z] = vertice.map(f32::from);
    let (x, z, y) = (x * cos + z * sen, z * cos - x * sen, y * altura);
    (eixo(p, x, z, y), 0.8 * z - 0.6 * y)
}
#[inline]
fn mistura(a: P, b: P, f: f32) -> P {
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
}

// Os dois primeiros modelos têm os mesmos dez painéis de cada lado,
// vistos por dentro e por fora. Projetar cada faixa uma vez evita
// duplicar a transparência. Reamostrar as texturas em tiras de 2×4.
fn onda(t: &mut Tela, p: P, modelo: usize, escala: i32, rumo: i32, alpha: f32) {
    let k = escala as f32 / 4096.;
    let (s, c) = (rumo as f32 * ANG).sin_cos();
    let forma = match modelo {
        0 => FORMA0,
        1 => FORMA1,
        _ => FORMA2,
    };
    let v = forma.map(|p3| transformar(p, p3, s * k, c * k, if modelo == 2 { 1. } else { k }).0);
    for i in 0..10 {
        let j = (i + 1) % 10;
        let [a, b, c, d] = [v[i], v[j], v[j + 10], v[i + 10]];
        if [a, b, c, d].iter().all(|v| v.0 < 0.)
            || [a, b, c, d].iter().all(|v| v.0 >= W as f32)
            || [a, b, c, d].iter().all(|v| v.1 < 0.)
            || [a, b, c, d].iter().all(|v| v.1 >= H as f32)
        {
            continue;
        }
        if modelo == 2 {
            // U64 é a borda interna, U79 é a externa. No disco a luz é aditiva.
            for x in 0..16 {
                let c0 = texel(64 + x, 8);
                let w = (c0 >> 16) as f32 / 164.;
                let f = x as f32 / 16.;
                let g = (x + 1) as f32 / 16.;
                faixa(
                    t,
                    [
                        mistura(a, d, f),
                        mistura(b, c, f),
                        mistura(b, c, g),
                        mistura(a, d, g),
                    ],
                    lerp(0xffcf84, 0xfff5ca, (w * 252.) as u32),
                    alpha * w * w,
                );
            }
        } else {
            for h in 0..16 {
                let f = h as f32 / 16.;
                let g = (h + 1) as f32 / 16.;
                let (u, v, w, z) = (
                    mistura(b, a, f),
                    mistura(b, a, g),
                    mistura(c, d, f),
                    mistura(c, d, g),
                );
                for l in 0..8 {
                    let tom = texel(modelo * 32 + 2 * h + 1, 29 - l * 4);
                    if tom == 0 {
                        continue;
                    }
                    let lum = (tom >> 16) as f32 / 123.;
                    let a0 = alpha * lum * lum;
                    let f = l as f32 / 8.;
                    let g = (l + 1) as f32 / 8.;
                    faixa(
                        t,
                        [
                            mistura(u, w, f),
                            mistura(v, z, f),
                            mistura(v, z, g),
                            mistura(u, w, g),
                        ],
                        lerp(0xb46a3f, 0xffedc0, (lum * 225.) as u32),
                        a0,
                    );
                }
            }
        }
    }
}

// A API 13 dispara quatro tufos por grupo. Usar o ciclo de cada grupo
// diretamente como índice das tabelas de 0x800AE4D0. A fumaça comum
// recebe uma silhueta de cel shading em vez de reproduzir o sprite global.
fn fumaça(t: &mut Tela, p: P, dx: f32, dz: f32, i: usize) {
    let p = eixo(p, dx, dz, FUMACA_Y[i] as f32);
    let raio = 16. * S * FUMACA_ESCALA[i] as f32 / 4096.;
    let tom = FUMACA_TOM[i] as f32;
    let estagio = FUMACA_U[i] as f32 / 32.;
    let a = tom * (1. - (i as f32 / 15.).powi(2));
    brilho(t, p, raio * 1.4, raio, 0xffe19c, a * 1.45, false);
    for (x, y, r) in [(-0.46, 0.21, 0.40), (0.45, 0.13, 0.46), (0., -0.24, 0.54)] {
        let centro = (p.0 + x * raio * (1. + 0.13 * estagio), p.1 + y * raio);
        brilho(
            t,
            centro,
            r * raio,
            r * raio * 0.74,
            0xfadcbb,
            a * 0.69,
            true,
        );
        brilho(
            t,
            (centro.0 - r * raio * 0.15, centro.1 - r * raio * 0.26),
            r * raio * 0.8,
            r * raio * 0.47,
            0xffefd2,
            a * 0.60,
            true,
        );
    }
}

pub(super) fn anel(t: &mut Tela, p: P, idade: i32, rumo: i32) {
    if !(1..=20).contains(&idade) {
        return;
    }
    if (3..=20).contains(&idade) {
        onda(t, p, 2, 512 * (idade - 1), rumo, 180.);
    }
    if idade <= 9 {
        onda(t, p, 0, 900 * idade + 3100, rumo, 119.);
    }
    if (3..=11).contains(&idade) {
        onda(t, p, 1, 1100 * idade + 1300, rumo, 164.);
    }
    for (ini, k) in [(3, 1.), (6, -1.)] {
        let i = idade - ini;
        if (0..14).contains(&i) {
            for (x, z) in [(0., 150.), (106., 106.), (106., -106.), (-150., 0.)] {
                fumaça(t, p, x * k, z * k, i as usize);
            }
        }
    }
}
pub(super) fn poeira(t: &mut Tela, p: P, idade: i32) {
    if (1..=5).contains(&idade) {
        onda(t, p, 1, REBOTE[idade as usize - 1], 0, 183.);
    }
}

type PontoFaceta = (P, u8, u8);
#[inline]
fn area(a: P, b: P, c: P) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)
}

// Mapeamento afim, como nas primitivas FT3/FT4 do original. A luz
// quantizada conserva a leitura de cada faceta mesmo a 0,435 px/unidade.
fn faceta(t: &mut Tela, pts: [PontoFaceta; 3], luz: u32) {
    let [(a, u0, v0), (b, u1, v1), (c, u2, v2)] = pts;
    let det = area(a, b, c);
    if det >= -0.02 {
        return;
    }
    let x0 = a.0.min(b.0).min(c.0).floor().max(0.) as usize;
    let x1 = a.0.max(b.0).max(c.0).ceil().min(W as f32).max(0.) as usize;
    let y0 = a.1.min(b.1).min(c.1).floor().max(0.) as usize;
    let y1 = a.1.max(b.1).max(c.1).ceil().min(H as f32).max(0.) as usize;
    let inv = 1. / det;
    for y in y0..y1 {
        for x in x0..x1 {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let f = area(a, p, c) * inv;
            let g = area(a, b, p) * inv;
            if f < -0.0001 || g < -0.0001 || f + g > 1.0001 {
                continue;
            }
            let uv = |a: u8, b: u8, c: u8| {
                ((1. - f - g) * a as f32 + f * b as f32 + g * c as f32 + 0.5) as usize
            };
            let pedra = texel(uv(u0, u1, u2), uv(v0, v1, v2));
            t.px[y * W + x] = if luz >= 128 {
                lerp(pedra, 0xffe5b9, luz - 128)
            } else {
                lerp(pedra, 0x211a2e, 128 - luz)
            };
        }
    }
}

pub(super) fn pedra(t: &mut Tela, p: P, escala: i32, rumo: i32) {
    if escala <= 0 || p.0 < -58. || p.0 > W as f32 + 58. || p.1 < -42. || p.1 > H as f32 + 110. {
        return;
    }
    let k = escala as f32 / 4096.;
    let (s, c) = (rumo as f32 * ANG).sin_cos();
    let v = FORMA3.map(|p3| transformar(p, p3, s * k, c * k, k));
    let centro = eixo(p, 0., 0., -95. * k);
    let mut ord = [(0usize, 0f32); 43];
    let mut n = 0;
    for (i, face) in ROCHA.iter().enumerate() {
        let pts = face.map(|[ix, _, _]| v[ix as usize]);
        let [a, b, c, d] = pts.map(|v| v.0);
        if area(a, b, c) >= 0. {
            continue;
        }
        ord[n] = (i, pts.iter().map(|p| p.1).sum::<f32>());
        n += 1;
        let ampliar = |pt| mistura(centro, pt, 1.06);
        faixa(
            t,
            [ampliar(a), ampliar(b), ampliar(d), ampliar(c)],
            0x281f30,
            251.,
        );
    }
    ord[..n].sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
    let cos = c;
    for &(i, _) in &ord[..n] {
        let [a, b, c, d] = ROCHA[i].map(|[ix, u, w]| (v[ix as usize].0, u, w));
        let [aa, bb, cc, _] = ROCHA[i].map(|[ix, _, _]| {
            let [x, y, z] = FORMA3[ix as usize].map(f32::from);
            [cos * x + s * z, y, cos * z - s * x]
        });
        let [u, v0, w] = std::array::from_fn(|i| bb[i] - aa[i]);
        let [x, y, z] = std::array::from_fn(|i| cc[i] - aa[i]);
        let [nx, ny, nz] = [v0 * z - w * y, w * x - u * z, u * y - v0 * x];
        let normal = (nx * nx + ny * ny + nz * nz).sqrt().max(1.);
        let lum = (0.44 * nx + 0.82 * ny - 0.34 * nz) / normal;
        let luz = if lum > 0.76 {
            245
        } else if lum > 0.35 {
            196
        } else if lum > 0.02 {
            147
        } else if lum > -0.50 {
            100
        } else {
            42
        };
        faceta(t, [a, b, c], luz);
        if c != d {
            faceta(t, [c, b, d], luz);
        }
    }
}

include!("tremar_efeito.in");
