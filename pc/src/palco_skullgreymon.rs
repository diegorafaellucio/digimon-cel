// YAKA, CHKA01, SAIB. Os quadros são contados a partir de zero, a 20 Hz.
// As coordenadas de encontro usam a câmera de cada MAP da edição americana.
fn periodo_esku(c: CenaSkullGreymon, i: u8, entra: bool) -> f32 {
    use CenaSkullGreymon::*;
    match (c, i, entra) {
        (Entrada, 0, true) => 233.,
        (Entrada, 0, false) => 45.,
        (Entrada, 1, false) => 50.,
        (Entrada, 2, false) => 12.,
        (Chave, 0, false) => 20.,
        (Geladeira, 0, true) => 25.,
        (Geladeira, 2 | 7, true) => 5.,
        (Geladeira, 2, false) => 75.,
        (Cripta, 0 | 1 | 18, true) => 13.,
        (Cripta, 18, false) => 40.,
        (Cripta, 24, false) => 50.,
        (Jantar, 0, true) => 6.,
        (BuscaSalao, 0, true) => 55.,
        (BuscaSalao, 0, false) => 10.,
        (BuscaCripta, 0, true) => 25.,
        (Devimon, 0, true) => 15.,
        (Devimon, 0, false) => 30.,
        (Devimon, 1 | 8, false) => 25.,
        (Devimon, 5, false) => 15.,
        (Devimon, 7 | 10, false) => 20.,
        (Devimon, 9, false) => 40.,
        (Devimon, 11, false) => 34.,
        (Devimon, 12, false) => 10.,
        (Porta, 0, true) => 20.,
        (Porta, 2, true) => 1.,
        (Porta, 2, false) => 10.,
        (Fechadura, 0, true) => 1.,
        (Fechadura, 0, false) => 10.,
        (Fechadura, 1..=3, true) => 6.,
        (Queda, 0, false) => 10.,
        (Queda, 1 | 5, false) => 1.,
        (Queda, 2, true) => 20.,
        (Queda, 2, false) => 15.,
        (Queda, 3, false) => 36.,
        (Tekkamon, 0, false) => 1.,
        (Tekkamon, 1, true) => 10.,
        (Laboratorio, 0, false) => 92.,
        (Laboratorio, 5 | 6, false) => 1.,
        (Laboratorio, 7, true) => 4.,
        (Laboratorio, 7, false) => 60.,
        (Laboratorio, 8, false) => 10.,
        (Cela, 0, true) => 15.,
        (Resgate, 0, false) => 35.,
        (Resgate, 5, false) => 15.,
        (Resgate, 14, false) => 10.,
        _ => 0.,
    }
}
fn duracao_skullgreymon(
    _: &crate::jogo::Jogo,
    cena: CenaSkullGreymon,
    i: u8,
    entrada: bool,
) -> f32 {
    periodo_esku(cena, i, entrada)
}

// ESKU #29 em q28 pede 817, ou VLALL, programa zero, nota 49.
// O banco 3 é carregado pelo parceiro em 800A44E8. Monzaemon é mudo.
fn voz_esku(id: u32) -> Option<u8> {
    const SOM: [u8; 66] = [
        0, 42, 42, 118, 118, 119, 120, 84, 119, 127, 121, 122, 126, 42, 0, 42, 42, 118, 118, 124,
        127, 84, 123, 120, 121, 189, 119, 42, 126, 42, 42, 118, 118, 125, 120, 122, 125, 42, 123,
        122, 126, 126, 128, 42, 42, 118, 118, 123, 120, 121, 84, 124, 120, 120, 119, 42, 118, 118,
        42, 84, 124, 121, 0, 120, 119, 128,
    ];
    SOM.get(id as usize).copied().filter(|&s| s != 0)
}

fn ouvir_esku(
    c: CenaSkullGreymon,
    i: u8,
    entra: bool,
    id: u32,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaSkullGreymon::*;
    let marca = |q: f32| de < q.max(0.001) && ate >= q.max(0.001);
    let ausentes: &[(u8, u8)] = &[];
    let eventos: &[(u8, u8)] = match (c, i, entra) {
        (Geladeira, 2, true) => &[(5, 178)],
        (Cripta, 18, false) => &[(18, 184), (26, 184), (31, 184)],
        (Devimon, 7, false) => &[(0, 181)],
        (Queda, 0, false) => &[(0, 179)],
        (Queda, 1, false) => &[(0, 180)],
        (Queda, 5, false) => &[(0, 179), (0, 180)],
        (Fechadura, 0, true) | (Porta, 2, true) => &[(0, 178)],
        (Fechadura, 0, false) | (Porta, 2, false) => &[(0, 176)],
        (Fechadura, 1..=3, true) | (Porta, 0, true) => &[(0, 177), (5, 177)],
        (Laboratorio, 0, false) => &[(66, 16), (79, 16)],
        (Laboratorio, 5, false) => &[(0, 183)],
        (Laboratorio, 7, false) => &[(0, 182)],
        _ => ausentes,
    };
    if let (Queda, 2, true) = (c, i, entra) {
        for (q, s) in crate::atores::sons_queda(id, 43) {
            if marca(q as f32) {
                tocar(s);
            }
        }
    }
    for q in 0..=ate.clamp(0., 233.) as u32 {
        if !marca(q as f32) {
            continue;
        }
        for &(x, s) in eventos {
            if x as u32 == q {
                tocar(s);
            }
        }
        if matches!((c, i, entra, q), (Laboratorio, 0, false, 50)) {
            if let Some(s) = voz_esku(id) {
                tocar(s);
            }
        }
        // FD52 param. 1 é o clipe #3. Para FC4E o mesmo parâmetro pede #4.
        let (partida, fim, fd, fc) = match (c, i, entra) {
            (Laboratorio, 0, false) => (0, 18, 3, 4),
            (Cripta, 0 | 1 | 18, true) => (0, 8, 3, 0),
            (Cripta, 24, false) if q >= 40 => (40, 50, 2, 2),
            (Cripta, 24, false) => (30, 40, 2, 0),
            (Devimon, 1 | 8, false) => (0, 20, 3, 4),
            (Devimon, 11, false) => (0, 34, 3, 0),
            (Entrada, 0, false) => (0, 30, 2, 0),
            (Queda, 3, false) => (0, 16, 2, 0),
            _ => continue,
        };
        if q < partida || q >= fim {
            continue;
        }
        let u = q - partida;
        if let Some(s) = crate::atores::som_fatorial(
            0,
            fd,
            if i == 24 {
                q - 30
            } else if i == 11 && q >= 16 {
                q - 16
            } else {
                u
            },
        ) {
            tocar(s);
        }
        if fc != 0 {
            if let Some(s) = crate::atores::som_fatorial(id, fc, u) {
                tocar(s);
            }
        }
    }
}
fn sons_skullgreymon(
    j: &crate::jogo::Jogo,
    cena: CenaSkullGreymon,
    i: u8,
    m: MovimentoSkullGreymon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    ouvir_esku(cena, i, m.entrada, j.f.amigo, m.q, ate.min(m.fim), tocar);
}
fn sons_fala_skullgreymon(
    j: &crate::jogo::Jogo,
    cena: CenaSkullGreymon,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if matches!((cena, i), (CenaSkullGreymon::Queda, 2)) {
        for (q, s) in crate::atores::sons_queda(j.f.amigo, 44) {
            let q = (q as f32).max(0.001);
            if de < q && ate >= q {
                tocar(s);
            }
        }
    }
}

fn plano_skullgreymon(
    j: &crate::jogo::Jogo,
    cena: CenaSkullGreymon,
    i: u8,
    t: Pe,
    p: Pe,
) -> PlanoCanion {
    let (t, p) = j.pc.origem_skullgreymon.unwrap_or((t, p));
    let m = j.pc.cena_skullgreymon;
    palco_esku(
        cena,
        i,
        j.f.amigo,
        t,
        p,
        m.map_or(0., |m| m.q.clamp(0., m.fim)),
        m.is_some_and(|m| m.entrada),
        m.is_some_and(|m| !m.entrada),
        j.pc.tempo_fala.max(0.) * 20.,
    )
}

fn panoramica_esku(pe: Pe, q: f32) -> Pe {
    let mut a = pe;
    let mut t = q - 50.;
    for (b, n) in [
        ((197.137, 501.055), 30.),
        ((293.406, 213.70), 50.),
        ((490.962, 213.70), 30.),
        ((583.242, 501.178), 50.),
        (pe, 20.),
    ] {
        if t <= n {
            return interpolar_gc(a, b, t / n);
        }
        a = b;
        t -= n;
    }
    pe
}

// Conservar as coordenadas de interação e afastar só a marcação do palco
// em corredores estreitos. Sempre voltar ao par do campo ao encerrar.
fn palco_esku(
    c: CenaSkullGreymon,
    i: u8,
    id: u32,
    t: Pe,
    p: Pe,
    q: f32,
    entrada: bool,
    saida: bool,
    fala: f32,
) -> PlanoCanion {
    use CenaSkullGreymon::*;
    let fase = |x: u8, n: f32| {
        if i > x {
            n
        } else if i == x && saida {
            q.min(n)
        } else {
            0.
        }
    };
    let u = if entrada {
        q
    } else {
        fala + if saida { q } else { 0. }
    };
    let pos = |x: Pe, y: Pe, f: f32| interpolar_gc(x, y, f);
    let olhar = |a: Pe, b: Pe| olhar_gc(a, b);
    let mut fd = t;
    let mut fc = p;
    let mut a = std::f32::consts::PI;
    let mut b = olhar(fc, fd);
    let mut treino = (0, u);
    let mut parceiro = (0, u);
    let mut centro = (t.0, t.1 + 8.);
    let mut zoom = 3.5;
    let mut atores = Vec::with_capacity(4);
    match c {
        Laboratorio => {
            let fim = (628.262, 198.144);
            let fim_p = (581.842, 210.843);
            let alvo = (683.683, 173.730);
            let r = fase(0, 92.);
            fd = pos(t, fim, r / 18.);
            fc = pos(p, fim_p, r / 18.);
            a = olhar(fd, alvo);
            b = olhar(fc, alvo);
            if saida && i == 0 && q < 18. {
                a = olhar(t, fim);
                b = olhar(p, fim_p);
                treino = (3, q);
                parceiro = (4, q);
            }
            zoom = 3.18;
            centro = pos((609., 210.), (640., 210.), r / 22.);
            if i < 8 {
                let (clipe, tempo) = if i == 7 && saida {
                    (28, q)
                } else if r < 22. {
                    (28, u)
                } else if i == 0 {
                    (29, r - 22.)
                } else {
                    (0, u)
                };
                atores.push(AtorCanion::novo(148, alvo, -1.2745).pose(clipe, tempo));
            } else {
                a = -1.57;
                centro = pos((640., 210.), fd, q / 10.);
            }
        }
        Tekkamon => {
            let alvo = (171.102, 167.903);
            fd = if (fd.0 - alvo.0).hypot(fd.1 - alvo.1) < 44. {
                (132., 202.)
            } else {
                fd
            };
            fc = (fd.0 - 56., fd.1 + 10.);
            a = olhar(fd, alvo);
            b = olhar(fc, alvo);
            zoom = 4.;
            centro = (158., 209.);
            if i == 0 {
                atores.push(AtorCanion::novo(90, alvo, olhar(alvo, fd)).pose(0, u));
            }
        }
        Resgate | Cela => {
            let chefe = (624.965, 376.187);
            let fantasma = (651.215, 442.998);
            fd = if (fd.0 - chefe.0).hypot(fd.1 - chefe.1) < 52. {
                (565., 389.)
            } else {
                fd
            };
            fc = (fd.0 - 58., fd.1 + 10.);
            centro = (598., 429.);
            zoom = 2.62;
            a = olhar(fd, chefe);
            b = olhar(fc, chefe);
            let abrir = matches!(c, Resgate) && (i > 0 || (saida && q >= 20.));
            let olhar_fd = abrir && (i > 0 || q >= 30.);
            // 193154 e 193158 pedem #21, ausente nos dois MMD. O SLUS
            // ignora esse pedido e só troca #28 por #0 em 193166 e 193170.
            for (ator, pe, ang) in [(177, chefe, -2.3537), (157, fantasma, -0.3718)] {
                let ang = if olhar_fd { olhar(pe, fd) } else { ang };
                atores.push(AtorCanion::novo(ator, pe, ang).pose(
                    if abrir { 0 } else { 28 },
                    if abrir && i == 0 { q - 20. } else { u },
                ));
            }
            if matches!(c, Cela) {
                treino = (19, if entrada { q } else { 15. + u });
            } else if i == 5 && saida {
                treino = (19, q);
            } else if i == 6 {
                treino = (19, 15. + u);
            }
            if i == 14 && saida {
                centro = pos(centro, fd, q / 10.);
            }
        }
        Cripta => {
            let alvo = (295.613, 299.346);
            let s = if entrada { q } else { 13. };
            let base = (257., 323.);
            let porta = (210.068, 406.641);
            fd = pos(t, base, s / 8.);
            fc = if p.0 > 206. || (p.1 - 320.).abs() > 58. {
                (196., 336.)
            } else {
                p
            };
            a = olhar(fd, alvo);
            b = olhar(fc, alvo);
            if s < 8. {
                treino = (3, q);
            }
            let r = fase(24, 50.);
            let pe = pos(alvo, porta, r / 30.);
            centro = (258., 329.);
            zoom = 3.48;
            if r < 30. {
                let (canal, v) = if s < 8. {
                    (28, 0.)
                } else if i == 18 && saida {
                    (30, q)
                } else if i <= 18 {
                    (29, if entrada { s - 8. } else { 5. + u })
                } else {
                    (0, u)
                };
                let ang = if r > 0. {
                    olhar(alvo, porta)
                } else if i >= 19 {
                    olhar(alvo, fd)
                } else {
                    -0.5482
                };
                atores.push(AtorCanion::novo(177, pe, ang).pose(canal, v));
            }
            if r > 0. {
                a = olhar(fd, porta);
                b = olhar(fc, porta);
                centro = pos(centro, porta, r / 50.);
                if r >= 30. {
                    fd = pos(fd, porta, (r - 30.) / 28.);
                    treino = (2, r - 30.);
                }
                if r >= 40. {
                    fc = pos(fc, porta, (r - 40.) / 28.);
                    parceiro = (2, r - 40.);
                }
            }
        }
        Jantar => {
            // No DWC2 a mesa ocupa a metade inferior direita. Manter o encaixe
            // da malha e animar a chegada por seis ciclos (FD6C e FC6C).
            let l = if entrada { q / 6. } else { 1. };
            fd = pos((230., 163.), (254., 117.), l);
            fc = pos((332., 168.), (317., 132.), l);
            let mestre = (45., 145.);
            a = if i >= 9 { olhar(fd, mestre) } else { -1.15 };
            b = olhar(fc, mestre);
            atores.push(
                AtorCanion::novo(177, mestre, if i < 2 { 1.28 } else { olhar(mestre, fd) })
                    .pose(0, u),
            );
            centro = (192., 145.);
            zoom = 3.34;
        }
        Entrada => {
            let alvo = (382.804, 537.195);
            let r = fase(0, 30.);
            fd = pos(t, alvo, r / 30.);
            fc = (t.0 - 65., t.1 - 10.);
            b = olhar(fc, fd);
            centro = (fd.0, fd.1 + 6.);
            zoom = 3.25;
            if entrada {
                centro = panoramica_esku(t, q);
                a = match q as u32 {
                    0..=19 => 0.,
                    30..=39 => 2.35,
                    40..=209 => -2.35,
                    210..=229 => 2.35,
                    _ => 3.141593,
                };
            }
            if i == 0 && saida {
                if q < 30. {
                    treino = (2, q);
                } else {
                    treino = (24, q - 30.);
                }
            } else if i == 1 {
                if !saida {
                    treino = (24, 15. + u);
                } else if q >= 40. {
                    a = olhar(fd, fc);
                }
            } else if i == 2 {
                a = if saida {
                    olhar(fd, fc) + q / 12. * (std::f32::consts::PI - olhar(fd, fc))
                } else {
                    olhar(fd, fc)
                };
            }
        }
        Devimon => {
            let r = fase(1, 20.);
            let voo = fase(8, 20.);
            let descida = fase(9, 40.);
            let retirada = fase(11, 34.);
            let canto = (384., 258.002);
            let meio = (403.292, 345.374);
            let frente = (384., 446.658);
            let fim = (394.997, 596.749);
            let alvo = if descida < 5. {
                pos(canto, meio, descida / 5.)
            } else if descida <= 25. {
                meio
            } else if retirada == 0. {
                pos(meio, frente, (descida - 25.) / 5.)
            } else {
                pos(frente, fim, retirada / 12.)
            };
            let dupla = pos((337., 383.), (332., 351.), voo / 20.);
            let dupla2 = pos((432., 383.), (454., 356.), voo / 20.);
            fd = pos(t, dupla, r / 20.);
            fc = pos((t.0 + 62., t.1 - 10.), dupla2, r / 20.);
            a = olhar(fd, alvo);
            b = olhar(fc, alvo);
            if i == 0 {
                treino = (25, if entrada { q } else { 15. + fala });
                if saida {
                    treino = (0, q);
                }
            }
            if i == 5 && saida {
                treino = (20, q);
            } else if i == 6 {
                treino = (20, 15. + u);
            }
            if (i == 1 || i == 8) && saida && q < 20. {
                treino = (3, q);
                parceiro = (4, q);
            }
            if retirada > 0. {
                fd = if retirada < 16. {
                    pos(fd, (392., 378.), retirada / 16.)
                } else {
                    pos((392., 378.), (392.388, 445.763), (retirada - 16.) / 18.)
                };
                a = 0.;
                b = olhar(fc, fd);
                if i == 11 {
                    treino = (3, if q < 16. { q } else { q - 16. });
                }
            }
            let cam = pos(t, (384., 300.228), fase(0, 30.) / 30.);
            let aberto = pos(cam, (384., 358.), r / 20.);
            centro = pos(aberto, (384., 425.), (descida - 5.) / 20.);
            zoom = 3.22 - 0.98 * (fase(0, 30.) / 30.);
            if i == 12 {
                centro = pos(centro, fd, q / 10.);
            }
            if retirada < 16. {
                let instante = if i == 7 && saida {
                    Some(q)
                } else if i >= 8 {
                    Some(
                        20. + u
                            + match i {
                                8 => 0.,
                                9 => 25.,
                                10 => 65.,
                                _ => 85.,
                            },
                    )
                } else {
                    None
                };
                let (anim, v) = instante.map_or((0, u), |v| (28, v));
                let ang = if retirada > 0. {
                    0.
                } else if i >= 11 {
                    olhar(alvo, fd)
                } else {
                    0.
                };
                atores.push(AtorCanion::novo(6, alvo, ang).pose(anim, v));
            }
        }
        Queda => {
            if (2..=4).contains(&i) {
                let r = fase(3, 16.);
                let alvo = (399.258, 359.193);
                fd = pos(t, alvo, r / 16.);
                fc = (t.0 - 52., t.1 + 5.);
                centro = (370., 387.);
                zoom = 3.75;
                a = olhar(fd, fc);
                if entrada {
                    treino = (18, q);
                    parceiro = (43, q);
                } else {
                    parceiro = (44, if i == 2 { u } else { 40. + u });
                    if i == 2 {
                        treino = if saida { (24, q) } else { (18, 20. + u) };
                    }
                    if i == 3 && !saida {
                        treino = (24, 15. + u);
                    }
                    if i == 3 && saida {
                        if q < 16. {
                            treino = (2, q);
                            a = olhar(t, alvo);
                        } else if q < 26. {
                            a = -1.93;
                        } else {
                            a = 1.99;
                        }
                    }
                }
                b = olhar(fc, fd);
            }
        }
        Porta | Fechadura => {
            a = 1.57;
            if matches!(c, Porta) && i == 0 {
                if !entrada || q >= 5. {
                    treino = (16, if entrada { q - 5. } else { 15. + u });
                }
            }
        }
        Chave => {
            a = olhar(t, (184., 272.));
            if i == 0 && saida {
                treino = (12, q);
            } else if i > 0 {
                treino = (12, 14.);
            }
        }
        Geladeira => {
            a = -1.57;
            if i == 2 && saida && q >= 60. {
                treino = (24, q - 60.);
            }
            if i == 3 {
                treino = (24, 15. + u);
            }
        }
        BuscaSalao => {
            a = -1.57;
            let ponto = (277.411, 356.664);
            centro = if entrada {
                pos(t, ponto, (q - 25.) / 30.)
            } else if saida {
                pos(ponto, t, q / 10.)
            } else {
                ponto
            };
        }
        BuscaCripta => {}
        Salao => {
            let chefe = (200.214, 292.603);
            atores.push(AtorCanion::novo(177, chefe, olhar(chefe, fd)).pose(0, u));
            a = olhar(fd, chefe);
            b = olhar(fc, chefe);
        }
    }
    atores.push(AtorCanion::novo(0, fd, a).pose(treino.0, treino.1));
    atores.push(AtorCanion::novo(id, fc, b).pose(parceiro.0, parceiro.1));
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}

// Os degraus de YAKA11A já estão embutidos na projeção do MAP.
// A grade de colisão continua intacta. Neutralizar só a faixa visual
// onde o chefe voa por cima do tapete e a dupla sobe durante 52/57.
pub(crate) fn escada_skullgreymon(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera) {
    use crate::tela::{H, W};
    let (x, y) = cam.tela((272., 129.));
    let (u, v) = cam.tela((497., 408.));
    let a = (x as usize).min(W);
    let b = (u as usize).min(W);
    for linha in (y as usize).min(H)..(v as usize).min(H) {
        t.z[linha * W + a..linha * W + b].fill(0.);
    }
}

#[cfg(test)]
mod testes_palco_esku {
    use super::*;
    use CenaSkullGreymon::*;
    fn cena(c: CenaSkullGreymon, i: u8, q: f32, entrada: bool) -> PlanoCanion {
        palco_esku(
            c,
            i,
            42,
            (559., 216.),
            (502., 231.),
            q,
            entrada,
            !entrada,
            0.,
        )
    }
    #[test]
    fn skullgreymon_posicoes_e_clipes() {
        let lab = |q| cena(Laboratorio, 0, q, false);
        assert_eq!(lab(22.).pose(148, (683.683, 173.73)), Some((29, 0.)));
        assert_eq!(lab(92.).pose(148, (683.683, 173.73)), Some((29, 70.)));
        assert!(lab(92.).pose(0, (628.262, 198.144)).is_some());
        assert!(lab(92.).pose(42, (581.842, 210.843)).is_some());
        assert_eq!(
            cena(Laboratorio, 7, 30., false).atores[0].clipe,
            Some((28, 30.))
        );
        assert_eq!(cena(Laboratorio, 8, 0., false).atores.len(), 2);
        for q in [0., 19.99, 20., 34.99] {
            let p = cena(Resgate, 0, q, false);
            assert!(p.atores[..2]
                .iter()
                .all(|a| a.clipe.unwrap().0 == if q < 20. { 28 } else { 0 }));
        }
        assert_eq!(
            cena(Chave, 0, 18., false).pose(0, (559., 216.)),
            Some((12, 18.))
        );
        assert_eq!(
            cena(Cripta, 18, 20., false).atores[0].clipe,
            Some((30, 20.))
        );
        assert_eq!(cena(Queda, 2, 15., true).atores[1].clipe, Some((43, 15.)));
    }
    #[test]
    fn skullgreymon_efeitos_cruzados_sem_repeticao() {
        let ouvir = |c, i, e, id| {
            let mut v = vec![];
            let fim = periodo_esku(c, i, e);
            for a in 0..(fim * 3.) as u32 {
                ouvir_esku(c, i, e, id, a as f32 / 3., (a + 1) as f32 / 3., &mut |s| {
                    v.push(s)
                });
            }
            v
        };
        let v = ouvir(Laboratorio, 0, false, 42);
        assert_eq!(&v[v.len() - 3..], &[128, 16, 16]);
        assert_eq!(voz_esku(14), None);
        assert_eq!(ouvir(Cripta, 18, false, 42), [184, 184, 184]);
        assert_eq!(ouvir(Porta, 0, true, 42), [177, 177]);
        assert_eq!(ouvir(Queda, 5, false, 42), [179, 180]);
        assert_eq!(ouvir(Laboratorio, 7, false, 42), [182]);
    }
}
