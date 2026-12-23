// TAMA.TMD original, quatro malhas independentes. O verso em TAMA.TIM é
// transparente. A tabela em DOOA_REL:4980 remove as seis peças uma por vez.
mod casca {
    use crate::tela::{lerp, pack, Tela, H, W};
    const DADOS: &[u8; 59570] = include_bytes!("../recursos/dados/ovos.dat");
    pub(super) fn marcas() -> &'static [u8] {
        &DADOS[4..10]
    }
    fn palavra(b: &[u8]) -> i16 {
        i16::from_le_bytes([b[0], b[1]])
    }
    fn cor(ovo: usize, u: usize, v: usize) -> u32 {
        let i = (DADOS[138 + v.min(79) * 128 + u.min(255) / 2] >> ((u & 1) * 4)) & 15;
        let c = palavra(&DADOS[10 + 32 * ovo + 2 * i as usize..]) as u16 as u32;
        let rgb = ((c & 31) << 19) | ((c & 992) << 6) | ((c & 31744) >> 7);
        rgb | ((rgb >> 5) & 0x070707)
    }

    // Os vértices que separam pedaços têm normais distintas. Para o relevo,
    // usamos em cada costura a direção compartilhada da própria casca.
    fn curvar(vert: &[[f32; 8]; 3], u: u8, v: u8, s: f32) -> [f32; 8] {
        let pesos = [(3 - u - v) as f32 / 3., u as f32 / 3., v as f32 / 3.];
        let mut l = [0.; 8];
        for (p, w) in vert.iter().zip(pesos) {
            for i in 0..8 {
                l[i] += w * p[i]
            }
        }
        let mut ponto = l;
        for (p, w) in vert.iter().zip(pesos) {
            let d =
                ((l[0] - p[0]) * p[3] + (l[1] - p[1]) * p[4] - (l[2] - p[2]) * s * p[5]) * w * 0.49;
            ponto[0] -= p[3] * d;
            ponto[1] -= p[4] * d;
            ponto[2] += p[5] * d / s;
        }
        ponto
    }

    fn filtro(ovo: usize, u: f32, v: f32) -> u32 {
        let (i, j) = (u as usize, v as usize);
        let (a, b) = ((u.fract() * 256.) as u32, (v.fract() * 256.) as u32);
        let centro = cor(ovo, u.round() as usize, v.round() as usize);
        if centro == 0 {
            return 0;
        }
        let c = |i, j| match cor(ovo, i, j) {
            0 => centro,
            p => p,
        };
        lerp(
            lerp(c(i, j), c(i + 1, j), a),
            lerp(c(i, j + 1), c(i + 1, j + 1), a),
            b,
        )
    }

    fn luz(c: u32, x: f32, y: f32, z: f32) -> u32 {
        let n = (x * x + y * y + z * z).max(0.002).sqrt().recip();
        let (x, y, z) = (x * n, y * n, z * n);
        let sol = -0.43 * x - 0.64 * y - 0.63 * z;
        let v = if sol < -0.14 {
            0.64
        } else if sol < 0.13 {
            0.80
        } else if sol < 0.48 {
            0.93
        } else {
            1.
        };
        let p = pack(
            (c >> 16) as f32 * v,
            ((c >> 8) & 255) as f32 * v,
            (c & 255) as f32 * (0.25 + 0.75 * v),
        );
        let p = lerp(p, 0x7b6ddb, ((0.65 - sol) * 57.).clamp(0., 63.) as u32);
        let brilho = -0.31 * x - 0.48 * y - 0.821 * z;
        let p = if brilho > 0.983 {
            lerp(p, 0xffffff, 254)
        } else if brilho > 0.941 {
            lerp(p, 0xffffff, 94)
        } else {
            p
        };
        let orla = ((0.41 + z) * 440.).clamp(0., 152.);
        lerp(p, 0xbdfafc, orla as u32)
    }

    // Buffer de cobertura próprio a 2x. Mantém a profundidade dos atores intacta.
    pub(super) fn pintar(t: &mut Tela, ovo: usize, x: i32, y: i32, tam: f32, giro: f32, q: f32) {
        let ovo = ovo.min(3);
        let lado = ((tam * 0.59).ceil() as usize + 3) * 4;
        let s = tam * 2. / 193.;
        let meio = lado as f32 / 2.;
        let mut z = vec![-200_f32; lado * lado];
        let mut px = vec![0_u32; lado * lado];
        let (si, co) = giro.sin_cos();
        let mut vert = [[0_f32; 8]; 3];
        for face in DADOS[10378 + ovo * 286 * 43..].chunks_exact(43).take(286) {
            if q >= marcas()[face[0] as usize] as f32 {
                continue;
            }
            let b = &face[1..];
            let mult = |i: usize| palavra(&b[2 * i..]) as f32;
            if mult(0) * mult(3) + (mult(1) + 96.5) * mult(4) + mult(2) * mult(5) < 0. {
                continue;
            }
            for (v, b) in vert.iter_mut().zip(face[1..].chunks_exact(14)) {
                let f = |i: usize| palavra(&b[2 * i..]) as f32;
                let xx = co * f(0) + si * f(2);
                let zz = co * f(2) - si * f(0);
                let yy = f(1) + 96.5;
                let k = 1. - 0.0015 * yy;
                let nx = xx * k;
                let nz = zz * k;
                let ny = (yy + 8.) * 0.88;
                let m = (nx * nx + ny * ny + nz * nz).sqrt().recip();
                let (nx, ny, nz) = (nx * m, ny * m, nz * m);
                *v = [
                    meio + s * xx,
                    meio + s * (yy * 0.989 - zz * 0.148),
                    -(zz * 0.989 + yy * 0.148),
                    nx,
                    ny * 0.989 - nz * 0.148,
                    nz * 0.989 + ny * 0.148,
                    b[12] as f32,
                    b[13] as f32,
                ];
            }
            let mut vs = [[[0.; 8]; 4]; 4];
            for i in 0..=3 {
                for j in 0..=3 - i {
                    vs[i][j] = curvar(&vert, i as u8, j as u8, s);
                }
            }
            for i in 0..3 {
                for j in 0..3 - i {
                    for oposto in 0..if i + j < 2 { 2 } else { 1 } {
                        let a = vs[i + oposto][j + oposto];
                        let b = vs[i + 1][j];
                        let c = vs[i][j + 1];
                        let (u, v, w, h) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
                        let det = u * h - v * w;
                        if det.abs() < 0.001 {
                            continue;
                        }
                        let (lo, hi) = (
                            |i: usize| a[i].min(b[i]).min(c[i]) as usize,
                            |i: usize| (a[i].max(b[i]).max(c[i]).ceil() as usize).min(lado),
                        );
                        for iy in lo(1)..hi(1) {
                            for ix in lo(0)..hi(0) {
                                let (dx, dy) = (ix as f32 + 0.5 - a[0], iy as f32 + 0.5 - a[1]);
                                let j = (dx * h - dy * w) / det;
                                let k = (dy * u - dx * v) / det;
                                if j < -0.0001 || k < -0.0001 || j + k > 1.0001 {
                                    continue;
                                }
                                let f = |i: usize| a[i] + j * (b[i] - a[i]) + k * (c[i] - a[i]);
                                let o = iy * lado + ix;
                                if f(2) <= z[o] {
                                    continue;
                                }
                                let pigmento = filtro(ovo, f(6), f(7));
                                if pigmento == 0 {
                                    continue;
                                }
                                px[o] = luz(pigmento, f(3), f(4), f(5));
                                z[o] = f(2);
                            }
                        }
                    }
                }
            }
        }
        // No equador do modelo há junções em T com um vértice extra
        // num dos lados. Remende apenas fendas subpixel entre vizinhos.
        if q < 207. {
            for k in 6 * lado..lado * (lado - 6) {
                for d in [lado, 2 * lado, 3 * lado, 4 * lado, 5 * lado, 1, 2] {
                    if z[k] + 13. < z[k - d].min(z[k + d]) {
                        px[k] = lerp(px[k - d], px[k + d], 128);
                        break;
                    }
                }
            }
        }
        for j in 0..lado / 2 {
            let iy = (y + j as i32 - (lado / 4) as i32) as usize;
            if iy >= H {
                continue;
            }
            for i in 0..lado / 2 {
                let ix = (x + i as i32 - (lado / 4) as i32) as usize;
                if ix >= W {
                    continue;
                }
                let o = 2 * (j * lado + i);
                let alvo = &mut t.px[iy * W + ix];
                let c = |k: usize| if px[k] == 0 { *alvo } else { px[k] };
                *alvo = lerp(
                    lerp(c(o), c(o + 1), 128),
                    lerp(c(o + lado), c(o + lado + 1), 128),
                    128,
                );
            }
        }
    }

    #[cfg(test)]
    #[test]
    fn berco_ovos_quatro_padroes_e_seis_fases() {
        let mut t = Tela::nova();
        let mut vistos = Vec::new();
        for id in 0..4 {
            let mut anterior = usize::MAX;
            for &q in &[0, 207, 217, 227, 237, 247, 248] {
                t.px.fill(0);
                pintar(&mut t, id, 640, 360, 162., 0.55, q as f32);
                let n = t.px.iter().filter(|&&p| p > 0).count();
                if q == 0 {
                    assert!(n > 15000);
                    let mut h = 0u64;
                    for &v in &t.px {
                        h = h.rotate_left(3) ^ v as u64
                    }
                    assert!(!vistos.contains(&h));
                    vistos.push(h);
                }
                assert!(n <= anterior);
                anterior = n;
            }
            assert_eq!(anterior, 0);
        }
    }
}
