// MAYO08A, DG.SCN 53544..55220. MAPHEAD 1574 só pré-carrega EIGA.
// O ator é revelado por AF47 em 53752 e retirado por 0648 em 55028.
// A visita não cria um adversário de campo que possa iniciar outro combate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum RoteiroNinjamon {
    #[default]
    Livre,
    Pendente(u8),
    Fala(u8),
    Duelo,
    Afastar,
    Despediu,
}

impl Campanha {
    // Verificar a célula do treinador antes e depois de mover, como em TWNA.
    pub(crate) fn iniciar_ninjamon(&mut self, celula: u8) -> bool {
        if self.local != Some(9)
            || celula != 51
            || self.ninjamon != RoteiroNinjamon::Livre
            || self.flag(258)
            || ![206, 211, 252, 213].into_iter().any(|f| self.flag(f))
            || !self.falas.is_empty()
            || self.despedida.is_some()
        {
            return false;
        }
        let Some(e) = encontro(9, 175).filter(|e| e.falas.len() == 10 && e.ficha.is_some()) else {
            return false;
        };
        self.mudar(258, 0); // descartar etapa de interação de uma versão anterior
        self.ninjamon = RoteiroNinjamon::Pendente(0);
        // FF1B apresenta "???". A segunda ocorrência, em 55146, é o anúncio.
        self.falas.push_back((254, e.falas[0].texto.clone()));
        self.enfileirar(e, &[1, 2, 3, 4]);
        true
    }

    pub(crate) fn fala_ninjamon(&self) -> Option<u8> {
        match self.ninjamon {
            RoteiroNinjamon::Fala(i) => Some(i),
            _ => None,
        }
    }

    fn continuar_ninjamon(&mut self, exibindo: bool) {
        use RoteiroNinjamon::*;
        match (self.ninjamon, exibindo) {
            (Pendente(i), true) => self.ninjamon = Fala(i),
            (Fala(i @ (0..=3 | 6..=8)), true) => self.ninjamon = Fala(i + 1),
            (Fala(9), false) => {
                // Após fechar o anúncio e terminar a câmera (0050 0AFD C84A).
                // O incremento de dois já vem de moradores() com a flag 258.
                self.marcar(258);
                self.ninjamon = Despediu;
            }
            _ => {}
        }
    }

    // 0210 em 54302. A segunda opção intercala a réplica, mas os dois
    // ramos chegam à mesma batalha em 54438. Continuar o diálogo em None.
    pub(crate) fn desafiar_ninjamon(&mut self, segunda: bool) -> Option<Npc> {
        let i = self.fala_ninjamon()?;
        if self.local != Some(9) || !matches!(i, 4 | 5) || self.flag(258) || !self.falas.is_empty()
        {
            return None;
        }
        let e = encontro(9, 175)?;
        if i == 4 && segunda {
            self.ninjamon = RoteiroNinjamon::Pendente(5);
            self.enfileirar(e, &[5]);
            return None;
        }
        let ficha = e.ficha?;
        self.ninjamon = RoteiroNinjamon::Duelo;
        Some(Npc {
            id: e.ator.id,
            p: e.ator.p,
            ang: e.ator.ang,
            combate: true,
            pv: ficha.pv,
            bits: ficha.bits,
        })
    }

    fn vitoria_ninjamon(&mut self, e: &Encontro) -> Option<String> {
        if self.local != Some(9) || self.ninjamon != RoteiroNinjamon::Duelo {
            return None;
        }
        self.ninjamon = RoteiroNinjamon::Pendente(6);
        self.enfileirar(e, &[6, 7, 8, 9]);
        Some("Ninjamon quer conversar.".into())
    }

    // Chamar no Atlas só depois de encerrar a luta. A vitória já mudou o
    // estado. Na derrota, não iniciar outro combate com o jogador imóvel.
    pub(crate) fn retorno_ninjamon(&mut self) {
        if self.ninjamon == RoteiroNinjamon::Duelo {
            self.ninjamon = RoteiroNinjamon::Afastar;
        }
    }

    fn sair_ninjamon(&mut self) {
        use RoteiroNinjamon::*;
        // Não deixar falas na próxima área se uma transição interromper a cena.
        let restantes = match self.ninjamon {
            Pendente(0) => 5,
            Pendente(5) => 1,
            Pendente(6) => 4,
            Fala(i @ 0..=3) => 4 - i,
            Fala(i @ 6..=8) => 9 - i,
            _ => 0,
        };
        for _ in 0..restantes {
            self.falas.pop_front();
        }
        self.ninjamon = Livre;
    }
}

#[cfg(test)]
mod testes_roteiro_ninjamon {
    use super::*;
    use crate::elenco::Elenco;
    use crate::ilha::Ilha;
    use std::path::Path;

    fn elegivel(flag: u16) -> Campanha {
        let mut c = Campanha::default();
        c.marcar(flag);
        c.campo(9, 0, 10);
        c
    }

    fn ler(c: &mut Campanha, i: u8, ator: u32) {
        let linha = &encontro(9, 175).unwrap().falas[i as usize];
        assert_eq!(c.proxima_fala(), Some((ator, linha.texto.clone())));
        assert_eq!(c.fala_ninjamon(), Some(i));
        assert!(!c.flag(258));
    }

    fn convite(c: &mut Campanha) {
        assert!(c.iniciar_ninjamon(51));
        assert!(!c.iniciar_ninjamon(51));
        for (i, ator) in [254, 175, 175, 175, 0].into_iter().enumerate() {
            ler(c, i as u8, ator);
            if i < 4 {
                assert!(c.desafiar_ninjamon(false).is_none());
            }
        }
    }

    #[test]
    fn celula_e_quatro_alternativas_da_loja() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let a = ilha.area(9).unwrap();
        assert_eq!(a.codigo, "MAYO08A");
        for col in 34..=47 {
            let (x, y) = a.projetar(col as f32 + 0.5, 64.5);
            assert_eq!(a.celula(x, y) == 51, (35..=46).contains(&col));
        }
        let mut c = elegivel(242);
        assert!(!c.iniciar_ninjamon(51));
        assert!(c.interagir(9, 175).is_none());
        assert!(c.vitoria(9, 175).is_none());
        for f in [206, 211, 252, 213] {
            let mut c = elegivel(f);
            c.campo(10, 51, 10);
            assert!(!c.iniciar_ninjamon(51));
            c.campo(9, 52, 10);
            assert!(!c.iniciar_ninjamon(52));
            c.povoar_hora(9, 23, &mut vec![]);
            convite(&mut c);
            assert!(c.vitoria(9, 175).is_none());
        }
    }

    #[test]
    fn duas_respostas_mesma_ficha_credito_unico_apos_anuncio() {
        for segunda in [true, false] {
            let mut c = elegivel(213);
            let antes = c.prosperidade();
            convite(&mut c);
            if segunda {
                assert!(c.desafiar_ninjamon(true).is_none());
                assert!(c.desafiar_ninjamon(false).is_none());
                ler(&mut c, 5, 175);
            }
            let n = c.desafiar_ninjamon(false).unwrap();
            assert_eq!((n.id, n.combate, n.pv, n.bits), (175, true, 3800, 2048));
            assert_eq!(n.p, (187.509, 525.609));
            let a = c.adversario(9, n.id).unwrap();
            assert_eq!(
                (a.pm, a.atq, a.def, a.vel, a.int),
                (3500, 620, 210, 350, 250)
            );
            assert_eq!(a.golpes, [4, 44, 36, 89]);
            assert_eq!(a.pesos, [40, 30, 20, 10]);
            assert_eq!(c.fala_ninjamon(), None);
            assert!(c.desafiar_ninjamon(false).is_none());
            assert!(c.vitoria(10, n.id).is_none());
            assert!(c.vitoria(9, n.id).is_some());
            assert!(c.vitoria(9, n.id).is_none());
            c.retorno_ninjamon();
            for (i, ator) in [175, 0, 175, 255].into_iter().enumerate() {
                ler(&mut c, 6 + i as u8, ator);
                assert_eq!(c.prosperidade(), antes);
            }
            assert!(c.proxima_fala().is_none());
            assert!(c.proxima_fala().is_none());
            assert!(c.recrutou(58) && c.recrutou(175));
            assert_eq!(c.prosperidade(), antes + 2);
            assert!(c.vitoria(9, n.id).is_none());
            assert!(!c.iniciar_ninjamon(51));
        }
    }

    #[test]
    fn perder_ou_interromper_nao_credita_nem_repete_no_mesmo_passo() {
        let mut c = elegivel(211);
        let antes = c.prosperidade();
        convite(&mut c);
        c.desafiar_ninjamon(false).unwrap();
        c.retorno_ninjamon();
        c.campo(9, 51, 10);
        assert!(!c.iniciar_ninjamon(51));
        assert!(c.vitoria(9, 175).is_none());
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.prosperidade(), antes);
        c.campo(9, 0, 10);
        convite(&mut c);
        c.desafiar_ninjamon(false).unwrap();
        assert!(c.vitoria(9, 175).is_some());
        ler(&mut c, 6, 175);
        c.campo(10, 0, 10);
        assert_eq!(c.fala_ninjamon(), None);
        assert!(c.proxima_fala().is_none());
        c.campo(9, 51, 10);
        assert_eq!(c.prosperidade(), antes);
        convite(&mut c);
    }

    #[test]
    fn somente_a_nova_visita_troca_o_elenco_e_libera_a_loja() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let fontes = Elenco::novo(&dir);
        for (hora, outro) in [(7, 86), (23, 96), (12, 162)] {
            let mut c = elegivel(213);
            if outro == 162 {
                c.marcar(242);
            }
            let elenco = |c: &mut Campanha| {
                let mut ns = fontes.em(9, hora);
                c.povoar_hora(9, hora, &mut ns);
                ns.into_iter().map(|n| n.id).collect::<Vec<_>>()
            };
            assert!(elenco(&mut c).is_empty());
            convite(&mut c);
            assert!(elenco(&mut c).is_empty());
            c.desafiar_ninjamon(false).unwrap();
            assert!(c.vitoria(9, 175).is_some());
            while c.proxima_fala().is_some() {}
            assert!(elenco(&mut c).is_empty());
            let mut loja = vec![];
            c.povoar_hora(217, hora, &mut loja);
            assert_eq!(loja.iter().filter(|n| n.id == 175 && !n.combate).count(), 1);
            assert_eq!(elenco(&mut c), [outro]);
            assert!(!c.iniciar_ninjamon(51));
        }
    }
}
