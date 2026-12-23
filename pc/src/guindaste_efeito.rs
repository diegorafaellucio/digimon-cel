//! Pinça, carretel, elos alternados e estrelas do Power Crane (24).
//! O relevo usa os triângulos do EFE e a mesma projeção do chão da arena.
//! Desenhar com profundidade local e quatro amostras por pixel, inclusive no contorno.
use super::*;

fn amostra(u: usize, v: usize, p: usize) -> u32 {
    let b = TIM[v.min(31) * 80 + u.min(159) / 2];
    PALETAS[p][((b >> (4 * (u & 1))) & 15) as usize]
}
fn textura(u: f32, v: f32, p: usize) -> u32 {
    let (x, y) = (u as usize, v as usize);
    let (fu, fv) = (
        (u.fract().abs() * 256.) as u32,
        (v.fract().abs() * 256.) as u32,
    );
    let linha = |j| lerp(amostra(x, j, p), amostra(x + 1, j, p), fu);
    lerp(linha(y), linha(y + 1), fv)
}

type Vetor = [f32; 3];
#[derive(Clone, Copy, Default)]
struct No {
    p: Vetor,
    mundo: Vetor,
}
struct Peca {
    id: usize,
    nos: [No; 106],
}

fn ang(a: i32) -> (f32, f32) {
    (a as f32 * (std::f32::consts::TAU / 4096.)).sin_cos()
}
fn peca(
    id: usize,
    [x, y, z]: [i32; 3],
    yaw: i32,
    giro: i32,
    tela: &impl Fn([i32; 3]) -> P,
) -> Peca {
    let (sy, cy) = ang(yaw);
    let (sr, cr) = ang(giro);
    let (r, s) = if id == 2 {
        (2867. / 4096., 5529. / 4096.)
    } else {
        (2., 2.)
    };
    let mut nos = [No::default(); 106];
    for (i, v) in VERTICES.iter().enumerate() {
        let [u, h, w] = v.map(f32::from);
        let a = r * (u * cr - h * sr);
        let b = r * (u * sr + h * cr);
        let [xx, yy, zz] = [
            x as f32 + a * cy + w * s * sy,
            y as f32 + b,
            z as f32 + w * s * cy - a * sy,
        ];
        let (px, py) = tela([xx.round() as i32, yy.round() as i32, zz.round() as i32]);
        nos[i] = No {
            p: [px * 2., py * 2., zz * 0.8 - yy * 0.6],
            mundo: [xx, yy, zz],
        };
    }
    Peca { id, nos }
}

fn luz([a, b, c]: [No; 3]) -> f32 {
    let sub = |q: No| std::array::from_fn(|i| q.mundo[i] - a.mundo[i]);
    let [x, y, z] = sub(b);
    let [u, v, w] = sub(c);
    let (nx, ny, nz) = (y * w - z * v, z * u - x * w, x * v - y * u);
    let d = (nx * nx + ny * ny + nz * nz).sqrt().max(0.001);
    let frente = if nz * 0.8 - ny * 0.6 >= 0. { 1. } else { -1. };
    (-0.55 * nx - 0.76 * ny + 0.34 * nz) * frente / d
}

fn metal(c: u32, n: f32, p: usize) -> u32 {
    let dourado = p == 2 && ((c >> 16) & 255) > (c & 255) + 12;
    let base = if dourado {
        lerp(c, 0xff9e20, 120)
    } else {
        lerp(c, 0xd6edff, 44)
    };
    match n {
        a if a < -0.15 => lerp(base, if dourado { 0x582532 } else { 0x223259 }, 126),
        a if a < 0.25 => lerp(base, if dourado { 0xad4509 } else { 0x495780 }, 64),
        a if a > 0.78 => lerp(base, 0xfffde6, 148),
        _ => lerp(base, if dourado { 0xffcd37 } else { 0xf1fbff }, 61),
    }
}

struct Pintura {
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    z: Vec<f32>,
    rgb: Vec<u32>,
}
impl Pintura {
    fn face(&mut self, nos: [No; 3], uv: [[u8; 2]; 3], pal: usize) {
        let [a, b, c] = nos.map(|n| n.p);
        let (u, v, w, h) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
        let area = u * h - v * w;
        if area.abs() < 0.01 {
            return;
        }
        let n = luz(nos);
        let faixa = |i: usize, orig: i32, lim: usize| {
            let ini = a[i].min(b[i]).min(c[i]).floor() as i32 - orig;
            let fim = a[i].max(b[i]).max(c[i]).ceil() as i32 - orig;
            ini.max(0)..fim.min(lim as i32)
        };
        let xs = faixa(0, self.x, self.w);
        for y in faixa(1, self.y, self.h) {
            let dy = (y + self.y) as f32 + 0.5 - a[1];
            for x in xs.clone() {
                let dx = (x + self.x) as f32 + 0.5 - a[0];
                let (j, k) = ((dx * h - dy * w) / area, (dy * u - dx * v) / area);
                let i = 1. - j - k;
                if i.min(j).min(k) < -0.0001 {
                    continue;
                }
                let q = y as usize * self.w + x as usize;
                let prof = a[2] * i + b[2] * j + c[2] * k;
                if prof <= self.z[q] {
                    continue;
                }
                let tex =
                    |d: usize| i * uv[0][d] as f32 + j * uv[1][d] as f32 + k * uv[2][d] as f32;
                let cor = textura(tex(0), tex(1), pal);
                if cor == 0 {
                    continue;
                }
                self.z[q] = prof;
                self.rgb[q] = metal(cor, n, pal);
            }
        }
    }
    fn aplicar(self, t: &mut Tela) {
        let w = self.w;
        for y in (0..self.h).step_by(2) {
            for x in (0..w).step_by(2) {
                let q = y * w + x;
                let dest = ((y + self.y as usize) / 2) * W + (x + self.x as usize) / 2;
                let fundo = t.px[dest];
                let tinta = |i: usize| {
                    if self.rgb[i] != 0 {
                        return self.rgb[i];
                    }
                    if x >= 2
                        && x + 4 <= w
                        && y >= 2
                        && y + 4 <= self.h
                        && [
                            i - 2,
                            i + 2,
                            i - 2 * w,
                            i + 2 * w,
                            i - w - 1,
                            i - w + 1,
                            i + w - 1,
                            i + w + 1,
                        ]
                        .iter()
                        .any(|&j| self.rgb[j] != 0)
                    {
                        return lerp(fundo, 0x171b32, 222);
                    }
                    fundo
                };
                let linha = |i| lerp(tinta(i), tinta(i + 1), 128);
                t.px[dest] = lerp(linha(q), linha(q + w), 128);
            }
        }
    }
}
pub(super) fn desenhar(
    t: &mut Tela,
    g: &crate::combate::Guindaste,
    projetar: impl Fn([i32; 3]) -> P,
) {
    let d = g.estado as usize;
    let idx = if d > 0 {
        d - 1
    } else {
        (g.idade - 20).max(0) as usize
    };
    if VISIVEL[idx] == 0 {
        return;
    }
    let abertura = i32::from(ABERTURA[d]);
    let mut pecas = Vec::with_capacity(g.total + 3);
    for elo in &g.elos[..g.total] {
        pecas.push(peca(2, elo.pos, elo.rumo, elo.giro, &projetar));
    }
    pecas.push(peca(3, g.centro, g.rumo, 0, &projetar));
    let [x, y, z] = g.pivo();
    let eixo = |dy| [x, y + dy, z];
    pecas.push(peca(0, eixo(-25), g.rumo - 1024, abertura, &projetar));
    pecas.push(peca(1, eixo(75), g.rumo - 1024, -abertura, &projetar));
    let (mut x, mut y, mut r, mut b) = (W as i32, H as i32, 0, 0);
    for p in &pecas {
        for (ids, _) in &FACES[FAIXAS[p.id]..FAIXAS[p.id + 1]] {
            for i in ids {
                let [u, v, _] = p.nos[*i as usize].p;
                let (u, v) = ((u * 0.5) as i32, (v * 0.5) as i32);
                x = x.min(u - 3);
                y = y.min(v - 3);
                r = r.max(u + 4);
                b = b.max(v + 4);
            }
        }
    }
    x = x.max(0);
    y = y.max(0);
    r = r.min(W as i32);
    b = b.min(H as i32);
    if r <= x || b <= y {
        return;
    }
    let (w, h) = (((r - x) * 2) as usize, ((b - y) * 2) as usize);
    let mut p = Pintura {
        x: x * 2,
        y: y * 2,
        w,
        h,
        z: vec![f32::NEG_INFINITY; w * h],
        rgb: vec![0; w * h],
    };
    for obj in &pecas {
        for &(ids, uv) in &FACES[FAIXAS[obj.id]..FAIXAS[obj.id + 1]] {
            p.face(
                ids.map(|j| obj.nos[j as usize]),
                uv,
                if obj.id == 3 { 2 } else { 1 },
            );
        }
    }
    p.aplicar(t);
}

pub(super) fn luzes(
    t: &mut Tela,
    pos: [i32; 3],
    d: u32,
    vel: &[[i32; 3]; 12],
    tela: impl Fn([i32; 3]) -> P,
) {
    for (i, v) in vel.iter().enumerate() {
        let q = d as i32 - [0, 1, 2, 9, 10, 11][i / 2] + 1;
        if !(1..=8).contains(&q) {
            continue;
        }
        let p = tela(std::array::from_fn(|k| pos[k] + q * v[k]));
        let luz = BRILHO[q as usize] as f32 / 128.;
        brilho(t, p, 24., 24., 0xffc038, 0.19 * luz, false);
        for y in ((p.1 - 22.) as i32).max(0)..((p.1 + 22.) as i32).min(H as i32) {
            for x in ((p.0 - 22.) as i32).max(0)..((p.0 + 22.) as i32).min(W as i32) {
                let uv = |a: f32| (15.5 + a * 32. / 43.5).clamp(0., 31.);
                let z = textura(uv(x as f32 - p.0), uv(y as f32 - p.1), 0);
                if z == 0 {
                    continue;
                }
                let e = ((z >> 8) & 255) as f32 * luz;
                let j = y as usize * W + x as usize;
                let c = t.px[j];
                t.px[j] = pack(
                    (c >> 16 & 255) as f32 + e,
                    (c >> 8 & 255) as f32 + e * 0.88,
                    (c & 255) as f32 + 0.22 * e,
                );
            }
        }
    }
}

include!("guindaste_efeito.in");
