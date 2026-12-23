//! Confused Storm, EFE 270. A raiz pode cessar antes dos efeitos já emitidos.
//! O passo recebe o ciclo absoluto do golpe e usa apenas a sorte cosmética.
use super::{aleatorio_efeito, reacao::girar, Perfume};

#[derive(Clone, Debug)]
struct Grao {
    raio: i32,
    angulo: i32,
    altura: i32,
    idade: i32,
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Temporal {
    pub(crate) abertura: i32,
    pub(crate) anel: Option<([i32; 3], i32)>,
    pub(crate) principal: Option<([i32; 3], i32, i32)>,
    pub(crate) poeira: Vec<([i32; 3], i32)>,
    pub(crate) claroes: Vec<([i32; 3], i32, i32)>,
    graos: Vec<Grao>,
    cortado: bool,
    aguarda: bool,
}

impl Temporal {
    pub(crate) fn ativo(&self) -> bool {
        self.aguarda
            || self.abertura != 0
            || self.anel.is_some()
            || self.principal.is_some()
            || !self.poeira.is_empty()
            || !self.claroes.is_empty()
    }

    /// pe é a posição anterior à marcha deste ciclo, rumo já atualizado.
    /// junta é API45 em coordenadas de mundo, sem o avanço de 25 da API20.
    pub(crate) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        pe: [i32; 3],
        rumo: i32,
        junta: Option<[i32; 3]>,
        sorte: &mut u32,
    ) {
        self.cortado |= interrompido;
        self.aguarda = !self.cortado && q < 62;
        let centro = Perfume::ponto(pe, rumo);
        if !self.cortado {
            match q {
                1 => self.abertura = 1,
                10 => self.anel = Some((centro, 1)),
                25 => self.principal = Some((centro, 1, rumo)),
                60..=62 => self.claroes.push((junta.unwrap_or(pe), 1, q - 60)),
                _ => (),
            }
        }

        // +1808 (tela) e +161C (aro) continuam mesmo se o golpe for interrompido.
        if self.abertura != 0 {
            self.abertura = if q <= 32 { q } else { 0 };
        }
        if let Some((p, _)) = self.anel {
            self.anel = (q < 25).then_some((p, q - 9));
        }
        self.claroes.retain_mut(|(p, idade, indice)| {
            *idade = q - 59 - *indice;
            if let Some(atual) = junta {
                *p = atual;
            }
            *idade <= 20
        });

        // +D68 nasce no ciclo 25. Centro e rumo inicial ficam congelados.
        if let Some((p, _, inicial)) = self.principal {
            let idade = q - 24;
            self.principal = (idade <= 63).then_some((p, idade, inicial));
            if (14..=63).contains(&idade) {
                self.graos.push(Grao {
                    raio: 1000 + aleatorio_efeito(sorte, 4001),
                    angulo: aleatorio_efeito(sorte, 4096),
                    altura: -500 - aleatorio_efeito(sorte, 501),
                    idade: 0,
                });
            }
        }

        // +14B2 solicita novamente a API20(0) a cada passo, inclusive após
        // a extinção de +D68. A altura individual permanece a do sorteio.
        self.poeira.clear();
        self.graos.retain_mut(|g| {
            g.idade += 1;
            g.raio -= 100;
            if g.idade > 20 || g.raio < 200 {
                return false;
            }
            g.angulo += 100;
            let [dx, dz] = girar(0, g.raio, g.angulo);
            self.poeira.push((
                [centro[0] + (dx >> 12), g.altura, centro[2] + (dz >> 12)],
                g.idade,
            ));
            true
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn corte_antes_ou_depois_de_25() {
        for (corte, ate) in [(1, 0), (18, 32), (25, 32), (26, 106), (49, 106), (100, 106)] {
            let mut t = Temporal::default();
            let mut s = 1;
            for q in 1..=107 {
                t.passo(
                    q,
                    q == corte,
                    [1300, 0, 1300],
                    1025,
                    Some([1680, -72, 1275]),
                    &mut s,
                );
                assert_eq!(t.abertura, if q <= 32 && corte > 1 { q } else { 0 });
                assert_eq!(t.anel.is_some(), (10..=24).contains(&q) && corte > 10);
                assert_eq!(t.principal.is_some(), (25..=87).contains(&q) && corte > 25);
                assert_eq!(
                    t.claroes.len(),
                    (60..=62)
                        .filter(|&i| i < corte && (i..i + 20).contains(&q))
                        .count()
                );
                if q <= ate.min(87) {
                    assert!(t.ativo());
                }
                if q > ate {
                    assert!(!t.ativo());
                }
                assert!(t.poeira.len() <= 20);
            }
        }
    }

    #[test]
    fn po_da_ram_e_centro_independente() {
        let mut t = Temporal::default();
        let mut s = 19;
        for q in 1..=37 {
            t.passo(q, false, [1300, 0, 1300], 1025, None, &mut s);
        }
        // Primeiro sorteio observado em 07jab17+. O centro não segue o recuo.
        t.graos.push(Grao {
            raio: 3862,
            angulo: 1900,
            altura: -841,
            idade: 0,
        });
        t.passo(38, true, [1750, 0, 1299], 1025, None, &mut s);
        assert_eq!(t.principal, Some(([1275, 0, 1300], 14, 1025)));
        assert_eq!(t.poeira[0], ([2001, -841, -2453], 1));
        t.passo(39, true, [1755, 0, 1299], 1025, None, &mut s);
        assert_eq!(t.poeira[0].0[1], -841);
    }
}
