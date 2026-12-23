//! Charm Perfume, EFE 36. Os pontos vêm da simulação. A onda é visual,
//! não determina alcance, dano nem a lista de alvos.
use super::*;

// Raio do primeiro dos doze setores em 25padrao, idades 1 a 20.
const RAIOS: [u16; 20] = [
    16, 30, 43, 55, 67, 79, 91, 104, 118, 134, 151, 170, 190, 210, 230, 249, 266, 282, 296, 309,
];

fn visivel((x, y): P, margem: f32) -> bool {
    x >= 30. - margem && y >= -margem && x <= 1251. + margem && y <= 647. + margem
}

fn cintilar(t: &mut Tela, (x, y): P, r: f32, luz: f32) {
    brilho(t, (x, y), r * 1.8, r * 1.8, 0xff5bdd, 114. * luz, false);
    for lado in [-1., 1.] {
        risco(t, (x, y), (x, y + lado * r), r * 0.14, 0xffede8, 173. * luz);
        risco(t, (x, y), (x + lado * r * 0.63, y), r * 0.10, 0xffcbf7, 157. * luz);
    }
    brilho(t, (x, y), 1.9, 1.9, WHITE, 240. * luz, true);
}

// Gota inclinada com duas faces, margem em sombra e reflexo fino.
// As três manchas do TIM +13C4 têm o maior brilho no bojo magenta.
fn petala(t: &mut Tela, p: P, r: f32, giro: f32, luz: f32) {
    let (s, c) = giro.sin_cos();
    let margem = r + 2.;
    for y in ((p.1 - margem) as i32).max(0)..((p.1 + margem) as i32).min(647) {
        for x in ((p.0 - margem) as i32).max(30)..((p.0 + margem) as i32).min(1251) {
            let dx = x as f32 - p.0;
            let dy = y as f32 - p.1;
            let v = (dy * c - dx * s) / r;
            if v.abs() >= 1. { continue; }
            let u = (dx * c + dy * s) / r + 0.21 * v * v;
            let largura = (1. - v * v).sqrt() * (0.59 + v * 0.29);
            let borda = (largura - u.abs()) * r;
            if borda <= 0. { continue; }
            let (cor, a) = if borda < 1.1 {
                (0x830660, 130.)
            } else if (u + 0.32).abs() < 0.12 && (v + 0.05).abs() < 0.29 {
                (0xffdeff, 216.)
            } else if u < 0.10 - v * 0.27 {
                (0xff66d7, 184.)
            } else {
                (0xd0009e, 163.)
            };
            let px = &mut t.px[y as usize * W + x as usize];
            *px = lerp(*px, cor, (borda.min(1.) * luz * a) as u32);
        }
    }
}

fn preparar_gota(t: &mut Tela, p: P, idade: i32) {
    if !(1..=15).contains(&idade) || !visivel(p, 30.) { return; }
    let q = idade as f32;
    let luz = (0.48 + 0.52 * suave(1., 5., q)) * (1. - suave(9., 16., q));
    let r = 5. + 4.6 * suave(0., 8., q);
    let a = 0.74 * (0.53 * q).sin();
    brilho(t, p, 2.4 * r, 2.7 * r, 0xe410b4, 76. * luz, false);
    petala(t, p, r, a, luz);
    let lado = (q * 0.77).cos();
    let h = (p.0 + lado * (r + 4.), p.1 - 0.82 * r);
    brilho(t, h, 2.3, 2.3, 0xff9ff8, 151. * luz, true);
    if lado.abs() > 0.68 {
        cintilar(t, h, 4.6, luz * suave(0.68, 1., lado.abs()));
    }
}

fn anel(t: &mut Tela, p: P, idade: i32) {
    if !(1..=20).contains(&idade) || !visivel(p, 165.) { return; }
    let r = RAIOS[(idade - 1) as usize] as f32 * 0.435;
    let q = idade as f32;
    let luz = (0.54 + 0.46 * suave(1., 6., q)) * (1. - suave(16., 21., q));
    let fase = q * 0.065;
    let passo = PI / 6.;
    let ponto = |a: f32, d: f32| (p.0 + d * a.cos(), p.1 + 0.6 * d * a.sin());
    // Abrir o centro desde o início. Cada setor tem uma face rosa e
    // um fio de luz na borda, sem pintar o disco inteiro sobre o ator.
    brilho(t, p, r * 1.12, r * 0.7, 0xff54cf, 38. * luz, false);
    let forca = suave(8., 54., r);
    for i in 0..12 {
        let a = fase + i as f32 * passo;
        let pulso = 0.5 + 0.5 * (3. * a + q * 0.32).cos();
        let k = (0.63 + 0.37 * pulso) * luz;
        let borda = (r, r * 0.60);
        let d = (2. + pulso * 5.) * forca;
        let interno = (r - d, (r - d) * 0.6);
        let centro = ponto(a + passo * 0.5, r - d * 0.5);
        brilho(t, centro, 5. + 0.38 * r, 5. + 0.24 * r, 0xf522bd, 81. * k, false);
        arco(t, p, interno, a - 0.03, a + passo, 0xa60589, 98. * k);
        arco(t, p, borda, a, a + passo, 0xff53d4, 193. * k);
        arco(t, p, (r + 1., r * 0.6 + 1.), a + 0.06, a + 0.38, 0xffdef9, 188. * k);
        if i % 2 == 0 && r > 24. {
            petala(t, ponto(a, r + 1.), 6. + 4. * pulso, a + 0.95, k * forca);
        } else if r > 25. {
            cintilar(t, ponto(a, r), 4. + 5. * pulso, k * forca);
        }
    }
}

fn contato(t: &mut Tela, p: P, idade: i32) {
    if !(1..=9).contains(&idade) || !visivel(p, 85.) { return; }
    let q = idade as f32;
    let luz = 1. - suave(4., 10., q);
    let raio = 13. + 48. * (1. - (1. - q * 0.1).powi(2));
    let fase = q * 0.15;
    brilho(t, p, 44., 37., 0xff67c8, 115. * luz, false);
    cintilar(t, p, 18., 1. - suave(1., 5., q));
    for i in 0..6 {
        let a = fase + i as f32 * PI / 3.;
        let (s, c) = a.sin_cos();
        let ponto = |d: f32| (p.0 + c * d, p.1 + s * d * 0.82);
        let r = if i % 2 == 0 { raio } else { raio * 0.76 };
        let fim = ponto(r);
        risco(t, fim, ponto(0.62 * r), 2.5, 0xe4229b, luz * 118.);
        risco(t, fim, ponto(0.76 * r), 0.9, 0xffdef9, luz * 155.);
        if i % 2 == 0 {
            cintilar(t, fim, 10. - q * 0.4, luz);
        } else {
            petala(t, fim, 8. - q * 0.23, a - 1.55, luz);
        }
    }
}

pub(super) fn desenhar(
    t: &mut Tela,
    particulas: impl Iterator<Item = (P, i32)>,
    onda: Option<(P, i32)>,
    contatos: impl Iterator<Item = (P, i32)>,
) {
    for (p, idade) in particulas {
        preparar_gota(t, p, idade);
    }
    if let Some((p, idade)) = onda {
        anel(t, p, idade);
    }
    for (p, idade) in contatos {
        contato(t, p, idade);
    }
}

