// Salto comum do SLUS USA 800ABCCC após uma batalha fora de copa.
impl Ficha {
    // Vitória/fuga antecipam ainda 15 minutos. Retorna se venceu
    // o prazo de higiene, para encenar no campo sem repetir a penalidade.
    pub(crate) fn passar_tempo_batalha(&mut self, antecipar: bool) -> bool {
        if !self.original || self.ciclo.pendente.is_some() {
            return false;
        }
        let inicio = self.minutos.floor() as u32;
        let pediu = self.criacao.refeicao > 0;
        let sono = self.sono();
        if antecipar {
            self.antecipar_refeicao();
        }
        self.minutos += 20.;
        if self.minutos >= 1440. {
            // 800ABE34..8C. Reinicia os pulsos em minuto * 20, sem
            // incrementar 801384AA. nascimento é a base do cálculo idade().
            self.minutos = (self.minutos - 1440.).floor();
            self.ciclo.nascimento = self.ciclo.nascimento.saturating_add(1);
            self.dia = self.dia.saturating_add(1);
            self.feitos.fill(0);
            self.derrotou.clear();
        }
        let c = &mut self.criacao;
        c.total = c.total.saturating_add(20);
        c.fracao = self.minutos.fract();
        // 800ABD00..ABE20. Nenhum pulso de campo ou incremento de estágio.
        if inicio % 60 >= 40 {
            self.ciclo.passar(1, false, c);
            c.hora_do_despertar = None;
            if sono {
                c.saude.sono_perdido = c.saude.sono_perdido.saturating_add(1);
            }
            // A unidade do contador de lesão do disco é uma hora.
            c.passar_lesao(60);
        }
        let Some(f) = forma(self.amigo) else {
            return false;
        };
        let Some(r) = &f.cuidados else { return false };
        // 800ABE90..ABF44 distingue o pedido ANTERIOR do recém-aberto.
        if pediu {
            c.refeicao -= 20;
            if c.refeicao <= 0 {
                if c.energia < r.limiar {
                    c.erros = (c.erros + 1).min(9999);
                }
                c.fechar_refeicao(self.minutos as u32);
            }
        } else if c.refeicao == 0 {
            let nominal = c.agenda_fome.is_none()
                && AgendaFome::proxima(inicio, f, r, None).is_some_and(|a| a.faltam <= 20);
            if c.chegou_refeicao(20, nominal) {
                c.refeicao = 90;
            }
        }
        // 800ABF48..ABF90. O aviso novo só começa na retomada.
        if c.prazo > 0 {
            c.prazo -= 20;
            if c.prazo <= 0 {
                c.aliviar(r, false);
                return true;
            }
        } else {
            c.sanitario = (c.sanitario - 20).max(0);
            if c.sanitario == 0 {
                // 800ABB04, 800ABC28 e 800A7E10. O SLUS já descontou
                // a disciplina antes de abrir o aviso. No PC a perda real
                // só se efetiva em fim_de_batalha(true), após este salto.
                let disciplina = if antecipar {
                    c.disciplina
                } else {
                    (c.disciplina - 20).max(0)
                };
                c.prazo = (disciplina + 20) * 60 / 100;
            }
        }
        false
    }
}

#[cfg(test)]
mod testes_salto_pos_combate {
    use super::*;
    fn ficha(inicio: f32) -> Ficha {
        let mut f = Ficha::default();
        f.original = true;
        f.amigo = 5;
        f.minutos = inicio;
        f.preparar_criacao();
        f.criacao.energia = rotina(5).unwrap().limiar - 1;
        f
    }
    #[test]
    fn virada_de_hora_so_conta_para_vida_e_saude() {
        for (m, horas) in [(459.75, 0), (460., 1), (479.5, 1), (480., 0)] {
            let mut f = ficha(m);
            f.criacao.saude.lesao = Some(15);
            f.criacao.estagio = 71 * 60 + 59;
            f.criacao.hora_do_despertar = Some((m / 60.) as u8);
            let antes = (f.criacao.energia, f.criacao.cansaco, f.pv, f.pm);
            assert!(!f.passar_tempo_batalha(true));
            assert_eq!(antes, (f.criacao.energia, f.criacao.cansaco, f.pv, f.pm));
            assert_eq!(
                (f.minutos, f.criacao.total, f.criacao.estagio),
                (m + 20., 20, 71 * 60 + 59)
            );
            assert_eq!(f.longevidade(), 360 - horas);
            assert_eq!(f.criacao.hora_do_despertar.is_none(), horas > 0);
            assert_eq!(f.criacao.saude.lesao, Some(15 + 60 * horas as u32));
        }
    }
    #[test]
    fn meia_noite_sem_fracao_sem_idade_sem_pulso_de_quatro_horas() {
        let mut f = ficha(1420.5);
        f.dia = 30;
        f.derrotou.push((22, 5));
        f.feitos.fill(1);
        f.criacao.adoecer();
        assert!(!f.passar_tempo_batalha(false));
        assert_eq!(
            (
                f.minutos,
                f.dia,
                f.longevidade(),
                f.criacao.saude.horas_doente
            ),
            (0., 31, 359, 2)
        );
        assert!(f.derrotou.is_empty() && f.feitos.iter().all(|&v| v == 0));
        assert_eq!(f.criacao.saude.sono_perdido, 1);
    }
    #[test]
    fn espera_de_35_ou_20_e_prazo_novo_integral() {
        for (adianta, limite) in [(true, 625.), (false, 640.)] {
            for inicio in [limite - 0.5, limite, 650.] {
                let mut f = ficha(inicio);
                assert!(!f.passar_tempo_batalha(adianta));
                assert_eq!(f.criacao.refeicao, if inicio < limite { 0 } else { 90 });
                if inicio < limite {
                    f.minutos += 1.;
                    f.tempo_criacao(1.);
                    assert_eq!(f.criacao.refeicao, 90);
                }
            }
        }
    }
    #[test]
    fn pedido_aberto_e_higiene_so_vencem_uma_vez() {
        for prazo in [1, 20, 21, 37] {
            for falta in [false, true] {
                let mut f = ficha(630.);
                f.criacao.refeicao = prazo;
                f.criacao.prazo = prazo;
                if !falta {
                    f.criacao.energia = rotina(5).unwrap().limiar;
                }
                assert_eq!(f.passar_tempo_batalha(true), prazo <= 20);
                let c = &f.criacao;
                assert_eq!(c.refeicao, (prazo - 20).max(0));
                assert_eq!(c.prazo, (prazo - 20).max(0));
                assert_eq!(
                    c.erros,
                    if prazo <= 20 {
                        if falta {
                            2
                        } else {
                            1
                        }
                    } else {
                        0
                    }
                );
            }
        }
        let mut f = ficha(640.);
        f.criacao.sanitario = 1;
        assert!(!f.passar_tempo_batalha(false));
        assert_eq!(f.criacao.prazo, 30);
    }
    #[test]
    fn livre_e_derrota_pendente_nao_somam_tempo() {
        let mut f = ficha(630.);
        f.original = false;
        assert!(!f.passar_tempo_batalha(true));
        f.original = true;
        f.fim_de_batalha(true);
        assert!(!f.passar_tempo_batalha(false));
        assert_eq!(f.minutos, 630.);
        assert_eq!(f.vidas(), 2);
        assert!(f.sobreviver());
        assert_eq!(f.minutos, 630.);
    }
}
