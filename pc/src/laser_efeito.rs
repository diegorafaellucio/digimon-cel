//! Heat Laser (#5). Dois clarões 0x602 no mesmo ponto, mesmo após o
//! contato. O script do EFE 261 não desenha linha entre os combatentes.
use super::*;

// SLUS 800AE9C4, 800AF030. Raio na câmera do controle de referência
// 05base+ (H=1511, Z=10040). Modulação por sen512(128 → 20) em Q12.
// Cada globo é atualizado no próprio ciclo em que foi emitido.
const RAIO: [u16; 34] = [
    24, 47, 70, 92, 113, 133, 151, 168, 184, 199, 214, 228, 242, 257, 272, 288, 305, 323, 343, 364,
    386, 408, 432, 460, 483, 506, 528, 549, 569, 587, 604, 620, 636, 650,
];
const LUZ: [i32; 34] = [
    4093, 4084, 4071, 4051, 4026, 3996, 3960, 3919, 3873, 3821, 3764, 3680, 3612, 3538, 3460, 3377,
    3289, 3197, 3101, 3000, 2896, 2787, 2675, 2519, 2399, 2275, 2148, 2018, 1886, 1751, 1613, 1474,
    1332, 1189,
];

// Perfil medido no eixo de SPOT256.TIM, quadrante U64 V192. Reconstruir
// uma função de distância mantém as quatro cópias espelhadas sem costura.
include!("laser_efeito.in");

pub(super) fn pulso(q: i32, origem: i32) -> (u16, [i32; 3]) {
    let idade = q - origem + 1;
    if !(1..=34).contains(&idade) {
        return (0, [0; 3]);
    }
    let i = (idade - 1) as usize;
    let (a, b) = if origem == 21 {
        ([47, 9, 5], [15, 2, 0])
    } else {
        ([61, 42, 17], [15, 15, 0])
    };
    (
        RAIO[i],
        std::array::from_fn(|k| (a[k] + (b[k] - a[k]) * idade / 35) * LUZ[i] >> 12),
    )
}

// Os dois globos são concêntricos. Pré-compor em função de d² poupa
// uma segunda passagem pela tela, inclusive durante a dissipação.
const N: usize = 1024;
fn paleta(q: i32) -> (f32, [(u32, u32); N + 1]) {
    let pulsos = [pulso(q, 21), pulso(q, 24)];
    let raio = pulsos[0].0.max(pulsos[1].0) as f32;
    let mut cores = [0u32; N + 1];
    for (r, c) in pulsos {
        if r == 0 {
            continue;
        }
        let escala = 63. * raio / r as f32 / (N as f32).sqrt();
        for (i, cor) in cores.iter_mut().enumerate() {
            let u = (i as f32).sqrt() * escala;
            if u >= 62. {
                break;
            }
            let j = u as usize;
            let a = PERFIL[j] as f32;
            let f = a + (PERFIL[j + 1] as f32 - a) * (u - j as f32);
            // Realçar a borda da luz em movimento, conservando a cor de
            // cada emissão. O destaque enfraquece com a própria luz.
            let borda = (1. - (u - 47.).abs() * 0.5).max(0.);
            let f = f / 20. + borda * borda * 0.88;
            let canal = |n: usize| (f * c[n] as f32).round() as u32;
            *cor += (canal(0) << 16) | (canal(1) << 8) | canal(2);
        }
    }
    (
        raio * 3.,
        cores.map(|c| (c, 256 - ((c >> 16) / 2).max((c >> 8) & 255).max(c & 255))),
    )
}

#[inline]
fn luz(c: u32, (extra, f): (u32, u32)) -> u32 {
    // Reservar contraste para as duas ondas. Soma saturada por canal.
    let rb = (((c & 0xff00ff) * f) >> 8) & 0xff00ff;
    let g = (((c & 0x00ff00) * f) >> 8) & 0x00ff00;
    let soma = (rb | g) + extra;
    // A soma de verdes / azuis permanece abaixo de 256 em todos
    // os 37 ciclos. Só o vermelho pode saturar.
    (soma & 65535) | ((soma >> 16).min(255) << 16)
}

/// P é o XYZ de emissão no ciclo 21, reprojetado com altura. q é o
/// ciclo da ação a 20 Hz. Uma chamada cobre as duas emissões (21,24).
pub(super) fn desenhar(t: &mut Tela, p: P, q: i32) {
    if !(21..=57).contains(&q) {
        return;
    }
    let (raio, cores) = paleta(q);
    let k = N as f32 / (raio * raio);
    if p.0 + raio <= 0. || p.0 - raio >= W as f32 {
        return;
    }
    let y0 = (p.1 - raio).floor().clamp(0., H as f32) as usize;
    let y1 = (p.1 + raio).ceil().clamp(0., H as f32) as usize;
    if y1 <= y0 {
        return;
    }
    // Agrupar tiras com a mesma cor facilita a mistura em paralelo.
    // As duas metades da linha usam a mesma tabela de intensidades.
    let mut bordas = [(0., (0u32, 0u32)); N + 1];
    let mut n = 0;
    for i in 0..N {
        if cores[i] != cores[i + 1] {
            bordas[n] = ((i + 1) as f32 / k, cores[i]);
            n += 1;
        }
    }
    let bordas = &bordas[..n];
    let centro = p.0 - 0.5;
    for y in y0..y1 {
        let dy = (y as f32 + 0.5 - p.1).powi(2);
        let linha = &mut t.px[y * W..][..W];
        let mut a = centro.ceil().clamp(0., W as f32) as usize;
        let mut b = a;
        for &(d, cor) in bordas {
            if d <= dy {
                continue;
            }
            let meio = (d - dy).sqrt();
            // Excluir ambas as extremidades do intervalo aberto. Manter
            // o mesmo arredondamento na metade direita e na esquerda.
            let l = ((centro as f64 - meio as f64).floor() + 1.).clamp(0., W as f64) as usize;
            let r = (centro as f64 + meio as f64).ceil().clamp(0., W as f64) as usize;
            for pixel in &mut linha[l..a] {
                *pixel = luz(*pixel, cor);
            }
            for pixel in &mut linha[b..r] {
                *pixel = luz(*pixel, cor);
            }
            a = l;
            b = r;
            if a == 0 && b == W {
                break;
            }
        }
    }
}
