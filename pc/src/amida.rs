// DG.SCN, seção 18 (Amida), 216/51 (clínica) e MIHA05/5 (Unimon).
#[derive(Deserialize)]
struct Consultorio {
    ator: Posicao,
    falas: Vec<FalaEvento>,
    porta: Vec<(usize, usize)>,
    retorno: (f32, f32),
}
#[derive(Deserialize)]
struct Zona {
    celula: u8,
    recuos: Vec<i32>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Amida {
    // Guardar o sorteio no cartão impede mudanças ao reabrir o jogo.
    porta: u8,
    anterior: u8,
    marcas: u16,
}

#[derive(Debug, PartialEq)]
pub enum Passo {
    Livre,
    Tiro(i32),
    Conversa,
    Bosque,
}
pub fn porta_clinica(grade: Option<(f32, f32)>) -> bool {
    grade.is_some_and(|(x, y)| dados().clinica.porta.contains(&(x as usize, y as usize)))
}
pub fn praca() -> (f32, f32) {
    dados().clinica.retorno
}

impl Campanha {
    pub fn sorteio(&mut self, n: u32) -> u32 {
        self.sortear();
        self.sorte % n
    }
    pub fn alvo_amida(&self) -> Option<u8> {
        (self.local == Some(17) && self.amida.porta != 0 && !self.recrutou(36))
            .then_some(self.amida.porta)
    }
    fn amida_falas(&mut self, partes: &[usize]) {
        self.enfileirar(encontro(17, 156).expect("Centarumon na floresta"), partes)
    }
    pub fn celula_amida(&self) -> u8 {
        self.amida.porta
    }
    pub fn passou_amida(&self) -> bool {
        self.local == Some(17) && self.embarque == Some((79, 0)) && self.recrutou(36)
    }
    pub fn placa(&mut self) {
        let aviso = if self.recrutou(36) {
            "Mudei de endereço. Agora moro na Cidade Arquivo."
        } else {
            "Aviso! Vou atirar em quem entrar sem autorização."
        };
        self.falas.push_back((156, aviso.into()));
    }
    pub fn amida(&mut self) -> Passo {
        use Passo::*;
        if self.local != Some(17) {
            return Livre;
        }
        let k = self.celula;
        if self.recrutou(36) {
            return if (71..=73).contains(&k) {
                Bosque
            } else {
                Livre
            };
        }
        if self.amida.porta == 0 {
            self.amida.porta = 68 + self.sorteio(3) as u8;
            if self.marcar(137) {
                self.amida_falas(&[9, 10, 11]);
                return Conversa;
            }
        }
        if self.amida.anterior == k {
            return Livre;
        }
        self.amida.anterior = k;
        if (68..=70).contains(&k) {
            if k == self.amida.porta {
                self.marcar(236);
                self.amida_falas(&[0, 1, 2, 3, 4, 5, 6, 7]);
                self.embarque = Some((79, 0));
            } else {
                self.amida_falas(&[8]);
                self.reiniciar_amida();
            }
            return Conversa;
        }
        if !(52..=67).contains(&k) {
            return Livre;
        }
        // As flags 158..173 do disco lembram os trechos atravessados.
        // Duas células unidas por AND indicam um corredor seguido em linha reta.
        let tem = |cel: u8| self.amida.marcas & (1u16 << (cel - 52)) != 0;
        let atingiu = match k {
            52 => tem(55),
            53 => tem(56),
            54 => tem(58),
            55 => tem(59),
            56 => tem(57),
            57 => (tem(53) && tem(56)) || tem(60),
            58 => tem(63),
            59 => (tem(52) && tem(55)) || tem(61),
            60 => (tem(57) && tem(56)) || tem(62),
            61 => (tem(55) && tem(59)) || tem(65),
            62 => (tem(57) && tem(60)) || tem(64),
            63 => (tem(54) && tem(58)) || tem(67),
            64 => (tem(60) && tem(62)) || tem(66),
            65 => tem(59) && tem(61),
            66 => tem(64) && tem(62),
            67 => tem(63) && tem(58),
            _ => false,
        };
        if k <= 54 {
            self.amida.marcas &= !7
        }
        self.amida.marcas |= 1 << (k - 52);
        if !atingiu {
            return Livre;
        }
        let zona = &dados().tiros[(k - 52) as usize];
        debug_assert_eq!(zona.celula, k);
        let i = self.sorteio(zona.recuos.len() as u32);
        self.amida.marcas = 0;
        Tiro(zona.recuos[i as usize])
    }
    fn reiniciar_amida(&mut self) {
        self.amida = Amida::default();
        self.embarque = Some((17, 0));
    }
    pub fn resgatar(&mut self) {
        self.amida_falas(&[12, 13]);
        self.reiniciar_amida();
    }

    pub fn clinica_falas(&mut self, indices: &[usize]) {
        for &i in indices {
            let f = &dados().clinica.falas[i];
            self.falas.push_back((f.ator, f.texto.clone()));
        }
    }
    pub fn consultar(&mut self) -> bool {
        if !self.recrutou(36) || self.local != Some(213) {
            return false;
        }
        if self.marcar(53) {
            self.clinica_falas(&[0, 1])
        }
        true
    }
    pub fn asa(&mut self) -> bool {
        if self.local != Some(233) || !self.flags.contains(&53) || self.recrutou(33) {
            return false;
        }
        let e = encontro(233, 153).expect("Unimon em MIHA05");
        if self.flags.contains(&229) {
            self.enfileirar(e, &[0, 1])
        } else {
            self.enfileirar(e, &[2, 3, 4, 5])
        }
        true
    }
    pub fn medicar(&mut self, id: Option<u8>) -> bool {
        if self.local != Some(233) || !self.flags.contains(&53) || self.recrutou(33) {
            return false;
        }
        let e = encontro(233, 153).unwrap();
        if id.is_some_and(|i| e.itens.contains(&i)) {
            self.marcar(233);
            self.enfileirar(e, &[8, 9, 10, 11, 12, 13, 14, 15]);
            true
        } else {
            self.marcar(229);
            self.enfileirar(e, &[if id.is_none() { 6 } else { 7 }, 16, 17]);
            false
        }
    }
}
#[cfg(test)]
mod provas_amida {
    use super::*;
    use Passo::*;
    fn ir(c: &mut Campanha, p: u8) -> Passo {
        c.campo(17, p, 2);
        c.amida()
    }
    fn fim(c: &mut Campanha) {
        while c.proxima_fala().is_some() {}
    }
    fn entrar() -> Campanha {
        let mut c = Campanha::default();
        assert_eq!(ir(&mut c, 51), Conversa);
        fim(&mut c);
        c
    }
    #[test]
    fn tres_portas_erros_e_recarga() {
        for k in 68..=70 {
            let mut c = entrar();
            c.amida.porta = k;
            let mut salvo: Campanha =
                serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
            assert_eq!(salvo.alvo_amida(), Some(k));
            assert_eq!(ir(&mut c, if k == 68 { 69 } else { 68 }), Conversa);
            fim(&mut c);
            assert_eq!(c.travessia(), Some((17, 0)));
            assert_eq!(c.prosperidade(), 0);
            assert_eq!(ir(&mut c, 51), Livre);
            assert_eq!(ir(&mut salvo, k), Conversa);
            assert_eq!(salvo.travessia(), None);
            fim(&mut salvo);
            assert_eq!(salvo.travessia(), Some((79, 0)));
            assert_eq!(salvo.travessia(), None);
            assert_eq!(ir(&mut salvo, k), Livre);
            assert_eq!(ir(&mut salvo, k + 3), Bosque);
            assert_eq!(salvo.prosperidade(), 2);
        }
    }

    #[test]
    fn dezesseis_gatilhos_de_tiro_e_cobertura() {
        let dados = dados();
        assert_eq!(dados.tiros.len(), 16);
        for (k, p) in [
            (52, [55, 0]),
            (53, [56, 0]),
            (54, [58, 0]),
            (55, [59, 0]),
            (56, [57, 0]),
            (57, [53, 56]),
            (58, [63, 0]),
            (59, [52, 55]),
            (60, [56, 57]),
            (61, [55, 59]),
            (62, [57, 60]),
            (63, [54, 58]),
            (64, [60, 62]),
            (65, [59, 61]),
            (66, [62, 64]),
            (67, [58, 63]),
        ] {
            let mut c = entrar();
            assert_eq!(ir(&mut c, k), Livre);
            c.amida.marcas = 0;
            for cel in p {
                assert_eq!(ir(&mut c, cel), Livre);
            }
            let Tiro(z) = ir(&mut c, k) else {
                panic!("faltou o tiro em {k}")
            };
            assert!(dados.tiros[(k - 52) as usize].recuos.contains(&z));
            assert_eq!(ir(&mut c, k), Livre);
            assert_eq!(c.amida.marcas, 0);
        }
        let mut c = entrar();
        for p in [52, 55, 0, 56, 57, 0, 58, 63, 62, 64] {
            assert_eq!(ir(&mut c, p), Livre, "posição {p}");
        }
    }

    #[test]
    fn unimon_depende_da_consulta_e_so_aceita_curas() {
        let mut c = Campanha::default();
        c.marcar(236);
        let mut ns = vec![];
        c.povoar_hora(233, 8, &mut ns);
        assert!(ns.is_empty());
        assert!(!c.asa());
        c.povoar_hora(213, 8, &mut ns);
        assert_eq!(ns[0].id, 156);
        assert!(c.consultar());
        fim(&mut c);
        ns.clear();
        c.povoar_hora(233, 21, &mut ns);
        assert_eq!(ns[0].id, 153);
        for id in [None, Some(4), Some(38)] {
            assert!(c.asa());
            fim(&mut c);
            assert!(!c.medicar(id));
            fim(&mut c);
        }
        for id in [0, 1, 2, 3, 7, 9, 13, 14] {
            let mut volta = c.clone();
            assert!(volta.asa());
            assert!(volta.proxima_fala().unwrap().1.contains("Trouxe"));
            fim(&mut volta);
            assert!(volta.medicar(Some(id)));
            assert!(!volta.medicar(Some(id)));
            assert_eq!(volta.prosperidade(), 4);
            let mut npcs = vec![];
            volta.povoar_hora(233, 8, &mut npcs);
            assert!(npcs.is_empty());
        }
    }
}
