//! Odor Spray (49). Uma origem para cada idade ímpar de 15 até 35.
//! Para conferir, execute node pc/origem-odor.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_odor.in");

// SLUS 8009B804..8009BA88. A ordem dos deslocamentos importa, inclusive
// nos produtos que mudam de sinal e nas articulações com três rotações.
fn rotacao(x: i32, y: i32, z: i32) -> Matriz {
    let [sx, cx] = girar(0, 1, x);
    let [sy, cy] = girar(0, 1, y);
    let [sz, cz] = girar(0, 1, z);
    let q = |u: i32, v: i32| (u * v) >> 12;
    let (a, b) = (q(cz, -sy), q(sz, -sy));
    [
        [q(cz, cy), q(-sz, cy), sy],
        [q(sz, cx) - q(a, sx), q(cz, cx) + q(b, sx), q(-cy, sx)],
        [q(sz, sx) + q(a, cx), q(cz, sx) - q(b, cx), q(cy, cx)],
    ]
}

fn produto(a: Vetor, b: Vetor) -> i32 {
    (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) >> 12
}

fn aplicar(m: Matriz, t: Vetor, v: Vetor) -> Vetor {
    std::array::from_fn(|i| t[i] + produto(m[i], v))
}

/// Retorna XYZ mundial relativo aos pés. Y negativo é para cima. Somar os
/// pés uma vez. O rumo Q12 de emissão já faz parte da cadeia de ossos.
pub(super) fn origem(id: usize, idade: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    let (juntas, ponto) = ficha(id, idade)?;
    let [sn, cs] = girar(0, 1, rumo);
    let mut m = [[cs, 0, sn], [0, 4096, 0], [-sn, 0, cs]];
    let mut t = [0; 3];
    for j in juntas {
        let [sx, sy, sz, rx, ry, rz, x, y, z] = j.map(i32::from);
        // ScaleMatrix do SLUS 8009B0C0 multiplica as colunas após a rotação.
        let r = rotacao(rx, ry, rz).map(|[a, b, c]| [a * sx >> 12, b * sy >> 12, c * sz >> 12]);
        t = aplicar(m, t, [x, y, z]);
        m = m.map(|l| std::array::from_fn(|k| produto(l, [r[0][k], r[1][k], r[2][k]])));
    }
    let [x, y, z] = aplicar(m, t, ponto);
    Some((x, y, z))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn odor_emissoes_de_nanimon_na_referencia() {
        let nuvens = [
            (1206, -45, 1299),
            (1211, -45, 1299),
            (1213, -46, 1300),
            (1210, -50, 1301),
            (1207, -55, 1302),
            (1203, -60, 1300),
            (1201, -64, 1299),
            (1200, -68, 1303),
            (1198, -73, 1302),
            (1191, -70, 1301),
            (1191, -73, 1298),
        ];
        for (q, (x, y, z)) in (15..=35).step_by(2).zip(nuvens) {
            assert_eq!(origem(53, q, 1025), Some((x - 1175, y, z - 1300)));
        }
        for q in [i32::MIN, -1, 0, 14, 16, 34, 36, 37, i32::MAX] {
            assert_eq!(origem(53, q, 1025), None);
        }
        assert_eq!(origem(11, 35, 1025), Some((18, -192, -2)));
        assert_eq!(origem(135, 35, 1025 - 4096), origem(11, 35, 1025));
        assert_eq!(origem(39, 15, 1025), Some((-37, -98, -2)));
        assert_eq!(origem(73, 15, 1025), origem(39, 15, 1025));
        assert_eq!(origem(3, 15, 1025), None);
        assert_eq!(origem(159, 15, 1025), None);
        assert_eq!(origem(usize::MAX, 15, -1), None);
    }

    #[test]
    fn odor_todas_as_fichas_emissoes_e_rumos() {
        let mut controle = 0i32;
        let mut emissoes = 0;
        for id in 0..177 {
            for idade in 0..60 {
                if ficha(id, idade).is_none() {
                    continue;
                }
                emissoes += 1;
                for rumo in 0..4096 {
                    let (x, y, z) = origem(id, idade, rumo).unwrap();
                    for v in [x, y, z] {
                        controle = controle.wrapping_mul(31).wrapping_add(v);
                    }
                }
            }
        }
        assert_eq!(emissoes, 66);
        assert_eq!(controle, CONTROLE);
    }
}
