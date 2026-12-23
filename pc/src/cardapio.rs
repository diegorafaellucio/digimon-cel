//! Preços e efeitos do balcão da cidade, eventos 217/51 e 218/51 de DG.SCN.
//! A tabela é gerada por cardapio.py. Cada linha inclui o endereço das
//! instruções de atributo para conferência no disco da edição americana.
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Deltas do script. Os dois primeiros ganhos alteram os máximos de PV e PM,
/// sem restaurar os valores atuais. Cansaço já vem com sinal negativo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Efeito {
    pub ganhos: [i32; 6],
    pub cansaco: i32,
    pub felicidade: i32,
    pub disciplina: i32,
    pub energia: i32,
    pub peso: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prato {
    pub nome: &'static str,
    pub bits: i32,
    efeitos: [Efeito; 3],
    quantidade: usize,
}

impl Prato {
    /// Todas as possibilidades de uma receita, sem adiantar o sorteio.
    pub fn variacoes(&self) -> &[Efeito] {
        &self.efeitos[..self.quantidade]
    }

    /// A ordem das verificações faz parte do atendimento. O chamador debita
    /// o preço e aplica o efeito somente se o pedido for aceito.
    pub fn pedir(&self, bits: i32, com_fome: bool, sorte: u32) -> Result<Efeito, &'static str> {
        if bits < self.bits {
            return Err("Você não tem Bits suficientes.");
        }
        if !com_fome {
            return Err("Seu parceiro está sem fome.");
        }
        // Digitamamon grava no PStat 110 um resultado de 0 a 2. A rotina
        // 800A36D4 multiplica o rand de 15 bits pelo número de alternativas
        // e descarta a fração. A semente do PC já foi sorteada pelo chamador.
        let opcoes = self.variacoes();
        let aleatorio = (sorte >> 17) as usize;
        Ok(opcoes[aleatorio * opcoes.len() >> 15])
    }
}

/// ID do ator presente em ROOM05A/B. A ordem segue as três opções da tela.
pub fn pratos(atc: u32) -> &'static [Prato] {
    static TABELA: OnceLock<BTreeMap<u32, Vec<Prato>>> = OnceLock::new();
    let todos = TABELA.get_or_init(|| {
        let mut tabela = BTreeMap::<u32, Vec<Prato>>::new();
        for linha in include_str!("../recursos/dados/cardapio.tsv")
            .lines()
            .skip(1)
        {
            let mut coluna = linha.split('\t');
            let chef = coluna.next().unwrap().parse().unwrap();
            let nome = coluna.next().unwrap();
            let bits = coluna.next().unwrap().parse().unwrap();
            let indice: usize = coluna.next().unwrap().parse().unwrap();
            let mut ler = || coluna.next().unwrap().parse::<i32>().unwrap();
            let efeito = Efeito {
                ganhos: std::array::from_fn(|_| ler()),
                cansaco: ler(),
                felicidade: ler(),
                disciplina: ler(),
                energia: ler(),
                peso: ler(),
            };
            let menu = tabela.entry(chef).or_default();
            if indice == 0 {
                menu.push(Prato {
                    nome,
                    bits,
                    efeitos: [efeito; 3],
                    quantidade: 1,
                });
            } else {
                let prato = menu.last_mut().expect("prato anterior à variante");
                assert_eq!(
                    (prato.nome, prato.bits, prato.quantidade),
                    (nome, bits, indice)
                );
                prato.efeitos[indice] = efeito;
                prato.quantidade += 1;
            }
        }
        tabela
    });
    todos.get(&atc).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod testes_cardapio {
    use super::*;

    #[test]
    fn seis_cozinheiros_18_pratos_e_24_efeitos() {
        let mut n = 0;
        for (id, precos) in [
            (133, [400, 1200, 3500]),
            (132, [400, 1000, 2500]),
            (144, [1000, 2500, 5000]),
            (145, [300, 700, 1600]),
            (150, [1500, 4000, 9000]),
            (174, [1000, 2500, 6000]),
        ] {
            let menu = pratos(id);
            assert_eq!(menu.len(), 3);
            for (prato, bits) in menu.iter().zip(precos) {
                assert_eq!(prato.bits, bits);
                assert_eq!(prato.variacoes().len(), if id == 174 { 3 } else { 1 });
                n += prato.variacoes().len();
                for e in prato.variacoes() {
                    assert_eq!(e.cansaco, if id == 145 { -2 } else { -5 });
                    assert!(e.energia > 0 && e.peso >= 0);
                }
            }
        }
        assert_eq!(n, 24);
        assert!(pratos(161).is_empty());
        assert!(pratos(0).is_empty());
    }

    #[test]
    fn testa_saldo_antes_da_fome_e_aceita_preco_exato() {
        let p = pratos(145)[0];
        assert_eq!(
            p.pedir(299, false, 0),
            Err("Você não tem Bits suficientes.")
        );
        assert!(p.pedir(299, true, 0).is_err());
        assert_eq!(p.pedir(300, false, 0), Err("Seu parceiro está sem fome."));
        assert_eq!(
            p.pedir(300, true, 0),
            Ok(Efeito {
                ganhos: [0, 10, 0, 0, 1, 0],
                cansaco: -2,
                felicidade: 3,
                disciplina: 0,
                energia: 12,
                peso: 2,
            })
        );
    }

    #[test]
    fn ganhos_seguem_instrucoes_mesmo_quando_a_fala_diverge() {
        let panela = pratos(133)[2].pedir(3500, true, 0).unwrap();
        assert_eq!((panela.disciplina, panela.energia), (1, 20));
        assert_eq!(
            pratos(132)[2].pedir(2500, true, u32::MAX).unwrap().ganhos,
            [50, 0, 0, 5, 3, 0]
        );
        assert_eq!(pratos(150)[0].pedir(1500, true, 1).unwrap().peso, 0);
        assert_eq!(
            pratos(174)[2].pedir(6000, true, 0).unwrap().ganhos,
            [30, 0, 3, 0, 3, 0]
        );
    }

    #[test]
    fn tres_resultados_de_digitamamon_separam_faixas_do_sorteio() {
        let tigela = pratos(174)[2];
        let op = tigela.variacoes();
        assert_eq!(op[1].ganhos, [0, 30, 0, 3, 0, 3]);
        assert_eq!(op[2].ganhos, [40, 40, 4, 4, 4, 4]);
        for (sorte, indice) in [
            (0, 0),
            (10922, 0),
            (10923, 1),
            (21845, 1),
            (21846, 2),
            (32767, 2),
        ] {
            assert_eq!(tigela.pedir(6000, true, sorte << 17), Ok(op[indice]));
        }
    }
}
