// GIAS09, DG.SCN 217180 (primeiro convite) e 218824 (reencontro).
// A câmera e os pés do jogo estão em pixels, mas os passos de ELEO e a
// colisão de 0553 FD01 são calculados em XZ antes da perspectiva.
const CONVITE_78_LEAO: Pe = (-50., 3103.);
const CONVITE_78_SAIDA: Pe = (-374., -1119.);
const CONVITE_78_VISTA: Pe = (-285., 3964.);
const CONVITE_78_FRENTE: Pe = (0.3045026, 0.9525115);

fn projetar_convite((x, z): Pe) -> Pe {
    let (fy, fz) = CONVITE_78_FRENTE;
    let dz = z + 8934.;
    let k = 1813. / (fy * 2670. + fz * dz);
    (384. + x * k, 320. + (fz * 2670. - fy * dz) * k)
}

fn piso_convite((x, y): Pe) -> Pe {
    let (fy, fz) = CONVITE_78_FRENTE;
    let v = (y - 320.) / 1813.;
    let k = 2670. / (fy + v * fz);
    ((x - 384.) / 1813. * k, (fz - v * fy) * k - 8934.)
}

fn origem_convite(j: &crate::jogo::Jogo) -> Pe {
    // Antes da primeira captura do passeio só há espera de câmera ou gesto.
    // Se não houve desenho intermediário, usar a referência da mesma entrada.
    j.pc.origem_leomon
        .map(|(t, _)| t)
        .unwrap_or(if j.pc.leomon_reencontro {
            (337.453, 166.209)
        } else {
            (302.453, 179.209)
        })
}

// O destino da aproximação é o treinador. O primeiro passo que tocaria
// a caixa de raio 100 + 160 aciona a barreira e é desfeito pelo motor.
fn aproximar_convite(t: Pe) -> (Pe, u32) {
    let a = CONVITE_78_LEAO;
    let b = piso_convite(t);
    let d = (a.0 - b.0).hypot(a.1 - b.1).max(0.001);
    let mut anterior = a;
    for q in 0..=256 {
        let u = crate::atores::avanco_corrida(166, q as f32) / d;
        let p = interpolar_gc(a, b, u);
        if (p.0 - b.0).abs().max((p.1 - b.1).abs()) <= 260. {
            return (anterior, q);
        }
        anterior = p;
    }
    (a, 0)
}

// 218704..218744. São quatro comandos 054E, espaçados de vinte ciclos.
// O último continua até a conclusão. A animação, a raiz e o som reiniciam
// juntos em cada comando, inclusive quando a saída leva mais de 80 ciclos.
fn corrida_convite(q: f32) -> (f32, f32) {
    let n = (q / 20.).floor().clamp(0., 3.);
    let r = q - 20. * n;
    (
        n * crate::atores::avanco_corrida(166, 20.) + crate::atores::avanco_corrida(166, r),
        r,
    )
}

fn partida_convite(origem: Pe) -> (f32, u32) {
    let b = CONVITE_78_SAIDA;
    let d = (origem.0 - b.0).hypot(origem.1 - b.1);
    let fim = (60..=256)
        .find(|&q| corrida_convite(q as f32).0 >= d)
        .unwrap_or(256);
    (d.max(0.001), fim)
}

fn duracao_convite(j: &crate::jogo::Jogo, i: u8, entrada: bool) -> f32 {
    match (i, entrada) {
        (0, true) => 30.,
        (1 | 8, true) => 15.,
        (10, true) => 20. + aproximar_convite(origem_convite(j)).1 as f32 + 30.,
        (14, false) => partida_convite(aproximar_convite(origem_convite(j)).0).1 as f32,
        (7 | 15, false) => 10.,
        _ => 0.,
    }
}

fn sons_convite(
    _j: &crate::jogo::Jogo,
    i: u8,
    m: MovimentoLeomon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    // A ação 10 inclui a câmera e trinta ciclos de #25 sem passos.
    let (inicio, fim) = match (i, m.entrada) {
        (10, true) => (20., m.fim - 30.),
        (14, false) => (0., m.fim),
        _ => return,
    };
    let ate = ate.min(m.fim);
    if ate <= m.q {
        return;
    }
    for q in (m.q.floor() as u32 + 1)..=ate.min(fim).floor() as u32 {
        if (q as f32) < inicio {
            continue;
        }
        let local = if i == 14 {
            corrida_convite(q as f32).1
        } else {
            q as f32 - inicio
        };
        if let Some(slot) = crate::atores::som_leomon(166, 4, local as u32) {
            tocar(slot);
        }
    }
    // 0548 remove o ator antes de 005A 1108. Não repetir ao exibir a fala 15.
    if i == 14 && m.q < m.fim && ate >= m.fim {
        tocar(19);
    }
}

// Na câmera rasa do mirante, o acompanhante que vem do sul pode tapar o
// rosto do treinador. Abrir espaço só no enquadramento, sem alterar a trilha
// ou o ponto de retomada da partida.
fn apoio_convite(t: Pe, p: Pe, id: u32) -> Pe {
    let folga = crate::colisao::separacao(0, id) + 15.;
    let x = if t.0 <= projetar_convite(CONVITE_78_LEAO).0 {
        p.0.min(t.0 - folga)
    } else {
        p.0.max(t.0 + folga)
    };
    (x, p.1.min(t.1 + 12.).min(188.))
}

fn plano_convite(j: &crate::jogo::Jogo, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    let (t, p) = j.pc.origem_leomon.unwrap_or((t, p));
    let id = j.f.amigo;
    let m = j.pc.cena_leomon;
    let q = m.map_or(j.pc.tempo_fala * 20., |a| a.q);
    let entrada = m.is_some_and(|a| a.entrada);
    let saida = m.is_some_and(|a| !a.entrada);
    let origem = CONVITE_78_LEAO;
    let base = projetar_convite(origem);
    let vista = if j.pc.leomon_reencontro || i == 16 {
        t
    } else {
        projetar_convite(CONVITE_78_VISTA)
    };
    let mut centro = vista;
    let mut pos = base;
    let mut alvo = base;
    let mut gesto = None;
    let mut angulo = olhar_gc(base, t);
    if i == 0 && entrada {
        centro = interpolar_gc(t, vista, q / 30.);
    }
    if i == 0 || ((3..=8).contains(&i) && !j.pc.leomon_reencontro) {
        angulo = 1.9173; // GIAS09 0xA00, também em 217610.
    }
    if (3..=8).contains(&i) && !j.pc.leomon_reencontro {
        gesto = Some((24, if i == 3 { q } else { 8. }));
    }
    if (10..=15).contains(&i) {
        let (entrega, toque) = aproximar_convite(t);
        centro = base;
        pos = projetar_convite(entrega);
        angulo = olhar_gc(pos, t);
        match i {
            10 if entrada => {
                centro = interpolar_gc(vista, base, q / 20.);
                let passo = q - 20.;
                if passo < 0. {
                    pos = base;
                } else if passo < toque as f32 {
                    let d = (entrega.0 - origem.0).hypot(entrega.1 - origem.1);
                    let u = crate::atores::avanco_corrida(166, passo) / d.max(0.001);
                    pos = projetar_convite(interpolar_gc(origem, entrega, u));
                    gesto = Some((4, passo));
                } else {
                    gesto = Some((25, passo - toque as f32));
                }
            }
            10 | 11 => gesto = Some((25, 8.)),
            12 => gesto = Some((24, q)),
            13 => gesto = Some((24, 8.)),
            14 if !saida => gesto = Some((22, q)),
            14 | 15 => {
                let (d, fim) = partida_convite(entrega);
                let tempo = if i == 15 { fim as f32 } else { q };
                let (andou, local) = corrida_convite(tempo);
                pos = projetar_convite(interpolar_gc(entrega, CONVITE_78_SAIDA, andou / d));
                angulo = olhar_gc(
                    projetar_convite(entrega),
                    projetar_convite(CONVITE_78_SAIDA),
                );
                gesto = Some((4, local));
                // 004C é reemitido ao fim de cada uma das três esperas.
                let ultimo = (tempo / 20.).floor().min(3.) * 20.;
                alvo = projetar_convite(interpolar_gc(
                    entrega,
                    CONVITE_78_SAIDA,
                    corrida_convite(ultimo).0 / d,
                ));
            }
            _ => {}
        }
        if i < 14 || (i == 14 && !saida) {
            alvo = pos;
        }
    }
    if saida && matches!(i, 7 | 15) {
        centro = interpolar_gc(centro, t, q / 10.);
    }
    let parceiro = apoio_convite(t, p, id);
    let mut treinador = AtorCanion::novo(0, t, olhar_gc(t, alvo));
    if matches!(i, 1 | 8) {
        treinador = treinador.pose(19, if entrada { q } else { q + 15. });
    }
    let mut atores = vec![
        treinador,
        AtorCanion::novo(id, parceiro, olhar_gc(parceiro, alvo)),
    ];
    if i != 15 && !(i == 14 && saida && m.is_some_and(|a| a.q >= a.fim)) {
        let mut leao = AtorCanion::novo(166, pos, angulo);
        if let Some((anim, ciclo)) = gesto {
            leao = leao.pose(anim, ciclo);
        }
        atores.push(leao);
    }
    PlanoCanion {
        centro,
        zoom: 2.5,
        atores,
    }
}

#[cfg(test)]
mod testes_palco_convite {
    use super::*;
    use crate::jogo::Jogo;

    fn jogo() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.amigo = 5;
        j.pc.leomon_reencontro = true;
        j.pc.origem_leomon = Some(((337.453, 166.209), (318., 179.)));
        j
    }

    fn perto(a: Pe, b: Pe) {
        assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.01, "{a:?} {b:?}");
    }

    #[test]
    fn convite_projecao_contato_e_distancia_da_despedida() {
        perto(projetar_convite(CONVITE_78_LEAO), (376.617, 154.315));
        perto(projetar_convite(CONVITE_78_VISTA), (344.552, 128.4));
        perto(projetar_convite(CONVITE_78_SAIDA), (301.879, 355.904));
        for (t, toque, fim, partida) in [
            ((337., 166.), 3, (366.449, 157.314), 85),
            ((337.453, 166.209), 3, (366.641, 157.344), 85),
            ((345., 180.), 10, (358.409, 169.106), 78),
            ((302.453, 179.209), 12, (331.170, 169.570), 77),
        ] {
            perto(projetar_convite(piso_convite(t)), t);
            let (xz, q) = aproximar_convite(t);
            assert_eq!(q, toque);
            perto(projetar_convite(xz), fim);
            assert_eq!(partida_convite(xz).1, partida);
        }
        for n in 1..=3 {
            assert_eq!(corrida_convite(20. * n as f32), (970. * n as f32, 0.));
        }
        assert_eq!(corrida_convite(80.), (3880., 20.));
    }

    #[test]
    fn convite_gestos_e_troca_de_camera_nos_dois_ramos() {
        let mut j = jogo();
        let (t, p) = j.pc.origem_leomon.unwrap();
        for (i, entrada, fim) in [
            (0, true, 30.),
            (1, true, 15.),
            (3, true, 0.),
            (7, false, 10.),
            (8, true, 15.),
            (10, true, 53.),
            (14, false, 85.),
            (15, false, 10.),
        ] {
            assert_eq!(duracao_convite(&j, i, entrada), fim);
            assert_eq!(duracao_convite(&j, i, !entrada), 0.);
        }
        let plano = plano_convite(&j, 16, t, p);
        perto(plano.centro, t);
        assert_eq!(plano.atores.len(), 3);
        assert!(plano.atores[1].pe.0 < t.0 - 50.);
        assert!(plano.atores[2].clipe.is_none());
        j.pc.cena_leomon = Some(MovimentoLeomon {
            q: 22.,
            entrada: true,
            fim: 53.,
        });
        let plano = plano_convite(&j, 10, t, p);
        perto(plano.atores[2].pe, (366.641, 157.344));
        assert_eq!(plano.atores[2].clipe, Some((4, 2.)));
        j.pc.cena_leomon.as_mut().unwrap().q = 23.;
        let plano = plano_convite(&j, 10, t, p);
        assert_eq!(plano.atores[2].clipe, Some((25, 0.)));
        perto(plano.atores[2].pe, (366.641, 157.344));
        j.pc.cena_leomon = None;
        for (i, gesto) in [(11, 25), (12, 24), (13, 24), (14, 22)] {
            assert_eq!(plano_convite(&j, i, t, p).atores[2].clipe.unwrap().0, gesto);
        }
        assert_eq!(plano_convite(&j, 15, t, p).atores.len(), 2);
        j.pc.leomon_reencontro = false;
        j.pc.origem_leomon = None;
        let plano = plano_convite(&j, 3, t, p);
        perto(plano.centro, (344.552, 128.4));
        assert_eq!(plano.atores[2].clipe.unwrap().0, 24);
        assert_eq!(plano_convite(&j, 7, t, p).atores[2].clipe, Some((24, 8.)));
    }

    #[test]
    fn convite_passos_por_emissao_e_um_unico_anuncio() {
        let j = jogo();
        for (i, entrada, esperado) in [
            (10, true, vec![10]),
            (14, false, {
                let mut v = vec![10; 12];
                v.push(19);
                v
            }),
            (15, false, vec![]),
        ] {
            let fim = duracao_convite(&j, i, entrada);
            let mut m = MovimentoLeomon {
                q: 0.,
                fim,
                entrada,
            };
            let mut lote = Vec::new();
            sons_convite(&j, i, m, fim + 2., &mut |slot| lote.push(slot));
            assert_eq!(lote, esperado);
            let mut fracionado = Vec::new();
            while m.q < fim {
                let ate = (m.q + 0.25).min(fim);
                sons_convite(&j, i, m, ate, &mut |slot| fracionado.push(slot));
                m.q = ate;
                sons_convite(&j, i, m, ate, &mut |_| panic!("relógio parado"));
            }
            assert_eq!(lote, fracionado);
        }
    }
}
