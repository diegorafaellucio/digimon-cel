// MAYO08A. Este arquivo pode ser incluído em campanha.rs ou passeio.rs.
// No primeiro quadro da panorâmica e nos dois 8/0 da fumaça, zerar q.
const NUVEM_EIGA: &[u8; 38341] = include_bytes!("../recursos/dados/fumaca-ninjamon.dat");

// A velocidade vem de 800B52A8 e 800B5438. O PRNG da partida não é
// consumido pelo desenho. Repetir um determinado ciclo dá o mesmo frame.
fn folha_eiga(indice: usize, q: f32) -> (f32, f32, usize) {
    let pos = 38084 + indice * 5;
    let inteiro = |p| i16::from_le_bytes([NUVEM_EIGA[p], NUVEM_EIGA[p + 1]]) as f32;
    let inicio = (inteiro(pos), inteiro(pos + 2));
    let (mut x, mut y) = inicio;
    let mut novo = 0;
    let mut dx = 0.;
    let mut dy = 0.;
    for i in 0..=q as usize {
        if i == novo {
            let r = ((indice + 1) as u32)
                .wrapping_mul(0x9e3779b9)
                .wrapping_add((i as u32).wrapping_mul(0x439fd473));
            dx = 12. + ((r >> 12) % 10) as f32;
            dy = 3. + ((r >> 21) % 10) as f32;
        }
        if i == q as usize {
            break;
        }
        x += dx;
        y += dy;
        if x > 160. {
            (x, y) = inicio;
            novo = i + 1;
        }
    }
    let fase = [0, 1, 2, 1][(q as usize / 2) % 4];
    (
        x + dx * q.fract(),
        y + dy * q.fract(),
        NUVEM_EIGA[pos + 4] as usize + fase,
    )
}

fn trilha_eiga(q: f32) -> (f32, f32) {
    let trilha = [
        (170., 170.),
        (153., 349.),
        (184., 381.),
        (153., 411.),
        (184., 443.),
        (153., 475.),
    ];
    let i = (q as usize / 12).min(4);
    let t = q - i as f32 * 12.;
    // 800B5744..58C0 divide a distância por 7 com truncamento e satura.
    let eixo = |a: f32, b: f32| {
        let passo = ((b - a) / 7.).trunc();
        if passo == 0. {
            b
        } else {
            (a + passo * t).clamp(a.min(b), a.max(b))
        }
    };
    (
        eixo(trilha[i].0, trilha[i + 1].0),
        eixo(trilha[i].1, trilha[i + 1].1),
    )
}

fn sprite_eiga(t: &mut crate::tela::Tela, pe: (f32, f32), escala: f32, quadro: usize) {
    use crate::tela::{lerp, H, W};
    let folha = quadro < 9;
    let (w, base, paleta) = if folha {
        (24, 132 + quadro * 24 * 24, quadro / 3)
    } else {
        (64, 5316 + ((quadro - 9) % 8) * 64 * 64, 3)
    };
    let mut cores = [0; 16];
    for (i, cor) in cores.iter_mut().enumerate() {
        let k = 4 + 32 * paleta + i * 2;
        let c = u16::from_le_bytes([NUVEM_EIGA[k], NUVEM_EIGA[k + 1]]) as u32;
        let rgb = |c: u32| (c & 31) * 255 / 31;
        *cor = (rgb(c) << 16) | (rgb(c >> 5) << 8) | rgb(c >> 10);
    }
    let a = if folha {
        256
    } else if quadro < 17 {
        174
    } else {
        87
    };
    let (x, y) = pe;
    let limite = |p: f32, max: usize| {
        let inicio = (p - escala).floor() as usize;
        let fim = (p + w as f32 * escala).ceil() as usize;
        inicio..fim.min(max)
    };
    let amostra = |i: i32, j: i32, fundo: u32| {
        if i < 0 || j < 0 || i >= w as i32 || j >= w as i32 {
            return fundo;
        }
        let k = NUVEM_EIGA[base + j as usize * w + i as usize] as usize;
        if k == 0 {
            fundo
        } else {
            cores[k]
        }
    };
    // Interpolar sobre a cor vista sob cada texel transparente evita contorno preto.
    for j in limite(y, H) {
        let v = (j as f32 + 0.5 - y) / escala - 0.5;
        let b = v.floor() as i32;
        let fv = ((v - b as f32) * 256.) as u32;
        for i in limite(x, W) {
            let u = (i as f32 + 0.5 - x) / escala - 0.5;
            let k = u.floor() as i32;
            let fu = ((u - k as f32) * 256.) as u32;
            let dest = &mut t.px[j * W + i];
            let linha = |j| lerp(amostra(k, j, *dest), amostra(k + 1, j, *dest), fu);
            let cor = lerp(linha(b), linha(b + 1), fv);
            *dest = lerp(*dest, cor, a);
        }
    }
}

/// Sobre os atores, antes do diálogo. Etapa 0 desde 53666 (até 80 ciclos),
/// 1 desde 53874 (10 ciclos), 2 desde 55020 (50 ciclos).
pub fn fumaca_ninjamon(
    t: &mut crate::tela::Tela,
    cam: &crate::paisagem::Camera,
    etapa: u8,
    q: f32,
) {
    if !q.is_finite() || q < 0. || cam.zoom <= 0. {
        return;
    }
    if etapa == 0 {
        if q < 60. {
            // Objetos 0..40 em espaço da tela original (320x240).
            let z = cam.zoom;
            for i in 0..41 {
                let (x, y, n) = folha_eiga(i, q);
                let px = crate::tela::W as f32 * (0.5 + x / 320.);
                let py = crate::tela::H as f32 * (0.5 + y / 240.);
                sprite_eiga(t, (px, py), z, n);
            }
        }
        if (20.0..80.0).contains(&q) {
            let q = q - 20.;
            sprite_eiga(
                t,
                cam.tela(trilha_eiga(q)),
                cam.zoom,
                9 + (q as usize / 2) % 8,
            );
        }
    } else if (etapa == 1 && q < 10.) || (etapa == 2 && q < 50.) {
        let xy = cam.tela((153., 475.));
        for o in NUVEM_EIGA[38289..].chunks_exact(2) {
            let u = q as i32 - o[0] as i32;
            if (0..4).contains(&u) {
                sprite_eiga(t, xy, cam.zoom, o[1] as usize + u as usize);
            }
        }
    }
}

#[cfg(test)]
mod teste_fumaca_eiga {
    use super::*;
    #[test]
    fn ninjamon_folhas_e_fumaca() {
        assert_eq!(&NUVEM_EIGA[..4], b"FUM1");
        assert_eq!(trilha_eiga(0.), (170., 170.));
        assert_eq!(trilha_eiga(10.), (153., 349.));
        assert_eq!(trilha_eiga(59.), (153., 475.));
        let mut t = crate::tela::Tela::nova();
        let cam = crate::paisagem::Camera {
            x: 0.,
            y: 340.,
            zoom: 2.5,
        };
        for (etapa, q) in [(0, 13.), (0, 60.), (1, 7.), (2, 44.)] {
            t.px.fill(0);
            fumaca_ninjamon(&mut t, &cam, etapa, q);
            assert!(t.px.iter().any(|&v| v != 0));
        }
        for (etapa, q) in [(0, 80.), (1, 10.), (2, 50.)] {
            t.px.fill(0);
            fumaca_ninjamon(&mut t, &cam, etapa, q);
            assert!(t.px.iter().all(|&v| v == 0));
        }
    }
}
