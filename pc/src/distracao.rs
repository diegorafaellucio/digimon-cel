//! Distração periódica da IA. Um ciclo corresponde a 1/20 s.
//! A verificação usa o relógio global, mesmo enquanto outro golpe está em curso.
#[derive(Clone, Copy, Default)]
pub(super) struct Distracao {
    restante: u8,
    pausa: bool,
}

impl Distracao {
    // None poupa o sorteio. Mesmo probabilidade zero consome um sorteio
    // quando chega o ciclo previsto pelo nível de inteligência.
    pub(super) fn chance(ciclo: u32, int: i32, disciplina: Option<i32>) -> Option<i32> {
        if ciclo == 0 || !(0..=300).contains(&int) || ciclo % ((int as u32 / 2 + 1) * 20) != 0 {
            return None;
        }
        Some(disciplina.map_or((300 - int) / 4, |d| (70 - d).max(0)))
    }
    pub(super) fn iniciar(&mut self) {
        self.restante = 100;
    }
    pub(super) fn ativa(&self) -> bool {
        self.restante > 0
    }
    pub(super) fn limpar(&mut self) {
        self.restante = 0;
        self.pausa = false;
    }
    pub(super) fn quadro(&self) -> Option<u8> {
        // Relógio bruto do clipe 19. Cada espécie aplica seu ponto de
        // repetição ao montar a pose, começando no quadro 2.
        self.pausa.then(|| 101 - self.restante)
    }
    pub(super) fn pausado(&self) -> bool {
        self.pausa
    }
    // O golpe e as reações têm prioridade. No último ciclo distraído
    // a execução permanece suspensa até o ciclo seguinte.
    pub(super) fn consumir(&mut self, ocupado: bool) -> bool {
        self.pausa = self.ativa() && !ocupado;
        if !self.pausa {
            return false;
        }
        self.restante -= 1;
        true
    }
}

#[cfg(test)]
mod testes {
    use super::Distracao;
    #[test]
    fn gatilhos_de_mayo00() {
        assert_eq!(Distracao::chance(519, 50, None), None);
        assert_eq!(Distracao::chance(520, 50, None), Some(62));
        assert_eq!(Distracao::chance(720, 70, Some(50)), Some(20));
        assert_eq!(Distracao::chance(1440, 70, Some(95)), Some(0));
        assert_eq!(Distracao::chance(3020, 300, None), Some(0));
        assert_eq!(Distracao::chance(3020, 301, None), None);
        assert_eq!(Distracao::chance(0, 50, None), None);
    }
    #[test]
    fn controle_de_agumon_adiamento_e_impacto() {
        for (inicio, livre, acerto) in [(520, 546, 617), (720, 727, 761)] {
            let mut d = Distracao::default();
            d.iniciar();
            for _ in inicio..livre {
                assert!(!d.consumir(true));
            }
            assert_eq!(d.restante, 100);
            for _ in livre..=acerto {
                assert!(d.consumir(false));
            }
            assert_eq!(d.restante, 100 - (acerto - livre + 1) as u8);
            assert!(d.ativa());
            d.limpar();
            assert!(!d.ativa());
        }
    }
    #[test]
    fn novo_gatilho_reinicia_cem_ciclos_uteis() {
        let mut d = Distracao::default();
        d.iniciar();
        for _ in 0..40 {
            assert!(d.consumir(false));
        }
        d.iniciar();
        for _ in 0..100 {
            assert!(d.consumir(false));
        }
        assert!(!d.consumir(false));
        assert!(!d.ativa());
    }
}
