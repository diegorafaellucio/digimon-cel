//! Movimento de Power Crane (24). Posições de mundo em inteiros.
//! As duas consultas do ciclo são independentes. Uma passagem da caixa
//! inicial para a ponta não atinge quem estiver apenas entre elas.
use super::reacao::{angulo, girar};
type Ponto = [i32; 3];

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub(crate) struct Elo {
    pub pos: Ponto,
    pub rumo: i32,
    pub giro: i32,
}

#[derive(Debug, Default)]
pub(crate) struct Guindaste {
    pub centro: Ponto,
    pub rumo: i32,
    pub idade: i32,
    pub ponta: Option<Ponto>,
    pub impacto: Option<(u8, Ponto)>,
    pub estado: u8,
    pub elos: [Elo; 25],
    pub total: usize,
}

pub(super) fn toca(pos: Ponto, pe: Ponto, raio: i32, altura: i32) -> bool {
    let r = 200 + (raio >> 1);
    let h = altura >> 1;
    (pos[0] - pe[0]).abs() <= r
        && (pos[1] - pe[1] + h).abs() <= 800 + h
        && (pos[2] - pe[2]).abs() <= r
}

// A API 19 usa passos de 1/512 e valores truncados (0x80122480).
// Reaproveitar a trigonometria da API 0D altera a fila em rumos como 3069.
fn deslocar([x, y, z]: Ponto, rumo: i32, avanco: i32) -> Ponto {
    use super::pedras::seno;
    let i = -(rumo >> 3);
    [
        x + (avanco * seno(i) >> 12),
        y,
        z + (avanco * seno(i - 128) >> 12),
    ]
}

impl Guindaste {
    pub(crate) fn pivo(&self) -> Ponto {
        deslocar(self.centro, self.rumo, 180)
    }

    pub(super) fn novo(centro: Ponto, rumo: i32) -> Self {
        Self {
            centro,
            rumo,
            ..Default::default()
        }
    }

    fn mover(&mut self, mira: Ponto) -> Ponto {
        // API0D. O acumulador de ângulo pode exceder uma volta.
        let dx = i32::from((mira[0] - self.centro[0]) as i16);
        let dz = i32::from((mira[2] - self.centro[2]) as i16);
        let [u, v] = girar(dx, dz, -self.rumo);
        let mut curva = (1024 - angulo((v >> 12) as f32, (u >> 12) as f32)) & 4095;
        if curva > 2048 {
            curva -= 4096;
        }
        self.rumo += curva.clamp(-63, 63);
        let [x, z] = girar(0, -800, self.rumo);
        self.centro[0] += x >> 15;
        self.centro[2] += z >> 15;
        // API19 quantiza apenas a ponta. A altura relativa do alvo soma-se só à ponta.
        let [x, y, z] = deslocar(self.centro, self.rumo, 250);
        [x, y + mira[1], z]
    }

    /// Primeira chamada no ciclo 21, inclusive no quadro da emissão.
    /// A fila recebe máscara e ponto. O retorno não se repete na retração.
    pub(super) fn passo(&mut self, mira: Ponto, mut consulta: impl FnMut(Ponto) -> u8) -> u8 {
        self.ponta = None;
        if self.idade < 0 {
            return 0;
        }
        self.idade += 1;
        if self.estado >= 15 || (self.estado == 0 && self.idade >= 35) {
            self.idade = -1;
            self.total = 0;
            return 0;
        }
        if self.estado != 0 {
            self.estado += 1;
            return 0;
        }
        if self.idade > 25 {
            return 0;
        }
        let mut ponto = self.centro;
        let mut bits = consulta(ponto);
        if bits == 0 {
            self.elos[self.total] = Elo {
                pos: self.centro,
                rumo: self.rumo,
                giro: (self.idade & 1) * 1024,
            };
            self.total += 1;
            ponto = self.mover(mira);
            self.ponta = Some(ponto);
            bits = consulta(ponto);
        }
        if bits != 0 {
            self.impacto = Some((bits, ponto));
            self.estado = 2;
        }
        bits
    }
}

use super::{origem_guindaste, Corpo, Duelo, EfeitoFisico, Pista};
fn pe(c: Corpo) -> Ponto {
    let [x, z] = Pista::mundo_praca(c.p);
    [x, 0, z]
}

impl EfeitoFisico {
    pub(super) fn avancar_guindaste(
        &mut self,
        corpos: &[Corpo; 4],
        i: usize,
        alvo: usize,
        vivos: u8,
        rumo: i32,
    ) -> (u8, bool) {
        self.cobertura = 0;
        self.contatos_area = 0;
        if self.idade < 21 {
            return (0, self.interrompido);
        }
        if self.idade == 21 && !self.interrompido {
            let autor = corpos[i];
            let [x, _, z] = pe(autor);
            let (dx, y, dz) = origem_guindaste::origem(autor.especie as usize, 21, rumo)
                .expect("Junta de emissão de Power Crane");
            self.guindaste = Some(Box::new(Guindaste::novo([x + dx, y, z + dz], rumo)));
        }
        let Some(g) = self.guindaste.as_mut() else {
            return (0, true);
        };
        let o = corpos[alvo];
        let mira = pe(Corpo {
            p: o.anterior.unwrap_or(o.p),
            ..o
        });
        let fila = g.passo(mira, |pos| {
            let mut bits = 0;
            for (k, &o) in corpos.iter().enumerate() {
                let bit = 1 << k;
                if k == i || vivos & bit == 0 || !toca(pos, pe(o), o.raio, o.altura) {
                    continue;
                }
                self.cobertura |= bit;
                // API 06 retorna a primeira entidade livre, inclusive um aliado.
                if o.reacao == 0 && o.invulneravel == 0 {
                    bits = bit;
                    break;
                }
            }
            bits
        });
        if fila != 0 {
            let (_, [x, _, z]) = g.impacto.unwrap();
            let [ax, az] = Pista::mundo_praca((0., 0.));
            for k in 0..4 {
                if fila & (1 << k) != 0 {
                    self.impacto[k] = Some(((x - ax) as f32, (z - az) as f32));
                }
            }
            self.contatos_area = fila;
            self.som_pinca = true;
        }
        (fila, g.idade < 0)
    }
}

impl Duelo {
    pub(crate) fn quadro_guindaste(&self, i: usize) -> Option<&Guindaste> {
        let (24, f) = self.efeito_clipe(i)? else {
            return None;
        };
        let g = f.guindaste.as_deref()?;
        (g.idade > 0).then_some(g)
    }
}

// Como nos outros efeitos, usar a semente visual separada da IA.
// A API 07 consome cinco chamadas por estrela e não arredonda produtos juntos.
fn fagulha(s: &mut u32) -> Ponto {
    let mut sortear = |n| super::aleatorio_efeito(s, n);
    sortear(32768);
    let v = sortear(85);
    let [sx, cx] = girar(0, 1, sortear(4096));
    let [sy, cy] = girar(0, 1, sortear(4096));
    let [sz, cz] = girar(0, 1, sortear(4096));
    let k = sy * cx >> 12;
    [
        (k * cz >> 12) + (sx * sz >> 12),
        (sz * k >> 12) - (sx * cz >> 12),
        cx * cy >> 12,
    ]
    .map(|a| a * v >> 12)
}
#[derive(Clone, Copy)]
pub(super) struct Faiscas {
    inicio: u32,
    pos: Ponto,
    vel: [Ponto; 12],
}
impl Faiscas {
    pub(super) fn nova(inicio: u32, pos: Ponto, s: &mut u32) -> Self {
        Self {
            inicio,
            pos,
            vel: std::array::from_fn(|_| fagulha(s)),
        }
    }
}
impl Duelo {
    pub(crate) fn fagulhas_guindaste(&self, i: usize) -> Option<(Ponto, u32, &[Ponto; 12])> {
        let f = self.pista.fagulhas[i].as_ref()?;
        let d = self.quadro.wrapping_sub(f.inicio);
        (d < 19).then_some((f.pos, d, &f.vel))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn guindaste_limites_da_caixa_e_ponta_quantizada() {
        let p = [1123, -240, -882];
        assert_eq!(deslocar(p, 3069, 250), [1372, -240, -879]);
        for s in [-1, 1] {
            assert!(toca([230 * s, -125, 230 * s], [0, 0, 0], 60, 125));
            assert!(!toca([231 * s, -125, 230 * s], [0, 0, 0], 60, 125));
            assert!(!toca([230 * s, -125, 231 * s], [0, 0, 0], 60, 125));
        }
        for y in [-924, 800] {
            assert!(toca([0, y, 0], [0; 3], 60, 125));
        }
        for y in [-925, 801] {
            assert!(!toca([0, y, 0], [0; 3], 60, 125));
        }
    }

    #[test]
    fn guindaste_janela_fecha_em_45_e_preserva_o_contato_ate_59() {
        for toque in [45, 46] {
            let mut g = Guindaste::novo([901, -240, 1291], 1025);
            let mut caixas = 0;
            for q in 21..=61 {
                let fila = g.passo([-2640, 0, 1800], |_| {
                    caixas += 1;
                    u8::from(q == toque)
                });
                assert_eq!(fila, u8::from(toque == 45 && q == 45));
                assert_eq!(g.idade < 0, q >= if toque == 45 { 59 } else { 55 });
                if q == 45 {
                    assert_eq!(caixas, if toque == 45 { 49 } else { 50 });
                }
            }
            assert_eq!(caixas, if toque == 45 { 49 } else { 50 });
        }
    }

    fn corpo(x: i32, z: i32) -> Corpo {
        Corpo {
            p: ((x - 1805) as f32, (z - 1676) as f32),
            raio: 60,
            altura: 125,
            ..Corpo::default()
        }
    }
    #[test]
    fn guindaste_mira_anterior_com_caixa_atual() {
        for fora in [false, true] {
            let (perto, longe) = (corpo(799, 1300), corpo(-2640, 1800));
            let (mut alvo, velho) = if fora { (longe, perto) } else { (perto, longe) };
            alvo.anterior = Some(velho.p);
            let mut f = EfeitoFisico {
                idade: 22,
                guindaste: Some(Box::new(Guindaste::novo([901, -240, 1291], 1025))),
                ..Default::default()
            };
            let r = f.avancar_guindaste(&[longe, alvo, longe, longe], 0, 1, 2, 1025);
            assert_eq!(r, (if fora { 0 } else { 2 }, false));
            let g = f.guindaste.unwrap();
            if fora {
                assert_eq!(
                    (g.rumo, g.centro, g.ponta),
                    (1082, [801, -240, 1299], Some([551, -240, 1320]))
                );
            } else {
                assert_eq!(g.impacto, Some((2, [901, -240, 1291])));
            }
        }
    }
    #[test]
    fn guindaste_grupo_seleciona_so_a_primeira_entidade_livre() {
        let mut corpos = [corpo(799, 1300); 4];
        corpos[0] = corpo(-2640, 1800);
        for (ordem, esperado) in [(0, 4), (1, 8), (2, 0)] {
            if ordem > 0 {
                corpos[ordem + 1].invulneravel = 1;
            }
            let mut f = EfeitoFisico {
                idade: 22,
                guindaste: Some(Box::new(Guindaste::novo([901, -240, 1291], 1025))),
                ..Default::default()
            };
            assert_eq!(
                f.avancar_guindaste(&corpos, 1, 0, 13, 1025),
                (esperado, false)
            );
            assert_eq!(f.contatos_area, esperado);
            f.idade += 1;
            assert_eq!(f.avancar_guindaste(&corpos, 1, 0, 13, 1025), (0, false));
        }
    }
}
