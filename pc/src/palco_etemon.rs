// MAYO04A/51,81 e MAYO08A/8. Tempos em ciclos do roteiro, a 20 Hz.
// EETE entra no quadro só ao cair. O mesmo ATC vende a banana junto à ponte.
const ET_PONTE: Pe = (169.411, 123.947);
const ET_QUEDA: f32 = 12.;
const ET_PARTE: f32 = 80.;

fn projetar_etemon((x, z): Pe, y: f32) -> Pe {
    let (x, y, z) = (x - 96., y + 2930., z + 2378.);
    let d = 927. / (-0.02394851 * x + 0.73092855 * y + 0.68203367 * z);
    (
        384. + d * (0.99938409 * x + 0.03509176 * z),
        320. + d * (0.02564957 * x + 0.682454 * y - 0.73047837 * z),
    )
}
fn chao_etemon((x, y): Pe) -> Pe {
    let (u, v) = ((x - 384.) / 927., (y - 320.) / 927.);
    let k = 2930. / (0.73092855 + v * 0.682454);
    (
        96. + k * (-0.02394851 + u * 0.99938409 + v * 0.02564957),
        -2378. + k * (0.68203367 + u * 0.03509176 - v * 0.73047837),
    )
}
fn queda_etemon(q: f32) -> Pe {
    let z = crate::atores::raiz_etemon(162, q).1 * std::f32::consts::FRAC_1_SQRT_2;
    (296. + z, 1865. + z)
}

// FC51 FD01. Aproximar pela corrida até o último passo livre antes do
// contato entre os dois quadrados XZ. Usar as dimensões da edição USA.
fn juntar_etemon(id: u32, t: Pe, p: Pe) -> (Pe, f32) {
    let a = chao_etemon(p);
    let b = chao_etemon(t);
    let d = (a.0 - b.0).hypot(a.1 - b.1).max(1.);
    let r = (crate::portes::corpo_luta(0).0 + crate::portes::corpo_luta(id).0) as f32;
    let mut livre = a;
    for q in 1..=150 {
        let s = crate::atores::avanco_corrida(id, q as f32);
        let pos = interpolar_gc(a, b, s / d);
        if (pos.0 - b.0).abs().max((pos.1 - b.1).abs()) <= r {
            return (livre, (q - 1) as f32);
        }
        livre = pos;
    }
    (a, 0.)
}

fn duracao_etemon(j: &crate::jogo::Jogo, cena: CenaEtemon, i: u8, entrada: bool) -> f32 {
    use CenaEtemon::*;
    match (cena, i, entrada) {
        (Inscricao, 0, true) => 20.,
        (Arvore, 0, true) => {
            let corrida =
                j.pc.origem_etemon
                    .map_or(0., |(t, p)| juntar_etemon(j.f.amigo, t, p).1);
            corrida + 5.
        }
        (Arvore, 1, false) => ET_QUEDA + 30.,
        (Arvore, 2, false) => 15.,
        (Arvore, 5, false) => ET_PARTE,
        _ => 0.,
    }
}

fn marcas_etemon(
    id: u32,
    cena: CenaEtemon,
    i: u8,
    m: MovimentoEtemon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaEtemon::*;
    let fim = ate.min(m.fim);
    for q in (m.q as u32)..=fim as u32 {
        let marca = (q as f32).max(0.001);
        if !(m.q < marca && marca <= fim) {
            continue;
        }
        let clipe =
            |n, c, t, s: &mut dyn FnMut(u8)| crate::atores::sons_etemon(n, c, t).for_each(s);
        match (cena, i, m.entrada) {
            (Arvore, 0, true) if (q as f32) < m.fim - 5. => {
                if let Some(s) = crate::atores::som_leomon(id, 4, q) {
                    tocar(s);
                }
            }
            (Arvore, 1, false) => {
                if q == 0 {
                    tocar(148);
                } // 35330, 8/5
                if q < 12 {
                    clipe(162, 29, q, tocar);
                } else if q < 42 {
                    if q == 12 {
                        tocar(149);
                    } // 35350, 8/6 e dano no mesmo ciclo
                    if q < 39 {
                        clipe(0, 15, q - 12, tocar);
                    }
                    clipe(id, 40, q - 12, tocar);
                }
            }
            (Arvore, 2, false) if q == 0 => tocar(150), // 35494, 8/13
            (Arvore, 5, false) => {
                if q < 33 {
                    clipe(162, 4, q % 20, tocar);
                }
                if q == 80 {
                    tocar(12);
                } // 35932, 8/11
            }
            _ => {}
        }
    }
}
fn sons_etemon(
    j: &crate::jogo::Jogo,
    cena: CenaEtemon,
    i: u8,
    m: MovimentoEtemon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    marcas_etemon(j.f.amigo, cena, i, m, ate, tocar);
}
fn sons_fala_etemon(
    _j: &crate::jogo::Jogo,
    cena: CenaEtemon,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    match (cena, i) {
        (CenaEtemon::Inscricao, 0) => {
            // O treinador já leu durante 15 ciclos antes de a caixa abrir.
            for q in [32u32, 40] {
                let instante = (q - 15) as f32;
                if de < instante && instante <= ate {
                    crate::atores::sons_etemon(0, 16, q).for_each(&mut *tocar);
                }
            }
        }
        (CenaEtemon::Arvore, 4) if de < 0.001 && ate >= 0.001 => tocar(150), // 35642
        _ => {}
    }
}

fn plano_etemon(j: &crate::jogo::Jogo, cena: CenaEtemon, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    palco_etemon(
        j.f.amigo,
        cena,
        i,
        j.pc.origem_etemon.unwrap_or((t, p)),
        j.pc.cena_etemon,
        j.pc.tempo_fala * 20.,
    )
}
fn palco_etemon(
    id: u32,
    cena: CenaEtemon,
    i: u8,
    (t, p): (Pe, Pe),
    m: Option<MovimentoEtemon>,
    fala: f32,
) -> PlanoCanion {
    use std::f32::consts::PI;
    use CenaEtemon::*;
    let q = m.map_or(0., |m| m.q.clamp(0., m.fim));
    let saida = m.is_some_and(|m| !m.entrada);
    let entrada = m.is_some_and(|m| m.entrada);
    let tempo = fala + q;
    let largura = (crate::portes::raio(id) * 1.18 + 19.).clamp(38., 78.);
    let mut fd = AtorCanion::novo(0, t, PI).pose(0, tempo);
    let mut fc = AtorCanion::novo(id, p, PI).pose(0, tempo);
    if cena == Inscricao {
        if i == 0 && (!entrada || q >= 5.) {
            fd = fd.pose(16, if entrada { q - 5. } else { 15. + fala });
        }
        if (fc.pe.0 - t.0).abs() < largura && (fc.pe.1 - t.1).abs() < 65. {
            fc.pe.0 = t.0 + if p.0 < t.0 { -largura } else { largura };
        }
        fc.angulo = olhar_gc(fc.pe, t);
        return PlanoCanion {
            centro: (t.0, t.1),
            zoom: 3.1,
            atores: vec![fd, fc],
        };
    }
    if cena == Vendedor {
        // O registro de MAYO08A é estacionário. Abrir espaço para a
        // conversa do lado pelo qual o treinador chegou à ponte.
        let lado = if t.0 < ET_PONTE.0 { -1. } else { 1. };
        fd.pe.0 = ET_PONTE.0 + lado * (t.0 - ET_PONTE.0).abs().max(34.);
        fd.angulo = olhar_gc(fd.pe, ET_PONTE);
        fc.pe.0 = ET_PONTE.0 + lado * (largura + (fd.pe.0 - ET_PONTE.0).abs());
        fc.pe.1 = p.1.clamp(t.1 - 15., t.1 + 8.);
        fc.angulo = olhar_gc(fc.pe, ET_PONTE);
        let vendedor = AtorCanion::novo(162, ET_PONTE, olhar_gc(ET_PONTE, fd.pe)).pose(0, tempo);
        return PlanoCanion {
            centro: ((t.0 + ET_PONTE.0) * 0.5, fc.pe.1.max(t.1) - 12.),
            zoom: 3.25,
            atores: vec![fd, fc, vendedor],
        };
    }
    let inicio = queda_etemon(ET_QUEDA);
    let alvo = projetar_etemon(inicio, 0.);
    let (junto, ciclos) = juntar_etemon(id, t, p);
    let animar = i == 0 && entrada;
    let ataque = i == 1 && saida;
    let fuga = i == 5 && saida;
    let mut atores = Vec::with_capacity(3);
    let mut centro = ((t.0 + alvo.0) * 0.5, t.1.max(146.));
    // A linha de ação de EETE cruza o parceiro. Deixar livre a frente
    // do treinador com uma compensação lateral somente na apresentação.
    let ponto = projetar_etemon(junto, 0.);
    let abertura = (alvo.0 - largura * 0.7 - ponto.0).min(0.);
    if animar && q < ciclos {
        let a = chao_etemon(p);
        let d = (junto.0 - a.0).hypot(junto.1 - a.1).max(1.);
        let fim = ponto;
        let u = (crate::atores::avanco_corrida(id, q) / d).clamp(0., 1.);
        let mut pe = projetar_etemon(interpolar_gc(a, junto, u), 0.);
        pe.0 += abertura * u;
        fc = AtorCanion::novo(id, pe, olhar_gc(p, (fim.0 + abertura, fim.1))).pose(4, q);
    } else {
        let reacao = if ataque {
            (q - ET_QUEDA).max(0.)
        } else if i >= 2 {
            30.
        } else {
            0.
        };
        let (x, z) = crate::atores::raiz_etemon(id, reacao);
        fc.pe = projetar_etemon((junto.0 - x, junto.1 - z), 0.);
        fc.pe.0 += abertura
            * if animar && ciclos == 0. {
                (q / 5.).min(1.)
            } else {
                1.
            };
        if ataque && q >= ET_QUEDA {
            fc = fc.pose(40, reacao);
            fd = fd.pose(15, reacao.min(26.));
        }
    }
    if ataque {
        let v = q.min(ET_QUEDA);
        let xz = queda_etemon(v);
        let solo = projetar_etemon(xz, 0.);
        let no_ar = projetar_etemon(xz, -1000. * (1. - v / ET_QUEDA));
        // A sombra está no chão, só o corpo acompanha a translação 0572.
        let mut e = AtorCanion::novo(162, (no_ar.0, solo.1), -0.8128).altura(solo.1 - no_ar.1);
        e = if q < ET_QUEDA {
            e.pose(29, v)
        } else {
            e.pose(0, q - ET_QUEDA)
        };
        atores.push(e);
    } else if i >= 2 {
        if i == 2 && saida {
            fd = fd.pose(20, q);
        }
        if i == 3 {
            fd = fd.pose(20, 15. + fala);
        }
        let mut e = AtorCanion::novo(162, alvo, olhar_gc(alvo, t)).pose(0, tempo);
        if (4..=5).contains(&i) {
            e = e.pose(7, tempo);
        }
        if fuga {
            let fim = (0., 0.);
            let d = inicio.0.hypot(inicio.1);
            let v = q % 20.;
            let s = (q / 20.).floor() * crate::atores::avanco_corrida(162, 20.)
                + crate::atores::avanco_corrida(162, v);
            e.pe = projetar_etemon(interpolar_gc(inicio, fim, s / d), 0.);
            e.angulo = olhar_gc(alvo, projetar_etemon(fim, 0.));
            e = if s < d {
                e.pose(4, v)
            } else {
                e.pose(0, (q - 33.).max(0.))
            };
        }
        fd.angulo = olhar_gc(t, e.pe);
        fc.angulo = olhar_gc(fc.pe, e.pe);
        centro.1 = centro.1.max(fc.pe.1 - 9.);
        if i == 6 {
            fd.angulo = olhar_gc(t, projetar_etemon((0., 0.), 0.));
            fc.angulo = olhar_gc(fc.pe, projetar_etemon((0., 0.), 0.));
            centro = interpolar_gc(centro, t, fala / 10.);
            fc.pe = interpolar_gc(fc.pe, p, fala / 10.);
        } else if !fuga || q < ET_PARTE {
            atores.push(e);
        }
    }
    atores.extend([fd, fc]);
    PlanoCanion {
        centro,
        zoom: 3.12,
        atores,
    }
}

#[cfg(test)]
mod teste_palco_etemon {
    use super::*;
    use CenaEtemon::*;
    const T: Pe = (442.51, 133.81);
    const P: Pe = (421., 107.);
    fn m(q: f32, fim: f32) -> MovimentoEtemon {
        MovimentoEtemon {
            q,
            fim,
            entrada: false,
        }
    }
    fn ver(i: u8, q: f32) -> PlanoCanion {
        palco_etemon(
            3,
            Arvore,
            i,
            (T, P),
            Some(m(q, if i == 1 { 42. } else { 80. })),
            0.,
        )
    }
    fn ator(c: &PlanoCanion, n: u32) -> &AtorCanion {
        c.atores.iter().find(|a| a.id == n).unwrap()
    }
    fn igual(a: Pe, b: Pe) {
        assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.01, "{a:?} != {b:?}");
    }
    #[test]
    fn etemon_joelhada_e_reacao_de_mayo04a() {
        igual(projetar_etemon(chao_etemon(T), 0.), T);
        igual(
            projetar_etemon(queda_etemon(0.), -1000.),
            (459.193, -63.142),
        );
        let ar = ver(1, 11.);
        assert_eq!(ator(&ar, 162).clipe, Some((29, 11.)));
        assert!(ator(&ar, 162).elevacao > 0.);
        let contato = ver(1, 12.);
        igual(ator(&contato, 162).pe, (398.767, 146.395));
        assert_eq!(ator(&contato, 162).elevacao, 0.);
        assert_eq!(ator(&contato, 162).clipe, Some((0, 0.)));
        assert_eq!(ator(&contato, 3).clipe, Some((40, 0.)));
        assert_eq!(ator(&contato, 0).clipe, Some((15, 0.)));
        assert_eq!(ator(&ver(1, 41.), 3).clipe, Some((40, 29.)));
        let fim = ver(1, 42.);
        assert!(ator(&fim, 3).pe.1 > ator(&contato, 3).pe.1);
        igual(ator(&fim, 3).pe, ator(&ver(2, 0.), 3).pe);
    }
    #[test]
    fn etemon_fuga_anuncio_e_ponte() {
        assert_eq!(ator(&ver(5, 20.), 162).clipe, Some((4, 0.)));
        igual(ator(&ver(5, 33.), 162).pe, (380.925, 384.015));
        assert!(ver(5, 80.).atores.iter().all(|a| a.id != 162));
        let placa = palco_etemon(5, Inscricao, 0, (T, P), None, 3.);
        assert_eq!(ator(&placa, 0).clipe, Some((16, 18.)));
        let venda = palco_etemon(5, Vendedor, 7, ((145.8, 149.95), (100., 166.)), None, 3.);
        igual(ator(&venda, 162).pe, ET_PONTE);
        assert!(ator(&venda, 5).pe.0 < ator(&venda, 0).pe.0);
    }
    #[test]
    fn etemon_som_uma_vez_por_marca() {
        let ouvir = |i, fim: f32, passo: f32| {
            let mut v = Vec::new();
            let mut a = m(0., fim);
            while a.q < fim {
                let b = (a.q + passo).min(fim);
                marcas_etemon(3, Arvore, i, a, b, &mut |s| v.push(s));
                a.q = b;
            }
            v
        };
        assert_eq!(ouvir(1, 42., 0.31), [148, 152, 149, 18, 7, 18, 18]);
        assert_eq!(ouvir(1, 42., 90.), ouvir(1, 42., 0.31));
        assert_eq!(ouvir(5, 80., 0.31), [26, 26, 26, 26, 26, 26, 12]);
        assert_eq!(ouvir(2, 15., 1.), [150]);
    }
}
