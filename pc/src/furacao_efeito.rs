//! Hurricane, EFE 271. Desenho somente, sem interferência no combate.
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

// TMD 1. Quatro seções excêntricas entre a saia e a boca do funil.
const PERFIL: [[f32; 4]; 7] = [
    [0., 0., 0., 1050.],
    [75., 0., 0., 341.],
    [135., 41., 39., 154.],
    [415., 90., -5., 210.],
    [644., -19., 54., 296.],
    [884., 70., -45., 368.],
    [1148., 0., 0., 394.],
];
fn perfil(i: f32) -> [f32; 4] {
    let h = i.clamp(0., 6.);
    let j = (h as usize).min(5);
    let mut a = PERFIL[j];
    for (x, y) in a.iter_mut().zip(PERFIL[j + 1]) {
        *x += (y - *x) * (h - j as f32);
    }
    a
}
fn trig(k: i32) -> f32 {
    (k & 4095) as f32 * ANG
}
/// Posição projetada do pé congelado no q24. Rumo e escala do filho.
pub(super) fn desenhar(t: &mut Tela, p: P, idade: i32, rumo: i32, escala: [i32; 3]) {
    if !(1..=38).contains(&idade) || escala[0] <= 0 {
        return;
    }
    let h = escala[0] as f32 / 4096.;
    let v = escala[1] as f32 / 4096.;
    let (s, c) = trig(rumo).sin_cos();
    let ponto = |i: f32, a: f32| {
        let [y, x, z, r] = perfil(i);
        let (sa, ca) = a.sin_cos();
        eixo(
            p,
            (x * c + z * s + ca * r) * h,
            (z * c - x * s + sa * r) * h,
            -y * v,
        )
    };
    let fase = -trig(rumo);
    let forca = (h * 2.).min(1.);
    let carga = if (31..=35).contains(&idade) { 1.16 } else { 1. };
    for j in 0..6 {
        for k in 0..8 {
            let i = j as f32;
            let a = fase + k as f32 * PI / 4.;
            let b = a + PI / 4.;
            let luz = if j == 0 {
                8.
            } else {
                13. + 4. * (a + 0.4).cos()
            };
            faixa(
                t,
                [ponto(i, a), ponto(i, b), ponto(i + 1., b), ponto(i + 1., a)],
                0xcce2ef,
                luz * forca * carga,
            )
        }
    }
    // TIM U0..71: estrias diagonais de várias larguras, em camadas concêntricas.
    for j in 0..27 {
        let start = j as f32 * 0.25 - 0.58;
        let a = fase + j as f32 * 2.397;
        let esp = if j % 4 == 0 { 0.22 } else { 0.12 };
        let ganho = forca * carga * if j % 3 == 1 { 0.75 } else { 1. };
        for (w, cor, alfa) in [(1., 0xb4cedd, 42.), (0.25, 0xf7fcff, 111.)] {
            fita(t, if j < 11 { 18 } else { 12 }, cor, |u| {
                let k = start + u * 0.96;
                let b = a + u * if j <= 9 { 2.64 } else { 2.03 };
                let f = (u * PI).sin().max(0.);
                let a0 = k + esp * f;
                let o = if k < 0. || k > 6. { 0. } else { 1. };
                (
                    ponto(a0, b),
                    ponto(a0 - 2. * esp * w * f, b),
                    alfa * f * ganho * o,
                )
            });
        }
    }
}
/// TMD 0: anel que sobe e gira desde o início da ação.
pub(super) fn rajada(t: &mut Tela, p: P, origem: i32, idade: i32, rumo: i32) {
    if !(3..=30).contains(&origem) || origem % 3 != 0 || !(1..=30).contains(&idade) {
        return;
    }
    let b = trig(136 * idade + 68 * (origem + idade - 1));
    let p = eixo(p, 50. * b.sin(), 50. * b.cos(), -50. * idade as f32);
    let k = trig(256 + 768 * (idade - 1) / 29).sin() * if origem % 15 == 0 { 8000. } else { 6000. }
        / 4096.;
    let alfa = (0.25 + 0.75 * (idade as f32 / 9.).min(1.)) * (1. - (idade as f32 / 31.).powi(5));
    let giro = -trig(rumo - 888 * idade);
    for j in 0..3 {
        let a = giro + j as f32 * 2. * PI / 3.;
        for (w, cor, ganho) in [(1., 0xdeeaf6, 53.), (0.19, 0xfffefd, 146.)] {
            fita(t, 14, cor, |u| {
                let b = a + u * 1.89;
                let (s, c) = b.sin_cos();
                let point = |r: f32| eixo(p, c * r * k, s * r * k, 0.);
                let e = (u * PI).sin().max(0.);
                let r = 312. - 26. * u;
                (point(r), point(r - 45. * e * w), alfa * e * ganho)
            })
        }
    }
}
// Altura, ângulo e raio no primeiro passo em 07base+. Tabela cosmética fixa.
const POEIRA: [[i32; 3]; 13] = [
    [124, 213, 1066],
    [146, 2453, 1193],
    [256, 1329, 1007],
    [86, 2258, 973],
    [225, 1577, 860],
    [232, 230, 1508],
    [263, 3319, 1464],
    [403, 486, 1680],
    [333, 1842, 1567],
    [41, 1414, 1466],
    [396, 1383, 1142],
    [269, 964, 937],
    [128, 485, 1597],
];
pub(super) fn poeira(t: &mut Tela, p: P, origem: i32, idade: i32) {
    if !(16..=64).contains(&origem) || origem % 4 != 0 || !(1..=20).contains(&idade) {
        return;
    }
    let [y, b, r] = POEIRA[(origem / 4 - 4) as usize];
    let passo = idade - 1;
    let ponto = |u: f32| {
        let (s, c) = trig(b + 100 * passo - (u * 52.) as i32).sin_cos();
        let raio = (r - 75 * passo) as f32 + 38. * u;
        eixo(p, c * raio, s * raio, -(y + 30 * passo) as f32 + u * 15.)
    };
    let alfa = (64. + (idade - 1) as f32 * 192. / 19.).min(256. - (idade - 1) as f32 * 192. / 19.);
    let a = ponto(0.);
    brilho(t, a, 18., 13., 0xddefff, alfa * 0.81, false);
    brilho(t, a, 4., 3., 0xf7fcff, alfa * 1.55, true);
    fita(t, 5, 0xffffff, |u| {
        let (x, y) = ponto(u);
        ((x, y - 1.), (x, y + 1.), alfa * (1. - u))
    })
}
