//! Poop Spd Toss (50), EFE 306, edição USA. A raiz mira até q21.
//! A partir daí o objeto segue em linha reta, independente do lançador.
use super::reacao::girar;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Arremesso {
    pub centro: Option<[i32; 3]>,
    pub rumo: i32,
    pub pos: [i32; 3],
    pub idade: i32,
    pub liberado: bool,
    pub fim: Option<i32>,
    pub cobertura: u8,
    pub rastro: Option<[i32; 3]>,
    pub impacto: Option<[i32; 3]>,
    pub sons: [Option<u8>; 2],
    anterior: i32,
    passo_xz: [i32; 2],
}

impl Arremesso {
    /// EFE +4C/50/54. Passar o raio e a altura integrais da ficha.
    pub(super) fn toca(pos: [i32; 3], pe: [i32; 3], raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 100 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 700 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 100 + (raio >> 1)
    }

    /// Chamar desde q1. A origem já inclui os pés e a rotação do próprio
    /// ciclo. Caixas exclui o autor e usa os mesmos bits de marcados,
    /// em ordem crescente de entidade. O retorno tem no máximo um bit.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        origem: [i32; 3],
        rumo: i32,
        marcados: u8,
        mut caixas: impl FnMut([i32; 3]) -> u8,
    ) -> u8 {
        self.rastro = None;
        self.impacto = None;
        self.sons = [None; 2];
        self.cobertura = 0;
        if self.fim.is_some() || q <= self.anterior {
            return 0;
        }
        self.anterior = q;
        if !self.liberado {
            if interrompido || q > 21 {
                self.centro = None;
                self.fim = Some(q);
                return 0;
            }
            self.centro = Some(origem);
            self.rumo = rumo & 4095;
            self.pos = origem;
            if q == 1 {
                self.sons[0] = Some(53);
            }
            if q < 21 {
                if q % 6 == 0 {
                    self.rastro = self.centro;
                }
                return 0;
            }
            // +452 som 51. +454 libera o filho. O -55 de +6B0 é
            // descartado pelo teste de sinal em BTL_REL +19400.
            self.liberado = true;
            self.sons[0] = Some(51);
            self.passo_xz = girar(0, -1040, self.rumo).map(|v| v >> 15);
        }
        if q >= 40 {
            self.fim = Some(q);
            return 0;
        }
        self.idade = q - 20;
        self.rastro = Some(self.pos);
        self.pos[0] += self.passo_xz[0];
        self.pos[2] += self.passo_xz[1];
        // +708 API06, após o passo. A marca impede só aquela vítima.
        self.cobertura = caixas(self.pos) & 15;
        let livres = self.cobertura & !marcados;
        if livres != 0 {
            self.impacto = Some(self.pos);
            self.sons[usize::from(q == 21)] = Some(54);
            self.fim = Some(q);
        }
        livres & livres.wrapping_neg()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bordas_da_caixa_de_agumon() {
        let p = [958, 0, 1341];
        for (x, y, z, toca) in [
            (798, 950, 1501, true),
            (797, 950, 1501, false),
            (800, 951, 1300, false),
            (800, 0, 1502, false),
            (800, -700, 1300, true),
            (800, -701, 1300, false),
        ] {
            assert_eq!(Arremesso::toca(p, [x, y, z], 120, 250), toca);
        }
    }

    #[test]
    fn um_alvo_livre_em_ordem_e_sons_no_primeiro_passo() {
        for (marcas, esperado) in [(0, 2), (2, 4), (6, 8), (14, 0)] {
            let mut t = Arremesso::default();
            for q in 1..=21 {
                let fila = t.passo(q, false, [1348, 0, 1341], 1025, marcas, |p| {
                    assert_eq!(p, [1218, 0, 1341]);
                    14
                });
                assert_eq!(fila, if q == 21 { esperado } else { 0 });
                assert_eq!(
                    t.sons[0],
                    match q {
                        1 => Some(53),
                        21 => Some(51),
                        _ => None,
                    }
                );
                assert_eq!(t.sons[1], (fila != 0).then_some(54));
                assert_eq!(t.rastro.is_some(), matches!(q, 6 | 12 | 18 | 21));
            }
            assert_eq!(t.fim, (esperado != 0).then_some(21));
            assert_eq!(t.passo(21, false, [0; 3], 0, 0, |_| 15), 0);
            assert_eq!(t.sons, [None; 2]);
        }
    }

    #[test]
    fn corte_e_lancamento_independente() {
        for corte in [20, 21, 22] {
            let mut t = Arremesso::default();
            for q in 1..=40 {
                let fila = t.passo(
                    q,
                    q == corte,
                    [1348, 0, 1341],
                    if q == 21 { 1025 } else { 0 },
                    0,
                    |p| u8::from(Arremesso::toca(p, [800, 0, 1300], 120, 250)),
                );
                assert_eq!(fila, u8::from(corte > 21 && q == 23));
                assert_eq!(t.impacto.is_some(), fila != 0);
            }
            assert_eq!(t.fim, Some(if corte <= 21 { corte } else { 23 }));
        }
        let mut t = Arremesso::default();
        for q in 1..=40 {
            t.passo(q, false, [1348, 0, 1341], 1025, 1, |_| 1);
            assert_eq!(t.fim.is_some(), q == 40);
        }
        assert_eq!(t.pos, [-1122, 0, 1341]);
        assert_eq!(t.idade, 19);
        assert_eq!(t.impacto, None);
        assert_eq!(t.sons, [None; 2]);
    }
}
