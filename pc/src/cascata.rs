// A queda atrás do acesso de TWNA02 usa as coordenadas da vila do PC.
// Desenhar a água antes dos atores para não cobrir o acesso da margem.
fn cascata_da_vila(t: &mut Tela, cam: Camera, tempo: f32) {
    let (x, y) = cam.tela((646., 92.));
    let z = cam.zoom;
    if y < -22. * z || x < -45. * z || x > W as f32 + 45. * z {
        return;
    }
    let mut p = crate::icones::Paint {
        tela: t,
        x,
        y,
        s: z,
    };
    for i in 0..4 {
        let r = (tempo * 0.8 + i as f32 * 0.25).fract();
        let w = 21. + r * 18.;
        let h = 4. + r * 9.;
        for j in 0..32 {
            if (j + i) % 9 < 3 {
                continue;
            }
            let u = std::f32::consts::PI * j as f32 / 32.;
            let v = u + std::f32::consts::PI / 32.;
            p.line(
                u.cos() * w,
                3. + u.sin() * h,
                v.cos() * w,
                3. + v.sin() * h,
                1. - 0.6 * r,
                0x9ae9df,
            );
        }
    }
    // As faixas se alargam na aproximação da água.
    for i in 0..22 {
        let u = i as f32;
        let s = (u - 10.5) * 1.6;
        let tom = [
            0x177984, 0x2399ae, 0x73dbd9, 0x45c9d4, 0x39b7cd, 0x8fe3df, 0x2fabbf,
        ][i % 7];
        let x0 = s * 0.84 + 4.;
        let x1 = s * 1.15;
        p.line(x0, -97., x1, 1., 2.7, tom);
        for faixa in 0..3 {
            let f =
                (u * 0.317 + tempo * (0.86 + 0.045 * (i % 4) as f32) + faixa as f32 / 3.).fract();
            let y0 = -96. + 96. * f * f;
            let y1 = (y0 + 4. + 9. * f).min(0.);
            let xx = |v: f32| x1 + (x1 - x0) * v / 97.;
            p.line(
                xx(y0),
                y0,
                xx(y1),
                y1,
                0.5 + 0.45 * (i % 3) as f32,
                if i % 4 == 1 { 0xe2ffff } else { 0x9deaea },
            );
        }
    }
    p.ellipse(0., 2., 26., 6.5, 0x7fdcde);
    for i in 0..18 {
        let a = i as f32;
        let b = (tempo * 5. + a * 2.7).sin();
        p.ellipse(
            a * 2.6 - 22.,
            b * 2.,
            4.,
            3. + 1.4 * b,
            if i % 3 == 0 { 0xc1f4f0 } else { 0xe5fffa },
        );
        let r = (tempo * 1.3 + 0.39 * a).fract();
        let dir = if i % 2 == 0 { 1. } else { -1. };
        p.dot(
            (12. + r * (9. + a * 0.57)) * dir,
            3. - (11. + a * 0.3) * 4. * r * (1. - r),
            1.25 - r * 0.75,
            0xe5fffa,
        );
    }
}
