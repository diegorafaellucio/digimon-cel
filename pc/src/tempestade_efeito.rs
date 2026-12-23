//! Confused Storm, EFE 270. Desenho somente, sem interferência no combate.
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

// A TIM em +2E68 tem 4 CLUTs de 16 cores. Os 16 tons do leque e os
// 15 da faixa do campo foram lidos em BGR555. O último tom é transparente.
const LEQUE: [u32; 16] = [
    0xcd316a, 0xac3973, 0x94417b, 0x7b4a83, 0x62528b, 0x4a628b, 0x39735a, 0x29834a, 0x209429,
    0x62a429, 0xacbd29, 0xc5a420, 0xc58320, 0xcd6220, 0xcd4120, 0xd52020,
];
const ONDA: [u32; 15] = [
    0x181818, 0x292929, 0xc541b4, 0xac4aac, 0x9452a4, 0x835a9c, 0x4a629c, 0x207373, 0x209429,
    0x62a429, 0xacbd29, 0xb49420, 0xbd6a20, 0xc54120, 0xd52020,
];
fn vivo(c: u32) -> u32 {
    // Luz das faces semitransparentes num fundo com luz ambiente.
    let canal = |i: u32| ((((c >> i) & 255) * 5 / 4 + 16).min(255)) << i;
    canal(16) | canal(8) | canal(0)
}
fn giro(a: i32) -> (f32, f32) {
    ((a & 4095) as f32 * ANG).sin_cos()
}

// Aresta externa da fita do TMD 1. O lado interno acompanha a curva a ~20 unidades.
const CURVA: [(i16, i16); 17] = [
    (0, 0),
    (-61, -191),
    (-63, -392),
    (-17, -589),
    (84, -764),
    (223, -913),
    (382, -1038),
    (559, -1135),
    (747, -1203),
    (941, -1259),
    (1140, -1295),
    (1339, -1320),
    (1541, -1335),
    (1743, -1341),
    (1944, -1341),
    (2143, -1338),
    (2344, -1330),
];

/// +181C, uma vez por q ativo. Projeção própria na tela, sem usar a junta.
pub(super) fn abertura(t: &mut Tela, q: i32) {
    if !(1..=32).contains(&q) {
        return;
    }
    let raio = 320. * ((16 - q).max(0) as f32 / 15.);
    let k = (q - 16).max(0) as f32 / 16.;
    let sx = 3. / 8.;
    let sz = sx * (1. - 0.75 * k);
    let intensidade = (1. - k * k * 0.78) * ((q as f32) * 0.33).min(1.);
    for i in 0..16 {
        let (s, c) = giro(i * 256);
        let cx = W as f32 * 0.5 + 3. * s * raio;
        let cy = H as f32 * 0.5 + 3. * c * raio;
        let (sen, cos) = giro(80 * q - i * 256);
        let ponto = |idx: usize| {
            let (x, z) = CURVA[idx];
            let (x, z) = (x as f32 * sx, z as f32 * sz);
            (cx + x * cos + z * sen, cy + x * sen - z * cos)
        };
        // A cor corre ao longo de cada uma das dezesseis lâminas.
        for (meia, alfa) in [(8., 27.), (3.5, 142.), (1., 118.)] {
            let secao = |j: usize| {
                let (x, y) = ponto(j);
                let a = ponto(j.saturating_sub(1));
                let b = ponto((j + 1).min(16));
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let w = meia / ((dx * dx + dy * dy).sqrt().max(0.01));
                ((x - w * dy, y + w * dx), (x + w * dy, y - w * dx))
            };
            let mut ant = secao(0);
            for j in 1..=16 {
                let prox = secao(j);
                let cor = vivo(LEQUE[(j + q as usize) & 15]);
                let peso = (j as f32 * 0.35).min(1.);
                faixa(
                    t,
                    [ant.0, ant.1, prox.1, prox.0],
                    if meia == 1. {
                        lerp(cor, 0xfffccc, 140)
                    } else {
                        cor
                    },
                    alfa * intensidade * peso,
                );
                ant = prox;
            }
        }
    }
}

/// +161C, TMD 0. O octógono fecha sobre o ponto congelado no décimo ciclo.
pub(super) fn anel(t: &mut Tela, p: P, idade: i32) {
    if !(1..=15).contains(&idade) {
        return;
    }
    let k = giro(900 - (idade - 1) * 899 / 14).0;
    let h = (1228 - (idade - 1) * 1227 / 14) as f32 / 4096.;
    let forca = (k * 3.).min(1.);
    let v = |a: f32, r: f32, alt: f32| {
        let (s, c) = (2. * PI * a).sin_cos();
        eixo(p, c * r * k, s * r * k, alt * h)
    };
    for (r1, r2, alt1, alt2, cor, alfa) in [
        (287., 415., 0., 0., 0xdaaaff, 35.),
        (300., 351., 0., -27., 0xe1f2ff, 103.),
        (351., 390., -27., 0., 0xe8dcff, 86.),
        (345., 357., -24., -27., 0xfffff3, 226.),
    ] {
        fita(t, 8, cor, |i| {
            (v(i, r1, alt1), v(i, r2, alt2), alfa * forca)
        });
    }
}

// API 52. As seis ondas rodam no mesmo sentido, desfasadas em altura.
fn altura(s: i32, idade: i32, j: i32) -> f32 {
    let a = if s <= 750 {
        200 + (s - 200) * 50 / 550
    } else if s <= 2250 {
        250 - (s - 750) * 125 / 1500
    } else {
        125 - (s - 2250) * 115 / 750
    };
    (giro(-400 * idade + 4 * s + 777 * j).0 - 1.) * a as f32 - 200.
}
/// +D68, rumo inicial do filho. Só a idade modifica o rumo do desenho.
pub(super) fn desenhar(t: &mut Tela, p: P, idade: i32, rumo: i32) {
    if !(2..54).contains(&idade) {
        return;
    }
    let k = giro((idade - 1) * 2048 / 53).0;
    let forca = (k * 4.).min(1.);
    for j in 0..6 {
        let (s, c) = giro(rumo + idade * 50 + (j + 1) * 682);
        let secao = |i: i32| {
            let raio = 200 + i * 100;
            let h = altura(raio, idade, j) * k;
            let r = raio as f32 * k;
            let cx = p.0 + S * r * s;
            let cy = p.1 + S * (0.6 * r * c + 0.8 * h);
            let dx = S * r * 0.2 * c;
            let dy = -S * r * 0.12 * s;
            std::array::from_fn::<P, 16, _>(|l| {
                let f = l as f32 * (2. / 15.) - 1.;
                (cx + dx * f, cy + dy * f)
            })
        };
        let mut ant = secao(0);
        for i in 1..28 {
            let prox = secao(i);
            // Faces U7..0 V16..31. As pontas U8..23/V0..15 são recortadas.
            let peso = if i == 1 || i == 27 { 0.46 } else { 1. };
            for l in 0..15 {
                let luz = match l {
                    0 => 53.,
                    1 => 71.,
                    2 | 14 => 163.,
                    3..=6 => 127.,
                    _ => 114.,
                };
                faixa(
                    t,
                    [ant[l], ant[l + 1], prox[l + 1], prox[l]],
                    vivo(ONDA[l]),
                    luz * peso * forca,
                );
            }
            let borda = |l: usize, outro: usize| {
                let esp = 0.22;
                let fio = |a: P, b: P| (a.0 + esp * (b.0 - a.0), a.1 + esp * (b.1 - a.1));
                [
                    ant[l],
                    fio(ant[l], ant[outro]),
                    fio(prox[l], prox[outro]),
                    prox[l],
                ]
            };
            faixa(t, borda(2, 3), 0xffdbff, 151. * peso * forca);
            faixa(t, borda(15, 14), 0xffdc94, 146. * peso * forca);
            ant = prox;
        }
    }
}

/// +157E, parte luminosa do recorte de 16x16, centrado no ponto já projetado.
pub(super) fn poeira(t: &mut Tela, p: P, idade: i32) {
    if !(1..=20).contains(&idade)
        || p.0 < -60.
        || p.0 > W as f32 + 60.
        || p.1 < -60.
        || p.1 > H as f32 + 60.
    {
        return;
    }
    let luz = (16 + 12 * idade) as f32;
    let r = 256. * S * 0.33;
    let (x, y) = p;
    brilho(t, p, r, r * 0.88, 0xe8ddfa, luz * 0.32, false);
    brilho(
        t,
        (x + 2., y - 4.),
        r * 0.53,
        r * 0.45,
        0xf5f6ff,
        luz * 0.52,
        false,
    );
    brilho(
        t,
        (x + 4., y - 6.),
        r * 0.24,
        r * 0.24,
        0xfffcf6,
        luz * 0.87,
        false,
    );
}

/// +1784, três clarões seguem a mesma junta. Oito raios do TMD 2, CLUT amarela.
pub(super) fn clarao(t: &mut Tela, p: P, idade: i32, indice: i32) {
    if !(1..=19).contains(&idade) || !(0..=2).contains(&indice) {
        return;
    }
    const PONTAS: [[i32; 3]; 8] = [
        [78, 452, 119],
        [-200, -31, 432],
        [317, -354, -2],
        [-437, 153, -98],
        [-155, 116, -433],
        [-167, -430, 125],
        [330, -140, -312],
        [359, 250, 187],
    ];
    let k = (20 - idade) as f32 / 38.;
    let (s, c) = giro((idade + indice) * 45 + indice * 137);
    let forca = (k * 4.).min(1.);
    for [x, y, z] in PONTAS {
        let (x, y, z) = (x as f32 * k, y as f32 * k, z as f32 * k);
        let b = eixo(p, x * c + z * s, z * c - x * s, y);
        let (dx, dy) = (b.0 - p.0, b.1 - p.1);
        let f = (dx * dx + dy * dy).sqrt().max(1.);
        let ponta = |a: f32, l: f32| (p.0 + a * dx - l * dy / f, p.1 + a * dy + l * dx / f);
        for j in 0..8 {
            let a = j as f32 / 8.;
            let b = a + 0.125;
            let w = 12. * k;
            faixa(
                t,
                [
                    ponta(a, -a * w),
                    ponta(a, a * w),
                    ponta(b, b * w),
                    ponta(b, -b * w),
                ],
                lerp(0xfffccc, 0xded22b, (a * 256.) as u32),
                152. * forca * (1. - a * a),
            );
        }
    }
    brilho(t, p, 53. * k, 53. * k, 0xffffad, 98. * forca, false);
}
