// ROOM07/6 do disco USA. O registro 44 está em 0x801BDED8 + 0x185.
// Ao salvar, SLUS 80113368 copia só os primeiros 0x17C bytes deste bloco.
// Por isso a alternância atravessa visitas, mas não a gravação da partida.
#[derive(Default, Clone)]
struct AulaNinjamon {
    registro: u8,
    restantes: Option<u8>,
}

// DG.SCN 548906..549540 e 549560..550972. Uma entrada por caixa.
const ITENS_NINJAMON: &[&str] = &[
    "Entendo de itens.",
    "Existem 128 tipos de itens ao todo.",
    "Desses, 32 são alimentos.",
    "Alguns itens raros só crescem em certas regiões.",
    "Por exemplo, você pode achar uma Maçã azul na Floresta Nativa.",
    "Esses alimentos têm efeitos especiais. Escolha bem a hora de comê-los.",
];
const EVOLUCAO_NINJAMON: &[&str] = &[
    "Agora vou falar dos itens de digievolução.",
    "Como o nome diz, esses itens fazem os Digimon digievoluírem.",
    "Existem muitos tipos de itens de digievolução.",
    "Cada tipo leva a uma forma diferente.",
    "Por exemplo, se usar as Garras cinzentas, seu Digimon vai virar Greymon.",
    "São itens lendários. Alguns deles são únicos.",
    "Às vezes, seu Digimon fica sem os bônus que ganharia numa digievolução normal.",
    "A felicidade também diminui. Esses itens têm suas desvantagens.",
    "Por outro lado, é bom poder escolher em qual Digimon seu parceiro vai se transformar.",
    "Seu parceiro precisa estar no estágio imediatamente anterior ao da forma que você quer.",
    "Então, tome cuidado!",
];

impl Campanha {
    pub(crate) fn dica_ninjamon(&self) -> u8 {
        self.aula_ninjamon.registro
    }

    fn continuar_aula_ninjamon(&mut self, exibindo: bool) {
        let Some(n) = self.aula_ninjamon.restantes else {
            return;
        };
        if exibindo {
            self.aula_ninjamon.restantes = Some(n.saturating_sub(1));
        } else {
            if n == 0 {
                // 001E 012C e 001E 002C só depois de fechar a última caixa.
                self.aula_ninjamon.registro ^= 1;
            }
            self.aula_ninjamon.restantes = None;
        }
    }

    fn interromper_aula_ninjamon(&mut self) {
        if let Some(n) = self.aula_ninjamon.restantes.take() {
            for _ in 0..n {
                self.falas.pop_front();
            }
        }
    }
}

fn falar_loja_ninjamon(j: &mut crate::jogo::Jogo) -> bool {
    let c = &mut j.f.campanha;
    if c.local != Some(217)
        || !c.flag(258)
        || c.aula_ninjamon.restantes.is_some()
        || !c.falas.is_empty()
    {
        return false;
    }
    let aula = if c.dica_ninjamon() == 0 {
        ITENS_NINJAMON
    } else {
        EVOLUCAO_NINJAMON
    };
    c.aula_ninjamon.restantes = Some(aula.len() as u8);
    c.falas
        .extend(aula.iter().map(|&texto| (175, texto.to_owned())));
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

#[cfg(test)]
mod testes_loja_ninjamon {
    use super::*;

    fn loja() -> crate::jogo::Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = crate::jogo::Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.campanha.marcar(211);
        j.f.campanha.campo(217, 0, 10);
        assert!(!comercio::agir(&mut j, 217, 175));
        j.f.campanha.marcar(258);
        j
    }

    #[test]
    fn aulas_na_loja_alternam_ao_fechar_e_atravessam_a_escada() {
        let mut j = loja();
        let saldo = j.f.dinheiro;
        let pontos = j.f.campanha.prosperidade();
        for (registro, quantidade) in [(0, 6), (1, 11), (0, 6)] {
            assert!(comercio::agir(&mut j, 217, 175));
            for i in 0..quantidade {
                assert_eq!(j.autor, "Ninjamon");
                assert_eq!(j.f.campanha.dica_ninjamon(), registro);
                if i == 4 {
                    assert!(j.fala.contains(if registro == 0 {
                        "Maçã azul"
                    } else {
                        "Garras cinzentas"
                    }));
                }
                assert_eq!(crate::original::continuacao(&mut j), i + 1 < quantidade);
            }
            assert_eq!(j.f.campanha.dica_ninjamon(), 1 - registro);
            assert_eq!((j.f.dinheiro, j.f.campanha.prosperidade()), (saldo, pontos));
            j.f.campanha.campo(216, 0, 10);
            assert!(!comercio::agir(&mut j, 217, 175));
            j.f.campanha.campo(217, 0, 10);
        }
        assert_eq!(j.f.campanha.dica_ninjamon(), 1);
        let dados = serde_json::to_vec(&j.f.campanha).unwrap();
        let nova: Campanha = serde_json::from_slice(&dados).unwrap();
        assert!(nova.flag(258));
        assert_eq!(nova.dica_ninjamon(), 0);
    }

    #[test]
    fn interromper_antes_da_ultima_caixa_nao_alterna() {
        let mut j = loja();
        assert!(comercio::agir(&mut j, 217, 175));
        assert!(!comercio::agir(&mut j, 217, 175));
        assert!(crate::original::continuacao(&mut j));
        j.f.campanha.campo(216, 0, 10);
        assert!(j.f.campanha.proxima_fala().is_none());
        j.f.campanha.campo(217, 0, 10);
        assert!(comercio::agir(&mut j, 217, 175));
        assert_eq!(j.fala, "Entendo de itens.");
    }
}
