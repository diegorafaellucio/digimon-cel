// LEOM01/51,52 e LEOM02/5. Os tempos de DG.SCN são ciclos de 1/20 s.
// A câmera de 51 mira XZ (-400,4000). A borda norte é recortada por Camera::nova.
const PEDRA_PANORAMA: Pe = (247.695, 16.500);
// O FD52 de 323818 mira (-477,2801). O apoio caminhável usado na retomada
// está 16 unidades antes, dentro do último passo de 20 da marcha.
const PEDRA_APOIO: Pe = (301.944, 144.196);
const PEDRA_OLHAR: f32 = -2.6605; // giro 1900 projetado no plano de LEOM01

fn passos_pedra(j: &crate::jogo::Jogo) -> f32 {
    let (x, y) =
        j.pc.origem_leomon
            .map(|o| o.0)
            .or_else(|| j.pc.posicao.filter(|o| o.0 == 113).map(|o| o.1))
            .unwrap_or(PEDRA_APOIO);
    // Inverter a câmera do MAP sobre o chão y=0. O tamanho de um passo
    // em pixels varia ao longo do eixo de profundidade.
    let (u, v) = ((x - 320.) / 772., (y - 256.) / 772.);
    let k = 3868. / (0.86613966 + 0.49980205 * v);
    let mundo_x = -1504. + k * (0.18841199 + 0.92622415 * u - 0.32651147 * v);
    let mundo_z = -64. + k * (0.46292873 - 0.37697323 * u - 0.80223947 * v);
    ((mundo_x + 477.).hypot(mundo_z - 2801.) / 20.).ceil()
}

fn duracao_pedra(j: &crate::jogo::Jogo, cena: CenaLeomon, i: u8, entrada: bool) -> f32 {
    use CenaLeomon::*;
    match (cena, i, entrada) {
        (Monumento, 0, false) => 50. + 40. + 20.,
        (Pedra, 0, false) => passos_pedra(j) + 10. + 10. + 10.,
        (Pedra, 1, false) => 15.,
        (Pedra, 5, true) => 1., // 324188, 0/7, inclusive ao liberar espaço na bolsa
        _ => 0.,
    }
}

fn sons_pedra(
    _j: &crate::jogo::Jogo,
    cena: CenaLeomon,
    i: u8,
    m: MovimentoLeomon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    use CenaLeomon::Pedra;
    let cruzou = |q: f32| m.q < q && q <= ate.min(m.fim);
    match (cena, i, m.entrada) {
        (Pedra, 0, false) => {
            let passos = m.fim - 30.;
            for q in 0..passos as u32 {
                if cruzou(q as f32) {
                    if let Some(som) = crate::atores::som_leomon(0, 2, q) {
                        tocar(som);
                    }
                }
            }
            if cruzou(passos + 20.) {
                tocar(115);
            }
        }
        (Pedra, 5, true) if m.q == 0. && ate > 0. => tocar(116),
        _ => {}
    }
}

fn sons_leitura_pedra(cena: CenaLeomon, i: u8, antes: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    // Os 15 primeiros ciclos de BOYS #16 precedem a fala 2.
    // Se a fala fechar cedo, o próximo comando já retorna ao repouso.
    if (cena, i) == (CenaLeomon::Pedra, 2) {
        for q in [32, 40] {
            let ciclo = (q - 15) as f32;
            if antes < ciclo && ciclo <= ate {
                if let Some(som) = crate::atores::som_leomon(0, 16, q) {
                    tocar(som);
                }
            }
        }
    }
}

pub(crate) fn mostrar_tabuleta(j: &crate::jogo::Jogo) -> bool {
    // 323844, 005A 0708 seguido imediatamente de 0057 0102.
    // O objeto se apaga com o som, ainda antes de abrir a fala 1.
    if j.f.campanha.fala_leomon() == Some((CenaLeomon::Pedra, 0))
        && j.pc
            .cena_leomon
            .is_some_and(|m| !m.entrada && m.q >= m.fim - 10.)
    {
        return false;
    }
    j.f.campanha.tabuleta_visivel()
}

fn plano_pedra(
    j: &crate::jogo::Jogo,
    cena: CenaLeomon,
    i: u8,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    use CenaLeomon::*;
    let (t, p) = j.pc.origem_leomon.unwrap_or((t, p));
    let saida = j.pc.cena_leomon.filter(|m| !m.entrada);
    let q = saida.map_or(0., |m| m.q);
    let leitura = j.pc.tempo_fala * 20.;
    let parceiro = j.f.amigo;
    let mut fd = AtorCanion::novo(0, t, PEDRA_OLHAR);
    let mut fc = AtorCanion::novo(parceiro, p, olhar_gc(p, t));
    let centro;
    let mut zoom = 2.5;
    let mut mineiro = None;
    match cena {
        Mineiro => {
            // LEOM02, ator 5: a única fala não altera o apoio de ninguém.
            let n = &dados().savana.mineiro;
            fd.angulo = olhar_gc(t, n.p);
            fc.angulo = olhar_gc(p, n.p);
            mineiro = Some(AtorCanion::novo(n.id, n.p, olhar_gc(n.p, t)));
            centro = interpolar_gc(t, n.p, 0.5);
        }
        Monumento => {
            let ida = (q / 50.).clamp(0., 1.);
            let volta = ((q - 90.) / 20.).clamp(0., 1.);
            centro = interpolar_gc(t, PEDRA_PANORAMA, ida - volta);
            fc.angulo = olhar_gc(p, PEDRA_PANORAMA);
        }
        Pedra => {
            // Deixar a inscrição livre durante a leitura. O ajuste é
            // visual e não interfere no trajeto após a entrega do item.
            let espaco = (crate::portes::raio(parceiro) * 1.5 + 18.).clamp(42., 88.);
            if p.0 < (t.0 + 288.) * 0.5 {
                fc.pe.0 = fc.pe.0.min(288. - espaco);
            } else {
                fc.pe.0 = fc.pe.0.max(t.0 + espaco);
            }
            fc.pe.1 = fc.pe.1.min(PEDRA_APOIO.1 + 16.);
            fc.angulo = olhar_gc(fc.pe, PEDRA_APOIO);
            match (i, saida) {
                (0, Some(m)) => {
                    let passos = m.fim - 30.;
                    if q < passos {
                        let pe = interpolar_gc(t, PEDRA_APOIO, q / passos);
                        fd = AtorCanion::novo(0, pe, olhar_gc(t, PEDRA_APOIO))
                            .andando()
                            .pose(2, q);
                    } else {
                        fd.pe = PEDRA_APOIO;
                        if q >= passos + 10. {
                            fd = fd.pose(25, q - passos - 10.);
                        }
                    }
                }
                (0, None) => {}
                _ => {
                    fd.pe = PEDRA_APOIO;
                    fd = match (i, saida) {
                        (1, None) => fd.pose(25, 20. + leitura),
                        (1, Some(_)) => fd.pose(16, q),
                        (2, _) => fd.pose(16, 15. + leitura),
                        _ => fd,
                    };
                }
            }
            centro = fd.pe;
            zoom = 2.85;
        }
        _ => return None,
    }
    let mut atores = vec![fd, fc];
    atores.extend(mineiro);
    Some(PlanoCanion {
        centro,
        zoom,
        atores,
    })
}

#[cfg(test)]
mod testes_palco_tabuleta {
    use super::*;
    use crate::jogo::Jogo;
    use CenaLeomon::{Mineiro, Monumento, Pedra};

    fn leitura(t: Pe, p: Pe) -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 5;
        j.pc.origem_leomon = Some((t, p));
        j
    }

    #[test]
    fn leomon_camera_do_monumento_e_mineiro_do_mapa() {
        let (t, p) = ((388.115, 247.244), (388., 274.));
        let mut j = leitura(t, p);
        assert_eq!(duracao_pedra(&j, Monumento, 0, false), 110.);
        assert_eq!(duracao_pedra(&j, Monumento, 0, true), 0.);
        for (q, centro) in [
            (0., t),
            (50., PEDRA_PANORAMA),
            (90., PEDRA_PANORAMA),
            (110., t),
        ] {
            j.pc.cena_leomon = Some(MovimentoLeomon {
                q,
                entrada: false,
                fim: 110.,
            });
            let plano = plano_pedra(&j, Monumento, 0, t, p).unwrap();
            assert!((plano.centro.0 - centro.0).hypot(plano.centro.1 - centro.1) < 0.01);
            assert_eq!((plano.atores[0].pe, plano.atores[1].pe), (t, p));
        }

        j.pc.cena_leomon = None;
        let (t, p) = ((345.72, 126.024), (379., 127.));
        j.pc.origem_leomon = Some((t, p));
        assert_eq!(duracao_pedra(&j, Mineiro, 0, false), 0.);
        let plano = plano_pedra(&j, Mineiro, 0, t, p).unwrap();
        assert_eq!(plano.atores.len(), 3);
        assert_eq!(plano.atores[2].id, 158);
        assert_eq!(plano.atores[2].pe, (282.752, 124.593));
    }

    #[test]
    fn leomon_retirada_apaga_o_objeto_antes_da_segunda_fala() {
        let (t, p) = ((328.115, 147.244), (328., 180.));
        let mut j = leitura(t, p);
        j.f.campanha.campo(113, 52, 1);
        assert!(cena_savana(&mut j, 113, 52, false));
        let fim = duracao_pedra(&j, Pedra, 0, false);
        assert_eq!(fim, 40.);
        for q in [0., 3., 10., 20., 29.99, 30., 39.] {
            j.pc.cena_leomon = Some(MovimentoLeomon {
                q,
                entrada: false,
                fim,
            });
            let plano = plano_pedra(&j, Pedra, 0, t, p).unwrap();
            assert_eq!(mostrar_tabuleta(&j), q < 30.);
            let fd = &plano.atores[0];
            if q < 10. {
                assert_eq!(fd.clipe, Some((2, q)));
                assert!(fd.movimento);
            } else {
                assert_eq!(fd.pe, PEDRA_APOIO);
                assert_eq!(fd.clipe, (q >= 20.).then_some((25, q - 20.)));
            }
            // Greymon deve ficar visível à direita sem cruzar a pedra
            // ou mudar de posição lógica durante o gesto.
            assert_eq!(j.pc.origem_leomon, Some((t, p)));
            let apoio = plano.atores[1].pe;
            assert!(apoio.0 > fd.pe.0 + 60.);
            assert!(apoio.0 > 288. + 60.);
            assert!(apoio.1 <= t.1 + 30.);
            let lado_esquerdo = (269., 159.);
            j.pc.origem_leomon = Some((t, lado_esquerdo));
            let outro = plano_pedra(&j, Pedra, 0, t, lado_esquerdo).unwrap();
            assert!(outro.atores[1].pe.0 < 288. - 60.);
            assert_eq!(j.pc.origem_leomon, Some((t, lado_esquerdo)));
            j.pc.origem_leomon = Some((t, p));
        }
        assert!(avancar_leomon(&mut j));
        j.pc.cena_leomon = None;
        assert!(!mostrar_tabuleta(&j));
        assert_eq!(duracao_pedra(&j, Pedra, 1, false), 15.);
        let plano = plano_pedra(&j, Pedra, 2, t, p).unwrap();
        assert_eq!(plano.pose(0, PEDRA_APOIO), Some((16, 15.)));
        assert!(!j.f.campanha.flag(135));
        assert_eq!(crate::bolsa::quantidade(&j.f, 118), 0);
    }

    #[test]
    fn leomon_passos_e_sons_da_pedra_sem_repeticao() {
        let j = leitura((319., 148.), (350., 155.));
        let fim = duracao_pedra(&j, Pedra, 0, false);
        assert_eq!(fim, 37.);
        let mut lista = Vec::new();
        let mut m = MovimentoLeomon {
            q: 0.,
            entrada: false,
            fim,
        };
        for ate in [2.9, 3., 3., 27., 28., 37.] {
            sons_pedra(&j, Pedra, 0, m, ate, &mut |s| lista.push(s));
            m.q = ate;
        }
        assert_eq!(lista, [18, 115]);
        let mut lote = Vec::new();
        m.q = 0.;
        sons_pedra(&j, Pedra, 0, m, fim, &mut |s| lote.push(s));
        assert_eq!(lote, lista);
        for (antes, ate) in [(0., 17.), (17., 25.), (25., 42.)] {
            sons_leitura_pedra(Pedra, 2, antes, ate, &mut |s| lista.push(s));
        }
        assert_eq!(duracao_pedra(&j, Pedra, 4, true), 0.);
        assert_eq!(duracao_pedra(&j, Pedra, 5, true), 1.);
        let mut m = MovimentoLeomon {
            q: 0.,
            entrada: true,
            fim: 1.,
        };
        for ate in [0., 0.5, 1.] {
            sons_pedra(&j, Pedra, 5, m, ate, &mut |s| lista.push(s));
            m.q = ate;
        }
        assert_eq!(lista, [18, 115, 18, 18, 116]);
    }
}
