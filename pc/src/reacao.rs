//! Reação ao impacto. Os canais da raiz e as tabelas de ângulos vêm de
//! pc/exportar-reacao.mjs. O eixo frontal do ator é -Z.
use std::{collections::BTreeMap, sync::OnceLock};

type Faixas = BTreeMap<u16, BTreeMap<u8, Vec<[i32; 2]>>>;
static FAIXAS: OnceLock<Faixas> = OnceLock::new();
// SLUS 8011FA1C, 512 entradas de arco-tangente. Em seguida, os 4096
// pares seno/cosseno Q12 da tabela em 80117960, ambos little-endian.
const ANGULOS: &[u8; 17408] = include_bytes!("../recursos/dados/angulos-reacao.bin");

fn valor(p: usize) -> i32 {
    i32::from(i16::from_le_bytes([ANGULOS[p], ANGULOS[p + 1]]))
}

/// Rumo para o ponto relativo (dx,dz), em voltas de 4096 unidades.
/// O clipe 40 olha para o contato. O 41 usa o vetor oposto.
pub(super) fn angulo(dx: f32, dz: f32) -> i32 {
    // _atan(dz,dx), SLUS 800A37FC. Arredondar diferenças de posições
    // do plano contínuo para as coordenadas inteiras do mapa.
    let dx = i64::from(dx.round() as i32);
    let dz = i64::from(dz.round() as i32);
    let (x, z) = (dx.abs(), dz.abs());
    let indice = (x.min(z) * 512 / x.max(z).max(1)).min(511);
    let mut a = valor(2 * indice as usize);
    if x > z {
        a = 1023 - a;
    }
    if dz < 0 {
        a = 2048 - a;
    }
    if dx < 0 {
        a = -a;
    }
    (a + 2048) & 4095
}

pub(super) fn girar(x: i32, z: i32, angulo: i32) -> [i32; 2] {
    let p = 1024 + (angulo & 4095) as usize * 4;
    let (sn, cs) = (valor(p), valor(p + 2));
    [x * cs + z * sn, z * cs - x * sn]
}

/// Incremento mundial em unidades inteiras do mapa. Começar com [0; 2]
/// a cada impacto e aplicar o índice zero no ciclo seguinte. Em caso
/// de colisão, descartar tanto o passo quanto a nova fração, mas consumir
/// o índice. None significa fim da faixa ou ausência do clipe original.
pub(super) fn movimento(
    ator: u16,
    clipe: u8,
    indice: usize,
    angulo: i32,
    resto: &mut [i32; 2],
) -> Option<[i32; 2]> {
    let banco = FAIXAS.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/reacao-combate.json"))
            .expect("Dados de reação inválidos")
    });
    let &[x, z] = banco.get(&ator)?.get(&clipe)?.get(indice)?;
    let passo = girar(x, z, angulo);
    // SLUS 800C25C0. Da rotação Q12 à fração Q15, sem arredondar
    // componente a componente. O deslocamento aritmético também vale
    // para valores negativos, conservando a fração sempre não negativa.

    Some(std::array::from_fn(|k| {
        let acumulado = resto[k] + (passo[k] << 3);
        resto[k] = acumulado & 0x7fff;
        acumulado >> 15
    }))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cinco_reacoes_de_agumon_em_mayo00() {
        // Ciclos 12, 85, 617, 827 e 1189, captura local da edição USA.
        // Cada bit marcado é um passo barrado pelo teste de colisão do PS1.
        let casos = [
            (25., -1., 3098, 0x7fffffffe_u64, [4, -1], [32648, 26248]),
            (-39., 124., 1849, 0x7e9fdfc06, [70, -224], [10672, 26128]),
            (62., -149., 3839, 0x7fffff600, [-72, 170], [31256, 26800]),
            (63., -160., 3852, 0x7f9fff7f8, [-2, 2], [29584, 25952]),
            (52., -137., 3860, 0x7fffffe00, [-62, 163], [216, 22216]),
        ];
        for (x, z, rumo, bloqueios, fim, fracao) in casos {
            assert_eq!(angulo(x, z), rumo);
            let mut resto = [0; 2];
            let mut pos = [0; 2];
            for i in 0..41 {
                let mut proximo = resto;
                let [dx, dz] = movimento(3, 40, i, rumo, &mut proximo).unwrap();
                if bloqueios & (1 << i) == 0 {
                    resto = proximo;
                    pos[0] += dx;
                    pos[1] += dz;
                }
            }
            assert_eq!(pos, fim);
            assert_eq!(resto, fracao);
            assert_eq!(movimento(3, 40, 41, rumo, &mut resto), None);
            assert_eq!(resto, fracao);
        }
    }

    #[test]
    fn frente_costas_e_faixa_ausente() {
        for (clipe, z) in [(40, 380), (41, -300)] {
            let mut resto = [0; 2];
            let x: i32 = (0..41)
                .map(|i| movimento(3, clipe, i, 1024, &mut resto).unwrap()[0])
                .sum();
            assert_eq!(x, z);
            assert_eq!(resto, [0, 0]);
        }
        assert_eq!(movimento(125, 41, 0, 0, &mut [0; 2]), None);
    }
}
