//! Power Crane (24). Somar uma vez os pés do emissor na idade 21.
//! Para conferir, execute node pc/origem-guindaste.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_guindaste.in");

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
    if q != 21 { return None; }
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
    fn guindaste_junta_da_emissao_com_os_pes_atualizados() {
        // RAM do parceiro nos duelos e no grupo, e do Guardromon na área 154.
        for (id, x, z, rumo, esperado) in [
            (12, 1551, 1299, 1025, (894, -168, 1313)),
            (40, 1372, 1281, 1025, (901, -240, 1291)),
            (40, -229, -1000, 2911, (226, -240, -901)),
            (92, 175, -1071, 3071, (585, -211, -1178)),
            (92, -545, 812, 3515, (-293, -211, 469)),
        ] {
            let (dx, y, dz) = origem(id, 21, rumo).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
            assert_eq!(origem(id, 20, rumo), None);
            assert_eq!(origem(id, 22, rumo), None);
        }
        for (a, b) in [(41, 161), (54, 64)] {
            assert_eq!(origem(a, 21, 1025), origem(b, 21, 1025 - 4096));
        }
        // Há aliases de modelo na tabela do EFE que não usam essa técnica.
        for id in [6, 90, 100, 130, 136, 137, 150, 160, 172, usize::MAX] {
            assert_eq!(origem(id, 21, 0), None);
        }
    }

    #[test]
    fn guindaste_confere_nove_fichas_e_4096_rumos() {
        let mut controle = 0i32;
        let mut emissoes = 0;
        for id in 0..177 {
            if ficha(id).is_none() {
                continue;
            }
            emissoes += 1;
            for rumo in 0..4096 {
                let (x, y, z) = origem(id, 21, rumo).unwrap();
                for v in [x, y, z] {
                    controle = controle.wrapping_mul(31).wrapping_add(v);
                }
            }
        }
        assert_eq!(emissoes, 9);
        assert_eq!(controle, CONTROLE);
    }
}
