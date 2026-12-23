// TWNA03/81, /83 e TROP03/51. Os índices do broto são os do DG.SCN,
// na ordem exportada em campanha.json. O índice 16, texto órfão após a
// pergunta, não está nos alvos 099E e 0A0A de nenhuma das duas respostas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaVegiemon {
    Tanemon,
    Planta,
    Broto,
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoVegiemon {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}

impl Campanha {
    pub(crate) fn fala_vegiemon(&self) -> Option<(CenaVegiemon, u8)> {
        self.cena_verde
    }
    fn sair_vegiemon(&mut self) {
        if self.cena_verde.take().is_some() {
            self.falas.clear();
        }
        self.afastar_broto = false;
    }
    fn creditar_vegiemon(&mut self) {
        // 68896..68908. O retorno da câmera vem antes do crédito.
        if self.regado() && self.broto_disponivel() && !self.mais_falas() {
            self.marcar(225);
            self.mudar(225, 0);
        }
    }
    pub(crate) fn acionar_broto(&mut self, celula: u8) -> bool {
        if self.local != Some(14) || celula != 51 {
            self.afastar_broto = false;
            return false;
        }
        if self.afastar_broto
            || self.cena_verde.is_some()
            || self.mais_falas()
            || !self.broto_disponivel()
        {
            return false;
        }
        self.celula = celula;
        self.afastar_broto = true;
        true
    }
}

fn movimento_vegiemon(
    j: &crate::jogo::Jogo,
    cena: CenaVegiemon,
    i: u8,
    entrada: bool,
) -> Option<MovimentoVegiemon> {
    let fim = duracao_vegiemon(j, cena, i, entrada);
    (fim > 0.).then_some(MovimentoVegiemon {
        q: 0.,
        fim,
        entrada,
    })
}

pub(crate) fn quadro_vegiemon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_vegiemon()?;
    if area != (if cena == CenaVegiemon::Broto { 14 } else { 204 }) {
        return None;
    }
    Some(plano_vegiemon(j, cena, i, t, p))
}

// A transição para chuva ocorre imediatamente após a confirmação do
// item. A apresentação do texto aguarda a chuva e o salto do personagem.
fn pagina_vegiemon(j: &mut crate::jogo::Jogo, cena: CenaVegiemon, i: u8) {
    let anterior = j.f.campanha.cena_verde.replace((cena, i));
    let tempo = j.pc.tempo_fala;
    let abriu = crate::original::continuacao(j);
    debug_assert!(abriu);
    if !abriu {
        encerrar_vegiemon(j, cena, i);
        return;
    }
    if let Some((CenaVegiemon::Broto, anterior)) = anterior {
        if matches!(
            (anterior, i),
            (10, 11)
                | (12, 13)
                | (14, 15)
                | (15, 17 | 18)
                | (17 | 18, 19)
                | (19, 20)
                | (21..=23, 22..=24)
        ) {
            j.pc.tempo_fala = tempo;
        }
    }
    j.pc.cena_vegiemon = movimento_vegiemon(j, cena, i, true);
    if cena == CenaVegiemon::Broto && i == 2 && j.pc.cena_vegiemon.is_none() {
        j.f.campanha.marcar(186);
    }
}

pub(crate) fn iniciar_vegiemon(j: &mut crate::jogo::Jogo, p: PontoVerde) {
    if j.f.campanha.cena_verde.is_some() || j.f.campanha.mais_falas() {
        return;
    }
    use CenaVegiemon::*;
    let (cena, i) = match p {
        PontoVerde::Tanemon => {
            let c = &mut j.f.campanha;
            if c.local != Some(204) || !c.recrutou(46) {
                return;
            }
            let i = if !(7..19).contains(&c.hora) {
                5
            } else if c.recrutou(25) || c.prosperidade() < 10 {
                6
            } else {
                0
            };
            let texto = c.ouvir_tanemon();
            c.falas.push_front((44, texto.into()));
            (Tanemon, i)
        }
        PontoVerde::Fruta => {
            let c = &mut j.f.campanha;
            if c.local != Some(204) || !c.planta_madura(j.f.dia_fruta) {
                return;
            }
            c.falas.push_back((0, "Ah, isto é...".into()));
            (Planta, 0)
        }
        PontoVerde::Broto => {
            let c = &mut j.f.campanha;
            if !c.broto_disponivel() || c.celula != 51 {
                return;
            }
            // Se um cartão antigo já recebeu a água, continuar sem gastar
            // uma segunda unidade nem obrigar a esperar outro dia 15.
            let i = if c.regado() {
                c.enfileirar(encontro(14, 147).unwrap(), &[10, 11, 12, 13, 14, 15]);
                10
            } else {
                let indice = if c.flag(186) { 0 } else { 2 };
                if !c.examinar_broto() {
                    return;
                }
                indice
            };
            (Broto, i)
        }
    };
    j.pc.resposta = None;
    j.pc.origem_vegiemon = None;
    j.pc.feira = match (cena, i) {
        (Broto, 10) => crate::feira::Etapa::Legumes,
        (Broto, _) => crate::feira::Etapa::Perguntar,
        _ => crate::feira::Etapa::Fora,
    };
    j.escolha = 0;
    pagina_vegiemon(j, cena, i);
}

fn encerrar_vegiemon(j: &mut crate::jogo::Jogo, cena: CenaVegiemon, i: u8) {
    if cena == CenaVegiemon::Broto {
        if i == 27 {
            j.f.campanha.creditar_vegiemon();
        }
        if let Some((alvo, apoio)) = retomada_vegiemon(i) {
            j.pc.retomada_canion = Some((14, alvo, apoio));
        }
    }
    j.pc.cena_vegiemon = None;
    j.f.campanha.cena_verde = None;
    j.pc.origem_vegiemon = None;
    j.pc.feira = crate::feira::Etapa::Fora;
    j.escolha = 0;
    j.modo = crate::jogo::Modo::Atlas;
}

fn avancar_vegiemon(j: &mut crate::jogo::Jogo, cena: CenaVegiemon, i: u8) {
    use CenaVegiemon::*;
    if cena == Planta && i == 0 {
        // 477156..477282. Dar uma unidade só na tentativa real da mochila.
        let entregue =
            j.f.campanha.planta_madura(j.f.dia_fruta) && crate::bolsa::receber(&mut j.f, 121, 1);
        let (indice, txt) = if entregue {
            (1, "Recebi uma Planta da chuva!")
        } else {
            (2, "Não há espaço na mochila.")
        };
        j.f.campanha.falas.push_back((255, txt.into()));
        pagina_vegiemon(j, cena, indice);
        return;
    }
    if cena == Planta && i == 1 {
        j.f.dia_fruta = j.f.dia;
    }
    if j.f.campanha.mais_falas() {
        let proxima = match (cena, i) {
            (Broto, 1) => 5,
            (Broto, 17) => 19,
            _ => i + 1,
        };
        pagina_vegiemon(j, cena, proxima);
    } else {
        encerrar_vegiemon(j, cena, i);
    }
}

fn oferecer_vegiemon(j: &mut crate::jogo::Jogo, id: Option<u8>) {
    use crate::bolsa;
    let i = match id {
        None => {
            j.f.campanha.enfileirar(encontro(14, 147).unwrap(), &[8]);
            8
        }
        Some(121) if bolsa::quantidade(&j.f, 121) > 0 && j.f.campanha.ofertar_planta(Some(121)) => {
            let retirou = bolsa::mudar(&mut j.f, 121, -1);
            debug_assert!(retirou);
            10
        }
        _ => {
            j.f.campanha.enfileirar(encontro(14, 147).unwrap(), &[9]);
            9
        }
    };
    j.escolha = 0;
    j.pc.feira = if i == 10 {
        crate::feira::Etapa::Legumes
    } else {
        crate::feira::Etapa::Fora
    };
    pagina_vegiemon(j, CenaVegiemon::Broto, i);
}

fn mochila_vegiemon(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas, s: &mut crate::som::Som) {
    use crate::janela::*;
    let v = crate::feira::lista(j);
    if k.nova(COMPARAR | VOLTAR) || v.is_empty() {
        s.efeito(1);
        oferecer_vegiemon(j, None);
        return;
    }
    if k.nova(ESQ | CIMA | DIR | BAIXO) {
        j.escolha = (j.escolha + if k.nova(ESQ | CIMA) { v.len() - 1 } else { 1 }) % v.len();
        s.efeito(0);
    }
    if k.nova(CLICK) {
        let (x, y) = k.mouse;
        let inicio = j.escolha / 6 * 6;
        let n = (v.len() - inicio).min(6);
        let topo = 454 - 55 * n as i32;
        if !(315..965).contains(&x) || !(topo..topo + 55 * n as i32).contains(&y) {
            return;
        }
        let linha = (y - topo) as usize;
        if linha % 55 >= 50 {
            return;
        }
        j.escolha = inicio + linha / 55;
    }
    if k.nova(OK | CLICK) {
        s.efeito(1);
        oferecer_vegiemon(j, Some(v[j.escolha % v.len()]));
    }
}

pub(crate) fn animar_vegiemon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::feira::Etapa;
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    use CenaVegiemon::*;
    let Some((cena, i)) = j.f.campanha.fala_vegiemon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_vegiemon {
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        sons_vegiemon(j, cena, i, m, ate, &mut |som| s.efeito(som));
        if ate >= m.fim {
            j.pc.cena_vegiemon = None;
            if !m.entrada {
                avancar_vegiemon(j, cena, i);
            } else if cena == Broto && i == 2 {
                // 66104. Depois de caminhar e se orientar, antes da fala.
                j.f.campanha.marcar(186);
            }
        } else {
            m.q = ate;
            j.pc.cena_vegiemon = Some(m);
        }
        return true;
    }
    let anterior = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_vegiemon(j, cena, i, anterior, j.pc.tempo_fala * 20., &mut |som| {
        s.efeito(som)
    });
    if j.pc.feira == Etapa::Oferta {
        mochila_vegiemon(j, k, s);
        return true;
    }
    if !k.nova(OK | CLICK | COMPARAR | VOLTAR) {
        return true;
    }
    if cena == Broto && matches!(i, 6 | 15) {
        let sim = if k.nova(CLICK) {
            let (x, y) = k.mouse;
            if !(574..653).contains(&y) || !((156..620).contains(&x) || (660..1124).contains(&x)) {
                return true;
            }
            x < 640
        } else if k.nova(OK) {
            true
        } else if k.nova(COMPARAR) || i == 6 {
            false
        } else {
            // Flag de seleção 49. A segunda escolha não aceita desistir.
            return true;
        };
        if i == 15 {
            s.efeito(1);
            j.pc.feira = Etapa::Fora;
            j.f.campanha.legumes(sim);
            pagina_vegiemon(j, Broto, if sim { 17 } else { 18 });
            return true;
        }
        if sim {
            s.efeito(1);
            j.pc.feira = Etapa::Oferta;
            j.escolha = 0;
            if crate::feira::lista(j).is_empty() {
                j.pc.feira = Etapa::Fora;
                j.f.campanha.ofertar_planta(None);
                pagina_vegiemon(j, Broto, 7);
            } else {
                j.dizer(&j.f.jogador.clone(), "Qual item vou usar?");
            }
            return true;
        }
        j.pc.feira = Etapa::Fora;
    }
    s.efeito(1);
    j.pc.cena_vegiemon = movimento_vegiemon(j, cena, i, false);
    if j.pc.cena_vegiemon.is_none() {
        avancar_vegiemon(j, cena, i);
    }
    true
}

pub(crate) fn opcoes_vegiemon(t: &mut crate::tela::Tela, i: u8) {
    use crate::tela::{INK, LIGHT, MINT, SUN};
    let texto = &encontro(14, 147).unwrap().falas[i as usize].texto;
    for ((x, k), opcao) in [(156, "X"), (660, "C")].into_iter().zip(texto.split(" / ")) {
        t.caixa(x, 578, 464, 79, 15, INK, 180);
        t.caixa(x, 574, 464, 79, 15, 0x36617c, 255);
        t.caixa(x + 2, 576, 460, 75, 13, 0x18344f, 255);
        t.caixa(x + 16, 593, 45, 41, 10, INK, 256);
        t.centro(x + 38, 613, k, 20, SUN);
        t.texto(x + 78, 613, opcao, 21, if k == "X" { LIGHT } else { MINT });
    }
}

#[cfg(test)]
mod testes_roteiro_vegiemon {
    use super::*;
    use crate::{
        bolsa,
        feira::Etapa,
        janela::{Teclas, COMPARAR, DIR, OK, VOLTAR},
        jogo::{Jogo, Modo},
        som::Som,
    };
    use std::path::Path;
    use CenaVegiemon::*;
    fn base() -> Jogo {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 5;
        j.f.dia = 15;
        j.f.bolsa = bolsa::vazia();
        j.f.comida = 0;
        j.f.ordem_itens.clear();
        j.f.jogador = "Diego".into();
        j.modo = Modo::Atlas;
        j.f.campanha.marcar(246);
        j.f.campanha.campo(204, 0, 15);
        j.f.campanha.hora = 8;
        j
    }
    fn quadro(j: &mut Jogo, s: &mut Som, tecla: u32, q: u32) {
        assert!(animar_vegiemon(
            j,
            Teclas {
                novas: tecla,
                ..Default::default()
            },
            q as f32 / 20.,
            s
        ));
    }
    fn esperar(j: &mut Jogo, s: &mut Som) {
        for _ in 0..3 {
            let Some(m) = j.pc.cena_vegiemon else {
                return;
            };
            quadro(j, s, OK, m.fim.ceil() as u32);
        }
        assert!(j.pc.cena_vegiemon.is_none());
    }
    fn broto(j: &mut Jogo, s: &mut Som) {
        let c = &mut j.f.campanha;
        c.campo(14, 51, 15);
        assert!(c.acionar_broto(51));
        let repetindo = c.flag(186);
        iniciar_vegiemon(j, PontoVerde::Broto);
        assert_eq!(j.pc.cena_vegiemon.unwrap().fim, 25.);
        quadro(j, s, OK, 24);
        assert_eq!(j.f.campanha.flag(186), repetindo);
        quadro(j, s, OK, 1);
        assert!(j.f.campanha.flag(186));
        let paginas: &[u8] = if repetindo { &[0, 1, 5] } else { &[2, 3, 4, 5] };
        for &i in paginas {
            assert_eq!(j.f.campanha.fala_vegiemon(), Some((Broto, i)));
            quadro(j, s, OK, 1);
            esperar(j, s);
        }
        assert_eq!(j.f.campanha.fala_vegiemon(), Some((Broto, 6)));
        assert_eq!(j.pc.feira, Etapa::Perguntar);
    }
    #[test]
    fn vegiemon_dia_15_sem_interferir_na_revanche() {
        let mut j = base();
        let mut s = Som::silencioso();
        let c = &mut j.f.campanha;
        for e in dados()
            .encontros
            .iter()
            .filter(|e| !matches!(e.especie, 22 | 25))
        {
            if c.prosperidade() >= 20 {
                break;
            }
            c.marcar(e.flag);
        }
        c.marcar(195);
        c.dia_luta = Some(14);
        iniciar_vegiemon(&mut j, PontoVerde::Tanemon);
        assert!(j.f.campanha.flag(86));
        for i in 0..=4 {
            assert_eq!(j.f.campanha.fala_vegiemon(), Some((Tanemon, i)));
            quadro(&mut j, &mut s, OK, 1);
        }
        assert_eq!(j.modo, Modo::Atlas);
        iniciar_vegiemon(&mut j, PontoVerde::Fruta);
        assert_eq!(j.f.campanha.fala_vegiemon(), Some((Planta, 0)));
        assert_eq!(bolsa::quantidade(&j.f, 121), 0);
        quadro(&mut j, &mut s, OK, 1);
        assert_eq!(j.f.campanha.fala_vegiemon(), Some((Planta, 1)));
        assert_eq!(bolsa::quantidade(&j.f, 121), 1);
        assert_ne!(j.f.dia_fruta, 15);
        quadro(&mut j, &mut s, OK, 1);
        assert_eq!(j.f.dia_fruta, 15);
        assert_eq!(j.modo, Modo::Atlas);
        assert!(j.pc.retomada_canion.is_none());
        let c = &mut j.f.campanha;
        c.campo(95, 0, 15);
        let mut ns = vec![];
        c.povoar_hora(95, 15, &mut ns);
        assert_eq!((ns[0].id, ns[0].pv), (144, 2100));
        assert!(c.convidar_garurumon());
        assert!(c.proxima_fala().is_some());
        assert_eq!(c.fala_garurumon(), Some(7));
        assert_eq!(bolsa::quantidade(&j.f, 121), 1);
    }
    #[test]
    fn vegiemon_recusa_mochila_vazia_cancelamento_e_item_errado() {
        let mut j = base();
        let mut s = Som::silencioso();
        j.f.campanha.campo(14, 51, 15);
        assert!(!j.f.campanha.acionar_broto(51));
        j.f.campanha.marcar(86);
        for i in [6, 7, 8, 9] {
            if i == 8 {
                assert!(bolsa::receber(&mut j.f, 38, 1));
            }
            broto(&mut j, &mut s);
            quadro(&mut j, &mut s, if i == 6 { COMPARAR } else { OK }, 1);
            if i >= 8 {
                assert_eq!(j.pc.feira, Etapa::Oferta);
                quadro(&mut j, &mut s, if i == 8 { VOLTAR } else { OK }, 1);
            }
            assert_eq!(j.f.campanha.fala_vegiemon(), Some((Broto, i)));
            if i != 6 {
                quadro(&mut j, &mut s, OK, 1);
            }
            assert_eq!(j.pc.cena_vegiemon.unwrap().fim, 34.);
            esperar(&mut j, &mut s);
            assert_eq!(j.modo, Modo::Atlas);
            assert_eq!(j.pc.retomada_canion.take().unwrap().0, 14);
            assert_eq!(bolsa::quantidade(&j.f, 38), i32::from(i >= 8));
            assert!(!j.f.campanha.regado() && !j.f.campanha.flag(225));
            assert!(!j.f.campanha.acionar_broto(51));
            assert!(!j.f.campanha.acionar_broto(0));
        }
    }
    #[test]
    fn vegiemon_chuva_escolhas_e_credito_depois_da_camera() {
        for (tecla, resposta) in [(OK, 17), (COMPARAR, 18)] {
            let mut j = base();
            let mut s = Som::silencioso();
            j.f.campanha.marcar(86);
            let antes = j.f.campanha.prosperidade();
            assert!(bolsa::receber(&mut j.f, 0, 1));
            assert!(bolsa::receber(&mut j.f, 121, 2));
            broto(&mut j, &mut s);
            quadro(&mut j, &mut s, OK, 1);
            quadro(&mut j, &mut s, DIR, 1);
            assert_eq!(crate::feira::lista(&j)[j.escolha], 121);
            quadro(&mut j, &mut s, OK, 1);
            assert_eq!(bolsa::quantidade(&j.f, 121), 1);
            assert_eq!(j.pc.cena_vegiemon.unwrap().fim, 384.);
            quadro(&mut j, &mut s, OK, 383);
            assert!(j.pc.cena_vegiemon.is_some());
            quadro(&mut j, &mut s, OK, 1);
            for i in (10..=15).chain([resposta]).chain(19..=27) {
                assert_eq!(j.f.campanha.fala_vegiemon(), Some((Broto, i)));
                assert_eq!(j.f.campanha.prosperidade(), antes);
                if i == 15 {
                    quadro(&mut j, &mut s, VOLTAR, 1);
                    assert_eq!(j.f.campanha.fala_vegiemon(), Some((Broto, 15)));
                }
                quadro(&mut j, &mut s, if i == 15 { tecla } else { OK }, 1);
                if i == 26 {
                    assert_eq!(j.pc.cena_vegiemon.unwrap().fim, 100.);
                }
                if i == 27 {
                    quadro(&mut j, &mut s, OK, 9);
                    assert!(!j.f.campanha.flag(225));
                }
                esperar(&mut j, &mut s);
            }
            assert_eq!(j.f.campanha.prosperidade(), antes + 2);
            assert!(j.f.campanha.flag(225));
            assert_eq!(j.modo, Modo::Atlas);
            assert_eq!(j.pc.retomada_canion.take().unwrap().0, 14);
            assert_eq!(bolsa::quantidade(&j.f, 121), 1);
            assert!(!j.f.campanha.acionar_broto(51));
            assert!(!j.f.campanha.mais_falas());
        }
    }
}
