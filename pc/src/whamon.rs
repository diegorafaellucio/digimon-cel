// As esperas do roteiro, em ciclos de 20 Hz. Os intervalos de caminhada
// são aproximados pelo tempo necessário para cobrir os trechos do mapa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcaoMar {
    Praia,
    Apresentacao,
    Reagir,
    Recusa,
    Embarcar,
    Navegar,
    Descer,
    Atracar,
    Encarar,
    Avancar,
    Entreolhar,
    Gesto,
    Trocar,
    Olhar,
    CorrerAtras,
    EsperarBando,
    Bloquear,
    Cercar,
    Render,
    Driblar,
    Submergir,
    Credito,
    Cais,
    RecuoCais,
}
impl AcaoMar {
    fn ciclos(self) -> f32 {
        use AcaoMar::*;
        match self {
            Praia => 35.,
            Apresentacao | Reagir | Gesto => 15.,
            Recusa | Entreolhar | CorrerAtras => 10.,
            Embarcar => 215.,
            Navegar => 60.,
            Descer => 193.,
            Atracar => 20.,
            Encarar | Olhar => 5.,
            Avancar => 40.,
            Trocar => 78.,
            EsperarBando => 47.,
            Bloquear => 65.,
            Cercar => 34.,
            Render => 17.,
            Driblar => 13.,
            // Câmera durante 30 ciclos, corrida até a escotilha em 18,
            // depois 207 ciclos de embarque e fuga antes da próxima fala.
            Submergir => 255.,
            Credito => 1.,
            Cais => 19.,
            RecuoCais => 39.,
        }
    }
    fn sons(self, id: u32, som: &mut impl FnMut(f32, u8)) {
        use AcaoMar::*;
        let marcha = |inicio: f32, fim: f32, s: &mut dyn FnMut(f32, u8)| {
            let mut q = inicio + 2.;
            while q < fim {
                s(q, 18);
                q += 6.;
            }
        };
        let parceiro = |inicio: f32, n: u16, s: &mut dyn FnMut(f32, u8)| {
            for (q, slot) in crate::atores::sons_corrida(id, n) {
                s(inicio + f32::from(q).max(0.001), slot);
            }
        };
        match self {
            Embarcar => {
                for q in [0.001, 40., 58., 80.] {
                    som(q, 67)
                }
            }
            Navegar => {
                som(0.001, 67);
                som(10., 67);
            }
            Descer => {
                som(20., 67);
                marcha(120., 149., som);
                parceiro(120., 43, som);
            }
            Avancar => {
                marcha(0., 15., som);
                parceiro(0., 14, som);
            }
            CorrerAtras => marcha(0., 10., som),
            Bloquear => {
                som(15., 69);
                som(25., 71);
                som(41., 72);
                som(53., 15);
            }
            Cercar => {
                marcha(0., 21., som);
                parceiro(0., 24, som);
            }
            Driblar => som(0.001, 70),
            Submergir => {
                som(48., 66);
                for q in [65., 77., 89.] {
                    som(48. + q, 67)
                }
                for q in [101., 117.] {
                    som(48. + q, 68)
                }
            }
            Credito => som(0.001, 12),
            Cais => {
                marcha(0., 14., som);
                parceiro(0., 14, som);
            }
            RecuoCais => {
                marcha(10., 29., som);
                parceiro(0., 19, som);
            }
            _ => {}
        }
    }
}

pub fn fuga_submarino(j: &crate::jogo::Jogo) -> Option<f32> {
    let m = j.pc.cena_canion?;
    (m.acao == AcaoCanion::Mar(AcaoMar::Submergir) && m.q >= 48.).then_some(m.q - 48.)
}
fn marcha_mar(id: u32, a: Pe, b: Pe, q: f32, dur: f32, clipe: u8, olhar: Pe) -> AtorCanion {
    let pe = interpolar_gc(a, b, q / dur);
    if q >= 0. && q < dur {
        AtorCanion::novo(id, pe, olhar_gc(a, b)).pose(clipe, q)
    } else {
        AtorCanion::novo(id, pe, olhar_gc(pe, olhar))
    }
}
// MAP OGRE10. A raiz dos dois clipes tem de ser projetada antes da
// escala visual do personagem. Altura das articulações já vem da pose.
fn mapa_praia(x: f32, z: f32) -> Pe {
    let (u, v, w) = (x + 2870., 1658., z - 62.);
    let f = 772. / (0.8509059 * u + 0.3586583 * v + 0.3838273 * w);
    (
        320. + f * (0.4111838 * u - 0.9115525 * w),
        192. + f * (-0.32693585 * u + 0.93346894 * v - 0.14747447 * w),
    )
}
fn recuo_ogremon(q: f32) -> Pe {
    let r = crate::atores::avanco_investida(154, q.clamp(0., 20.)) / 555f32.hypot(593.);
    mapa_praia(411. + 555. * r, 812. - 593. * r)
}
fn giro_whamon(q: f32) -> f32 {
    let mut t = 40.;
    let mut ang = 1.57184;
    for n in (0..=16).rev() {
        if q < t {
            break;
        }
        let h = 0x503 + n * 0x80;
        ang = 5.4757 - n as f32 * std::f32::consts::PI / 16.;
        t += if matches!(h, 0xa03 | 0x783) { 10. } else { 3. };
    }
    ang
}
fn praia_whamon(i: u8, a: Option<AcaoMar>, q: f32, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    use AcaoMar::*;
    let partir = a == Some(Navegar);
    let desde = if i == 16 {
        215.
    } else if a == Some(Embarcar) {
        q
    } else {
        0.
    };
    let aproximar = if a == Some(Praia) {
        (q - 5.).clamp(0., 30.) / 30.
    } else {
        1.
    };
    let embarque = (desde / 30.).min(1.);
    let saida = if partir {
        q.min(30.) / 99. + (q - 30.).max(0.) / 99. * (69. / 99.)
    } else {
        0.
    };
    let base = interpolar_gc(
        (278.436, 570.),
        (278.436, 606.734),
        embarque.max(1. - aproximar),
    );
    let baleia = interpolar_gc(base, (57.470, 772.882), saida);
    let direcao = giro_whamon(desde);
    let mut wh = AtorCanion::novo(146, baleia, direcao);
    if desde > 0. {
        wh = wh.pose(28, desde);
    }
    let escada = (403.88, 483.623);
    let costa = (279.437, 576.245);
    let cauda = (345., 552.);
    let companhia = interpolar_gc(p, (548., 581.), aproximar);
    let mut fd = if desde < 132. {
        marcha_mar(0, t, escada, desde - 102., 30., 2, baleia)
    } else {
        marcha_mar(0, escada, costa, desde - 132., 34., 2, baleia)
    };
    let mut fc = if desde < 166. {
        marcha_mar(id, companhia, escada, desde - 132., 34., 2, baleia)
    } else {
        marcha_mar(id, escada, cauda, desde - 166., 24., 2, baleia)
    };
    let andando = |r: f32| (r / 15.).clamp(0., 1.);
    fd.elevacao = andando(desde - 136.) * 22.;
    fc.elevacao = andando(desde - 169.) * 7.;
    if desde >= 210. {
        for ator in [&mut fd, &mut fc] {
            ator.angulo = direcao;
            ator.pe.0 += baleia.0 - base.0;
            ator.pe.1 += baleia.1 - base.1;
        }
    }
    if a == Some(Apresentacao) || i == 1 {
        fd = fd.pose(25, q + if i == 1 { 15. } else { 0. });
    }
    if a == Some(Reagir) || i == 9 {
        fd = fd.pose(16, q + if i == 9 { 15. } else { 0. });
    }
    let conversa = interpolar_gc(t, (360., 660.), aproximar);
    let mut centro = interpolar_gc(conversa, (291., 620.), embarque);
    if partir {
        centro = interpolar_gc(centro, baleia, saida);
    }
    if a == Some(Recusa) {
        centro = interpolar_gc(centro, t, q / 10.);
    }
    PlanoCanion {
        centro,
        zoom: 2.5 - 0.30 * embarque,
        atores: vec![fd, fc, wh],
    }
}
fn chegada_whamon(a: Option<AcaoMar>, q: f32, id: u32) -> PlanoCanion {
    let q = if a == Some(AcaoMar::Descer) { q } else { 193. };
    let porto = (201.817, 150.633);
    let b = interpolar_gc((4.99, 159.247), porto, (q - 20.) / 30.);
    let fim = (482.05, 235.672);
    let fc = (397., 272.);
    let (fd, par) = if q < 100. {
        (
            AtorCanion::novo(0, (b.0 + 20., b.1 + 14.), 1.4231).altura(59.),
            AtorCanion::novo(id, (b.0 - 45., b.1 + 11.), 1.4231).altura(52.),
        )
    } else {
        (
            marcha_mar(0, (236.266, 200.746), fim, q - 120., 29., 3, (592., 241.)),
            marcha_mar(id, (178.939, 183.511), fc, q - 120., 43., 4, (592., 241.)),
        )
    };
    let centro = interpolar_gc((238., 184.), (555.205, 263.714), (q - 30.) / 99.);
    let centro = interpolar_gc(centro, (340., 295.), (q - 173.) / 20.);
    PlanoCanion {
        centro,
        zoom: 2.12 + (q - 173.).clamp(0., 20.) * 0.009,
        atores: vec![fd, par, AtorCanion::novo(146, b, 1.4231)],
    }
}

fn grupo_whamon(i: u8, a: Option<AcaoMar>, q: f32, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    use AcaoMar::*;
    let (lider, g6, g7, w) = (
        (309.114, 179.675),
        (365.211, 233.158),
        (255.586, 230.305),
        (439.413, 214.548),
    );
    let alvo = (315., 273.);
    let saida = (-3.833, 199.724);
    let entrar = if a == Some(Avancar) {
        q
    } else if i == 0 {
        -1.
    } else {
        40.
    };
    let grande = crate::colisao::distancia_parceiro(id) > 48.;
    let par = if grande { (78., 248.) } else { (95., 234.) };
    let mut fd = marcha_mar(0, t, (132.416, 195.88), entrar, 15., 3, lider);
    let mut fc = marcha_mar(id, p, par, entrar, 14., 4, lider);
    if a == Some(Gesto) {
        fd = fd.pose(if i == 3 { 20 } else { 7 }, q);
    }
    if matches!(i, 4 | 6) {
        fd = fd.pose(if i == 4 { 20 } else { 7 }, 15. + q);
    }
    if i == 18 {
        let tempo = if a == Some(CorrerAtras) { q } else { -1. };
        fd = marcha_mar(0, fd.pe, saida, tempo, 21., 3, saida);
        fc.angulo = olhar_gc(fc.pe, saida);
    }
    let rapaz = fd.pe;
    let mut atores = vec![fd, fc];
    let troca = if a == Some(Trocar) {
        q
    } else if i >= 12 {
        78.
    } else {
        -1.
    };
    let centro = interpolar_gc((230., 231.), (253., 254.), (entrar - 15.) / 20.);
    if i <= 15 {
        let mira = match i {
            9 if a == Some(Entreolhar) => g6,
            10 | 11 if troca < 0. => g6,
            12 if a == Some(Olhar) => g7,
            13 | 14 if a != Some(Olhar) => g7,
            _ => rapaz,
        };
        atores.push(AtorCanion::novo(154, lider, olhar_gc(lider, mira)));
        if troca < 12. {
            atores.push(marcha_mar(
                139,
                g6,
                (414.542, 204.853),
                troca,
                12.,
                4,
                if i >= 9 { lider } else { rapaz },
            ));
        }
        let olho = if i == 2 && a == Some(Entreolhar) {
            lider
        } else {
            rapaz
        };
        atores.push(marcha_mar(139, g7, alvo, troca - 12., 16., 4, olho));
        if troca >= 33. {
            atores.push(marcha_mar(112, w, g7, troca - 33., 40., 2, rapaz));
        }
    } else if i <= 17 {
        for (n, pe, dur) in [(154, lider, 36.), (139, alvo, 47.), (112, g7, 39.)] {
            if q < dur {
                atores.push(marcha_mar(n, pe, saida, q, dur, 4, saida));
            }
        }
    }
    PlanoCanion {
        centro,
        zoom: if a == Some(Trocar) {
            2.28
        } else if i >= 12 {
            2.85
        } else {
            2.5
        },
        atores,
    }
}
fn resgate_whamon(i: u8, a: Option<AcaoMar>, q: f32, id: u32) -> PlanoCanion {
    use AcaoMar::*;
    let costa = (201.817, 150.633);
    let entrada = (602.52, 245.268);
    let inicio = (459.81, 268.564);
    let rendicao = (417.667, 280.437);
    // Durante o diálogo, o rodapé ocupa a extremidade da passarela.
    // O avanço para a escotilha ainda termina no alvo exato do roteiro.
    let engano = (336.43, 311.);
    let casco = (201.318, 261.272);
    let mut wh = AtorCanion::novo(146, costa, 1.4231);
    let mut ogro = AtorCanion::novo(154, inicio, olhar_gc(inicio, entrada));
    let reacao = recuo_ogremon(20.);
    if a == Some(Bloquear) {
        let passo = q - 15.;
        if (0. ..40.).contains(&passo) {
            if passo < 30. {
                let s = crate::atores::avanco_investida(146, passo);
                wh.pe = mapa_praia(1457., 2916. - s);
            }
            wh = wh.pose(31, passo);
        }
        if q >= 45. {
            ogro.pe = recuo_ogremon(q - 45.);
            ogro = ogro.pose(40, q - 45.);
        }
    } else if i >= 3 {
        let correr = if a == Some(Render) {
            q
        } else if i >= 6 {
            17.
        } else {
            -1.
        };
        let mut pos = reacao;
        if i <= 4 {
            // Ao voltar à caixa de diálogo, reservar espaço para a clava.
            pos.1 -= if a == Some(Cercar) {
                24. - q.min(24.)
            } else {
                24.
            };
        }
        ogro = marcha_mar(154, pos, rendicao, correr, 17., 2, entrada);
        if i >= 6 {
            ogro.angulo = olhar_gc(ogro.pe, (480.251, 235.524));
        }
        if a == Some(Driblar) || i == 9 {
            ogro = marcha_mar(
                154,
                rendicao,
                engano,
                if i == 9 { 13. } else { q },
                13.,
                4,
                (480.251, 235.524),
            );
        }
        if a == Some(Submergir) {
            ogro = marcha_mar(154, engano, casco, q - 30., 18., 4, (480.251, 235.524));
        }
    }
    let marcha = if a == Some(Cercar) {
        q
    } else if i >= 5 {
        24.
    } else {
        -1.
    };
    let alvo = if i == 0 || i >= 10 { costa } else { ogro.pe };
    let mut fd = marcha_mar(0, entrada, (480.251, 235.524), marcha, 21., 3, alvo);
    let mut fc = marcha_mar(id, (541., 260.), (548., 265.), marcha, 24., 4, alvo);
    if i >= 12 {
        fd = marcha_mar(0, fd.pe, (334.94, 220.218), q, 34., 2, costa);
        fc = marcha_mar(id, fc.pe, (431., 239.), q, 32., 2, costa);
    }
    let mut atores = vec![fd, fc, wh];
    if i <= 9 && !(a == Some(Submergir) && q >= 48.) {
        atores.push(ogro);
    }
    let (centro, zoom) = match a {
        Some(Bloquear) => {
            let foco = interpolar_gc((472., 303.), (276., 181.), q / 15.);
            (interpolar_gc(foco, (396., 215.), (q - 35.) / 10.), 2.05)
        }
        Some(Submergir) => (interpolar_gc((435., 300.), (290., 213.), q / 30.), 2.10),
        Some(Cercar | Render | Driblar) => ((423., 247.), 2.4),
        _ if i >= 10 => (
            interpolar_gc(
                (316., 254.),
                (290., 238.),
                if i >= 12 { q / 34. } else { 0. },
            ),
            2.24,
        ),
        _ if i == 9 => ((435., 305.), 3.45),
        _ if i == 3 || i == 4 => ((320., 242.), 2.11),
        _ if i >= 5 => ((466., 305.), 3.02),
        _ => ((371., 265.), 2.39),
    };
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}
fn palco_whamon(
    j: &crate::jogo::Jogo,
    cena: CenaCanion,
    area: usize,
    i: u8,
    m: Option<MovimentoCanion>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    use CenaCanion::*;
    let (a, q) = match m {
        Some(MovimentoCanion {
            acao: AcaoCanion::Mar(a),
            q,
            ..
        }) => (Some(a), if a == AcaoMar::Credito { tempo } else { q }),
        _ => (None, tempo),
    };
    match cena {
        ConviteMar => praia_whamon(i, a, q, t, p, id),
        Desembarque => chegada_whamon(a, q, id),
        NovaFortaleza => grupo_whamon(i, a, q, t, p, id),
        Resgate => resgate_whamon(i, a, q, id),
        CaisVila => {
            let b = if j.f.campanha.flag(225) {
                (708.462, 184.994)
            } else {
                (712.68, 200.969)
            };
            let volta = a == Some(AcaoMar::RecuoCais);
            // Alvos de caminhada visual na margem. Os dois alvos originais do
            // mapa são água nesta malha da cidade.
            let (u, v) = ((610., 269.), (538., 277.));
            let (fd, fc) = if volta {
                (
                    marcha_mar(0, u, (572.123, 257.492), q - 10., 19., 3, b),
                    marcha_mar(id, v, (527.392, 259.715), q, 19., 4, b),
                )
            } else {
                let s = if a == Some(AcaoMar::Cais) { q } else { 19. };
                (
                    marcha_mar(0, t, u, s, 14., 3, b),
                    marcha_mar(id, p, v, s, 14., 4, b),
                )
            };
            PlanoCanion {
                centro: (602., 258.),
                zoom: 2.60,
                atores: vec![fd, fc, AtorCanion::novo(146, b, -0.87)],
            }
        }
        Atracar | VoltaMar => {
            let b = if area == 152 {
                (105., 291.)
            } else {
                (201.817, 150.633)
            };
            let c = if area == 152 {
                (190., 413.)
            } else {
                (275., 222.)
            };
            let pos = if cena == Atracar {
                interpolar_gc((4.99, 159.247), b, q / 2.)
            } else {
                b
            };
            let amigo = if area == 152 {
                (235., 372.)
            } else {
                (419., 221.)
            };
            PlanoCanion {
                centro: c,
                zoom: 2.55,
                atores: vec![
                    AtorCanion::novo(0, t, olhar_gc(t, b)),
                    AtorCanion::novo(id, amigo, olhar_gc(amigo, b)),
                    AtorCanion::novo(146, pos, if area == 152 { 0.12 } else { olhar_gc(b, t) }),
                ],
            }
        }
        _ => unreachable!("roteiro do mar"),
    }
}

#[cfg(test)]
mod testes_mar {
    use super::*;
    #[test]
    fn whamon_falas_na_caverna_preservam_os_pes_acima_da_caixa() {
        use crate::paisagem::{Camera, Surface};
        // Só a projeção da câmera, sem tocar nos buffers de cor e profundidade.
        let fundo = Surface {
            terreno: true,
            w: 640 * 4,
            h: 384 * 4,
            pixels: vec![],
            altura: vec![],
        };
        for i in 0..=21 {
            for q in [0., 6., 20., 34., 120.] {
                let cena = resgate_whamon(i, None, q, 5);
                let cam = Camera::nova(&fundo, cena.centro, cena.zoom);
                for a in cena.atores {
                    // Os planos fechados do fugitivo deixam a baleia fora do quadro.
                    if a.id == 146 {
                        continue;
                    }
                    let (x, y) = cam.tela(a.pe);
                    assert!(
                        x > 20. && x < 1260. && y > 0. && y < 481.,
                        "página {i}, ciclo {q}, ator {}, pés {x},{y}",
                        a.id
                    );
                }
            }
        }
    }
    #[test]
    fn whamon_sons_continuam_em_quadros_longos() {
        use AcaoMar::*;
        let sons = |a: AcaoMar, n: usize| {
            let mut eventos = Vec::new();
            let mut m = MovimentoCanion {
                acao: AcaoCanion::Mar(a),
                q: 0.,
                abertura: false,
            };
            for i in 1..=n {
                let prox = a.ciclos() * i as f32 / n as f32;
                m.sons(prox, 5, |slot| eventos.push(slot));
                m.q = prox;
            }
            eventos
        };
        for (a, esperados) in [
            (Bloquear, vec![69, 71, 72, 15]),
            (Submergir, vec![66, 67, 67, 67, 68, 68]),
            (Embarcar, vec![67, 67, 67, 67]),
            (Navegar, vec![67, 67]),
        ] {
            for n in [1, 13, 600] {
                assert_eq!(sons(a, n), esperados);
            }
        }
    }
    #[test]
    fn whamon_recuo_e_dupla_no_dorso() {
        let (x, y) = recuo_ogremon(20.);
        assert!((x - 330.095).hypot(y - 289.739) < 0.5, "{x},{y}");
        for q in 0..60 {
            let palco = praia_whamon(
                16,
                Some(AcaoMar::Navegar),
                q as f32,
                (489., 573.),
                (516., 519.),
                5,
            );
            let a = &palco.atores;
            assert!(a[0].elevacao > 0. && a[1].elevacao > 0.);
            assert!((a[0].pe.0 - a[2].pe.0 - 1.001).abs() < 0.01);
            assert!((a[0].pe.0 - a[1].pe.0).abs() > 60.);
        }
    }
}
