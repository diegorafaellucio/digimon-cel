//! Painted detail anchored to the map and to each animated UV island.
//! Evaluate landscape detail once per camera area, never in screen space.
use crate::tela::pack;

#[inline(always)]
fn hash(x: i32, y: i32) -> u32 {
    let a = (x as u32).wrapping_mul(0xb5297a4d) ^ (y as u32).wrapping_mul(0x68e31da4);
    let b = (a ^ (a >> 13)).wrapping_mul(0x1b56c4e9);
    b ^ (b >> 16)
}
#[inline(always)]
fn noise(x: f32, y: f32) -> f32 {
    // Sample a repeatable value field with softly interpolated grid points.
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (u, v) = (x - i as f32, y - j as f32);
    let (u, v) = (u * u * (3. - 2. * u), v * v * (3. - 2. * v));
    let row = |j| {
        let a = (hash(i, j) & 255) as f32;
        let b = (hash(i + 1, j) & 255) as f32;
        a + (b - a) * u
    };
    let a = row(j);
    (a + (row(j + 1) - a) * v) * (1. / 255.) - 0.5
}
pub(super) fn finish(c: u32, x: usize, y: usize, z: f32, indoor: bool) -> u32 {
    let (u, v) = (x as f32 * 0.25, y as f32 * 0.25);
    let (r, g, b) = (
        ((c >> 16) & 255) as f32,
        ((c >> 8) & 255) as f32,
        (c & 255) as f32,
    );
    let (mut gain, mut warmth, mut tint) = (1., 0., 0.);
    let seed = hash(x as i32, y as i32);
    let grain = (seed & 31) as f32 * 0.105 - 1.6;
    if g > r * 1.025 && g > b * 1.21 {
        let broad = noise(u * 0.052 + v * 0.022, v * 0.072);
        let brush = noise(u * 0.68 + v * 0.22, v * 1.1);
        let foliage = noise(u * 0.26 + v * 0.09, v * 0.36);
        gain += broad * 0.19 + brush * 0.081 + foliage * 0.091;
        if foliage + brush * 0.46 > 0.39 {
            gain += 0.066;
            warmth += 7.;
        }
        if foliage + brush * 0.46 < -0.42 {
            gain -= 0.066;
        }
        tint = 1.0;
    } else if r > g * 1.12 && b < g * 0.90 && r > 56. {
        if z > 0.8 || indoor {
            let knots = noise(u * 0.074 + 0.17 * v, v * 0.17);
            let grain = noise(u * 0.052, v * 1.07 + u * 0.16 + knots * 2.);
            gain += knots * 0.104 + grain * 0.16;
            if grain > 0.36 {
                warmth += 5.;
            }
        } else {
            let earth = noise(u * 0.14, v * 0.29) + 0.66 * noise(u * 0.72, v * 1.3);
            gain += earth * 0.086;
            if earth > 0.49 {
                warmth += 9.;
            }
        }
    } else {
        gain += 0.093 * noise(u * 0.27, v * 0.23) + 0.075 * noise(u * 0.71, v * 1.2);
    }
    let mut sky = 0.;
    if !indoor {
        let cloud = noise(u * 0.0103 + v * 0.0041, v * 0.0131);
        let sun = noise(u * 0.038, v * 0.041) + cloud * 1.32;
        let shadow = (0.23 - sun).clamp(0., 0.89);
        let bright = (sun - 0.13).clamp(0., 0.57);
        gain += 0.006 + bright * 0.079 - shadow * 0.17;
        sky += shadow * 20.;
        warmth += bright * 14.;
    }
    let t = warmth + grain;
    pack(
        r * gain + t - sky * 0.63 - tint * 9.,
        g * gain + t * 0.76 + sky * 0.10,
        b * gain + t * 0.48 + sky + tint * 6.,
    )
}
