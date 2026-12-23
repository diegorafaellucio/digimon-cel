//! Prominence Beam. EFE 257, origem vinculada ao clipe e cauda retrátil.
//! Desenho puro. Nenhum deslocamento, sorteio ou dano de combate.
use super::*;
const S: f32 = 0.145 * 3.;
const ANG: f32 = 2. * PI / 4096.;
#[inline]
fn eixo(p: P, x: f32, z: f32, y: f32) -> P {
    (p.0 + S * x, p.1 + S * (0.6 * z + 0.8 * y))
}

// Quadrilátero já projetado. Cobertura fracionária em X e corte no
// mesmo retângulo dos brilhos, para não sujar moldura ou rodapé.
fn faixa(t: &mut Tela, vertices: [P; 4], cor: u32, a: f32) {
    if a < 1. {
        return;
    }
    let [p, q, r, s] = vertices;
    let baixo = p.1.max(q.1).max(r.1).max(s.1).ceil().min(647.) as i32;
    let alto = p.1.min(q.1).min(r.1).min(s.1).floor().max(0.) as i32;
    for y in alto..baixo {
        let v = y as f32 + 0.5;
        let (mut x0, mut x1) = (1251f32, 30f32);
        for (u, w) in [(s, p), (p, q), (q, r), (r, s)] {
            if (u.1 <= v) != (w.1 <= v) {
                let x = u.0 + (w.0 - u.0) * (v - u.1) / (w.1 - u.1);
                x0 = x0.min(x);
                x1 = x1.max(x);
            }
        }
        for x in x0.floor().max(30.) as i32..x1.ceil().min(1251.) as i32 {
            let f = x as f32;
            let peso = (x1.min(f + 1.) - x0.max(f)).clamp(0., 1.);
            let px = &mut t.px[y as usize * W + x as usize];
            *px = lerp(*px, cor, (a * peso).min(256.) as u32);
        }
    }
}

// Cada amostra consiste nos dois lados da faixa e em sua intensidade.
fn fita(t: &mut Tela, n: i32, cor: u32, mut secao: impl FnMut(f32) -> (P, P, f32)) {
    let mut ant = secao(0.);
    for i in 1..=n {
        let prox = secao(i as f32 / n as f32);
        faixa(
            t,
            [ant.0, ant.1, prox.1, prox.0],
            cor,
            (ant.2 + prox.2) * 0.5,
        );
        ant = prox;
    }
}

// Rotação XYZ conforme RotMatrix. O eixo Y cresce para baixo.
fn projetar([rx, ry, rz]: [i32; 3]) -> impl Fn(f32, f32, f32) -> (f32, f32, f32) {
    let trig = |a: i32| ((a & 4095) as f32 * ANG).sin_cos();
    let (sx, cx) = trig(rx);
    let (sy, cy) = trig(ry);
    let (sz, cz) = trig(rz);
    move |x, y, z| {
        let (x, y) = (cz * x - sz * y, sz * x + cz * y);
        let (x, z) = (cy * x + sy * z, cy * z - sy * x);
        let (y, z) = (cx * y - sx * z, sx * y + cx * z);
        (x * S, (0.8 * y + 0.6 * z) * S, (0.8 * z - 0.6 * y) * S)
    }
}

fn amostra(s: &mut u32) -> i32 {
    *s = s.wrapping_mul(1103515245).wrapping_add(12345);
    ((*s >> 16) & 32767) as i32
}
// API 10 (+1A028 em BTL_REL), um ponto por passo. A idade é
// descontada ANTES de desenhar. Raio em Q4: 150*16 - (150/8)*16*idade.
fn raio(idade: i32) -> i32 {
    if (1..=8).contains(&idade) {
        (2400 - idade * 288) * 16 / 2400
    } else {
        0
    }
}

/// Chamar uma vez para cada origem da raiz ainda visível. Ponto é a
/// junta na emissão, com Y projetado. A idade começa em 1 no próprio
/// passo e todas as fagulhas terminam juntas quando a raiz é removida.
pub(super) fn fagulha(t: &mut Tela, p: P, origem: i32, idade: i32) {
    if !(1..=27).contains(&origem) || !(1..=8).contains(&idade) || origem + idade > 28 {
        return;
    }
    let mut s = 0x5b2b_59ee; // Reprodução visual da semente do controle 05base+.
    for _ in 1..origem {
        for _ in 0..3 {
            amostra(&mut s);
        }
    }
    let mut ang = || ((amostra(&mut s) & 127) - 64) * 64;
    let r = raio(idade);
    let (x, y, _) = projetar([ang(), ang(), ang()])(0., 0., r as f32 * 150. / 16.);
    let c = (p.0 + x, p.1 + y);
    brilho(t, c, 13., 13., 0xf93612, 159., false);
    brilho(t, c, 6.0, 6.0, 0xff6e46, 242., false);
    brilho(t, c, 2.4, 2.4, 0xfff1d6, 250., true);
}

// TMD 1. Cada setor do aro é um quadrilátero que vai de r70 no plano
// da emissão até r100, 56 unidades atrás. Recorte U64..111 V8..31.
// A margem com línguas de fogo se repete em cada uma das oito faces.
const ARO: [i32; 8] = [2304, 2580, 2856, 3133, 3409, 3594, 3778, 3962];
pub(super) fn aro(t: &mut Tela, p: P, rumo: i32, idade: i32) {
    if !(1..=8).contains(&idade) {
        return;
    }
    let s = ARO[idade as usize - 1] as f32 / 4096.;
    let rot = projetar([0, rumo, 0]);
    let cantos: [(f32, f32); 9] = std::array::from_fn(|i| ((i % 8) as f32 * PI * 0.25).sin_cos());
    for j in 0..8 {
        let a = cantos[j];
        let b = cantos[j + 1];
        let curva = |u: f32, h: f32| {
            let (x, y) = entre(a, b, u);
            let r = (70. + 30. * h) * s;
            let (x, y, z) = rot(x * r, y * r, 56. * h * s);
            ((p.0 + x, p.1 + y), z)
        };
        for (inicio, fim, tinta, alfa) in [
            (-0.16, 0.91, 0xdc370a, 47.),
            (0., 0.79, 0xff490d, 143.),
            (0., 0.36, 0xff8c15, 217.),
            (0., 0.13, 0xffeb88, 216.),
        ] {
            fita(t, 12, tinta, |u| {
                let (p, z) = curva(u, inicio);
                // Pontas irregulares dos oito setores da coroa.
                let borda = [
                    1., 0.70, 0.51, 0.40, 0.77, 0.47, 0.62, 0.32, 0.54, 0.85, 0.61, 0.48, 0.76,
                ];
                let h = fim * borda[(u * 12.).round() as usize];
                let (q, _) = curva(u, h);
                (p, q, alfa * (0.72 + z / 145.).clamp(0.4, 1.))
            })
        }
    }
}

// +1F8. A escala da cauda é recalculada a partir do comprimento, inclusive
// nos passos em que a cabeça para e a cauda ainda encolhe.
fn escala(comprimento: i32) -> i32 {
    comprimento.clamp(0, 1000) * 2060 / 1000 * 80 / 100
}
pub(super) fn desenhar(t: &mut Tela, p: P, rumo: i32, idade: i32, comprimento: i32) {
    if !(1..=41).contains(&idade) || comprimento <= 0 {
        return;
    }
    let s = escala(comprimento) as f32 / 4096.;
    let rot = projetar([0, rumo, 0]);
    let (x, y, _) = rot(0., 0., 2551. * s);
    let n = (x * x + y * y).sqrt().max(0.001);
    let normal = (-y / n, x / n);
    // TMD 0, duas lâminas cruzadas. O recorte U64..159 está claro e
    // cheio na boca do raio e afila até escurecer no último quarto.
    let largura = 28. * S * 2026. / 4096.;
    for (r, alfa, cor) in [
        (3.45, 27., 0xff2a04),
        (2.2, 77., 0xff3411),
        (1.21, 227., 0xd12724),
        (0.92, 247., 0xff755d),
        (0.66, 253., 0xffc9af),
        (0.39, 255., 0xfff9e7),
    ] {
        fita(t, 28, cor, |u| {
            let f = 1. - ((u - 0.68) / 0.32).max(0.).powi(2);
            let r = largura * r * f;
            let sec = |d: f32| (p.0 + x * u + normal.0 * d, p.1 + y * u + normal.1 * d);
            (sec(-r), sec(r), alfa * f)
        });
    }
    // API 04. A esfera de 335 unidades alterna a cruz U32 e a estrela U0.
    let r = 335. * S * 0.5;
    brilho(t, p, r, r, 0xe82400, 161., false);
    brilho(t, p, r * 0.72, r * 0.72, 0xff5606, 226., false);
    brilho(t, p, r * 0.48, r * 0.48, 0xffad13, 238., false);
    let n = if idade % 2 == 0 { 8 } else { 6 };
    let inversao = if idade % 2 == 0 { 0.35 } else { 0. };
    for i in 0..n {
        let (y, x) = (2. * PI * i as f32 / n as f32 + inversao).sin_cos();
        let k = if i % 2 == 0 { 0.47 } else { 0.34 };
        let fim = (p.0 + x * r * k, p.1 + y * r * k);
        risco(t, p, fim, 7.4, 0xffbf37, 159.);
        risco(t, p, fim, 4.2, 0xffffdc, 238.);
    }
    brilho(t, p, r * 0.25, r * 0.25, 0xfff6c6, 250., false);
    brilho(t, p, r * 0.11, r * 0.11, 0xfffff3, 241., true);
}

// +13D8. Quatro vetores independentes por emissão e quatro emissões,
// medidos em 05base+ q33..36 e repetidos em 05grpmira+ q36..39.
const V: [[[i32; 3]; 4]; 4] = [
    [
        [-21, 67, 22],
        [52, 26, -44],
        [-33, -24, -65],
        [-12, -71, -21],
    ],
    [
        [-39, -49, -38],
        [-14, -62, -41],
        [0, -70, 26],
        [-34, -57, 27],
    ],
    [
        [-26, -69, -9],
        [-75, 25, -8],
        [-11, -29, -68],
        [-65, 39, -2],
    ],
    [[2, -66, 30], [78, -4, 2], [-21, 11, -76], [-57, -51, 0]],
];
fn deslocamento(grupo: usize, k: usize, idade: i32) -> [i32; 3] {
    let mut v = V[grupo][k];
    let mut p = [0; 3];
    for _ in 0..idade {
        for j in 0..3 {
            p[j] += v[j];
            v[j] = v[j] * (if k == 3 { 80 } else { 90 }) / 100;
        }
    }
    p
}
pub(super) fn impacto(t: &mut Tela, p: P, idade: i32) {
    if !(1..=13).contains(&idade) {
        return;
    }
    for grupo in 0..4 {
        let q = idade - grupo as i32;
        if !(1..=10).contains(&q) {
            continue;
        }
        let i = q as usize - 1;
        // TIM CLUT 2 U112,136,160,184. O núcleo perde o brilho primeiro.
        let fase = [0, 0, 1, 1, 2, 2, 2, 3, 3, 3][i];
        let d = [400, 400, 400, 500, 500, 500, 525, 550, 575, 600][i] as f32 * S / 24.;
        let a = [128, 128, 128, 128, 128, 128, 108, 89, 70, 51][i] as f32 / 128.;
        let ganho = a * [1., 0.84, 0.69, 0.43][fase];
        for k in 0..4 {
            let [x, y, z] = deslocamento(grupo, k, q);
            let c = eixo(p, x as f32, z as f32, y as f32);
            // Quatro lóbulos arredondados, marcados por um recorte de luz.
            let dist = d * (2.4 + fase as f32 * 0.95);
            let r = d * (3.45 - fase as f32 * 0.17);
            for (dx, dy) in [(-0.96, -0.69), (0.60, -0.82), (0.95, 0.36), (-0.41, 0.83)] {
                let l = (c.0 + dx * dist, c.1 + dy * dist);
                brilho(t, l, r * 1.36, r * 1.31, 0xb32710, ganho * 34., false);
                brilho(t, l, r, r, 0xee5213, ganho * 17., true);
                brilho(
                    t,
                    (l.0 - r * 0.16, l.1 - r * 0.38),
                    r * 0.76,
                    r * 0.62,
                    0xffbf3c,
                    ganho * 28.,
                    true,
                );
            }
        }
    }
    if idade <= 4 {
        for (i, r) in [(0, 2.3), (1, 3.6), (2, 2.7), (3, 3.9)] {
            let [x, y, z] = deslocamento(0, i, idade + 1);
            let c = eixo(p, x as f32, z as f32, y as f32);
            risco(
                t,
                entre(p, c, 0.27),
                entre(p, c, 1.04),
                r,
                0xfff5ca,
                176. - 28. * idade as f32,
            );
        }

        brilho(t, p, 68., 68., 0xffdf6e, 206. - idade as f32 * 28., false);
    }
}

#[cfg(test)]
mod testes_feixe_efeito {
    use super::*;
    #[test]
    fn raiz_e_retracao() {
        let mut s = 0x5b2b_59ee;
        for _ in 0..3 {
            amostra(&mut s);
        }
        assert_eq!(s, 0xdbeb_8525);
        assert_eq!(
            [86, 172, 258, 344, 430, 344, 258, 172, 86, 0].map(escala),
            [141, 283, 424, 566, 708, 566, 424, 283, 141, 0]
        );
        assert_eq!([1000, 914, 54, -32].map(escala), [1648, 1505, 88, 0]);
    }
    #[test]
    fn impulso_das_quatro_explosoes() {
        assert_eq!(deslocamento(0, 0, 2), [-39, 127, 41]);
        assert_eq!(deslocamento(3, 3, 2), [-102, -91, 0]);
        assert_eq!(deslocamento(1, 1, 1), [-14, -62, -41]);
    }
}
