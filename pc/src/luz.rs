//! Luz da ilha. As cores do mapa e dos personagens mudam juntas. A interface
//! é desenhada depois e não recebe o tratamento do ambiente.
use crate::tela::Tela;

const PALETAS: [[u16; 6]; 256] = include!("cores_horario.in");

fn curva(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Pesos de crepúsculo e noite. O relógio do jogo é a única fonte de tempo,
// inclusive ao acordar, voltar de uma sessão de treino ou carregar a partida.
fn pesos(minutos: f32) -> (f32, f32) {
    let m = minutos.rem_euclid(1440.);
    if m < 375. {
        let sol = curva((m - 285.) / 90.);
        (sol * 0.62, 1. - sol)
    } else if m < 480. {
        ((1. - curva((m - 375.) / 105.)) * 0.62, 0.)
    } else if m < 1050. {
        (curva((m - 900.) / 150.), 0.)
    } else {
        let noite = curva((m - 1050.) / 130.);
        (1. - noite, noite)
    }
}

fn tabela(id: usize, minutos: f32) -> Option<[[u32; 256]; 3]> {
    let p = *PALETAS.get(id)?;
    if p == [0; 6] || !minutos.is_finite() {
        return None;
    }
    let (tarde, noite) = pesos(minutos);
    if tarde + noite == 0. {
        return None;
    }
    // As malhas usam outros pigmentos. Limitamos a resposta da paleta para
    // manter os contornos e recuperar luz no topo das faixas de cel shading.
    let mut lut = [[0; 256]; 3];
    for c in 0..3 {
        let por = (p[c] as f32 / 1000.).clamp(0.63, 1.22);
        let lua = (p[c + 3] as f32 / 1000.).clamp(0.34, 0.92);
        let ganho = 1. + tarde * (por - 1.) + noite * (lua - 1.);
        for (i, valor) in lut[c].iter_mut().enumerate() {
            let x = i as f32;
            let alto = curva((x - 158.) / 97.);
            let ganho = ganho + (1. - ganho) * alto * (0.32 * tarde + 0.26 * noite);
            let ceu = curva(x / 48.)
                * (1. - x / 255.)
                * ([3., 7., 16.][c] * noite + [8., 1., 0.][c] * tarde);
            *valor = (((x * ganho + ceu).round() as u32).min(255)) << (16 - 8 * c);
        }
    }
    Some(lut)
}

pub(crate) fn pintar(t: &mut Tela, id: usize, minutos: f32) {
    let Some([r, g, b]) = tabela(id, minutos) else {
        return;
    };
    for cor in &mut t.px {
        let i = *cor as usize;
        *cor = (*cor & 0xff000000) | r[(i >> 16) & 255] | g[(i >> 8) & 255] | b[i & 255];
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn paletas_da_ilha_e_interiores() {
        assert_eq!(PALETAS.iter().filter(|&&p| p != [0; 6]).count(), 133);
        for i in [110, 116, 168, 204, 112, 109] {
            assert!(tabela(i, 0.).is_some())
        }
        for i in [49, 205, 211, 256] {
            assert!(tabela(i, 0.).is_none())
        }
        for m in [480., 720., 900., f32::NAN] {
            assert!(tabela(204, m).is_none());
        }
        assert_ne!(tabela(204, 0.), tabela(112, 0.));
        assert_eq!(tabela(204, 0.), tabela(204, 1440.));
    }

    #[test]
    fn transicao_continua_sem_salto_de_minuto() {
        let mut anterior = pesos(0.);
        for m in 1..=1440 {
            let (a, b) = pesos(m as f32);
            assert!(a >= 0. && b >= 0. && a + b <= 1.00001);
            assert!((a - anterior.0).abs().max((b - anterior.1).abs()) <= 0.017);
            anterior = (a, b);
        }
        assert_eq!(pesos(1440.), pesos(0.));
        assert_eq!(pesos(1050.), (1., 0.));
    }

    #[test]
    fn nao_altera_profundidade_ou_transparencia() {
        let mut t = Tela::nova();
        t.px[..3].copy_from_slice(&[0x33808080, 0x33ffffff, 0]);
        t.z[0] = 88.;
        pintar(&mut t, 204, 1350.);
        let c = t.px[0];
        assert_eq!(c >> 24, 0x33);
        assert_eq!(t.z[0], 88.);
        assert!((c & 255) > ((c >> 16) & 255));
        assert!((c & 255) < 128);
        assert_eq!(t.px[2], 0);
    }
}
