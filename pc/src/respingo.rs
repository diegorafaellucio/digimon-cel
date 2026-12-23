//! Tear Drop, EFE 279 +126e (40 vagas em +188). Sem contato com a luta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Respingo {
    pub pos: [i32; 3],
    pub idade: i32,
    vel: [i32; 3],
}

// API 29, SLUS 800e4c1c. Estados independentes de rand() e dos acertos.
// A metade alta do primeiro e a baixa do segundo formam o novo valor.
fn impulso(sorte: &mut [u32; 2]) -> i32 {
    for s in sorte.iter_mut() {
        *s = s.wrapping_mul(0x41c6_50ad).wrapping_add(0x3039);
    }
    (((sorte[0] >> 16) | (sorte[1] << 16)) % 101) as i32 - 50
}
impl Respingo {
    /// Criar um por ciclo par de 2 a 14 a partir do topo do emissor.
    /// Outros 30 no ponto do impacto ou do encontro com o piso.
    pub fn novo(pos: [i32; 3], sorte: &mut [u32; 2]) -> Self {
        let x = impulso(sorte);
        let z = impulso(sorte);
        let y = impulso(sorte) - 100;
        Self {
            pos,
            idade: 0,
            vel: [x, y, z],
        }
    }

    /// Incluir os recém-criados no mesmo retain_mut. Aceleração primeiro.
    pub fn passo(&mut self) -> bool {
        self.idade += 1;
        self.vel[1] += 20;
        for (p, v) in self.pos.iter_mut().zip(self.vel) {
            *p += v;
        }
        self.pos[1] <= 0 && self.idade <= 10
    }
}
#[cfg(test)]
mod provas_respingo {
    use super::*;
    const INICIO: [u32; 2] = [0xf1e3_ac68, 0xf046_eced];

    #[test]
    fn frio_23base_q2_a_q12() {
        let mut s = INICIO;
        let mut p = Respingo::novo([1300, -380, 1300], &mut s);
        assert_eq!(s, [0x01bd_2227, 0xa8cb_53f0]);
        assert!(p.passo());
        assert_eq!(p.pos, [1260, -447, 1257]);
        for _ in 2..=10 {
            assert!(p.passo());
        }
        assert_eq!(p.pos, [900, -150, 870]);
        assert!(!p.passo());
    }

    #[test]
    fn trinta_no_piso_49grpmira() {
        let mut s = INICIO;
        for _ in 0..7 {
            Respingo::novo([0; 3], &mut s);
        }
        assert_eq!(s, [0x6627_9cad, 0x04ff_f2de]);
        let mut grupo: Vec<_> = (0..30)
            .map(|_| Respingo::novo([238, 110, -602], &mut s))
            .collect();
        assert_eq!(s, [0xc95f_5f5b, 0xa231_ef54]);
        grupo.retain_mut(Respingo::passo);
        assert_eq!(grupo.len(), 14);
        for _ in 0..10 {
            grupo.retain_mut(Respingo::passo);
        }
        assert!(grupo.is_empty());
    }
}
