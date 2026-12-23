// TWNA02..13, evento 162/57. O tempo é medido em ciclos do roteiro (20 Hz).
// As esperas de texto vêm de DG.SCN. As durações de marcha e as panorâmicas
// são estimativas a partir do deslocamento de EGRE e das posições dos MAP.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CenaGrey {
    pub(crate) fala: u8,
    pub(crate) duelo: bool,
    pub(crate) espera: bool,
    pub(crate) q: f32,
    abertura: bool,
    marcha: f32,
    gesto: u8,
    tempo_gesto: f32,
}

impl CenaGrey {
    fn nova() -> Self {
        Self {
            abertura: true,
            espera: true,
            ..Self::default()
        }
    }
    fn vitoria() -> Self {
        Self {
            fala: 8,
            marcha: 25.,
            ..Self::default()
        }
    }
    fn duracao(self) -> f32 {
        if self.abertura {
            return 32.;
        }
        match self.fala {
            0 => 17., // retorno da câmera + 5
            1 => 50., // aproximação + 5
            2 | 8 => 5.,
            5 => 30.,
            7 => 25.,  // parceiro + 5
            10 => 60., // três intervalos de 20, inclusive fora do quadro
            _ => 0.,
        }
    }
    fn comecar_espera(&mut self) {
        self.q = 0.;
        self.espera = true;
        match self.fala {
            0 => {
                self.gesto = 15;
                self.tempo_gesto = -12.;
            }
            2 | 8 => {
                self.gesto = 1;
                self.tempo_gesto = 0.;
            }
            5 => {
                self.gesto = 16;
                self.tempo_gesto = 0.;
            }
            7 | 10 => {
                self.gesto = 0;
                self.tempo_gesto = 0.;
            }
            _ => {}
        }
    }
    fn tempo(&mut self, dt: f32, mut som: impl FnMut(u8)) {
        let passo = dt.max(0.) * 20.;
        let cruzou = |a: f32, b: f32, t: f32| a + 0.001 < t && b + 0.001 >= t;
        let anterior = self.q;
        self.q += passo;
        if self.abertura {
            return;
        }
        let gesto = self.tempo_gesto;
        self.tempo_gesto += passo;
        let sons: &[f32] = match self.gesto {
            15 => &[9., 14., 19.],
            16 => &[32., 40.],
            _ => &[],
        };
        for &t in sons {
            if cruzou(gesto, self.tempo_gesto, t) {
                som(18);
            }
        }
        // A primeira ordem de marcha coincide com a primeira fala.
        if self.fala == 0 || (self.fala == 1 && !self.espera) {
            let m = self.marcha;
            self.marcha = (m + passo).min(25.);
            for t in [1., 11., 21.] {
                if cruzou(m, self.marcha, t) {
                    som(16);
                }
            }
        } else if self.espera {
            let passos: &[f32] = match self.fala {
                1 => &[1., 11., 21., 31., 41.],
                10 => &[2., 11., 22., 31., 42., 51.],
                _ => &[],
            };
            for &t in passos {
                if cruzou(anterior, self.q, t) {
                    som(16);
                }
            }
        }
    }
    pub(crate) fn treinador(self) -> (u8, f32) {
        if self.tempo_gesto < 0. {
            (0, 0.)
        } else {
            (self.gesto, self.tempo_gesto)
        }
    }
    fn interpola(a: Pe, b: Pe, u: f32) -> Pe {
        let u = u.clamp(0., 1.);
        (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
    }
    pub(crate) fn rival(self) -> (u8, f32, Pe) {
        const INICIO: Pe = (421.786, 650.803);
        const PRIMEIRO: Pe = (422.637, 580.679);
        const DESTINO: Pe = (444.570, 465.318);
        let pe = Self::interpola(INICIO, PRIMEIRO, self.marcha / 25.);
        if self.abertura {
            return (0, self.q, INICIO);
        }
        if self.fala == 0 || (self.fala == 1 && !self.espera) {
            return if self.marcha < 25. {
                (2, self.marcha, pe)
            } else {
                (0, self.q, pe)
            };
        }
        if self.espera && self.fala == 1 && self.q < 45. {
            return (2, self.q, Self::interpola(pe, DESTINO, self.q / 45.));
        }
        if self.espera && self.fala == 10 {
            let pts = [
                DESTINO,
                (445.53, 503.57),
                (447.17, 548.48),
                (447.95, 591.12),
                (449.91, 641.33),
                (450.33, 689.17),
                (451.163, 710.836),
            ];
            let i = ((self.q / 10.) as usize).min(5);
            let u = (self.q - i as f32 * 10.) / if i == 5 { 4. } else { 10. };
            return (4, self.q % 20., Self::interpola(pts[i], pts[i + 1], u));
        }
        (0, self.q, DESTINO)
    }
}

pub(crate) fn pausa_greymon(j: &crate::jogo::Jogo) -> bool {
    j.f.campanha.grey.is_some_and(|g| g.espera)
}
pub(crate) fn animar_greymon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    use crate::jogo::Modo;
    let Some(g) = j.f.campanha.grey.as_mut() else {
        return false;
    };
    if g.duelo {
        return false;
    }
    g.tempo(dt, |id| s.efeito(id));
    if !g.espera {
        if !k.nova(OK | CLICK | VOLTAR | COMPARAR) {
            return true;
        }
        if g.fala == 11 {
            return false;
        }
        g.comecar_espera();
    }
    if g.q + 0.001 < g.duracao() {
        return true;
    }
    g.q = 0.;
    g.espera = false;
    if g.abertura {
        g.abertura = false;
        return true;
    }
    if g.fala == 7 {
        if let Some(n) = j.f.campanha.inimigo_greymon() {
            j.modo = Modo::Atlas;
            j.desafiar(n, 204);
        }
    } else {
        if g.fala == 10 {
            s.efeito(12);
        }
        crate::original::continuacao(j);
    }
    true
}

pub(crate) fn quadro_greymon(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    if area != 204 || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let g = j.f.campanha.grey?;
    let (clipe, _, p) = g.rival();
    // A caixa começa na linha 502. Reservar a faixa inferior para a legenda.
    let base = (386., 464.);
    let entrada = (475., 526.);
    let cam = if g.abertura {
        CenaGrey::interpola(base, entrada, (g.q - 20.) / 12.)
    } else if g.fala == 0 {
        if g.espera {
            CenaGrey::interpola(entrada, (456., 493.), g.q / 12.)
        } else {
            entrada
        }
    } else if g.fala == 1 {
        CenaGrey::interpola((456., 493.), base, if g.espera { g.q / 45. } else { 0. })
    } else {
        base
    };
    let centro = (376., 405.);
    let u = if g.fala > 7 {
        1.
    } else if g.fala == 7 && g.espera {
        (g.q / 20.).min(1.)
    } else {
        0.
    };
    // Com as malhas refinadas os chifres se tocam nos pontos brutos.
    // Só deslocar a marca de desenho, sem alterar a posição da luta.
    let parceiro = CenaGrey::interpola((299., 442.), (340., 454.), u);
    let direcao = |a: Pe, b: Pe| (b.0 - a.0).atan2((b.1 - a.1) / 0.6);
    let mut elenco = vec![
        (0, centro, direcao(centro, p), false, 0.),
        (
            j.f.amigo,
            parceiro,
            if u > 0. && u < 1. {
                1.55
            } else {
                direcao(parceiro, p)
            },
            u > 0. && u < 1.,
            0.,
        ),
    ];
    if g.fala < 11 {
        let ang = match clipe {
            4 => 0.01611,
            2 if g.fala == 1 && g.espera => 3.02801,
            2 => 3.13431,
            _ if g.fala <= 1 && !(g.fala == 1 && g.espera) => std::f32::consts::PI,
            _ => direcao(p, centro),
        };
        elenco.push((129, p, ang, false, 0.));
    }
    let zoom = if g.fala == 0 {
        2.55
    } else if g.fala == 1 {
        2.55 + if g.espera {
            0.65 * (g.q / 45.).min(1.)
        } else {
            0.
        }
    } else {
        3.2
    };
    Some((cam, zoom, elenco))
}

#[cfg(test)]
mod testes_cena_greymon {
    use super::*;
    #[test]
    fn greymon_passos_iguais_em_diferentes_taxas_de_quadro() {
        for hz in [20, 30, 60, 120] {
            let mut g = CenaGrey::vitoria();
            let mut efeitos = vec![];
            for fala in [0, 1, 2, 5, 7, 10] {
                g.fala = fala;
                g.comecar_espera();
                let n = if fala == 5 {
                    3 * hz
                } else {
                    ((g.duracao() * hz as f32 / 20.).ceil()) as usize
                };
                for _ in 0..n {
                    g.tempo(1. / hz as f32, |id| efeitos.push(id));
                }
            }
            assert_eq!(efeitos.iter().filter(|&&id| id == 16).count(), 11);
            assert_eq!(efeitos.iter().filter(|&&id| id == 18).count(), 5);
            assert!(g.rival().2 .1 > 710.);
        }
    }
}
