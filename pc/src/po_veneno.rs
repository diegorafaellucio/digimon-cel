//! Poison Powder, RAM +EC. O desenho das motas independe do teste de dano.
//! Uma posição e uma velocidade em unidades inteiras por ciclo de 20 Hz.
use super::{aleatorio_efeito, reacao::girar};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PoVeneno {
    pub pos: [i32; 3],
    pub idade: i32,
    pub luz: i32,
    vel: [i32; 3],
}
impl PoVeneno {
    /// Chamar uma vez por emissão, com a origem mundial desse ciclo.
    /// São 11 entradas, todas já na idade 1. Usar só a sorte visual.
    pub fn emitir(origem: [i32; 3], sorte: &mut u32) -> [Self; 11] {
        std::array::from_fn(|_| {
            // EFE +A76. Yaw cheio, inclinação em ±1/8 de volta e impulso.
            let yaw = aleatorio_efeito(sorte, 4096);
            let pitch = aleatorio_efeito(sorte, 1024) - 512;
            let v = aleatorio_efeito(sorte, 20) - 100;
            // API 07: truncar primeiro a coluna da matriz em Q12.
            let [sx, cx] = girar(0, 1, pitch);
            let [x, z] = girar(0, sx, yaw);
            let mut p = Self {
                pos: origem,
                idade: 0,
                luz: 100,
                vel: [((x >> 12) * v) >> 12, (cx * v) >> 12, ((z >> 12) * v) >> 12],
            };
            p.passo();
            p
        })
    }

    /// Passo de +B0A. Atualizar antes de criar o lote seguinte. As partículas
    /// vivem mesmo se o atacante for interrompido ou o contato já tiver passado.
    pub fn passo(&mut self) -> bool {
        self.idade += 1;
        if self.vel[1] >= 0 {
            self.vel[0] = self.vel[0] * 90 / 100;
            self.vel[2] = self.vel[2] * 90 / 100;
        }
        self.pos[1] += self.vel[1];
        if self.pos[1] >= 0 {
            return false;
        }
        self.pos[0] += self.vel[0];
        self.pos[2] += self.vel[2];
        if self.idade > 65 {
            self.luz = (self.luz - 4).max(0);
        }
        self.vel[1] += (195 - self.idade * 3).max(0) / 39;
        true
    }
}

#[cfg(test)]
mod testes {
    use super::PoVeneno;
    #[test]
    fn voo_25base() {
        let mut s = 0x5eb4ba78u32;
        let mut p = PoVeneno::emitir([1473, -216, 1279], &mut s)[0];
        assert_eq!(s, 0x054aa031);
        assert_eq!(p.pos, [1531, -281, 1265]);
        assert_eq!(p.vel, [58, -61, -14]);
        for q in 2..=42 {
            assert!(p.passo());
            if q == 18 {
                assert_eq!(p.pos, [2517, -784, 1027]);
            }
            if q == 19 {
                assert_eq!(p.pos, [2569, -782, 1015]);
            }
        }
        assert_eq!(p.luz, 100);
        assert!(!p.passo());
        assert_eq!(p.pos, [2919, 24, 960]);
    }
    #[test]
    fn fim_da_luz_antes_do_solo() {
        let mut p = PoVeneno {
            pos: [1, -100, 2],
            idade: 65,
            luz: 100,
            vel: [0, 1, 0],
        };
        for i in 1..=26 {
            assert!(p.passo());
            assert_eq!(p.luz, (100 - 4 * i).max(0));
        }
    }
}
