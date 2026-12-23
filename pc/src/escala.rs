//! Duas malhas vistas pela mesma câmera. A escala é calculada uma vez por
//! par, nunca por silhueta. Os números da ficha são os marcadores do disco,
//! não as dimensões da pose (que incluem orelhas, chifres, armas e asas).
use crate::{atores::Atores, jogo::Jogo, tela::*};

fn porte(id: u32, (d, h): (f32, f32)) -> (f32, f32) {
    let fator = crate::portes::fator(id);
    (d * fator, h * fator)
}

const VAZIO: u32 = 0xff000000;
#[derive(Clone, Copy)]
struct Figura {
    id: u32,
    tamanho: (f32, f32),
    x: f32,
    angulo: f32,
    pose: u8,
    tempo: f32,
    luta: Option<bool>,
}

// Uma margem para o contorno, sem contar pixels de fundo no filtro de bordas.
// O visor usa cobertura 2x2. Na batalha há um só passe, pois a reação aos
// comandos deve acompanhar a animação mesmo em máquinas de menor potência.
struct Silhueta {
    px: Vec<u32>,
    w: usize,
    h: usize,
    n: usize,
    // Distâncias até as extremidades da animação na tela, em pixels.
    esquerda: f32,
    direita: f32,
    alto: f32,
    base: usize,
}
fn preparar(a: &Atores, f: Figura, passo: f32) -> Silhueta {
    let n = if f.luta.is_some() { 1 } else { 2 };
    let w = ((f.tamanho.0 * passo).ceil() as usize + 8) * n;
    let h = ((f.tamanho.1 * passo).ceil() as usize + 8) * n;
    let mut px = vec![VAZIO; w * h];
    let mut z = vec![0.; w * h];
    a.na_escala(
        f.id,
        f.pose,
        f.tempo,
        f.angulo,
        (w / 2) as f32,
        (h - 4 * n) as f32,
        passo * crate::portes::fator(f.id) * n as f32,
        w,
        h,
        &mut px,
        &mut z,
        f.luta,
    );
    let base = px.iter().rposition(|p| *p != VAZIO).unwrap_or(0) / w / n;
    let (mut esquerda, mut direita, mut alto) = (0., 0., 0.);
    if f.luta.is_some() {
        let inicio = px.iter().position(|p| *p != VAZIO).unwrap_or(0) / w;
        alto = (base + 1 - inicio) as f32;
        let (mut x1, mut x2) = (w, 0);
        for linha in px.chunks_exact(w).take(base + 1).skip(inicio) {
            if let Some(x) = linha[..x1].iter().position(|&p| p != VAZIO) {
                x1 = x
            }
            if let Some(x) = linha[x2..].iter().rposition(|&p| p != VAZIO) {
                x2 += x
            }
        }
        esquerda = x1 as f32 - (w / 2) as f32;
        direita = (x2 + 1) as f32 - (w / 2) as f32;
    }
    Silhueta {
        px,
        w,
        h,
        n,
        esquerda,
        direita,
        alto,
        base,
    }
}

fn pintar(t: &mut Tela, s: &Silhueta, x: f32, chao: i32, clarão: u32) {
    let (w, h, n, px) = (s.w, s.h, s.n, &s.px);
    let x0 = x.round() as i32 - (w / n / 2) as i32;
    let y0 = chao - s.base as i32;
    for y in 1..=s.base.min(h / n - 2) {
        let yp = (y0 + y as i32) as usize;
        if yp >= H {
            continue;
        }
        for x in 1..w / n - 1 {
            let xp = (x0 + x as i32) as usize;
            if xp >= W {
                continue;
            }
            let i = n * (y * w + x);
            let k = yp * W + xp;
            let b = t.px[k];
            let p = if n == 2 {
                [px[i], px[i + 1], px[i + w], px[i + w + 1]]
            } else {
                [px[i - 1], px[i + 1], px[i - w], px[i + w]]
            };
            if px[i] == VAZIO && p == [VAZIO; 4] {
                continue;
            }
            let color = |q| if q == VAZIO { b } else { q };
            let c = p.map(color);
            let media = lerp(lerp(c[0], c[1], 128), lerp(c[2], c[3], 128), 128);
            t.px[k] = if n == 2 {
                media
            } else {
                let v = color(px[i]);
                let peso = if (v & 0xff00).abs_diff(media & 0xff00) > 0x2800 {
                    102
                } else {
                    24
                };
                lerp(lerp(v, media, peso), 0xfff9cd, clarão)
            };
        }
    }
}

fn mostrar(t: &mut Tela, a: &Atores, f: Figura, passo: f32, chao: i32) {
    let s = preparar(a, f, passo);
    let base = chao - (s.h / s.n) as i32 + 4 + s.base as i32;
    let r = (f.tamanho.0.min(f.tamanho.1 * 1.2) * passo * 0.42).clamp(10., 168.);
    t.sombra(f.x, (base - 2) as f32, r, 166.);
    pintar(t, &s, f.x, base, 0);
}

pub fn comparar(t: &mut Tela, a: &Atores, j: &Jogo, id: u32) {
    let (dt, ht) = porte(0, a.medidas(0));
    let (dm, hm) = porte(id, a.medidas(id));
    if dt.min(ht).min(dm).min(hm) <= 0. {
        t.centro(872, 320, "Modelo indisponível", 24, WHITE);
        return;
    }
    // O giro completo cabe nos dois espaços. Reservar largura para os nomes
    // também quando um bebê é comparado a um adulto ou a um monstro gigante.
    let passo = (370. / ht.max(hm))
        .min(604. / (dt + dm))
        .min(460. / dm)
        .min(348. / dt);
    let (wt, wm) = ((dt * passo).max(144.), (dm * passo).max(256.));
    let sobra = 604. - wt - wm;
    let x0 = 570. + wt * 0.5 + sobra * 0.20;
    let x1 = 1214. - wm * 0.5 - sobra * 0.30;
    let chao = 523;
    let razao = format!("{:.2} × a altura do treinador", hm / ht).replace('.', ",");
    t.caixa(490, 25, 764, 607, 22, INK, 151);
    t.caixa(520, 25, 58, 4, 2, MINT, 256);
    t.texto(520, 64, "Porte em jogo", 31, WHITE);
    t.texto(
        521,
        97,
        "Proporções do jogo   •   Porte segundo a wiki   •   Pose de repouso",
        17,
        LIGHT,
    );
    t.caixa(935, 44, 291, 43, 14, NAVY, 252);
    t.centro(1080, 65, &razao, 19, SUN);

    // A graduação mede frações da altura do treinador. A projeção de frente
    // impede que a profundidade da cauda altere a leitura vertical ao girar.
    let unidade = ht * passo;
    let div = if unidade >= 190. {
        8
    } else if unidade >= 94. {
        4
    } else {
        2
    };
    for i in 1..=48 {
        let y = chao - (i as f32 * unidade / div as f32).round() as i32;
        if y < 137 {
            break;
        }
        let maior = i % div == 0;
        let cor = if maior { MINT } else { LIGHT };
        t.caixa(563, y, 658, 1, 0, cor, if maior { 102 } else { 31 });
        t.caixa(
            if maior { 549 } else { 555 },
            y,
            if maior { 17 } else { 11 },
            2,
            1,
            cor,
            if maior { 242 } else { 122 },
        );
        if maior {
            t.centro(527, y, &format!("{}×", i / div), 16, MINT)
        }
    }
    t.caixa(563, 134, 1, 390, 0, LIGHT, 120);
    t.caixa(550, chao, 671, 2, 1, LIGHT, 184);
    for (x, id, tam, cor) in [(x0, 0, (dt, ht), MINT), (x1, id, (dm, hm), SUN)] {
        let y = chao - (tam.1 * passo).round() as i32;
        let meia = (tam.0 * passo * 0.4).clamp(24., 163.) as i32;
        t.caixa(x as i32 - meia, y, 2 * meia, 2, 1, cor, 220);
        t.caixa(x as i32 - meia, y - 4, 2, 10, 1, cor, 256);
        t.caixa(x as i32 + meia - 2, y - 4, 2, 10, 1, cor, 256);
        mostrar(
            t,
            a,
            Figura {
                id,
                tamanho: tam,
                x,
                angulo: j.giro,
                pose: 0,
                tempo: 0.,
                luta: None,
            },
            passo,
            chao,
        );
        t.caixa(x as i32 - 23, 546, 46, 3, 1, cor, 256);
        let nome = j.nome(id);
        t.centro(
            x as i32,
            571,
            nome,
            if nome.chars().count() > 15 { 19 } else { 22 },
            WHITE,
        );
        let legenda = if id == 0 {
            "Referência".to_string()
        } else {
            crate::portes::legenda(id)
        };
        t.centro(
            x as i32,
            603,
            &legenda,
            if legenda.chars().count() > 30 { 14 } else { 16 },
            cor,
        );
    }
}

type P = (f32, f32);
const PI: f32 = std::f32::consts::PI;
fn suave(a: f32, b: f32, v: f32) -> f32 {
    let x = ((v - a) / (b - a)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn entre(a: P, b: P, v: f32) -> P {
    (a.0 + (b.0 - a.0) * v, a.1 + (b.1 - a.1) * v)
}
fn brilho(t: &mut Tela, p: P, rx: f32, ry: f32, cor: u32, alfa: f32, forte: bool) {
    if rx < 0.4 || ry < 0.4 || alfa <= 0. {
        return;
    }
    // O HUD é pintado depois da arena. Uma faixa de corte sob os
    // painéis também apagava o topo dos anéis no meio da tela.
    for y in ((p.1 - ry) as i32).max(0)..((p.1 + ry).ceil() as i32).min(647) {
        let dy = ((y as f32 - p.1) / ry).powi(2);
        for x in ((p.0 - rx) as i32).max(30)..((p.0 + rx).ceil() as i32).min(1251) {
            let r = 1. - dy - ((x as f32 - p.0) / rx).powi(2);
            if r <= 0. {
                continue;
            }
            let f = if forte {
                (r * rx.min(ry)).min(1.)
            } else {
                r * r
            };
            let k = y as usize * W + x as usize;
            t.px[k] = lerp(t.px[k], cor, (f * alfa) as u32);
        }
    }
}
fn risco(t: &mut Tela, a: P, b: P, r: f32, cor: u32, alfa: f32) {
    let n = ((a.0 - b.0).abs().max((a.1 - b.1).abs()) + 1.) as i32;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let esp = 0.72 + r * (1. - k);
        brilho(t, entre(a, b, k), esp, esp, cor, alfa, true)
    }
}
fn arco(t: &mut Tela, p: P, r: P, inicio: f32, fim: f32, cor: u32, alfa: f32) {
    let n = ((fim - inicio).abs() * r.0.abs().max(r.1) * 0.8) as i32 + 1;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let (s, c) = (inicio + (fim - inicio) * k).sin_cos();
        let esp = 0.76 + 1.6 * (PI * k).sin();
        brilho(t, (p.0 + r.0 * c, p.1 + r.1 * s), esp, esp, cor, alfa, true)
    }
}

fn disparo(
    t: &mut Tela,
    origem: P,
    alvo: P,
    tempo: f32,
    especial: bool,
    paleta: (u32, u32),
    desvio: f32,
) {
    if !(0.02..0.415).contains(&tempo) {
        return;
    }
    let (cor, meio) = paleta;
    let carga = suave(0.02, 0.17, tempo);
    let viagem = ((tempo - 0.17) / 0.23).clamp(0., 1.);
    let raio = if especial { 26. } else { 18. } * carga;
    let curva = |k: f32| {
        let (x, y) = entre(origem, alvo, k);
        (x, y + desvio * (k * PI).sin())
    };
    let p = curva(viagem);
    if viagem > 0. {
        for i in (1..=68).rev() {
            let f = i as f32 / 69.;
            let k = (viagem - f * 0.34).max(0.);
            let q = curva(k);
            let r = raio * (1. - f);
            if i % 4 == 0 {
                brilho(t, q, r * 2.1, r * 1.6, cor, 136., false)
            }
            brilho(t, q, r + 3., r * 0.72, cor, 185., true);
            brilho(t, q, r + 2., r * 0.49, meio, 176., true);
            brilho(t, q, r + 1., r * 0.21, WHITE, 196., true);
            let dy = (tempo * 32. + f * 7.).sin() * raio * 1.38;
            brilho(
                t,
                (q.0, q.1 + dy),
                r * 0.32 + 2.,
                r * 0.19,
                WHITE,
                142.,
                true,
            );
            if i % 11 == 0 {
                brilho(
                    t,
                    (q.0, q.1 - dy * 1.4),
                    r * 0.19,
                    r * 0.19,
                    meio,
                    232.,
                    true,
                )
            }
        }
    }
    brilho(t, p, raio * 3.1, raio * 3.1, cor, 160., false);
    brilho(t, p, raio, raio, cor, 250., true);
    brilho(t, p, raio * 0.85, raio * 0.85, meio, 250., true);
    brilho(t, p, raio * 0.59, raio * 0.59, WHITE, 252., true);
    for i in 0..3 {
        let f = tempo * 18. + i as f32 * PI * 2. / 3.;
        arco(t, p, (raio * 1.4, raio * 1.4), f, f + 1.52, meio, 170.);
    }
}

fn impacto(t: &mut Tela, p: P, tempo: f32, defesa: bool, especial: bool) {
    let k = (tempo - 0.364) / 0.245;
    if !(0.0..1.0).contains(&k) {
        return;
    }
    let tinta = if defesa {
        MINT
    } else if especial {
        0xff8344
    } else {
        SUN
    };
    let a = (1. - k) * 242.;
    let r = (if especial { 108. } else { 77. }) * (1. - (1. - k).powi(3));
    brilho(t, p, 116., 116., tinta, a * 0.65, false);
    brilho(t, p, 39. * (1. - k), 39. * (1. - k), WHITE, a, true);
    for i in 0..11 {
        let ang = i as f32 * 2. * PI / 11. + k * 0.18 + (i as f32 * 1.44).sin() * 0.21;
        let (s, c) = ang.sin_cos();
        let d = r * (1.11 + 0.28 * (i as f32 * 1.93).cos());
        let q = (p.0 + c * d, p.1 + s * d);
        risco(
            t,
            entre(p, q, k * k),
            q,
            if i % 2 == 0 { 6. } else { 3. } * (1. - k),
            if i % 3 == 0 { WHITE } else { tinta },
            a,
        );
        brilho(
            t,
            (p.0 + c * d * 1.22, p.1 + s * d * 1.22),
            3.7,
            3.7,
            WHITE,
            a,
            true,
        )
    }
    arco(t, p, (r * 0.91, r * 0.91), 0., PI * 2., WHITE, a * 0.68)
}

fn escudo(t: &mut Tela, p: P, r: f32, dir: f32, tempo: f32, forca: f32) {
    let cor = 0x4ee2fa;
    brilho(t, p, 0.42 * r, 1.1 * r, cor, 92. * forca, false);
    let ciclo = tempo * 2.;
    for i in 0..3 {
        let k = (i as f32 * 0.33 + ciclo).fract();
        arco(
            t,
            (p.0 - dir * r * 0.24, p.1),
            (dir * r * (0.28 + 0.14 * k), r * (0.87 + 0.16 * k)),
            -1.45,
            1.45,
            cor,
            (1. - k) * 205. * forca,
        );
    }
    arco(
        t,
        (p.0 - dir * r * 0.24, p.1),
        (dir * r * 0.29, r * 0.9),
        -1.45,
        1.45,
        WHITE,
        161. * forca,
    )
}

fn energia(t: &mut Tela, a: P, b: P, tempo: f32, especial: bool, tipo: usize, tecnica: usize) {
    let paleta = match (tecnica, tipo) {
        (97 | 99 | 110, _) | (_, 4) => (0x477bff, 0x89f8ff),
        (66 | 93 | 101 | 112, _) | (_, 2) => (0x6482ff, 0xfff583),
        (_, 0) => (0xff5627, 0xffdb42),
        (_, 1) => (0xff9d3b, 0xffeb8f),
        (_, 3) => (0x34ce8a, 0xc2ff5b),
        (_, 5) => (0x5738d5, 0xfa8bff),
        (_, 6) => (0xab5b3f, 0xffc857),
        _ => (0x1ddadf, 0x98ffff),
    };
    let (cor, luz) = paleta;
    let k = ((tempo - 0.17) / 0.23).clamp(0., 1.);
    let p = entre(a, b, k);
    let dir = (b.0 - a.0).signum();
    if tempo > 0.42 {
        return;
    }
    if tempo < 0.17 {
        disparo(t, a, b, tempo, especial, paleta, -32.);
        return;
    }
    match tecnica {
        1 | 5 | 25 | 27 | 67 | 86 | 106 => {
            // O centro do feixe é branco. As bordas se fecham depois do pulso.
            let r = if especial { 16. } else { 9. };
            let cauda = entre(a, b, suave(0.32, 0.42, tempo));
            let frente = entre(a, b, suave(0.17, 0.39, tempo));
            risco(t, cauda, frente, r * 1.6, cor, 45.);
            risco(t, cauda, frente, r, luz, 230.);
            risco(t, cauda, frente, r * 0.48, WHITE, 245.);
            brilho(t, frente, 44., 44., luz, 193., false);
            for i in 0..4 {
                let ponto = entre(cauda, frente, (tempo * 5. + i as f32 * 0.25).fract());
                arco(t, ponto, (r * 0.66, r * 1.65), 0., PI * 2., luz, 145.);
            }
        }
        8 | 10 | 11 | 12 | 66 | 76 | 93 | 101 | 112 => {
            let mut de = a;
            let fase = (tempo * 30.).floor() * 2.47;
            for i in 1..=13 {
                let mut q = entre(a, p, i as f32 / 13.);
                if i < 13 {
                    q.1 += ((i as f32 * 7.9 + fase).sin() * 15. + 8.)
                        * if i % 2 == 1 { 1. } else { -1. }
                }
                risco(t, de, q, 7., cor, 63.);
                risco(t, de, q, 4., luz, 183.);
                risco(t, de, q, 1.9, WHITE, 239.);
                if i % 4 == 0 {
                    risco(t, q, (q.0 - dir * 23., q.1 + 32.), 2., WHITE, 173.)
                }
                de = q;
            }
            brilho(t, p, 36., 36., luz, 193., false)
        }
        13..=15 | 70 | 84 => {
            for i in 0..3 {
                let f = i as f32;
                let q = entre(a, b, (k - f * 0.1).max(0.));
                let h = 37. - 8. * f;
                arco(t, q, (h * dir, h * 1.37), -1.45, 1.45, 0x51efcb, 216.);
                arco(t, q, ((h + 3.) * dir, h * 1.43), -1.40, 1.40, WHITE, 186.);
            }
        }
        21 | 23 | 71 | 113..=120 => {
            for i in 0..8 {
                let f = i as f32;
                let mut q = entre(a, b, (k - f * 0.038).max(0.));
                q.1 -= ((f + 1.) * 2.1).sin() * (k * PI).sin() * 32.;
                let r = 21. - f * 2.;
                brilho(t, q, r, r, 0x4fcbff, 73., true);
                arco(t, q, (r, r), 0., PI * 2., 0x8af4ff, 139.);
                arco(t, q, (r * 0.72, r * 0.72), -2.74, -1.64, WHITE, 219.);
            }
        }
        32 | 33 | 35 | 36 | 72 | 98 => {
            for i in 0..25 {
                let f = i as f32;
                let (s, c) = (f * 2.4 + tempo * 11.).sin_cos();
                let q = entre(a, b, (k - f * 0.015).max(0.));
                let q = (q.0 + f * c, q.1 + s * f * 1.94);
                brilho(t, q, 20., 20., cor, 127., false);
                risco(t, q, (q.0 + 9. * c, q.1 + 10. * s), 4., luz, 255.)
            }
        }
        16..=19 | 22 | 88 | 110 => {
            for i in 0..5 {
                let f = i as f32;
                let mut q = entre(a, b, (k - f * 0.048).max(0.));
                q.1 += (f * 4.4).sin() * 27.;
                let ponta = (q.0 + dir * 23., q.1);
                risco(t, q, ponta, 12., cor, 196.);
                risco(t, q, (q.0 - dir * 23., q.1), 11., luz, 221.);
                risco(t, (q.0 - dir * 20., q.1), ponta, 2., WHITE, 241.);
            }
        }
        _ => disparo(t, a, b, tempo, especial, paleta, -32.),
    }
}

// A silhueta de cada quadro determina o limite de contato, sem alterar o
// tamanho dos lutadores. O alcance e a decisão de acertar vêm do combate.
pub fn luta(t: &mut Tela, a: &Atores, j: &Jogo) {
    if j.f.original {
        classica(t, a, j, 3.);
        return;
    }
    let Some(l) = j.luta.as_ref() else { return };
    let ids = [j.f.amigo, l.ativo().id];
    let medidas = [0, 1].map(|i| porte(ids[i], a.espaco_luta(ids[i], i == 0)));
    let w = medidas[0].0.max(medidas[1].0);
    let h = medidas[0].1.max(medidas[1].1);
    if w.min(h) <= 0. {
        return;
    }
    let passo = (482. / w).min(309. / h);
    let golpe = matches!(l.fase, 1 | 2) && l.acao == 0;
    let tempo = if golpe { l.tempo } else { 0. };
    let atacante = usize::from(l.fase == 2);
    let alvo = 1 - atacante;
    let dir = if atacante == 0 { 1. } else { -1. };
    let tiro = match l.atual {
        24
        | 26
        | 37
        | 38
        | 43..=48
        | 55
        | 57
        | 62
        | 75
        | 79
        | 81
        | 83
        | 95
        | 100
        | 102
        | 105
        | 255 => false,
        _ => l.especial || l.alcance > 0. || matches!(l.atual, 12 | 21),
    };
    let resolvido = golpe && tempo >= 0.399;
    let bloqueio = l.defesa && alvo == 0 && !l.especial && !l.acertou;
    let esquiva = resolvido && !l.acertou && !bloqueio;
    let s = [0, 1].map(|i| {
        let vez = golpe && i == atacante;
        preparar(
            a,
            Figura {
                id: ids[i],
                tamanho: medidas[i],
                x: 0.,
                angulo: 0.,
                pose: if vez { 2 } else { 0 },
                tempo: if vez { tempo.min(0.799) } else { j.tempo },
                luta: Some(i == 0),
            },
            passo,
        )
    });
    // Descrevem lados opostos de uma pequena órbita em torno do centro.
    // A distância comandada continua independente do avanço durante o golpe.
    let (seno, cosseno) = (j.tempo * 1.37).sin_cos();
    let lateral = 14. * (j.tempo * 0.86).sin();
    let largura = medidas.map(|m| m.0 * passo);
    let minimo = ((largura[0] + largura[1]) * 0.5 + 93.).max(395.);
    let maximo = 1110. - largura[0].max(largura[1]);
    let abertura = minimo + (maximo - minimo) * l.distancia.clamp(0., 1.) + 17. * cosseno;
    let mut x = [
        640. - abertura * 0.5 + lateral,
        640. + abertura * 0.5 + lateral,
    ];
    let mut piso = [461. + 12. * seno, 461. - 12. * seno];
    let prepara = suave(0., 0.11, tempo) * (1. - suave(0.11, 0.22, tempo));
    let avanco = suave(0.11, 0.392, tempo) * (1. - suave(0.47, 0.805, tempo));
    let recuo = suave(0.393, 0.48, tempo) * (1. - suave(0.50, 0.774, tempo));
    x[atacante] -= dir * prepara * 21.;
    if tiro {
        x[atacante] -= dir * suave(0.165, 0.21, tempo) * (1. - suave(0.212, 0.44, tempo)) * 18.;
    } else {
        let livre = x[1] + s[1].esquerda - x[0] - s[0].direita;
        x[atacante] += dir * avanco * (livre - 9.).max(0.);
        piso[atacante] += (piso[alvo] - piso[atacante]) * avanco;
    }
    x[alvo] += dir
        * recuo
        * if esquiva {
            65.
        } else if bloqueio {
            6.
        } else {
            33.
        };
    if esquiva {
        piso[alvo] -= 26. * recuo
    }
    for i in 0..2 {
        x[i] = x[i].clamp(34. - s[i].esquerda, 1246. - s[i].direita);
    }
    let espaco = x[1] + s[1].esquerda - x[0] - s[0].direita;
    if espaco < 8. {
        x[atacante] -= dir * (8. - espaco)
    }
    let mut base = piso;
    let salto = suave(0.14, 0.29, tempo) * (1. - suave(0.30, 0.45, tempo));
    if !tiro {
        base[atacante] -= salto * 15.
    }
    if resolvido && l.acertou {
        base[alvo] -= recuo * 12.
    }
    for i in 0..2 {
        let cx = x[i] + (s[i].esquerda + s[i].direita) * 0.5;
        let rx = ((s[i].direita - s[i].esquerda) * 0.60).clamp(24., 199.);
        brilho(
            t,
            (cx, piso[i] - 3.),
            rx,
            rx * 0.135 + 5.,
            0x0c0924,
            175.,
            false,
        );
        base[i] = base[i].max(134. + s[i].alto);
    }
    let clarão = if resolvido && l.acertou {
        (151. * (1. - suave(0.4, 0.516, tempo))) as u32
    } else {
        0
    };
    for i in [alvo, atacante] {
        pintar(
            t,
            &s[i],
            x[i],
            base[i].round() as i32,
            if i == alvo { clarão } else { 0 },
        )
    }
    let contato = |i: usize| -> P {
        let ponta = if i == 0 { s[i].direita } else { s[i].esquerda };
        (x[i] + ponta, base[i] - s[i].alto * 0.53)
    };
    let origem = contato(atacante);
    let vitima = contato(alvo);
    let mut ponto = (vitima.0 + dir * 9., vitima.1);
    if bloqueio {
        ponto.0 -= dir * 21.
    }
    if esquiva {
        ponto.0 -= dir * 63.;
        ponto.1 += 25.;
    }
    if l.defesa {
        let p = contato(0);
        escudo(
            t,
            (p.0 + 12., p.1),
            (s[0].alto * 0.50).clamp(36., 125.),
            1.,
            j.tempo,
            if bloqueio { 1. } else { 0.70 },
        );
    }
    if golpe && tiro {
        energia(
            t,
            (origem.0 - dir * 6., origem.1),
            ponto,
            tempo,
            l.especial,
            l.tipo,
            l.atual,
        );
    } else if (0.19..0.41).contains(&tempo) {
        let k = (tempo - 0.19) / 0.22;
        let r = 34. * (PI * k).sin();
        for n in -1..=1 {
            let a = (
                origem.0 - dir * s[atacante].alto * 0.44,
                origem.1 + n as f32 * 26.,
            );
            risco(
                t,
                a,
                (a.0 - dir * r * (2.0 - n as f32 * 0.5), a.1 + 5.),
                2.,
                WHITE,
                113.,
            );
        }
    }
    if resolvido && (l.acertou || bloqueio) {
        impacto(t, ponto, tempo, bloqueio, l.especial)
    } else if esquiva && tempo < 0.57 {
        let k = (tempo - 0.399) / 0.171;
        arco(
            t,
            (ponto.0 - 29. * dir, ponto.1),
            (dir * (27. + 19. * k), 50.),
            -1.23,
            1.23,
            WHITE,
            175. * (1. - k),
        )
    }
}

// A câmera clássica olha para o chão da própria ilha. A projeção de campo
// mantém profundidade e ângulo mesmo quando os dois se cruzam em diagonal.
// O retângulo do personagem serve para os contatos e os números flutuantes.
fn figura_campo(a: &Atores, f: Figura, zoom: f32, compressao: f32) -> Silhueta {
    let w = (f.tamanho.0 * zoom * 0.29 + 48.).ceil().clamp(180., 800.) as usize;
    let h = (f.tamanho.1 * zoom * 0.29 + w as f32 * 0.45 + 64.)
        .ceil()
        .clamp(240., 850.) as usize;
    let mut px = vec![VAZIO; w * h];
    let mut z = vec![0.; w * h];
    a.desenhar(
        f.id,
        f.pose,
        f.tempo,
        f.angulo,
        (w / 2) as f32,
        h as f32 * 0.66,
        zoom,
        w,
        h,
        &mut px,
        &mut z,
    );
    let inicio = px.iter().position(|&p| p != VAZIO).unwrap_or(0) / w;
    let base = px.iter().rposition(|&p| p != VAZIO).unwrap_or(0) / w;
    let mut x1 = w;
    let mut x2 = 0;
    for linha in px.chunks_exact(w).take(base + 1).skip(inicio) {
        if let Some(x) = linha[..x1].iter().position(|&c| c != VAZIO) {
            x1 = x
        }
        if let Some(x) = linha[x2..].iter().rposition(|&c| c != VAZIO) {
            x2 += x
        }
    }
    if x1 > x2 {
        x1 = w / 2;
        x2 = x1
    }
    let altura = base + 1 - inicio;
    // O tempo de transformação é do estado de batalha. Ancorar nos pés
    // evita deslocar a sombra durante o efeito e ao recuperar a forma.
    let alto = (altura as f32 * (1. - 0.82 * compressao.clamp(0., 1.)))
        .round()
        .max(1.) as usize;
    if alto < altura {
        for i in 0..alto {
            let src = base - i * altura / alto;
            let dest = base - i;
            px.copy_within(src * w..(src + 1) * w, dest * w);
        }
        px[inicio * w..(base + 1 - alto) * w].fill(VAZIO);
    }
    Silhueta {
        px,
        w,
        h,
        n: 1,
        base,
        alto: alto as f32,
        esquerda: x1 as f32 - (w / 2) as f32,
        direita: (x2 + 1) as f32 - (w / 2) as f32,
    }
}

// As animações ATC só contêm repouso, marcha e ataque. Na derrota,
// tombamos a silhueta renderizada. Achatamento permanece um efeito distinto.
fn queda(s: Silhueta, angulo: f32) -> Silhueta {
    let (sn, cs) = angulo.sin_cos();
    let larg = s.direita - s.esquerda;
    let cx = (s.w / 2) as f32 + (s.esquerda + s.direita) * 0.5;
    let cy = s.base as f32 + 1. - s.alto * 0.5;
    let w = ((cs.abs() * larg + sn.abs() * s.alto).ceil() as usize + 6).next_multiple_of(2);
    let h = (sn.abs() * larg + cs.abs() * s.alto).ceil() as usize + 6;
    let mut px = vec![VAZIO; w * h];
    for (i, p) in px.iter_mut().enumerate() {
        let x = (i % w) as f32 + 0.5 - w as f32 * 0.5;
        let y = (i / w) as f32 + 0.5 - h as f32 * 0.5;
        let a = (cx + x * cs + y * sn).floor() as i32;
        let b = (cy - x * sn + y * cs).floor() as i32;
        if a >= 0 && b >= 0 && a < s.w as i32 && b < s.h as i32 {
            *p = s.px[b as usize * s.w + a as usize]
        }
    }
    let ini = px.iter().position(|&p| p != VAZIO).unwrap_or(0) / w;
    let base = px.iter().rposition(|&p| p != VAZIO).unwrap_or(0) / w;
    Silhueta {
        px,
        w,
        h,
        n: 1,
        base,
        alto: (base + 1 - ini) as f32,
        esquerda: 3. - w as f32 * 0.5,
        direita: w as f32 * 0.5 - 3.,
    }
}

fn sinal(t: &mut Tela, centro: P, condicao: u8, tempo: f32, reforco: bool,
    bolhas: [Option<(i32,i32,u8)>;2]) {
    let (x, y) = centro;
    if reforco {
        for n in 0..4 {
            let f = (tempo * 1.87 + n as f32 * 0.25).fract();
            arco(
                t,
                (x, y + 50. - 76. * f),
                (26. + f * 19., 10. + 5. * f),
                0.,
                PI * 2.,
                MINT,
                (1. - f) * 235.,
            );
        }
    }
    match condicao {
        1 if bolhas[0].is_some() => {
            // Os desvios do efeito 0x805 são sorteados no relógio da luta.
            for (dx,dz,n) in bolhas.into_iter().flatten() {
                let f=(n-1) as f32/40.;
                let p=(x+0.435*dx as f32,y+0.261*dz as f32+32.-70.*f);
                let r=8.-5.*f;
                brilho(t,p,r,r,0xab45ee,213.,true);
                brilho(t,(p.0-1.,p.1-1.),r*0.53,r*0.46,0xfcc6ff,211.,true);
            }
        }
        1 => {
            for n in 0..6 {
                let f = (tempo * 0.96 + n as f32 / 6.).fract();
                let r = 6. * (1. - f) + 1.;
                let q = (
                    x + 25. * (n as f32 * 3.41 + f * 4.).cos(),
                    y + 36. - f * 73.,
                );
                brilho(t, q, r, r, 0xab45ee, 213., true);
                brilho(
                    t,
                    (q.0 - 1., q.1 - 1.),
                    r * 0.53,
                    r * 0.46,
                    0xfcc6ff,
                    211.,
                    true,
                );
            }
        }
        2 => {
            arco(t, (x, y - 12.), (34., 8.), 0., PI * 2., WHITE, 145.);
            for i in 0..3 {
                let (sn, cs) = (tempo * 3.8 + i as f32 * 2. * PI / 3.).sin_cos();
                let p = (x + 34. * sn, y - 12. + 8. * cs);
                brilho(t, p, 9., 2., SUN, 242., true);
                brilho(t, p, 2., 9., SUN, 242., true);
                brilho(t, p, 4., 4., WHITE, 248., true);
            }
        }
        3 => {
            for s in [-1., 1.] {
                let dx = s * (29. + 5. * (tempo * 29.).sin());
                let p = (x + dx, y);
                risco(
                    t,
                    (p.0 + dx * 0.3, p.1 - 9.),
                    (p.0, p.1 + 8.),
                    3.,
                    SUN,
                    245.,
                );
                risco(
                    t,
                    (p.0, p.1 + 8.),
                    (p.0 + dx * 0.4, p.1 + 5.),
                    3.,
                    WHITE,
                    245.,
                );
                risco(
                    t,
                    (p.0 + dx * 0.4, p.1 + 5.),
                    (p.0, p.1 + 24.),
                    3.,
                    SUN,
                    245.,
                );
            }
        }
        _ => {}
    }
}

// O anel se expande no plano do piso. Desenhamos antes dos lutadores para
// manter as chamas nos pés, mesmo quando o jogador recua para fora da área.
fn inferno(t: &mut Tela, centro: P, alcance: f32, tempo: f32) {
    if !(0.399..0.81).contains(&tempo) || alcance <= 0. {
        return;
    }
    let k = suave(0.399, 0.60, tempo);
    let luz = 1. - suave(0.57, 0.81, tempo);
    let r = alcance * (0.07 + 0.93 * k);
    let (brasa, fogo, ouro) = (0xff3925, 0xff8019, 0xffeb87);
    brilho(t, centro, r * 1.18, r * 0.71, brasa, 146. * luz, false);
    for (raio, cor) in [(r * 0.82, fogo), (r * 0.96, ouro), (r, brasa)] {
        arco(t, centro, (raio, 0.6 * raio), 0., PI * 2., cor, 222. * luz);
    }
    // As chamas sobem na vertical, com a base na borda da elipse.
    let n = (alcance * 0.22).clamp(18., 54.) as usize;
    for i in 0..n {
        let a = i as f32 * 2. * PI / n as f32;
        let (sn, cs) = a.sin_cos();
        let pulso = (tempo * 29. + i as f32 * 2.4).sin();
        let x = centro.0 + r * cs;
        let y = centro.1 + r * sn * 0.6;
        let h = (35. + 11. * pulso) * luz * (0.3 + 0.7 * k);
        let b = (x + 7. * pulso, y - h);
        let p = (x, y);
        brilho(t, p, 29., 14., brasa, 172. * luz, false);
        risco(t, p, b, 7. * luz, fogo, 160. * luz);
        risco(t, p, entre(p, b, 0.65), 4. * luz, ouro, 213. * luz);
        if i % 2 == 0 {
            brilho(t, (b.0 + 3., b.1 - 12. * k), 2., 3., ouro, 231. * luz, true)
        }
    }
}

// Arco da perna no chute. Segue o lado do autor, inclusive se o alvo
// escapar. A colisão e o clarão de dano são calculados separadamente.
fn rastro_chute(t: &mut Tela, de: P, angulo: f32, raio: f32, tempo: f32) {
    if !(0.20..0.57).contains(&tempo) {return;}
    let (sn, cs) = angulo.sin_cos();
    let luz = suave(0.20, 0.32, tempo) * (1. - suave(0.40, 0.57, tempo));
    let ponta = suave(0.20, 0.39, tempo);
    let r = raio.clamp(32., 93.);
    let ponto = |q: f32, camada: f32| {
        let a = -0.98 + (0.9 + 0.92 * ponta) * q;
        let d = r * (0.38 + 0.98 * a.cos() + camada);
        (de.0 + sn*d, de.1 + cs*d*0.6 - r*0.93*a.sin())
    };
    for (camada, cor, esp, alpha) in [(0.,0xff7020,7.,135.),(0.,0xffca51,4.,210.),
                                     (0.025,0xffffe1,1.8,255.),(-0.15,0xffdb65,1.2,190.)] {
        for k in 0..18 {
            let q=k as f32/18.;
            let peso=(PI*(q+1./36.)).sin();
            risco(t, ponto(q,camada), ponto(q+1./18.,camada),
                  (peso*esp).max(0.6), cor, alpha*luz*peso.sqrt());
        }
    }
}

#[path = "perfume_efeito.rs"]
mod perfume_efeito;
#[path = "toss_efeito.rs"]
mod toss_efeito;
#[path = "nuvem_efeito.rs"]
mod nuvem_efeito;
#[path = "giga_efeito.rs"]
mod giga_efeito;
#[path = "inverno_efeito.rs"]
mod inverno_efeito;
#[path = "vento_efeito.rs"]
mod vento_efeito;
#[path = "giro_efeito.rs"]
mod giro_efeito;
#[path = "agulha_efeito.rs"]
mod agulha_efeito;
#[path = "mergulho_efeito.rs"]
mod mergulho_efeito;
#[path = "estatica_efeito.rs"]
mod estatica_efeito;
#[path = "feixe_efeito.rs"]
mod feixe_efeito;
#[path = "furacao_efeito.rs"]
mod furacao_efeito;
#[path = "laser_efeito.rs"]
mod laser_efeito;
#[path = "guindaste_efeito.rs"]
mod guindaste_efeito;
#[path = "meltdown_efeito.rs"]
mod meltdown_efeito;
#[path = "aurora_efeito.rs"]
mod aurora_efeito;
#[path = "arremesso_efeito.rs"]
mod arremesso_efeito;
#[path = "lagrima_efeito.rs"]
mod lagrima_efeito;
#[path = "tremar_efeito.rs"]
mod tremar_efeito;
#[path = "tempestade_efeito.rs"]
mod tempestade_efeito;
#[path = "veneno_efeito.rs"]
mod veneno_efeito;

fn magma_bomb(t: &mut Tela,(p,antes,i):(P,P,i32)) {
    let pulso=i as f32*0.83;
    let r=24.+pulso.sin()*2.;
    let v=(p.0-antes.0,p.1-antes.1);
    let n=v.0.hypot(v.1).max(1.);
    let c=|x:f32,y:f32|(p.0+(v.0*x-v.1*y)/n,p.1+(v.1*x+v.0*y)/n);
    brilho(t,p,r*2.5,r*2.5,0xff641b,181.,false);
    // Cada faixa cobre a anterior em toda a extensão, da ponta
    // à esfera. As duas línguas menores oscilam com a velocidade.
    let d=(n*i as f32).min(83.);
    for (cor,h,l) in [(0x8b1931,1.04,1.),(0xfa4117,0.95,0.96),(0xff9910,0.75,0.85),(0xffdf2c,0.62,0.58)] {
        for j in (0..=20).rev() {
            let s=j as f32/20.;
            let esp=r*h*(1.-s).powf(0.89)+0.8;
            let inicio=c(-s*d*l,6.*s*(s*6.+pulso).cos());
            brilho(t,inicio,esp,esp,cor,255.,true);
        }
    }
    for lado in [-1.,1.] {
        let a=c(-d*0.27,lado*9.);
        let b=c(-d*0.66,lado*(18.+pulso.cos()*6.));
        risco(t,a,b,6.,0xff4e10,234.);
        risco(t,a,b,3.,0xffce1e,234.);
    }
    brilho(t,p,r*0.52,r*0.52,0xfff78c,255.,true);
    brilho(t,(p.0-4.,p.1-5.),5.,5.,0xfffeed,255.,true);
    for k in 0..3 {
        let b=pulso*0.55+k as f32*2.*PI/3.;
        arco(t,p,(r*0.9,r*0.9),b,b+1.35,0xffeb65,250.);
        let h=c(-32.-10.*k as f32,23.*b.sin());
        risco(t,h,c(-22.-10.*k as f32,19.*b.sin()),1.5,0xffdc58,222.);
    }
}

fn explosao_magma(t:&mut Tela,p:P,idade:u32) {
    let f=idade as f32;
    // Escala Q12 do objeto 2 e anéis (raio,altura) do modelo do disco.
    // Cada setor tem uma face iluminada e uma borda incandescente.
    if let Some(&escala)=[819,2457,3768,4096,4096,4259,4096,3932,4096].get(idade as usize) {
        let fator=0.435*escala as f32/4096.;
        let r=450.*fator;
        let luz=1.-suave(3.,9.,f);
        let anel=|k:usize,j:usize| {
            let (raio,h)=[(0.,375.),(129.,349.),(239.,296.),(353.,178.),(450.,0.)][j];
            let b=k as f32*PI/6.;
            (p.0+fator*raio*b.cos(),p.1+fator*(0.6*raio*b.sin()-0.8*h))
        };
        brilho(t,p,r*1.15,r*0.7,0xff6510,205.*luz,false);
        for k in 0..12 {
            for j in 0..4 {
                let a=anel(k,j);
                let b=anel(k+1,j);
                let c=anel(k+1,j+1);
                let d=anel(k,j+1);
                let tom=if (k+j)%3==0 {0xffbf36} else {0xff7014};
                let pontos=[a,b,c,d,a];
                let min=pontos.iter().map(|p|p.1 as i32).min().unwrap().max(130);
                let max=pontos.iter().map(|p|p.1.ceil() as i32).max().unwrap().min(647);
                for y in min..max {
                    let mut x0=1251;
                    let mut x1=30;
                    for par in pontos.windows(2) {
                        let (a,b)=(par[0],par[1]);
                        if (a.1>y as f32)!=(b.1>y as f32) {
                            let x=(a.0+(b.0-a.0)*(y as f32-a.1)/(b.1-a.1)).round() as i32;
                            x0=x0.min(x);
                            x1=x1.max(x);
                        }
                    }
                    for x in x0.max(30)..x1.min(1251) {
                        let cor=&mut t.px[y as usize*W+x as usize];
                        *cor=lerp(*cor,tom,((44.+j as f32*12.)*luz) as u32);
                    }
                }
                if j==3 {
                    risco(t,c,d,2.,0xffee84,166.*luz);
                    let pico=entre(entre(c,d,0.5),entre(a,b,0.5),0.42+0.3*(f+k as f32).cos());
                    risco(t,entre(c,d,0.32),pico,10.,0xff5613,82.*luz);
                    risco(t,entre(c,d,0.38),pico,4.,0xffcc24,97.*luz);
                }
            }
        }
        brilho(t,p,r*0.72,r*0.35,0xffef6d,230.*luz,false);
        if idade<2 {
            let alcance=if idade==0 {185.} else {314.};
            for k in 0..6 {
                let b=PI*(0.084+0.164*k as f32);
                let topo=(p.0+alcance*b.cos(),p.1-alcance*b.sin());
                risco(t,topo,p,alcance*0.044,0xffb325,128.);
                risco(t,topo,p,alcance*0.019,0xfffbac,175.);
            }
        }
    }
    for j in 0..9 {
        let q=f-j as f32;
        if !(0.0..10.).contains(&q) {continue;}
        for lado in [-1.,1.] {
            let a=(j as f32*2.39+lado).sin();
            let h=10.-q;
            let c=(p.0+lado*(28.+q*12.)*(0.74+0.4*a),p.1-q*(24.+8.*a)+1.8*q*q-13.);
            brilho(t,c,2.*h,2.*h,0xff8d16,202.,false);
            risco(t,c,(c.0+lado*h*0.55,c.1-h*2.1),h*0.7,0xff5a12,180.);
            brilho(t,c,h,h*1.25,0xff5a12,220.,true);
            brilho(t,c,h*0.62,h*0.86,0xffef6b,234.,true);
        }
    }
}

// O centro e o eixo seguem a mesma caixa que decide o contato. A
// espuma, as gotas destacadas e os reflexos não aumentam o alcance.
fn water_blit(t: &mut Tela, (p,ant,idade,impacto):(P,P,i32,Option<i32>)) {
    let v=(p.0-ant.0,p.1-ant.1);
    let d=v.0.hypot(v.1).max(1.);
    let u=(v.0/d,v.1/d);
    let ponto=|x:f32,y:f32|(p.0+x*u.0-y*u.1,p.1+x*u.1+y*u.0);
    let fase=idade as f32*0.67;
    let q=impacto.unwrap_or(0) as f32;
    let luz=1.-suave(2.,8.,q);
    if luz<=0. {return;}
    let gota=|t:&mut Tela,c:P,r:f32,op:f32| {
        let a=op*luz;
        brilho(t,c,r+1.4,r+1.4,0x083573,217.*a,true);
        brilho(t,c,r,r,0x087ad9,242.*a,true);
        brilho(t,(c.0,c.1-r*0.17),r*0.94,r*0.75,0x23ddf3,247.*a,true);
        brilho(t,(c.0-r*0.32,c.1-r*0.45),r*0.38,r*0.26,WHITE,250.*a,true);
        if r>7. {
            arco(t,c,(r*0.77,r*0.79),0.18,1.96,0x80faff,230.*a);
            arco(t,c,(r*0.80,r*0.80),3.66,4.95,WHITE,248.*a);
        }
    };
    if q<2. {
        let r=17.+fase.sin()*1.8;
        let cauda=(idade as f32*d).min(86.);
        brilho(t,p,2.2*r,2.2*r,0x27d9ff,142.*luz,false);
        // Pintar cada faixa inteira antes da seguinte evita anéis
        // escuros no fio de água. A espuma corre em direção à ponta.
        for (escala,altura,cor) in [(1.,0.,0x084087),(0.82,0.,0x078fe1),
                                   (0.58,-0.12,0x1be5ff),(0.19,-0.23,0xb9ffff)] {
            for k in (0..=36).rev() {
                let s=k as f32/36.;
                let onda=4.*s*(fase-s*6.).sin();
                let h=r*(1.-0.91*s);
                let c=ponto(-s*cauda,onda);
                let b=h*escala;
                brilho(t,(c.0,c.1+h*altura),b,b,cor,242.*luz,true);
            }
        }
        for lado in [-1.,1.] {
            let curva=|s:f32|ponto(-cauda*s,lado*(1.-s)*(15.+6.*(fase*lado-6.*s).cos()));
            let mut de=curva(0.);
            for i in 1..=12 {
                let s=i as f32/12.;
                let ate=curva(s);
                risco(t,de,ate,0.9+1.5*(1.-s),0xa5ffff,221.*luz);
                de=ate;
            }
            for k in 0..3 {
                let f=(k as f32*0.34+0.12*idade as f32).fract();
                let c=ponto(-cauda*f,lado*(9.+13.*f+4.*(fase+f*3.).sin()));
                gota(t,c,2.+3.5*(1.-f),0.89);
            }
        }
        gota(t,p,r,1.);
    }
    if impacto.is_some() {
        let a=12.+q*8.;
        brilho(t,p,a*1.5,a*1.3,0x4bfaff,212.*luz,false);
        for k in 0..11 {
            let b=(k as f32)*2.*PI/11.+0.15;
            let h=a*(1.+0.24*(b*4.).sin());
            let c=(p.0+b.cos()*h,p.1+0.78*b.sin()*h+q*q*0.57);
            let dentro=(p.0+b.cos()*h*0.58,p.1+b.sin()*h*0.47+q*q*0.26);
            risco(t,dentro,c,2.4,0x44d8fc,200.*luz);
            gota(t,c,3.4+2.3*(b*3.).cos().abs(),1.);
        }
        arco(t,p,(a,a*0.77),0.32,2.62,WHITE,225.*luz);
        arco(t,p,(a,a*0.77),3.21,5.83,0x90ffff,215.*luz);
    }
}

// Os onze centros vêm do plano do combate. A borda clara gira devagar
// enquanto o interior se dilui, deixando o rosto do alvo visível.
fn odor_spray(t: &mut Tela, nuvens: impl Iterator<Item=(P,i32)>) {
    for (p,idade) in nuvens {
        let q=idade as f32;
        let luz=(1.-suave(13.,23.,q))*(0.7+0.3*suave(0.,4.,q));
        let r=7.+q*1.13;
        let fase=q*0.21;
        let ponto=|a:f32,d:f32| (p.0+d*r*a.cos(),p.1+d*r*a.sin()*0.82);
        brilho(t,p,1.65*r,1.34*r,0x703391,97.*luz,false);
        for k in 0..5 {
            let a=fase+2.*PI*k as f32/5.;
            let v=ponto(a,0.54);
            let lobo=r*(0.63+0.10*(a+fase).sin());
            brilho(t,(v.0,v.1+1.5),lobo,lobo*0.88,0x472063,78.*luz,true);
            brilho(t,(v.0-0.6,v.1-1.),lobo*0.93,lobo*0.79,0xab51db,108.*luz,true);
            if a.sin() < -0.25 {
                arco(t,v,(lobo*0.86,lobo*0.72),3.72,5.32,0xf1c0ff,184.*luz);
            }
        }
        brilho(t,p,r,r*0.85,0xd679fb,150.*luz,false);
        let a=4.6+fase;
        arco(t,p,(r*0.55,r*0.46),a,a+3.4,0xffd8ff,149.*luz);
        for k in 0..2 {
            let u=ponto(a+PI*k as f32,1.42);
            let c=(u.0,u.1-q*0.69);
            let h=1.95+1.25*k as f32;
            brilho_bolha(t,c,h,luz);
        }
    }
}
fn brilho_bolha(t:&mut Tela,c:P,h:f32,luz:f32) {
    brilho(t,c,h+1.1,h+1.1,0x433763,180.*luz,true);
    brilho(t,c,h,h,0xcfff6a,225.*luz,true);
    brilho(t,(c.0-h*0.24,c.1-h*0.35),h*0.5,h*0.4,WHITE,230.*luz,true);
}

// A carga fica junto à boca. A partir da soltura, os arcos e o
// clarão seguem o centro físico, mesmo se o autor sofrer um contra-ataque.
fn megalo_spark(t: &mut Tela, estado: (i32,Option<P>,Option<i32>), de: P, raio: f32) {
    let (idade, centro, impacto) = estado;
    let idade_f = idade as f32;
    let carga = suave(4.,16.,idade_f);
    let q = impacto.unwrap_or(0) as f32;
    let luz = carga * (1. - suave(2.,9.,q));
    if luz <= 0. || (idade >= 16 && centro.is_none()) { return; }
    let p = centro.unwrap_or(de);
    let r = raio.clamp(50.,78.) * (0.09+0.14*carga+0.12*suave(15.,17.,idade_f))
        * (1.+0.35*suave(0.,3.,q));
    let fase = (idade*7%13) as f32*0.48;
    let ponto = |a:f32,d:f32| (p.0 + d*r*a.cos(),p.1 + d*r*a.sin());
    brilho(t,p,3.1*r,3.1*r,0x6243ef,140.*luz,false);
    brilho(t,p,1.8*r,1.8*r,0xffb00e,222.*luz,false);
    let n = if impacto.is_some() {9} else {5};
    for k in 0..n {
        let a = (k as f32 * 2.*PI / n as f32) + fase;
        let sinal = if k%2 == 0 {1.} else {-1.};
        let d = 1.7+0.55*(fase+3.*a).sin()+q*0.28;
        let curva = [ponto(a,0.48),ponto(a+0.33*sinal,d*0.6),
            ponto(a-0.05*sinal,d*0.59),ponto(a+0.22*sinal,d)];
        for (largura,cor) in [(3.4,0x5035cf),(1.6,0x9afaff),(0.68,WHITE)] {
            for par in curva.windows(2) {
                risco(t,par[0],par[1],largura,cor,226.*luz);
            }
        }
        if k%2==0 { brilho(t,curva[3],3.,3.,0xfffa97,240.*luz,true); }
    }
    if impacto.is_some() {
        let a = (1.6+0.43*q)*r;
        arco(t,p,(a,a*0.78),fase,fase+PI*1.6,0xffdd6a,190.*luz);
    }
    brilho(t,p,r,r,0xff9a0d,255.*luz,true);
    brilho(t,p,0.87*r,0.87*r,0xffec3a,255.*luz,true);
    brilho(t,p,0.63*r,0.63*r,0xffffd9,255.*luz,true);
    brilho(t,p,2.1*r,0.13*r,WHITE,236.*luz,false);
    brilho(t,p,0.14*r,1.6*r,WHITE,202.*luz,false);
}

// Cristais de gelo sobre o plano da arena. O brilho de carga fica no
// emissor. No lançamento, o ponto pintado passa a ser o do teste de caixa.
fn estatua_gelo(t: &mut Tela, estado: (i32,Option<P>,Option<i32>), de: P, angulo: f32, raio: f32) {
    let (idade, centro, impacto) = estado;
    let r = raio.clamp(43.,90.);
    let (sn,cs) = angulo.sin_cos();
    if idade < 16 {
        let carga = suave(4.,16.,idade as f32);
        if carga == 0. {return;}
        let p = (de.0+sn*r*0.23,de.1+cs*r*0.14);
        brilho(t,p,r*0.65,r*0.49,0x50cfff,206.*carga,false);
        for k in 0..6 {
            let a = k as f32 * PI/3. + carga * 1.1;
            let d = r*(0.58-0.49*carga);
            let ponta = (p.0+d*a.cos(),p.1+d*a.sin());
            risco(t,ponta,(ponta.0+6.*a.sin(),ponta.1-6.*a.cos()),1.8,0xd2ffff,218.*carga);
        }
        brilho(t,p,r*0.17*carga,r*0.17*carga,WHITE,242.*carga,true);
        return;
    }
    let Some(chao) = centro else {return;};
    let q = impacto.unwrap_or(0) as f32;
    let luz = 1. - suave(3.,10.,q);
    if luz <= 0. {return;}
    let cor = |t:&mut Tela, a:P,b:P,c:P,rgb:u32| {
        let topo = a.1.min(b.1).min(c.1).floor().max(130.) as i32;
        let base = a.1.max(b.1).max(c.1).ceil().min(647.) as i32;
        for y in topo..base {
            let mut esq=1251f32;
            let mut dir=30f32;
            for (u,v) in [(a,b),(b,c),(c,a)] {
                let linha=y as f32+0.5;
                if linha>=u.1.min(v.1) && linha<u.1.max(v.1) {
                    let x=u.0+(v.0-u.0)*(linha-u.1)/(v.1-u.1);
                    esq=esq.min(x);
                    dir=dir.max(x);
                }
            }
            for x in esq.round().max(30.) as i32..dir.round().min(1251.) as i32 {
                let k=y as usize*W+x as usize;
                t.px[k]=lerp(t.px[k],rgb,(224.*luz) as u32);
            }
        }
    };
    let cristal = |t:&mut Tela,p:P,h:f32,dx:f32| {
        let ponta=(p.0+dx,p.1-h);
        let meio=entre(p,ponta,0.57);
        let a=(meio.0-h*0.19,meio.1+h*0.04);
        let b=(meio.0+h*0.19,meio.1-h*0.04);
        cor(t,ponta,a,p,0x72eaff);
        cor(t,ponta,b,p,0x257fe2);
        cor(t,p,a,b,0x479cea);
        risco(t,ponta,a,0.93,0xf4ffff,242.*luz);
        risco(t,ponta,b,0.54,0xb1edff,205.*luz);
        risco(t,ponta,entre(p,ponta,0.29),0.74,0xe9ffff,202.*luz);
    };
    let cresce=suave(0.,2.,q);
    let h=r*(0.64+0.56*cresce)*luz.sqrt();
    brilho(t,chao,r*0.92,r*0.35,0x56dfff,179.*luz,false);
    let altura=(chao.0,chao.1-0.31*h);
    brilho(t,altura,h*0.74,h,0xb5fbff,116.*luz,false);
    for lado in [-1.,1.] {
        let base=(chao.0+lado*r*0.13,chao.1-4.);
        cristal(t,base,h*0.68,h*(lado*0.33+sn*0.12));
    }
    cristal(t,chao,h,h*sn*0.19);
    if q>0. {
        for k in 0..9 {
            let a=2.*PI*k as f32/9.;
            let d=r*(0.24+0.074*q);
            let p=(chao.0+d*a.cos(),chao.1-r*0.36+d*a.sin()*0.63);
            brilho(t,p,2.6,3.7,0xddffff,255.*luz,true);
        }
    }
}

// Megaton Punch. Dois arcos curtos de ar comprimido acompanham o
// sentido do punho. Só o contato físico produz o clarão sobre o alvo.
fn rastro_megaton(t: &mut Tela, de: P, angulo: f32, raio: f32, tempo: f32) {
    if !(0.24..0.52).contains(&tempo) { return; }
    let (sn, cs) = angulo.sin_cos();
    let curso = suave(0.24, 0.415, tempo);
    let luz = suave(0.24, 0.34, tempo) * (1. - suave(0.40, 0.52, tempo));
    let r = raio.clamp(34., 92.);
    let frente = r * (0.47 + curso);
    let local = |x: f32, y: f32| (de.0 + sn*x - cs*y, de.1 + 0.6*cs*x + sn*y);
    for lado in [-1., 1.] {
        let arco = |q: f32| {
            local(frente - r*(0.57 - q*0.59), lado*r*(0.26 - 0.21*q*q))
        };
        for k in 0..12 {
            let q = k as f32 / 12.;
            let peso = (PI*(q + 1./24.)).sin();
            let (a, b) = (arco(q), arco(q + 1./12.));
            risco(t, a, b, 4.8*peso, 0xf98a27, 155.*luz);
            risco(t, a, b, 2.1*peso, 0xfff6b2, 250.*luz);
        }
    }
}

// Danger Sting. Três riscos curtos convergem sobre o eixo do autor.
// O traço não persegue a vítima nem altera a decisão de contato.
fn rastro_ferrao(t: &mut Tela, de: P, angulo: f32, raio: f32, tempo: f32) {
    if !(0.18..0.51).contains(&tempo) { return; }
    let (sn, cs) = angulo.sin_cos();
    let curso = suave(0.18, 0.38, tempo);
    let luz = suave(0.18, 0.29, tempo) * (1. - suave(0.39, 0.51, tempo));
    let r = raio.clamp(36., 105.);
    let local = |x: f32, y: f32| (de.0 + sn*x - cs*y, de.1 + 0.6*cs*x + sn*y);
    let d = r * (0.57 + 0.88*curso);
    let ponta = local(d, 0.);
    brilho(t, ponta, 0.44*r, 0.36*r, 0x63ebb3, 118.*luz, false);
    for lado in [-1., 0., 1.] {
        let cauda = local(d - r*(0.69-0.15*lado*lado), r*0.16*lado);
        let fim = local(d - r*0.15*lado*lado, r*0.04*lado);
        risco(t, cauda, fim, 3.4, 0x219c92, 160.*luz);
        risco(t, cauda, fim, 1.6, 0xc5ffad, 243.*luz);
    }
    risco(t, local(d - r*0.25, 0.), ponta, 1.3, WHITE, 253.*luz);
}

// Sonic Jab acompanha a mão dianteira, sem deslocar o corpo nem decidir
// o acerto. Os dois punhos passam em lados opostos do eixo de combate.
fn soco_sonico(t: &mut Tela, de: P, angulo: f32, raio: f32, tempo: f32) {
    if !(0.19..0.52).contains(&tempo) {
        return;
    }
    let (sn, cs) = angulo.sin_cos();
    let a = suave(0.19, 0.39, tempo);
    let luz = (1. - suave(0.39, 0.52, tempo)) * suave(0.19, 0.26, tempo);
    let w = (raio * 0.38).clamp(15., 32.);
    let ponta = raio * 0.5 + 1.5 * w * a;
    let local = |x: f32, y: f32| (de.0 + sn * x - cs * y, de.1 + cs * 0.6 * x + sn * y);
    let q = local(ponta, -w * 0.45);
    brilho(t, q, w * 1.42, w * 1.28, 0xff9938, 138. * luz, false);
    for i in -1i32..=1 {
        let d = (i as f32 - 1.) * w * 0.45;
        let fim = ponta - i.abs() as f32 * w * 0.34;
        let p = local(fim, d);
        let cauda = local(fim - (0.38 + 1.24 * a) * w, d);
        risco(t, p, cauda, 3.8, 0xf59228, 153. * luz);
        risco(t, p, cauda, 1.6, 0xfff3b5, 229. * luz)
    }
    let r = w * (0.3 + 0.68 * a);
    let frente = (cs * 0.6).atan2(sn);
    arco(
        t,
        q,
        (r, r),
        frente - 1.18,
        frente + 1.18,
        WHITE,
        243. * luz,
    );
}

// A primeira técnica continua no ATC. A ficha de MIST03 pula o
// quarto golpe do repertório de ECOC e usa o quinto no especial.
// A ficha 168 possui o clipe no modelo. O encontro de Kokatorimon
// usa só 44, 42, 11 e 97. Na revisão como parceiro o clipe 49 é válido.
fn pose_do_lutador(lado:usize,id:u32,pose:u8,tecnica:usize) -> u8 {
    if (lado,id,pose,tecnica)==(0,168,2,14) {return crate::atores::TEMPESTADE;}
    tecnica_mmd(id,pose,tecnica)
}

fn tecnica_mmd(id: u32, pose: u8, tecnica: usize) -> u8 {
    if pose != 2 { return pose; }
    match (id, tecnica) {
        (_, 4) => crate::atores::MAGMA,
        (70,46)=>46, (70,47)=>47, (70,41)=>48, (70,8)=>49,
        // As fichas comuns de 136 e 148 têm soco fora do repertório do chefe.
        (136 | 148, 46) => crate::atores::MEGATON,
        (115, 11) => crate::atores::MEGALO,
        (130, 16) => crate::atores::GIGA,
        (130, 17) => crate::atores::ESTATUA,
        (115 | 130 | 131 | 136 | 172 | 174,g)=>crate::atores::golpe_monte(id,g).map_or(pose, |a| a.clipe),
        (90 | 148,g)=>crate::atores::golpe_guardiao(id,g).map_or(pose, |a| a.clipe),
        (137 | 149 | 173,g)=>crate::atores::golpe_raro(id,g).map_or(pose, |a| a.clipe),
        (144, g) => crate::atores::golpe_garurumon(g).map_or(pose, |g| g.0),
        (_, 17) => crate::atores::ESTATUA,
        (_, 38) => crate::atores::FERRAO,
        (_, 46) => crate::atores::MEGATON,
        (_, 44) | (26 | 33 | 36 | 75, 48) => crate::atores::CHUTE,
        (168, 42) | (162, 47) => 47,
        (175, 36) | (168, 11) | (162, 42) => 48,
        (_, 16) => crate::atores::GIGA,
        (168, 14) => pose,
        (_, 24) if crate::atores::CLIPES_GUINDASTE.iter().any(|c| c[0]==id) => crate::atores::GUINDASTE,
        (_, 7) if crate::atores::CLIPES_MELTDOWN.iter().any(|c| c[0]==id) => crate::atores::MELTDOWN,
        (_, 22) if crate::atores::CLIPES_AURORA.iter().any(|c| c[0]==id) => crate::atores::AURORA,
        (_, 50) if crate::atores::CLIPES_ARREMESSO.iter().any(|c| c[0]==id) => crate::atores::ARREMESSO,
        (_, 23) if crate::atores::CLIPES_LAGRIMA.iter().any(|c| c[0]==id) => crate::atores::LAGRIMA,
        (_, 40) if crate::atores::CLIPES_TREMAR.iter().any(|c| c[0]==id) => crate::atores::TREMAR,
        (_, 14) if crate::atores::CLIPES_TEMPESTADE.iter().any(|c| c[0]==id) => crate::atores::TEMPESTADE,
        (_, 32) => crate::atores::VENENO,
        (_, 5) => crate::atores::LASER,
        (_, 12) => crate::atores::ESTATICA,
        (_, 15) => crate::atores::FURACAO,
        (_, 47) => crate::atores::MERGULHO,
        (_, 1) => crate::atores::FEIXE,
        (_, 19) => crate::atores::AGULHA,
        (_, 9) => crate::atores::GIRO,
        (_, 13) => crate::atores::VENTO,
        (_, 18) => crate::atores::INVERNO,
        (_, 10) => crate::atores::NUVEM,
        (_, 54) => crate::atores::TOSS,
        (_, 36) => crate::atores::PERFUME,
        (_, 20) => crate::atores::AGUA,
        (_, 49) => crate::atores::ODOR,
        (_, 11) => crate::atores::MEGALO,
        (175, 89) => 49,
        (168, 97) | (162, 92) => 50,
        _ => pose,
    }
}

// O clipe 19 recebe o contador inteiro da IA. As demais poses usam segundos.
// Ataque e reações continuam tendo prioridade sobre a pausa da distração.
fn pose_combate(
    ataque: Option<f32>,
    travado: bool,
    distracao: Option<u8>,
    marcha: bool,
    tempo: f32,
) -> (u8, f32) {
    if let Some(t) = ataque {
        (2, t.min(0.799))
    } else if travado {
        (u8::from(marcha), 0.)
    } else if let Some(q) = distracao {
        (crate::atores::DISTRACAO, f32::from(q))
    } else {
        (u8::from(marcha), tempo)
    }
}

// O índice acompanha o participante, inclusive após o nocaute. Num duelo
// simulado a mesma projeção serve para dois, três e quatro combatentes.
fn formacao(
    t: &mut Tela,
    a: &Atores,
    j: &Jogo,
    zoom: f32,
    membros: &[Participante],
    trajetos: Option<[(P, bool); 4]>,
) -> [P; 4] {
    let l = j.luta.as_ref().unwrap();
    let dupla = membros.len() == 2;
    let simulado = trajetos.is_some();
    let tres = membros.len() == 4;
    let golpe = matches!(l.fase, 1 | 2) && l.acao == 0;
    let ativo = membros.iter().position(|o| o.ativo).unwrap_or(1);
    let mira = membros
        .iter()
        .position(|o| o.alvo && o.vivo)
        .unwrap_or(ativo);
    let face = if golpe { ativo } else { mira };
    let (vez, alvo, dir) = if l.fase == 2 {
        (ativo, 0, -1.)
    } else {
        (0, ativo, 1.)
    };
    let tempo = if golpe { l.tempo } else { 0. };
    let apoio = l.reforco();
    let paralelo = l.ataque_paralelo().filter(|&(i, _, _)| dupla && i < 2);
    let mira_paralela = paralelo.and_then(|_| l.mira_paralela());
    let tempo_ataque = |i: usize| {
        // O número de dano pode ficar na tela depois da interrupção.
        // Não reutilizar esse relógio para animar a perna ou seu rastro.
        if l.clipe_interrompido(i) { return None; }
        paralelo
            .filter(|&(k, _, _)| k == i)
            .map(|(_, _, t)| t)
            .or_else(|| (golpe && i == vez).then_some(tempo))
    };
    // A reação do primeiro atacante é cronometrada pelo segundo golpe.
    // Em grupo, conservar as reações dos alvos secundários de um ataque de área.
    let tempo_impacto = |i: usize| {
        if let Some(n)=l.placa_arremesso(i) {return Some(n);}
        if let Some(n)=l.placa_lagrima(i) {return Some(n);}
        if let Some(n)=l.placa_tremar(i) {return Some(n);}
        if let Some((k, _, t)) = paralelo {
            if i == 1 - k {
                return (t >= 0.399 && l.dano(i) > 0).then_some(t);
            }
        }
        let acertou = if i == alvo {
            l.acertou
        } else {
            !dupla && l.dano(i) > 0
        };
        (!apoio && tempo >= 0.399 && acertou).then_some(tempo)
    };
    let recuar = |t| suave(0.394, 0.475, t) * (1. - suave(0.50, 0.78, t));
    let mira_fixa = if simulado { l.mira_luta() } else { None };
    let perto =
        golpe && !apoio && mira_fixa.is_none() && !a_distancia(l.atual, l.alcance, l.especial);
    let avanco = suave(0.05, 0.39, tempo) * (1. - suave(0.48, 0.82, tempo));
    let recuo = recuar(tempo);
    let bloqueio = l.defesa && alvo == 0 && !l.especial && !l.acertou;
    let esquiva = tempo >= 0.399 && !l.acertou && !bloqueio && !apoio;
    // Um único zoom para a formação inteira. A pose e os PV nunca afetam
    // este cálculo, e assim um nocaute não move os demais participantes.
    let medidas: Vec<_> = membros
        .iter()
        .enumerate()
        .map(|(i, p)| porte(p.id, a.espaco_luta(p.id, i == 0)))
        .collect();
    let limite = match membros.len() {
        2 => (335., 266.),
        3 => (222., 179.),
        _ => (190., 144.),
    };
    let zoom = medidas.iter().fold(zoom, |z, &(w, h)| {
        z.min(limite.0 / (0.145 * w)).min(limite.1 / (0.145 * h))
    });
    let mut piso = if tres {
        [(390., 447.), (618., 310.), (1095., 384.), (922., 603.)]
    } else {
        [(424., 425.), (738., 347.), (993., 528.), (0., 0.)]
    };
    // ICSA06 tem uma saliência de gelo que termina perto de x=414
    // e uma parede inclinada à direita. Manter os apoios no piso central.
    let gelo = l.ilha == Some(102);
    if gelo {
        piso = if tres {
            [(534., 446.), (681., 302.), (983., 381.), (894., 592.)]
        } else {
            [(539., 439.), (746., 347.), (958., 528.), (0., 0.)]
        };
    }
    piso[0].0 -= l.distancia.clamp(0., 1.) * if gelo { 21. } else { 75. };
    let mut marcha = [false; 4];
    if let Some(passos) = trajetos {
        for (i, (p, andando)) in passos.into_iter().enumerate() {
            piso[i] = p;
            marcha[i] = andando && membros.get(i).is_some_and(|p| p.vivo && p.condicao != 3);
        }
    }
    // Rotações no chão, descomprimindo a profundidade antes de calcular
    // os ângulos. O lançador continua mirando o ponto original do disparo.
    let direcao = |i: usize| {
        let frente = piso[if i == 0 { face } else { 0 }];
        let (x, y) = if paralelo.is_some_and(|(k, _, _)| k == i) {
            mira_paralela.unwrap_or(frente)
        } else if golpe && i == vez {
            mira_fixa.unwrap_or(frente)
        } else {
            frente
        };
        let (dx, dz) = (
            x - piso[i].0,
            (y - piso[i].1) / if simulado { 0.6 } else { 0.68 },
        );
        dx.atan2(dz)
    };
    let angulos = [0, 1, 2, 3].map(direcao);
    let grupo: Vec<_> = membros
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let (pose, tempo_pose) = pose_combate(
                l.tempo_clipe_tecnica(i).or_else(|| tempo_ataque(i)),
                p.condicao == 3 || !p.vivo,
                l.quadro_distracao(i),
                marcha[i],
                j.tempo + 0.37 * i as f32,
            );
            let (pose,tempo_pose) = l.pose_reacao(i)
                .filter(|_|p.vivo && p.condicao!=3).unwrap_or((pose,tempo_pose));
            let tecnica = paralelo.filter(|&(k, _, _)| k == i).map_or(l.atual, |(_, g, _)| g);
            let pose = pose_do_lutador(i,p.id,pose,tecnica);
            let angulo = angulos[i];
            let turn = if !simulado && perto && (i == 0 || i == ativo) {
                angulo + (angulo.signum() * PI * 0.5 - angulo) * avanco * 0.76
            } else {
                angulo
            };
            let f = Figura {
                id: p.id,
                tamanho: medidas[i],
                x: 0.,
                angulo: turn,
                pose,
                tempo: tempo_pose,
                luta: None,
            };
            let forma = figura_campo(a, f, zoom, p.achatamento);
            if !p.vivo {
                let k = if let Some(t) = tempo_impacto(i) {
                    suave(0.42, 0.72, t)
                } else {
                    1.
                };
                queda(forma, if i == 0 { -1.47 * k } else { 1.47 * k })
            } else {
                forma
            }
        })
        .collect();
    let raio = |i: usize| 0.5 * (grupo[i].direita - grupo[i].esquerda);
    let alto = |i: usize| grupo[i].alto;
    // Nas duas pontas, o ataque entra pela diagonal. Para o adversário
    // ao fundo, os dois avançam pelo intervalo central em vez de atravessar
    // as outras duas criaturas. Abertura calculada também para suas barras.
    if !simulado && perto {
        let contato = (raio(ativo).max(58.) + raio(0) + 10.).max(116.);
        let (a, b) = (piso[0], piso[ativo]);
        let meio = tres && ativo == 2;
        let passo = if meio {
            if vez == 0 {
                0.84
            } else {
                0.18
            }
        } else if vez == 0 {
            0.9
        } else {
            0.10
        };
        let cx = a.0 + (b.0 - a.0 - contato) * passo;
        let cy = if meio {
            if vez == 0 {
                384.
            } else {
                447.
            }
        } else if tres && ativo == 3 {
            if vez == 0 {
                554.
            } else {
                443.
            }
        } else {
            a.1 + (b.1 - a.1) * passo
        };
        piso[0] = entre(a, (cx, cy), avanco);
        piso[ativo] = entre(b, (cx + contato, cy), avanco);
        // A trajetória contorna o flanco superior por baixo. A aproximação
        // cruza o espaço entre os dois adversários, sem deslocar os guardas.
        if (tres && ativo != 1) || (!tres && ativo == 2) {
            for i in [0, ativo] {
                let folga = raio(1) + raio(i).max(55.);
                let x = (piso[i].0 - piso[1].0).abs();
                let margem = if i == 0 {
                    if alvo == 0 {
                        17. + 56. * suave(0.55, 0.94, avanco)
                    } else {
                        17.
                    }
                } else if membros[i].condicao == 0 {
                    64.
                } else {
                    96.
                };
                let y = piso[1].1.max(
                    alto(1)
                        + if !tres {
                            208.
                        } else if membros[1].condicao > 0 {
                            190.
                        } else {
                            172.
                        },
                ) + alto(i)
                    + margem;
                let desvio = 1. - suave(folga, folga + 60., x);
                piso[i].1 += desvio * (y - piso[i].1).max(0.);
                if meio {
                    let x = (piso[i].0 - piso[3].0).abs();
                    let limite =
                        piso[3].1 - alto(3) - if membros[3].condicao == 0 { 55. } else { 86. };
                    let afasta = 1. - suave(raio(i) + 58., raio(i) + 93., x);
                    piso[i].1 -= (piso[i].1 - limite).max(0.) * afasta;
                }
            }
        }
    }
    if simulado {
        for (i, p) in piso[..membros.len()].iter_mut().enumerate() {
            if let Some(t) = tempo_impacto(i) {
                let (sn, cs) = angulos[i].sin_cos();
                let recuo = recuar(t);
                p.0 -= 8. * sn * recuo;
                p.1 -= 4.8 * cs * recuo;
            }
        }
        if let Some(centro) = mira_fixa.filter(|_| golpe && l.atual == 3) {
            inferno(t, centro, l.raio_onda(), tempo);
        }
    } else if !apoio {
        piso[alvo].0 += dir
            * recuo
            * if esquiva {
                36.
            } else if bloqueio {
                0.
            } else {
                15.
            };
        if esquiva {
            piso[alvo].1 += if alvo == 1 { 23. } else { -21. } * recuo;
        }
    }
    let mut cabeca = [(0., 0.); 4];
    let mut ordem = Vec::with_capacity(membros.len());
    for i in 0..membros.len() {
        let (x, y) = piso[i];
        let salto = if !simulado && perto && i == vez {
            (PI * avanco).sin() * 11.
        } else {
            0.
        };
        let teto = if simulado {
            if membros[i].condicao > 0 {
                205.
            } else {
                172.
            }
        } else if i == 1 && tres {
            if membros[1].condicao > 0 {
                190.
            } else {
                172.
            }
        } else {
            208.
        };
        let pe = (y - salto).max(teto + alto(i));
        t.sombra(x, y.max(pe) - 2., (raio(i) * 0.9).clamp(13., 109.), 152.);
        cabeca[i] = (x, pe - alto(i));
        ordem.push((i, x, pe, if simulado { y } else { pe }));
    }
    ordem.sort_by(|a, b| a.3.total_cmp(&b.3));
    // O aro e a coluna ficam no piso, atrás das silhuetas.
    for i in 0..membros.len() {
        if let Some((p,idade,rumo)) = l.anel_tremar(i) {
            tremar_efeito::anel(t,p,idade,rumo);
        }
        for efeito in l.temporais(i) {
            let ponto=|p| l.projetar_tempestade(p);
            if let Some((p,q))=efeito.anel {tempestade_efeito::anel(t,ponto(p),q);}
            if let Some((p,q,r))=efeito.principal {tempestade_efeito::desenhar(t,ponto(p),q,r);}
        }
    }
    // Comparar as profundidades no chão. O salto altera a altura
    // projetada da pedra, mas não a sua posição em relação ao ator.
    let mut rochas = Vec::new();
    for i in 0..membros.len() {
        if let Some(pedras) = l.pedras_tremar(i) {
            for &(p,q) in &pedras.poeira {
                tremar_efeito::poeira(t,l.projetar_tempestade(p),q);
            }
            for b in &pedras.blocos {
                let [x,y,z]=b.pos;
                let (u,v)=l.projetar_tempestade([x,0,z]);
                let altura=(-y as f32/425.).clamp(0.,1.);
                t.sombra(u,v,(32.-12.*altura)*b.escala as f32/4096.,128.-88.*altura);
                rochas.push((v,b.indice,l.projetar_tempestade(b.pos),b.escala,b.rumo));
            }
        }
    }
    rochas.sort_by(|a,b|a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut rochas=rochas.into_iter().peekable();
    for (i, x, y, fundo) in ordem {
        while let Some((_,_,p,tam,giro))=rochas.next_if(|b| b.0 < fundo) {
            tremar_efeito::pedra(t,p,tam,giro);
        }
        let s = &grupo[i];
        let flash = if let Some(t) = tempo_impacto(i) {
            (202. * (1. - suave(0.40, 0.53, t))) as u32
        } else {
            0
        };
        pintar(
            t,
            s,
            x - (s.esquerda + s.direita) * 0.5,
            y.round() as i32,
            flash,
        );
        if membros[i].vivo {
            sinal(
                t,
                cabeca[i],
                membros[i].condicao,
                j.tempo,
                apoio && i == vez,
                l.bolhas_arremesso(i),
            );
        }
    }
    for (_,_,p,tam,giro) in rochas {
        tremar_efeito::pedra(t,p,tam,giro);
    }
    let centro = |i: usize| (cabeca[i].0, cabeca[i].1 + alto(i) * 0.48);
    if l.defesa {
        let (x, y) = centro(0);
        let lado = if simulado && angulos[0] < 0. { -1. } else { 1. };
        escudo(
            t,
            (x + lado * raio(0), y),
            (alto(0) * 0.53).clamp(29., 85.),
            lado,
            j.tempo,
            0.86,
        );
    }
    let pontos = |de: usize, para: usize, mira: Option<P>| {
        let (sn, cs) = angulos[de].sin_cos();
        let mut p = centro(de);
        p.0 += sn * raio(de) * 0.74;
        p.1 += cs * raio(de) * 0.44;
        let q = if let Some((x, y)) = mira {
            // Usar o centro estável da pose neutra. A marcha e a
            // esquiva posteriores não mudam o destino do projétil.
            let id = membros[para].id;
            let h = porte(id, a.medidas(id)).1 * zoom * 0.145 * 0.4;
            (x, y - h * (1. - 0.82 * membros[para].achatamento))
        } else {
            let (x, y) = centro(para);
            (x - sn * raio(para) * 0.55, y - cs * raio(para) * 0.33)
        };
        (p, q)
    };
    // A luz de carga acompanha a mandíbula, acima do centro do torso.
    // Quando o fogo sai, a colisão passa a fornecer sua posição no mapa.
    let boca=|i:usize,p:P| (p.0, p.1-0.19*alto(i));
    if golpe && !apoio {
        let (p, q) = if simulado {
            pontos(vez, alvo, mira_fixa)
        } else {
            let mut p = centro(vez);
            let mut q = centro(alvo);
            p.0 += dir * raio(vez) * 0.74;
            q.0 -= dir * raio(alvo) * 0.55;
            if esquiva {
                q.0 -= dir * 42.;
                q.1 += 19.
            }
            (p, q)
        };
        let fogo = l.fogo_agumon(vez,q);
        let (q,tempo_fogo)=fogo.unwrap_or((q,tempo));
        if matches!(l.atual,1|5|9|10|12|13|14|15|16|18|19|7|22|23|24|32|36|40|47|50|54) && simulado {
            // A onda é desenhada fora do clipe, inclusive após o gesto.
        } else if l.atual == 4 && simulado {
            if let Some(estado)=l.magma_em_luta(vez) {magma_bomb(t,estado);}
        } else if l.atual == 20 && simulado {
            if let Some(estado)=l.agua_em_luta(vez) {water_blit(t,estado);}
        } else if l.atual == 49 && simulado {
            odor_spray(t,l.nuvens_em_luta(vez));
        } else if l.atual == 11 && simulado {
            if let Some(estado)=l.megalo_em_luta(vez) {
                megalo_spark(t,estado,boca(vez,p),raio(vez));
            }
        } else if l.atual == 17 && simulado {
            if let Some(estado)=l.gelo_em_luta(vez) {
                estatua_gelo(t,estado,boca(vez,p),angulos[vez],raio(vez));
            }
        } else if fogo.is_some() {
            disparo(t,boca(vez,p),q,tempo_fogo,false,(0xff5627,0xffdb42),0.);
        } else if !perto {
            energia(t, p, q, tempo, l.especial, l.tipo, l.atual)
        } else if l.atual == 43 {
            soco_sonico(t, centro(vez), angulos[vez], raio(vez), tempo)
        } else if l.atual == 46 && !l.clipe_interrompido(vez) {
            rastro_megaton(t, centro(vez), angulos[vez], raio(vez), tempo)
        } else if l.atual == 38 && !l.clipe_interrompido(vez) {
            rastro_ferrao(t, centro(vez), angulos[vez], raio(vez), tempo)
        } else if matches!(l.atual, 44 | 48) && !l.clipe_interrompido(vez) {
            rastro_chute(t, centro(vez), angulos[vez], raio(vez), tempo)
        }
        if tempo >= 0.399 {
            if l.acertou || bloqueio {
                impacto(t, q, tempo, bloqueio, l.especial)
            }
            for i in 1..membros.len() {
                if !dupla && i != alvo && tempo_impacto(i).is_some() {
                    impacto(t, centro(i), tempo, false, l.especial);
                }
            }
        }
    }
    if let Some((i, golpe, instante)) = paralelo {
        let outro = 1 - i;
        let (p, q) = pontos(i, outro, mira_paralela);
        let fogo=l.fogo_agumon(i,q);
        let (q,tempo_fogo)=fogo.unwrap_or((q,instante));
        match golpe {
            2 => {
                // Quando os dois disparam, separar as trilhas em arcos
                // opostos sem alterar nenhuma das duas miras.
                let desvio = if l.atual == 2 { 19. } else { -32. };
                if fogo.is_some() {
                    disparo(t,boca(i,p),q,tempo_fogo,false,(0xff5627,0xffdb42),0.);
                } else {
                    disparo(t,p,q,tempo_fogo,false,(0xff5627,0xffdb42),desvio);
                }
            }
            4 => if let Some(estado)=l.magma_em_luta(i) {magma_bomb(t,estado);},
            20 => if let Some(estado)=l.agua_em_luta(i) {water_blit(t,estado);},
            49 => odor_spray(t,l.nuvens_em_luta(i)),
            11 => if let Some(estado)=l.megalo_em_luta(i) {
                megalo_spark(t,estado,boca(i,p),raio(i));
            },
            17 => if let Some(estado)=l.gelo_em_luta(i) {
                estatua_gelo(t,estado,boca(i,p),angulos[i],raio(i));
            },
            43 => soco_sonico(t, centro(i), angulos[i], raio(i), instante),
            46 if !l.clipe_interrompido(i) => rastro_megaton(t, centro(i), angulos[i], raio(i), instante),
            38 if !l.clipe_interrompido(i) => rastro_ferrao(t, centro(i), angulos[i], raio(i), instante),
            44 | 48 if !l.clipe_interrompido(i) => rastro_chute(t, centro(i), angulos[i], raio(i), instante),
            _ => {}
        }
        if tempo_impacto(outro).is_some() {
            impacto(t, q, instante, false, false);
        }
    }
    for i in 0..membros.len() {
        if let Some((p,q))=l.poeira_toss(i) {toss_efeito::poeira(t,p,q);}
        for (centro,antes,piso,idade,fim,k) in l.toss_em_luta(i) {
            toss_efeito::desenhar(t,centro,antes,piso,idade,fim,k);
        }
        // Os cristais facetados aparecem à frente da névoa.
        for cristal in [false,true] {
            for (p,tipo,idade,escala,giro,u) in l.gelo_giga(i) {
                if (tipo==1)==cristal {giga_efeito::desenhar(t,p,tipo,idade,escala,giro,u);}
            }
        }
        if let Some((p,idade,rumo,escala))=l.centro_furacao(i) {furacao_efeito::desenhar(t,p,idade,rumo,escala);}
        for (p,origem,idade,rumo) in l.rajadas_furacao(i) {furacao_efeito::rajada(t,p,origem,idade,rumo);}
        for (p,origem,idade) in l.poeira_furacao(i) {furacao_efeito::poeira(t,p,origem,idade);}
        for (p,idade,tipo) in l.faiscas_estatica(i) {estatica_efeito::carga(t,p,idade,tipo);}
        if let Some((p,idade))=l.impacto_estatica(i) {estatica_efeito::impacto(t,p,idade);}
        if let Some((p,idade,raio))=l.aro_mergulho(i) {mergulho_efeito::aro(t,p,idade,raio);}
        for (p,q,idade) in l.poeira_mergulho(i) {mergulho_efeito::poeira(t,p,q,idade);}
        let impactos: Vec<_>=l.impactos_mergulho(i).collect();
        if !impactos.is_empty() {mergulho_efeito::impactos(t,&impactos);}
        for (p,origem,idade) in l.carga_feixe(i) {feixe_efeito::fagulha(t,p,origem,idade);}
        if let Some((p,rumo,idade,comprimento))=l.ponta_feixe(i) {feixe_efeito::desenhar(t,p,rumo,idade,comprimento);}
        for (p,rumo,idade) in l.aros_feixe(i) {feixe_efeito::aro(t,p,rumo,idade);}
        if let Some((p,idade))=l.explosao_feixe(i) {feixe_efeito::impacto(t,p,idade);}
        for (p,origem,idade) in l.carga_agulha(i) {agulha_efeito::fagulha(t,p,origem,idade);}
        for (p,idade) in l.flocos_agulha(i,agulha_efeito::desvios) {agulha_efeito::floco(t,p,idade);}
        if let Some((p,rumo))=l.cristal_agulha(i) {agulha_efeito::desenhar(t,p,[0,rumo,0]);}
        if let Some((p,osso,q,raio))=l.carga_giro(i) {giro_efeito::carga(t,p,osso,q,raio);}
        for (p,rumo,q) in l.rastros_giro(i) {giro_efeito::rastro(t,p,rumo,q);}
        if let Some((p,q,escala))=l.carga_vento(i) {vento_efeito::carga(t,p,q,escala);}
        if let Some((p,antes,n,escala,giro,restante))=l.lamina_vento(i) {
            vento_efeito::desenhar(t,p,antes,n,escala,giro,restante);
        }
        if let Some(estado)=l.nuvem_eletrica(i) {nuvem_efeito::desenhar(t,estado);}
        let (nevoa,onda,contatos)=l.perfume_em_luta(i);
        perfume_efeito::desenhar(t,nevoa,onda,contatos);
    }
    for i in 0..membros.len() {
        for efeito in l.temporais(i) {
            let ponto=|p| l.projetar_tempestade(p);
            if efeito.abertura>0 {tempestade_efeito::abertura(t,efeito.abertura);}
            for &(p,q) in &efeito.poeira {tempestade_efeito::poeira(t,ponto(p),q);}
            for &(p,q,k) in &efeito.claroes {tempestade_efeito::clarao(t,ponto(p),q,k);}
        }
        if let Some(g)=l.quadro_guindaste(i) {
            guindaste_efeito::desenhar(t,g,|a|l.projetar_tempestade(a));
        }
        if let Some((pos,d,v))=l.fagulhas_guindaste(i) {
            guindaste_efeito::luzes(t,pos,d,v,|a|l.projetar_tempestade(a));
        }
        if let Some((p,q))=l.quadro_meltdown(i) {
            meltdown_efeito::desenhar(t,p,q,|a|l.projetar_tempestade(a));
        }
        if let Some((centro,q,fim,pontos))=l.quadro_aurora(i) {
            aurora_efeito::desenhar(t,centro,q,fim,pontos,|p|l.projetar_tempestade(p));
        }
        let ar=l.rastro_arremesso(i);
        for b in &ar.fumaca {
            arremesso_efeito::fumaca(t,l.projetar_tempestade(b.pos),b.idade);
        }
        if let Some((p,rumo,q))=ar.corpo {
            arremesso_efeito::corpo(t,l.projetar_tempestade(p),rumo,q);
        }
        if let Some((p,q))=ar.impacto {
            arremesso_efeito::impacto(t,l.projetar_tempestade(p),q);
        }
        for g in l.desenhos_lagrima(i) {
            let ponto=|p| l.projetar_tempestade(p);
            if let Some((p,r))=g.fonte {lagrima_efeito::fonte(t,ponto(p),r,g.q,false);}
            if let Some((p,r))=g.anel {lagrima_efeito::fonte(t,ponto(p),r,g.q,true);}
            if let Some((p,n,k))=g.gota {lagrima_efeito::gota(t,ponto(p),n,k);}
            for b in &g.respingos {lagrima_efeito::respingo(t,ponto(b.pos));}
        }
        for (p,idade,luz) in l.nuvem_veneno(i) {veneno_efeito::desenhar(t,p,idade,luz);}
        if let Some((p,q))=l.calor_laser(i) {laser_efeito::desenhar(t,p,q);}
        if let Some(idade)=l.idade_nevasca(i) {inverno_efeito::desenhar(t,idade);}
    }
    for (centro,idade) in l.explosoes_magma() {explosao_magma(t,centro,idade);}
    if !l.solo {
        let (x, y) = if dupla {
            apoio_treinador(l.ilha, membros[1].id, zoom, medidas[1].0)
        } else if gelo {
            (433., 626.)
        } else {
            (180., 554.)
        };
        t.sombra(x, y, 11. * zoom, 141.);
        let comando = tempo_ataque(0);
        a.desenhar(
            0,
            if comando.is_some() { 2 } else { 0 },
            comando.unwrap_or(j.tempo),
            if dupla { -2.06 } else { 2.02 },
            x,
            y,
            zoom,
            W,
            H,
            &mut t.px,
            &mut t.z,
        );
    }
    cabeca
}
struct Participante {
    id: u32,
    vivo: bool,
    condicao: u8,
    achatamento: f32,
    ativo: bool,
    alvo: bool,
}
fn a_distancia(atual: usize, alcance: f32, especial: bool) -> bool {
    !matches!(
        atual,
        24 | 26 | 37 | 38 | 43..=48 | 55 | 57 | 62 | 75 | 79 | 81 | 83 | 95 | 100 | 102 | 105 | 255
    ) && (especial || alcance > 0. || matches!(atual, 12 | 21 | 121))
}

fn apoio_treinador(ilha: Option<usize>, id: u32, zoom: f32, largura: f32) -> P {
    // O limite direito de MAYO08A é o rio. Abaixo da faixa de combate,
    // o treinador pode apontar para a dupla sem avançar sobre a margem.
    if ilha == Some(9) && id == 175 {
        return (726., 582.);
    }
    if ilha == Some(100) {
        match id {
            72 => return (710., 549.),
            105 => return (1059., 312.),
            _ => {}
        }
    }
    // A passarela do cume se estreita logo depois dos blocos centrais.
    if ilha == Some(222) && id == 136 {
        return (925., 553.);
    }
    let x = (1064. + (0.145 * zoom * largura - 192.).max(0.) * 0.56).min(1160.);
    (x, 512.)
}

pub(crate) fn classica(t: &mut Tela, a: &Atores, j: &Jogo, zoom: f32) -> [P; 4] {
    let Some(l) = j.luta.as_ref() else {
        return [(0., 0.); 4];
    };
    let rivais = l.oponentes();
    // Ler o conjunto inteiro. Se uma posição faltar, preservar a câmera e
    // as marcações da formação anterior para todos os atores daquele duelo.
    let trajetos = (0..=rivais.len().min(3)).try_fold([((0., 0.), false); 4], |mut p, i| {
        p[i] = l.apoio_luta(i)?;
        Some(p)
    });
    if rivais.len() > 1 || trajetos.is_some() {
        let mut membros = Vec::with_capacity(4);
        membros.push(Participante {
            id: j.f.amigo,
            vivo: j.f.pv > 0,
            condicao: l.condicao(0),
            achatamento: l.achatamento(0),
            ativo: false,
            alvo: false,
        });
        membros.extend(rivais.iter().take(3).map(|o| Participante {
            id: o.id,
            vivo: o.pv > 0,
            condicao: o.condicao,
            achatamento: o.achatamento,
            ativo: o.ativo,
            alvo: o.alvo,
        }));
        return formacao(t, a, j, zoom, &membros, trajetos);
    }
    let ids = [j.f.amigo, l.ativo().id];
    let medidas = [0, 1].map(|i| porte(ids[i], a.espaco_luta(ids[i], i == 0)));
    let zoom = zoom
        .min(335. / (0.145 * medidas[0].0.max(medidas[1].0)))
        .min(266. / (0.145 * medidas[0].1.max(medidas[1].1)));
    let fim = l.fase >= 3;
    let caido = [j.f.pv <= 0, l.ativo().pv <= 0];
    let golpe = matches!(l.fase, 1 | 2) && l.acao == 0;
    let vez = usize::from(l.fase == 2);
    let alvo = 1 - vez;
    let dir = if vez == 0 { 1. } else { -1. };
    let tempo = if golpe { l.tempo } else { 0. };
    let apoio = l.reforco();
    let longe = a_distancia(l.atual, l.alcance, l.especial);
    let avanco = suave(0.10, 0.39, tempo) * (1. - suave(0.47, 0.81, tempo));
    let recuo = suave(0.394, 0.475, tempo) * (1. - suave(0.50, 0.78, tempo));
    let bloqueio = l.defesa && alvo == 0 && !l.especial && !l.acertou;
    let esquiva = tempo >= 0.399 && !l.acertou && !bloqueio && !apoio;
    let (sn, cs) = (j.tempo * 1.17).sin_cos();
    let base = [0, 1].map(|i| {
        let (pose, tempo_pose) = pose_combate(
            l.tempo_clipe_tecnica(i).or_else(|| (golpe && vez == i && !l.clipe_interrompido(i)).then_some(tempo)),
            l.condicao(i) == 3 || caido[i],
            l.quadro_distracao(i),
            false,
            j.tempo,
        );
        let pose = pose_do_lutador(i,ids[i],pose,l.atual);
        let angulo = match (i, l.ilha, ids[i]) {
            (0, _, _) => 1.24 + 0.28 * sn,
            // De três quartos, a espada de Tekkamon aparece ao lado da
            // luva e a face de SkullGreymon fica à frente das costelas.
            (_, Some(68), 90) => -0.94 + 0.14 * sn,
            (_, Some(221), 148) => -1.22 + 0.16 * sn,
            (_, Some(247), 130) | (_, Some(254), 172) | (_, Some(222), 136) => -1.17 + 0.13 * sn,
            _ => -1.93 + 0.28 * sn,
        };
        let f = Figura {
            id: ids[i],
            tamanho: medidas[i],
            x: 0.,
            angulo,
            pose,
            tempo: tempo_pose,
            luta: None,
        };
        let forma = figura_campo(a, f, zoom, l.achatamento(i));
        if caido[i] {
            let t = if golpe { suave(0.42, 0.72, tempo) } else { 1. };
            queda(forma, if i == 0 { -1.47 * t } else { 1.47 * t })
        } else {
            forma
        }
    });
    let largura = base.each_ref().map(|s| s.direita - s.esquerda);
    let meio = base.each_ref().map(|s| 0.5 * (s.esquerda + s.direita));
    let contato = (largura[0] + largura[1]) * 0.5 + 6.;
    let abertura = contato.max(152.) + 94. + l.distancia * 189. + 22. * cs;
    let mut x = [
        640. - abertura * 0.5 + 18. * sn,
        640. + abertura * 0.5 + 18. * sn,
    ];
    let mut piso = [340. - 40. * cs, 410. + 40. * cs];
    if !apoio && !longe {
        x[vez] += dir * (abertura - contato) * avanco;
        piso[vez] += (piso[alvo] - piso[vez]) * avanco;
    }
    x[alvo] += dir
        * recuo
        * if esquiva {
            59.
        } else if bloqueio || apoio {
            0.
        } else {
            24.
        };
    if esquiva {
        piso[alvo] -= 52. * recuo
    }
    let mut pe = piso;
    if !apoio && !longe {
        pe[vez] -= (avanco * PI).sin() * 13.
    }
    let mut cabeca = [(0., 0.); 4];
    for i in 0..2 {
        let s = &base[i];
        // Reserva para o aviso de dano e para os efeitos acima da cabeça.
        let topo = if i == 1 { 224. } else { 202. };
        pe[i] = pe[i].max(topo + s.alto);
        piso[i] = piso[i].max(pe[i]);
        let r = (largura[i] * 0.45).clamp(15., 119.);
        t.sombra(x[i], piso[i] - 2., r, 152.);
        cabeca[i] = (x[i], pe[i] - s.alto);
    }
    for i in [alvo, vez] {
        let f = if i == alvo && l.acertou && !apoio && tempo >= 0.399 {
            (202. * (1. - suave(0.4, 0.53, tempo))) as u32
        } else {
            0
        };
        pintar(t, &base[i], x[i] - meio[i], pe[i].round() as i32, f);
        if !caido[i] {
            sinal(t,cabeca[i],l.condicao(i),j.tempo,i==vez && apoio,l.bolhas_arremesso(i));
        }
    }
    let ponto = |i: usize| (x[i], pe[i] - base[i].alto * 0.51);
    let mut alvo_pt = ponto(alvo);
    alvo_pt.0 -= dir * largura[alvo] * 0.25;
    if esquiva {
        alvo_pt.1 += 53.;
        alvo_pt.0 -= dir * 51.
    }
    if l.defesa {
        let (x, y) = ponto(0);
        escudo(
            t,
            (x + largura[0] * 0.55, y),
            (base[0].alto * 0.53).clamp(31., 112.),
            1.,
            j.tempo,
            0.86,
        );
    }
    if golpe && longe && !apoio {
        let p = ponto(vez);
        energia(
            t,
            (p.0 + dir * largura[vez] * 0.39, p.1),
            alvo_pt,
            tempo,
            l.especial,
            l.tipo,
            l.atual,
        );
    }
    if !apoio && tempo >= 0.399 && (l.acertou || bloqueio) {
        impacto(t, alvo_pt, tempo, bloqueio, l.especial)
    }

    if l.solo {
        return cabeca;
    }
    // O treinador assiste de fora do espaço de contato, à escala da dupla.
    // Mantém o apoio no piso, sem acompanhar os saltos do inimigo.
    let (x, y) = apoio_treinador(l.ilha, ids[1], zoom, medidas[1].0);
    t.sombra(x, y, 11. * zoom, 141.);
    a.desenhar(
        0,
        u8::from(golpe && vez == 0 && !fim) * 2,
        if vez == 0 && golpe { tempo } else { j.tempo },
        -2.06,
        x,
        y,
        zoom,
        W,
        H,
        &mut t.px,
        &mut t.z,
    );
    cabeca
}

#[test]
fn ninjamon_seleciona_apenas_clipe_visual() {
    // O seletor por técnica é independente da faixa física. Para a
    // ficha da missão, Atores reaproveita o ATC 2 (clipe 46 de EIGA).
    assert_eq!([4,44,36,89].map(|g| tecnica_mmd(175,2,g)), [crate::atores::MAGMA,crate::atores::CHUTE,48,49]);
    assert!(crate::atores::CLIPES_MAGMA.contains(&[175,46,41]));
    for [id,_,_] in crate::atores::CLIPES_MAGMA {
        assert_eq!(tecnica_mmd(id,2,4),crate::atores::MAGMA);
        assert_eq!(tecnica_mmd(id,40,4),40);
    }
    assert_eq!(tecnica_mmd(58,2,44), crate::atores::CHUTE);
    for id in [6,22,23,100,105,130] {
        assert_eq!(tecnica_mmd(id,2,17),crate::atores::ESTATUA);
        assert_eq!(tecnica_mmd(id,40,17),40);
    }
    assert_eq!(tecnica_mmd(144,2,17),49);
    assert_eq!(tecnica_mmd(58,2,38), crate::atores::FERRAO);
    assert_eq!(tecnica_mmd(19,2,38), crate::atores::FERRAO);
    assert_eq!(tecnica_mmd(19,40,38), 40);
    assert_eq!(tecnica_mmd(173,2,38), 46);
    assert_eq!(tecnica_mmd(5,2,44), crate::atores::CHUTE);
    for id in [26,33,36,75] { assert_eq!(tecnica_mmd(id,2,48), crate::atores::CHUTE); }
    assert_eq!(tecnica_mmd(148,2,48), 46);
    assert_eq!(tecnica_mmd(5,2,48), 2);
    assert_eq!(tecnica_mmd(26,40,48), 40);
    assert_eq!(tecnica_mmd(175,40,44), 40);
}

#[test]
fn ninjamon_treinador_em_terra() {
    use crate::paisagem::{Camera, Surface};
    let ilha = crate::ilha::Ilha::nova(std::path::Path::new("recursos"));
    let a = ilha.area(9).unwrap();
    let planta = Surface {
        terreno: false,
        w: 4 * a.largura,
        h: 4 * a.altura,
        pixels: Vec::new(),
        altura: Vec::new(),
    };
    // Posição do oponente em MAYO08A e câmera de arena.rs. Conferir
    // a área dos pés na grade do mapa, inclusive as bordas da sombra.
    let cam = Camera::nova(&planta, (187.509, 525.609), 3.);
    let livre = |(x, y): P| a.livre(cam.x + x / cam.zoom, cam.y + y / cam.zoom);
    let (x, y) = apoio_treinador(Some(9), 175, 3., 160.);
    for dx in [-33., 0., 33.] {
        for dy in [-12., 0., 12.] {
            assert!(livre((x + dx, y + dy)));
        }
    }
    assert!(y > 485. && y + 12. < 604.);
    let geral = apoio_treinador(None, 175, 3., 160.);
    assert!(!livre(geral));
    assert_eq!(geral, apoio_treinador(Some(10), 175, 3., 160.));
    assert_eq!(geral, apoio_treinador(Some(9), 3, 3., 160.));
}

#[cfg(test)]
#[test]
fn megadramon_seleciona_apenas_golpes_da_ficha(){
    assert_eq!([46,42,41,11].map(|g|tecnica_mmd(130,2,g)),[46,47,48,49]);
    assert_eq!([11,14,15,69].map(|g|tecnica_mmd(131,2,g)),[46,47,48,49]);
    assert_eq!([6,7,47,79].map(|g|tecnica_mmd(136,2,g)),[46,47,49,53]);
    assert_eq!([46,8,25,106].map(|g|tecnica_mmd(115,2,g)),[46,48,50,52]);
    assert_eq!([7,8,14,96].map(|g|tecnica_mmd(174,2,g)),[46,47,48,49]);
    assert_eq!([46,16,29,78].map(|g|tecnica_mmd(172,2,g)),[46,47,48,49]);
    assert_eq!(tecnica_mmd(172,2,37),2);
    assert_eq!(tecnica_mmd(172,1,46),1);
    for id in [6, 40, 54, 136, 148] {
        assert_eq!(tecnica_mmd(id,2,46),crate::atores::MEGATON);
        assert_eq!(tecnica_mmd(id,40,46),40);
    }
    for id in [70, 90, 115, 130, 137, 172] {
        assert_eq!(tecnica_mmd(id,2,46),46);
    }
}

#[test]
fn kokatorimon_apenas_os_golpes_do_mapa() {
    assert_eq!([44,42,11,97].map(|g| tecnica_mmd(168,2,g)), [crate::atores::CHUTE,47,48,50]);
    assert_eq!(tecnica_mmd(168,2,14), 2);
    assert_eq!(pose_do_lutador(1,168,2,14),2);
    assert_eq!(pose_do_lutador(0,168,2,14),crate::atores::TEMPESTADE);
    assert_eq!(pose_do_lutador(1,85,2,14),crate::atores::TEMPESTADE);
    assert_eq!(pose_do_lutador(1,3,2,14),2);
    assert_eq!(pose_do_lutador(0,168,40,14),40);
    assert_eq!(tecnica_mmd(50,2,97), 2);
    assert_eq!(tecnica_mmd(168,40,97), 40);
}

#[test]
fn raros_movimentos_ativos(){
    assert_eq!([38,33,14,73].map(|g|tecnica_mmd(173,2,g)),[46,47,48,49]);
    assert_eq!([46,47,30,68].map(|g|tecnica_mmd(137,2,g)),[46,47,49,50]);
    assert_eq!([27,26,25,77].map(|g|tecnica_mmd(149,2,g)),[47,48,49,50]);
    assert_eq!(tecnica_mmd(149,19,25),19);
    assert_eq!(tecnica_mmd(137,2,26),2);
}
#[test]
fn garurumon_clipes_de_frzl08() {
    assert_eq!([42,16,17,64].map(|g|tecnica_mmd(144,2,g)),[47,48,49,50]);
    assert_eq!(tecnica_mmd(144,2,47),2);
    assert_eq!(tecnica_mmd(22,2,42),2);
    assert_eq!(tecnica_mmd(144,40,42),40);
}
#[test]
fn etemon_golpes_de_mayo04a() {
    assert_eq!([44,47,42,92].map(|g| tecnica_mmd(162,2,g)), [crate::atores::CHUTE,47,48,50]);
    assert_eq!(tecnica_mmd(42,2,92),2);
    assert_eq!(tecnica_mmd(162,40,47),40);
}
