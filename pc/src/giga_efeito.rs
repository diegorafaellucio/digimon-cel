//! Giga Freeze (EFE 272). Releitura dos três recortes usados pelo disco.
//! Um ciclo por idade, sem gerar sorteios, colisões ou movimentos.
use super::*;

// Em +0x58, o índice zero (50) fica antes da primeira idade exibida.
const TAMANHO: [i32; 22] = [
    63, 76, 89, 102, 115, 128, 138, 148, 158, 168, 180, 192, 204, 209, 214, 219, 224, 229, 234,
    239, 239, 239,
];

fn medida(tipo: u8, idade: i32, escala: i32) -> Option<(i32, f32)> {
    if !(1..=22).contains(&idade) || tipo > 2 {
        return None;
    }
    let d = TAMANHO[(idade - 1) as usize];
    if tipo == 1 {
        // B usa 18 em +0xDD6. O divisor do original é 0x19C4.
        Some((d * escala / 6596, 1.))
    } else {
        // A e C usam 04 em +0xBE0 e +0xF7E, com modulação em +0x88.
        let intensidade = if idade <= 18 { 128 } else { 25 * (23 - idade) };
        Some((d, intensidade as f32 / 128.))
    }
}

// Preenchimento por varredura com cobertura nas duas bordas da face.
fn faceta(t: &mut Tela, a: P, b: P, c: P, cor: u32, alfa: f32) {
    let lo = a.1.min(b.1).min(c.1).floor().max(0.) as i32;
    let hi = a.1.max(b.1).max(c.1).ceil().min(647.) as i32;
    for y in lo..hi {
        let v = y as f32 + 0.5;
        let (mut esq, mut dir) = (1251f32, 30f32);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.1 <= v) != (q.1 <= v) {
                let x = p.0 + (q.0 - p.0) * (v - p.1) / (q.1 - p.1);
                esq = esq.min(x);
                dir = dir.max(x);
            }
        }
        for x in esq.floor().max(30.) as i32..dir.ceil().min(1251.) as i32 {
            let f = x as f32;
            let cobertura = (dir.min(f + 1.) - esq.max(f)).max(0.);
            let k = y as usize * W + x as usize;
            t.px[k] = lerp(t.px[k], cor, (cobertura * alfa) as u32);
        }
    }
}

fn cristal(t: &mut Tela, p: P, r: f32, giro: i32, u: i32) {
    // Duas silhuetas da paleta 1. A primeira tem duas pontas opostas,
    // a segunda tem uma face central larga e uma quina à direita.
    let (anel, a, b) = if u == 96 {
        (
            [
                (-4., -9.),
                (1., -8.),
                (9., -2.),
                (12., 4.),
                (5., 9.),
                (1., 13.),
                (-7., 11.),
                (-11., 7.),
                (-9., 2.),
                (-8., -2.),
            ],
            (-1., -4.),
            (1., 6.),
        )
    } else {
        (
            [
                (7., -13.),
                (9., -12.),
                (6., -6.),
                (7., 2.),
                (3., 5.),
                (-2., 12.),
                (-7., 9.),
                (-10., 0.),
                (-8., -6.),
                (-3., -10.),
            ],
            (-2., -6.),
            (-2., 4.),
        )
    };
    let (s, c) = ((giro & 4095) as f32 * (2. * PI / 4096.)).sin_cos();
    let pt = |(x, y): P| {
        (
            p.0 + (x * c - y * s) * r / 16.,
            p.1 + (x * s + y * c) * r / 16.,
        )
    };
    let [a, b] = [a, b].map(pt);
    let pts = anel.map(pt);
    brilho(t, p, r, r, 0x6ebaff, 137., false);
    for (i, cor) in [
        0xf7ffff, 0xadceef, 0x5a84ad, 0x31526b, 0x90bae7, 0xadceef, 0x4a7394, 0x31526b, 0x7ba5d6,
        0xd6e6f7,
    ]
    .into_iter()
    .enumerate()
    {
        let x = pts[i];
        let y = pts[(i + 1) % 10];
        faceta(t, if (3..8).contains(&i) { b } else { a }, x, y, cor, 255.);
        risco(
            t,
            x,
            y,
            0.31,
            if i >= 7 || i == 0 { 0xeafaff } else { 0x254c6e },
            115.,
        );
    }
    faceta(t, a, b, pts[3], 0x8cb5e6, 255.);
    faceta(t, a, b, pts[8], 0x6b94bd, 255.);
    let g = entre(pts[2], pts[3], 0.68);
    faceta(t, a, pts[2], g, 0xf3ffff, 198.);
    risco(t, a, pts[0], 0.51, 0xf9ffff, 215.);
    risco(t, a, b, 0.67, 0xd6faff, 201.);
    risco(t, b, pts[4], 0.39, 0xd6e6f7, 211.);
    brilho(t, a, r * 0.30, r * 0.30, 0xf0ffff, 184., false);
    brilho(t, a, 1.34, 1.34, 0xffffff, 250., true);
}

fn geada(t: &mut Tela, p: P, r: f32, luz: f32) {
    // U0, V0, CLUT 0. Núcleo translúcido, pequenas franjas quebradas
    // de gelo e uma borda de vapor. A nuvem inteira cresce com a tabela.
    let pt = |x: f32, y: f32| (p.0 + r * x, p.1 + r * y);
    brilho(t, p, r, r, 0x7393c8, 109. * luz, false);
    for (x, y, s) in [
        (-0.51, -0.22, 0.49),
        (-0.13, -0.51, 0.48),
        (0.35, -0.38, 0.49),
        (0.58, 0.06, 0.41),
        (0.23, 0.41, 0.51),
        (-0.24, 0.55, 0.46),
        (-0.54, 0.23, 0.42),
    ] {
        brilho(t, pt(x, y), s * r, s * r, 0x718ab9, 87. * luz, false);
        brilho(
            t,
            pt(x, y - 0.08),
            s * r * 0.9,
            s * r * 0.84,
            0xc6dffd,
            63. * luz,
            false,
        );
    }
    let miolo = pt(-0.14, -0.15);
    let borda = [
        (-0.84, -0.11),
        (-0.59, -0.7),
        (0.08, -0.79),
        (0.61, -0.63),
        (0.80, 0.02),
        (0.72, 0.43),
        (0.09, 0.79),
        (-0.44, 0.74),
        (-0.8, 0.35),
    ];
    for (i, (x, y)) in borda.into_iter().enumerate() {
        let a = pt(x, y);
        let b = pt(x * 0.75 - y * 0.15, y * 0.75 + x * 0.15);
        let cor = [0x8c94b5, 0xc6eaff, 0x7b84a5][i % 3];
        faceta(t, miolo, a, b, cor, 65. * luz);
        let joelho = entre(miolo, a, 0.63);
        let ponta = pt(x * 0.84 + y * 0.19, y * 0.84 - x * 0.19);
        risco(t, miolo, joelho, 0.68, 0xceeeff, 78. * luz);
        risco(t, joelho, ponta, 0.30, 0xc8eeff, 73. * luz);
        if i % 2 == 0 {
            brilho(
                t,
                pt(x * 1.11, y * 1.11),
                r * 0.044,
                r * 0.044,
                0xe5f8ff,
                137. * luz,
                true,
            );
        }
    }
    brilho(t, miolo, r * 0.42, r * 0.42, 0xe6fbff, 109. * luz, false);
}

pub(super) fn desenhar(t: &mut Tela, p: P, tipo: u8, idade: i32, escala: i32, giro: i32, u: i32) {
    let Some((tamanho, luz)) = medida(tipo, idade, escala) else {
        return;
    };
    let r = tamanho as f32 * 0.2175;
    if tipo == 1 {
        cristal(t, p, r, giro, u);
    } else {
        geada(t, p, r, luz);
    }
}

#[cfg(test)]
mod testes_giga_efeito {
    use super::medida;
    #[test]
    fn dimensoes_efe_272() {
        for tipo in [0, 2] {
            assert_eq!(medida(tipo, 0, 4096), None);
            assert_eq!(medida(tipo, 1, 4096), Some((63, 1.)));
            assert_eq!(medida(tipo, 18, 4096), Some((229, 1.)));
            assert_eq!(medida(tipo, 19, 4096), Some((234, 100. / 128.)));
            assert_eq!(medida(tipo, 22, 4096), Some((239, 25. / 128.)));
            assert_eq!(medida(tipo, 23, 4096), None);
        }
        // Devimon, 06base. Cristais na ordem de emissão.
        for (escala, inicio, fim) in [(2149, 20, 77), (2632, 25, 95), (2100, 20, 76)] {
            assert_eq!(medida(1, 1, escala), Some((inicio, 1.)));
            assert_eq!(medida(1, 22, escala), Some((fim, 1.)));
            assert_eq!(medida(1, 23, escala), None);
        }
    }
}
