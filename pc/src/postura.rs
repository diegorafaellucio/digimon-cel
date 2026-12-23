//! Ponto consultado pela câmera de batalha. O contador do motor aponta
//! para a próxima pose. As coordenadas da junta não acumulam frações.
use super::{delta, reacao, Pista, P};
use std::{collections::BTreeMap, sync::OnceLock};

type Banco = BTreeMap<u32, BTreeMap<u8, Vec<[i32; 3]>>>;
static BANCO: OnceLock<Banco> = OnceLock::new();

#[derive(Clone, Copy, Default)]
pub(super) struct Postura {
    pub(super) clipe: u8,
    pub(super) quadro: usize,
}

impl Postura {
    fn faixa(&self, id: u32) -> Option<&'static [[i32; 3]]> {
        let b = BANCO.get_or_init(|| {
            serde_json::from_str(include_str!("../recursos/dados/ossos-combate.json"))
                .expect("Tabela de juntas de combate")
        });
        Some(b.get(&id)?.get(&self.clipe)?.as_slice())
    }
    pub(super) fn proxima(self, id: u32, clipe: u8) -> Self {
        let mut p = Self { clipe, quadro: 2 };
        if self.clipe == clipe && self.quadro < p.faixa(id).map_or(0, |v| v.len()) {
            p.quadro = self.quadro + 1;
        }
        p
    }
    pub(super) fn osso(self, id: u32, p: P, alvo: P) -> [i32; 3] {
        let [x, z] = Pista::mundo_praca(p);
        let local = self
            .faixa(id)
            .and_then(|v| v.get(self.quadro.saturating_sub(2)))
            .copied()
            .unwrap_or([0, -100, 0]);
        let (dx, dz) = delta(p, alvo);
        let [rx, rz] = reacao::girar(local[0], local[2], reacao::angulo(dx, dz));
        [x + (rx >> 12), local[1], z + (rz >> 12)]
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn posicao_real_da_junta_nas_treze_escolhas() {
        let mut t = include_str!("../testes/projecao-escolhas.tsv").lines();
        let campos: Vec<_> = t.next().unwrap().split('\t').collect();
        let mut n = 0;
        // Posições de ambos os atores antes do sorteio. O teste não
        // fornece a posição da junta, apenas a confere depois da rotação.
        let alvos = include_str!("../testes/mira-escolhas.tsv").lines().skip(1);
        for (linha, mira) in t.zip(alvos) {
            let v: Vec<_> = linha.split('\t').collect();
            let ler = |k: &str| -> i32 {
                v[campos.iter().position(|&s| s == k).unwrap()]
                    .parse()
                    .unwrap()
            };
            let m: Vec<i32> = mira.split('\t').map(|c| c.parse().unwrap()).collect();
            assert_eq!(m[0], ler("ciclo"));
            let inicio = Postura {
                clipe: ler("anim_antes") as u8,
                quadro: ler("clip_antes") as usize,
            };
            let pos = |x, z| ((x - 1805) as f32, (z - 1676) as f32);
            let xyz = inicio.osso(3, pos(ler("x"), ler("z")), pos(m[1], m[2]));
            assert_eq!(xyz, [ler("osso1_x"), ler("osso1_y"), ler("osso1_z")]);
            let cam = super::super::Camera::mapa(109).unwrap();
            assert_eq!(cam.projetar(xyz, [320, 90]), [ler("tela_x"), ler("tela_y")]);
            n += 1;
        }
        assert_eq!(n, 13);
    }

    #[test]
    fn marcha_repouso_e_cansaco_tem_ciclos_distintos() {
        for (clipe, total) in [(33, 16), (34, 20), (35, 16), (36, 12)] {
            let mut p = Postura::default();
            for i in 0..total * 2 {
                p = p.proxima(3, clipe);
                assert_eq!(p.quadro, 2 + i % total);
            }
        }
    }
}
