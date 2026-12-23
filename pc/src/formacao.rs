/// Uma posição de desenho por adversário, preservada até o resultado.
/// Trocar a mira não muda a ordem nem redireciona o golpe que já começou.
#[derive(Clone, Copy)]
pub struct Oponente {
    pub id: u32,
    pub pv: i32,
    pub max: i32,
    pub condicao: u8,
    pub achatamento: f32,
    pub ativo: bool,
    pub alvo: bool,
}

impl Duelo {
    pub fn dano(&self, i: usize) -> i32 {
        self.danos[i]
    }
    pub fn ativo(&self) -> &Rival {
        &self.rivais[self.ativo - 1]
    }
    pub fn oponentes(&self) -> Vec<Oponente> {
        self.rivais
            .iter()
            .enumerate()
            .map(|(k, n)| Oponente {
                id: n.id,
                pv: n.pv,
                max: n.max,
                condicao: self.condicao(k + 1),
                achatamento: self.achatamento(k + 1),
                ativo: self.ativo == k + 1,
                alvo: self.foco == k + 1 && n.pv > 0,
            })
            .collect()
    }

    pub(crate) fn roteiro(&mut self, j: &Jogo, area: usize) {
        if !j.f.original || self.rivais.len() != 1 {
            return;
        }
        if let Some(g) = j.f.campanha.grupo_roteiro(area, self.ativo().id) {
            for n in &g[1..] {
                let (r, c) = Rival::novo(j, area, n.id, n.p, self.ilha);
                self.rivais.push(r);
                self.lados.push(c);
            }
            self.proximidade = vec![1, 2, 3];
            self.abrir_pista(j);
        }
    }
    pub(crate) fn reunir(&mut self, j: &Jogo, extras: &[crate::elenco::Npc], parceiro: P) {
        let Some(area) = self.ilha else { return };
        if !j.f.original
            || self.solo
            || self.quadro != 0
            || self.rivais.len() != 1
            || crate::campanha::adversario(area, self.ativo().id).is_some()
        {
            return;
        }
        for n in extras {
            if self.rivais.len() == 3 {
                break;
            }
            if !n.combate
                || !n.disponivel(area, &j.f.derrotou)
                || crate::campanha::adversario(area, n.id).is_some()
                || self.rivais.iter().any(|r| {
                    crate::elenco::encontro(r.id, r.pos) == crate::elenco::encontro(n.id, n.p)
                })
            {
                continue;
            }
            let (r, c) = Rival::novo(j, area, n.id, n.p, self.ilha);
            self.rivais.push(r);
            self.lados.push(c);
        }
        self.abrir_pista(j);
        // A ordem do mapa identifica os rivais. A simulação da arena
        // recalcula a proximidade a cada passo após o contato inicial.
        self.proximidade = (1..=self.rivais.len()).collect();
        self.proximidade.sort_by(|&a, &b| {
            crate::jogo::dist(parceiro, self.rivais[a - 1].pos)
                .total_cmp(&crate::jogo::dist(parceiro, self.rivais[b - 1].pos))
        });
    }

    fn vivo(&self, i: usize) -> bool {
        i == 0 || self.rivais[i - 1].pv > 0
    }
    fn sobreviventes(&self) -> usize {
        self.rivais.iter().filter(|n| n.pv > 0).count()
    }
    fn mudar_alvo(&mut self) {
        if !self.lados[0].estado.obedece() {
            return;
        }
        let novo = match self.sobreviventes() {
            3 if self.anterior.is_none() => Some(self.proximidade[0]),
            3 => (1..=3).find(|&i| i != self.foco && Some(i) != self.anterior),
            2 => (1..=self.rivais.len()).find(|&i| i != self.foco && self.vivo(i)),
            _ => None,
        };
        if let Some(i) = novo {
            self.anterior = Some(if self.anterior.is_none() {
                i
            } else {
                self.foco
            });
            self.foco = i;
            self.ordem = Ordem::Alvo;
            self.defesa = false;
            if self.fase == 0 {
                self.ativo = i;
            }
        }
    }
    fn revisar_alvos(&mut self, j: &Jogo) {
        if self
            .contra
            .is_some_and(|(i, o)| !self.vivo(i) || !self.vivo(o))
        {
            self.contra = None
        }
        if !self.vivo(self.foco) {
            self.selecionar_alvo(j);
        }
        if !self.vivo(self.foco) {
            if let Some(&i) = self.proximidade.iter().find(|&&i| self.vivo(i)) {
                self.foco = i;
            }
        }
        if self.fase == 0 {
            self.ativo = self.foco;
        }
    }

    // BTL_selectFighterTarget e BTL_calculateTargetScore. O disco usa
    // PV e DEF do próprio parceiro no cálculo, e a afinidade do oponente.
    fn selecionar_alvo(&mut self, j: &Jogo) {
        if self.sobreviventes() < 2
            || self.ordem == Ordem::Alvo
            || self.contra.is_some_and(|(i, _)| i == 0)
            || !self.lados[0].estado.obedece()
        {
            return;
        }
        let int = self.lados[0].int;
        if int < 150 {
            if let Some(&i) = self.proximidade.iter().find(|&&i| self.vivo(i)) {
                self.foco = i;
            }
            return;
        }
        if int < 300 && self.vivo(self.foco) {
            return;
        }
        if int >= 300 {
            let afetados: Vec<_> = (1..self.lados.len())
                .filter(|&i| self.vivo(i) && self.condicao(i) > 0)
                .collect();
            if !afetados.is_empty() {
                self.foco = afetados[if afetados.len() == 1 {
                    0
                } else {
                    self.aleatorio(afetados.len() as i32) as usize
                }];
                return;
            }
        }
        let r = &j.regras;
        let afinidade = |id: u32| r.especies[id as usize].afinidades[0];
        let pontuar = |i: usize| {
            let mult = r
                .fatores
                .get(afinidade(j.f.amigo))
                .and_then(|linha| linha.get(afinidade(self.rivais[i - 1].id)))
                .copied()
                .unwrap_or(10);
            let peso = match mult {
                20 => 2,
                15 => 5,
                5 => 15,
                2 => 20,
                n => n,
            };
            j.f.pv * 100 / j.f.max.max(1) + peso * (self.lados[0].def * 100 / 999) / 10
        };
        if let Some(i) = (1..self.lados.len())
            .filter(|&i| self.vivo(i) && i != self.foco)
            .min_by_key(|&i| pontuar(i))
        {
            if !self.vivo(self.foco) || pontuar(self.foco) - pontuar(i) >= 40 {
                self.foco = i;
            }
        }
    }
    fn atacar_quem(&self, i: usize) -> usize {
        if let Some((ator, alvo)) = self.contra {
            if ator == i && self.lados[i].estado.obedece() {
                return alvo;
            }
        }
        if i == 0 {
            self.foco
        } else {
            0
        }
    }
    fn atacante(&self) -> usize {
        if self.fase == 2 {
            self.ativo
        } else {
            0
        }
    }
}
#[cfg(test)]
mod testes_de_formacao {
    use super::testes::{batalha, quadro};
    use super::*;

    fn gelo(int: i32, qtd: usize) -> Jogo {
        let mut j = batalha(int);
        j.f.original = true;
        j.f.minutos = 480.;
        j.modo = Modo::Atlas;
        let n = j.elenco.em(102, 8);
        let mut l = Duelo::novo(&j, n[0].id, n[0].p, 0, Some(102));
        l.reunir(&j, &n[1..qtd], n[1].p);
        assert_eq!(l.rivais.len(), qtd);
        j.luta = Some(l);
        j
    }
    #[test]
    fn troca_so_com_int_300_e_apenas_entre_sobreviventes() {
        let j = gelo(299, 2);
        assert!(!j.luta.unwrap().ordens.contains(&Ordem::Alvo));
        let mut j = gelo(300, 3);
        let mut s = Som::silencioso();
        for k in [ESQ, ESQ] {
            quadro(&mut j, &mut s, k)
        }
        for alvo in [2, 1, 3, 2] {
            quadro(&mut j, &mut s, OK);
            let l = j.luta.as_ref().unwrap();
            assert_eq!(l.foco, alvo);
            assert_eq!(l.oponentes().iter().filter(|n| n.alvo).count(), 1);
        }
        j.luta.as_mut().unwrap().rivais[1].pv = 0;
        quadro(&mut j, &mut s, 0);
        let primeiro = j.luta.as_ref().unwrap().foco;
        assert_ne!(primeiro, 2);
        quadro(&mut j, &mut s, OK);
        assert_eq!(j.luta.as_ref().unwrap().foco, 4 - primeiro);
        assert!(j.f.derrotou.is_empty());
    }
    #[test]
    fn troca_nao_desvia_projetil_nem_contra_ataque() {
        let mut j = gelo(500, 2);
        let mut l = j.luta.take().unwrap();
        l.fase = 1;
        l.atual = 2;
        l.lados[1].ritmo = 0;
        l.mudar_alvo();
        assert_eq!((l.foco, l.ativo), (2, 1));
        l.acertar(&mut j, &mut Som::silencioso());
        assert!(l.rivais[0].pv < 2600);
        assert_eq!(l.rivais[1].pv, 2900);
        l.contra = Some((0, 1));
        l.lados[0].espera = 0;
        l.quadro = 45;
        l.fase = 0;
        l.escolher(&j);
        assert_eq!((l.ativo, l.atual, l.foco), (1, 45, 2));
    }
    #[test]
    fn pm_e_espera_independentes_e_uma_cobranca_por_area() {
        let mut j = gelo(500, 3);
        let mut l = j.luta.take().unwrap();
        let mut s = Som::silencioso();
        let pm = j.f.pm;
        l.fase = 1;
        l.atual = 3;
        for c in &mut l.lados[1..] {
            c.ritmo = 0;
        }
        l.acertar(&mut j, &mut s);
        assert!(l.danos[1..].iter().all(|d| *d > 0));
        assert_eq!(j.f.pm, pm - j.regras.golpes[3].pm);
        assert_eq!(l.ganhos.ataques, 1);
        l.fase = 2;
        l.ativo = 3;
        l.atual = 16;
        l.acertar(&mut j, &mut s);
        assert_eq!(l.rivais[2].pm, 4100 - j.regras.golpes[16].pm);
        assert_eq!(l.rivais[1].pm, 4100);
        assert!(l.lados[3].espera > 0 && l.lados[2].espera == 0);
    }
    #[test]
    fn fuga_depois_de_um_nocaute_nao_concede_vitoria() {
        let mut j = gelo(400, 3);
        let mut s = Som::silencioso();
        j.luta.as_mut().unwrap().rivais[0].pv = 0;
        // SLUS 800ABB24..84, retorno 0. A fuga também chama 800A8E78.
        // O nocaute parcial não vale prêmio nem incrementa lutas.
        let mut esperado = j.f.clone();
        esperado.criacao.felicidade -= 10;
        esperado.criacao.disciplina -= 6;
        esperado.criacao.cansaco += 7;
        quadro(&mut j, &mut s, VOLTAR);
        quadro(&mut j, &mut s, OK);
        assert!(j.luta.is_none());
        assert_eq!(j.modo, Modo::Atlas);
        // Às 8h a refeição prevista para as 9h passa a ser às 8h45.
        // Comparar toda a ficha, inclusive o saldo e o contador de lutas.
        assert_eq!(esperado.minutos, 480.);
        let mut esperado = serde_json::to_value(esperado).unwrap();
        esperado["minutos"] = serde_json::json!(500.);
        esperado["criacao"]["total"] = serde_json::json!(20);
        esperado["criacao"]["sanitario"] = serde_json::json!(220);
        esperado["criacao"]["agenda_fome"] = serde_json::json!({"hora":9, "faltam":25});
        assert_eq!(esperado, serde_json::to_value(&j.f).unwrap());
        assert!(j.f.no_chao.is_empty());
    }
    #[test]
    fn custo_da_fuga_e_da_vitoria_com_um_pm_e_sem_pm() {
        for pm in [0, 1] {
            let extra = if pm == 0 { 10 } else { 0 };
            for fuga in [true, false] {
                let mut j = gelo(400, 2);
                let mut s = Som::silencioso();
                j.f.pm = pm;
                if fuga {
                    quadro(&mut j, &mut s, VOLTAR);
                    quadro(&mut j, &mut s, OK);
                } else {
                    let mut l = j.luta.take().unwrap();
                    for r in &mut l.rivais { r.pv = 0; }
                    l.concluir(&mut j, &mut s);
                    j.luta = Some(l);
                    quadro(&mut j, &mut s, OK);
                }
                assert!(j.luta.is_none());
                let c = &j.f.criacao;
                assert_eq!((c.lutas, c.felicidade, c.disciplina, c.cansaco),
                    if fuga { (0, 40, 44, 7 + extra) } else { (1, 52, 50, 5 + extra) });
                assert_eq!(j.f.vidas(), 3);
            }
        }
    }
    #[test]
    fn teto_de_bits_sem_repetir_vitoria_no_resultado() {
        let mut j = gelo(400, 3);
        j.f.dinheiro = 999980;
        let mut s = Som::silencioso();
        for r in &mut j.luta.as_mut().unwrap().rivais {
            r.pv = 0
        }
        for _ in 0..90 {
            quadro(&mut j, &mut s, 0);
        }
        assert_eq!(j.f.dinheiro, 999999);
        assert_eq!(j.f.criacao.lutas, 1);
        assert_eq!(j.f.derrotou.len(), 3);
        assert!(j.luta.as_ref().unwrap().msg.contains("+19 Bits"));
    }
    #[test]
    fn queda_fica_no_campo_ate_haver_espaco() {
        let mut j = gelo(100, 2);
        let p = (100., 180.);
        bolsa::deixar_premio(&mut j, 102, 94, p, 10);
        assert!(j.f.no_chao.is_empty());
        bolsa::deixar_premio(&mut j, 102, 94, p, 9);
        assert_eq!(j.f.no_chao.len(), 1);
        assert!(bolsa::mudar(&mut j.f, 5, 99));
        bolsa::recolher(&mut j, 0);
        assert_eq!(j.f.no_chao.len(), 1);
        assert!(bolsa::mudar(&mut j.f, 5, -1));
        bolsa::recolher(&mut j, 0);
        assert!(j.f.no_chao.is_empty());
        assert_eq!(bolsa::quantidade(&j.f, 5), 99);
    }
}
