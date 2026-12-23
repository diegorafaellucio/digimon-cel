//! Confused Storm (14). Estrelas do tipo 7 no ataque e retorno nominal ao repouso #33.
//! Gerar por node pc/origem-tempestade.mjs, conferir com --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_tempestade.in");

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
    if !(60..=81).contains(&idade) {
        return None;
    }
    projetar(id, idade, rumo)
}

/// Usa o canal em execução após a recuperação. Quadro começa em 1.
/// Se a pose for desconhecida, o chamador pode manter a origem nominal.
pub(super) fn postura(id: usize, clipe: u8, quadro: usize, rumo: i32) -> Option<(i32, i32, i32)> {
    if !(33..=36).contains(&clipe) || !(1..1000).contains(&quadro) {
        return None;
    }
    projetar(id, i32::from(clipe) * 1000 + quadro as i32, rumo)
}

fn projetar(id: usize, chave: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    let (juntas, ponto) = ficha(id, chave)?;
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
    fn tempestade_ancoras_das_estrelas() {
        // Registros ao vivo do tipo 7, 20base+, 33base+, 50base+,
        // 167-natural-longo-fim e 474-pre570-natural-longo.
        for (id, q, x, z, rumo, esperado) in [
            (20, 60, 1316, 1305, 1025, (1165,-311,1291)),
            (20, 61, 1320, 1309, 1025, (1170,-271,1221)),
            (33, 60, 1300, 1300, 1025, (956,-235,1301)),
            (50, 60, 1302, 1299, 1025, (1083,-316,1336)),
            (85, 60, 1923, -28, 1940, (1884,-311,114)),
            (95, 60, -1774, -1207, 2950, (-1554,-316,-1205)),
        ] {
            let (dx,y,dz) = origem(id,q,rumo).unwrap();
            assert_eq!((x+dx,y,z+dz), esperado);
        }
        for q in 60..=81 {
            assert_eq!(origem(50,q,1025), origem(168,q,1025-4096));
            assert_eq!(origem(20,q,1025), origem(85,q,1025-4096));
        }
        for q in [i32::MIN,0,59,82,i32::MAX] { assert_eq!(origem(20,q,0), None); }
        for id in [75,96,138,142,151,153,163,usize::MAX] { assert_eq!(origem(id,60,0), None); }
    }

    #[test]
    fn tempestade_apos_recuperacao() {
        // 07base+ e 61base+ já trocaram de animação em q60.
        assert_eq!(postura(7,33,5,1000), Some((280,-72,-25)));
        assert_eq!(postura(61,33,15,891), Some((-322,-362,-68)));
        // 20base+ q73 marcha e q79 volta ao repouso.
        assert_eq!(postura(20,36,1,989), Some((-40,-115,118)));
        assert_eq!(postura(20,33,1,989), Some((-82,-328,9)));
        assert_eq!(postura(20,33,0,0),None);
        assert_eq!(postura(20,36,usize::MAX,0),None);
        assert_eq!(postura(20,37,1,0),None);
        assert_eq!(origem(20,33001,0),None);
        let mut n = 0;
        for id in 0..177 {
            for clipe in 33..=36 {
                for quadro in 1..1000 {
                    if postura(id,clipe,quadro,0).is_none() {
                        break;
                    }
                    n += 1;
                }
            }
        }
        assert_eq!(n, POSTURAS);
    }

    #[test]
    fn tempestade_confere_todas_as_fichas_idades_e_rumos() {
        let mut controle = 0i32;
        let mut emissoes = 0;
        for id in 0..177 {
            for idade in 0..100 {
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
        assert_eq!(emissoes, 396);
        assert_eq!(controle, CONTROLE);
    }
}
