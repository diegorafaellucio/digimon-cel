// A sala de Jijimon e os dois efeitos DOOA_REL. Os tempos são ciclos de
// animação, não quadros da tela. O teclado usa os centros do controle.
include!("ovos.rs");

fn duracao_berco(b: &Berco) -> f32 {
    match b.etapa {
        Etapa::Saida => match b.cena {
            Cena::Natural => 439.,
            Cena::Ultima => {
                if b.derrota {
                    404.
                } else {
                    439.
                }
            }
            Cena::Doenca => 70.,
            Cena::Derrota => 35.,
        },
        Etapa::Eclosao => [316., 324., 302., 302.][b.ovo.min(3)],
        Etapa::Volta => 24.,
        _ => 0.,
    }
}

fn despedida_berco(id: u32, caiu: bool, q: u32) -> (u8, u32) {
    if q >= 208 {
        return (33, q - 208);
    }
    if caiu {
        return (44, q.saturating_sub(35));
    }
    if q < 35 {
        return (1, q);
    }
    if q < 87 {
        return (1, q - 35);
    }
    let n = u32::from(crate::atores::CICLOS_BERCO[6 * id.min(65) as usize + 4]);
    if q < 87 + n {
        (12, q - 87)
    } else {
        (1, q - 87 - n)
    }
}

fn marcas_berco(b: &Berco, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    let de = de.max(0.);
    let ate = ate.min(duracao_berco(b));
    if ate <= de {
        return;
    }
    // Intervalo semiaberto (de,ate]. A marca 0 cabe no primeiro avanço.
    for tick in (if de == 0. { 0 } else { de as u32 + 1 })..=ate as u32 {
        match b.etapa {
            Etapa::Saida => {
                let caiu = b.derrota;
                let q = tick + if caiu { 35 } else { 0 };
                if let Some(s) = match q {
                    105 => Some(208),
                    192 => Some(209),
                    209 => Some(210),
                    309 => Some(211),
                    _ => None,
                } {
                    tocar(s)
                }
                if q >= 309 {
                    continue;
                }
                let (anim, u) = despedida_berco(b.anterior, caiu, q);
                if anim == 44 {
                    for (k, s) in crate::atores::sons_queda(b.anterior, anim) {
                        if k as u32 == u {
                            tocar(s)
                        }
                    }
                } else {
                    let frame = crate::atores::quadro_berco(b.anterior, anim, u as f32).1 as u32;
                    crate::atores::eventos_berco(b.anterior, anim, frame).for_each(&mut *tocar)
                }
            }
            Etapa::Eclosao => {
                if tick == 10 {
                    tocar(212)
                }
                if tick == 132 {
                    tocar(213)
                }
                if casca::marcas().contains(&(tick.min(255) as u8)) {
                    tocar(214)
                }
                match tick {
                    202..=261 => {
                        crate::atores::eventos_berco(b.novo, 28, tick - 202).for_each(&mut *tocar)
                    }
                    262.. => crate::atores::sons_kokatorimon(b.novo, 11, tick - 262)
                        .for_each(&mut *tocar),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn sons(j: &crate::jogo::Jogo, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    if let Some(b) = &j.pc.berco {
        marcas_berco(b, de, ate, tocar)
    }
}

pub(crate) fn desenhar(
    t: &mut crate::tela::Tela,
    j: &crate::jogo::Jogo,
    a: &crate::atores::Atores,
) {
    if let Some(b) = &j.pc.berco {
        apresentacao_berco::mostrar(t, j, a, b)
    }
}

mod apresentacao_berco {
    use super::{casca, despedida_berco, grade_nome, Berco, Cena, Etapa};
    use crate::{
        atores::Atores,
        jogo::Jogo,
        tela::{lerp, Tela, H, INK, LIGHT, MINT, SUN, W, WHITE},
    };
    const AURAS: [u32; 4] = [0x58ebaa, 0x6cd3ff, 0xffc04d, 0xff92cf];

    fn rampa(q: f32, ini: f32, fim: f32) -> f32 {
        let u = ((q - ini) / (fim - ini)).clamp(0., 1.);
        u * u * (3. - 2. * u)
    }

    fn ceu(t: &mut Tela, q: f32) {
        t.z.fill(0.);
        for y in 0..H {
            let fundo = lerp(0x07132d, 0x183d5d, ((y.min(435) * 252) / 435) as u32);
            let c = lerp(fundo, 0x08152e, (rampa(y as f32, 425., 719.) * 255.) as u32);
            t.px[y * W..y * W + W].fill(c);
        }
        for i in 0..204i32 {
            let x = (i * 507 + i * i * 31 + 19) % 1279;
            let y = (i * 197 + i * i * 13 + 479 - (q * (0.05 + 0.02 * (i % 7) as f32)) as i32)
                .rem_euclid(690);
            let alpha = (97. + 72. * (q * 0.051 + i as f32).sin()) as u32;
            let size = 1 + (i % 3 == 0) as i32;
            if i % 17 == 0 {
                estrela(t, x, y, 4, 0x98f8ff, alpha);
            } else {
                t.caixa(x, y, size, size, 0, 0x94fcff, alpha)
            }
        }
    }

    fn estrela(t: &mut Tela, x: i32, y: i32, r: i32, c: u32, alfa: u32) {
        for dy in -r..=r {
            let l = ((r - dy.abs()) as f32 / r as f32).powi(4);
            let meio = (r as f32 * 0.73 * l) as i32;
            t.caixa(x - meio, y + dy, meio * 2 + 1, 1, 0, c, alfa);
        }
    }
    fn halo(t: &mut Tela, x: i32, y: i32, rx: i32, ry: i32, c: u32, forca: f32) {
        for j in (y - ry).max(0)..=(y + ry).min(H as i32 - 1) {
            let d = (j - y) as f32 / ry as f32;
            let a = 1. - d * d;
            let r = (a.max(0.).sqrt() * rx as f32) as i32;
            for i in (x - r).max(0)..=(x + r).min(W as i32 - 1) {
                let u = (i - x) as f32 / rx as f32;
                let f = (a - u * u).max(0.);
                let px = &mut t.px[j as usize * W + i as usize];
                *px = lerp(*px, c, (f * f * forca).min(256.) as u32);
            }
        }
    }

    fn base(t: &mut Tela, x: i32, y: i32, r: i32, c: u32, q: f32) {
        halo(t, x, y, r + r / 3, r / 3, c, 120.);
        for j in -r / 5..=r / 5 {
            let d = (5 * j) as f32 / r as f32;
            let mut k = ((y + j) as usize) * W + (x - r) as usize;
            for i in -r..=r {
                let u = i as f32 / r as f32;
                let l = (u * u + d * d).sqrt();
                let d1 = ((l - 0.94) * r as f32).abs();
                let d2 = ((l - 0.85) * r as f32).abs();
                let a = 152. * (1. - 0.2 * d1).max(0.).powi(2)
                    + 68. * (1. - 0.2 * d2).max(0.)
                    + if l <= 0.85 { 17. } else { 0. };
                if a > 0. {
                    t.px[k] = lerp(t.px[k], c, a as u32)
                }
                k += 1;
            }
        }
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::TAU / 12. + q * 0.012;
            let (s, f) = a.sin_cos();
            let (x, y) = (
                x + (f * r as f32 * 0.94) as i32,
                y + (s * r as f32 * 0.188) as i32,
            );
            if i % 3 == 0 {
                estrela(t, x, y, 4, WHITE, 220)
            } else {
                t.caixa(x - 1, y - 1, 3, 3, 1, c, 220)
            }
        }
    }

    fn constelacao(t: &mut Tela, q: f32, x: i32, y: i32, c: u32, f: f32) {
        for i in 1..=66 {
            let fase = (i as f32 * 0.391 + q * (0.006 + (i % 3) as f32 * 0.003)).fract();
            let ang = i as f32 * 3.18 + q * 0.021;
            let d = (1. - fase * 0.44) * (175. + (i * 63 % 150) as f32);
            let cx = x + (ang.cos() * d) as i32;
            let cy = y - (fase * 437. - ang.sin() * 33.) as i32;
            let alpha = (235. * f * (fase * std::f32::consts::PI).sin()) as u32;
            if i % 3 == 0 {
                estrela(t, cx, cy, 4 + i % 6, c, alpha)
            } else {
                t.caixa(cx - 1, cy, 3, 3, 1, WHITE, alpha)
            }
        }
    }

    fn ator(
        t: &mut Tela,
        a: &Atores,
        id: u32,
        anim: u8,
        q: f32,
        x: i32,
        y: i32,
        altura: f32,
        giro: f32,
    ) {
        let (w, h) = a.medidas(id);
        let escala = altura / (h.max(w * 0.49).max(1.) * 0.145 * crate::portes::fator(id));
        a.canion(id, anim, q, giro, x as f32, y as f32, escala, t);
    }

    fn faixa(t: &mut Tela, titulo: &str) {
        t.centro(640, 70, titulo, 40, WHITE);
        for i in [-1, 1] {
            t.caixa(640 + i * 363 - 53, 69, 106, 2, 1, MINT, 96);
            estrela(t, 640 + i * 296, 70, 7, SUN, 252);
        }
    }
    fn botao(t: &mut Tela, x: i32, y: i32, w: i32, h: i32, s: &str, ativo: bool, tam: i32) {
        t.caixa(x, y + 4, w, h, 12, 0x031524, 180);
        t.caixa(x, y, w, h, 12, if ativo { SUN } else { 0x49768d }, 256);
        t.caixa(
            x + 2,
            y + 2,
            w - 4,
            h - 4,
            10,
            if ativo { 0xffd777 } else { 0x132d4b },
            256,
        );
        t.centro(
            x + w / 2,
            y + h / 2,
            s,
            tam,
            if ativo { INK } else { WHITE },
        );
    }
    fn escolher(t: &mut Tela, b: &Berco, q: f32) {
        faixa(t, "Escolha um DigiOvo");
        t.centro(
            640,
            115,
            "Qual deles será o seu próximo parceiro?",
            22,
            LIGHT,
        );
        for i in 0..4usize {
            let ativo = i == b.ovo;
            let x = 72 + 288 * i as i32;
            let centro = x + 136;
            let c = AURAS[i];
            if ativo {
                halo(t, centro, 365, 213, 315, c, 96.)
            }
            t.caixa(x, 163, 272, 384, 32, 0x07152e, 116);
            t.caixa(
                x,
                156,
                272,
                384,
                32,
                if ativo { SUN } else { 0x446887 },
                255,
            );
            let l = if ativo { 4 } else { 2 };
            t.caixa(
                x + l,
                156 + l,
                272 - 2 * l,
                384 - 2 * l,
                32 - l,
                if ativo { 0x1a4054 } else { 0x0d223f },
                256,
            );
            let pulso = (q * 0.087 + i as f32).sin();
            let y = 328 + (pulso * if ativo { 7. } else { 3. }) as i32;
            halo(t, centro, y, 128, 162, c, if ativo { 148. } else { 68. });
            base(t, centro, 444, 119, c, q);
            let giro = q * if ativo { 0.024 } else { 0.005 } + i as f32 * 1.58;
            casca::pintar(t, i, centro, y, if ativo { 212. } else { 188. }, giro, 0.);
            if ativo {
                for s in [-1, 1] {
                    estrela(t, centro + s * 95, 250 - 18 * s, 8, c, 238);
                    estrela(t, centro + s * 104, 282 - 25 * s, 5, WHITE, 218);
                }
                t.caixa(centro - 32, 176, 64, 5, 2, SUN, 252)
            }
            t.centro(
                centro,
                498,
                [
                    "DigiOvo verde",
                    "DigiOvo azul",
                    "DigiOvo laranja",
                    "DigiOvo rosa",
                ][i],
                23,
                if ativo { SUN } else { WHITE },
            );
        }
        t.caixa(348, 593, 584, 63, 24, 0x05112b, 180);
        t.centro(517, 624, "Setas para escolher", 22, LIGHT);
        t.caixa(640, 607, 2, 34, 0, 0x3f6386, 185);
        t.centro(770, 624, "X  Confirmar", 22, MINT);
    }

    fn linhas(t: &mut Tela, s: &str, x: i32, mut y: i32, max: usize, tam: i32) {
        let mut linha = String::new();
        for bloco in s.lines() {
            for palavra in bloco.split_whitespace() {
                if !linha.is_empty() && linha.chars().count() + 1 + palavra.chars().count() > max {
                    t.texto(x, y, &linha, tam, WHITE);
                    y += tam + 8;
                    linha.clear()
                }
                if !linha.is_empty() {
                    linha.push(' ')
                }
                linha.push_str(palavra)
            }
            t.texto(x, y, &linha, tam, WHITE);
            y += tam + 8;
            linha.clear()
        }
    }

    fn conversa(t: &mut Tela, j: &Jogo, a: &Atores, b: &Berco, q: f32) {
        let dupla = matches!(b.cena, Cena::Derrota | Cena::Doenca);
        let x = if dupla { 440 } else { 640 };
        halo(t, x, 289, 357, 271, 0x408aaa, 138.);
        base(t, x, 401, 204, MINT, q);
        ator(
            t,
            a,
            117,
            0,
            q,
            x,
            366,
            292.,
            if dupla { 0.51 } else { -0.22 },
        );
        if dupla {
            base(t, 877, 404, 211, 0x92b2fa, q);
            ator(t, a, b.anterior, 1, q, 877, 379, 209., -0.64);
        }
        t.painel(106, 477, 1068, 178);
        t.texto(
            150,
            516,
            if j.autor.is_empty() {
                "Treinador"
            } else {
                j.autor.as_str()
            },
            26,
            SUN,
        );
        linhas(t, &j.fala, 150, 560, 61, 24);
        t.centro(1110, 617, "X", 23, MINT);
        let info = if dupla {
            format!("Vidas restantes   {}", j.f.vidas())
        } else {
            format!("Geração   {}", j.f.geracao())
        };
        t.centro(640, 65, &info, 22, LIGHT);
    }
    fn teclado(t: &mut Tela, b: &Berco, a: &Atores, q: f32) {
        t.painel(54, 48, 324, 558);
        t.centro(216, 99, "Nome do parceiro", 26, WHITE);
        base(t, 216, 302, 119, MINT, q);
        ator(t, a, b.novo, 0, q, 216, 295, 131., 0.36);
        t.caixa(80, 346, 272, 58, 12, INK, 255);
        t.centro(
            216,
            375,
            &format!("{}{}", b.nome, if q % 20. < 13. { "_" } else { "" }),
            27,
            MINT,
        );
        for (i, (x, y, c)) in grade_nome().into_iter().enumerate() {
            let ativo = i == b.escolha;
            match c {
                '<' => botao(t, x - 85, y - 26, 170, 52, "Apagar", ativo, 21),
                '>' => botao(t, x - 85, y - 26, 170, 52, "Confirmar", ativo, 21),
                _ => botao(t, x - 26, y - 24, 52, 48, &c.to_string(), ativo, 24),
            }
        }
        t.centro(740, 634, "X  Inserir       C  Apagar", 22, LIGHT);
    }

    fn nome(t: &mut Tela, j: &Jogo, b: &Berco, a: &Atores, q: f32) {
        let pergunta = matches!(b.etapa, Etapa::DecidirNome);
        faixa(
            t,
            if pergunta {
                "Seu novo parceiro"
            } else {
                "Nome do parceiro"
            },
        );
        halo(t, 640, 261, 282, 228, MINT, 87.);
        base(t, 640, 371, 235, MINT, q);
        ator(t, a, b.novo, 0, q, 640, 344, 204., 0.24);
        t.centro(640, 443, &b.nome, 32, SUN);
        t.centro(640, 505, &j.fala, 25, WHITE);
        for (i, s) in if pergunta {
            ["Trocar nome", "Manter nome"]
        } else {
            ["Reescrever", "Confirmar"]
        }
        .iter()
        .enumerate()
        {
            botao(t, 220 + 432 * i as i32, 568, 408, 80, s, b.escolha == i, 25)
        }
    }

    fn partida(t: &mut Tela, a: &Atores, b: &Berco, u: f32) {
        let caiu = b.derrota;
        let q = u + if caiu { 35. } else { 0. };
        let c = if caiu { 0x88c1ff } else { 0x66ecd9 };
        let finaliza = matches!(b.cena, Cena::Natural | Cena::Ultima);
        let brilho = rampa(q, 105., 193.);
        let ascensao = rampa(q, 209., 309.);
        let sumir = rampa(q, 279., 309.);
        let r = (229. + 25. * brilho) as i32;
        halo(t, 640, 328, 459, 322, 0x509dd6, 94.);
        if !finaliza {
            faixa(
                t,
                if caiu {
                    "Depois da batalha"
                } else {
                    "Hora de descansar"
                },
            )
        } else if q < 192. {
            t.centro(640, 82, &b.nome, 35, WHITE)
        }
        base(t, 640, 503, r, c, q);
        let intensidade = (q - 105.).max(0.) / 204.;
        constelacao(t, q, 640, 491, c, (intensidade * 3.).min(1.));
        if q < 309. {
            let (anim, quadro) = despedida_berco(b.anterior, caiu, q as u32);
            let y = 522. - 122. * ascensao;
            let altura = (280. + 43. * rampa(q, 35., 86.)) * (1. - 0.8 * sumir);
            let x = 640;
            halo(t, x, 340, 332, 295, c, brilho * 138.);
            ator(
                t,
                a,
                b.anterior,
                anim,
                quadro as f32 + q.fract(),
                x,
                y as i32,
                altura,
                0.23 + ascensao * 6.28,
            );
            let pulso = rampa(q, 174., 192.) * (1. - rampa(q, 192., 206.));
            if pulso > 0. {
                halo(t, x, 320, 437, 302, c, 190. * pulso)
            }
            if brilho > 0. {
                for i in 0..4 {
                    let u = ((q - 105.) * 0.023 + i as f32 * 0.25).fract();
                    let y = (499. - u * 371.) as i32;
                    let x = x + ((q * 0.055 - u * 4.).sin() * 121. * (1. - u)) as i32;
                    estrela(t, x, y, 9, WHITE, (186. * brilho) as u32);
                }
            }
        }
        if q >= 270. {
            let luz = rampa(q, 270., 309.) * (1. - rampa(q, 322., 395.));
            let cy = (300. - rampa(q, 328., 416.) * 312.) as i32;
            halo(t, 640, cy, 328, 317, c, 248. * luz);
            halo(t, 640, cy, 206, 199, 0xffffff, 320. * luz);
            if luz > 0. {
                let r = 9. + 94. * luz;
                estrela(t, 640, cy, r as i32, WHITE, (210. * luz) as u32);
                for i in 0..28 {
                    let ang = q * 0.014 + i as f32 * 2.399;
                    let len = r * (1. + (i % 9) as f32 * 0.38);
                    raio_luz(t, 640, cy, ang, len, luz);
                }
            }
        }
        let fade = if finaliza {
            rampa(q, 389., 439.)
        } else {
            rampa(q, 55., 70.)
        };
        if fade > 0. {
            t.dim(0x0a1932, (fade * 256.) as u32)
        }
    }

    fn raio_luz(t: &mut Tela, x: i32, y: i32, ang: f32, len: f32, f: f32) {
        for j in 0..25 {
            let u = j as f32 * 0.04;
            let r = len * u;
            let alpha = (f * (1. - u) * 133.) as u32;
            let d = ((1. - u) * 15.) as i32 + 1;
            t.caixa(
                x + (r * ang.cos()) as i32 - d / 2,
                y + (r * ang.sin()) as i32 - d / 2,
                d,
                d,
                d / 2,
                WHITE,
                alpha,
            );
        }
    }

    fn nascer(t: &mut Tela, a: &Atores, b: &Berco, q: f32) {
        let c = AURAS[b.ovo];
        let luz = rampa(q, 10., 70.);
        let abrir = rampa(q, 132., 202.);
        let aura = (1. - rampa(q, 242., 272.)) * abrir;
        let pulso = (q * 0.165).sin();
        let flutua = rampa(q, 54., 107.) * (1. - rampa(q, 189., 219.));
        let y = 340 - (flutua * (25. + 6. * pulso)) as i32;
        halo(t, 640, y, 510, 363, c, 46. + luz * 68.);
        halo(t, 640, y, 297, 286, c, 40. + luz * 104.);
        base(t, 640, 488, 238, c, q);
        constelacao(t, q, 640, 470, c, 0.36 + 0.64 * luz);
        let mut rasgo = 0_f32;
        for (i, &inst) in casca::marcas().iter().enumerate() {
            let u = (q - inst as f32) * 0.058;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            rasgo = rasgo.max(1. - u);
            for j in 0..14 {
                let ang = (i * 9 + j) as f32 * 2.399;
                let r = 70. + (1. - (1. - u) * (1. - u)) * (93. + (j % 5) as f32 * 24.);
                let x = 640 + (ang.cos() * r) as i32;
                let py = y + (ang.sin() * r - 44. * u + 76. * u * u) as i32;
                raio_luz(t, x, py, ang, 29. * (1. - u), 1. - u);
                estrela(
                    t,
                    x,
                    py,
                    (3. + 9. * (1. - u)) as i32,
                    if j % 2 == 0 { WHITE } else { c },
                    (256. * (1. - u)) as u32,
                );
            }
        }
        if q >= 202. {
            let (anim, frame) = if q < 262. {
                (28, q - 202.)
            } else {
                (11, q - 262.)
            };
            let f = rampa(q, 202., 259.);
            let (w,h)=a.medidas(b.novo);
            let escala=(118.+109.*f)/(h.max(w*0.49).max(1.)*0.145*crate::portes::fator(b.novo));
            a.eclosao(b.novo,anim,frame,escala,t);
        }
        if q < 248. {
            let giro = q * 0.017 + abrir * (q * 0.33).sin() * 0.102;
            casca::pintar(t, b.ovo, 640, y, 278. + luz * 20., giro, q);
        }
        if aura > 0. {
            let fator = (85. + (pulso + 1.) * 18.) * aura + rasgo * 90.;
            halo(t, 640, y, 230, 244, 0xfffef7, fator);
        }
        if q < 10. {
            t.dim(0x07132d, (192. * (1. - q * 0.1)) as u32)
        }
    }

    pub(super) fn mostrar(t: &mut Tela, j: &Jogo, a: &Atores, b: &Berco) {
        let q = b.q.max(0.);
        ceu(t, q);
        match b.etapa {
            Etapa::Saida => partida(t, a, b, q),
            Etapa::Fala => conversa(t, j, a, b, q),
            Etapa::Ovos => escolher(t, b, q),
            Etapa::Eclosao => nascer(t, a, b, q),
            Etapa::DecidirNome | Etapa::ConfirmarNome => nome(t, j, b, a, q),
            Etapa::Nome => teclado(t, b, a, q),
            Etapa::Volta => {
                let id = if matches!(b.cena, Cena::Derrota | Cena::Doenca) {
                    b.anterior
                } else {
                    b.novo
                };
                base(t, 640, 447, 215, MINT, q);
                ator(t, a, id, 0, q, 640, 457, 244., 0.22);
                t.dim(0x061226, (rampa(q, 0., 24.) * 256.) as u32);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn berco_sons_continuos_independem_do_passo_da_tela() {
    let mut b = Berco {
        etapa: Etapa::Saida,
        cena: Cena::Natural,
        q: 0.,
        fala: 0,
        anterior: 5,
        derrota: false,
        novo: 15,
        ovo: 1,
        escolha: 0,
        nome: "Luz".into(),
    };
    let conferir = |b: &Berco| {
        let mut seq = Vec::new();
        marcas_berco(b, 0., duracao_berco(b), &mut |id| seq.push(id));
        let mut outra = Vec::new();
        for i in 0..500 {
            marcas_berco(b, i as f32, i as f32 + 1., &mut |id| outra.push(id))
        }
        assert_eq!(seq, outra);
        seq
    };
    let sons = conferir(&b);
    assert_eq!(sons, vec![16, 16, 208, 219, 209, 210, 211]);
    b.etapa = Etapa::Eclosao;
    let sons = conferir(&b);
    assert_eq!(&sons[..2], &[212, 213]);
    assert_eq!(sons.iter().filter(|&&s| s == 214).count(), 6);
    assert!(sons.contains(&36));
    b.cena = Cena::Ultima;
    b.etapa = Etapa::Saida;
    b.derrota = true;
    assert_eq!(duracao_berco(&b), 404.);
    assert!(conferir(&b).contains(&211));
}
