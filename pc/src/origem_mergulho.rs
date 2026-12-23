//! Buster Dive (47). Somar a cada posição os pés do mesmo ciclo, de q23 a q33.
//! Para conferir, execute node pc/origem-mergulho.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_mergulho.in");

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
    fn mergulho_ancora_no_passo_da_raiz_e_na_junta_quatro() {
        // EFE 303. As leituras de 05 no registro +160 são da mesma
        // posição física do ciclo de contato, mesmo com a marcha barrada.
        for (id, q, x, z, rumo, esperado) in [
            (22, 23, 1455, 1298, 1025, (965,-170,1298)),
            (22, 24, 1280, 1299, 1025, (790,-170,1299)),
            (42, 23, 1323, 1279, 1025, (1189,-131,1166)),
            (42, 24, 1324, 1279, 1025, (1189,-129,1167)),
            (42, 26, 1274, 1283, 1025, (1109,-47,1161)),
            (42, 28, 1274, 1283, 1025, (1026,-105,1282)),
            (42, 33, 1059, 1288, 1025, (811,-95,1287)),
            (48, 23, 1345, 1304, 1025, (955,-140,1304)),
        ] {
            let (dx,y,dz) = origem(id, q, rumo).unwrap();
            assert_eq!((x+dx,y,z+dz), esperado);
        }
        for q in 23..=33 {
            for (a,b) in [(22,144), (42,65), (42,162), (31,151), (26,148)] {
                assert_eq!(origem(a,q,1025), origem(b,q,1025-4096));
            }
        }
        for q in [i32::MIN,0,22,34,i32::MAX] { assert_eq!(origem(22,q,0), None); }
        for id in [50,89,95,138,154,158,160,161,166,168,usize::MAX] {
            assert_eq!(origem(id,23,0), None);
        }
    }

    #[test]
    fn mergulho_confere_todas_as_fichas_idades_e_rumos() {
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
        assert_eq!(emissoes, 363);
        assert_eq!(controle, CONTROLE);
    }
}
