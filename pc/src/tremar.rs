//! Tremar (40), EFE 296. A junta libera o anel em q23. A seleção de
//! alvos em q25 serve à mira inicial, não restringe as colisões das pedras.
use super::pedras::Pedras;

#[derive(Clone, Debug, Default)]
pub(super) struct Tremar {
    /// Emissão independente do gesto. Persiste até a última atualização.
    pub liberado: bool,
    /// Ponto da API05 em q23, antes de zerar o Y das pedras.
    pub centro: Option<[i32; 3]>,
    pub pedras: Pedras,
    /// Interseções geométricas neste ciclo, até mesmo em alvos marcados.
    pub cobertura: u8,
    pub impactos: [[i32; 3]; 4],
    /// Índices de entidades atingidas na ordem das pedras que as tocaram.
    /// Os primeiros fila.count_ones() valores são válidos.
    pub ordem: [usize; 4],
    pub fim: Option<i32>,
    anterior: i32,
}

impl Tremar {
    /// SLUS 800AD148, 800AD2E8. Peça 0 do alvo e dimensões integrais
    /// de SLUS 8012CECC. Os semieixos da pedra já são 80,180,80.
    pub(super) fn toca(pos: [i32; 3], pe: [i32; 3], raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 80 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 180 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 80 + (raio >> 1)
    }

    /// Uma chamada por ciclo a partir de q1 ou q2. Alvos e máscaras usam
    /// posições estáveis em ordem de entidade. Em q25 a API11 seleciona
    /// os outros participantes ativos com PV. Caixas não inclui o autor.
    /// Marcas valem na entrada da API06 de cada ciclo. A defesa anterior
    /// permite novo contato, sem marcar o restante da técnica.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        origem: [i32; 3],
        alvos: [Option<[i32; 3]>; 4],
        sorte: &mut u32,
        marcados: u8,
        mut caixas: impl FnMut([i32; 3]) -> u8,
    ) -> u8 {
        self.cobertura = 0;
        self.impactos = [[0; 3]; 4];
        self.ordem = [0; 4];
        if self.fim.is_some() || q <= self.anterior {
            return 0;
        }
        self.anterior = q;
        if !self.liberado && interrompido {
            self.fim = Some(q);
            return 0;
        }
        if q == 23 {
            self.centro = Some(origem);
            self.liberado = true;
        }
        if q < 25 {
            return 0;
        }
        if q == 25 {
            let Some(c) = self.centro else {
                self.fim = Some(q);
                return 0;
            };
            self.pedras.emitir(c, alvos, sorte);
        }
        self.pedras.passo();
        let mut remover = 0u64;
        let mut fila = 0u8;
        for (i, pedra) in self.pedras.blocos.iter().enumerate() {
            let cobertura = caixas(pedra.pos) & 15;
            self.cobertura |= cobertura;
            let livres = cobertura & !(marcados | fila);
            if livres != 0 {
                // BTL +13BC8..13C44. Marca a primeira entidade válida.
                // Uma mesma pedra não pode atingir uma segunda entidade.
                let k = livres.trailing_zeros() as usize;
                self.ordem[fila.count_ones() as usize] = k;
                self.impactos[k] = pedra.pos;
                fila |= 1 << k;
                remover |= 1 << i;
            }
        }
        self.pedras.encerrar(remover);
        // O anel encerra na sua idade 21. A última pedra pode durar
        // até a idade 39, sem caixa no ciclo do terceiro quique.
        if q >= 43 && self.pedras.blocos.is_empty() {
            self.fim = Some(q);
            self.liberado = false;
        }
        fila
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limites_inclusivos_de_agumon() {
        let pe = [800, 0, 1300];
        for p in [[940, 180, 1160], [660, -430, 1440]] {
            assert!(Tremar::toca(p, pe, 120, 250));
        }
        for p in [
            [941, 0, 1300],
            [800, 181, 1300],
            [800, -431, 1300],
            [800, 0, 1159],
        ] {
            assert!(!Tremar::toca(p, pe, 120, 250));
        }
    }

    #[test]
    fn interrupcao_antes_do_anel_impede_pedras() {
        for corte in [1, 2, 22, 23, 24, 25, 29, 67] {
            let mut t = Tremar::default();
            let mut s = 0x27c3ec84;
            for q in 1..=63 {
                let a = [None, Some([800, 0, 1300]), None, None];
                let fila = t.passo(q, q == corte, [1160, 0, 1299], a, &mut s, 0, |_| 0);
                assert_eq!(fila, 0);
                if q == 25 && corte > 23 {
                    assert_eq!(s, 0x42b2dd9b);
                    assert_eq!(t.pedras.blocos.len(), 7);
                }
            }
            assert_eq!(t.fim, Some(if corte <= 23 { corte } else { 63 }));
            assert!(!t.liberado);
            assert_eq!(t.centro.is_some(), corte > 23);
            if corte <= 23 {
                assert_eq!(s, 0x27c3ec84);
            }
        }
    }

    #[test]
    fn uma_pedra_por_alvo_e_nova_tentativa_apos_defesa() {
        let mut f = Tremar::default();
        let mut s = 0x27c3ec84;
        let a = [
            None,
            Some([800, 0, 1300]),
            Some([800, 0, 1300]),
            Some([800, 0, 1300]),
        ];
        for q in 2..25 {
            assert_eq!(
                f.passo(q, false, [1160, 0, 1299], a, &mut s, 0, |_| panic!()),
                0
            );
        }
        assert_eq!(f.passo(25, false, [0; 3], a, &mut s, 2, |_| 14), 12);
        assert_eq!(f.ordem[..2], [2, 3]);
        assert_eq!(f.pedras.blocos.len(), 7);
        let antes = s;
        assert_eq!(f.passo(25, false, [0; 3], a, &mut s, 0, |_| panic!()), 0);
        assert_eq!(s, antes);
        assert_eq!(f.passo(26, false, [0; 3], a, &mut s, 14, |_| 14), 0);
        assert_eq!(f.pedras.blocos.len(), 7);
        assert_eq!(f.passo(27, false, [0; 3], a, &mut s, 6, |_| 14), 8);
        assert_eq!(f.pedras.blocos.len(), 6);
    }
}
