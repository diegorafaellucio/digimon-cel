//! Aurora Freeze (22). API45 em +F5A usa a peça 1, filha da raiz,
//! com deslocamento local zero. Somar os pés do mesmo ciclo uma vez.
//! Para regenerar a tabela, executar node pc/origem-aurora.mjs.
use super::reacao::girar;

include!("origem_aurora.in");

pub(super) fn origem(id: usize, q: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    // A partir de q57 o chamador preserva a última posição mundial.
    if !(1..=56).contains(&q) {
        return None;
    }
    let [x, y, z] = ficha(id)?[(q - 1) as usize].map(i32::from);
    let [dx, dz] = girar(x, z, rumo);
    Some((dx >> 12, y, dz >> 12))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aurora_acompanha_a_peca_ate_o_encerramento_normal() {
        for (id, q, x, z, esperado) in [
            (23, 1, 1410, 1299, (1410, -150, 1299)),
            (23, 56, 1410, 1299, (1413, -145, 1298)),
            (23, 56, 2030, 1337, (2033, -145, 1336)),
            (24, 56, 1390, 1299, (1394, -206, 1298)),
            (52, 56, 1370, 1299, (1397, -129, 1298)),
            (61, 21, 1311, 1299, (1311, -207, 1299)),
            (61, 56, 1361, 1299, (1361, -249, 1299)),
        ] {
            let (dx, y, dz) = origem(id, q, 1025).unwrap();
            assert_eq!((x + dx, y, z + dz), esperado);
        }
        for id in [12, 78, 81, 91, 136, 145, 146, 155, 170, usize::MAX] {
            assert_eq!(origem(id, 1, 0), None);
        }
        for q in [i32::MIN, 0, 57, 64, 93] {
            assert_eq!(origem(23, q, 0), None);
        }
    }

    #[test]
    fn aurora_confere_nove_fichas_em_todos_os_rumos() {
        let mut controle = 0i32;
        let mut amostras = 0;
        for id in 0..177 {
            if ficha(id).is_none() {
                continue;
            }
            for q in 1..=56 {
                amostras += 1;
                for rumo in 0..4096 {
                    let (x, y, z) = origem(id, q, rumo).unwrap();
                    for v in [x, y, z] {
                        controle = controle.wrapping_mul(31).wrapping_add(v);
                    }
                }
            }
        }
        assert_eq!(amostras, 504);
        assert_eq!(controle, CONTROLE);
    }
}
