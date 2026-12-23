// MIHA06 (234). As faixas 51 e 52 disparam no piso. Só a 51 tem
// a descoberta inicial. Os dois retornos exigem ler o jornal na praça.
impl Campanha {
    pub(crate) fn fala_vademon(&self) -> Option<u8> {
        self.visita_bosque.vademon
    }

    fn iniciar_vademon(&mut self, cel: u8) -> bool {
        if self.fala_vademon().is_some()
            || self.visita_bosque.proxima_vademon.is_some()
            || self.flag(228)
            || !matches!(cel, 51 | 52)
        {
            return false;
        }
        let (de, ate) = if cel == 51 && !self.flag(118) {
            (0, 1)
        } else if !self.flag(154) && self.flag(152) && !self.flag(153) {
            (2, 2)
        } else if self.flag(153) {
            (3, 21)
        } else {
            return false;
        };
        self.visita_bosque.proxima_vademon = Some(de as u8);
        self.trecho(&encontro(234, 150).unwrap().falas[de..=ate]);
        true
    }

    fn fechar_vademon(&mut self) {
        match self.fala_vademon() {
            Some(1) => {
                self.marcar(118);
            } // 594462
            Some(2) => {
                self.marcar(154);
            } // 594618
            Some(21) => {
                self.marcar(228);
            } // 595510, antes da câmera
            _ => {}
        }
    }

    fn continuar_vademon(&mut self, exibindo: bool) {
        if !exibindo {
            self.fechar_vademon();
        }
        let v = &mut self.visita_bosque;
        v.vademon = if exibindo {
            v.proxima_vademon.take()
        } else {
            None
        };
        v.proxima_vademon = match v.vademon {
            Some(i @ (0 | 3..=20)) => Some(i + 1),
            _ => None,
        };
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoVademon {
    pub(crate) q: f32,
    pub(crate) entrada: bool,
    pub(crate) fim: f32,
}

fn movimento_vademon(j: &crate::jogo::Jogo, i: u8, entrada: bool) -> Option<MovimentoVademon> {
    let fim = duracao_vademon(j, i, entrada);
    (fim > 0.).then_some(MovimentoVademon {
        q: 0.,
        entrada,
        fim,
    })
}

pub(crate) fn abrir_plano_vademon(j: &mut crate::jogo::Jogo) {
    let Some(i) = j.f.campanha.fala_vademon() else {
        return;
    };
    j.pc.tempo_fala = 0.;
    j.pc.cena_vademon = movimento_vademon(j, i, true);
}

fn avancar_vademon(j: &mut crate::jogo::Jogo, i: u8) {
    let tempo = j.pc.tempo_fala;
    if crate::original::continuacao(j) {
        // #16 em 594724 e #19 em 595168 não reiniciam com o texto.
        if matches!(i, 5 | 15 | 16) {
            j.pc.tempo_fala = tempo;
        }
        return;
    }
    // FD52, FC4E projetados pela matriz de MIHA06. O primeiro encontro
    // não desloca a dupla. No segundo só o treinador recebe nova posição.
    match i {
        2 => {
            j.pc.retomada_canion =
                Some((234, (381.979, 337.229), j.pc.origem_vademon.map(|(_, p)| p)))
        }
        21 => j.pc.retomada_canion = Some((234, (189.063, 317.839), Some((143.314, 329.567)))),
        _ => {}
    }
    j.pc.origem_vademon = None;
    j.pc.cena_vademon = None;
    j.modo = crate::jogo::Modo::Atlas;
}

pub(crate) fn animar_vademon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    if let EventoBosque::Jornal(i) = j.pc.bosque {
        if j.pc.tempo_fala < 0. {
            // DG.SCN 702478, orientação FD e cinco ciclos antes da notícia.
            j.pc.tempo_fala = (j.pc.tempo_fala + dt.max(0.)).min(0.);
            if j.pc.tempo_fala >= -0.00001 {
                j.pc.tempo_fala = 0.;
                if i == 8 {
                    j.f.campanha.ler_edicao(i);
                }
            }
            return true;
        }
    }
    if matches!(
        j.pc.bosque,
        EventoBosque::Jornal(_) | EventoBosque::JornalEscolha(_)
    ) {
        // O controlador genérico toca o som de avanço quando recebe true.
        // Aguardar a leitura em silêncio.
        use crate::janela::{BAIXO, CIMA, DIR, ESQ};
        return !k.nova(OK | CLICK | COMPARAR | VOLTAR | BAIXO | CIMA | DIR | ESQ);
    }
    let Some(i) = j.f.campanha.fala_vademon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_vademon {
        if m.q == 0. && m.entrada {
            m.fim = duracao_vademon(j, i, true);
        }
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        sons_vademon(j, i, m, ate, &mut |slot| s.efeito(slot));
        if ate >= m.fim {
            j.pc.cena_vademon = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
            } else {
                avancar_vademon(j, i);
            }
        } else {
            m.q = ate;
            j.pc.cena_vademon = Some(m);
        }
        return true;
    }

    let antes = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_vademon(j, i, antes, j.pc.tempo_fala * 20., &mut |slot| {
        s.efeito(slot)
    });
    if k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        s.efeito(1);
        if i == 21 {
            j.f.campanha.fechar_vademon();
        }
        j.pc.cena_vademon = movimento_vademon(j, i, false);
        if j.pc.cena_vademon.is_none() {
            avancar_vademon(j, i);
        }
    }
    true
}

pub(crate) fn quadro_vademon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || area != 234 || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    Some(plano_vademon(j, j.f.campanha.fala_vademon()?, t, p))
}

// Jornal 208/82, chamado a partir da praça 180/82. As opções têm a
// ordem gravada em DG.SCN. Não há ligação circular da 8 para a 1.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OpcaoJornal {
    Voltar,
    Avancar,
    Parar,
}

impl OpcaoJornal {
    fn texto(self) -> &'static str {
        match self {
            Self::Voltar => "Voltar",
            Self::Avancar => "Avançar",
            Self::Parar => "Parar",
        }
    }
}

fn opcoes_jornal(i: usize) -> &'static [OpcaoJornal] {
    use OpcaoJornal::*;
    match i {
        1 => &[Avancar, Parar],
        8 => &[Voltar, Parar],
        _ => &[Voltar, Avancar, Parar],
    }
}

fn centro_jornal(n: usize, total: usize) -> i32 {
    640 + (2 * n as i32 - total as i32 + 1) * 126
}

fn proxima_edicao(c: &Campanha, i: usize) -> usize {
    // Os saltos das páginas 1, 2 e 3 têm listas próprias (706202,
    // 705840, 705352). Sem uma edição mais recente, reler a atual.
    let opcoes: &[usize] = match i {
        1 => &[2, 3],
        2 => &[3],
        3 => &[4, 8],
        4 => &[5],
        5 => &[6, 7, 8],
        6 => &[7, 8],
        7 => &[8],
        _ => &[],
    };
    opcoes
        .iter()
        .copied()
        .find(|&n| c.disponivel(n))
        .unwrap_or(i)
}

fn avancar_jornal(j: &mut crate::jogo::Jogo, i: usize, k: crate::janela::Teclas) -> bool {
    use crate::janela::{BAIXO, CIMA, CLICK, COMPARAR, DIR, ESQ, OK, VOLTAR};
    use EventoBosque::*;
    use OpcaoJornal::*;
    if j.pc.tempo_fala < 0. {
        return true;
    }
    let anterior = k.nova(ESQ | CIMA);
    let proxima = k.nova(DIR | BAIXO);
    let fechar = k.nova(COMPARAR | VOLTAR);
    let clique = k.nova(CLICK);
    if !k.nova(OK) && !clique && !anterior && !proxima && !fechar {
        return true;
    }
    let opcoes = opcoes_jornal(i);
    let opcao = if matches!(j.pc.bosque, JornalEscolha(_)) {
        if fechar {
            Parar
        } else if clique {
            let (x, y) = k.mouse;
            let Some(n) = (0..opcoes.len()).find(|&n| {
                (537..588).contains(&y) && (x - centro_jornal(n, opcoes.len())).abs() < 113
            }) else {
                return true;
            };
            opcoes[n]
        } else if anterior || proxima {
            let passo = if anterior { opcoes.len() - 1 } else { 1 };
            j.escolha = (j.escolha + passo) % opcoes.len();
            return true;
        } else {
            opcoes[j.escolha.min(opcoes.len() - 1)]
        }
    } else {
        // 705778, 703802 e 703330 só após a leitura. No PC os atalhos
        // para navegar ou fechar diretamente também terminam a leitura.
        if i != 8 {
            j.f.campanha.ler_edicao(i);
        }
        let (x, y) = k.mouse;
        let rodape = clique && (527..600).contains(&y);
        if fechar || (i == 1 && proxima_edicao(&j.f.campanha, i) == 1) {
            Parar
        } else if anterior || (rodape && (242..454).contains(&x) && i > 1) {
            Voltar
        } else if proxima || (rodape && (673..835).contains(&x) && i < 8) {
            Avancar
        } else {
            j.escolha = 0;
            j.pc.bosque = JornalEscolha(i);
            return true;
        }
    };
    let destino = match opcao {
        Voltar => (1..i)
            .rev()
            .find(|&n| j.f.campanha.disponivel(n))
            .unwrap_or(i),
        Avancar => proxima_edicao(&j.f.campanha, i),
        Parar => {
            j.escolha = 0;
            j.pc.bosque = Fora;
            j.modo = crate::jogo::Modo::Atlas;
            return true;
        }
    };
    abrir_jornal(j, destino, false);
    true
}

#[cfg(test)]
mod testes_vademon {
    use super::*;
    use crate::janela::{Teclas, COMPARAR, DIR, ESQ, OK};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    use EventoBosque::{Jornal, JornalEscolha};

    fn jogo_vademon() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 5;
        j.modo = Modo::Atlas;
        j
    }

    fn tecla(novas: u32) -> Teclas {
        Teclas {
            novas,
            ..Default::default()
        }
    }

    #[test]
    fn duas_faixas_em_miha06_sem_repetir_ou_antecipar_morador() {
        let e = encontro(234, 150).unwrap();
        assert_eq!(e.falas.len(), 22);
        for cel in [51, 52] {
            let mut c = Campanha::default();
            c.campo(234, 52, 1);
            assert!(!c.iniciar_vademon(52));
            c.campo(234, 51, 1);
            assert!(c.iniciar_vademon(51));
            assert!(!c.iniciar_vademon(51));
            for i in 0..=1 {
                let f = e.falas.get(i).unwrap();
                assert_eq!(c.proxima_fala(), Some((f.ator, f.texto.clone())));
                assert_eq!(c.fala_vademon(), Some(i as u8));
                assert!(!c.flag(118));
            }
            assert!(c.proxima_fala().is_none());
            assert!(c.flag(118));
            assert!(!c.iniciar_vademon(cel));
            c.ler_edicao(2);
            c.campo(234, cel, 1);
            assert!(c.iniciar_vademon(cel));
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_vademon(), Some(2));
            assert!(!c.flag(154));
            assert!(c.proxima_fala().is_none());
            assert!(c.flag(154));
            assert!(!c.iniciar_vademon(cel));
            c.ler_edicao(8);
            assert!(!c.iniciar_vademon(0));
            assert!(c.iniciar_vademon(cel));
            for i in 3..=21 {
                let f = e.falas.get(i).unwrap();
                assert_eq!(c.proxima_fala(), Some((f.ator, f.texto.clone())));
                assert_eq!(c.fala_vademon(), Some(i as u8));
                assert!(!c.flag(228));
                assert_eq!(c.prosperidade(), 0);
            }
            assert!(c.proxima_fala().is_none());
            assert_eq!(c.prosperidade(), 3);
            assert!(c.flag(228));
            let mut volta: Campanha =
                serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
            assert_eq!(volta.fala_vademon(), None);
            assert!(!volta.iniciar_vademon(51) && !volta.iniciar_vademon(52));
        }
    }

    #[test]
    fn jornal_distingue_abrir_e_concluir_e_respeita_as_extremidades() {
        let mut j = jogo_vademon();
        let mut s = Som::silencioso();
        j.f.campanha.campo(180, 82, 1);
        j.f.campanha.marcar(235);
        j.f.campanha.marcar(118);
        assert!(cena_bosque(&mut j, 180, 82, true));
        assert!(matches!(j.pc.bosque, Jornal(2)));
        assert!(animar_vademon(&mut j, tecla(OK), 0.25, &mut s));
        assert!(!j.f.campanha.flag(152));
        assert!(avancar_bosque(&mut j, tecla(OK)));
        assert!(j.f.campanha.flag(152));
        assert!(matches!(j.pc.bosque, JornalEscolha(2)));
        assert!(avancar_bosque(&mut j, tecla(OK)));
        assert!(matches!(j.pc.bosque, Jornal(1)));
        assert!(avancar_bosque(&mut j, tecla(ESQ)));
        assert!(matches!(j.pc.bosque, Jornal(1)));
        assert!(avancar_bosque(&mut j, tecla(DIR)));
        assert!(matches!(j.pc.bosque, Jornal(2)));
        assert!(avancar_bosque(&mut j, tecla(DIR)));
        assert!(matches!(j.pc.bosque, Jornal(2)));
        assert!(avancar_bosque(&mut j, tecla(COMPARAR)));
        assert_eq!(j.modo, Modo::Atlas);
        for e in &dados().encontros {
            if e.flag != 228 {
                j.f.campanha.marcar(e.flag);
            }
        }
        j.f.campanha.marcar(154);
        assert!(cena_bosque(&mut j, 180, 82, true));
        assert!(matches!(j.pc.bosque, Jornal(8)));
        assert!(animar_vademon(&mut j, tecla(0), 0.20, &mut s));
        assert!(!j.f.campanha.flag(153));
        assert!(animar_vademon(&mut j, tecla(0), 0.05, &mut s));
        assert!(j.f.campanha.flag(153));
        assert!(avancar_bosque(&mut j, tecla(DIR)));
        assert!(matches!(j.pc.bosque, Jornal(8)));
        assert!(avancar_bosque(&mut j, tecla(OK)));
        assert!(matches!(j.pc.bosque, JornalEscolha(8)));
        assert!(avancar_bosque(&mut j, tecla(DIR)));
        assert!(avancar_bosque(&mut j, tecla(OK)));
        assert_eq!(j.modo, Modo::Atlas);
    }

    #[test]
    fn vademon_anuncio_na_19_e_credito_ao_fechar_21_antes_da_camera() {
        let mut j = jogo_vademon();
        let mut s = Som::silencioso();
        j.f.campanha.campo(234, 52, 1);
        for f in [118, 152, 154, 153] {
            j.f.campanha.marcar(f);
        }
        j.pc.origem_vademon = Some(((381.979, 337.229), (342., 350.)));
        assert!(cena_bosque(&mut j, 234, 52, false));
        for i in 3..=21 {
            assert_eq!(j.f.campanha.fala_vademon(), Some(i));
            assert!(!j.f.campanha.flag(228));
            if j.pc.cena_vademon.is_some() {
                assert!(j.pc.cena_vademon.unwrap().entrada);
                assert!(animar_vademon(&mut j, tecla(OK), 90., &mut s));
            }
            assert!(j.pc.cena_vademon.is_none());
            assert!(animar_vademon(&mut j, tecla(OK), 0.05, &mut s));
            if i == 21 {
                assert!(j.f.campanha.flag(228));
                assert_eq!(j.f.campanha.prosperidade(), 3);
                assert_eq!(j.pc.cena_vademon.unwrap().fim, 10.);
                assert!(animar_vademon(&mut j, tecla(OK), 0.45, &mut s));
                assert_eq!(j.f.campanha.fala_vademon(), Some(21));
                assert_eq!(j.modo, Modo::Conversa);
                assert!(j.pc.retomada_canion.is_none());
            }
            if j.pc.cena_vademon.is_some_and(|m| !m.entrada) {
                assert!(animar_vademon(&mut j, tecla(OK), 90., &mut s));
            }
        }
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.f.campanha.prosperidade(), 3);
        assert_eq!(
            j.pc.retomada_canion,
            Some((234, (189.063, 317.839), Some((143.314, 329.567))))
        );
        assert!(!cena_bosque(&mut j, 234, 51, true));
    }
}
