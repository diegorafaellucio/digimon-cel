//! Electric Cloud (10). Usar a pose, o rumo e os pés de q1 até o disparo em q21.
//! Para conferir, execute node pc/origem-nuvem.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_nuvem.in");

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
/// pés uma vez. O rumo Q12 inicial já faz parte da cadeia de ossos.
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
    fn nuvem_origem_inicial_persiste_apos_o_fim_do_clipe() {
        for (id, rumo, x, z, esperado) in [
            (6, 1025, 1500, 1299, (1337, -491, 1348)),
            (6, 511, 1370, 1620, (1219, -491, 1539)),
            (14, 1025, 1504, 1299, (1434, -422, 1298)),
            (33, 1025, 1537, 1299, (1687, -650, 1298)),
            (37, 1025, 1512, 1299, (1472, -515, 1299)),
        ] {
            let (dx, y, dz) = origem(id, rumo).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
            assert_eq!(origem(id, rumo), origem(id, rumo - 4096));
        }
        // O clipe 53 de Devimon em q21 daria (34,-564,17).
        assert_ne!(origem(6, 1025), Some((34, -564, 17)));
        assert_eq!(origem(107, 1025), Some((-40, -655, 0)));
        assert_eq!(origem(usize::MAX, 1025), None);
    }

    #[test]
    fn nuvem_todas_as_fichas_e_rumos() {
        let mut controle = 0i32;
        let ids = [
            4, 6, 7, 14, 18, 20, 32, 33, 37, 41, 45, 50, 59, 67, 75, 83, 95,
            107, 128, 140, 152,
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
