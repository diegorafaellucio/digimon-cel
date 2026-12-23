// Refeições de campo após uma vitória ou uma fuga na edição USA.
// 8013849E conta até o pedido. 801384A0 é o prazo para atendê-lo.
// Guardar a hora nominal 8013849A evita pedir de novo ao chegar a ela.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct AgendaFome {
    hora: u8,
    faltam: u16,
}

impl AgendaFome {
    // SLUS 800A4A08..4D98. Na infância escolhe o próximo múltiplo
    // pelo relógio. Depois, procura uma hora posterior à nominal e
    // à atual. Esgotada a lista, tenta o restante do dia e o seguinte.
    fn proxima(agora: u32, forma: &Forma, r: &Rotina, ultima: Option<u8>) -> Option<Self> {
        let minuto = (agora % 1440) as u16;
        let h = (minuto / 60) as u8;
        let hora = match forma.nivel {
            1 => (h / 2 * 2 + 2) % 24,
            2 => (h / 3 * 3 + 3) % 24,
            _ => {
                let depois = |limite| r.horas.iter().copied().find(|&hora| hora > limite);
                depois(h.max(ultima.unwrap_or(h)))
                    .or_else(|| depois(h))
                    .or_else(|| r.horas.first().copied())?
            }
        };
        let faltam = (1440 + u16::from(hora) * 60 - minuto) % 1440;
        Some(Self {
            hora,
            faltam: if faltam == 0 { 1440 } else { faltam },
        })
    }
}

impl Criacao {
    // Só reter o desvio enquanto o horário calculado diferir da grade.
    fn fechar_refeicao(&mut self, agora: u32) {
        self.refeicao = 0;
        let Some(anterior) = self.agenda_fome.take() else {
            return;
        };
        let Some(f) = forma(self.especie) else {
            return;
        };
        let Some(r) = &f.cuidados else {
            return;
        };
        let nova = AgendaFome::proxima(agora, f, r, Some(anterior.hora));
        if nova != AgendaFome::proxima(agora, f, r, None) {
            self.agenda_fome = nova;
        }
    }

    // Inclui os saltos de tempo. Se o salto cruzou o horário com a
    // janela fechada, o prazo de resposta começa inteiro na retomada.
    fn chegou_refeicao(&mut self, minutos: u16, nominal: bool) -> bool {
        if self.refeicao > 0 {
            return false;
        }
        if let Some(a) = &mut self.agenda_fome {
            a.faltam = a.faltam.saturating_sub(minutos);
            a.faltam == 0
        } else {
            nominal
        }
    }
}

impl Ficha {
    // 800ABB74 e 800ABC08 chamam 800A8E78 uma vez. 800A8F28
    // deduz 15 da espera, mesmo quando a energia ainda é suficiente.
    // Durante um pedido o contador inativo será refeito ao encerrá-lo.
    // O salto civil comum aos resultados (800ABCCC) é independente.
    pub(crate) fn antecipar_refeicao(&mut self) {
        if !self.original || self.ciclo.pendente.is_some() || self.criacao.refeicao > 0 {
            return;
        }
        let Some(f) = forma(self.amigo) else {
            return;
        };
        let Some(r) = f.cuidados.as_ref() else {
            return;
        };
        let c = &mut self.criacao;
        if c.agenda_fome.is_none() {
            c.agenda_fome = AgendaFome::proxima(self.minutos as u32, f, r, None);
        }
        if c.chegou_refeicao(15, false) {
            c.refeicao = 90;
        }
    }
}
include!("salto_batalha.rs");
#[cfg(test)]
mod testes_fome_pos_combate {
    use super::*;
    fn greymon(agora: f32) -> Ficha {
        let mut f = Ficha::default();
        f.amigo = 5;
        f.original = true;
        f.minutos = agora;
        f.preparar_criacao();
        f.criacao.energia = rotina(5).unwrap().limiar - 1;
        f
    }
    fn depois(f: &mut Ficha, n: u32) {
        f.minutos = (f.minutos + n as f32) % 1440.;
        f.tempo_criacao(n as f32);
    }
    #[test]
    fn limites_do_pedido_e_da_resposta() {
        for (hora, espera) in [(644.9, 1), (645., 0), (646., 0), (659., 0), (660., 285)] {
            let mut f = greymon(hora);
            let antes = (f.criacao.energia, f.criacao.erros, f.dia, f.longevidade());
            f.antecipar_refeicao();
            assert_eq!(f.criacao.agenda_fome.unwrap().faltam, espera);
            assert_eq!(f.pede_comida(), espera == 0);
            assert_eq!(
                antes,
                (f.criacao.energia, f.criacao.erros, f.dia, f.longevidade())
            );
            assert_eq!(f.minutos, hora);
        }
        let mut f = greymon(630.);
        f.antecipar_refeicao();
        f.antecipar_refeicao();
        assert_eq!(f.criacao.refeicao, 90);
        depois(&mut f, 53);
        assert_eq!(f.criacao.refeicao, 37);
        f.antecipar_refeicao();
        assert_eq!(f.criacao.refeicao, 37);
        depois(&mut f, 36);
        assert_eq!(f.criacao.erros, 0);
        depois(&mut f, 1);
        assert_eq!(f.criacao.erros, 1);
        depois(&mut f, 1);
        assert_eq!(f.criacao.erros, 1);
    }
    #[test]
    fn refeicao_atendida_cedo_nao_repete_as_onze() {
        let mut f = greymon(630.);
        f.antecipar_refeicao();
        depois(&mut f, 14);
        assert!(!f.pede_comida());
        depois(&mut f, 1);
        assert!(f.pede_comida());
        f.ingerir(38);
        assert!(!f.pede_comida());
        assert_eq!(f.criacao.agenda_fome.unwrap().hora, 16);
        depois(&mut f, 15);
        assert_eq!(f.criacao.refeicao, 0);
        f.criacao.energia = rotina(5).unwrap().limiar - 1;
        depois(&mut f, 299);
        assert!(!f.pede_comida());
        depois(&mut f, 1);
        assert!(f.pede_comida());
    }
    #[test]
    fn fome_com_energia_alta_despertar_e_troca_de_forma() {
        let mut f = greymon(645.);
        f.criacao.energia = rotina(5).unwrap().energia;
        f.antecipar_refeicao();
        assert!(!f.pede_comida());
        assert_eq!(f.criacao.refeicao, 90);
        f.dormir(120, 120, 765);
        assert_eq!(f.criacao.refeicao, 0);
        assert_eq!(f.criacao.agenda_fome, None);
        f.antecipar_refeicao();
        f.criacao.associar(3, 765);
        assert_eq!(f.criacao.agenda_fome, None);
    }
    #[test]
    fn horario_de_bebe_virada_transferencia_e_carta_antiga() {
        for (id, hora) in [(1, 10), (2, 9), (3, 9), (5, 11)] {
            let f = forma(id).unwrap();
            assert_eq!(
                AgendaFome::proxima(480, f, f.cuidados.as_ref().unwrap(), None)
                    .unwrap()
                    .hora,
                hora
            );
        }
        let mut f = greymon(1439.);
        let antiga = serde_json::to_value(&f).unwrap();
        assert!(antiga["criacao"].get("agenda_fome").is_none());
        f = serde_json::from_value(antiga).unwrap();
        f.antecipar_refeicao();
        assert_eq!(f.criacao.agenda_fome.unwrap().faltam, 106);
        f = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
        f.preparar_criacao();
        depois(&mut f, 105);
        assert!(!f.pede_comida());
        depois(&mut f, 1);
        assert_eq!(f.criacao.refeicao, 90);
    }
    #[test]
    fn turno_de_balcao_descanso_e_treino_sem_credito_de_duelo() {
        let mut f = greymon(615.);
        f.original = false;
        f.antecipar_refeicao();
        assert_eq!(f.criacao.agenda_fome, None);
        f.original = true;
        f.antecipar_refeicao();
        f.turno_balcao();
        assert_eq!(f.criacao.refeicao, 90);
        f = greymon(600.);
        f.antecipar_refeicao();
        f.repousar();
        assert_eq!(f.criacao.refeicao, 75);
        let mut g = greymon(600.);
        g.repousar();
        assert_eq!(g.criacao.refeicao, 90);
    }
}
