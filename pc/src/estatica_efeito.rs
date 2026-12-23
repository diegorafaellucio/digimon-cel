//! Static Elect, EFE 268. Desenho puro das peças, da descarga e dos arcos.
//! O chamador fornece pontos já projetados na arena de 1280 por 720.
use super::*;

const S: f32 = 0.145 * 3.0;
const ANG: f32 = std::f32::consts::TAU / 4096.0;

#[inline]
fn tinta(pix: &mut u32, d: f32, forca: f32, carga: bool) {
    let (azul, ciano) = if carga {
        (0x2253ab, 0x59dfef)
    } else {
        (0x1829ef, 0x00bfff)
    };

    let base = lerp(azul, ciano, (246. * (2.3 - d).clamp(0., 1.)) as u32);
    let cor = lerp(base, 0xe5ffff, (252. * (1.05 - d).clamp(0., 1.)) as u32);
    let k = if d > 1.2 {
        (3.7 - d).powi(2) * 0.11
    } else {
        (1.9 - d).min(1.)
    };
    *pix = lerp(*pix, cor, (forca * k) as u32);
}
// Distância ao traço projetado. O centro claro e o halo compartilham
// a mesma cobertura, inclusive onde o arco está quase de perfil.
fn fio(t: &mut Tela, a: P, b: P, r: f32, forca: f32, carga: bool) {
    if forca <= 0. || !a.0.is_finite() || !a.1.is_finite() || !b.0.is_finite() || !b.1.is_finite() {
        return;
    }
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let inv = 1. / (dx * dx + dy * dy).max(0.001);
    let borda = r * 3.7;
    let x0 = ((a.0.min(b.0) - borda) as i32).max(30);
    let x1 = ((a.0.max(b.0) + borda).ceil() as i32).min(1251);
    for y in ((a.1.min(b.1) - borda) as i32).max(0)..((a.1.max(b.1) + borda).ceil() as i32).min(647)
    {
        let v = y as f32 + 0.5 - a.1;
        for x in x0..x1 {
            let u = x as f32 + 0.5 - a.0;
            let h = ((u * dx + v * dy) * inv).clamp(0., 1.);
            let dd = (u - h * dx).powi(2) + (v - h * dy).powi(2);
            if dd >= borda * borda {
                continue;
            }
            let d = dd.sqrt() / r;
            let pix = &mut t.px[y as usize * W + x as usize];
            tinta(pix, d, forca, carga);
        }
    }
}

// SLUS 80123370, tamanhos totais. Há três sequências de quatro sprites
// em ETCDAT/DEFEFF.TIM, U=128/192 V=128 e U=128 V=144, CLUT 7A8C.
const PECAS: [(u16, u16); 9] = [
    (120, 80),
    (120, 80),
    (200, 80),
    (200, 150),
    (200, 150),
    (250, 100),
    (100, 100),
    (100, 100),
    (200, 100),
];
// Linhas centrais das faíscas reconstituídas nas coordenadas locais da textura.
// O ponto (255,255) separa os trechos desconexos.
const LACUNA: (u8, u8) = (255, 255);
const PERFIS: [&[(u8, u8)]; 12] = [
    &[(0, 14), (2, 10), (7, 10), (9, 6)],
    &[(1, 12), (6, 10), (5, 6), (10, 3), (14, 4)],
    &[(4, 7), (7, 3), (12, 5), (14, 9), (12, 13)],
    &[(7, 14), (9, 12), (14, 14), (15, 8), (11, 4)],
    &[(4, 15), (7, 10), (5, 5), LACUNA, (7, 10), (9, 8), (9, 6)],
    &[
        (3, 2),
        (7, 7),
        (8, 9),
        (6, 13),
        LACUNA,
        (8, 9),
        (12, 5),
        (13, 1),
    ],
    &[
        (2, 8),
        (0, 5),
        (2, 2),
        (5, 6),
        LACUNA,
        (7, 9),
        (12, 6),
        (11, 3),
        (7, 0),
    ],
    &[
        (6, 12),
        (4, 7),
        (7, 0),
        (11, 2),
        LACUNA,
        (5, 3),
        (3, 5),
        (1, 4),
    ],
    &[(1, 1), (4, 1), (7, 4), (10, 5)],
    &[(5, 4), (8, 2), (11, 4), (17, 1), (21, 2), (23, 1)],
    &[(11, 3), (17, 2), (21, 0), (24, 2), (25, 5)],
    &[(14, 2), (17, 2), (21, 4), (24, 2), (25, 5)],
];

/// Uma vez por vaga viva da API 1B. P segue a junta do ator. Idade 1..12,
/// tipo 0..8 recalculado pelo chamador nas idades 1, 5 e 9.
pub(super) fn carga(t: &mut Tela, p: P, idade: i32, tipo: i32) {
    let Some(&(w, h)) = PECAS.get(tipo as usize) else {
        return;
    };
    if !(1..=12).contains(&idade) {
        return;
    }
    let grupo = tipo as usize % 3;
    let fase = (12 - idade) as usize % 4;
    let pontos = PERFIS[4 * grupo + fase];
    let (sw, sh) = if grupo == 2 { (32., 8.) } else { (16., 16.) };
    let ponto = |(x, y): (u8, u8)| {
        (
            p.0 + ((x as f32 + 0.5) / sw - 0.5) * w as f32 * S,
            p.1 + ((y as f32 + 0.5) / sh - 0.5) * h as f32 * S,
        )
    };
    let r = 0.68 + w as f32 * 0.0035;
    for par in pontos.windows(2) {
        if !par.contains(&LACUNA) {
            fio(t, ponto(par[0]), ponto(par[1]), r, 202., true);
        }
    }
}

// Captura 07ion+, RAM +21C, +10/+14 das nove vagas de 32 bytes.
// Ângulos independentes do rumo da técnica. Não sorteamos no desenho.
const RAIOS: [(i32, i32); 9] = [
    (262, 2751),
    (231, 4410),
    (262, 2106),
    (-656, 2425),
    (121, 5548),
    (-1147, 378),
    (-702, 3429),
    (-415, 5499),
    (414, 7624),
];

// EFE +15D4. Linha média YZ dos quadriláteros nos modelos de ramificação.
// 1..4 constroem a haste, 5..7 a fazem oscilar e 8..9 retiram a base.
// O décimo modelo não chega a ser exibido pela rotina +DE4.
const HASTES: [[P; 4]; 4] = [
    [
        (-103.5, 386.),
        (-490.5, 494.5),
        (-471., 892.5),
        (-817.5, 1075.5),
    ],
    [
        (-200., 346.),
        (-170.5, 745.5),
        (-479., 979.),
        (-865., 1035.),
    ],
    [
        (14., 399.5),
        (-234., 708.5),
        (-582., 894.5),
        (-462.5, 1274.),
    ],
    [
        (-262.5, 301.5),
        (-260., 693.5),
        (-496., 1031.),
        (-899.5, 1017.),
    ],
];
fn arco(t: &mut Tela, p: P, idade: i32, (pitch, yaw): (i32, i32)) {
    if !(1..=9).contains(&idade) {
        return;
    }
    let (sx, cx) = (pitch as f32 * ANG).sin_cos();
    let (sy, cy) = (yaw as f32 * ANG).sin_cos();
    let escala = S * 819. / 4096.;
    let projetar = |(y, z): P| {
        let x = z * sy;
        let z = z * cy;
        let (y, z) = (y * cx - z * sx, y * sx + z * cx);
        (p.0 + x * escala, p.1 + (y * 0.8 + z * 0.6) * escala)
    };
    let pontas = HASTES[(idade - 4).clamp(0, 3) as usize];
    let inicio = (idade - 7).max(0) as usize;
    let fim = idade.min(4) as usize;
    let mut a = if inicio == 0 {
        p
    } else {
        projetar(pontas[inicio - 1])
    };
    for (j, &ponta) in pontas.iter().enumerate().take(fim).skip(inicio) {
        let b = projetar(ponta);
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        // U=0 é a ponta acesa. U=16,32,48 são os três desvios da linha.
        let k = if j + 1 == fim {
            0
        } else if j == inicio {
            1
        } else if j + 2 == fim {
            2
        } else {
            3
        };
        let desvio = [
            [0., -0.11, 0.04],
            [-0.12, 0.09, 0.12],
            [0.04, -0.14, 0.08],
            [0., 0.13, -0.03],
        ][k];
        let parte = |s: f32, d: f32| (a.0 + x * s - y * d, a.1 + y * s + x * d);
        let pts = [
            a,
            parte(0.28, desvio[0]),
            parte(0.52, desvio[1]),
            parte(0.78, desvio[2]),
            b,
        ];
        let luz = if k == 0 { 198. } else { 155. };
        for tramo in pts.windows(2) {
            fio(t, tramo[0], tramo[1], 1.48, luz, false)
        }
        if k == 0 {
            let c = parte(0.82, 0.);
            brilho(t, c, 9., 9., 0x1c5cff, 145., false);
            brilho(t, c, 4., 4., 0x69efff, 230., false);
            brilho(t, c, 1.8, 1.8, 0xffffff, 230., true);
        }
        a = b;
    }
}

fn centro(t: &mut Tela, p: P, idade: i32) {
    // À idade 1, as duas metades U64 do núcleo e o halo U128 se unem.
    // Idades 2 e 3: quatro quartos U80 e U96, em rotações de 90 graus.
    if idade == 1 {
        let raio = S * 300. * 0.5;
        brilho(t, p, S * 250., S * 250., 0xc1e1ff, 94., false);
        brilho(t, p, raio, raio, 0x2d67ff, 154., false);
        brilho(t, p, raio * 0.76, raio * 0.76, 0x83f7ff, 180., false);
        brilho(t, p, raio * 0.50, raio * 0.50, 0xffffff, 195., false);
    } else if (2..=3).contains(&idade) {
        let r = 300. * S;
        // As quatro rotações compartilham o mesmo campo de distância.
        // Assim as emendas não acumulam luz sobre o contorno do alvo.
        let (r1, r2, e1, e2, luz) = if idade == 2 {
            (0.48 * r, 0.71 * r, 2.3, 1.4, 171.)
        } else {
            (0.72 * r, 0.93 * r, 1.6, 0.9, 106.)
        };
        let alcance = r2 + 4. * e2;
        let x0 = ((p.0 - alcance) as i32).max(30);
        let x1 = ((p.0 + alcance).ceil() as i32).min(1251);
        for y in ((p.1 - alcance) as i32).max(0)..((p.1 + alcance).ceil() as i32).min(647) {
            let dy = y as f32 + 0.5 - p.1;
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - p.0;
                let raio = (dx * dx + dy * dy).sqrt();
                let d1 = (raio - r1).abs() / e1;
                let d2 = (raio - r2).abs() / e2;
                if d1 < 3.7 {
                    tinta(&mut t.px[y as usize * W + x as usize], d1, luz, false);
                } else if d2 < 3.7 {
                    let teta = (if dx * dy > 0. { dx.abs() } else { dy.abs() }) / raio;
                    let pouco = if idade == 2 { 0.07 } else { 0.40 };
                    let intensidade =
                        ((teta - pouco) * 5.).clamp(0., 1.) * ((0.995 - teta) * 15.).clamp(0., 1.);
                    tinta(
                        &mut t.px[y as usize * W + x as usize],
                        d2,
                        luz * 0.84 * intensidade,
                        false,
                    );
                }
            }
        }
    }
}

/// Idade 1 no ciclo em que a API 59 devolve um contato, mesmo defendido.
/// P é a posição congelada da junta emissora. Último desenho na idade 11.
pub(super) fn impacto(t: &mut Tela, p: P, idade: i32) {
    if !(1..=11).contains(&idade) {
        return;
    }
    centro(t, p, idade);
    for (k, &rot) in RAIOS.iter().enumerate() {
        arco(t, p, idade - k as i32 / 3, rot)
    }
}
