//! Rastro de Poop Spd Toss. EFE 306 +4AA, até 12 vagas em +168.
//! Emitir antes de mover a bola, atualizar as vagas da lista de efeitos, inclusive a nova.
use super::aleatorio_efeito;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fumaca {
    pub(crate) pos: [i32; 3],
    pub(crate) idade: i32,
    desvio: [i32; 2],
    vaga: u8,
}

impl Fumaca {
    fn nova(pos: [i32; 3], sorte: &mut u32) -> Self {
        let desvio = std::array::from_fn(|_| aleatorio_efeito(sorte, 12) - 6);
        Self {
            pos,
            idade: 0,
            desvio,
            vaga: 0,
        }
    }

    /// Uma chamada por ciclo, mesmo após a interrupção ou o contato.
    /// Recebe a junta da preparação ou, no voo, o XYZ antes de avançar.
    pub(crate) fn atualizar(partes: &mut Vec<Self>, emissao: Option<[i32; 3]>, sorte: &mut u32) {
        if let Some(pos) = emissao {
            if partes.len() < 12 {
                let mut nova = Self::nova(pos, sorte);
                let ocupadas = partes.iter().fold(0u16, |m, p| m | (1u16 << p.vaga));
                nova.vaga = ocupadas.trailing_ones() as u8;
                // +168 aloca o menor índice livre. No voo a lista do intérprete
                // percorre 1,2,0,3..11, diferente da ordem de nascimento desde
                // o reaproveitamento da vaga 1 no quinto passo da bola.
                let voo = partes.iter().any(|p| p.vaga >= 2);
                let ordem = |vaga: u8| match (voo, vaga) {
                    (true, 1) => 0,
                    (true, 2) => 1,
                    (true, 0) => 2,
                    _ => vaga,
                };
                let indice = partes.partition_point(|p| ordem(p.vaga) < ordem(nova.vaga));
                partes.insert(indice, nova);
            }
        }
        partes.retain_mut(|p| p.passo(sorte));
    }

    fn passo(&mut self, sorte: &mut u32) -> bool {
        // Idade 13 não consome a semente, nem libera a vaga antes da emissão.
        const SUBIDA: [i32; 12] = [12, 12, 12, 11, 11, 10, 10, 10, 9, 9, 8, 8];
        if self.idade >= 12 {
            return false;
        }
        self.pos[0] += self.desvio[0] + aleatorio_efeito(sorte, 8) - 4;
        self.pos[2] += self.desvio[1] + aleatorio_efeito(sorte, 8) - 4;
        self.pos[1] -= SUBIDA[self.idade as usize];
        self.idade += 1;
        true
    }
}

#[cfg(test)]
mod testes_fumaca {
    use super::*;
    #[test]
    fn primeira_de_numemon() {
        let mut seed = 0x011d_9b69;
        let mut f = Fumaca::nova([1608, -110, 1298], &mut seed);
        assert!(f.passo(&mut seed));
        assert_eq!(f.pos, [1610, -122, 1298]);
        assert_eq!(seed, 0xdbeb_8525);
        for _ in 1..12 {
            assert!(f.passo(&mut seed));
        }
        let antes = seed;
        assert!(!f.passo(&mut seed));
        assert_eq!(seed, antes);
        assert_eq!(f.pos[1], -232);
    }
}
