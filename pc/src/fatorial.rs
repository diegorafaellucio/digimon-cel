// FACT04, FACT06, FACT07, FACT08A/B, FACT09, FACT10 e FACT11B.
// A fábrica usa a mesma hora, a ficha do parceiro e os duelos do restante da ilha.
#[derive(Deserialize)]
struct Fabrica {
    giromon: AtorComFalas,
    doente: Posicao,
    oficina: Posicao,
    guardas: [Posicao; 2],
    nevoa: Vec<FalaEvento>,
    esgoto: Vec<FalaEvento>,
}
#[derive(Clone, Copy, Default)]
pub enum EventoFabrica {
    #[default]
    Fora,
    Turno,
    Horario,
    Ameaca,
    Reforma,
}

/// Página de DG.SCN no seu evento, inclusive quando se pula uma ramificação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaFabrica {
    Nevoa,
    Doente,
    Turno,
    Guarda(u8),
    Andromon,
    Pane,
    Numemon,
    Restaurado,
}
#[derive(Default, Clone)]
struct VisitaFabrica {
    atual: Option<(CenaFabrica, u8)>,
    proximas: std::collections::VecDeque<(CenaFabrica, u8)>,
    esgoto_iniciado: bool,
}

impl Campanha {
    pub fn fala_fabrica(&self) -> Option<(CenaFabrica, u8)> {
        self.visita_fabrica.atual
    }
    fn pagina_fabrica(&mut self, cena: CenaFabrica, i: u8, ator: u32, texto: &str) {
        self.visita_fabrica.proximas.push_back((cena, i));
        self.falas.push_back((ator, texto.to_owned()));
    }
    fn trecho_fabrica(&mut self, cena: CenaFabrica, falas: &[FalaEvento], linhas: std::ops::Range<usize>) {
        for i in linhas {
            self.pagina_fabrica(cena, i as u8, falas[i].ator, &falas[i].texto);
        }
    }
    /// DG.SCN 450466 ocorre antes de devolver a câmera ao jogador.
    pub fn concluir_pane(&mut self) {
        if self.local == Some(160) && self.etapa(344) == 3
            && self.fala_fabrica() == Some((CenaFabrica::Pane, 7)) {
            self.marcar(344);
            self.mudar(344, 0);
        }
    }
    fn continuar_fabrica(&mut self, tem_fala: bool) {
        use CenaFabrica::*;
        if tem_fala {
            self.visita_fabrica.atual = self.visita_fabrica.proximas.pop_front();
            return;
        }
        let Some(pagina) = self.fala_fabrica() else { return };
        let flag = match pagina {
            (Guarda(11), 9) => 347,
            (Guarda(11), 16) => 331,
            (Andromon, 64) => 343,
            (Andromon, 44) => 341,
            (Andromon, 35) => 328,
            (Andromon, 20) => 330,
            (Andromon, 2) => 240,
            (Restaurado, 7) => 241,
            (Numemon, 14) if self.etapa(211) == 3 => {
                self.mudar(211, 0);
                211
            }
            (Pane, 7) => {
                self.concluir_pane();
                0
            }
            _ => 0,
        };
        if flag != 0 {
            self.marcar(flag);
        }
        self.visita_fabrica.atual = None;
    }
    pub fn restaurante(&self) -> bool {
        [209, 208, 222, 223].iter().any(|f| self.flags.contains(f))
    }
    pub fn computador(&self) -> usize {
        if self.flags.contains(&329) && self.restaurante() {
            159
        } else {
            160
        }
    }
    // O bloco 254 e MAPHEAD avaliam o turno ao entrar. Ficar olhando os guardas
    // até o meio-dia não os faz desaparecer. Após FACT09, a passagem é livre.
    pub fn turno_fabrica(&mut self, area: usize, minuto: u32) {
        if area == 155 && self.local != Some(155) {
            let m = minuto % 720;
            self.mudar(331, if m <= 5 || m >= 715 { 1 } else { 0 });
        }
    }
    pub fn fiscalizacao(&self) -> bool {
        !self.flags.contains(&332) && self.etapa(331) == 0
    }
    fn entrar_fabrica(&mut self, area: usize) {
        self.visita_fabrica = VisitaFabrica::default();
        self.mudar(344, 0);
        self.mudar(211, 0);
        if area == 161 {
            self.marcar(332);
        }
        // O PC compõe os prédios em TWNB01. O script TWNA01#51 leva à
        // variante TWNB13 apenas com loja grande, restaurante, clínica e arena.
        if matches!(area, 180 | 192)
            && self.flags.contains(&328)
            && (area == 192
                || (self.loja() && self.restaurante() && self.recrutou(36) && self.recrutou(5)))
        {
            self.marcar(329);
        }
    }
    fn elenco_fabrica(&self, area: usize, ns: &mut Vec<Npc>) {
        let f = &dados().fabrica;
        match area {
            155 => {
                ns.retain(|n| n.id != 92);
                if self.etapa(331) != 0 {
                    ns.clear();
                } else if self.fiscalizacao() {
                    ns.clear();
                    for g in f.guardas {
                        ns.push(Npc {
                            id: g.id,
                            p: g.p,
                            ang: g.ang,
                            combate: false,
                            pv: 1400,
                            bits: 900,
                        });
                    }
                }
            }
            160 => {
                ns.clear();
                f.giromon.ator.inserir(ns, false, adversario(160, 161));
                if let Some(n) = ns.last_mut() {
                    match self.fala_fabrica() {
                        Some((CenaFabrica::Pane, 2..=3)) => n.p = (178.861, 218.949),
                        Some((CenaFabrica::Pane, 4..=5)) => n.p = (428.249, 221.944),
                        Some((CenaFabrica::Pane, 6..=7)) => n.p = (291.345, 251.404),
                        _ if self.flag(344) => n.p = (291.345, 251.404),
                        _ => {}
                    }
                }
            }
            162 => {
                ns.retain(|n| n.p != f.oficina.p);
                let g = f.oficina;
                ns.push(Npc {
                    id: g.id,
                    p: g.p,
                    ang: g.ang,
                    combate: false,
                    pv: 2800,
                    bits: 1300,
                });
            }
            220 => {
                ns.retain(|n| n.id != 135);
                if !self.flags.contains(&211)
                    && self.fala_fabrica() != Some((CenaFabrica::Numemon, 14)) {
                    if self.flags.contains(&341) {
                        let e = encontro(220, 135).unwrap();
                        e.ator.inserir(ns, false, e.ficha);
                        if matches!(self.fala_fabrica(), Some((CenaFabrica::Numemon, 4..=13))) {
                            if let Some(n) = ns.last_mut() {
                                n.p = (635.035, 338.742);
                            }
                        }
                    } else {
                        f.doente.inserir(ns, false, None)
                    }
                }
            }
            _ => {}
        }
    }
    fn enfileirar_trecho(&mut self, falas: &[FalaEvento], linhas: std::ops::Range<usize>) {
        self.falas
            .extend(falas[linhas].iter().map(|f| (f.ator, f.texto.clone())));
    }
    fn andromon(&mut self) {
        let e = encontro(157, 160).unwrap();
        let linhas = if self.flag(240) {
            0..1
        } else if self.flag(330) {
            1..3
        } else if self.flag(329) {
            3..21
        } else if self.flag(211) && !self.flag(328) {
            21..36
        } else if self.flag(328) {
            36..39
        } else if self.flag(344) && !self.flag(211) && !self.flag(341) {
            39..45
        } else if self.flag(341) {
            45..47
        } else if self.flag(343) {
            47..50
        } else if !self.flag(347) {
            50..52
        } else {
            self.trecho_fabrica(CenaFabrica::Andromon, &e.falas, 50..51);
            52..65
        };
        self.trecho_fabrica(CenaFabrica::Andromon, &e.falas, linhas)
    }
    pub fn fabrica_ativa(&self) -> bool {
        !self.flags.contains(&341)
    }
    fn trecho_guarda(&mut self, ator: u8, paginas: std::ops::Range<usize>) {
        // FACT04/11. As duas respostas de 18 levam ao mesmo rótulo 08B6.
        const FALAS: [(u32, &str); 25] = [
            (92, "Não pode passar por aqui."),
            (92, "..."),
            (0, "Nossa, ele está nos encarando! Deve estar desconfiado."),
            (0, "Vamos nos esconder e voltar perto das doze."),
            (0, "A fábrica deve estar despejando resíduos no esgoto. Preciso investigar."),
            (0, "Pode me dar licença?"),
            (92, "Só com autorização do responsável pela fábrica."),
            (0, "Estou com pressa!"),
            (92, "Desculpe. Precisa de uma autorização."),
            (0, "Está bem, se é assim..."),
            (0, "E agora, o que vamos fazer?"),
            (0, "[X] Troca de turno    [C] Me deixe passar ou...    [Esc] Nada"),
            (92, "Ainda não chegou a hora da troca de turno."),
            (0, "[X] Tudo bem, não se preocupe.    [C] Quando é a troca?"),
            (92, "Não. Temos que seguir o horário à risca."),
            (92, "As trocas de turno são à meia-noite e ao meio-dia."),
            (0, "Ah, entendi."),
            (92, "Ameaças não adiantam. Precisa de autorização."),
            (0, "[X] Autorização? Eu tenho!    [C] Eu te autorizo!"),
            (92, "Não podemos autorizar. Siga o procedimento correto."),
            (0, "Nossa, como você é rigoroso!"),
            (0, "Ainda não é hora da troca de turno?"),
            (92, "..."),
            (0, "Ele está nos encarando! Acho que não vai trocar de turno."),
            (0, "Vamos voltar depois. É melhor nos escondermos e esperar."),
        ];
        for i in paginas {
            let (quem, fala) = FALAS[i];
            self.pagina_fabrica(CenaFabrica::Guarda(ator), i as u8, quem, fala);
        }
    }
    fn guardas(&mut self, principal: bool, minuto: u32) -> EventoFabrica {
        use EventoFabrica::*;
        self.trecho_guarda(if principal { 11 } else { 12 }, 0..1);
        if !principal {
            return Fora;
        }
        if self.flag(331) {
            // 155/11 relê a hora ao falar. Só a entrada troca o elenco.
            let m = minuto % 720;
            self.trecho_guarda(11, if m <= 5 || m >= 715 { 21..25 } else { 1..4 });
        } else if self.flag(343) {
            self.trecho_guarda(11, 10..12);
            return Turno;
        } else if self.flag(342) {
            self.trecho_guarda(11, 4..10);
        }
        Fora
    }
    fn resposta_guarda(&mut self, acao: EventoFabrica, segunda: bool) -> EventoFabrica {
        use EventoFabrica::*;
        let (paginas, proxima) = match (acao, segunda) {
            (Turno, false) => (12..14, Horario),
            (Turno, true) => (17..19, Ameaca),
            (Horario, false) => (14..15, Fora),
            (Horario, true) => (15..17, Fora),
            (Ameaca, _) => (19..21, Fora),
            _ => return Fora,
        };
        self.trecho_guarda(11, paginas);
        proxima
    }
    fn vitoria_fabrica(&mut self, area: usize, id: u32) -> Option<String> {
        if self.local != Some(area) {
            return None;
        }
        match (area, id, self.fala_fabrica()) {
            (160, 161, Some((CenaFabrica::Pane, 5))) if self.etapa(344) == 1 && !self.flag(344) => {
                self.mudar(344, 3);
                self.trecho_fabrica(CenaFabrica::Pane, &dados().fabrica.giromon.falas, 6..8);
                Some("Giromon perdeu a força.".into())
            }
            (220, 135, Some((CenaFabrica::Numemon, 3)))
                if self.etapa(211) == 1 && self.flag(341) && !self.flag(211) =>
            {
                self.mudar(211, 3);
                self.trecho_fabrica(CenaFabrica::Numemon, &encontro(220, 135)?.falas, 4..15);
                Some("Numemon se acalmou.".into())
            }
            _ => None,
        }
    }
    pub fn dica_fabrica(&self) -> Option<&'static str> {
        if !matches!(self.local, Some(152..=163 | 220 | 180)) {
            return None;
        }
        if self.flags.contains(&328) && !self.flags.contains(&329) {
            return Some("Visite a praça com loja grande, clínica, arena e restaurante.");
        }
        if self.local == Some(180) {
            return None;
        }
        if self.flags.contains(&330) && !self.recrutou(40) {
            return Some("Fale novamente com Andromon.");
        }
        if self.computador() == 159 && !self.recrutou(41) {
            return Some("Giromon espera na sala dos computadores.");
        }
        if self.flags.contains(&344) && !self.flags.contains(&341) {
            return Some("Peça a Andromon que desligue as máquinas.");
        }
        if self.flags.contains(&341) && !self.recrutou(11) {
            return Some("Volte ao esgoto e procure Numemon.");
        }
        if self.recrutou(11) && !self.flags.contains(&330) {
            return Some("Converse com Andromon na sala de controle.");
        }
        if self.flags.contains(&331) && self.fiscalizacao() {
            return Some("Volte na troca de turno ao meio-dia ou à meia-noite.");
        }
        None
    }
}

pub fn cena_fabrica(j: &mut crate::jogo::Jogo, area: usize, cel: u8, ns: &[Npc]) -> bool {
    let c = &mut j.f.campanha;
    match (area, cel) {
        // O evento 254 do esgoto despacha uma única cena na entrada.
        (220, _) if !c.visita_fabrica.esgoto_iniciado => {
            c.visita_fabrica.esgoto_iniciado = true;
            if c.marcar(340) {
                c.trecho_fabrica(CenaFabrica::Nevoa, &dados().fabrica.nevoa, 0..4);
            } else if c.flag(341) && !c.flag(211) {
                let Some(&n) = ns.iter().find(|n| n.id == 135) else { return false };
                c.trecho_fabrica(CenaFabrica::Numemon, &encontro(220, 135).unwrap().falas, 0..4);
                c.mudar(211, 1);
                j.pc.tunel = EventoTunel::Duelo(area, n);
            } else {
                return false;
            }
        }
        (160, 51) if !c.flag(344) && c.etapa(344) == 0 => {
            let Some(mut n) = ns.iter().find(|n| n.id == 161).copied() else { return false };
            c.mudar(344, 1);
            c.trecho_fabrica(CenaFabrica::Pane, &dados().fabrica.giromon.falas, 0..6);
            n.p = (428.249, 221.944);
            j.pc.tunel = EventoTunel::Duelo(area, n);
        }
        (160, _) if cel != 51 && c.etapa(344) == 1 => {
            // Depois de uma derrota só rearmar ao sair da faixa.
            c.mudar(344, 0);
            c.visita_fabrica.atual = None;
            return false;
        }
        (155, _) if c.etapa(331) == 1 && !c.flag(332) => {
            c.mudar(331, 2);
            c.pagina_fabrica(CenaFabrica::Turno, 0, 0, "Não tem nenhum guarda!");
        }
        _ => return false,
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

pub fn falar_fabrica(j: &mut crate::jogo::Jogo, area: usize, n: Npc) -> bool {
    let c = &mut j.f.campanha;
    let f = &dados().fabrica;
    match (area, n.id) {
        (155, 92) => j.pc.fabrica = c.guardas(n.p == f.guardas[0].p, j.f.minutos as u32),
        (157, 160) => c.andromon(),
        (159, 161) if c.computador() == 159 && !c.flag(241) => {
            c.trecho_fabrica(CenaFabrica::Restaurado, &encontro(159, 161).unwrap().falas, 0..8)
        }
        (160, 161) => {
            // FACT08B/5 apenas seta 002C. A luta pertence ao piso 51.
            c.marcar(44);
            return true;
        }
        (220, 135) if !c.flag(341) => {
            let inicio = if c.marcar(342) { 0 } else { 6 };
            c.trecho_fabrica(CenaFabrica::Doente, &f.esgoto, inicio..9);
        }
        (162, 92) if n.p == f.oficina.p => {
            c.falas
                .push_back((92, "A reforma custa 2.000 Bits.".into()));
            if j.f.amigo == 13 {
                c.falas
                    .push_back((0, "[X] Fazer a reforma    [C] Agora não".into()));
                j.pc.fabrica = EventoFabrica::Reforma;
            } else {
                c.falas.push_back((
                    92,
                    "Esse modelo é diferente. Só podemos reformar Mamemon.".into(),
                ));
            }
        }
        _ => return false,
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
// Usar as mesmas bordas no desenho e na leitura do ponteiro. A primeira
// pergunta tem três saídas, as duas seguintes têm apenas X e C.
pub fn opcoes_vigia(i:u8)->&'static [(i32,i32,&'static str,&'static str,u32)]{
    use crate::janela::{OK,COMPARAR,VOLTAR};
    match i {
        11=>&[(168,317,"X","Troca de turno",OK),(501,379,"C","Me deixe passar ou...",COMPARAR),(896,216,"Esc","Nada",VOLTAR)],
        13=>&[(168,464,"X","Tudo bem, não se preocupe.",OK),(648,464,"C","Quando é a troca?",COMPARAR)],
        18=>&[(168,464,"X","Autorização? Eu tenho!",OK),(648,464,"C","Eu te autorizo!",COMPARAR)],
        _=>&[]
    }
}
fn clique_vigia(i:u8,(x,y):(i32,i32))->Option<u32>{
    if !(574..653).contains(&y){return None;}
    opcoes_vigia(i).iter().find(|&&(inicio,w,_,_,_)|(inicio..inicio+w).contains(&x)).map(|e|e.4)
}
pub fn avancar_fabrica(j: &mut crate::jogo::Jogo, mut k: crate::janela::Teclas) -> bool {
    use crate::janela::*;
    use EventoFabrica::*;
    if j.f.campanha.mais_falas() || !k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        return false;
    }
    if k.nova(CLICK) {
        if let Some((CenaFabrica::Guarda(11),i @ (11|13|18)))=j.f.campanha.fala_fabrica() {
            let Some(tecla)=clique_vigia(i,k.mouse) else{return true;};
            k.novas=tecla;
            if tecla==VOLTAR {
                j.pc.fabrica=EventoFabrica::Fora;
                crate::original::continuacao(j);
                j.modo=crate::jogo::Modo::Atlas;
                return true;
            }
        }
    }
    let acao = std::mem::take(&mut j.pc.fabrica);
    if k.nova(VOLTAR) {
        return false;
    }
    if matches!(acao, Turno | Horario | Ameaca) {
        j.pc.fabrica = j.f.campanha.resposta_guarda(acao, k.nova(COMPARAR));
        return crate::original::continuacao(j);
    }
    if k.nova(COMPARAR) {
        return false;
    }
    let f = &mut j.f;
    match acao {
        Fora | Turno | Horario | Ameaca => return false,
        Reforma if f.amigo != 13 => j.dizer("Guardromon", "Só posso reformar Mamemon."),
        Reforma if f.dinheiro < 2000 => j.dizer("Guardromon", "Você não tem Bits suficientes."),
        Reforma => {
            f.dinheiro -= 2000;
            f.campanha.sortear();
            let alvo = match f.campanha.sorte % 11 {
                0 => 41,
                1..=5 => 27,
                _ => 0,
            };
            if alvo == 0 {
                j.dizer("Guardromon", "Não funcionou. Desculpe...")
            } else {
                f.digievoluir(alvo);
                j.preparar(true);
                crate::combate::reequipar(j);
                j.dizer(
                    "Guardromon",
                    &format!("Mamemon se transformou em {}!", j.nome(alvo)),
                )
            }
        }
    }
    true
}

#[cfg(test)]
mod testes_fatorial {
    use super::*;
    use CenaFabrica::*;

    fn conferir(c: &mut Campanha, cena: CenaFabrica, indices: &[u8]) {
        for i in indices {
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_fabrica(), Some((cena, *i)));
        }
        assert!(!c.mais_falas());
    }

    #[test]
    fn fatorial_vigia_cliques_respeitam_bordas_e_respostas(){
        use crate::janela::{OK,COMPARAR,VOLTAR};
        for i in [11,13,18] {
            assert_eq!(clique_vigia(i,(175,614)),Some(OK));
            assert_eq!(clique_vigia(i,(730,614)),Some(COMPARAR));
            assert_eq!(clique_vigia(i,(730,653)),None);
            assert_eq!(clique_vigia(i,(730,573)),None);
        }
        assert_eq!(clique_vigia(11,(955,610)),Some(VOLTAR));
        assert_eq!(clique_vigia(11,(890,610)),None);
        assert_eq!(clique_vigia(13,(640,616)),None);
        assert_eq!(clique_vigia(10,(441,600)),None);
    }
    #[test]
    fn autorizacao_interrogatorio_e_horario() {
        let mut c = Campanha::default();
        c.entrar(155);
        c.marcar(342);
        c.guardas(false, 510);
        conferir(&mut c, Guarda(12), &[0]);
        assert!(c.proxima_fala().is_none());
        assert!(!c.flag(347));
        c.guardas(true, 510);
        conferir(&mut c, Guarda(11), &[0,4,5,6,7,8,9]);
        assert!(!c.flag(347));
        assert!(c.proxima_fala().is_none());
        assert!(c.flag(347));
        c.entrar(157);
        c.andromon();
        conferir(&mut c, Andromon, &[50,52,53,54,55,56,57,58,59,60,61,62,63,64]);
        assert!(!c.flag(343));
        assert!(c.proxima_fala().is_none());
        assert!(c.flag(343));
        c.entrar(155);
        for (ameaca, segunda) in [(true,false),(true,true),(false,false),(false,true)] {
            let a = c.guardas(true, 510);
            conferir(&mut c, Guarda(11), &[0,10,11]);
            let b = c.resposta_guarda(a, ameaca);
            conferir(&mut c, Guarda(11), if ameaca { &[17,18] } else { &[12,13] });
            c.resposta_guarda(b, segunda);
            conferir(&mut c, Guarda(11), if ameaca { &[19,20] } else if segunda { &[15,16] } else { &[14] });
            assert!(!c.flag(331));
            assert!(c.proxima_fala().is_none());
            assert_eq!(c.flag(331), !ameaca && segunda);
        }
        for m in [714,715,720,725,726] {
            c.guardas(true, m);
            conferir(&mut c, Guarda(11), if (715..=725).contains(&m) { &[0,21,22,23,24] } else { &[0,1,2,3] });
            assert!(c.proxima_fala().is_none());
            assert!(c.fiscalizacao());
        }
    }

    #[test]
    fn nevoa_repeticao_e_derrota_nao_contratam_numemon() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = crate::jogo::Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.campanha.entrar(220);
        let mut ns = Vec::new();
        j.f.campanha.elenco_fabrica(220, &mut ns);
        assert!(cena_fabrica(&mut j, 220, 0, &ns));
        assert!(j.f.campanha.flag(340));
        assert_eq!(j.f.campanha.fala_fabrica(), Some((Nevoa,0)));
        conferir(&mut j.f.campanha, Nevoa, &[1,2,3]);
        assert!(j.f.campanha.proxima_fala().is_none());
        for inicio in [0,6] {
            assert!(falar_fabrica(&mut j, 220, ns[0]));
            assert_eq!(j.f.campanha.fala_fabrica(), Some((Doente,inicio)));
            assert!(j.f.campanha.flag(342));
            while j.f.campanha.proxima_fala().is_some() {}
        }
        j.f.campanha.marcar(341);
        assert!(!cena_fabrica(&mut j, 220, 0, &ns));
        for _ in 0..2 {
            j.f.campanha.entrar(157);
            j.f.campanha.entrar(220);
            j.f.campanha.elenco_fabrica(220, &mut ns);
            assert!(cena_fabrica(&mut j, 220, 0, &ns));
            assert_eq!(j.f.campanha.fala_fabrica(), Some((Numemon,0)));
            conferir(&mut j.f.campanha, Numemon, &[1,2,3]);
            assert!(j.f.campanha.proxima_fala().is_none());
            assert!(j.f.campanha.vitoria(220,135).is_none());
            assert!(!cena_fabrica(&mut j, 220, 0, &ns));
            assert!(!j.f.campanha.flag(211));
        }
    }

    #[test]
    fn pane_so_na_faixa_e_sem_repeticao_no_mesmo_piso() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = crate::jogo::Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.campanha.entrar(160);
        let mut ns = Vec::new();
        j.f.campanha.elenco_fabrica(160, &mut ns);
        assert!(falar_fabrica(&mut j, 160, ns[0]));
        assert!(j.f.campanha.flag(44));
        assert!(!j.f.campanha.mais_falas());
        for _ in 0..2 {
            assert!(!cena_fabrica(&mut j, 160, 0, &ns));
            assert!(cena_fabrica(&mut j, 160, 51, &ns));
            assert_eq!(j.f.campanha.fala_fabrica(), Some((Pane,0)));
            conferir(&mut j.f.campanha, Pane, &[1,2,3,4,5]);
            assert!(j.f.campanha.proxima_fala().is_none());
            assert!(!cena_fabrica(&mut j, 160, 51, &ns));
            assert!(!j.f.campanha.flag(344));
        }
    }
}
