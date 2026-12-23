//! Confused Storm (14), ETCHI/EFEDAT.EFE 270.
//! O ator sustenta a primeira parte. A partir de q25 o filho é independente.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Tempestade {
    /// +1F0 vivo em q1..99, a menos que uma reação o interrompa.
    pub raiz: bool,
    /// +224 vivo em q25..87, inclusive após o término do clipe do autor.
    pub liberado: bool,
    pub fim: Option<i32>,
    pub impactos: [[i32; 3]; 4],
    cortado: bool,
    consultou: bool,
}

impl Tempestade {
    /// Chamar a cada ciclo do efeito, começando em 1. Uma reação no
    /// autor corta a raiz mesmo que ele já tenha terminado o clipe.
    /// Alvos em ordem de entidade, inclusive aliados. O próprio emissor
    /// e quem não esteja ativo e com PV positivos entram como None.
    /// Para q48, usar a junta 1 do fim de q47 e o rumo atual.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        marcados: u8,
        alvos: [Option<([i32; 3], i32)>; 4],
    ) -> u8 {
        self.impactos = [[0; 3]; 4];
        if q <= 0 || self.fim.is_some() {
            return 0;
        }
        self.cortado |= interrompido;
        self.raiz = !self.cortado && q < 100;
        if q == 25 && self.raiz {
            self.liberado = true;
        }
        if q >= 88 {
            self.liberado = false;
        }
        if !self.liberado && !self.raiz {
            self.fim = Some(q);
        }
        // +E1C testa a idade 24 do filho. API11 percorre os candidatos.
        // API09 testa +53 de cada um, mesmo sem chamada anterior à API60.
        if q != 48 || !self.liberado || self.consultou {
            return 0;
        }
        self.consultou = true;
        let mut fila = 0;
        for (i, alvo) in alvos.into_iter().enumerate() {
            if marcados & (1 << i) == 0 {
                if let Some((osso, rumo)) = alvo {
                    self.impactos[i] = super::Perfume::ponto(osso, rumo);
                    fila |= 1 << i;
                }
            }
        }
        fila
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const ALVO: Option<([i32; 3], i32)> = Some(([800, -98, 1300], 2986));

    #[test]
    fn tempestade_cortes_na_raiz_e_no_filho() {
        for corte in [1, 10, 24, 25, 26, 41, 48, 49, 61, 87, 88, 89, 99, 100, 101] {
            let mut f = Tempestade::default();
            let fim = if corte <= 25 { corte } else { corte.clamp(88, 100) };
            for q in 1..=101 {
                let fila = f.passo(q, q == corte, 0, [None, ALVO, None, None]);
                assert_eq!(f.raiz, q < corte && q < 100);
                assert_eq!(f.liberado, corte > 25 && (25..88).contains(&q));
                assert_eq!(f.fim, (q >= fim).then_some(fim));
                assert_eq!(fila, if q == 48 && corte > 25 { 2 } else { 0 });
                if fila != 0 {
                    assert_eq!(f.impactos[1], [824, -98, 1303]);
                } else {
                    assert_eq!(f.impactos, [[0; 3]; 4]);
                }
            }
        }
    }

    #[test]
    fn tempestade_marca_individual_sem_repeticao() {
        for marcados in [0, 2, 4, 6, 8, 14] {
            let mut f = Tempestade::default();
            let a = [None, ALVO, ALVO, Some(([823, -176, 1420], 2986))];
            for q in 1..48 {
                assert_eq!(f.passo(q, false, 14, a), 0);
            }
            assert_eq!(f.passo(48, false, marcados, a), 14 & !marcados);
            if marcados & 8 == 0 {
                assert_eq!(f.impactos[3], [847, -176, 1423]);
            }
            assert_eq!(f.passo(48, false, 0, a), 0);
            assert_eq!(f.passo(49, false, 0, a), 0);
        }
    }
}
