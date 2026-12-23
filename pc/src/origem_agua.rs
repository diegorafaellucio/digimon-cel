//! Water Blit (20). O disparo ocorre no ciclo 20, com o deslocamento de
//! raiz já aplicado aos pés. O projétil avança antes do primeiro contato.
//! Conferir com node pc/origem-agua.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 6]; // giro local X,Y,Z e translação X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_agua.in");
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
    fn origem_agua_no_disparo_usa() {
        assert_eq!(origem(23, 1025), Some((-175, -255, -8)));
        assert_eq!(origem(23, 511), Some((-120, -255, -129)));
        assert_eq!(origem(23, 511 - 4096), origem(23, 511));
        // 145 e 146 têm registros de origem no EFE, mas não o golpe.
        for id in [0, 3, 77, 93, 145, 146, 155, 176, usize::MAX] {
            assert_eq!(origem(id, 1025), None);
        }
        // Mesma origem da forma correspondente, independente do número de clipe.
        assert_eq!(origem(128, 1025), origem(4, 1025));
        assert_eq!(origem(61, 1025), origem(10, 1025));
    }

    #[test]
    fn origem_agua_uma_soma_dos_pes_por_tiro() {
        // Posições dos pés já deslocadas no ciclo 20 e centros de contato
        // observados no PS1. O ciclo de criação conta como primeiro passo.
        for (id, rumo, x, z, q, esperado) in [
            (23, 1025, 1400, 1300, 26, (805, -255, 1292)),
            (23, 1025, 1483, 1299, 24, (1008, -255, 1291)),
            (23, 511, 1300, 1550, 25, (922, -255, 1163)),
            (10, 1025, 1387, 1300, 27, (801, -227, 1344)),
            (49, 1025, 1430, 1299, 27, (838, -266, 1298)),
            (23, 3111, -90, -964, 24, (377, -255, -990)),
            (23, 3071, 20, -970, 25, (553, -255, -965)),
        ] {
            let (dx, y, dz) = origem(id, rumo).unwrap();
            let [vx, vz] = girar(0, -480, rumo);
            assert_eq!(
                (
                    x + dx + (q - 19) * (vx >> 15),
                    y,
                    z + dz + (q - 19) * (vz >> 15)
                ),
                esperado
            );
        }
    }

    #[test]
    fn origem_agua_todas_as_fichas_e_rumos() {
        let mut controle = 0i32;
        let ids = [
            4, 10, 23, 24, 25, 35, 46, 49, 52, 57, 61, 78, 81, 83, 86, 91, 109, 110, 128, 164,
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
