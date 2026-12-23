//! Medalhas do álbum. O índice da estampa é a flag do disco menos 364.
//! A malha, as normais e a estampa são produzidas por pc/medalha.py.
use crate::tela::{pack, Tela, H, W};

const M: &[u8; 2324] = include_bytes!("../recursos/icones/medalha.dat");
const POS: usize = 4;
const NOR: usize = POS + 24 * 6;
const QUAD: usize = NOR + 48 * 6;
const TIM: usize = QUAD + 22 * 16;

#[derive(Clone, Copy)]
struct Vertice {
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    luz: f32,
}

fn vetor(off: usize) -> [f32; 3] {
    std::array::from_fn(|i| {
        let j = off + i * 2;
        i16::from_le_bytes([M[j], M[j + 1]]) as f32
    })
}

const ESTAMPAS: &[u8; 15 * 1536] = include_bytes!("../recursos/icones/estampas.dat");
fn ouro(estampa: &[u8], u: f32, v: f32, lado: bool) -> [f32; 3] {
    let u = u.clamp(0., if lado { 15. } else { 23. });
    let v = if lado {
        v.clamp(24., 31.)
    } else {
        v.clamp(0., 23.)
    };
    let (x, y) = (u as usize, v as usize);
    // Curva cúbica para preservar os traços de um texel da gravação.
    let peso = |t: f32| if lado { t } else { t * t * (3. - 2. * t) };
    let (dx, dy) = (peso(u - x as f32), peso(v - y as f32));
    let ler = |i: usize, j: usize| {
        let k = 2 * (j.min(31) * 24 + i.min(23));
        u16::from_le_bytes([estampa[k], estampa[k + 1]])
    };
    let p = [ler(x, y), ler(x + 1, y), ler(x, y + 1), ler(x + 1, y + 1)];
    std::array::from_fn(|canal| {
        let [a, b, c, d] = p.map(|t| ((t >> (5 * canal)) & 31) as f32);
        let h = a + (b - a) * dx;
        (h + (c + (d - c) * dx - h) * dy) * (255. / 31.)
    })
}

fn face(estampa: &[u8], tri: [Vertice; 3], lado: bool, n: usize, px: &mut [u32], giro: f32) {
    let [a, b, c] = tri;
    let (dx1, dy1) = (b.x - a.x, b.y - a.y);
    let (dx2, dy2) = (c.x - a.x, c.y - a.y);
    let det = dx1 * dy2 - dx2 * dy1;
    if det <= 0.0001 {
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
            let u = f(a.u, b.u, c.u);
            let v = f(a.v, b.v, c.v);
            let [r, g, b0] = ouro(estampa, u, v, lado);
            let l = f(a.luz, b.luz, c.luz);
            let raio = ((u - 11.5).powi(2) + (v - 11.5).powi(2)).sqrt();
            let aro = if lado {
                0.35
            } else {
                ((raio - 8.2) * 0.47).clamp(0., 1.)
            };
            // Reflexo móvel estreito concentrado no aro e na borda facetada.
            let faixa = ((x as f32 + 0.32 * y as f32) / n as f32 - 0.54 + giro * 0.56).abs();
            let brilho = (1. - (faixa * 9.).min(1.)).powi(2) * (21. + 88. * aro);
            let borda = if !lado && raio > 11.03 { 0.75 } else { 1. };
            let tom = l * borda;
            px[x + y * n] = 0xff000000
                | pack(
                    r * tom * 1.1 + brilho + 11.,
                    g * tom * 0.9 + brilho + 5.,
                    b0 * tom + 0.8 * brilho + 8.,
                );
        }
    }
}

/// Recebe o centro e o diâmetro em pixels da tela. O tempo está em segundos.
pub fn desenhar(t: &mut Tela, x: i32, y: i32, tam: i32, tempo: f32, indice: usize) {
    let Some(estampa) = ESTAMPAS.chunks_exact(1536).nth(indice) else {
        return;
    };
    if tam < 2 || !tempo.is_finite() {
        return;
    }
    let lado = tam.min(H as i32) as usize;
    let n = 2 * lado;
    let passo = n as f32 / 414.;
    let (s, c) = (tempo * 1.22).sin_cos();
    let (si, co) = (-0.128f32).sin_cos();
    let rot = |[u, v, w]: [f32; 3]| {
        let z = w * c - u * s;
        [u * c + w * s, v * co - z * si, z * co + v * si]
    };
    // A malha é convexa. Descartar o verso resolve a visibilidade sem
    // compartilhar a profundidade da cena sob o menu.
    let mut px = vec![0u32; n * n];
    for (i, face0) in M[QUAD..TIM].chunks_exact(16).enumerate() {
        let q: [Vertice; 4] = std::array::from_fn(|j| {
            let k = j * 4;
            let [u, v, _] = rot(vetor(POS + face0[k] as usize * 6));
            let [a, b, d] = rot(vetor(NOR + face0[k + 1] as usize * 6));
            let sol = (-a * 0.52 - b * 0.57 - d * 0.64) / 4096.;
            Vertice {
                x: u * passo + lado as f32,
                y: v * passo + lado as f32,
                u: face0[k + 2] as f32,
                v: face0[k + 3] as f32,
                luz: (0.86 + 0.34 * sol).clamp(0.61, 1.21),
            }
        });
        face(estampa, [q[0], q[1], q[2]], i >= 10, n, &mut px, s);
        face(estampa, [q[1], q[3], q[2]], i >= 10, n, &mut px, s);
    }
    // Redução 2× com cobertura das bordas.
    let l = x.saturating_sub(lado as i32 / 2);
    let a = y.saturating_sub(lado as i32 / 2);
    for j in 0..lado {
        let yy = a + j as i32;
        if !(0..H as i32).contains(&yy) {
            continue;
        }
        for i in 0..lado {
            let xx = l + i as i32;
            if !(0..W as i32).contains(&xx) {
                continue;
            }
            let o = 2 * (j * n + i);
            let p = &mut t.px[yy as usize * W + xx as usize];
            let mut rb = 0;
            let mut g = 0;
            for v in [px[o], px[o + 1], px[o + n], px[o + n + 1]] {
                let cor = if v == 0 { *p } else { v };
                rb += cor & 0xff00ff;
                g += cor & 0x00ff00;
            }
            *p = ((rb >> 2) & 0xff00ff) | ((g >> 2) & 0x00ff00);
        }
    }
}
