//! Rnd Spd Toss (54). A origem acompanha a junta do emissor de q1 até q36.
//! Para conferir, execute node pc/origem-toss.mjs --verificar.
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_toss.in");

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
    fn toss_origem_de_cada_globo_antes_do_primeiro_passo() {
        // Nanimon. Em q36 a primeira bola de cada sequência anda antes
        // do primeiro teste de contato. Conferir separadamente a origem.
        for (x,z,rumo,vel,primeiro) in [
            (1330,1300,1025,(-130,13,0),(1168,-248,1298)),
            (1320,1299,1026,(-130,13,0),(1158,-248,1297)),
            (1228,1478,511,(-93,13,-92),(1112,-248,1363)),
        ] {
            let (dx,y,dz) = origem(53, 36, rumo).unwrap();
            assert_eq!((x + dx + vel.0, y + vel.1, z + dz + vel.2), primeiro);
        }
        assert_eq!(origem(11, 35, 1025), Some((31,-360,-19)));
        assert_eq!(origem(11, 36, 1025), Some((-8,-448,17)));
        assert_eq!(origem(73, 36, 3071), Some((269,-302,-80)));
        assert_eq!(origem(87, 36, 4076), Some((-19,-448,-8)));
        for q in 1..=36 {
            assert_eq!(origem(11,q,1025), origem(87,q,1025-4096));
            assert_eq!(origem(39,q,511), origem(73,q,511));
        }
        for q in [i32::MIN,-1,0,37,54,i32::MAX] { assert_eq!(origem(53,q,1025), None); }
        for id in [135,159,171,usize::MAX] { assert_eq!(origem(id,36,0), None); }
    }

    #[test]
    fn toss_confere_todas_as_fichas_idades_e_rumos() {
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
        assert_eq!(emissoes, 180);
        assert_eq!(controle, CONTROLE);
    }
}
