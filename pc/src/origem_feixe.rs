//! Prominence Beam (1). Somar a cada posição os pés do mesmo ciclo, de q1 a q28.
//! Para conferir, execute node pc/origem-feixe.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_feixe.in");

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
    fn feixe_acompanha_as_juntas_ate_o_disparo() {
        // O EFE 257 registra a origem no mesmo ciclo da pose e da marcha.
        for (id, q, x, z, rumo, esperado) in [
            (5, 1, 1575, 1299, 1025, (1380, -284, 1299)),
            (5, 28, 1575, 1299, 1025, (1358, -183, 1298)),
            (7, 25, 1557, 1298, 1026, (1518, -303, 1298)),
            (9, 25, 1569, 1268, 1048, (1572, -179, 1203)),
            (9, 28, 1522, 1300, 1025, (1393, -169, 1267)),
            (36, 28, 1535, 1299, 1025, (1261, -266, 1353)),
            (92, 28, 109, -1030, 3115, (384, -204, -954)),
        ] {
            let (dx,y,dz) = origem(id, q, rumo).unwrap();
            assert_eq!((x+dx,y,z+dz), esperado);
        }
        for q in 1..=28 {
            for (a,b) in [(9,104), (21,106), (21,143), (19,141), (47,88)] {
                assert_eq!(origem(a,q,1025), origem(b,q,1025-4096));
            }
        }
        for q in [i32::MIN,0,29,i32::MAX] { assert_eq!(origem(5,q,0), None); }
        for id in [42,65,76,129,131,132,133,156,162,165,174,usize::MAX] {
            assert_eq!(origem(id,28,0), None);
        }
    }

    #[test]
    fn feixe_confere_todas_as_fichas_idades_e_rumos() {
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
        assert_eq!(emissoes, 476);
        assert_eq!(controle, CONTROLE);
    }
}
