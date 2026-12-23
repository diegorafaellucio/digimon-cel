//! Tremar (40). Somar uma vez os pés do emissor na idade 23.
//! Para conferir, execute node pc/origem-tremar.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_tremar.in");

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
pub(super) fn origem(id: usize, rumo: i32) -> Option<(i32, i32, i32)> {
    let (juntas, ponto) = ficha(id)?;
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
    fn tremar_emissao_unica_e_fichas_equivalentes() {
        // RAM em q23 dos ensaios 08base+, 08grpmira+, 12base+, 34base+,
        // 47base+ e 48base+. Pés do ciclo já atualizados, antes de zerar
        // o Y na cópia que fica no chão.
        for (id, x, z, rumo, esperado) in [
            (8, 1410, 1299, 1025, (1160, 0, 1299)),
            (8, -206, -1013, 2923, (37, 0, -957)),
            (12, 1403, 1299, 1025, (1196, 21, 1172)),
            (34, 1340, 1314, 1025, (1024, -11, 1287)),
            (47, 1413, 1299, 1025, (1413, 0, 1299)),
            (48, 1360, 1299, 1025, (1221, -53, 1310)),
        ] {
            let (dx, y, dz) = origem(id, rumo).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
        }
        for (a, b) in [(8, 132), (17, 82), (17, 139), (34, 154), (38, 79), (38, 158), (47, 88), (48, 63), (68, 113)] {
            assert_eq!(origem(a, 1025), origem(b, 1025 - 4096));
        }
        for id in [72, 89, 95, 136, 137, 138, 148, 149, 160, 162, 165, 166, 168, usize::MAX] {
            assert_eq!(origem(id, 0), None);
        }
    }

    #[test]
    fn tremar_confere_todas_as_fichas_e_rumos() {
        let mut controle = 0i32;
        let mut emissoes = 0;
        for id in 0..177 {
            if ficha(id).is_none() {
                continue;
            }
            emissoes += 1;
            for rumo in 0..4096 {
                let (x, y, z) = origem(id, rumo).unwrap();
                for v in [x, y, z] {
                    controle = controle.wrapping_mul(31).wrapping_add(v);
                }
            }
        }
        assert_eq!(emissoes, 25);
        assert_eq!(controle, CONTROLE);
    }
}
