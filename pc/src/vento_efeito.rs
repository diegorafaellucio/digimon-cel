//! Wind Cutter, EFE 269. Apresentação em coordenadas da arena.
//! As duas escalas recebem (35 * raio / 4096) * pixels por unidade.
use super::*;

const VOLTA: f32 = 2. * PI;
const PASSO: f32 = VOLTA / 4096.;
const CHAO: f32 = 0.6;
// A simulação da arena usa 3 pixels de tela para 1 lógico, 0,145 por unidade.
const PIXEL: f32 = 0.145 * 3.;

// TMD 1, q1..15. SLUS 80116CDC, seno de 1+trunc(899*(q-1)/14).
const ABERTURA: [i32; 15] = [
    6, 408, 805, 1195, 1573, 1942, 2286, 2608, 2905, 3174, 3416, 3621, 3791, 3925, 4022,
];
// Os oito clarões independem do anel. Conserva o arranjo XZ observado
// em 21base+ em relação ao pé, sem avançar o sorteio de combate.
const LUZES: [(i16, i16); 8] = [
    (4, 23),
    (98, 42),
    (-294, -46),
    (106, -39),
    (-7, -8),
    (123, 152),
    (162, -136),
    (-17, -99),
];

fn intensidade(restante: i32) -> f32 {
    // Índice 2 do TIM, vértices dos modelos 0, 2 e 3.
    match restante {
        6.. => 1.,
        3..=5 => 15. / 26.,
        1..=2 => 7. / 26.,
        _ => 0.,
    }
}

#[inline]
fn pulso(d: f32) -> f32 {
    let a = (1. - d.abs()).max(0.);
    a * a
}

// Projeção inversa de um anel sobre o plano XZ. A cota decorre do centro
// já projetado e do rolamento local. O centro oco não recebe tinta.
fn anel(
    t: &mut Tela,
    p: P,
    r: f32,
    banco: f32,
    intervalo: P,
    mut pixel: impl FnMut(f32, f32, f32, u32) -> u32,
) {
    if r < 1. || !r.is_finite() {
        return;
    }
    let raio = r * intervalo.1;
    let y_max = raio * (CHAO + banco.abs());
    let x0 = ((p.0 - raio) as i32).max(30);
    let x1 = ((p.0 + raio).ceil() as i32).min(1251);
    let y0 = ((p.1 - y_max) as i32).max(0);
    let y1 = ((p.1 + y_max).ceil() as i32).min(647);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let inv = 1. / r;
    let lim1 = intervalo.0 * intervalo.0;
    let lim2 = intervalo.1 * intervalo.1;
    for y in y0..y1 {
        let v = (y as f32 - p.1) * inv;
        for x in x0..x1 {
            let u = (x as f32 - p.0) * inv;
            let z = (v - u * banco) / CHAO;
            let d = u * u + z * z;
            if d < lim1 || d > lim2 {
                continue;
            }
            let rad = d.sqrt();
            let i = y as usize * W + x as usize;
            t.px[i] = pixel(u / rad, z / rad, rad, t.px[i]);
        }
    }
}

fn aros(t: &mut Tela, p: P, q: i32, escala: f32) {
    let s = ABERTURA[(q - 1) as usize] as f32 / 4096.;
    let r = 410. * escala * (30. / 35.) * s;
    if r < 2. {
        return;
    }
    let h = 84. * PIXEL * 0.8 * (1228 - (q - 1) * 1227 / 14) as f32 / 4096.;
    let a = ((r - 2.) / 34.).clamp(0., 1.);
    // U64 do TIM tem duas ondas esbranquiçadas em cada um dos dez
    // lados. Os dois filetes ficam entre 258, 369 e 410 de raio.
    anel(
        t,
        (p.0, p.1 - h * 0.58),
        r,
        0.,
        (0.48, 1.08),
        |x, z, rad, bg| {
            let c2 = x * x - z * z;
            let s2 = 2. * x * z;
            let c4 = c2 * c2 - s2 * s2;
            let s4 = 2. * s2 * c2;
            let c8 = c4 * c4 - s4 * s4;
            let s8 = 2. * s4 * c4;
            let c10 = c8 * c2 - s8 * s2;
            let s10 = s8 * c2 + c8 * s2;
            let onda = s10 * c10 * 2.;
            let d = rad + 0.016 * (1. - c10);
            let b0 = d - 0.777 - 0.050 * onda;
            let b1 = d - 0.937 + 0.018 * onda;
            let curva = pulso(b0 / 0.135) + pulso(b1 / 0.082);
            let fio = pulso(b0 / 0.037) + pulso(b1 / 0.023);
            let frente = 0.80 + 0.2 * z;
            let faixa = curva * (114. + 23. * s10) + fio * 151.;
            let cor = lerp(0x80d1df, 0xfffcf3, (248. * curva.min(1.)) as u32);
            lerp(bg, cor, (a * frente * faixa).min(250.) as u32)
        },
    );
}

/// Ponto dos pés na origem do efeito, inclusive se o ator já se moveu.
/// q vem do efeito principal. O anel termina no 15, as luzes no 27.
pub(super) fn carga(t: &mut Tela, p: P, q: i32, escala: f32) {
    if !(1..=27).contains(&q) || !(escala > 0.) {
        return;
    }
    if q <= 15 {
        aros(t, p, q, escala)
    }
    let k = escala * (4096. / (230. * 35.));
    for (i, &(x, z)) in LUZES.iter().enumerate() {
        let idade = q - i as i32;
        if !(1..=20).contains(&idade) {
            continue;
        }
        let a = (128 - (idade - 1) * 128 / 19) as f32;
        let o = (
            p.0 + x as f32 * k,
            p.1 + CHAO * z as f32 * k - 20. * 0.8 * PIXEL * idade as f32,
        );
        brilho(t, o, 8., 8., 0xd4f5ff, a, false);
        brilho(t, o, 2.1, 2.5, 0xffffff, a * 1.85, true);
    }
}

// Coordenada angular no decágono, em décimos de volta. Aproximação
// polinomial de atan até pi/4 para não fazer uma atan2 por pixel.
#[inline]
fn setor(x: f32, y: f32) -> f32 {
    let a = x.abs();
    let b = y.abs();
    let u = a.min(b) / a.max(b);
    let u2 = u * u;
    let mut v = (10. / VOLTA)
        * u
        * (0.999866 + u2 * (-0.3302995 + u2 * (0.180141 + u2 * (-0.085133 + 0.0208351 * u2))));
    if a < b {
        v = 2.5 - v;
    }
    if x < 0. {
        v = 5. - v;
    }
    if y < 0. {
        -v
    } else {
        v
    }
}

// U32, U96 e U128 são a mesma lâmina. A ponta oblíqua se prolonga até
// o raio 200, o recorte cava a concavidade e o filete interno une os 10 gumes.
fn gume(u: f32, d: f32, aa: f32, luz: f32, bg: u32) -> u32 {
    let limite = 0.774 + 0.258 * u - 0.021 * (u * (1. - u) * 4.);
    let entalhe = 0.738 + ((u - 0.660).max(0.) * 1.19).sqrt() * 0.55;
    let b = (limite - d).min((d - entalhe).max(0.751 - d));
    let corte = (b * aa + 0.5).clamp(0., 1.);
    let dentro = ((d - 0.642) * aa + 0.5).clamp(0., 1.);
    let nervo = pulso((d - 0.678) / 0.040);
    let ponta = pulso((limite - d) / 0.099) * corte;
    let pulso_ext = pulso((d - 0.794) / 0.223);
    let fundo = lerp(bg, 0x77d7ed, (luz * 61. * pulso_ext) as u32);
    let cor = lerp(
        0x83ddec,
        0xffffff,
        ((nervo + ponta + u * 0.4 + 0.13) * 256.).min(256.) as u32,
    );
    let a = dentro * corte * (175. + (d - 0.6) * 122. + nervo * 104. + ponta * 132.);
    let lamina = lerp(fundo, cor, (luz * a).min(256.) as u32);
    let filo = pulso((d - 0.959 + 0.074 * u) / 0.021) * u * (1. - u) * 4.;
    let interno = pulso((d - 0.614 + 0.031 * u) / 0.018) * u * (1. - u) * 4.;
    lerp(lamina, 0xf7ffff, (luz * 208. * (filo + interno)) as u32)
}

/// Centro projetado do filho. Idade 1 no disparo, em q14. Giro é a
/// inclinação bruta (+44), nunca o rumo de mira. Restante 10 durante o voo.
pub(super) fn desenhar(
    t: &mut Tela,
    p: P,
    antes: P,
    idade: i32,
    escala: f32,
    giro: i32,
    restante: i32,
) {
    let a = intensidade(restante);
    if idade < 1 || a == 0. || !(escala > 0.) {
        return;
    }
    let r = 200. * escala;
    let fase = (idade as f32 * 100.) * PASSO;
    let banco = (giro as f32 * PASSO).sin() * 0.8;
    let aa = (0.47 * r).max(20.);
    // Filetes curtos no sentido do deslocamento. A esteira acompanha
    // os centros medidos e deixa de alongar quando o giro desacelera.
    if idade > 1 {
        for (x, z) in [(0.12, 0.765), (-0.73, -0.21), (0.08, -0.729)] {
            let o = (p.0 + r * x, p.1 + r * (z * CHAO + banco * x));
            let fim = (o.0 + (antes.0 - p.0) * 1.15, o.1 + (antes.1 - p.1) * 1.15);
            risco(t, o, fim, 1.15, 0xdafbff, a * 58.);
        }
    }
    anel(t, p, r, banco, (0.53, 1.055), |x, z, d, bg| {
        let f = fase * (10. / VOLTA) - setor(x, z);
        let u = f - f.floor();
        gume(u, d + 0.09 * u * (1. - u), aa, a * (0.88 + 0.12 * z), bg)
    });
    for i in 0..10 {
        let phi = fase + (i as f32 - 0.88) * (VOLTA / 10.);
        let (z, x) = phi.sin_cos();
        let o = (
            p.0 + x * r * 0.987,
            p.1 + r * 0.987 * (z * CHAO + banco * x),
        );
        brilho(t, o, 8., 7., 0xe1faff, 141. * a, false);
        if i % 2 == 0 {
            let mut de = o;
            for j in 1..=13 {
                let f = j as f32 / 13.;
                let d = r * (0.987 - 0.051 * f);
                let (sn, cs) = (phi - 0.67 * f).sin_cos();
                let ate = (p.0 + d * cs, p.1 + d * (sn * CHAO + banco * cs));
                risco(t, de, ate, (1. - f) * 0.92, 0xf4ffff, a * (1. - f) * 104.);
                de = ate;
            }
        }
    }
}

#[cfg(test)]
mod medidas {
    use super::*;
    #[test]
    fn vento_projecao_angular() {
        for i in -2047..2048 {
            let (s, c) = (i as f32 * PASSO).sin_cos();
            assert!((setor(c, s) - i as f32 * (10. / 4096.)).abs() < 0.0001);
        }
    }

    #[test]
    fn vento_carga_e_paletas() {
        assert_eq!((ABERTURA[0], ABERTURA[7], ABERTURA[14]), (6, 2608, 4022));
        assert!(ABERTURA.windows(2).all(|d| d[0] < d[1]));
        assert_eq!(intensidade(10), 1.);
        assert_eq!(intensidade(6), 1.);
        assert_eq!(intensidade(5), 15. / 26.);
        assert_eq!(intensidade(3), 15. / 26.);
        assert_eq!(intensidade(2), 7. / 26.);
        assert_eq!(intensidade(1), 7. / 26.);
        assert_eq!(intensidade(0), 0.);
    }
}
