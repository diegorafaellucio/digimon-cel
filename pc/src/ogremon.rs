// DG.SCN 94690 e 98842. Esperas a 20 Hz e tempos de marcha estimados
// pela distância entre os alvos e o avanço acumulado nos clipes do disco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcaoMina {
    Olhar,
    Recuar,
    Formar,
    Cair,
    Espanto,
    Responder,
    Chamar,
    Avancar,
    Aproximar,
    Partir,
    Retomar,
}
impl AcaoMina {
    fn ciclos(self) -> f32 {
        use AcaoMina::*;
        match self {
            Olhar => 5.,
            Recuar => 16.,
            Formar => 29. + 30.,
            Cair => 20. + 30.,
            Espanto => 20.,
            Responder | Chamar => 15.,
            Avancar => 11.,
            Aproximar => 4.,
            Partir => 27.,
            Retomar => 10.,
        }
    }
    fn sons(self, som: &mut impl FnMut(f32, u8)) {
        use AcaoMina::*;
        match self {
            Recuar => {
                for q in [3., 13.] {
                    som(q, 18)
                }
            }
            Formar => {
                for q in [3., 13., 23.] {
                    som(q, 18)
                }
                // Os dois Agumon começam juntos. Um único disparo por passo.
                for q in [2., 10., 18., 26.] {
                    som(29. + q, 26)
                }
                for q in [2., 13.] {
                    som(29. + q, 10)
                }
            }
            Cair => {
                for q in [2., 13.] {
                    som(q, 10)
                }
                som(15., 34);
                som(34., 9);
            }
            Avancar => {
                for q in [2., 8.] {
                    som(q, 18)
                }
            }
            Aproximar => som(2., 10),
            Partir => {
                for q in [2., 12., 22.] {
                    som(q, 10)
                }
                som(27., 12);
            }
            _ => {}
        }
    }
}
const RECUO_MINA: Pe = (579.956, 451.233);
const INICIO_MINA: Pe = (410.292, 323.926);
const PARCEIRO_MINA: Pe = (445.594, 286.999);
// A tubulação desce até x=536 em TUNN02. Deixar espaço para as
// garras e manter o parceiro voltado para a entrada durante a corrida.
const ESPERA_MINA: Pe = (498., 248.);
const CONFRONTO_MINA: Pe = (460.717, 358.052);
const DERROTA_MINA: Pe = (461.965, 409.526);
const PROMESSA_MINA: Pe = (462.191, 390.244);
fn palco_recuo_mina(i: u8, m: Option<MovimentoCanion>, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    let mut treinador = AtorCanion::novo(0, t, olhar_gc(t, p));
    if i == 1 {
        if let Some(m) = m {
            treinador = marcha_mar(0, t, RECUO_MINA, m.q, m.duracao(), 2, p);
        }
    } else {
        let fracao = m.map_or(0., |m| m.q / m.duracao());
        treinador.angulo = olhar_gc(t, interpolar_gc((t.0 + 60., t.1 + 20.), p, fracao));
    }
    PlanoCanion {
        centro: (treinador.pe.0, treinador.pe.1 + 18.),
        zoom: 2.5,
        atores: vec![
            treinador,
            AtorCanion::novo(id, p, olhar_gc(p, treinador.pe)),
        ],
    }
}
// Projeção da câmera de TUNN02.MAP no piso do túnel.
fn mapa_mina(x: f32, z: f32) -> Pe {
    let f = 597. / (0.11096951 * x + 0.71700065 * z + 4477.75984);
    (
        448. + f * (0.98823423 * x - 0.15294807 * z - 94.82187),
        320. + f * (-0.10525626 * x - 0.68008599 * z + 163.30223),
    )
}
fn queda_mina(lado: usize, q: f32) -> (Pe, f32) {
    let (x, z, angulo, espaco): (f32, f32, f32, f32) = if lado == 0 {
        (-323., 93., 2.4521, -22.)
    } else {
        (498., -51., -1.8443, 14.)
    };
    let (dx, dz) = (-165. - x, 221. - z);
    let f = crate::atores::avanco_queda_agumon(q) / dx.hypot(dz);
    let (u, v) = mapa_mina(x + dx * f, z + dz * f);
    // Reservar espaço para o treinador nas malhas maiores do PC.
    // A correção só vale para o desenho, inclusive a sombra.
    let lateral = if lado == 0 { -16. } else { 4. };
    (
        (
            u + lateral + (espaco - lateral) * (q / 20.).clamp(0., 1.),
            v,
        ),
        angulo,
    )
}
pub fn agumon_vencido(lado: usize) -> (Pe, f32) {
    queda_mina(lado, 20.)
}
fn partida_mina(q: f32) -> Pe {
    let f = (crate::atores::avanco_corrida(154, q) / 36f32.hypot(1367.)).clamp(0., 1.);
    mapa_mina(119. + 36. * f, -494. + 1367. * f)
}

fn palco_mina(
    i: u8,
    m: Option<MovimentoCanion>,
    tempo: f32,
    gesto: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    use AcaoMina::*;
    let instante = |a: AcaoMina| m.filter(|m| m.acao == AcaoCanion::Mina(a)).map(|m| m.q);
    let mut atores = Vec::with_capacity(5);
    let camera = instante(Retomar).unwrap_or(0.) / 10.;
    let saida = instante(Partir)
        .map(|q| (q / 18.).min(1.))
        .unwrap_or(if i == 21 { 1. } else { 0. });
    let centro = interpolar_gc((450., 389. - 24. * saida), CONFRONTO_MINA, camera);
    let zoom = 1.95 + 0.55 * camera;
    // O eixo de saída cruza os dois protagonistas no MAP. Reservar
    // passagem à direita do treinador e à esquerda do companheiro.
    // Voltar aos alvos físicos em dez ciclos na saída da conversa.
    let corredor = interpolar_gc(ESPERA_MINA, PARCEIRO_MINA, camera);
    let lateral = interpolar_gc((413., 363.), CONFRONTO_MINA, camera);
    if i < 6 {
        let q = instante(Formar).unwrap_or(59.);
        let mut fd = marcha_mar(0, t, INICIO_MINA, q, 29., 2, CONFRONTO_MINA);
        let mut fc = marcha_mar(id, p, corredor, q, 29., 2, CONFRONTO_MINA);
        if q >= 29. {
            fd.angulo = -0.0395;
            fc.angulo = -0.0026;
        }
        atores.extend([fd, fc]);
        for (lado, origem, dur) in [(0, (376.762, 409.011), 30.), (1, (540.554, 340.238), 14.)] {
            let alvo = queda_mina(lado, 0.).0;
            atores.push(marcha_mar(3, origem, alvo, q - 29., dur, 2, INICIO_MINA));
        }
        let mut ogro = marcha_mar(
            154,
            (483.403, 397.318),
            CONFRONTO_MINA,
            q - 29.,
            16.,
            2,
            INICIO_MINA,
        );
        if i == 4 {
            ogro = ogro.pose(32, tempo);
        }
        atores.push(ogro);
    } else {
        let queda = instante(Cair).unwrap_or(50.);
        for lado in 0..2 {
            let (pe, ang) = queda_mina(lado, queda);
            atores.push(AtorCanion::novo(3, pe, ang).pose(43, queda.min(20.)));
        }
        let q = instante(Avancar).unwrap_or(if i >= 16 { 11. } else { -1. });
        let mut fd = marcha_mar(0, INICIO_MINA, lateral, q, 11., 3, DERROTA_MINA);
        let mut ogro = if i == 6 && instante(Espanto).is_none() {
            if queda < 20. {
                marcha_mar(154, CONFRONTO_MINA, DERROTA_MINA, queda, 20., 2, fd.pe)
            } else {
                AtorCanion::novo(154, DERROTA_MINA, 0.0129).pose(28, (queda - 20.).min(26.))
            }
        } else if i <= 17 {
            AtorCanion::novo(154, DERROTA_MINA, 0.0129).pose(29, gesto)
        } else if let Some(q) = instante(Partir) {
            AtorCanion::novo(154, partida_mina(q), -3.02948).pose(4, q)
        } else if let Some(q) = instante(Aproximar) {
            marcha_mar(154, DERROTA_MINA, PROMESSA_MINA, q, 4., 4, fd.pe)
        } else if i == 18 {
            AtorCanion::novo(154, DERROTA_MINA, olhar_gc(DERROTA_MINA, fd.pe)).pose(30, tempo)
        } else {
            AtorCanion::novo(154, PROMESSA_MINA, olhar_gc(PROMESSA_MINA, fd.pe))
        };
        if i == 21 {
            ogro.pe = partida_mina(27.);
        }
        if instante(Avancar).is_none() {
            fd.angulo = olhar_gc(fd.pe, ogro.pe);
            if let Some(q) = instante(Espanto).or(instante(Responder)) {
                fd = fd.pose(19, q);
            } else if let Some(q) = instante(Chamar) {
                fd = fd.pose(7, q);
            } else {
                fd = match i {
                    7 => fd.pose(19, 20. + tempo),
                    13 => fd.pose(19, 15. + tempo),
                    15 => fd.pose(7, 15. + tempo),
                    _ => fd,
                };
            }
        }
        let mut fc = AtorCanion::novo(id, corredor, olhar_gc(corredor, ogro.pe).max(-0.68));
        if let Some(q) = instante(Retomar) {
            fd = fd.pose(2, q);
            fd.angulo = olhar_gc(lateral, CONFRONTO_MINA);
            fc = fc.pose(2, q);
            fc.angulo = olhar_gc(corredor, PARCEIRO_MINA);
        }
        atores.extend([fd, fc]);
        if i < 21 {
            atores.push(ogro);
        }
    }
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}

#[cfg(test)]
mod testes_ogremon_mina {
    use super::*;
    #[test]
    fn ogremon_mina_preserva_tubulacao_e_margem_de_dialogo() {
        for i in 0..=21 {
            let plano = palco_mina(i, None, 0., 0., INICIO_MINA, PARCEIRO_MINA, 5);
            let fc = plano.atores.iter().find(|a| a.id == 5).unwrap();
            assert!(fc.pe.0 + 36. < 536. && fc.angulo >= -0.68);
            for a in plano.atores {
                let y = 720. * 0.57 + (a.pe.1 - plano.centro.1) * plano.zoom;
                assert!(y > 127. && y + 35. < 502., "{i} {} {y}", a.id);
            }
        }
    }
    #[test]
    fn ogremon_mina_corrida_livre_entre_os_protagonistas() {
        for q in 0..=54 {
            let m = MovimentoCanion {
                acao: AcaoCanion::Mina(AcaoMina::Partir),
                q: q as f32 / 2.,
                abertura: false,
            };
            let plano = palco_mina(20, Some(m), 0., 0., INICIO_MINA, PARCEIRO_MINA, 5);
            let ogro = plano.atores.iter().find(|a| a.id == 154).unwrap().pe;
            for a in plano.atores.iter().filter(|a| matches!(a.id, 0 | 5)) {
                let d = (ogro.0 - a.pe.0).hypot((ogro.1 - a.pe.1) / 0.6);
                assert!(d >= if a.id == 5 { 66. } else { 40. }, "{q} {d} {ogro:?}");
            }
        }
    }
    #[test]
    fn ogremon_mina_sons_sem_repetir_em_quadros_irregulares() {
        for (acao, previsto) in [
            (AcaoMina::Cair, vec![10, 10, 34, 9]),
            (AcaoMina::Partir, vec![10, 10, 10, 12]),
        ] {
            let mut m = MovimentoCanion {
                acao: AcaoCanion::Mina(acao),
                q: 0.,
                abertura: false,
            };
            let mut sons = Vec::new();
            for ate in [2., 2., 12.25, 15.125, 21., 22., 27., 50.] {
                m.sons(ate, 5, |slot| sons.push(slot));
                m.q = ate;
            }
            assert_eq!(sons, previsto);
        }
    }

    #[test]
    fn ogremon_mina_conserva_guardas_ao_recrutar_com_parceiro_agumon() {
        for i in 0..=21 {
            let plano = palco_mina(i, None, 0., 7., (430., 278.), (440., 240.), 3);
            assert_eq!(plano.atores.len(), if i == 21 { 4 } else { 5 });
            assert_eq!(plano.atores.iter().filter(|a| a.id == 3).count(), 3);
            if i >= 6 {
                for lado in 0..2 {
                    assert_eq!(plano.pose(3, agumon_vencido(lado).0), Some((43, 20.)));
                }
                assert_eq!(plano.pose(3, ESPERA_MINA), None);
                assert!(plano
                    .atores
                    .iter()
                    .any(|a| a.id == 3 && a.pe == ESPERA_MINA));
            }
            if (7..=17).contains(&i) {
                assert_eq!(plano.pose(154, DERROTA_MINA), Some((29, 7.)));
            }
        }
        for (q, p) in [(0., PROMESSA_MINA), (27., (439.237, 267.920))] {
            let alvo = partida_mina(q);
            assert!((alvo.0 - p.0).hypot(alvo.1 - p.1) < 0.01, "{q} {alvo:?}");
        }
    }
}
