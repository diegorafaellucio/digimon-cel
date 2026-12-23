//! Poop Spd Toss (#50). A malha e os recortes vêm de EFEDAT.EFE +0xFA000.
//! O ponto passado a cada chamada já traz a altura da junta ou do registro.
use super::*;

const S: f32 = 0.145 * 3.;
const N: usize = 160; // 80 px com duas amostras em cada eixo

#[inline]
fn cor(u: usize, v: usize, clut: usize) -> u32 {
    let indice = (TIM[v * 84 + (u >> 1)] >> (4 * (u & 1))) & 15;
    COR[16 * clut + indice as usize]
}

// Cada vértice leva projeção, profundidade, iluminação, especular e coordenadas UV.
// O TMD traz os índices das normais separados dos índices de posição.
type V = [f32; 7];
fn face(a: V, b: V, c: V, z: &mut [f32], rgb: &mut [u32]) {
    let (u, v, w, h) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
    let area = u * h - v * w;
    if area.abs() < 0.01 {
        return;
    }
    let faixa = |e: usize| {
        let ini = (a[e].min(b[e]).min(c[e]).floor() as usize).max(2);
        let fim = (a[e].max(b[e]).max(c[e]).ceil() as usize).min(N - 2);
        ini..fim
    };
    let hor = faixa(0);
    for y in faixa(1) {
        let dy = y as f32 + 0.5 - a[1];
        for x in hor.clone() {
            let dx = x as f32 + 0.5 - a[0];
            let j = (dx * h - dy * w) / area;
            let k = (dy * u - dx * v) / area;
            let i = 1. - j - k;
            if i < -0.0001 || j < -0.0001 || k < -0.0001 {
                continue;
            }
            let at = |m: usize| i * a[m] + j * b[m] + k * c[m];
            let pos = y * N + x;
            if at(2) <= z[pos] {
                continue;
            }
            z[pos] = at(2);
            let luz = at(3);
            let sulco = at(6);
            let cor_base = cor(at(5).round() as usize, sulco.round() as usize, 2);
            // Faixas de ouro fosco, fundo dos sulcos em âmbar e pequenos reflexos.
            rgb[pos] = if at(4) > 0.94 && sulco < 2.5 {
                0xfff6bb
            } else if luz > 0.74 {
                lerp(cor_base, 0xffe78a, 145)
            } else if luz > 0.32 {
                lerp(cor_base, 0xffbd43, 75)
            } else if luz > 0. {
                lerp(cor_base, 0x9f4d16, 90)
            } else {
                lerp(cor_base, 0x602816, 158)
            };
        }
    }
}

/// Rumo sem correção, ciclo do golpe em 20 Hz. A origem é a base do TMD.
pub(super) fn corpo(t: &mut Tela, p: P, rumo: i32, q: i32) {
    if !(10..=39).contains(&q)
        || p.0 < -88.
        || p.0 > W as f32 + 88.
        || p.1 < -88.
        || p.1 > H as f32 + 88.
    {
        return;
    }
    let i = q.min(20) as usize;
    let larga = LARGURA[i] as f32 / 4096.;
    let alta = ALTURA[i] as f32 / 4096.;
    // A inclinação de -341 e a correção de rumo de 1024 só entram
    // depois do cálculo da velocidade em +684 e +690.
    let ang = |r: i32| ((r & 4095) as f32 * PI / 2048.).sin_cos();
    let voo = q >= 21;
    let (s, c) = ang(rumo + if voo { 1024 } else { 0 });
    let (sr, cr) = ang(if voo { -341 } else { 0 });
    let girar = |x: f32, y: f32, z: f32| {
        let (u, h) = (cr * x - sr * y, sr * x + cr * y);
        let (x, z) = (c * u + s * z, c * z - s * u);
        [x, 0.8 * h + 0.6 * z, 0.8 * z - 0.6 * h]
    };
    let mut v = PONTOS.map(|p| {
        let [x, y, z] = p.map(f32::from);
        girar(larga * x, alta * y, larga * z).map(|a| a * 2. * S)
    });
    let luz = NORMAIS.map(|n| {
        let [x, y, z] = n.map(f32::from);
        let [x, y, z] = girar(x / larga, y / alta, z / larga);
        let k = 1. / (x * x + y * y + z * z).sqrt();
        [
            k * (-0.49 * x - 0.69 * y + 0.53 * z),
            k * (-0.34 * x - 0.45 * y + 0.83 * z),
        ]
    });
    let canto =
        |i: usize| v.iter().map(|a| a[i]).fold(f32::INFINITY, f32::min).floor() as i32 / 2 - 3;
    let (esq, topo) = (canto(0), canto(1));
    for a in &mut v {
        a[0] -= 2. * esq as f32;
        a[1] -= 2. * topo as f32;
    }
    let mut z = [f32::NEG_INFINITY; N * N];
    let mut rgb = [0u32; N * N];
    for f in FACES {
        let [a, b, c, d] = f.map(|[idx, n, u, w]| {
            let [x, y, z] = v[idx as usize];
            let [l, e] = luz[n as usize];
            [x, y, z, l, e, u as f32, w as f32]
        });
        face(a, b, c, &mut z, &mut rgb);
        if f[3] != f[2] {
            face(d, c, b, &mut z, &mut rgb);
        }
    }
    let x0 = p.0.round() as i32 + esq;
    let y0 = p.1.round() as i32 + topo;
    for y in 1..(N / 2 - 1) {
        let py = y0 + y as i32;
        if !(0..H as i32).contains(&py) {
            continue;
        }
        for x in 1..(N / 2 - 1) {
            let px = x0 + x as i32;
            if !(0..W as i32).contains(&px) {
                continue;
            }
            let alvo = &mut t.px[py as usize * W + px as usize];
            let amostra = |k: usize| {
                if rgb[k] != 0 {
                    rgb[k]
                } else if rgb[k - 2] | rgb[k + 2] | rgb[k - 2 * N] | rgb[k + 2 * N] != 0 {
                    0x502418
                } else {
                    *alvo
                }
            };
            let i = 2 * y * N + 2 * x;
            let (a, b, c, d) = (
                amostra(i),
                amostra(i + 1),
                amostra(i + N),
                amostra(i + N + 1),
            );
            if a == *alvo && b == a && c == a && d == a {
                continue;
            }
            let media = |m: u32| (((a & m) + (b & m) + (c & m) + (d & m)) >> 2) & m;
            *alvo = media(0xff00ff) | media(0xff00);
        }
    }
}

// API 04 e 18. Cada sprite ocupa 32 texels por eixo. O primeiro é fumaça
// em CLUT 0, os outros quatro são a explosão em CLUT 1 com dois ciclos por pose.
fn mancha(t: &mut Tela, p: P, u: usize, escala: i32, luz: i32) {
    let ar = u == 0;
    let linha = usize::from(!ar);
    let k = S * escala as f32 / 32.;
    let centro = if ar { 15. } else { 16. };
    let px = p.0 - centro * k;
    let py = p.1 - centro * k;
    let inv = 1. / k;
    let valor =
        |x: usize, y: usize| (cor(u + x, y, linha) >> 16) as f32 / if ar { 65. } else { 131. };
    for y in py.max(0.) as usize..((py + 32. * k).ceil() as usize).min(H) {
        let ay = ((y as f32 + 0.5 - py) * inv - 0.5).clamp(0., 31.);
        let v = ay as usize;
        let v2 = (v + 1).min(31);
        let fy = ay - v as f32;
        for x in px.max(0.) as usize..((px + 32. * k).ceil() as usize).min(W) {
            let ax = ((x as f32 + 0.5 - px) * inv - 0.5).clamp(0., 31.);
            let a = ax as usize;
            let b = (a + 1).min(31);
            let fx = ax - a as f32;
            let cima = valor(a, v) * (1. - fx) + valor(b, v) * fx;
            let baixo = valor(a, v2) * (1. - fx) + valor(b, v2) * fx;
            let d = cima * (1. - fy) + baixo * fy;
            if d < 0.035 {
                continue;
            }
            let alvo = &mut t.px[y * W + x];
            // Sobre o chão claro da arena o blend original foi convertido
            // para tons quentes mais legíveis, preservando os vazios do TIM.
            let (tinta, op) = if ar {
                (lerp(0x3b2419, 0x87542a, (d * 256.) as u32), d * 0.51)
            } else {
                let tinta = if d > 0.78 {
                    lerp(0xce8321, 0xffdb50, ((d - 0.78) * 1163.) as u32)
                } else if d > 0.40 {
                    lerp(0x854510, 0xc78324, ((d - 0.40) * 672.) as u32)
                } else {
                    0x582a14
                };
                (tinta, (d * 2.8).min(0.92))
            };
            *alvo = lerp(*alvo, tinta, (op * luz as f32 * 2.) as u32);
        }
    }
}

/// Uma vez para cada Fumaca ainda viva, inclusive após um corte.
pub(super) fn fumaca(t: &mut Tela, p: P, idade: i32) {
    if (1..=12).contains(&idade) {
        let i = idade as usize;
        mancha(t, p, 0, ESC_FUMACA[i], LUZ_FUMACA[i]);
    }
}

/// O primeiro quadro do impacto substitui o corpo da bola ao encontrar o alvo.
pub(super) fn impacto(t: &mut Tela, p: P, idade: i32) {
    if (1..=8).contains(&idade) {
        let i = idade as usize;
        mancha(t, p, U_IMPACTO[i] as usize, ESC_IMPACTO[i], LUZ_IMPACTO[i]);
    }
}

include!("arremesso_efeito.in");
