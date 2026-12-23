//! Buster Dive · EFE 303. Os pés emitem a onda e a poeira, enquanto
//! a explosão nasce na junta do choque, inclusive a junta 4 de Etemon.
use super::*;
const S: f32 = 0.145 * 3.;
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

// A partir de +CE4. Raio bruto da espécie e idade do filho, 1 em q23.
fn escala_aro(idade: i32, raio: i32) -> i32 {
    const K: [i32; 10] = [1146, 2150, 3010, 3726, 4300, 4730, 5017, 5160, 5303, 5447];
    if !(1..=10).contains(&idade) {
        return 0;
    }
    K[(idade - 1) as usize] * (raio * 4096 / 200) / 4096
}
pub(super) fn aro(t: &mut Tela, piso: P, idade: i32, raio: i32) {
    let s = escala_aro(idade, raio) as f32 / 4096.;
    if s <= 0. {
        return;
    }
    // TMD 0, vinte painéis e duas marcas de prata por setor, na crista
    // de raio 369 e altura 84. A escala vertical é sempre 0x4CC.
    let h = 84. * 1228. / 4096.;
    for (base, ampl, lum) in [(331., 24., 1.), (380., -10., 0.73)] {
        for (larg, cor, alfa) in [
            (27., 0xbaa594, 31.),
            (10., 0xffe9d3, 63.),
            (3.8, 0xfffcf6, 195.),
        ] {
            fita(t, 200, cor, |f| {
                let a = f * 2. * PI;
                let (z, x) = a.sin_cos();
                let onda = (20. * a).sin();
                let k = base + ampl * onda - 6. * (1. - (10. * a).cos());
                let v = |d: f32| {
                    let raio = (k + d) * s;
                    let altura = h
                        * (1. - ((k + d - 369.) / if k + d < 369. { 111. } else { 41. }).abs())
                            .max(0.);
                    eixo(piso, x * raio, z * raio, -altura)
                };
                (v(-larg), v(larg), alfa * lum * (0.80 + 0.20 * z))
            });
        }
    }
}

// API 13, os quatro centros são da raiz com o avanço de 25 da API 20.
// Repetimos um conjunto de desvios cosméticos em vez de consumir RNG.
pub(super) fn poeira(t: &mut Tela, piso: P, q_origem: i32, idade: i32) {
    if !(23..=26).contains(&q_origem) || !(1..=14).contains(&idade) {
        return;
    }
    let (x, z) = [(-11, 1), (-9, -19), (29, 21), (4, -13)][(q_origem - 23) as usize];
    // SLUS 801233CC, 801233DC, 80123400 e 8012341C.
    let i = (idade - 1) as usize;
    let u = [0, 0, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3][i];
    let y = [
        -50, -54, -58, -62, -66, -70, -74, -78, -82, -86, -90, -93, -96, -99,
    ][i];
    let escala = [
        8192, 12000, 14400, 16384, 16384, 20480, 20480, 20480, 20480, 21504, 22528, 23552, 24576,
        25600,
    ][i];
    let alfa = [
        128, 128, 128, 128, 121, 115, 108, 102, 96, 89, 83, 76, 70, 64,
    ][i] as f32;
    let p = eixo(piso, x as f32, z as f32, y as f32);
    let r = 16. * S * escala as f32 / 4096.;
    let fase = u as f32 / 3.;
    let a = alfa * (1. - fase * 0.67);
    brilho(t, p, r, r * 0.92, 0xffe2c0, a * 0.60, false);
    for (dx, dy, rad) in [
        (-0.52, 0.03, 0.36),
        (0.44, 0.13, 0.43),
        (-0.07, -0.26, 0.50),
    ] {
        let x = p.0 + dx * r;
        let y = p.1 + dy * r;
        let k = rad * r * (1. - 0.36 * fase);
        brilho(t, (x, y), k, k * 0.91, 0xb18c6b, a * 0.55, true);
        brilho(
            t,
            (x - 0.05 * k, y - 0.21 * k),
            k * 0.90,
            k * 0.72,
            0xffefcf,
            a * 0.94,
            true,
        );
        brilho(
            t,
            (x - 0.18 * k, y - 0.48 * k),
            k * 0.57,
            k * 0.26,
            0xfffcf6,
            a * 0.70,
            true,
        );
    }
}

// Dois filhos +DBC, quatro velocidades iniciais em cada um. Uma amostra
// de 22base+ q24, fixa para que o desenho não altere a partida.
const V: [[i32; 3]; 8] = [
    [-15, -63, -38],
    [-36, 62, 13],
    [12, -64, -41],
    [-53, 50, -13],
    [-5, 6, 71],
    [29, -22, 65],
    [-66, -18, 29],
    [-49, -46, 25],
];
fn deslocamento(ind: usize, idade: i32) -> [i32; 3] {
    let mut v = V[ind];
    let mut d = [0; 3];
    let fator = if ind % 4 == 3 { 80 } else { 90 };
    for _ in 0..idade {
        for j in 0..3 {
            d[j] += v[j];
            v[j] = v[j] * fator / 100;
        }
    }
    d
}

// Os recortes U32, U64, U96 e U128 formam uma nuvem de oito lóbulos
// incandescentes. Espalham-se e escurecem, abrindo o centro no fim.
// Parâmetros em unidades da imagem 32 × 32, relativos ao pivô (15,15).
const NUVEM: [[(i8, i8, i8); 8]; 4] = [
    [
        (-3, -4, 5),
        (-7, -1, 4),
        (-5, 4, 4),
        (-1, 6, 5),
        (5, 4, 5),
        (4, -1, 4),
        (2, -4, 4),
        (-1, 1, 5),
    ],
    [
        (-5, -7, 5),
        (-9, -2, 4),
        (-8, 4, 5),
        (-2, 7, 5),
        (6, 6, 5),
        (8, 0, 5),
        (5, -6, 5),
        (0, -2, 4),
    ],
    [
        (-6, -8, 5),
        (-10, -4, 4),
        (-9, 4, 5),
        (-3, 7, 5),
        (6, 6, 5),
        (9, -1, 5),
        (5, -8, 5),
        (-1, -5, 4),
    ],
    [
        (-7, -10, 4),
        (-10, -4, 4),
        (-9, 3, 4),
        (-3, 6, 5),
        (6, 6, 5),
        (10, -2, 4),
        (5, -9, 5),
        (-1, -6, 3),
    ],
];
// Estampa em três tons para cada fase, calculada uma vez na compilação.
// Os oito lóbulos compartilham a mesma silhueta nas diversas emissões.
const fn estampa(u: usize) -> [u8; 4096] {
    let mut img = [0; 4096];
    let mut i = 0;
    while i < 8 {
        let (a, b, d) = NUVEM[u][i];
        let cx = 30 + 2 * a as i32;
        let cy = 30 + 2 * b as i32;
        let r = 2 * d as i32;
        let mut y = cy - r;
        while y <= cy + r {
            let mut x = cx - r;
            while x <= cx + r {
                let dy = y - cy;
                let dx = x - cx;
                let sobra = r * r - dx * dx - dy * dy;
                if sobra > 0 {
                    let luz = 100 * sobra - r * (37 * dx + 79 * dy);
                    let tom = if luz > 100 * r * r && dy * 5 < -r {
                        122
                    } else if luz > 72 * r * r {
                        89
                    } else {
                        56
                    };
                    let mut k = tom * if y < 30 { 100 } else { 74 } / 100;
                    if sobra < r {
                        k = k * sobra / r
                    }
                    let off = (y * 64 + x) as usize;
                    if img[off] < k as u8 {
                        img[off] = k as u8;
                    }
                }
                x += 1;
            }
            y += 1;
        }
        i += 1;
    }
    img
}
static ESTAMPAS: [[u8; 4096]; 4] = [estampa(0), estampa(1), estampa(2), estampa(3)];

// O disco admite vinte grupos de quatro partículas ao mesmo tempo.
// Acumulamos a luz em meia resolução, com saturação gradual. A opacidade
// máxima fica limitada para não perder a leitura do adversário.
const L: usize = 640;
const ALT: usize = 324;
pub(super) fn impactos(t: &mut Tela, eventos: &[(P, i32)]) {
    if !eventos.iter().any(|&(_, q)| (1..=10).contains(&q)) {
        return;
    }
    let mut luz = vec![0u8; L * ALT];
    let mut limites = [(L, 0usize); ALT];
    let mut sinal = None;
    for &(p, idade) in eventos {
        if !(1..=10).contains(&idade) {
            continue;
        }
        let i = (idade - 1) as usize;
        let u = [0, 0, 1, 1, 2, 2, 2, 3, 3, 3][i];
        let d = [400, 400, 400, 500, 500, 500, 525, 550, 575, 600][i] as f32 * S * 0.5;
        let alfa = [128, 128, 128, 128, 128, 128, 108, 89, 70, 51][i];
        let intensidade = alfa * [128u32, 115, 90, 57][u] / 128;
        let inc = (65536. * 64. / d) as usize;
        let img = &ESTAMPAS[u];
        if idade <= 4 && sinal.is_none_or(|(_, q)| idade < q) {
            sinal = Some((p, idade))
        }
        for k in 0..8 {
            let [x, y, z] = deslocamento(k, idade);
            let c = eixo(p, x as f32, z as f32, y as f32);
            let x0 = (c.0 * 0.5 - d * 15. / 32.).round() as i32;
            let y0 = (c.1 * 0.5 - d * 15. / 32.).round() as i32;
            let x1 = x0.clamp(15, 625) as usize;
            let x2 = (x0 + d as i32).clamp(15, 625) as usize;
            if x1 >= x2 {
                continue;
            }
            for y in y0.max(0)..(y0 + d as i32).min(ALT as i32) {
                let a = (((y - y0) as usize * inc) >> 16) * 64;
                let o = y as usize * L;
                let mut xx = (x1 as i32 - x0) as usize * inc;
                let l = &mut limites[y as usize];
                l.0 = l.0.min(x1);
                l.1 = l.1.max(x2);
                for v in &mut luz[o + x1..o + x2] {
                    let k = (img[a + (xx >> 16)] as u32 * intensidade) >> 7;
                    let w = *v as u32;
                    *v = (w.max(k) + (w.min(k) >> 2)).min(255) as u8;
                    xx += inc;
                }
            }
        }
    }
    let mut cores = [0u32; 256];
    for (k, c) in cores.iter_mut().enumerate() {
        let l = lerp(
            0xc04014,
            0xff801e,
            (k.saturating_sub(56) * 5).min(256) as u32,
        );
        *c = lerp(l, 0xffd566, (k.saturating_sub(112) * 3).min(256) as u32);
    }
    for y in 0..ALT - 1 {
        let esq = limites[y].0.min(limites[y + 1].0);
        let dir = limites[y].1.max(limites[y + 1].1);
        for x in esq..dir {
            let a = y * L + x;
            let [w, x1, y1, z] = [luz[a], luz[a + 1], luz[a + L], luz[a + L + 1]].map(|a| a as u32);
            if w | x1 | y1 | z == 0 {
                continue;
            }
            let b = 2 * (y * W + x);
            for (o, k) in [
                (0, w),
                (1, (w + x1) / 2),
                (W, (w + y1) / 2),
                (W + 1, (w + x1 + y1 + z) / 4),
            ] {
                t.px[b + o] = lerp(t.px[b + o], cores[k as usize], k.min(112));
            }
        }
    }
    if let Some((p, q)) = sinal {
        let k = (5 - q) as f32 / 4.;
        brilho(t, p, 72., 72., 0xffe8a9, k * 112., false);
        for n in 0..8 {
            let [x, y, z] = deslocamento(n, q);
            let c = eixo(p, x as f32, z as f32, y as f32);
            risco(
                t,
                entre(p, c, 0.48),
                entre(p, c, 1.82),
                k * 3.5,
                0xfff9ca,
                k * 122.,
            );
        }
    }
}

#[cfg(test)]
mod teste_mergulho_efeito {
    use super::*;
    #[test]
    fn tempos_tmd_e_raios() {
        assert_eq!(escala_aro(1, 220), 1260);
        assert_eq!(escala_aro(10, 130), 3540);
        assert_eq!(escala_aro(11, 220), 0);
    }
    #[test]
    fn nuvens_q24_q33() {
        assert_eq!(deslocamento(0, 1), [-15, -63, -38]);
        assert_eq!(deslocamento(3, 2), [-95, 90, -23]);
        assert_eq!(deslocamento(0, 10), [-81, -397, -234]);
        assert_eq!(deslocamento(4, 10), [-15, 21, 446]);
    }
}
