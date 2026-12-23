//! Spinning Shot, EFE 265. Os três disparos deixam pegadas em XZ.
//! Renderização sem relógio próprio, contatos ou sorteios.
use super::*;

const S: f32 = 0.145 * 3.;
const ANG: f32 = 2. * PI / 4096.;
const BRANCO: u32 = 0xfffef9;
const PRATA: u32 = 0xd4f6ff;
const AZUL: u32 = 0x70c4e2;

// Tabelas do programa +0x0f72. A altura dos redemoinhos tem duas
// rampas curtas. O círculo no chão continua a pulsar entre elas.
const PULSO: [i32; 39] = [
    0, 0, 5037, 5160, 5283, 5406, 5529, 5652, 5774, 5897, 6020, 6143, 6266, 6389, 6512, 6634, 6757,
    6880, 6811, 6742, 6604, 6467, 6398, 6329, 6398, 6467, 6604, 6742, 6811, 6880, 6811, 6742, 6604,
    6467, 6192, 5916, 5504, 4953, 4265,
];
fn altura(q: i32) -> i32 {
    match q {
        3..=13 => (q - 2) * 4096 / 12,
        14..=32 => 4096,
        33..=38 => (39 - q) * 4096 / 7,
        _ => 0,
    }
}

fn roda(q: i32) -> bool {
    matches!(q,10..=14|18..=22|26..=30)
}

// TMD 3, 4 e 5. Os parâmetros de cor iniciais 128,90,40 são os das
// primitivas do efeito. A escala diminui a cada ciclo do filho.
fn rastro_tmd(idade: i32) -> Option<(i32, i32)> {
    match idade {
        1 => Some((4096, 128)),
        2 => Some((3891, 90)),
        3 => Some((3686, 90)),
        4 => Some((3481, 40)),
        5 => Some((3276, 40)),
        _ => None,
    }
}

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

// TMD 1 e U32. Duas linhas onduladas duplas entre os raios 258 e
// 410. A aresta entre os dois lados do relevo sobe 84*2048/4096.
fn solo(t: &mut Tela, p: P, s: f32) {
    if s <= 0. {
        return;
    }
    for (r, onda, h, forca) in [(315., 23., 21., 1.), (387., -9., 25., 0.76)] {
        for (largura, alfa, cor) in [
            (21., 28., 0x94e7ee),
            (9., 52., PRATA),
            (3.9, 133., 0xfff0db),
        ] {
            fita(t, 180, cor, |f| {
                let ang = 2. * PI * f;
                let (z, x) = ang.sin_cos();
                let lum = 0.67 + 0.33 * z;
                let raio = (r + onda * (ang * 20.).sin() - 6. * (1. - (ang * 10.).cos())) * s;
                let v = |d| eixo(p, x * (raio + d), z * (raio + d), -h);
                (v(-largura * s), v(largura * s), alfa * forca * lum)
            })
        }
    }
}

// TMD 0 e U0. O vento sobe em duas coroas de oito cristas. Cada uma
// tem uma velocidade própria e se alarga de 280 a 308 no topo.
fn coroa(t: &mut Tela, p: P, q: i32, escala: f32, h: f32, passo: i32) {
    if h <= 0. {
        return;
    }
    for i in 0..8 {
        let dir = PI * 0.25 * i as f32 - (q * passo) as f32 * ANG;
        let peso = if passo == 200 { 1. } else { 0.76 };
        for (largura, desvio, alfa, cor) in [
            (0.183, 0., 28., AZUL),
            (0.100, 0., 83., PRATA),
            (0.035, 0.036, 166., BRANCO),
            (0.025, -0.129, 78., PRATA),
        ] {
            fita(t, 16, cor, |f| {
                let y = -h * 257. * f;
                let r = escala * (280. + 28. * f);
                let fase = dir + 0.147 + 0.6 * f * f + desvio;
                let w = largura * (1. - f * f) * 0.96;
                let amostra = |g: f32| {
                    let (sn, cs) = g.sin_cos();
                    eixo(p, r * cs, r * sn, y)
                };
                let contraste = 0.67 + 0.33 * fase.sin();
                (
                    amostra(fase - w),
                    amostra(fase + w),
                    peso * alfa * contraste * (1. - 0.53 * f) * h.sqrt(),
                )
            });
        }
    }
}

// TMD 2. Tambor de doze faces em torno do osso 1. Duas caudas
// luminosas opostas se curvam sobre o cilindro. O eixo de giro
// também muda com o tempo, independentemente do rumo do atirador.
fn claroes(t: &mut Tela, p: P, q: i32, s: f32) {
    let (sy, cy) = ((q * 85) as f32 * ANG).sin_cos();
    let girar = |g: f32, z: f32| {
        let (sn, cs) = g.sin_cos();
        eixo(
            p,
            s * (340. * cs * cy + z * sy),
            s * (z * cy - 340. * cs * sy),
            s * 340. * sn,
        )
    };
    for i in 0..2 {
        let ang = i as f32 * PI + (q * 380) as f32 * ANG;
        for (l, offset, alfa, cor) in [
            (108., 0., 56., AZUL),
            (60., 0., 108., PRATA),
            (17., 2., 222., BRANCO),
            (8., 75., 128., PRATA),
            (5., -69., 99., PRATA),
        ] {
            fita(t, 26, cor, |f| {
                let fase = ang + 0.25 - 2.47 * f;
                let w = l * (1. - f) * ((f * 12.).min(1.)).sqrt();
                let o = offset * (1. - f * 0.63);
                (girar(fase, o - w), girar(fase, o + w), alfa * (1. - f * f))
            });
        }
        let o = girar(ang, 0.);
        brilho(t, o, 19., 17., PRATA, 132., false);
        brilho(t, o, 5., 5., BRANCO, 230., false);
    }
}

/// Os dois pontos já estão em pixels da arena. `piso` é a posição de
/// origem sem Y. `osso1` é o centro retornado por 20(1), com Y. Raio
/// é o da ficha em unidades do mundo. A idade começa em 1, a raiz cessa em 39.
pub(super) fn carga(t: &mut Tela, piso: P, osso1: P, q: i32, raio: i32) {
    if !(1..=38).contains(&q) || raio <= 0 {
        return;
    }
    let base = 4915 * raio / 330;
    let s = base as f32 / 4096.;
    let chao = (PULSO[q as usize] * base / 4915) as f32 / 4096.;
    let h = altura(q) as f32 / 4096.;
    solo(t, piso, chao);
    coroa(t, piso, q, s, h, 20);
    coroa(t, piso, q, s, h, 200);
    if roda(q) {
        claroes(t, osso1, q, (4096 * raio / 330) as f32 / 4096.);
    }
}

/// Uma cópia fixa por passo que não tocou o alvo. `p` é o centro XYZ
/// projetado com Y e `rumo` a orientação após a curva, em 4096 por volta.
/// Pintar as mais antigas primeiro.
pub(super) fn rastro(t: &mut Tela, p: P, rumo: i32, idade: i32) {
    let Some((esc, alfa)) = rastro_tmd(idade) else {
        return;
    };
    let s = esc as f32 / 4096.;
    let a = alfa as f32 / 128.;
    let (sn, cs) = (rumo as f32 * ANG).sin_cos();
    // A borda de ataque do recorte U64..103 é V31, lado local Z=-130.
    let pos = |x: f32, z: f32| eixo(p, s * (x * cs + z * sn), s * (z * cs - x * sn), 0.);
    for (largura, offset, forca, cor) in [
        (68., 20., 53., AZUL),
        (38., 4., 100., PRATA),
        (24., -10., 114., 0xe3ffff),
        (9., -22., 158., BRANCO),
        (4., 32., 77., BRANCO),
    ] {
        fita(t, 36, cor, |f| {
            let u = 2. * f - 1.;
            let v = 1. - u * u;
            let z = -94. + 203. * u * u + offset * v;
            let w = largura * v;
            (
                pos(200. * u, z - w),
                pos(200. * u, z + w),
                forca * a * v.sqrt(),
            )
        });
    }
    if idade == 1 {
        brilho(t, pos(0., -111.), 11., 9., BRANCO, 151., false);
    }
    for i in -6..=6 {
        let x = i as f32 * 25.;
        let z = -78. + 0.005 * x * x;
        let fim: f32 = z + if i % 3 == 0 {
            128.
        } else if i % 3 == 1 {
            83.
        } else {
            50.
        };
        risco(
            t,
            pos(x, z),
            pos(x * 1.08, fim.min(130.)),
            1.35,
            PRATA,
            37. * a,
        );
    }
}

#[cfg(test)]
mod medidas {
    use super::*;
    #[test]
    fn giro_carga_dos_tres_disparos() {
        assert_eq!(
            (
                altura(2),
                altura(3),
                altura(14),
                altura(33),
                altura(38),
                altura(39)
            ),
            (0, 341, 4096, 3510, 585, 0)
        );
        let a = (1..=39).filter(|&q| roda(q)).collect::<Vec<_>>();
        assert_eq!(
            a,
            [10, 11, 12, 13, 14, 18, 19, 20, 21, 22, 26, 27, 28, 29, 30]
        );
        let greymon = 4915 * 230 / 330;
        assert_eq!(greymon, 3425);
        assert_eq!(
            [2usize, 17, 23, 29, 38].map(|q| PULSO[q] * greymon / 4915),
            [3510, 4794, 4410, 4794, 2972]
        );
    }
    #[test]
    fn giro_cinco_quadros_por_copia() {
        assert_eq!(rastro_tmd(1), Some((4096, 128)));
        assert_eq!(rastro_tmd(3), Some((3686, 90)));
        assert_eq!(rastro_tmd(5), Some((3276, 40)));
        assert_eq!(rastro_tmd(6), None);
        assert_eq!(rastro_tmd(0), None);
    }
}
