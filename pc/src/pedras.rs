//! Peças e obstáculos de curling. O conversor pc/pedras.py lê KARRING.TMD
//! e a folha de texturas da pista em FRZL17.MAP.
use crate::tela::{lerp, pack, Tela, H, W};

const M: &[u8; 19023] = include_bytes!("../recursos/dados/pedras.dat");
const CLUT: usize = 28;
const TIM: usize = CLUT + 7 * 32;

fn palavra(i: usize) -> u16 {
    u16::from_le_bytes([M[i], M[i + 1]])
}
fn vetor(i: usize) -> [f32; 3] {
    std::array::from_fn(|k| palavra(i + 2 * k) as i16 as f32)
}

#[derive(Clone, Copy)]
struct Vertice {
    x: f32,
    y: f32,
    z: f32,
    u: f32,
    v: f32,
    luz: f32,
    brilho: f32,
}

fn amostra(pal: u8, u: f32, v: f32) -> [f32; 3] {
    if pal == 7 {
        return [200.; 3];
    }
    let u = u.clamp(0., 239.);
    let v = v.clamp(0., 23.);
    let x = u as usize;
    let y = v as usize;
    let dx = u - x as f32;
    let dy = v - y as f32;
    let ler = |i: usize, j: usize| {
        let byte = M[TIM + 128 * j.min(23) + i / 2];
        let idx = (byte >> (4 * (i & 1))) & 15;
        palavra(CLUT + 32 * pal as usize + 2 * idx as usize)
    };
    let tex = [ler(x, y), ler(x + 1, y), ler(x, y + 1), ler(x + 1, y + 1)];
    std::array::from_fn(|canal| {
        let [a, b, c, d] = tex.map(|t| ((t >> (5 * canal)) & 31) as f32);
        let m = a + (b - a) * dx;
        (m + (c + (d - c) * dx - m) * dy) * (255. / 31.)
    })
}

fn face(q: [Vertice; 3], pal: u8, n: usize, px: &mut [u32], z: &mut [f32]) {
    let [a, b, c] = q;
    let (dx1, dy1) = (b.x - a.x, b.y - a.y);
    let (dx2, dy2) = (c.x - a.x, c.y - a.y);
    let det = dx1 * dy2 - dx2 * dy1;
    if det >= -0.0001 {
        return;
    }
    let xmin = a.x.min(b.x).min(c.x).max(0.) as usize;
    let xmax = (a.x.max(b.x).max(c.x).ceil() as usize).min(n);
    let ymin = a.y.min(b.y).min(c.y).max(0.) as usize;
    let ymax = (a.y.max(b.y).max(c.y).ceil() as usize).min(n);
    for y in ymin..ymax {
        for x in xmin..xmax {
            let (dx, dy) = (x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
            let w1 = (dx * dy2 - dy * dx2) / det;
            let w2 = (dy * dx1 - dx * dy1) / det;
            let w0 = 1. - w1 - w2;
            if w0.min(w1).min(w2) < -0.00001 {
                continue;
            }
            let f = |a, b, c| w0 * a + w1 * b + w2 * c;
            let k = x + y * n;
            let p = f(a.z, b.z, c.z);
            if p < z[k] {
                continue;
            }
            z[k] = p;
            let [r, g, azul] = amostra(pal, f(a.u, b.u, c.u), f(a.v, b.v, c.v));
            let l = f(a.luz, b.luz, c.luz);
            let flash = f(a.brilho, b.brilho, c.brilho);
            // Três faixas de luz, com reflexo azulado do gelo no granito.
            let luz = match l {
                l if l < 0.08 => 0.65 + 0.19 * l,
                l if l < 0.59 => 0.83 + 0.20 * l,
                _ => 1.04 + 0.12 * l,
            };
            let frio = (1. - l).max(0.);
            let tom = if (3..=6).contains(&pal) { 1.08 } else { 0.94 };
            px[k] = 0xff000000
                | pack(
                    r * luz * tom + flash,
                    g * luz * 1.015 + flash + 8. * frio,
                    azul * luz * 1.07 * tom + 17. * frio + flash,
                );
        }
    }
}

/// Centro de contato e raio do corpo em pixels, ângulo horário em radianos.
/// Tipos conforme a ordem do TMD: média, leve, pesada, quatro pinos.
pub fn desenhar(t: &mut Tela, tipo: usize, rival: bool, x: i32, y: i32, raio: i32, angulo: f32) {
    pedra(t, tipo, if rival { 1 } else { 2 }, x, y, raio, angulo)
}

/// Mesmos parâmetros de desenhar, com a alça cinza da peça neutra.
pub fn desenhar_obstaculo(t: &mut Tela, tipo: usize, x: i32, y: i32, raio: i32, angulo: f32) {
    pedra(t, tipo, 0, x, y, raio, angulo)
}

fn pedra(t: &mut Tela, tipo: usize, cor: usize, x: i32, y: i32, raio: i32, angulo: f32) {
    if tipo >= 4 || raio < 1 || !angulo.is_finite() {
        return;
    }
    let r = raio.min(H as i32 / 2);
    let margem = (r * 8 + 4) / 5 + 2;
    if x < -margem || y < -margem || x >= W as i32 + margem || y >= H as i32 + margem {
        return;
    }
    let n = 4 * margem as usize;
    let centro = (n / 2) as f32;
    let escala = 2. * r as f32 / 75.;
    let (s, c) = angulo.sin_cos();
    let (si, co) = (0.355f32).sin_cos();
    let rodar = |[a, b, d]: [f32; 3]| {
        let z = d * c + a * s;
        [a * c - d * s, b * si + z * co, z * si - b * co]
    };
    let obj = palavra(4 + 2 * (3 * tipo + cor)) as usize;
    let pos = obj + 3;
    let nor = pos + 6 * M[obj] as usize;
    let mut off = nor + 6 * M[obj + 1] as usize;
    let mut px = vec![0; n * n];
    let mut z = vec![f32::NEG_INFINITY; n * n];
    for _ in 0..M[obj + 2] {
        let pal = M[off] & 127;
        let qtd = if M[off] & 128 == 0 { 4 } else { 3 };
        off += 1;
        let q: [Vertice; 4] = std::array::from_fn(|j| {
            let k = off + 4 * (j % qtd);
            let [u, v, w] = rodar(vetor(pos + 6 * M[k] as usize));
            let [a, b, d] = rodar(vetor(nor + 6 * M[k + 1] as usize));
            let luz = (-a * 0.46 - b * 0.54 + d * 0.70) / 4096.;
            let meio = (-a * 0.25 - b * 0.29 + d * 0.925) / 4096.;
            Vertice {
                x: centro + u * escala,
                y: centro + v * escala,
                z: w,
                u: M[k + 2] as f32,
                v: M[k + 3] as f32,
                luz,
                brilho: 48. * meio.clamp(0., 1.).powi(24),
            }
        });
        face([q[0], q[1], q[2]], pal, n, &mut px, &mut z);
        if qtd == 4 {
            face([q[1], q[3], q[2]], pal, n, &mut px, &mut z);
        }
        off += 4 * qtd;
    }
    // Redução 2x, delineado exterior e recorte da alça por profundidade.
    // A camada da peça não grava sobre o Z do cenário.
    let r = r as f32;
    let contorno = (r / 22. + 1.).clamp(1., 4.) as usize;
    for dy in -margem..margem {
        let yy = y + dy;
        if !(0..H as i32).contains(&yy) {
            continue;
        }
        for dx in -margem..margem {
            let xx = x + dx;
            if !(0..W as i32).contains(&xx) {
                continue;
            }
            let p = &mut t.px[yy as usize * W + xx as usize];
            let ax = (dx as f32 + 0.5) / r - 0.12;
            let ay = ((dy as f32 + 0.5) / r - 0.06) * 1.06;
            let sombra = ((1.24 - ax * ax - ay * ay) * 245.).clamp(0., 116.) as u32;
            let fundo = lerp(*p, 0x14284e, sombra);
            let k = 2 * ((margem + dy) as usize * n + (margem + dx) as usize);
            let mut rb = 0;
            let mut g = 0;
            for o in [k, k + 1, k + n, k + n + 1] {
                let mut tinta = px[o];
                if (contorno..n - contorno).contains(&(o / n))
                    && (contorno..n - contorno).contains(&(o % n))
                {
                    let maior = z[o - n * contorno]
                        .max(z[o + n * contorno])
                        .max(z[o - contorno])
                        .max(z[o + contorno]);
                    if tinta == 0 && maior.is_finite() {
                        tinta = 0x16213e;
                    } else if tinta != 0 {
                        // Reprojeta a superfície até a altura da empunhadura.
                        // A sombra gira com a haste e respeita a espessura da peça.
                        let sx = ((o % n) as f32 + 0.5 - centro) / escala;
                        let sy = ((o / n) as f32 + 0.5 - centro) / escala;
                        let altura = z[o] * co - sy * si;
                        if altura < 114. && altura > 25. {
                            let h = 121. - altura;
                            let a = sx - 0.4 * h;
                            let b = sy * co + z[o] * si - 0.28 * h;
                            let dist = (a * c + b * s).abs().max((b * c - a * s - 7.).abs() - 20.);
                            let peso = ((18. - dist) * 14.).clamp(0., 97.) as u32;
                            tinta = lerp(tinta, 0x102047, peso);
                        }
                        if maior > z[o] + 22. {
                            tinta = lerp(tinta, 0x122241, 145)
                        }
                    }
                }
                if tinta == 0 {
                    tinta = fundo;
                }
                rb += tinta & 0xff00ff;
                g += tinta & 0x00ff00;
            }
            *p = ((rb >> 2) & 0xff00ff) | ((g >> 2) & 0xff00);
        }
    }
}
