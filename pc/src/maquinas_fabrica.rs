// Luzes e partículas ancoradas nas malhas. Desenhar antes dos atores e
// preservar o buffer de profundidade que também é usado nas batalhas.
pub(crate) fn maquinas_fabrica(t: &mut Tela, cam: &Camera, id: usize, s: f32, ativa: bool) {
    let z = cam.zoom;
    let mancha = |t: &mut Tela, x: f32, y: f32, rx: f32, ry: f32, cor: u32, a: f32| {
        let (x, y) = cam.tela((x, y));
        let (rx, ry) = (rx * z, ry * z);
        for v in ((y - ry) as i32).max(0)..=((y + ry) as i32).min(H as i32 - 1) {
            let dy = ((v as f32 - y) / ry).powi(2);
            for u in ((x - rx) as i32).max(0)..=((x + rx) as i32).min(W as i32 - 1) {
                let f = 1. - dy - ((u as f32 - x) / rx).powi(2);
                if f > 0. {
                    let i = v as usize * W + u as usize;
                    t.px[i] = lerp(t.px[i], cor, (a * f * f) as u32);
                }
            }
        }
    };
    match id {
        157 => {
            // O monitor de FACT06 está na parede, de (202,0) a (317,71).
            let v = (s * 0.34).fract();
            let (x, y) = cam.tela((204., 1. + v * 68.));
            let w = (111. * z) as i32;
            t.caixa(x as i32, y as i32, w, 2, 0, 0xa0ffc8, 105);
            for (k, (u, v)) in [
                (0.32, 0.54),
                (0.69, 0.72),
                (0.84, 0.55),
                (0.56, 0.34),
                (0.36, 0.79),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 202. + u * 115.;
                let y = 1. + v * 71.;
                let f = (s * 0.67 + k as f32 * 0.21).fract();
                mancha(t, x, y, 4. + 6. * f, 4. + 6. * f, 0x9cffcc, 145. * (1. - f));
            }
        }
        160 if ativa => {
            // Pulsos de duração curta nos cabos partidos. Sob gravidade,
            // as fagulhas caem do terminal até desaparecer.
            let a = (s * 0.51).fract() * 1.96;
            if a < 0.63 {
                mancha(t, 154., 168., 15., 13., 0x72dffe, (1. - a / 0.63) * 115.);
                for i in 0..9 {
                    let f = i as f32;
                    let dt = a - f * 0.017;
                    if dt < 0. {
                        continue;
                    }
                    let x = 154. + dt * (f * 8.3).cos() * 49.;
                    let y = 168. - dt * (f * 1.7).sin() * 34. + 110. * dt * dt;
                    let c = if i % 2 == 0 { 0xfafcdd } else { 0xffb746 };
                    mancha(t, x, y, 1.2, 1.6, c, 255. * (1. - dt / 0.63));
                }
            }
        }
        163 | 220 if ativa => {
            // A névoa acompanha a água contaminada, até a parada das máquinas.
            for i in 0..17 {
                let f = i as f32;
                let x = 78. + ((f * 113. + s * 9.) % 740.);
                let y = 294. + (f * 27. + s * 0.38).sin() * 60. + f * 3.7;
                mancha(
                    t,
                    x,
                    y,
                    72. + 22. * (s * 0.47 + f).sin(),
                    23. + 8. * (s * 0.35 + f).cos(),
                    0xb2ce70,
                    35.,
                );
            }
        }
        _ => {}
    }
}
