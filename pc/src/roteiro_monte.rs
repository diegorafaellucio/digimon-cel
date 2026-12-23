// Monte Infinito. Os índices de texto são locais ao gatilho do DG.SCN.
// O avanço entre páginas só ocorre depois do trecho animado precedente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaMonte {
    Megadramon,
    Praca,
    Airdramon,
    Recuperacao,
    Devimon,
    MetalGreymon,
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoMonte {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}

#[derive(Clone, Default)]
struct VisitaMonte {
    fala: Option<(CenaMonte, u8)>,
    duelo: bool,
    partiu: bool,
    afastar: bool,
}

impl Campanha {
    pub(crate) fn fala_monte(&self) -> Option<(CenaMonte, u8)> {
        self.visita_monte.fala
    }
}

// TWNB01/11, 487236. O encontro usa o 172 de índice 6 do MAP da praça.
const PRACA_MONTE: [&str; 2] = [
    "Eu sou o mais poderoso de todos!",
    "Não me considero derrotado por você. Venha à arena e vai ver.",
];

fn texto_monte(cena: CenaMonte, i: u8) -> (u32, &'static str) {
    use CenaMonte::*;
    let falas: &[(u32, &str)] = match cena {
        Megadramon => &[
            (0, "Que medo! Estou tremendo até os ossos."),
            (172, "..."),
            (0, "Por que ele não me ataca?"),
            (172, "..."),
            (0, "Não precisamos lutar?"),
            (0, "[X] Seguir viagem      [C] Testar nossas habilidades"),
            (0, "Vamos, {parceiro}!"),
            (172, "..."),
            (0, "Será que vencemos?"),
            (0, ""), // 615434. Recuo, não há outra fala na recusa.
        ],
        Airdramon => &[
            (131, "Encontrei você, {jogador}!"),
            (0, "Uma emboscada!"),
            (131, "Minha missão é derrotar você."),
            (0, "Esses olhos... Alguém está controlando a mente dele!"),
            (131, "Não importa como... preciso derrotá-lo..."),
            (0, "O que está dizendo? Vamos cuidar de você!"),
        ],
        Recuperacao => &[
            (117, "Acho que está tudo bem agora."),
            (0, "Que alívio."),
            (117, "Precisamos derrotar o chefe o quanto antes."),
            (0, "Eu sei..."),
        ],
        Devimon => &[
            (130, "Ha, ha, ha!"),
            (0, "Você!"),
            (130, "Vai perder!"),
            (
                130,
                "Não acredito que ele conseguiu controlar a minha mente.",
            ),
            (
                130,
                "Ele é forte. Será que você pode derrotá-lo? Por que vai enfrentá-lo?",
            ),
            (0, "Pela ilha. Está na hora de resolver isso."),
            (
                130,
                "Não queremos um ditador. Você é nossa única esperança!",
            ),
        ],
        MetalGreymon => &[
            (136, "Enfim chegaram."),
            (0, "Você é o chefe?"),
            (136, "Sinto muito, não sou. Sou MetalGreymon!"),
            (0, "Depois eu resolvo isso com você! Saia da frente!"),
            (136, "Não vou sair. Você não vai passar."),
            (0, "Preciso poupar energia. Essa luta não vai ajudar."),
            (136, "Aí vou eu!"),
            (136, "Hã? Onde estou?"),
            (0, "Você voltou a si!"),
            (136, "Acho que sim..."),
            (
                136,
                "Talvez a gente se encontre de novo se você vencer. Até lá!",
            ),
        ],
        Praca => return (172, PRACA_MONTE[i as usize]),
    };
    falas[i as usize]
}

fn movimento_monte(
    j: &crate::jogo::Jogo,
    c: CenaMonte,
    i: u8,
    entrada: bool,
) -> Option<MovimentoMonte> {
    let fim = duracao_monte(j, c, i, entrada);
    (fim > 0.).then_some(MovimentoMonte {
        q: 0.,
        fim,
        entrada,
    })
}
pub(crate) fn quadro_monte(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa || j.f.campanha.local != Some(area) {
        return None;
    }
    let (c, i) = j.f.campanha.fala_monte()?;
    Some(plano_monte(j, c, i, t, p))
}
fn pagina_monte(j: &mut crate::jogo::Jogo, c: CenaMonte, i: u8) {
    let (id, msg) = texto_monte(c, i);
    let autor = if id == 0 {
        j.f.jogador.clone()
    } else {
        j.nome(id).to_owned()
    };
    let texto = msg
        .replace("{jogador}", &j.f.jogador)
        .replace("{parceiro}", &j.f.parceiro);
    j.f.campanha.visita_monte.fala = Some((c, i));
    j.dizer(&autor, &texto);
    j.pc.cena_monte = movimento_monte(j, c, i, true);
}

fn abrir_monte(j: &mut crate::jogo::Jogo, c: CenaMonte) -> bool {
    if j.f.campanha.mais_falas()
        || j.f.campanha.fala_monte().is_some()
        || j.f.campanha.visita_monte.duelo
    {
        return false;
    }
    j.pc.origem_monte = None;
    j.pc.resposta = None;
    pagina_monte(j, c, 0);
    true
}

pub(crate) fn falar_praca_monte(j: &mut crate::jogo::Jogo, a: usize, id: u32) -> bool {
    (a, id) == (180, 172)
        && j.f.campanha.local == Some(a)
        && j.f.campanha.flag(254)
        && abrir_monte(j, CenaMonte::Praca)
}

fn disparar_monte(j: &mut crate::jogo::Jogo, a: usize, cel: u8, portal: bool) -> bool {
    use CenaMonte::*;
    let c = &mut j.f.campanha;
    if c.local != Some(a) || c.visita_monte.fala.is_some() || c.visita_monte.duelo || c.mais_falas()
    {
        return false;
    }
    if a == 204 {
        // 168/57 é lida na variante da cidade, antes e depois do passo.
        // O próprio evento retira 354 e só a restaura depois do socorro.
        if cel != 57 || !c.flag(205) || !c.flag(354) || c.flag(88) {
            return false;
        }
        c.flags.retain(|&f| f != 354);
        return abrir_monte(j, Airdramon);
    }
    if a == 206 && c.etapa(355) == 1 {
        c.mudar(355, 2);
        return abrir_monte(j, Recuperacao);
    }
    if !matches!(a, 247 | 254 | 222) || c.flag(flag_monte(a)) {
        return false;
    }
    // A saída de 247 e a de 222 ainda protegem uma ficha antiga que
    // tenha ultrapassado a faixa 53. Em 254 é permitido seguir direto.
    let defesa = portal && a != 254;
    if cel != 53 && !defesa {
        c.visita_monte.afastar = false;
        return false;
    }
    if c.visita_monte.afastar && !defesa {
        return false;
    }
    let cena = match a {
        247 => Devimon,
        254 => Megadramon,
        _ => MetalGreymon,
    };
    abrir_monte(j, cena)
}

fn encerrar_monte(j: &mut crate::jogo::Jogo) {
    j.pc.cena_monte = None;
    j.pc.origem_monte = None;
    j.f.campanha.visita_monte.fala = None;
    j.modo = crate::jogo::Modo::Atlas;
}
fn desafiar_monte(j: &mut crate::jogo::Jogo, a: usize) {
    let n = chefe_monte(a).unwrap();
    let mut atores = Vec::new();
    n.pos.inserir(&mut atores, false, Some(n.ficha));
    let c = &mut j.f.campanha;
    c.visita_monte.fala = None;
    c.visita_monte.duelo = true;
    c.mudar(flag_monte(a), 3);
    j.pc.cena_monte = None;
    j.modo = crate::jogo::Modo::Atlas;
    j.desafiar(atores[0], a);
}

pub(crate) fn retorno_monte(j: &mut crate::jogo::Jogo, a: usize) {
    let c = &mut j.f.campanha;
    if c.local != Some(a) || !std::mem::take(&mut c.visita_monte.duelo) {
        return;
    }
    let f = flag_monte(a);
    let venceu = c.etapa(f) == 4;
    c.mudar(f, 0);
    if venceu {
        use CenaMonte::*;
        let (cena, i) = match a {
            204 => (Airdramon, 4),
            247 => (Devimon, 3),
            254 => (Megadramon, 7),
            222 => (MetalGreymon, 7),
            _ => unreachable!(),
        };
        pagina_monte(j, cena, i);
    } else {
        c.visita_monte.afastar = true;
        j.pc.origem_monte = None;
    }
}

fn avancar_pagina_monte(j: &mut crate::jogo::Jogo, c: CenaMonte, i: u8) {
    use CenaMonte::*;
    match (c, i) {
        (Airdramon, 3) => desafiar_monte(j, 204),
        (Airdramon, 5) | (Devimon, 6) | (MetalGreymon, 10) => {
            let area = match c {
                Airdramon => 204,
                Devimon => 247,
                _ => 222,
            };
            j.f.campanha.fechar_guarda(area);
            encerrar_monte(j);
        }
        (Recuperacao, 3) => {
            j.f.campanha.mudar(355, 0);
            j.f.campanha.embarque = Some((204, 2));
            encerrar_monte(j);
        }
        (Devimon, 2) => desafiar_monte(j, 247),
        (MetalGreymon, 6) => desafiar_monte(j, 222),
        (Megadramon, 6) => desafiar_monte(j, 254),
        (Megadramon, 7) => {
            // 615382, 0B48 retira o ator antes da última fala.
            j.f.campanha.visita_monte.partiu = true;
            pagina_monte(j, c, 8);
        }
        (Megadramon, 8) | (Praca, 1) => encerrar_monte(j),
        _ => pagina_monte(j, c, i + 1),
    }
}

pub(crate) fn animar_monte(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    use CenaMonte::*;
    let Some((c, i)) = j.f.campanha.fala_monte() else {
        return false;
    };
    let dt = dt.max(0.);
    if let Some(mut m) = j.pc.cena_monte {
        let ate = (m.q + dt * 20.).min(m.fim);
        if ate > m.q {
            sons_monte(j, c, i, m, ate, &mut |slot| s.efeito(slot));
            if (c, i) == (Airdramon, 0) && m.entrada && m.q < 60. && ate >= 60. {
                // 479186 no DG.SCN. 001E 0AC8 C869 usa o máximo,
                // trunca a fração e preserva pelo menos 1 PV.
                j.f.pv = (j.f.pv - j.f.max * 10 / 100).max(1);
            }
        }
        if ate < m.fim {
            m.q = ate;
            j.pc.cena_monte = Some(m);
        } else {
            j.pc.cena_monte = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
                if (c, i) == (Megadramon, 9) {
                    j.pc.retomada_canion = Some((254, recuo_monte(), None));
                    j.f.campanha.visita_monte.afastar = true;
                    encerrar_monte(j);
                }
            } else {
                avancar_pagina_monte(j, c, i);
            }
        }
        return true;
    }

    let de = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt;
    sons_fala_monte(j, c, i, de, j.pc.tempo_fala * 20., &mut |slot| {
        s.efeito(slot)
    });
    let escolha = (c, i) == (Megadramon, 5);
    if k.nova(OK | CLICK | VOLTAR) || (escolha && k.nova(COMPARAR)) {
        s.efeito(1);
        if escolha && !k.nova(COMPARAR) {
            pagina_monte(j, Megadramon, 9);
            return true;
        }
        if (c, i) == (Megadramon, 8) {
            // 615418. A flag e os três pontos precedem os 15 ciclos
            // de retorno de câmera, não fazem parte do prêmio da luta.
            j.f.campanha.marcar(254);
        }
        j.pc.cena_monte = movimento_monte(j, c, i, false);
        if j.pc.cena_monte.is_none() {
            avancar_pagina_monte(j, c, i);
        }
    }
    true
}

#[cfg(test)]
mod testes_monte {
    use super::CenaMonte::*;
    use super::*;
    use crate::janela::{Teclas, COMPARAR, OK};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    fn jogo() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.modo = Modo::Atlas;
        j.f.original = true;
        j.f.amigo = 9;
        j.preparar(true);
        j
    }
    fn avancar(j: &mut Jogo, s: &mut Som, k: u32, dt: f32) {
        assert!(animar_monte(
            j,
            Teclas {
                novas: k,
                pressionadas: k,
                ..Default::default()
            },
            dt,
            s
        ));
    }
    fn esperar(j: &mut Jogo, s: &mut Som) {
        for _ in 0..3 {
            let Some(m) = j.pc.cena_monte else {
                return;
            };
            avancar(j, s, OK, (m.fim + 1.) / 20.);
        }
        assert!(j.pc.cena_monte.is_none());
    }
    fn fala(j: &mut Jogo, s: &mut Som, c: CenaMonte, i: u8) {
        esperar(j, s);
        assert_eq!(j.f.campanha.fala_monte(), Some((c, i)));
        avancar(j, s, OK, 0.05);
        esperar(j, s);
    }
    fn encontro_mega(j: &mut Jogo, s: &mut Som) {
        j.f.campanha.campo(254, 53, 1);
        assert!(cena_monte(j, 254, 53, false));
        j.pc.origem_monte = Some(((394., 191.), (426., 191.)));
        for i in 0..=4 {
            fala(j, s, Megadramon, i);
        }
        assert_eq!(j.f.campanha.fala_monte(), Some((Megadramon, 5)));
        assert!(j.luta.is_none());
    }
    #[test]
    fn megadramon_recusa_deixa_passar_e_permite_tentar_de_novo() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        j.f.campanha.campo(254, 0, 1);
        assert!(!cena_monte(&mut j, 254, 0, true));
        encontro_mega(&mut j, &mut s);
        avancar(&mut j, &mut s, OK, 0.05);
        assert_eq!(j.f.campanha.fala_monte(), Some((Megadramon, 9)));
        assert!(j.pc.retomada_canion.is_none());
        esperar(&mut j, &mut s);
        assert_eq!(
            j.pc.retomada_canion.take(),
            Some((254, recuo_monte(), None))
        );
        assert!(!j.f.campanha.guarda_monte(254, 222));
        assert!(j.luta.is_none() && !j.f.campanha.flag(254));
        assert!(!cena_monte(&mut j, 254, 53, false));
        assert!(!cena_monte(&mut j, 254, 0, false));
        encontro_mega(&mut j, &mut s);
        avancar(&mut j, &mut s, COMPARAR, 0.05);
        fala(&mut j, &mut s, Megadramon, 6);
        assert_eq!(j.luta.take().unwrap().ativo().id, 172);
        retorno_monte(&mut j, 254);
        assert!(j.f.campanha.fala_monte().is_none());
        assert!(!j.f.campanha.flag(254));
        assert!(j.f.campanha.vitoria(254, 172).is_none());
    }

    #[test]
    fn megadramon_credito_apos_a_oitava_e_retorno_da_praca() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        let antes = j.f.campanha.prosperidade();
        assert!(!falar_praca_monte(&mut j, 180, 172));
        encontro_mega(&mut j, &mut s);
        avancar(&mut j, &mut s, COMPARAR, 0.05);
        fala(&mut j, &mut s, Megadramon, 6);
        assert!(j.luta.take().is_some());
        assert!(j.f.campanha.vitoria(254, 172).is_some());
        assert!(j.f.campanha.vitoria(254, 172).is_none());
        assert!(!j.f.campanha.flag(254));
        retorno_monte(&mut j, 254);
        let mut ns = j.elenco.em(254, 8);
        j.f.campanha.povoar_hora(254, 8, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [172]);
        fala(&mut j, &mut s, Megadramon, 7);
        assert_eq!(j.f.campanha.fala_monte(), Some((Megadramon, 8)));
        let mut ns = j.elenco.em(254, 8);
        j.f.campanha.povoar_hora(254, 8, &mut ns);
        assert!(ns.is_empty());
        assert_eq!(j.f.campanha.prosperidade(), antes);
        avancar(&mut j, &mut s, OK, 0.);
        assert_eq!(j.f.campanha.prosperidade(), antes + 3);
        assert_eq!(j.pc.cena_monte.unwrap().fim, 15.);
        esperar(&mut j, &mut s);
        assert!(j.f.campanha.recrutou(54));
        assert!(!cena_monte(&mut j, 254, 53, true));
        let mut ns = j.elenco.em(254, 8);
        j.f.campanha.povoar_hora(254, 8, &mut ns);
        assert!(ns.is_empty());
        // MAPHEAD 10538. Nunca ocupar mais de três vagas.
        j.f.campanha.campo(180, 0, 1);
        let mut ns = j.elenco.em(180, 8);
        j.f.campanha.povoar_hora(180, 8, &mut ns);
        let morador = ns.iter().find(|n| n.id == 172).unwrap();
        assert_eq!(morador.p, (360.054, 551.507));
        assert!(!morador.combate && ns.len() <= 3);
        assert!(falar_praca_monte(&mut j, 180, 172));
        fala(&mut j, &mut s, Praca, 0);
        assert!(j.fala.contains("arena"));
        fala(&mut j, &mut s, Praca, 1);
        j.f.campanha = serde_json::from_slice(&serde_json::to_vec(&j.f.campanha).unwrap()).unwrap();
        let mut ns = j.elenco.em(254, 8);
        j.f.campanha.povoar_hora(254, 8, &mut ns);
        assert_eq!(ns.len(), 5);
        assert!(ns.iter().all(|n| n.combate && n.id != 172));
        assert_eq!(j.f.campanha.prosperidade(), antes + 3);
    }

    #[test]
    fn faixa_airdramon_da_casa_antiga_e_reformada() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = crate::ilha::Ilha::nova(&dir);
        let origem = ilha.area(204).unwrap().spawn(2).unwrap();
        let mut j = jogo();
        j.f.campanha.campo(204, 0, 1);
        j.f.campanha.marcar(205);
        assert!(!cena_monte(&mut j, 204, 57, false));
        j.f.campanha.marcar(354);
        let base = j.f.campanha.clone();
        for area in 168..=179 {
            let a = ilha.area(area).unwrap();
            let reformada = area >= 174;
            assert_eq!(a.celula(origem.0, origem.1) == 57, reformada);
            let mut n = 0;
            for v in 0..100 {
                for u in 0..100 {
                    let p = a.projetar(u as f32 + 0.5, v as f32 + 0.5);
                    let k = a.celula(p.0, p.1);
                    let dentro = if reformada {
                        (51..=57).contains(&u) && (61..=62).contains(&v)
                    } else {
                        ((54..=55).contains(&u) && (60..=62).contains(&v))
                            || (v == 63 && matches!(u, 46 | 47 | 54 | 55))
                            || ((46..=55).contains(&u) && (64..=65).contains(&v))
                    };
                    assert_eq!(k == 57, dentro, "{area} {u},{v}");
                    n += usize::from(dentro);
                }
            }
            assert_eq!(n, if reformada { 14 } else { 30 });
            let (inicio, fim) = if reformada { (61., 63.) } else { (64., 66.) };
            for (linha, entra) in [
                (inicio - 0.02, false),
                (inicio + 0.02, true),
                (fim - 0.02, true),
                (fim + 0.02, false),
            ] {
                j.f.campanha = base.clone();
                let (x, y) = a.projetar(52.5, linha);
                assert_eq!(cena_monte(&mut j, 204, a.celula(x, y), false), entra);
                if entra {
                    assert_eq!(j.f.campanha.fala_monte(), Some((Airdramon, 0)));
                    assert!(!j.f.campanha.flag(354));
                    encerrar_monte(&mut j);
                }
            }
        }
    }

    #[test]
    fn airdramon_atinge_no_ciclo_sessenta_e_somente_a_vitoria_abre_a_cachoeira() {
        for (vida, depois) in [(120, 21), (19, 1)] {
            let mut j = jogo();
            let mut s = Som::silencioso();
            j.f.max = 999;
            j.f.pv = vida;
            j.f.campanha.campo(204, 0, 1);
            j.f.campanha.marcar(205);
            j.f.campanha.marcar(354);
            assert!(cena_monte(&mut j, 204, 57, false));
            assert!(!j.f.campanha.passagem_monte(Some((71., 16.))));
            avancar(&mut j, &mut s, OK, 2.95);
            assert_eq!(j.f.pv, vida);
            avancar(&mut j, &mut s, OK, 0.05);
            assert_eq!(j.f.pv, depois);
            esperar(&mut j, &mut s);
            assert_eq!(j.f.pv, depois);
            for i in 0..=3 {
                fala(&mut j, &mut s, Airdramon, i);
            }
            assert_eq!(j.luta.take().unwrap().ativo().id, 131);
            if vida == 19 {
                retorno_monte(&mut j, 204);
                assert!(!j.f.campanha.flag(88));
                assert_eq!(j.f.campanha.travessia(), None);
                assert!(!cena_monte(&mut j, 204, 57, false));
                continue;
            }
            assert!(j.f.campanha.vitoria(204, 131).is_some());
            retorno_monte(&mut j, 204);
            fala(&mut j, &mut s, Airdramon, 4);
            assert!(!j.f.campanha.flag(88));
            assert_eq!(j.f.campanha.travessia(), None);
            fala(&mut j, &mut s, Airdramon, 5);
            assert!(j.f.campanha.passagem_monte(Some((71., 16.))));
            assert_eq!(j.f.campanha.travessia(), Some((206, 1)));
            assert!([354, 355, 88].iter().all(|&f| j.f.campanha.flag(f)));
            j.f.campanha.campo(206, 0, 1);
            assert!(cena_monte(&mut j, 206, 0, false));
            for i in 0..=3 {
                fala(&mut j, &mut s, Recuperacao, i);
            }
            assert_eq!(j.f.campanha.travessia(), Some((204, 2)));
            j.f.campanha.campo(204, 0, 1);
            assert!(!cena_monte(&mut j, 204, 57, false));
            j.f.campanha.campo(205, 0, 1);
            j.f.campanha.campo(206, 0, 1);
            assert!(!cena_monte(&mut j, 206, 0, false));
        }
    }
    #[test]
    fn guardas_exigem_fim_da_despedida_e_nao_recebem_pontos_antes_do_desfecho() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        for (a, ator, cena, antes, fim, destino) in [
            (247, 130, Devimon, 2, 6, 248),
            (222, 136, MetalGreymon, 6, 10, 225),
        ] {
            j.f.campanha.campo(a, 0, 1);
            assert!(!cena_monte(&mut j, a, 0, false));
            assert!(cena_monte(&mut j, a, 53, false));
            for i in 0..=antes {
                fala(&mut j, &mut s, cena, i);
            }
            assert_eq!(j.luta.take().unwrap().ativo().id, ator);
            assert!(j.f.campanha.vitoria(a, ator).is_some());
            assert!(j.f.campanha.guarda_monte(a, destino));
            retorno_monte(&mut j, a);
            for i in antes + 1..fim {
                fala(&mut j, &mut s, cena, i);
            }
            avancar(&mut j, &mut s, OK, 0.);
            assert!(j.f.campanha.guarda_monte(a, destino));
            esperar(&mut j, &mut s);
            assert!(!j.f.campanha.guarda_monte(a, destino));
            let mut ns = j.elenco.em(a, 8);
            j.f.campanha.povoar_hora(a, 8, &mut ns);
            assert!(ns.is_empty());
            assert_eq!(j.f.campanha.prosperidade(), 0);
            assert!(!cena_monte(&mut j, a, 53, true));
        }
        assert!(!j.f.campanha.recrutou(54)); // 254/51 permite seguir direto.
    }
}
