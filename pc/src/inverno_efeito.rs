//! Winter Blast. A idade é a do filho do EFE 274 (o primeiro passo já é q10).
//! Só apresentação. A rajada continua mesmo que o atacante volte à pose de espera.
use super::*;

// Rota cumulativa da fase 300 em passos de 2/512 de volta, raio 20.
// A fase 340 começa no 20º passo da mesma tabela. Usar os inteiros do
// disco preserva o arredondamento a cada ciclo e permite repintar sem estado.
// +15E traz os 11x9 índices. NEVOA contém luminosidade média em blocos
// de 4x4 dos quadros U 0, 128 e 160, paleta 0 do TIM em +82C.
const ROTA: [(i16, i16); 86] = [
    (0, 0),
    (-11, -18),
    (-22, -35),
    (-34, -52),
    (-46, -69),
    (-58, -86),
    (-71, -102),
    (-84, -118),
    (-98, -134),
    (-112, -149),
    (-126, -164),
    (-141, -179),
    (-156, -193),
    (-171, -207),
    (-187, -221),
    (-203, -234),
    (-219, -247),
    (-236, -259),
    (-253, -271),
    (-270, -283),
    (-287, -294),
    (-305, -305),
    (-323, -315),
    (-341, -325),
    (-359, -334),
    (-378, -343),
    (-397, -352),
    (-416, -360),
    (-435, -368),
    (-454, -375),
    (-473, -382),
    (-493, -388),
    (-513, -394),
    (-533, -399),
    (-553, -404),
    (-573, -408),
    (-593, -412),
    (-613, -415),
    (-633, -418),
    (-653, -420),
    (-673, -422),
    (-693, -423),
    (-713, -424),
    (-733, -424),
    (-753, -424),
    (-773, -424),
    (-793, -423),
    (-813, -422),
    (-833, -420),
    (-853, -418),
    (-873, -415),
    (-893, -412),
    (-913, -408),
    (-933, -404),
    (-953, -399),
    (-973, -394),
    (-992, -388),
    (-1011, -382),
    (-1030, -375),
    (-1049, -368),
    (-1068, -360),
    (-1087, -352),
    (-1105, -344),
    (-1123, -335),
    (-1141, -326),
    (-1159, -316),
    (-1176, -306),
    (-1193, -295),
    (-1210, -284),
    (-1227, -273),
    (-1243, -261),
    (-1259, -249),
    (-1275, -236),
    (-1290, -223),
    (-1305, -210),
    (-1320, -196),
    (-1334, -182),
    (-1348, -168),
    (-1362, -153),
    (-1375, -138),
    (-1388, -123),
    (-1400, -107),
    (-1412, -91),
    (-1424, -75),
    (-1435, -59),
    (-1446, -42),
];
const PECAS:&[u8;99]=b"331231231231123123123133123123123223123123123312312312311231231231331231231233231231231233123123123";
const NEVOA: [[u8; 64]; 3] = [
    [
        96, 109, 108, 113, 115, 102, 91, 91, 94, 115, 120, 110, 131, 106, 103, 89, 112, 123, 118,
        97, 117, 116, 108, 93, 116, 117, 104, 96, 113, 122, 110, 98, 114, 95, 98, 108, 123, 115,
        112, 113, 106, 90, 90, 106, 108, 97, 117, 114, 88, 76, 86, 106, 95, 91, 98, 94, 88, 91, 94,
        111, 96, 90, 97, 88,
    ],
    [
        96, 94, 104, 119, 109, 100, 99, 91, 91, 93, 113, 132, 125, 112, 110, 91, 103, 95, 120, 119,
        123, 124, 113, 102, 118, 108, 102, 107, 125, 126, 116, 107, 118, 96, 103, 112, 125, 127,
        119, 115, 107, 99, 114, 119, 117, 122, 124, 119, 96, 118, 130, 117, 102, 101, 126, 105, 92,
        107, 114, 117, 95, 94, 109, 91,
    ],
    [
        93, 93, 100, 112, 117, 102, 90, 91, 97, 112, 112, 108, 131, 119, 96, 93, 113, 123, 118, 99,
        120, 120, 101, 106, 116, 117, 104, 92, 101, 116, 116, 118, 114, 95, 98, 103, 124, 120, 117,
        118, 107, 92, 89, 99, 104, 99, 96, 104, 91, 94, 84, 95, 90, 107, 96, 92, 90, 95, 94, 109,
        96, 96, 104, 88,
    ],
];

fn vento(idade: usize, inicio: usize) -> (i32, i32) {
    let (x, y) = ROTA[inicio + idade];
    let (a, b) = ROTA[inicio];
    ((x - a) as i32, (y - b) as i32)
}

const L: usize = 128;
const A: usize = 96;

// Uma pequena textura compartilhada por peça. Cor e peso ficam juntos.
// Interpolar uma vez ao criar a tabela evita filtrar 920 mil pontos por quadro.
fn pecas() -> &'static [u32] {
    static CACHE: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let mut resultado = Vec::with_capacity(3 * L * A);
        for amostras in &NEVOA {
            for y in 0..A {
                for x in 0..L {
                    let u = x as f32 / 16. - 0.5;
                    let v = y as f32 / 12. - 0.5;
                    let a = u.floor() as i32;
                    let b = v.floor() as i32;
                    let f = |i: i32, j: i32| amostras[((i & 7) + 8 * (j & 7)) as usize] as f32;
                    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t * t * (3. - 2. * t);
                    let faixa = |k| mix(f(a, k), f(a + 1, k), u - a as f32);
                    let luz = mix(faixa(b), faixa(b + 1), v - b as f32);
                    let borda = (x.min(L - 1 - x).min(y.min(A - 1 - y)) as f32 / 12.).min(1.);
                    let i = mix(103., luz, borda);
                    let tinta = lerp(0x47669a, 0xc6e9ff, ((i - 80.) * 4.8).clamp(0., 256.) as u32);
                    let alfa = (56. + (i - 90.) * 0.85).clamp(40., 110.) as u32;
                    resultado.push((alfa << 24) | tinta);
                }
            }
        }
        resultado
    })
}

fn bruma(t: &mut Tela, x: i32, y: i32, modulacao: i32) {
    let mapa = pecas();
    let ix = (x.rem_euclid(320) >> 5) as usize;
    let iy = (y.rem_euclid(256) >> 5) as usize;
    let ox = 4 * ((x & 31) - 32);
    let oy = 3 * ((y & 31) - 32);
    let forca = (modulacao * 256 / 60) as u32;
    for j in 0..9 {
        let topo = oy + j as i32 * A as i32;
        for i in 0..11 {
            let esq = ox + i as i32 * L as i32;
            let u = esq.max(0) as usize;
            let fim = (esq + L as i32).min(W as i32) as usize;
            if u >= fim {
                continue;
            }
            let id = (PECAS[(ix + i) % 11 + 11 * ((iy + j) % 9)] - b'1') as usize;
            for linha in topo.max(0)..(topo + A as i32).min(H as i32) {
                let k = linha as usize * W;
                let s = (id * A + (linha - topo) as usize) * L + (u as i32 - esq) as usize;
                for (pixel, &gelo) in t.px[k + u..k + fim].iter_mut().zip(&mapa[s..s + fim - u]) {
                    *pixel = lerp(*pixel, gelo, ((gelo >> 24) * forca) >> 8);
                }
            }
        }
    }
}

// Cobertura horizontal fracionária, inclusive quando a faceta toca uma borda.
fn triangulo(t: &mut Tela, a: P, b: P, c: P, cor: u32, alfa: f32) {
    let lo = a.1.min(b.1).min(c.1).floor().max(0.) as i32;
    let hi = a.1.max(b.1).max(c.1).ceil().min(H as f32) as i32;
    for y in lo..hi {
        let v = y as f32 + 0.5;
        let (mut x0, mut x1) = (W as f32, 0f32);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.1 <= v) != (q.1 <= v) {
                let x = p.0 + (q.0 - p.0) * (v - p.1) / (q.1 - p.1);
                x0 = x0.min(x);
                x1 = x1.max(x);
            }
        }
        for x in x0.floor().max(0.) as i32..x1.ceil().min(W as f32) as i32 {
            let f = x as f32;
            let peso = (x1.min(f + 1.) - x0.max(f)).max(0.);
            let p = &mut t.px[y as usize * W + x as usize];
            *p = lerp(*p, cor, (alfa * peso) as u32);
        }
    }
}

// Filetes acompanhando a direção instantânea do véu. Cada floco pequeno
// pertence à mesma distribuição nos 65 quadros, sem sorteios ou relógio externo.
fn rajada(t: &mut Tela, idade: usize, luz: f32) {
    let (x, y) = vento(idade, 0);
    let (ax, ay) = vento(idade - 1, 0);
    let dx = (ax - x) as f32 * 4.;
    let dy = (ay - y) as f32 * 3.;
    for i in 0..136i32 {
        let v = 0.32 + (i * 37 % 53) as f32 * 0.016;
        let px = ((i * 409 + i * i * 11 + (x as f32 * v * 4.) as i32).rem_euclid(1472) - 96) as f32;
        let py = ((i * 101 + i * i * 13 + (y as f32 * v * 3.) as i32).rem_euclid(864) - 72) as f32;
        let w = 0.45 + v * v * 1.4;
        let len = v * (0.21 + (i * 17 % 19) as f32 * 0.041);
        triangulo(
            t,
            (px - w, py - w),
            (px, py + w),
            (px + dx * len, py + dy * len),
            0xe5faff,
            93. * luz * v,
        );
        if i % 4 == 0 {
            let c = (px - w * 1.7, py);
            let d = (px + w * 1.7, py);
            triangulo(t, c, d, (px, py - w * 2.25), 0xffffff, 215. * luz);
            triangulo(t, c, d, (px, py + w * 2.25), 0x99cdfa, 210. * luz);
        } else {
            triangulo(
                t,
                (px - w, py - w),
                (px + 3. * w, py),
                (px, py + w),
                0xffffff,
                168. * luz,
            );
        }
    }
}

// U e quadrado de 32 pontos em +118. BTL +18D84 usa resto com sinal:
// quando negativo, a correção inclui uma margem de 40 px.
const FLOCOS: [(i32, i32, i32, i32); 6] = [
    (0, 0, 256, 32),
    (200, 200, 243, 32),
    (100, 100, 192, 64),
    (30, 120, 166, 64),
    (100, 150, 128, 96),
    (250, 0, 115, 32),
];

fn flocos(idade: usize) -> impl Iterator<Item = (i32, i32, i32, i32)> {
    let n = if (10..=60).contains(&idade) {
        (idade.saturating_sub(20) / 2 + 1).min(6)
    } else {
        0
    };
    let (x, y) = vento(idade, 0);
    FLOCOS[6 - n..].iter().map(move |&(a, b, f, u)| {
        let pos = |c: i32, m: i32| {
            let z = (c * f >> 7) % m;
            z + if z < 0 { m - 40 } else { 0 } - m / 2
        };
        (pos(x + a, 400), pos(y + b, 320), 32 * f >> 8, u)
    })
}

// Três silhuetas redesenhadas no domínio 32x32 do TIM, com arestas de
// cristal e reflexos facetados da segunda paleta (azul petróleo a gelo).
fn gelo(t: &mut Tela, (x, y, l, u): (i32, i32, i32, i32)) {
    let (ox, oy) = ((x + 160) * 4, (y + 120) * 3);
    if ox >= W as i32 || oy >= H as i32 || ox + 4 * l <= 0 || oy + 3 * l <= 0 {
        return;
    }
    let (anel, centro, cores) = match u {
        32 => (
            [
                (6, 17),
                (10, 8),
                (23, 3),
                (26, 5),
                (23, 11),
                (23, 18),
                (18, 21),
                (15, 28),
                (9, 26),
                (7, 21),
            ],
            (14, 15),
            [7, 1, 0, 2, 5, 2, 6, 1, 3, 8],
        ),
        64 => (
            [
                (5, 20),
                (9, 14),
                (11, 10),
                (19, 6),
                (23, 11),
                (27, 14),
                (27, 21),
                (21, 24),
                (18, 29),
                (9, 26),
            ],
            (16, 17),
            [4, 6, 1, 3, 1, 4, 7, 3, 8, 2],
        ),
        _ => (
            [
                (7, 12),
                (12, 7),
                (17, 8),
                (22, 12),
                (25, 16),
                (25, 23),
                (21, 26),
                (16, 23),
                (11, 22),
                (9, 17),
            ],
            (16, 16),
            [1, 2, 5, 7, 1, 3, 2, 8, 7, 4],
        ),
    };
    let tinta = [
        0xf7fdff, 0xd6e6f7, 0xadceef, 0x8cb5e6, 0x7ba5d6, 0x6b94bd, 0x5a84ad, 0x4a7394, 0x31526b,
    ];
    let pt = |(u, v): (i32, i32)| {
        (
            ox as f32 + (u * l) as f32 / 8.,
            oy as f32 + (v * l * 3) as f32 / 32.,
        )
    };
    let c = pt(centro);
    for i in 0..10 {
        let a = pt(anel[i]);
        let b = pt(anel[(i + 1) % 10]);
        triangulo(t, a, b, c, tinta[cores[i]], 230.);
        let m = entre(a, c, 0.18);
        triangulo(t, a, b, m, if i <= 4 { 0xf4fdff } else { 0x203e69 }, 120.);
        if i % 3 == 1 {
            triangulo(t, entre(a, c, 0.54), entre(b, c, 0.76), c, 0xefffff, 166.);
        }
    }
    // Planos internos, inclusões azul-escuras e reflexos da luz ao longo
    // das quinas. Os recortes mantêm o perfil irregular da estampa do disco.
    let miolo = match u {
        32 => [
            (10, 12),
            (17, 8),
            (23, 7),
            (20, 15),
            (15, 19),
            (11, 24),
            (9, 20),
        ],
        64 => [
            (7, 19),
            (12, 14),
            (18, 10),
            (24, 15),
            (20, 19),
            (14, 22),
            (10, 24),
        ],
        _ => [
            (10, 12),
            (14, 9),
            (17, 12),
            (23, 17),
            (20, 22),
            (16, 20),
            (11, 18),
        ],
    }
    .map(pt);
    let [a, b, d, e, f, g, h] = miolo;
    triangulo(t, a, b, h, 0x497597, 190.);
    triangulo(t, b, g, h, 0x80b8ed, 215.);
    triangulo(t, b, d, e, 0x82abdb, 210.);
    triangulo(t, b, e, g, 0xc3e2fa, 225.);
    triangulo(t, e, f, g, 0x90bcef, 217.);
    triangulo(t, entre(b, g, 0.1), entre(b, e, 0.35), g, 0xf4fbff, 185.);
    triangulo(t, b, entre(d, e, 0.36), d, 0x466997, 180.);
    triangulo(t, e, entre(d, e, 0.69), entre(e, b, 0.52), 0xe8f8ff, 221.);
    triangulo(t, h, entre(h, g, 0.41), b, 0x245278, 136.);
    let (x, y) = pt(anel[2]);
    let s = l as f32 * 0.28;
    for v in [-1., 1.] {
        triangulo(
            t,
            (x - 1.4, y),
            (x + 1.4, y),
            (x, y + v * s * 1.4),
            0xffffff,
            238.,
        );
        triangulo(
            t,
            (x, y - 1.1),
            (x, y + 1.1),
            (x + v * s, y),
            0xffffff,
            236.,
        );
    }
}

pub(super) fn desenhar(t: &mut Tela, idade: i32) {
    if !(1..65).contains(&idade) {
        return;
    }
    let luz = (idade * 6).min(60).min((65 - idade) * 12);
    let idade = idade as usize;
    let (x, y) = vento(idade, 20);
    bruma(t, x, y, luz);
    rajada(t, idade, luz as f32 / 60.);
    for floco in flocos(idade) {
        gelo(t, floco);
    }
}

#[cfg(test)]
mod medidas {
    use super::*;
    #[test]
    fn duas_camadas() {
        assert_eq!(vento(1, 20), (-18, -11));
        assert_eq!(vento(1, 0), (-11, -18));
        assert_eq!(vento(47, 20), (-906, -1));
        assert_eq!(vento(47, 0), (-813, -422));
        assert_eq!(vento(65, 20), (-1159, 252));
        assert_eq!(vento(65, 0), (-1159, -316));
    }
    #[test]
    fn gelo_em_primeiro_plano() {
        assert_eq!((1..=65).map(|i| flocos(i).count()).sum::<usize>(), 226);
        assert_eq!(flocos(10).next(), Some((-89, -28, 14, 32)));
        assert_eq!(flocos(60).next(), Some((24, 40, 32, 32)));
        assert_eq!(flocos(61).count(), 0);
    }
}
