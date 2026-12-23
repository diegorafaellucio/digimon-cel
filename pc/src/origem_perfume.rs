//! Charm Perfume (36). A origem acompanha a junta do emissor de q6 até q21.
//! Para conferir, execute node pc/origem-perfume.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_perfume.in");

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
    fn perfume_usa_os_pes_do_proprio_ciclo() {
        for (id, q, x, z, esperado) in [
            (10, 6, 1474, 1305, (1462, -373, 1350)),
            (10, 21, 1450, 1299, (1427, -499, 1253)),
            (25, 6, 1486, 1299, (1586, -171, 1296)),
            (25, 21, 1425, 1299, (1419, -218, 1297)),
        ] {
            let (dx, y, dz) = origem(id, q, 1025).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
        }
        assert_eq!(origem(25, 21, 511), Some((-5, -218, -5)));
        assert_eq!(origem(46, 6, 0), Some((0, -170, 30)));
        assert_eq!(origem(86, 21, 1025), Some((30, -170, -1)));
        assert_ne!(origem(19, 21, 0), origem(141, 21, 0));
        for q in 6..=21 {
            assert_eq!(origem(58, q, 1025), origem(175, q, 1025 - 4096));
            assert_eq!(origem(25, q, 511), origem(77, q, 511));
            assert_eq!(origem(25, q, 511), origem(99, q, 511));
        }
        for q in [i32::MIN, -1, 0, 5, 22, 36, i32::MAX] {
            assert_eq!(origem(10, q, 1025), None);
        }
        for id in [79, 93, 134, 146, 147, 150, 155, 158, 164, 169, 173, 176, usize::MAX] {
            assert_eq!(origem(id, 21, 0), None);
        }
    }

    #[test]
    fn perfume_todas_as_fichas_emissoes_e_rumos() {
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
        assert_eq!(emissoes, 320);
        assert_eq!(controle, CONTROLE);
    }
}
