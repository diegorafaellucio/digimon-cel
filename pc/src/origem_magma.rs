//! Magma Bomb (4). A origem é a última pose antes da emissão, idade 26.
//! Em q27 a bomba avança partindo do chão e do rumo preservados de q26.
//! Conferir com node pc/origem-magma.mjs --verificar --controles.
use super::reacao::girar;

type Junta = [i16; 6]; // giro local X,Y,Z e translação X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_magma.in");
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
/// pés de q26 uma vez. O rumo Q12 de q26 já faz parte da cadeia de ossos.
pub(super) fn origem(id: usize, rumo: i32) -> Option<(i32, i32, i32)> {
    let (juntas, ponto) = ficha(id)?;
    let [sn, cs] = girar(0, 1, rumo);
    let mut m = [[cs, 0, sn], [0, 4096, 0], [-sn, 0, cs]];
    let mut t = [0; 3];
    for j in juntas {
        let [rx, ry, rz, x, y, z] = j.map(i32::from);
        let r = rotacao(rx, ry, rz);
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
    fn origem_magma_anterior_ao_disparo() {
        assert_eq!(origem(3, 1025), Some((-110, -172, -1)));
        assert_eq!(origem(3, 511), Some((-79, -172, -80)));
        assert_eq!(origem(3, 511 - 4096), origem(3, 511));
        // A pose q27 de Agumon no rumo 1025 seria (-118, -178, -1).
        for id in [0, 8, 42, 65, 71, 72, 103, 104, 144, 162, usize::MAX] {
            assert_eq!(origem(id, 1025), None);
        }
        // Mesmo movimento em slots diferentes da ficha.
        for (a, b) in [(3, 84), (5, 129), (9, 133), (34, 154), (58, 175)] {
            assert_eq!(origem(a, 1025), origem(b, 1025));
        }
        assert_eq!(origem(5, 0), Some((5, -149, -245)));
        assert_eq!(origem(9, 0), Some((0, -513, -18)));
        assert_eq!(origem(10, 0), Some((-1, -435, -185)));
        assert_eq!(origem(154, 0), Some((215, -283, 204)));
    }

    #[test]
    fn origem_magma_sem_somar_o_passo_do_ciclo_27() {
        for (id, rumo, x, z, esperado) in [
            (3, 1025, 1500, 1300, (1390, -172, 1299)),
            (3, 511, 1360, 1610, (1281, -172, 1530)),
            (5, 1025, 1459, 1300, (1214, -149, 1292)),
            (9, 1025, 1450, 1299, (1432, -513, 1296)),
            (10, 1025, 1385, 1300, (1200, -435, 1300)),
        ] {
            let (dx, y, dz) = origem(id, rumo).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
        }
    }

    #[test]
    fn origem_magma_todas_as_fichas_e_rumos() {
        let mut controle = 0i32;
        let ids = [
            3, 5, 9, 10, 21, 22, 34, 36, 56, 58, 59, 69, 80, 84, 89, 97, 98, 101, 113,
            129, 133, 154, 175,
        ];
        for id in 0..177 {
            assert_eq!(ficha(id).is_some(), ids.contains(&id));
            if !ids.contains(&id) {
                continue;
            }
            for rumo in 0..4096 {
                let (x, y, z) = origem(id, rumo).unwrap();
                for v in [x, y, z] {
                    controle = controle.wrapping_mul(31).wrapping_add(v);
                }
            }
        }
        assert_eq!(controle, CONTROLE);
    }
}
