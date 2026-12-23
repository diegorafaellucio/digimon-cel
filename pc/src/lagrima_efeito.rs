//! Tear Drop, EFE 279. Desenho na projeção da arena, Y do mundo positivo para baixo.
//! A raiz, a crista, a lágrima e os respingos têm movimentos independentes.
use super::*;
const S: f32 = 0.145 * 3.;
const ANG: f32 = 2. * PI / 4096.;

fn interpolar(i: i32, inicio: i32, fim: i32, x: i32, y: i32) -> i32 {
    x + (i.clamp(inicio, fim) - inicio) * (y - x) / (fim - inicio)
}

#[inline]
fn brilho_tim(u: usize, v: usize) -> f32 {
    let indice = ((TIM[v * 112 + (u >> 1)] >> ((u & 1) * 4)) & 15) as usize;
    if (96..128).contains(&u) {
        (COR[indice + 16] & 255) as f32 / 132.
    } else {
        (COR[indice] & 255) as f32 / 255.
    }
}

// Filtragem da luz antes de compor. A entrada nula do TIM é transparente.
// O realce frio preserva a borda azul mesmo nos cenários claros.
#[inline]
fn pintar(px: &mut u32, u: f32, v: f32, opacidade: f32) {
    let (iu, iv) = (u as usize, v as usize);
    let (fu, fv) = (u - iu as f32, v - iv as f32);
    let u1 = (iu + 1).min(223);
    let v1 = (iv + 1).min(31);
    let cima = brilho_tim(iu, iv) * (1. - fu) + brilho_tim(u1, iv) * fu;
    let baixo = brilho_tim(iu, v1) * (1. - fu) + brilho_tim(u1, v1) * fu;
    let luz = cima * (1. - fv) + baixo * fv;
    if luz < 0.025 {
        return;
    }
    let luz = (luz * 1.12).min(1.);
    let a = (luz * 4.).min(1.) * opacidade;
    let cor = if luz < 0.56 {
        lerp(0x08245d, 0x0475ad, (luz * 455.) as u32)
    } else if luz < 0.8 {
        lerp(0x0475ad, 0x59e6fa, ((luz - 0.56) * 1060.) as u32)
    } else {
        lerp(0x59e6fa, 0xfaffff, ((luz - 0.8) * 1280.) as u32)
    };
    if (u < 8. && v >= 16.) || u >= 96. {
        // Nos aros e na espuma a luz é aditiva. Misturar parte do matiz
        // permite ler as faixas transparentes também sobre o gramado.
        let f = if u >= 128. { 0.88 } else { 0.68 };
        let ganho = (luz * f * 256.) as u32;
        let soma = |k: u32| ((*px >> k & 255) + ((cor >> k & 255) * ganho >> 8)).min(255);
        let iluminado = soma(16) << 16 | soma(8) << 8 | soma(0);
        let base = lerp(*px, iluminado, a.min(256.) as u32);
        *px = lerp(
            base,
            cor,
            (a * luz * if u >= 128. { 0.62 } else { 0.79 }) as u32,
        );
    } else {
        *px = lerp(*px, cor, a.min(256.) as u32);
    }
}

type T = [f32; 4];
fn painel(t: &mut Tela, a: T, b: T, c: T, alpha: f32) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (ex, ey) = (c[0] - a[0], c[1] - a[1]);
    let area = dx * ey - dy * ex;
    if area.abs() < 0.01 {
        return;
    }
    let limite = |i: usize, max: usize| {
        let baixo = a[i].min(b[i]).min(c[i]).max(0.) as usize;
        let alto = a[i].max(b[i]).max(c[i]).ceil().min(max as f32) as usize;
        baixo..alto
    };
    let (xs, ys) = (limite(0, W), limite(1, H));
    if xs.is_empty() || ys.is_empty() {
        return;
    }
    for y in ys {
        let py = y as f32 + 0.5 - a[1];
        for x in xs.clone() {
            let px = x as f32 + 0.5 - a[0];
            let f = (px * ey - py * ex) / area;
            let g = (dx * py - dy * px) / area;
            if f < 0. || g < 0. || f + g > 1. {
                continue;
            }
            let amostra = |i: usize| a[i] + f * (b[i] - a[i]) + g * (c[i] - a[i]);
            pintar(
                &mut t.px[y * W + x],
                amostra(2).clamp(0., 223.),
                amostra(3).clamp(0., 31.),
                alpha,
            );
        }
    }
}

fn projetar(
    t: &mut Tela,
    p: P,
    rumo: i32,
    forma: &[[i16; 3]],
    faces: &[[[u8; 3]; 4]],
    escala: [i32; 2],
    alpha: f32,
) {
    if escala[0] <= 0 {
        return;
    }
    let (s, c) = ((rumo & 4095) as f32 * ANG).sin_cos();
    let xz = escala[0] as f32 * S / 4096.;
    let h = escala[1] as f32 * S / 4096.;
    let mut vertices = [(0., 0.); 24];
    for (p2, xyz) in vertices.iter_mut().zip(forma) {
        let [x, y, z] = xyz.map(f32::from);
        *p2 = (
            p.0 + xz * (c * x + s * z),
            p.1 + xz * 0.6 * (c * z - s * x) + h * 0.8 * y,
        );
    }
    for face in faces {
        let [a, b, c, d] = face.map(|[k, u, v]| {
            let (x, y) = vertices[k as usize];
            [x, y, u as f32, v as f32]
        });
        painel(t, a, b, c, alpha);
        painel(t, d, c, b, alpha);
    }
}

/// anel=false, aro que acompanha a raiz q1..14, rumo de q1.
/// anel=true, crista de q5..10 e expansão q11..26, rumo de q5.
/// A segunda posição congela em q11. Ambas ficam acima do alvo.
pub(super) fn fonte(t: &mut Tela, p: P, rumo: i32, q: i32, anel: bool) {
    match (anel, q) {
        (false, 1..=14) => {
            let k = interpolar(q, 1, 14, 3200, 0);
            projetar(t, p, rumo, &FORMA0, &PAINEIS0, [k, 4096], 196.);
        }
        (true, 5..=10) => {
            let k = interpolar(q - 4, 1, 9, 512, 4096);
            let h = interpolar(q - 4, 1, 10, 0, 4096);
            projetar(t, p, rumo, &FORMA2, &PAINEIS2, [k, h], 158.);
            projetar(t, p, rumo, &FORMA1, &PAINEIS1, [k, h], 228.);
        }
        (true, 11..=26) => {
            let k = interpolar(q - 10, 1, 16, 0, 8000);
            projetar(t, p, rumo, &FORMA0, &PAINEIS0, [k, 4096], 158.);
        }
        _ => (),
    }
}

// API 18. Os quadros de 16×16, 16×32 e 32×32 compartilham a escala
// do texel, não o comprimento de uma face. O pivô fica no bojo da lágrima.
fn figura(t: &mut Tela, p: P, u: i32, tamanho: i32, alfa: f32) {
    let (w, h, cy) = match u {
        0 => (16, 16, 8),
        16 => (16, 32, 24),
        _ => (32, 32, 16),
    };
    let k = S * tamanho as f32 / 32.;
    if k <= 0. || alfa < 1. {
        return;
    }
    let (esq, topo) = (p.0 - k * (w / 2) as f32, p.1 - k * cy as f32);
    let fim = (esq + k * w as f32).ceil().min(W as f32) as usize;
    let pe = (topo + k * h as f32).ceil().min(H as f32) as usize;
    let inv = 1. / k;
    for y in topo.max(0.) as usize..pe {
        let v = ((y as f32 + 0.5 - topo) * inv - 0.5).clamp(0., (h - 1) as f32);
        for x in esq.max(0.) as usize..fim {
            let a = ((x as f32 + 0.5 - esq) * inv - 0.5).clamp(0., (w - 1) as f32);
            pintar(&mut t.px[y * W + x], u as f32 + a, v, alfa);
        }
    }
}

/// Idade da gota começa em 1 no q5. Fase é o byte +1C do filho.
/// Fases 2 a 6 no ponto do impacto, incluindo defesa e piso.
pub(super) fn gota(t: &mut Tela, p: P, idade: i32, fase: i32) {
    if idade < 1 {
        return;
    }
    match fase {
        0 | 1 if idade <= 16 => {
            let k = interpolar(idade, 1, 20, 10, 300);
            let luz = interpolar(idade, 1, 20, 10, 128);
            figura(t, p, 0, k, 2. * luz as f32);
        }
        0 | 1 => figura(t, p, 16, 300, 256.),
        2..=6 => {
            let k = interpolar(fase, 2, 7, 256, 384);
            let u = match fase {
                2 | 3 => 128,
                4 | 5 => 160,
                _ => 192,
            };
            figura(t, p, u, k, 197.);
        }
        _ => (),
    }
}

/// Chamar uma vez por registro ativo de +188, após o primeiro passo.
pub(super) fn respingo(t: &mut Tela, p: P) {
    figura(t, p, 0, 64, 245.);
}

include!("lagrima_efeito.in");
