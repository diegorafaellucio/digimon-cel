//! Retorno à casa de Jijimon. DG.SCN 0/1246, seção 212, eventos 71 a 73.
//! O relógio fica parado, como em outras conversas. A ficha do novo
//! parceiro é publicada uma única vez, ao confirmar ou manter o nome.

pub(crate) use crate::criacao::Cena;
use crate::criacao::OVOS;
use crate::janela::{Teclas, BAIXO, CIMA, CLICK, DIR, ESQ, MENU, OK, VOLTAR};
use crate::jogo::{Jogo, Modo};
use crate::som::Som;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Etapa {
    Saida,
    Fala,
    Ovos,
    Eclosao,
    DecidirNome,
    Nome,
    ConfirmarNome,
    Volta,
}

pub(crate) struct Berco {
    pub(crate) cena: Cena,
    pub(crate) etapa: Etapa,
    pub(crate) q: f32,
    pub(crate) fala: u8,
    pub(crate) anterior: u32,
    pub(crate) derrota: bool,
    pub(crate) novo: u32,
    pub(crate) ovo: usize,
    pub(crate) escolha: usize,
    pub(crate) nome: String,
}

include!("palco_berco.rs");

fn grade_nome() -> Vec<(i32, i32, char)> {
    crate::original::teclado()
}

impl Berco {
    fn selecionar(&mut self, ovo: usize) {
        self.ovo = ovo;
        self.novo = OVOS[ovo];
    }

    fn ir(&mut self, j: &mut Jogo, etapa: Etapa) {
        self.etapa = etapa;
        self.escolha = 0;
        self.q = 0.;
        j.pc.tempo_fala = 0.;
        j.autor.clear();
        j.fala.clear();
        match etapa {
            Etapa::Fala => self.texto(j),
            Etapa::DecidirNome => j.dizer(
                "Jijimon",
                &format!("Se quiser, pode mudar o nome de {}.", self.nome),
            ),
            Etapa::ConfirmarNome => j.dizer("Jijimon", &format!("O nome {} está bom?", self.nome)),
            _ => {}
        }
    }

    fn texto(&self, j: &mut Jogo) {
        let nome = &self.nome;
        let fala = match (self.cena,self.fala) {
            (Cena::Natural,0) => format!("Parece que {nome} se foi..."),
            (Cena::Natural,1) => "Antes de partir, deixou um DigiOvo. Vai renascer com parte das habilidades que tinha.".into(),
            (Cena::Natural,2) => "Qual ovo você quer?".into(),
            (Cena::Doenca,0) => "Ei, nada de ficar doente!".into(),
            (Cena::Doenca | Cena::Derrota,1) => format!("Com o pouco de vida que ainda tinha, {nome} conseguiu sobreviver."),
            (Cena::Doenca,2) => "Você precisa ter mais cuidado.".into(),
            (Cena::Derrota,0) => "Nossa! Vocês voltaram depois de uma derrota.".into(),
            (Cena::Derrota,2) => match j.f.campanha.perdas {
                Some((1,_)) => "Levaram uma pilha de itens da sua mochila!".into(),
                Some((n,_)) => format!("Levaram {n} pilhas de itens da sua mochila!"),
                None => "Pelo menos não levaram nada da mochila.".into(),
            },
            (Cena::Derrota,3) => "Às vezes roubam os pertences de quem perde uma batalha.".into(),
            (Cena::Derrota,4) => match j.f.campanha.perdas {
                Some((_,0))=>"Os itens que levaram desta vez não aparecem na loja de usados.".into(),
                _=>"Procure os itens recuperáveis na loja de usados da Savana Gear, do dia 1 ao 15.".into(),
            },
            (Cena::Ultima,0) => format!("Ah, não! {nome} perdeu todas as vidas."),
            (Cena::Ultima,1) => format!("Antes de partir, {nome} deixou um DigiOvo."),
            (Cena::Ultima,2) => "Com todo o perigo que passou, o DigiOvo não herdou todas as habilidades...".into(),
            (Cena::Ultima,3) => "Seu nível de treinador caiu!".into(),
            _=>unreachable!(),
        };
        j.dizer(
            if self.fala == 3 && self.cena == Cena::Ultima {
                ""
            } else {
                "Jijimon"
            },
            &fala,
        );
    }

    fn proxima(&mut self, j: &mut Jogo) {
        let terminou = match (self.cena, self.fala) {
            (Cena::Natural, 2) | (Cena::Derrota, 4) | (Cena::Doenca, 2) | (Cena::Ultima, 3) => true,
            (Cena::Ultima, 2) => !j.f.reduzir_nivel(),
            _ => false,
        };
        if !terminou {
            self.fala += 1;
            self.ir(j, Etapa::Fala);
            return;
        }
        match self.cena {
            Cena::Doenca | Cena::Derrota => self.ir(j, Etapa::Volta),
            Cena::Natural => self.ir(j, Etapa::Ovos),
            Cena::Ultima => {
                if let Some(ovo) = j.f.ovo_ultima_vida() {
                    self.selecionar(ovo);
                    self.ir(j, Etapa::Eclosao);
                }
            }
        }
    }

    fn confirmar(&mut self, j: &mut Jogo) {
        if j.f.nascer(self.ovo, self.nome.clone()) {
            j.anterior = self.anterior;
            j.formas.clear();
            j.proximo = 0;
            j.efeito = 0.;
            crate::combate::reequipar(j);
            self.ir(j, Etapa::Volta);
        }
    }

    fn nomear(&mut self, j: &mut Jogo, k: Teclas, s: &mut Som) {
        let teclas = grade_nome();
        let (x, y, _) = teclas[self.escolha];
        if k.nova(ESQ | DIR | CIMA | BAIXO) {
            let (dx, dy) = if k.nova(ESQ) {
                (-1, 0)
            } else if k.nova(DIR) {
                (1, 0)
            } else if k.nova(CIMA) {
                (0, -1)
            } else {
                (0, 1)
            };
            if let Some((i, _)) = teclas
                .iter()
                .enumerate()
                .filter(|(_, t)| (t.0 - x) * dx + (t.1 - y) * dy > 0)
                .min_by_key(|(_, t)| {
                    ((t.0 - x) * dy - (t.1 - y) * dx).abs() * 4 + (t.0 - x).abs() + (t.1 - y).abs()
                })
            {
                self.escolha = i;
                s.efeito(0);
            }
        }
        if k.nova(CLICK) {
            let Some(i) = teclas.iter().position(|&(x, y, c)| {
                (x - k.mouse.0).abs() < if matches!(c, '<' | '>') { 85 } else { 28 }
                    && (y - k.mouse.1).abs() < 27
            }) else {
                return;
            };
            self.escolha = i;
        }
        let c = if k.nova(VOLTAR) {
            '<'
        } else if k.nova(MENU) {
            '>'
        } else if k.nova(OK | CLICK) {
            teclas[self.escolha].2
        } else {
            return;
        };
        match c {
            '<' => {
                if self.nome.pop().is_none() {
                    self.nome = j.f.parceiro.clone();
                    self.ir(j, Etapa::DecidirNome);
                } else if self.escolha == 63 {
                    self.escolha = 0;
                }
                s.efeito(173);
            }
            '>' => {
                if self.nome.is_empty() {
                    s.efeito(174);
                } else {
                    self.ir(j, Etapa::ConfirmarNome);
                    s.efeito(172);
                }
            }
            c => {
                if self.nome.len() < 6 {
                    self.nome.push(c);
                    s.efeito(172);
                }
                if self.nome.len() == 6 {
                    self.escolha = 63;
                }
            }
        }
    }

    fn escolher_nome(&mut self, j: &mut Jogo, k: Teclas, s: &mut Som) {
        if k.nova(DIR | ESQ | CIMA | BAIXO) {
            self.escolha ^= 1;
            s.efeito(0);
        }
        let manter = self.etapa == Etapa::DecidirNome;
        if k.nova(CLICK) {
            let Some(i) = acertou(k.mouse, 220, 568, 432, 408, 80, 2) else {
                return;
            };
            self.escolha = i;
        } else if k.nova(VOLTAR) {
            self.escolha = usize::from(manter);
        } else if !k.nova(OK) {
            return;
        }
        s.efeito(if k.nova(VOLTAR) { 173 } else { 172 });
        if self.escolha == 1 {
            self.confirmar(j);
        } else {
            self.nome.clear();
            self.ir(j, Etapa::Nome);
        }
    }
}

fn acertou(
    (x, y): (i32, i32),
    x0: i32,
    y0: i32,
    passo: i32,
    w: i32,
    h: i32,
    n: usize,
) -> Option<usize> {
    if !(y0..y0 + h).contains(&y) {
        return None;
    }
    (0..n).find(|&i| {
        let inicio = x0 + i as i32 * passo;
        (inicio..inicio + w).contains(&x)
    })
}

pub(crate) fn iniciar(j: &mut Jogo) -> bool {
    if !j.f.original
        || j.modo != Modo::Atlas
        || j.luta.is_some()
        || j.viagem.is_some()
        || j.pc.berco.is_some()
        || j.pc.copa.is_some()
        || j.pc.pesca.is_some()
        || j.pc.balcao.is_some()
        || j.pc.curling.is_some()
        || !j.f.campanha.livre_para_berco()
    {
        return false;
    }
    let Some(cena) = j.f.verificar_ciclo() else {
        return false;
    };
    let b = Berco {
        cena,
        etapa: Etapa::Saida,
        q: 0.,
        fala: 0,
        escolha: 0,
        anterior: j.f.amigo,
        derrota: j.f.ciclo.por_derrota,
        novo: OVOS[0],
        ovo: 0,
        nome: j.f.parceiro.clone(),
    };
    j.dizer("", "");
    j.pc.berco = Some(b);
    j.dura = 0.;
    true
}

pub(crate) fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    let Some(b) = j.pc.berco.as_ref() else { return };
    let automatico = matches!(b.etapa, Etapa::Saida | Etapa::Eclosao | Etapa::Volta);
    let fim = if automatico {
        duracao_berco(b)
    } else {
        f32::INFINITY
    };
    let ate = (b.q + 20. * dt.max(0.)).min(fim);
    sons(j, b.q, ate, &mut |id| s.efeito(id));
    let mut b = j.pc.berco.take().unwrap();
    b.q = ate;
    j.pc.tempo_fala = ate / 20.;
    match b.etapa {
        Etapa::Saida | Etapa::Eclosao | Etapa::Volta if ate < fim => {}
        Etapa::Saida => {
            if matches!(b.cena, Cena::Doenca | Cena::Derrota) {
                j.f.sobreviver();
            }
            b.ir(j, Etapa::Fala);
        }
        Etapa::Fala if k.nova(OK | CLICK | VOLTAR) => {
            s.efeito(1);
            b.proxima(j);
        }
        Etapa::Fala => {}
        Etapa::Ovos => {
            if k.nova(ESQ | DIR) {
                b.selecionar((b.ovo + if k.nova(ESQ) { 3 } else { 1 }) % 4);
                s.efeito(222);
            }
            if k.nova(CLICK) {
                if let Some(i) = acertou(k.mouse, 72, 156, 288, 272, 384, 4) {
                    b.selecionar(i);
                    b.ir(j, Etapa::Eclosao);
                    s.efeito(172);
                }
            } else if k.nova(OK) {
                b.ir(j, Etapa::Eclosao);
                s.efeito(172);
            }
        }
        Etapa::Eclosao => b.ir(j, Etapa::DecidirNome),
        Etapa::DecidirNome | Etapa::ConfirmarNome => b.escolher_nome(j, k, s),
        Etapa::Nome => b.nomear(j, k, s),
        Etapa::Volta => {
            j.f.campanha.voltar_do_berco();
            j.modo = Modo::Atlas;
            j.escolha = 0;
            j.pc.tempo_fala = 0.;
            return;
        }
    }
    j.pc.berco = Some(b);
}

#[cfg(test)]
mod testes_fluxo_berco {
    use super::*;
    use crate::original;

    fn partida() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.parceiro = "Garu".into();
        j.f.jogador = "Diego".into();
        j.pc.ativo = true;
        j.pc.posicao = Some((204, (400., 300.)));
        j.modo = Modo::Atlas;
        j.f.campanha.campo(204, 0, 1);
        j.preparar(true);
        j
    }
    fn passo(j: &mut Jogo, s: &mut Som, k: u32) {
        let input = Teclas {
            novas: k,
            pressionadas: k,
            ..Default::default()
        };
        assert!(original::atualizar(j, input, 1. / 30., s));
    }
    fn etapa(j: &Jogo) -> Etapa {
        j.pc.berco.as_ref().unwrap().etapa
    }
    fn espera(j: &mut Jogo, s: &mut Som, e: Etapa) {
        assert_eq!(etapa(j), e);
        let duracao = duracao_berco(j.pc.berco.as_ref().unwrap());
        assert!(original::atualizar(
            j,
            Teclas {
                novas: OK,
                ..Default::default()
            },
            duracao / 20. + 0.01,
            s
        ));
    }
    fn falas(j: &mut Jogo, s: &mut Som, n: u8) {
        for i in 0..n {
            assert_eq!(etapa(j), Etapa::Fala);
            assert_eq!(j.pc.berco.as_ref().unwrap().fala, i);
            assert!(!j.fala.is_empty());
            passo(j, s, OK);
        }
    }
    fn voltar(j: &mut Jogo, s: &mut Som, casa: usize) {
        assert_eq!(j.modo, Modo::Conversa);
        assert_eq!(j.f.campanha.travessia(), None);
        espera(j, s, Etapa::Volta);
        assert!(j.pc.berco.is_none());
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.f.campanha.travessia(), Some((casa, 1)));
        assert_eq!(j.f.campanha.travessia(), None);
        assert!(!iniciar(j));
    }

    #[test]
    fn quatro_escolhas_com_controle_protegido_e_nome_mantido() {
        let mut s = Som::silencioso();
        for ovo in 0..4 {
            let mut j = partida();
            j.f.somar_longevidade(-360);
            j.pc.ciclo_protegido = true;
            original::atualizar(&mut j, Teclas::default(), 0., &mut s);
            assert!(j.pc.berco.is_none());
            j.pc.ciclo_protegido = false;
            passo(&mut j, &mut s, 0);
            espera(&mut j, &mut s, Etapa::Saida);
            falas(&mut j, &mut s, 3);
            assert_eq!(etapa(&j), Etapa::Ovos);
            passo(&mut j, &mut s, ESQ);
            assert_eq!(j.pc.berco.as_ref().unwrap().ovo, 3);
            passo(&mut j, &mut s, DIR);
            for _ in 0..ovo {
                passo(&mut j, &mut s, DIR);
            }
            passo(&mut j, &mut s, OK);
            espera(&mut j, &mut s, Etapa::Eclosao);
            assert_eq!(etapa(&j), Etapa::DecidirNome);
            assert_eq!((j.f.amigo, j.f.geracao()), (3, 1));
            passo(&mut j, &mut s, VOLTAR);
            assert_eq!((j.f.amigo, j.f.geracao()), (OVOS[ovo], 2));
            assert!(j.f.equipados.is_empty());
            assert_eq!(j.f.parceiro, "Garu");
            assert_eq!(j.f.jogador, "Diego");
            voltar(&mut j, &mut s, 218);
        }
    }

    #[test]
    fn clique_erro_correcao_e_confirmacao_unica_do_nome() {
        let mut j = partida();
        let mut s = Som::silencioso();
        j.f.somar_longevidade(-360);
        let mut dados = serde_json::to_value(&j.f.campanha).unwrap();
        dados["flags"] = serde_json::json!([214]);
        j.f.campanha = serde_json::from_value(dados).unwrap();
        passo(&mut j, &mut s, 0);
        espera(&mut j, &mut s, Etapa::Saida);
        falas(&mut j, &mut s, 3);
        let clique = |j: &mut Jogo, s: &mut Som, x, y| {
            let k = Teclas {
                novas: CLICK,
                mouse: (x, y),
                ..Default::default()
            };
            assert!(original::atualizar(j, k, 0.05, s));
        };
        clique(&mut j, &mut s, 347, 181);
        assert_eq!(etapa(&j), Etapa::Ovos);
        clique(&mut j, &mut s, 410, 200);
        assert_eq!(j.pc.berco.as_ref().unwrap().ovo, 1);
        espera(&mut j, &mut s, Etapa::Eclosao);
        clique(&mut j, &mut s, 288, 595);
        assert_eq!(etapa(&j), Etapa::Nome);
        passo(&mut j, &mut s, MENU);
        assert_eq!(etapa(&j), Etapa::Nome);
        passo(&mut j, &mut s, OK);
        passo(&mut j, &mut s, MENU);
        assert_eq!(etapa(&j), Etapa::ConfirmarNome);
        passo(&mut j, &mut s, VOLTAR);
        assert_eq!(etapa(&j), Etapa::Nome);
        assert_eq!(j.f.parceiro, "Garu");
        for c in "Bebe42".chars() {
            let (x, y, _) = grade_nome().into_iter().find(|t| t.2 == c).unwrap();
            clique(&mut j, &mut s, x, y);
        }
        assert_eq!(j.pc.berco.as_ref().unwrap().escolha, 63);
        passo(&mut j, &mut s, OK);
        assert_eq!(etapa(&j), Etapa::ConfirmarNome);
        assert_eq!(j.f.amigo, 3);
        clique(&mut j, &mut s, 905, 599);
        assert_eq!(j.f.parceiro, "Bebe42");
        assert_eq!(j.f.amigo, 15);
        voltar(&mut j, &mut s, 205);
        assert_eq!(j.f.geracao(), 2);
    }

    #[test]
    fn derrota_doenca_ultima_vida_e_nivel_sem_credito_duplo() {
        for nivel in [0, 2] {
            let mut j = partida();
            let mut s = Som::silencioso();
            j.f.campanha.alterar_nivel(nivel);
            j.f.fim_de_batalha(true);
            j.f.pv = 1;
            j.f.pm = 0;
            passo(&mut j, &mut s, 0);
            espera(&mut j, &mut s, Etapa::Saida);
            assert_eq!((j.f.pv, j.f.pm, j.f.vidas()), (800, 600, 2));
            falas(&mut j, &mut s, 5);
            voltar(&mut j, &mut s, 218);
            let mut dados = serde_json::to_value(&j.f.criacao).unwrap();
            dados["saude"]["doente"] = true.into();
            dados["saude"]["horas_doente"] = 12.into();
            j.f.criacao = serde_json::from_value(dados).unwrap();
            passo(&mut j, &mut s, 0);
            assert_eq!(j.pc.berco.as_ref().unwrap().cena, Cena::Doenca);
            assert!(!j.pc.berco.as_ref().unwrap().derrota);
            espera(&mut j, &mut s, Etapa::Saida);
            falas(&mut j, &mut s, 3);
            voltar(&mut j, &mut s, 218);
            j.f.fim_de_batalha(true);
            passo(&mut j, &mut s, 0);
            assert!(j.pc.berco.as_ref().unwrap().derrota);
            espera(&mut j, &mut s, Etapa::Saida);
            falas(&mut j, &mut s, if nivel > 0 { 4 } else { 3 });
            assert_eq!(j.f.vidas(), 0);
            assert_eq!(
                i32::from(j.f.campanha.nivel_treinador()),
                (nivel - 1).max(0)
            );
            // 212/73 vai direto ao ovo sorteado, sem seletor de 212/71.
            espera(&mut j, &mut s, Etapa::Eclosao);
            assert_eq!(j.f.amigo, 3);
            passo(&mut j, &mut s, BAIXO);
            passo(&mut j, &mut s, OK);
            voltar(&mut j, &mut s, 218);
            assert!(OVOS.contains(&j.f.amigo));
            assert_eq!((j.f.geracao(), j.f.vidas(), j.f.longevidade()), (2, 3, 360));
        }
    }
}
