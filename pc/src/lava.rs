// Efeito de campo de TUNN07 e TUNN08. A borda é a do barranco das
// malhas, em coordenadas do mapa. A lava está 110 unidades abaixo da
// trilha e o jato de Meramon nasce em (788, 270, -110).
pub(crate) fn lava(t: &mut Tela, cam: &Camera, area: usize, tempo: f32) {
    const GALERIA: &[(i16, i16)] = &[
        (142, 355),
        (207, 332),
        (246, 319),
        (321, 292),
        (402, 281),
        (449, 271),
        (498, 249),
        (592, 230),
        (653, 206),
        (699, 179),
        (721, 141),
        (742, 114),
        (766, 38),
        (794, -74),
    ];
    const CAMARA: &[(i16, i16)] = &[
        (-30, 404),
        (91, 385),
        (184, 370),
        (276, 355),
        (364, 329),
        (435, 327),
        (489, 318),
        (553, 274),
        (601, 255),
        (659, 248),
        (701, 220),
        (798, 209),
        (846, 238),
        (910, 251),
    ];
    let (perfil, x_min, x_max) = match area {
        30 => (GALERIA, 178., 839.),
        31 => (CAMARA, 0., 896.),
        _ => return,
    };
    let zoom = cam.zoom;
    let inv = 1. / zoom;
    let borda = |x: f32| {
        for par in perfil.windows(2) {
            let [(a, b), (c, d)] = [par[0], par[1]];
            if x <= c as f32 {
                return b as f32 + (d - b) as f32 * (x - a as f32) / (c - a) as f32;
            }
        }
        -74.
    };
    // O cálculo de fase e da luz é feito por faixa. Só o deslocamento
    // horizontal interpola as cores de pixels vizinhos. Uma linha local
    // evita interpolar as amostras já deslocadas no mesmo quadro.
    const PASSO: usize = 12;
    let mut linha = [0u32; W];
    let tremor = 0.69 + 0.14 * (tempo * 3.13).sin() + 0.09 * (tempo * 5.19).sin();
    let (esq, dir) = (
        cam.tela((x_min, 0.)).0 as usize,
        cam.tela((x_max, 0.)).0 as usize,
    );
    let fim = dir.min(W);
    if esq >= fim {
        return;
    }

    let mut faixas = [(0, 0, 0, 0., 0., 0., 0.); W / PASSO + 1];
    let mut n = 0;
    let mut topo = H;
    for x in (esq..fim).step_by(PASSO) {
        let u = cam.x + (x + PASSO / 2) as f32 * inv;
        let margem = borda(u).max(93.) + 8.;
        let inicio = ((margem - cam.y) * zoom) as usize;
        let fundo = if area == 30 {
            ((1128. - u - cam.y) * zoom) as usize
        } else {
            H
        };
        if inicio >= fundo.min(H) {
            continue;
        }
        topo = topo.min(inicio);
        let corrente = (u * 0.048 + tempo * 1.33).sin();
        let ondula = (u * 0.031 - tempo * 1.62).cos();
        let foco = if area == 31 {
            (1. - ((u - 788.) / 87.).powi(2)).max(0.)
        } else {
            0.
        };
        faixas[n] = (
            x,
            inicio,
            fundo.min(H),
            margem,
            corrente,
            ondula,
            foco * foco,
        );
        n += 1;
    }
    if topo == H {
        return;
    }
    for y in topo..H {
        let v = cam.y + (y as f32 + 0.5) * inv;
        let onda = (v * 0.19 + tempo * 4.3 + (v * 0.083 + tempo * 1.28).sin()).sin();
        let eco = (v * 0.36 + tempo * 6.72).cos();
        let fulgor = (v * 0.092 + tempo * 2.3).sin();
        let i = y * W;
        let dst = &mut t.px[i..i + W];
        linha.copy_from_slice(dst);
        for &(x, inicio, fundo, margem, corrente, ondula, foco) in &faixas[..n] {
            if y < inicio || y >= fundo {
                continue;
            }
            let d = v - margem;
            let perto = (d * 0.022).clamp(0., 1.);
            let jato = foco * (1. - ((v - 322.) / 91.).powi(2)).max(0.) * perto;
            let intensidade = perto * (0.39 + 0.23 * ondula) + jato * 1.13;
            let dx = zoom * intensidade * (onda * 0.58 + eco * 0.29 + corrente * 0.43);
            let desloca = dx.floor() as isize;
            let f = ((dx - desloca as f32) * 256.) as u32;
            let luz = (perto * (22. + tremor * 19. + fulgor * (10. + 6. * corrente) + ondula * 7.)
                + jato * tremor * 68.) as u32;
            let direita = (x + PASSO).min(fim);
            let add = (luz * 5 / 9) as u8;
            for q in x..direita {
                if t.z[i + q] > 7. {
                    continue;
                }
                let j = (q as isize + desloca).clamp(0, W as isize - 2) as usize;
                let cor = lerp(linha[j], linha[j + 1], f);
                // Reflexo na rocha, luz aditiva sobre o magma. Preserva o
                // amarelo claro no centro do jato sem escurecer as bordas.
                let quente = cor >> 16 > 193 && (cor & 255) < 142;
                let r = ((cor >> 16) as u8).saturating_add(if quente {
                    luz as u8
                } else {
                    (luz / 2) as u8
                });
                let g = ((cor >> 8) as u8).saturating_add(if quente { add } else { add / 2 });
                let b = (cor as u8).saturating_add((luz / 12) as u8);
                dst[q] = u32::from_be_bytes([0, r, g, b]);
            }
        }
    }

    // A trajetória é função do tempo absoluto. O vento desloca as brasas
    // de lado e o brilho se extingue antes que alcancem o piso navegável.
    let amostra = |i: u32| {
        let h = i.wrapping_mul(0x9e37_79b9);
        let h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
        (h >> 8) as f32 / 16777216.
    };
    for i in 0..if area == 31 { 158 } else { 120 } {
        let jato = i >= 120;
        let u = amostra(i * 4 + 1);
        let v = amostra(i * 4 + 2);
        let origem = if jato {
            788. + (u - 0.5) * 87.
        } else {
            x_min + (x_max - x_min) * u
        };
        if origem < cam.x - 27. || origem > cam.x + W as f32 * inv + 27. {
            continue;
        }
        let fase = (tempo * (0.34 + v * 0.45) + amostra(i * 4 + 3)).fract();
        let vento = (origem * 0.128 + fase * 7.4).sin() * 6.2;
        let x = origem + vento + fase * (v - 0.39) * 21.;
        if x < x_min || x > x_max {
            continue;
        }
        let y = if jato {
            343. + (v - 0.5) * 11. - (1. - (fase * 1.68 - 1.).powi(2)) * (56. + v * 58.)
        } else {
            borda(origem).max(108.) + 96. + v * 68. - fase * (99. + v * 47.)
        };
        let distancia = y - borda(x).max(97.) - 18.;
        if distancia <= 0. || (area == 30 && x + y > 1124.) {
            continue;
        }
        let (cx, cy) = cam.tela((x, y));
        let brilho = (fase * std::f32::consts::PI).sin() * (distancia / 19.).min(1.);
        let raio = zoom * (0.42 + amostra(i * 4 + 4) * 0.65) * if jato { 1.22 } else { 1. };
        let r = raio * 4.1;
        if cx < -r || cx > W as f32 + r || cy < -r || cy > H as f32 + r {
            continue;
        }
        for b in (cy - r) as usize..((cy + r + 1.) as usize).min(H) {
            let dy = (b as f32 + 0.5 - cy) / raio;
            for a in (cx - r) as usize..((cx + r + 1.) as usize).min(W) {
                let dx = (a as f32 + 0.5 - cx) / raio + dy * 0.21;
                let d = dx * dx + dy * dy * 0.46;
                let idx = b * W + a;
                if d > 8. || t.z[idx] > 7. {
                    continue;
                }
                let m = (1. - d * 0.125).max(0.);
                let alfa = brilho * (m * m * 56. + (1.45 - d).clamp(0., 1.) * 196.);
                let c = if d < 0.57 {
                    0xfff7b3
                } else if d < 1.34 {
                    0xffb424
                } else {
                    0xff5918
                };
                t.px[idx] = lerp(t.px[idx], c, alfa as u32);
            }
        }
    }
}
