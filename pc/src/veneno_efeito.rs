//! Poison Powder. Textura de três fases reconstruída do TIM em EFE 288.
//! Uma chamada por partícula, sem sorteio, colisão ou mutação do jogo.
use super::*;
use std::sync::OnceLock;
const LADO: usize = 65; // 150 unidades × 0,145 × 3 ≈ 65,25 pixels
const CENTRO: i32 = LADO as i32 / 2;

// Amplitude azul em cinco bits, média 2x2 dos três quadros em U=0,32,64.
// A paleta é violeta com G=0. O contorno externo mistura-se ao fundo.
include!("veneno_efeito.in");

// Reconstrução suave do núcleo e dos grãos do pó. Pré-calcular uma vez
// evita refazer os cálculos de textura a cada uma das 33 emissões visíveis.
fn mapa(fase: usize) -> &'static [u32] {
    static ATLAS: OnceLock<Vec<u32>> = OnceLock::new();
    let todos = ATLAS.get_or_init(|| {
        let mut out = Vec::with_capacity(3 * LADO * LADO);
        for (f, textura) in PERFIL.iter().enumerate() {
            let amostra = |x: i32, y: i32| {
                if (0..16).contains(&x) && (0..16).contains(&y) {
                    textura[(x + y * 16) as usize] as f32 / 31.
                } else {
                    0.
                }
            };
            for y in 0..LADO {
                for x in 0..LADO {
                    let u = (x as f32 + 0.5) * 16. / LADO as f32 - 0.5;
                    let v = (y as f32 + 0.5) * 16. / LADO as f32 - 0.5;
                    let i = u.floor() as i32;
                    let j = v.floor() as i32;
                    let a = u - i as f32;
                    let b = v - j as f32;
                    let f0 = amostra(i, j) * (1. - a) + amostra(i + 1, j) * a;
                    let f1 = amostra(i, j + 1) * (1. - a) + amostra(i + 1, j + 1) * a;
                    let z = f0 * (1. - b) + f1 * b;
                    let r = ((u - 7.5).powi(2) + (v - 7.5).powi(2)) / 64.;
                    let borda = ((1.04 - r) * 3.5).clamp(0., 1.);
                    // Granulação espacial fixa na textura, sem gerador aleatório.
                    let poeira =
                        (((x * 41 + y * 127 + x * y * 73 + f * 47) % 101) as f32 - 50.) / 50.;
                    let valor = (z * (1. + 0.16 * poeira)).clamp(0., 1.);
                    let sombra = lerp(0x3b0047, 0x8600d0, (256. * valor) as u32);
                    let cor = lerp(sombra, 0xe98dff, (152. * valor.powi(4)) as u32);
                    let alfa = (176. * valor.powf(1.24) * borda) as u32;
                    out.push(cor | (alfa << 24));
                }
            }
        }
        out
    });
    &todos[fase * LADO * LADO..(fase + 1) * LADO * LADO]
}

/// p é a posição total já projetada (inclui altura). Idade começa em 1.
/// Luz = 100 nos primeiros 65 ciclos e perde 4 a cada ciclo a seguir.
pub(super) fn desenhar(t: &mut Tela, p: P, idade: i32, luz: i32) {
    if idade <= 0 || luz <= 0 || !p.0.is_finite() || !p.1.is_finite() {
        return;
    }
    let x0 = (p.0.round() as i32).saturating_sub(CENTRO);
    let y0 = (p.1.round() as i32).saturating_sub(CENTRO);
    let x1 = x0.saturating_add(LADO as i32).min(1251);
    let y1 = y0.saturating_add(LADO as i32).min(647);
    if x0 >= x1 || x1 <= 30 || y0 >= y1 || y1 <= 0 {
        return;
    }
    let m = mapa((idade % 3) as usize);
    let intensidade = luz.min(100) as u32;
    let inicio = x0.max(30);
    let n = (x1 - inicio) as usize;
    for y in y0.max(0)..y1 {
        let idx = y as usize * W + inicio as usize;
        let tex = (y - y0) as usize * LADO + (inicio - x0) as usize;
        for (pix, &c) in t.px[idx..idx + n].iter_mut().zip(&m[tex..tex + n]) {
            let a = (c >> 24) * intensidade / 100;
            if a > 0 {
                *pix = lerp(*pix, c & 0xffffff, a);
            }
        }
    }
}
