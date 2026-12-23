//! Tear Drop (23), EFE 279. A nuvem acompanha a vítima, a gota se solta
//! no fim de q12. A caixa só é testada após cada passo de queda.
use super::reacao::girar;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Lagrima {
    pub centro: Option<[i32; 3]>,
    pub rumo: i32,
    pub pos: Option<[i32; 3]>,
    pub idade: i32,
    pub fase: i32,
    pub impacto: Option<[i32; 3]>,
    pub som: Option<u8>,
    pub liberado: bool,
    pub fim: Option<i32>,
    pub cobertura: u8,
    anterior: i32,
    velocidade: i32,
    cortou: bool,
}
impl Lagrima {
    /// SLUS 800AD148. Raio e altura vêm inteiros da ficha do alvo.
    pub(super) fn toca(pos: [i32; 3], pe: [i32; 3], raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 50 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 50 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 50 + (raio >> 1)
    }
    /// Começar em q1 para o som 59. Pé da peça 0, rumo e altura são
    /// do alvo atual. Caixas exclui o autor. Bits em ordem de entidade.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        pe: [i32; 3],
        rumo: i32,
        altura: i32,
        marcados: u8,
        mut caixas: impl FnMut([i32; 3]) -> u8,
    ) -> u8 {
        self.som = None;
        self.impacto = None;
        self.cobertura = 0;
        if self.fim.is_some() || q <= self.anterior {
            return 0;
        }
        self.anterior = q;
        self.cortou |= interrompido;
        if self.cortou || q >= 60 {
            self.centro = None;
            if !self.liberado {
                self.pos = None;
                self.idade = 0;
            }
        } else {
            let [x, z] = girar(0, -50, rumo);
            let c = [pe[0] + (x >> 12), pe[1] - altura - 500, pe[2] + (z >> 12)];
            self.centro = Some(c);
            self.rumo = (rumo + 2047).rem_euclid(4096) - 2047;
            if q == 1 {
                self.som = Some(59);
            }
            if (5..=12).contains(&q) {
                self.idade = q - 4;
                self.pos = Some([c[0], c[1] - 5 * self.idade, c[2]]);
                if q == 12 {
                    self.som = Some(36);
                    self.fase = 1;
                    self.liberado = true;
                }
            }
        }
        let mut fila = 0u8;
        if q > 12 {
            if let Some(mut p) = self.pos {
                self.idade += 1;
                if self.fase == 1 {
                    self.velocidade = (self.velocidade + 8).min(200);
                    p[1] += self.velocidade;
                    self.pos = Some(p);
                    // A API2C encerra a queda mesmo em alvo marcado.
                    // A API06 enfileira só a primeira entidade livre.
                    self.cobertura = caixas(p) & 15;
                    if self.cobertura != 0 || p[1] >= 0 {
                        let livres = self.cobertura & !marcados;
                        fila = livres & livres.wrapping_neg();
                        self.impacto = Some(p);
                        self.som = Some(37);
                        self.fase = 2;
                    }
                } else {
                    self.fase += 1;
                    if self.fase >= 7 {
                        self.pos = None;
                        self.idade = 0;
                    }
                }
            }
        }
        if self.centro.is_none() && self.pos.is_none() {
            self.liberado = false;
            self.fim = Some(q);
        }
        fila
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn fronteiras_de_agumon() {
        let p = [849, -262, 1306];
        assert!(Lagrima::toca(p, [959, 0, 1306], 120, 250));
        assert!(!Lagrima::toca(p, [960, 0, 1306], 120, 250));
        assert!(Lagrima::toca([849, -300, 1416], [849, 0, 1306], 120, 250));
        assert!(!Lagrima::toca([849, -301, 1416], [849, 0, 1306], 120, 250));
    }
    #[test]
    fn defendido_marcado_grupo_ou_solo() {
        for (cobertura, marcas, esperado) in [(14, 0, 2), (14, 2, 4), (14, 14, 0), (0, 0, 0)] {
            let mut t = Lagrima::default();
            let impacto = if cobertura == 0 { 26 } else { 23 };
            for q in 1..=60 {
                let m = t.passo(q, false, [800, 0, 1300], 2986, 250, marcas, |p| {
                    if Lagrima::toca(p, [800, 0, 1300], 120, 250) {
                        cobertura
                    } else {
                        0
                    }
                });
                assert_eq!(
                    t.som,
                    if q == 1 {
                        Some(59)
                    } else if q == 12 {
                        Some(36)
                    } else if q == impacto {
                        Some(37)
                    } else {
                        None
                    }
                );
                assert_eq!(m, if q == impacto { esperado } else { 0 });
                assert_eq!(t.impacto.is_some(), q == impacto);
                assert_eq!(t.pos.is_some(), (5..impacto + 5).contains(&q));
            }
            assert_eq!(t.fim, Some(60));
        }
    }
    #[test]
    fn janela_de_interrupcao() {
        for corte in [5, 11, 12, 13, 16] {
            let mut t = Lagrima::default();
            for q in 1..=60 {
                let m = t.passo(q, q == corte, [800, 0, 1300], 2986, 250, 0, |p| {
                    u8::from(Lagrima::toca(p, [800, 0, 1300], 120, 250))
                });
                assert_eq!(m, u8::from(corte > 12 && q == 23));
            }
            assert_eq!(t.fim, Some(if corte > 12 { 28 } else { corte }));
        }
    }
}
