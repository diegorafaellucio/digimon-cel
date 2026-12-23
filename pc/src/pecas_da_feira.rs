// Três itens de categorias que antes compartilhavam o desenho do chip.
fn peca_da_feira(id: u8, x: f32, y: f32) -> u32 {
    const LINHA: u32 = 0x10213c;
    match id {
        120 => {
            // Engrenagem de latão com oito dentes planos e um furo vazado.
            let a = x.abs().max(y.abs());
            let b = x.abs().min(y.abs());
            let r2 = x * x + y * y;
            let (u, v) = if b > 0.41421 * a {
                ((a + b) * 0.707107, (a - b) * 0.707107)
            } else {
                (a, b)
            };
            let metal = |m: f32| {
                r2 < (14.6 - m) * (14.6 - m)
                    || (u < 18.8 - m && v < 3.8 - m - (u - 14.0).max(0.) * 0.18)
            };
            if !metal(0.) || r2 < 4.4 * 4.4 {
                return 0;
            }
            if !metal(1.35) || r2 < 5.7 * 5.7 {
                return LINHA;
            }
            if r2 < 7.4 * 7.4 {
                return if y + x < 0. { 0xfff7bd } else { 0xd97326 };
            }
            if r2 < 11.4 * 11.4 {
                if r2 > 10.3 * 10.3 {
                    return 0x915025;
                }
                if v < 1.35 && u > 8.0 && u < 10.2 {
                    return 0x673520;
                }
                return if y + x < -1. { 0xc26726 } else { 0xffbb3b };
            }
            if !metal(2.9) {
                return if y + x < 0. { 0xfff8be } else { 0xaf5423 };
            }
            if x + y < -12. {
                0xfff2a1
            } else if x + y > 8. {
                0xf49829
            } else {
                0xffd04a
            }
        }
        56 => {
            // Fruto vermelho, folha e um raio dourado.
            let elipse = |cx: f32, cy: f32, rx: f32, ry: f32| {
                ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)
            };
            let p = elipse(-4.1, 3.3, 11.6, 13.4).min(elipse(4.7, 3.4, 11.2, 13.6));
            if p < 1. {
                if p > 0.8 {
                    return LINHA;
                }
                let u = x + y * 0.27;
                if (y > -5. && y < 4. && u > -4.8 && u < 0.9)
                    || (y > 0.4 && y < 4. && u > -1. && u < 6.)
                    || (y >= 4. && y < 13. && u > 0. && u < (13. - y) * 0.67)
                {
                    return if y < 3. { 0xfff0a0 } else { 0xffcd32 };
                }
                if elipse(-8.8, -3., 2.55, 2.2) < 1. || elipse(-11.2, 1., 1.15, 1.23) < 1. {
                    return 0xfff0d8;
                }
                return if p > 0.57 && x + y < -4. {
                    0xffab69
                } else if x + y > 11. || y > 12. {
                    0xbc2745
                } else if x + y > 1. {
                    0xe33939
                } else {
                    0xff6652
                };
            }
            let v = y + 14. + (x - 6.) * 0.43;
            let folha = ((x - 6.) / 8.5).powi(2) + (v / 4.65).powi(2);
            if folha < 1. {
                return if folha > 0.64 {
                    LINHA
                } else if v < 0. {
                    0xbff057
                } else {
                    0x57b839
                };
            }
            if y > -17. && y < -7. && (x - (y + 9.) * 0.51 + 1.).abs() < 2. {
                return 0x71421e;
            }
            0
        }
        84 => {
            // Chifre estriado, da base violeta à ponta coral.
            let t = (x - y) * 0.707107;
            let v = (x + y) * 0.707107 - 3.4 + (t + 3.).powi(2) * 0.011;
            let raio = 9.2 - (t + 13.5) * 0.255;
            if t < -13.5 {
                let base = ((t + 13.5) / 5.3).powi(2) + (v / 9.2).powi(2);
                return if base > 1. {
                    0
                } else if base > 0.65 {
                    LINHA
                } else if base > 0.40 {
                    0xffd677
                } else {
                    0x57317a
                };
            }
            if t > 21. || v.abs() > raio {
                return 0;
            }
            if v.abs() > raio - 1.25 {
                return LINHA;
            }
            let banda = (t + 13.5 + 1.9 * (v / raio).powi(2)).max(0.);
            let i = (banda / 5.35) as usize;
            let cor = [
                0xb873ff, 0x7975f6, 0x50caff, 0x49e3af, 0xffdf51, 0xff874b, 0xff5259,
            ][i.min(6)];
            if banda % 5.35 < 0.83 || v > 0.3 * raio {
                lerp(cor, LINHA, 90)
            } else if v < -0.24 * raio && v > -0.57 * raio {
                lerp(cor, WHITE, 175)
            } else {
                cor
            }
        }
        _ => 0,
    }
}

fn suavizar_peca(id: u8, x: f32, y: f32, escala: f32, fundo: u32) -> u32 {
    let (mut r, mut g, mut b) = (0, 0, 0);
    for v in [-1., 0., 1.] {
        for u in [-1., 0., 1.] {
            let a = x + u * escala / 3.;
            let h = y + v * escala / 3.;
            let mut p = peca_da_feira(id, a, h);
            if p == 0 {
                p = if peca_da_feira(id, a, h - 1.4) != 0 {
                    0x030f1c
                } else {
                    fundo
                };
            }
            r += (p >> 16) & 255;
            g += (p >> 8) & 255;
            b += p & 255;
        }
    }
    (((r + 4) / 9) << 16) | (((g + 4) / 9) << 8) | ((b + 4) / 9)
}

#[cfg(test)]
#[test]
fn feira_tres_silhuetas_e_furo_da_engrenagem() {
    let a = |id| {
        (-20..20)
            .flat_map(|j| (-20..20).map(move |i| peca_da_feira(id, i as f32, j as f32) != 0))
            .collect::<Vec<_>>()
    };
    assert_eq!(peca_da_feira(120, 0., 0.), 0);
    assert_ne!(peca_da_feira(120, 16., 0.), 0);
    assert_eq!(peca_da_feira(120, 16., 6.), 0);
    for (i, j) in [(120, 56), (120, 84), (56, 84)] {
        assert!(a(i).iter().zip(a(j)).filter(|(p, q)| **p != *q).count() > 200);
    }
}
