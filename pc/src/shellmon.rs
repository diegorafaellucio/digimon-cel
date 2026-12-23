fn palco_cabine(area: usize, m: Option<MovimentoCanion>, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    use AcaoCanion::*;
    let mut fd = t;
    let mut fc = p;
    let mut gesto = None;
    let mut anda = false;
    let ang = if area == 48 { 3.01 } else { 2.83 };
    if let Some(m) = m {
        match m.acao {
            RecuarCabine => {
                let alvo = (408.128, 95.905);
                fd = interpolar_gc(t, alvo, m.q / 12.);
                gesto = Some((m.q, olhar_gc(t, alvo)));
            }
            Cabine(37, 3) => {
                let alvo = (406.656, 58.365);
                fd = interpolar_gc(t, alvo, m.q / 10.);
                fc = interpolar_gc(p, (408.213, 73.991), m.q / 10.);
                gesto = Some((m.q, olhar_gc(t, alvo)));
                anda = true;
            }
            _ => {}
        }
    }
    let mut rapaz = AtorCanion::novo(0, fd, ang);
    let mut amigo = AtorCanion::novo(id, fc, olhar_gc(fc, fd));
    if let Some((q, a)) = gesto {
        rapaz.angulo = a;
        rapaz = rapaz.pose(2, q);
    }
    if anda {
        amigo = amigo.andando();
    }
    PlanoCanion {
        centro: fd,
        zoom: 2.48,
        atores: vec![rapaz, amigo],
    }
}
fn palco_guarda(
    i: u8,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: Pe,
    _p: Pe,
    id: u32,
) -> PlanoCanion {
    use AcaoCanion::*;
    let (acao, q) = m.map_or((None, tempo), |m| (Some(m.acao), m.q));
    let entrou = i == 3;
    let destino = if entrou {
        (360.691, 328.596)
    } else {
        (361.365, 329.891)
    };
    let posto = (365.765, 354.117);
    let curva = (354.270, 339.773);
    let alvo = (365.883, 361.037);
    let espera = (379.200, 388.675);
    let recuo = (357.824, 345.405);
    let mut guarda = posto;
    let base = (408., 390.);
    let lado = (408. + crate::colisao::distancia_parceiro(id).max(44.), 396.);
    let (mut fd, mut fc) = (base, lado);
    let mut gesto = None;
    let mut corrida = None;
    let mut patrulha = None;
    let mut presente = i < 12;
    if matches!(acao, Some(Portao(_))) {
        presente = q < 61.;
        guarda = if q < 57. {
            interpolar_gc(posto, curva, q / 5.)
        } else {
            interpolar_gc(curva, destino, (q - 57.) / 4.)
        };
        if q < 5. {
            patrulha = Some((q, olhar_gc(posto, curva)));
        }
        if (57. ..61.).contains(&q) {
            patrulha = Some((q - 57., olhar_gc(curva, destino)));
        }
        fd = interpolar_gc(base, alvo, (q - 40.) / 17.);
        fc = interpolar_gc(lado, espera, (q - 40.) / 17.);
        if (40. ..57.).contains(&q) {
            gesto = Some((3, q - 40., olhar_gc(base, alvo)));
            corrida = Some((q - 40., olhar_gc(lado, espera)));
        }
        if entrou {
            if q >= 61. {
                fd = interpolar_gc(alvo, destino, (q - 61.) / 10.);
                gesto = Some((3, q - 61., olhar_gc(alvo, destino)));
            }
            if q >= 71. {
                fc = interpolar_gc(espera, destino, (q - 71.) / 17.);
                corrida = Some((q - 71., olhar_gc(espera, destino)));
            }
        } else if q >= 111. {
            fd = interpolar_gc(alvo, recuo, (q - 111.) / 8.);
            fc = interpolar_gc(espera, (recuo.0 + 56., 365.), (q - 111.) / 8.);
            gesto = Some((3, q - 111., olhar_gc(alvo, recuo)));
            corrida = Some((q - 111., olhar_gc(espera, fc)));
        }
    } else if !presente {
        fd = recuo;
        fc = (recuo.0 + 56., 365.);
        guarda = destino;
    }
    let mut rapaz = AtorCanion::novo(0, fd, olhar_gc(fd, guarda));
    let mut amigo = AtorCanion::novo(id, fc, olhar_gc(fc, guarda));
    if let Some((a, q, ang)) = gesto {
        rapaz.angulo = ang;
        rapaz = rapaz.pose(a, q);
    } else if acao == Some(Intimar) || i == 2 {
        rapaz = rapaz.pose(7, if i == 2 { 15. + tempo } else { q });
    } else if acao == Some(Espiar) || i == 5 {
        rapaz = rapaz.pose(24, if i == 5 { 15. + tempo } else { q });
    }
    if let Some((q, ang)) = corrida {
        amigo.angulo = ang;
        amigo = amigo.pose(4, q);
    }
    let mut atores = vec![rapaz, amigo];
    if entrou && q >= 71. && acao == Some(Portao(true)) {
        atores.remove(0);
    }
    if presente {
        let agumon = if let Some((q, ang)) = patrulha {
            AtorCanion::novo(3, guarda, ang).pose(4, q)
        } else {
            AtorCanion::novo(3, guarda, olhar_gc(guarda, fd))
        };
        atores.push(agumon);
    }
    let centro = if acao == Some(Restaurar) {
        interpolar_gc((398., 393.), t, q / 10.)
    } else {
        (398., 393.)
    };
    PlanoCanion {
        centro,
        zoom: 2.6,
        atores,
    }
}

fn tempos_formacao(evento: u8, fuga: bool) -> [u8; 3] {
    match (evento, fuga) {
        (5, false) => [0, 14, 31],
        (6, false) => [23, 0, 28],
        (_, false) => [25, 25, 0],
        (5, true) => [82, 60, 47],
        (6, true) => [60, 74, 53],
        (_, true) => [60, 65, 77],
    }
}

fn palco_formacao(evento: u8, m: Option<MovimentoCanion>, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    let inicial = [(368.091, 157.368), (388.728, 177.416), (427.751, 181.015)];
    let grupo = formacao_ogro(evento);
    let foco = grupo[usize::from(evento - 5)].p;
    let mut atores = vec![
        AtorCanion::novo(0, t, olhar_gc(t, foco)),
        AtorCanion::novo(id, p, olhar_gc(p, foco)),
    ];
    let fuga = matches!(
        m,
        Some(MovimentoCanion {
            acao: AcaoCanion::Dispersar(_),
            ..
        })
    );
    let tempos = tempos_formacao(evento, fuga);
    let q = (m.map_or(0., |m| m.q) - if fuga { 1. } else { 0. }).max(0.);
    let fim = f32::from(*tempos.iter().max().unwrap());
    let centro = if fuga {
        interpolar_gc(foco, t, (q - fim) / 10.)
    } else {
        interpolar_gc(t, foco, 0.4)
    };
    for k in 0..3 {
        let (a, b) = if fuga {
            (grupo[k].p, (-99.409, 391.488))
        } else {
            (inicial[k], grupo[k].p)
        };
        let n = f32::from(tempos[k]);
        if fuga && q >= fim {
            break;
        }
        let pe = if n > 0. {
            interpolar_gc(a, b, q / n)
        } else {
            a
        };
        let ator = if q < n && m.is_some() {
            AtorCanion::novo(3, pe, olhar_gc(a, b)).pose(4, q)
        } else {
            AtorCanion::novo(3, pe, olhar_gc(pe, t))
        };
        atores.push(ator);
    }
    PlanoCanion {
        centro,
        zoom: if fuga { 2.05 } else { 2.36 },
        atores,
    }
}
fn palco_fortaleza(
    i: u8,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    use AcaoCanion::*;
    let (acao, q) = m.map_or((None, tempo), |m| (Some(m.acao), m.q));
    let centro = (307.337, 92.605);
    let lider = (311.226, 130.400);
    let cabine = (406.758, 66.685);
    let inicio = (276., 195.);
    let parceiro = (
        inicio.0 - crate::colisao::distancia_parceiro(id).max(84.),
        196.,
    );
    let alvo = (420.293, 118.659);
    let apoio = (
        420.293 - crate::colisao::distancia_parceiro(id).max(44.27),
        118.981,
    );
    let r = if acao == Some(Perseguir) {
        (q / 33.).min(1.)
    } else if i >= 11 {
        1.
    } else {
        0.
    };
    let entrada = if acao == Some(Sala) {
        (q / 30.).min(1.)
    } else {
        1.
    };
    let fd = interpolar_gc(interpolar_gc(t, inicio, entrada), alvo, r);
    let fc = interpolar_gc(interpolar_gc(p, parceiro, entrada), apoio, r);
    let foco = if i >= 9 || acao == Some(Revelar) {
        cabine
    } else {
        lider
    };
    let mut treinador = AtorCanion::novo(0, fd, olhar_gc(fd, foco));
    let mut amigo = AtorCanion::novo(id, fc, olhar_gc(fc, foco));
    match acao {
        Some(Sala) if q >= 30. => treinador = treinador.pose(7, q - 30.),
        Some(Responder) => treinador = treinador.pose(20, q),
        Some(Fumaca) if q >= 110. => treinador = treinador.pose(24, q - 110.),
        Some(Perseguir) => {
            treinador.angulo = olhar_gc(inicio, alvo);
            amigo.angulo = olhar_gc(parceiro, apoio);
            treinador = treinador.pose(3, q);
            amigo = amigo.pose(4, q);
        }
        None if i == 0 => treinador = treinador.pose(7, 15. + tempo),
        None if i == 3 => treinador = treinador.pose(20, 15. + tempo),
        _ if i == 11 => {
            treinador.angulo = -2.995;
            amigo.angulo = 2.665;
        }
        _ => {}
    }
    let mut atores = vec![treinador, amigo];
    if i < 8 && !(acao == Some(Fumaca) && q >= 110.) {
        let mut ogro = AtorCanion::novo(154, lider, olhar_gc(lider, fd));
        if acao == Some(Fumaca) {
            ogro = ogro.pose(46, q.min(40.));
        }
        atores.push(ogro);
    } else if acao == Some(Revelar) || i == 9 {
        let mut ogro = AtorCanion::novo(154, cabine, 0.);
        if acao == Some(Escapar) {
            ogro = ogro.altura(q * 5.);
        }
        atores.push(ogro);
    }
    if i <= 6 {
        for (a, b, fim) in [
            ((371., 139.), (316.853, 299.672), 78.),
            // No plano de fala, à frente da mesa e sem cobrir o parceiro.
            ((245., 139.), (301.792, 299.506), 59.),
        ] {
            let agumon = if acao == Some(FugirSala) {
                let pos = interpolar_gc(a, b, q / fim);
                if q < fim {
                    AtorCanion::novo(3, pos, olhar_gc(a, b)).pose(4, q)
                } else {
                    AtorCanion::novo(3, b, olhar_gc(a, b))
                }
            } else {
                let alvo = if a.0 < lider.0 { lider } else { fd };
                AtorCanion::novo(3, a, olhar_gc(a, alvo))
            };
            atores.push(agumon);
        }
    }
    let centro = match acao {
        Some(Sala) => interpolar_gc(t, centro, entrada),
        Some(Restaurar) => interpolar_gc(centro, fd, q / 10.),
        _ => centro,
    };
    let zoom = if acao == Some(FugirSala) { 2.1 } else { 2.33 };
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}
// 150312..150590. A fumaça fica no salão, a transição branca só
// cobre o mundo. O painel de fala é desenhado depois, inclusive na página 8.
pub fn cortina_ogro(
    j: &crate::jogo::Jogo,
    cam: &crate::paisagem::Camera,
    t: &mut crate::tela::Tela,
) {
    use crate::tela::{lerp, H, W};
    use AcaoCanion::*;
    if j.modo != crate::jogo::Modo::Conversa {
        return;
    }
    let Some((CenaCanion::Fortaleza, i)) = j.f.campanha.fala_canion() else {
        return;
    };
    let branco = match j.pc.cena_canion {
        Some(MovimentoCanion {
            acao: Fumaca, q, ..
        }) if q >= 30. => {
            let idade = q - 30.;
            if idade < 80. {
                let (cx, cy) = cam.tela((311.226, 113.4));
                // Vinte e seis objetos no disco. Dois anéis de fumaça com
                // volumes maiores no centro, subindo a velocidades distintas.
                for k in 0..26 {
                    let a = k as f32 * 2.399963;
                    let dist = if k < 10 { 0.48 } else { 1. };
                    let u = ((idade - k as f32 * 0.26) / 36.).clamp(0., 1.);
                    if u <= 0. {
                        continue;
                    }
                    let raio = (11. + (k * 11 % 13) as f32) * cam.zoom * (0.37 + u);
                    let dx = cx + cam.zoom * a.cos() * dist * (4. + u * 62.);
                    let dy = cy
                        + cam.zoom
                            * (a.sin() * dist * (3. + u * 38.)
                                - u * (12. + (k * 5 % 23) as f32)
                                - idade * 0.32);
                    let alpha = (u * 5.).min(1.) * 0.89;
                    let cor = if k % 3 == 0 { 0xe7d7be } else { 0xf0dfcf };
                    let inv = 1. / raio;
                    for y in ((dy - raio).max(0.) as usize)..((dy + raio).min(H as f32) as usize) {
                        let v = (y as f32 - dy) * inv;
                        for x in
                            ((dx - raio).max(0.) as usize)..((dx + raio).min(W as f32) as usize)
                        {
                            let h = (x as f32 - dx) * inv;
                            let r2 = h * h + v * v;
                            if r2 >= 1. {
                                continue;
                            }
                            let tom = if v + h * 0.25 > 0.4 {
                                0xbeada9
                            } else if v + h * 0.25 < -0.52 {
                                0xfff9e9
                            } else {
                                cor
                            };
                            let px = &mut t.px[y * W + x];
                            *px = lerp(*px, tom, (alpha * 256. * ((1. - r2) * 5.).min(1.)) as u32);
                        }
                    }
                }
            }
            (idade - 40.) / 40.
        }
        Some(MovimentoCanion {
            acao: Revelar, q, ..
        }) => 1. - (q - 10.) / 40.,
        _ if i == 8 => 1.,
        _ => return,
    };
    if branco > 0. {
        t.dim(0xffffff, (256. * branco.min(1.)) as u32);
    }
}
// Resgate no platô. Em GCAN04 a câmera precisa incluir a borda esquerda.
// A queda do elevador muda o mapa, sem mover o controlador do jogador.
fn distancia_shellmon(q: f32) -> f32 {
    let q = q.clamp(0., 80.);
    let bloco = (q / 20.).floor().min(3.);
    bloco * 725. + crate::atores::avanco_corrida(155, q - bloco * 20.)
}
fn trajeto_shellmon(q: f32) -> (Pe, Pe) {
    const ORIGEM: Pe = (353.131, 80.761);
    const CURVA: Pe = (371.699, 149.026);
    const SAIDA: Pe = (446.661, 285.122);
    // Na reta até a saída o corpo atravessaria a borda elevada da ponte.
    // O desvio mantém o caminho em piso livre e conserva o mesmo destino.
    let d = distancia_shellmon(q);
    if d < 1048.12 {
        (interpolar_gc(ORIGEM, CURVA, d / 1048.12), CURVA)
    } else {
        (interpolar_gc(CURVA, SAIDA, (d - 1048.12) / 1830.83), SAIDA)
    }
}

fn palco_shellmon(
    cena: CenaCanion,
    i: u8,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: Pe,
    id: u32,
) -> PlanoCanion {
    use AcaoCanion::*;
    let (acao, q) = m.map_or((None, tempo), |m| (Some(m.acao), m.q));
    if cena == CenaCanion::Voz {
        let ator = (92.796, 203.801);
        // A ponte segue na diagonal. A dupla ocupa tábuas diferentes
        // enquanto olha para o lago, sem jogar o parceiro contra a parede.
        let lado = (376., 185.);
        let mut fd = AtorCanion::novo(0, t, -0.70);
        fd = match acao {
            Some(Escuta(1)) if q >= 10. => fd.pose(23, q - 10.),
            Some(Escuta(7)) if q >= 10. => fd.pose(16, q - 10.),
            _ if i == 1 => fd.pose(23, 15. + tempo),
            _ if i == 7 => fd.pose(16, 15. + tempo),
            _ => fd,
        };
        return PlanoCanion {
            centro: (228., 148.),
            zoom: 2.,
            atores: vec![
                fd,
                AtorCanion::novo(id, lado, -0.70),
                AtorCanion::novo(155, ator, olhar_gc(ator, t)),
            ],
        };
    }
    let corrida = acao == Some(PartidaShellmon);
    let instante = if corrida {
        q
    } else if i == 11 {
        80.
    } else {
        0.
    };
    let (ator, destino) = trajeto_shellmon(instante);
    let guia = (298., 120.);
    let apoio = (
        guia.0 - crate::colisao::distancia_parceiro(id).max(46.),
        119.,
    );
    let mut fd = AtorCanion::novo(0, guia, olhar_gc(guia, ator));
    let fc = AtorCanion::novo(id, apoio, olhar_gc(apoio, ator));
    fd = match acao {
        Some(Perguntar) => fd.pose(19, q),
        Some(Agradecer) => fd.pose(16, q),
        _ if i == 3 => fd.pose(19, 15. + tempo),
        _ if i == 9 => fd.pose(16, 15. + tempo),
        _ => fd,
    };
    let mut atores = vec![fd, fc];
    if i < 11 {
        let shell = if corrida {
            AtorCanion::novo(155, ator, olhar_gc(ator, destino)).pose(4, q % 20.)
        } else {
            AtorCanion::novo(155, ator, -0.969)
        };
        atores.push(shell);
    }
    let foco = if corrida {
        interpolar_gc((320., 145.), ator, (q / 80.) * 0.65)
    } else {
        (320., 145.)
    };
    PlanoCanion {
        centro: foco,
        zoom: if corrida { 2.16 } else { 2.55 },
        atores,
    }
}

#[cfg(test)]
mod testes_resgate {
    use super::*;
    #[test]
    fn shellmon_companheiro_na_ponte_e_guardas_separados_no_salao() {
        let cena = palco_shellmon(CenaCanion::Voz, 0, None, 0., (344., 138.), 5);
        let pe = cena.atores[1].pe;
        // Faixa central da ponte em GCAN, deixando espaço para as patas.
        let centro = 320. + (pe.1 - 120.) * 0.69;
        assert!((pe.0 - centro).abs() < 19. && (170. ..=209.).contains(&pe.1));
        for i in 0..=6 {
            let sala = palco_fortaleza(i, None, 0., (0., 0.), (0., 0.), 5);
            let guardas = sala.atores.iter().filter(|a| a.id == 3);
            let esq = guardas
                .clone()
                .min_by(|a, b| a.pe.0.total_cmp(&b.pe.0))
                .unwrap();
            let dir = guardas.max_by(|a, b| a.pe.0.total_cmp(&b.pe.0)).unwrap();
            let chefe = sala.atores.iter().find(|a| a.id == 154).unwrap();
            let parceiro = sala.atores.iter().find(|a| a.id == 5).unwrap();
            assert!(esq.pe.0 - parceiro.pe.0 >= 50. && parceiro.pe.1 - esq.pe.1 >= 50.);
            assert!(chefe.pe.0 - esq.pe.0 >= 50. && dir.pe.0 - chefe.pe.0 >= 50.);
            assert!(dir.pe.1 > 120. && esq.pe.1 > 120.);
        }
    }
    #[test]
    fn shellmon_marcha_pelos_quatro_trechos_antes_do_anuncio() {
        for i in 0..4 {
            let q = 20. * i as f32;
            assert!((distancia_shellmon(q) - 725. * i as f32).abs() < 0.5);
        }
        for i in 0..320 {
            let q = i as f32 * 0.25;
            assert!(distancia_shellmon(q + 0.25) >= distancia_shellmon(q) - 0.001);
        }
        let fim = trajeto_shellmon(80.).0;
        assert!((fim.0 - 446.661).abs() < 0.01 && (fim.1 - 285.122).abs() < 0.01);
        let cena = |i| palco_shellmon(CenaCanion::Shellmon, i, None, 0., (298., 120.), 5);
        assert_eq!(cena(10).atores.len(), 3);
        assert_eq!(cena(11).atores.len(), 2);
    }
}
