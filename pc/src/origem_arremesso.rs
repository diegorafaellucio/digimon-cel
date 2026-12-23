//! Poop Spd Toss (50). Somar uma vez os pés do emissor no ciclo atual.
//! Para conferir, execute node pc/origem-arremesso.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_arremesso.in");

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
pub(super) fn origem(id: usize, q: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    let (juntas, ponto) = ficha(id, q)?;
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
    fn arremesso_usa_a_junta_atual_e_so_os_quatro_usuarios() {
        // RAM em 11base+, 39base+ e 53base+, inclusive o último valor
        // escrito na raiz em q21, antes de o projétil percorrer 130.
        for (id, q, x, z, esperado) in [
            (11, 21, 1594, 1299, (1594, -110, 1299)),
            (39, 1, 1465, 1299, (1439, -236, 1504)),
            (39, 6, 1465, 1299, (1427, -206, 1341)),
            (39, 12, 1465, 1299, (1527, -288, 1429)),
            (39, 18, 1465, 1299, (1694, -284, 1413)),
            (39, 21, 1465, 1299, (1181, -297, 1382)),
            (53, 21, 1448, 1299, (1348, 0, 1341)),
        ] {
            let (dx, y, dz) = origem(id, q, 1025).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
        }
        for id in [73, 135, 159, 171, usize::MAX] {
            assert_eq!(origem(id, 21, 1025), None);
        }
        for q in [-1, 0, 22, 31] {
            assert_eq!(origem(39, q, 0), None);
        }
    }

    #[test]
    fn arremesso_confere_preparo_e_disparo_em_todos_os_rumos() {
        let mut controle = 0i32;
        let mut amostras = 0;
        for id in 0..177 {
            for q in 1..=21 {
                if ficha(id, q).is_none() {
                    continue;
                }
                amostras += 1;
                for rumo in 0..4096 {
                    let (x, y, z) = origem(id, q, rumo).unwrap();
                    for v in [x, y, z] {
                        controle = controle.wrapping_mul(31).wrapping_add(v);
                    }
                }
            }
        }
        assert_eq!(amostras, 84);
        assert_eq!(controle, CONTROLE);
    }
}
