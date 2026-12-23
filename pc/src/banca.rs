//! Venda ao ar livre, TWNB02..09. A praça do PC mantém o piso-base de
//! TWNB01, por isso só aplicamos as células diferentes quando há banca.
use super::{Campanha, Posicao};
use crate::{bolsa, elenco::Npc, jogo::Jogo};

// TWNB02.MAP − TWNB01.MAP. Uma faixa inclusiva por linha de grade.
// A aba ao norte também atende o jogador, como no fundo original.
const PAREDES: [(u8, u8); 10] = [
    (32, 44),
    (32, 45),
    (32, 45),
    (32, 46),
    (33, 47),
    (34, 47),
    (35, 46),
    (35, 44),
    (35, 43),
    (39, 41),
];
const VENDA: [(u8, u8); 14] = [
    (38, 44),
    (38, 45),
    (38, 46),
    (45, 47),
    (46, 48),
    (46, 48),
    (47, 49),
    (48, 49),
    (48, 49),
    (47, 49),
    (45, 48),
    (44, 47),
    (42, 45),
    (40, 43),
];

fn faixa(grade: Option<(f32, f32)>, linha: usize, intervalos: &[(u8, u8)]) -> bool {
    let Some((x, y)) = grade else { return false };
    let Some(i) = (y as usize).checked_sub(linha) else {
        return false;
    };
    intervalos
        .get(i)
        .is_some_and(|&(a, b)| (a as f32..(b + 1) as f32).contains(&x))
}

pub fn parede(grade: Option<(f32, f32)>) -> bool {
    faixa(grade, 19, &PAREDES)
}
pub fn balcao(grade: Option<(f32, f32)>) -> bool {
    faixa(grade, 16, &VENDA)
}

// DG.SCN, seção 163/81 em 0x770FC. As flags 384..511 indicam os itens
// disponíveis durante a venda. O evento 7 do Betamon usa a mesma tabela.
const SOZINHO: &[u8] = &[0, 4, 38];
const DUPLA: &[u8] = &[0, 1, 4, 8, 22, 38];

impl Campanha {
    /// TWNA, evento 51. Qualquer vendedor da loja de itens substitui a banca.
    pub fn banca(&self) -> bool {
        (self.flags.contains(&204) || self.flags.contains(&249)) && !self.loja()
    }

    pub(super) fn elenco_banca(&self, area: usize, ns: &mut Vec<Npc>) {
        if area != 180 || !self.banca() {
            return;
        }
        if self.flags.contains(&204) {
            // O evento 254 move o ATC 128 da fonte até (-1232,2903) e
            // gira o ator para 3664. inserir substitui a posição na praça.
            Posicao {
                area,
                id: 128,
                p: (242.955, 84.953),
                ang: 0.96489,
            }
            .inserir(ns, false, None);
        }
        if self.flags.contains(&249) {
            // O peixe era o objeto animado 108 de TWNB02.MAP (quadros
            // 117..119). Usamos a malha do parceiro na referência (-800,2500).
            Posicao {
                area,
                id: 49,
                p: (290.511, 108.387),
                ang: 0.,
            }
            .inserir(ns, false, None);
        }
    }

    // Cada apresentação termina o evento. O atendimento só começa ao pedir
    // novamente. A dupla possui uma apresentação própria, em qualquer ordem.
    fn oferecer_banca(&mut self) -> Option<(&'static str, &'static [u8])> {
        if !self.banca() {
            return None;
        }
        let betamon = self.flags.contains(&204);
        let coelamon = self.flags.contains(&249);
        if betamon && coelamon {
            if self.marcar(95) {
                self.falas.push_back((128, "E aí, o que achou?".into()));
                self.falas.push_back((
                    49,
                    "Resolvemos ajudar um ao outro e vender estes itens juntos.".into(),
                ));
                return None;
            }
            return Some(("Betamon e Coelamon", DUPLA));
        }
        if self.marcar(52) {
            let (id, falas): (u32, &[&str]) = if betamon {
                (128,&[
                    "O que achou da minha lojinha?",
                    "Não sou muito bom em vendas, mas, como não tem mais ninguém, vou cuidar disso.",
                    "Traga mais Digimon para a cidade, tá?",
                ])
            } else {
                (
                    49,
                    &[
                        "Boas-vindas à minha loja! Vou fazer um bom preço para você, {jogador}.",
                        "Não levo muito jeito para vendas, mas ninguém mais leva.",
                        "Agora sou eu que cuido da loja. Espero que a gente faça bons negócios.",
                        "{jogador}, traga todos os Digimon que puder para a cidade.",
                    ],
                )
            };
            self.falas
                .extend(falas.iter().map(|s| (id, (*s).to_owned())));
            return None;
        }
        Some((
            if betamon {
                "Banca de Betamon"
            } else {
                "Banca de Coelamon"
            },
            SOZINHO,
        ))
    }
}

pub fn atender(j: &mut Jogo) {
    if !j.f.original || !j.f.campanha.banca() {
        return;
    }
    if let Some((titulo, itens)) = j.f.campanha.oferecer_banca() {
        bolsa::comercio(j, titulo, itens.to_vec());
    } else {
        crate::original::continuacao(j);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ilha::Ilha;
    use std::path::Path;
    #[test]
    fn limites_do_tapete_conferem_com_o_mapa() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let base = ilha.area(180).unwrap();
        let feira = ilha.area(181).unwrap();
        let mut n = (0, 0);
        for y in 0..100 {
            for x in 0..100 {
                let (u, v) = base.projetar(x as f32 + 0.5, y as f32 + 0.5);
                let grade = base.grade(u, v);
                let a = base.celula(u, v);
                let b = feira.celula(u, v);
                assert_eq!(parede(grade), a == 0 && b == 128);
                assert_eq!(balcao(grade), b == 81);
                n.0 += usize::from(parede(grade));
                n.1 += usize::from(balcao(grade));
            }
        }
        assert_eq!(n, (119, 59));
        assert!(balcao(base.grade(294.274, 135.732)));
        assert!(!parede(None) && !balcao(None));
    }
    #[test]
    fn os_dois_vendedores_em_qualquer_ordem() {
        for (um, outro, id) in [(204, 249, 128), (249, 204, 49)] {
            let mut c = Campanha::default();
            assert!(!c.banca());
            c.marcar(um);
            assert!(c.banca() && c.oferecer_banca().is_none());
            assert_eq!(c.proxima_fala().unwrap().0, id);
            while c.proxima_fala().is_some() {}
            assert_eq!(c.oferecer_banca().unwrap().1, &[0, 4, 38]);
            c.marcar(outro);
            assert!(c.oferecer_banca().is_none());
            assert_eq!(c.proxima_fala().unwrap().0, 128);
            assert_eq!(c.proxima_fala().unwrap().0, 49);
            assert_eq!(c.oferecer_banca().unwrap().1, &[0, 1, 4, 8, 22, 38]);
            assert_eq!(c.oferecer_banca().unwrap().1, DUPLA);
            for flag in [231, 245, 233, 247] {
                let mut com_loja = c.clone();
                com_loja.marcar(flag);
                assert!(!com_loja.banca() && com_loja.oferecer_banca().is_none());
            }
        }
    }

    #[test]
    fn sem_duplicar_betamon_ou_sobrepor_moradores() {
        let mut c = Campanha::default();
        for flag in [204, 249, 218, 232, 237] {
            c.marcar(flag);
        }
        let mut ns = Vec::new();
        c.povoar_hora(180, 21, &mut ns);
        c.elenco_banca(180, &mut ns);
        for id in [128, 49] {
            assert_eq!(ns.iter().filter(|n| n.id == id).count(), 1)
        }
        for (i, a) in ns.iter().enumerate() {
            for b in &ns[..i] {
                assert!(
                    crate::colisao::distancia(a.p, b.p) >= crate::colisao::separacao(a.id, b.id)
                );
            }
        }
        assert!(c.oferecer_banca().is_none());
        assert!(c.flags.contains(&95) && !c.flags.contains(&52));
    }
}
