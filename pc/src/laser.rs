//! Heat Laser, EFE 261. Preparação q1..20, lançamento q21 e seleção q35.
//! O filho guarda origem e rumo mesmo quando o ator já mudou de pose.
#[derive(Clone, Copy, Default)]
pub(super) struct Laser {
    pub origem: [i32; 3],
    pub rumo: i32,
    /// Idade do filho físico, 1..14. Os clarões têm vida própria.
    pub idade: i32,
    /// Último ciclo inclusive. No q35 processe a fila antes de remover.
    pub fim: Option<i32>,
    pub impactos: [[i32; 3]; 4],
}

impl Laser {
    /// Chamar uma vez por ciclo, desde q1 do ataque. Em q21 a origem é a
    /// posição mundial da junta de emissão após a passada do autor.
    /// Em q35 alvos contém a junta 1 mundial fechada em q34 e o rumo de q35.
    /// Excluir o autor, ausentes, inativos, mortos e inelegíveis, manter aliados.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        origem: [i32; 3],
        rumo: i32,
        marcados: u8,
        alvos: [Option<([i32; 3], i32)>; 4],
    ) -> u8 {
        self.impactos = [[0; 3]; 4];
        if self.fim.is_some() {
            return 0;
        }
        if q <= 21 && interrompido {
            self.fim = Some(q);
            return 0;
        }
        if q == 21 {
            self.origem = origem;
            self.rumo = rumo;
            self.idade = 1;
        } else if self.idade != 0 {
            if q < 35 {
                self.idade = q - 20;
            } else {
                self.fim = Some(q);
                self.idade = 0;
                if q != 35 {
                    return 0;
                }
                let mut fila = 0;
                for (i, alvo) in alvos.into_iter().enumerate() {
                    if marcados & (1 << i) != 0 {
                        continue;
                    }
                    if let Some((osso, ang)) = alvo {
                        // API 08. Mesmo avanço de 25 do Perfume e da Nevasca.
                        self.impactos[i] = super::Perfume::ponto(osso, ang);
                        fila |= 1 << i;
                    }
                }
                return fila;
            }
        }
        0
    }
}

#[cfg(test)]
mod testes {
    use super::Laser;
    #[test]
    fn soco_antes_e_depois_da_emissao() {
        for (corte, fim, esperado) in [
            (12, 12, 0),
            (21, 21, 0),
            (22, 35, 2),
            (35, 35, 2),
            (50, 35, 2),
        ] {
            let mut f = Laser::default();
            for q in 1..=37 {
                let mask = f.passo(
                    q,
                    q >= corte,
                    [q, 3, 8],
                    q,
                    0,
                    [None, Some(([800, -97, 1299], 2986)), None, None],
                );
                assert_eq!(mask, if q == 35 { esperado } else { 0 });
                if q >= 21 && corte > 21 {
                    assert_eq!((f.origem, f.rumo), ([21, 3, 8], 21));
                }
                if mask != 0 {
                    assert_eq!(f.impactos[1], [824, -97, 1302]);
                }
                if q >= fim {
                    assert_eq!((f.fim, f.idade), (Some(fim), 0));
                }
            }
        }
    }
    #[test]
    fn ignora_distancia_filtra_so_a_marca() {
        let mut f = Laser::default();
        for q in 1..=35 {
            let mask = f.passo(
                q,
                false,
                [0; 3],
                0,
                4,
                [
                    Some(([-9000, 5000, -9999], 0)),
                    None,
                    Some(([10, 1, 10], 3072)),
                    Some(([0, -100, 0], 1024)),
                ],
            );
            assert_eq!(mask, if q == 35 { 9 } else { 0 });
        }
        assert_eq!(
            f.impactos,
            [[-9000, 5000, -10024], [0; 3], [0; 3], [-25, -100, 0]]
        );
    }
}
