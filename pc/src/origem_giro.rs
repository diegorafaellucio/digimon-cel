//! Spinning Shot (9). A raiz acompanha a junta da própria ficha, e o
//! brilho usa a junta 1 com avanço em 512 rumos. node pc/origem-giro.mjs --verificar
use super::reacao::girar;

type Junta = [i16; 9]; // escala, giro e translação locais em X,Y,Z
type Vetor = [i32; 3];
type Matriz = [Vetor; 3];

include!("origem_giro.in");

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
/// pés uma vez. Use o rumo anterior à API 58 deste ciclo. A API 05
/// ocorre antes do giro e já consulta a pose e os pés deste ciclo.
pub(super) fn origem(id: usize, idade: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    projetar(id, idade, rumo, false)
}

/// BTL_REL +18AC0. O termo de avanço da API 20 usa os ângulos de 512
/// posições do SLUS, sem o arredondamento da matriz da junta. Usar o
/// rumo do instante do desenho, após a atualização da orientação.
pub(super) fn brilho(id: usize, idade: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    let (x,y,z) = projetar(id, idade, rumo, true)?;
    let frente = |a: i32| {
        let k = (a & 255) as usize;
        let v = SENO[k.min(256-k)];
        let s = if a & 256 == 0 { v } else { -v };
        (25*s) >> 12
    };
    let a = -(rumo >> 3);
    Some((x + frente(a), y, z + frente(a-128)))
}

fn projetar(id: usize, idade: i32, rumo: i32, luz: bool) -> Option<(i32, i32, i32)> {
    let (juntas, ponto) = ficha(id, idade, luz)?;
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
    fn giro_origem_disparos_e_brilho() {
        for (id,q,x,z,rumo,esperado) in [
            (5,24,1445,1299,1025,(1460,-160,1298)),
            (5,27,1445,1299,1025,(1460,-165,1298)),
            // 05giro+.efe vira de 1025 a 3452 em q24, após a API 05.
            (5,27,1445,1299,3452,(1432,-165,1307)),
            (33,24,1354,1299,1025,(1372,-164,1298)),
            (33,27,1351,1299,1025,(1367,-180,1298)),
            (55,24,1400,1300,1025,(1400,-216,1300)),
            (55,27,1370,1300,1025,(1370,-200,1300)),
            (55,39,1400,1300,1023,(1400,-190,1300)),
        ] {
            let (a,b,c) = origem(id,q,rumo).unwrap();
            assert_eq!((a+x,b,c+z),esperado);
        }
        assert_eq!(brilho(33,10,1026), Some((-25,-239,0)));
        assert_eq!(brilho(5,10,1025), Some((-12,-162,-1)));
        for q in 1..=39 {
            assert_eq!(origem(169,q,1025), origem(51,q,1025-4096));
            assert_eq!(brilho(169,q,1025), brilho(51,q,1025-4096));
            assert_eq!(brilho(5,q,1025).is_some(),matches!(q,10..=14 | 18..=22 | 26..=30));
        }
        for q in [i32::MIN,0,40,i32::MAX] { assert!(origem(5,q,0).is_none()); }
        for id in [61,75,129,157,168,usize::MAX] { assert!(origem(id,24,0).is_none()); }
    }

    #[test]
    fn giro_confere_todas_as_fichas_e_os_rumos() {
        let mut controle = 0i32;
        let mut totais = [0;2];
        for id in 0..177 {
            for idade in 0..60 {
                for luz in [false,true] {
                    if ficha(id, idade, luz).is_none() { continue; }
                    totais[usize::from(luz)] += 1;
                    for rumo in 0..4096 {
                        let (x,y,z) = if luz { brilho(id,idade,rumo) } else { origem(id,idade,rumo) }.unwrap();
                        for v in [x,y,z] { controle = controle.wrapping_mul(31).wrapping_add(v); }
                    }
                }
            }
        }
        assert_eq!(totais, [975,375]);
        assert_eq!(controle,CONTROLE);
    }
}
