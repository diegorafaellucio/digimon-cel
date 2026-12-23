//! Objetos sorteados pela seção 254 de DG.SCN, extraídos por coleta.py.
//! Uma entrada no mapa vale um sorteio por grupo, mesmo se sair de mãos
//! vazias. O chão transitório é reconstruído ao carregar a partida.
use crate::bolsa::Queda;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Ponto {
    item: u8,
    pos: (f32, f32),
    #[serde(default)]
    inacessivel: bool,
}

impl Ponto {
    fn corresponde(&self, q: &Queda) -> bool {
        self.item == q.item && self.pos == q.pos
    }
}

#[derive(Deserialize)]
struct Opcao {
    ate: u8,
    itens: Vec<Ponto>,
}

#[derive(Deserialize)]
struct Sorteio {
    opcoes: Vec<Opcao>,
}

#[derive(Deserialize)]
struct Mapa {
    area: usize,
    sorteios: Vec<Sorteio>,
}

fn mapas() -> &'static [Mapa] {
    static DADOS: OnceLock<Vec<Mapa>> = OnceLock::new();
    DADOS.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/coleta.json"))
            .expect("tabela de coleta do disco")
    })
}

fn mapa(area: usize) -> Option<&'static Mapa> {
    let i = mapas().binary_search_by_key(&area, |m| m.area).ok()?;
    Some(&mapas()[i])
}

impl Mapa {
    fn pontos(&self) -> impl Iterator<Item = (usize, &Ponto)> {
        self.sorteios
            .iter()
            .flat_map(|s| &s.opcoes)
            .flat_map(|op| &op.itens)
            .enumerate()
    }

    fn sortear(&self, mut cem: impl FnMut() -> u8) -> u16 {
        let mut ativos = 0;
        let mut i = 0;
        for grupo in &self.sorteios {
            let valor = cem();
            let mut anterior = 0;
            for op in &grupo.opcoes {
                // Todos os itens da faixa ganhadora aparecem juntos. Os
                // demais ramos usam o mesmo número, como na prova de Amida.
                for ponto in &op.itens {
                    if !ponto.inacessivel && (anterior..op.ate).contains(&valor) {
                        ativos |= 1 << i;
                    }
                    i += 1;
                }
                anterior = op.ate;
            }
        }
        ativos
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Coleta {
    area: Option<usize>,
    // Um bit para cada ponto na ordem do script, no máximo 15 em Amida.
    ativos: u16,
    sorte: u32,
    #[serde(skip)]
    centarumon: bool,
}

impl Coleta {
    // Usado somente no começo dos testes. A coleta normal parte do relógio.
    #[cfg(test)]
    pub(crate) fn semente_ensaio(&mut self, inicial: u32) {
        assert!(self.area.is_none() && self.sorte == 0 && inicial != 0);
        self.sorte = inicial;
    }

    /// A flag 236 encerra a seção de entrada de TROP06 antes dos sorteios.
    pub fn amida(&mut self, recrutado: bool) {
        self.centarumon = recrutado;
    }

    // Mesma família de gerador da campanha, independente das rolagens
    // dos NPCs. O PS1 usa seu próprio estado aleatório global.
    fn cem(&mut self) -> u8 {
        if self.sorte == 0 {
            self.sorte = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |t| t.subsec_nanos().max(1));
        }
        self.sorte ^= self.sorte << 13;
        self.sorte ^= self.sorte >> 17;
        self.sorte ^= self.sorte << 5;
        (self.sorte % 100) as u8
    }

    /// Chamado depois de filtrar quedas de outras áreas, inclusive nos
    /// mapas sem coleta. Não altera prêmios de luta nem baús de campanha.
    pub fn povoar(&mut self, area: usize, chao: &mut Vec<Queda>) {
        let tabela = mapa(area);
        if self.area != Some(area) {
            self.area = Some(area);
            self.ativos = match tabela {
                Some(m) if area != 17 || !self.centarumon => m.sortear(|| self.cem()),
                _ => 0,
            };
        }
        if self.ativos == 0 {
            return;
        }
        if let Some(m) = tabela {
            for (i, ponto) in m.pontos() {
                if self.ativos & (1 << i) != 0
                    && !ponto.inacessivel
                    && !chao.iter().any(|q| q.area == area && ponto.corresponde(q))
                {
                    chao.push(Queda {
                        area,
                        pos: ponto.pos,
                        item: ponto.item,
                    });
                }
            }
        }
    }

    /// Só após inserir na bolsa. Se estiver cheia o item continua no chão.
    pub fn recolheu(&mut self, q: &Queda) {
        if self.area != Some(q.area) || self.ativos == 0 {
            return;
        }
        if let Some(m) = mapa(q.area) {
            for (i, ponto) in m.pontos() {
                if ponto.corresponde(q) {
                    self.ativos &= !(1 << i);
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn repetir_coleta_desde_o_inicio_da_partida() {
        let percurso = || {
            let mut c = Coleta::default();
            c.semente_ensaio(38458);
            let mut chao = Vec::new();
            (0..128).map(|_| {
                c.povoar(1, &mut chao);
                let estado = (c.sorte, c.ativos);
                c.povoar(1, &mut chao);
                assert_eq!((c.sorte, c.ativos), estado);
                c.povoar(9, &mut chao);
                chao.clear();
                estado
            }).collect::<Vec<_>>()
        };
        let a = percurso();
        assert_eq!(a, percurso());
        assert!(a.iter().any(|x| x.1 & 2 != 0));
        assert!(a.iter().any(|x| x.1 & 2 == 0));
    }

    #[test]
    fn distribuicao_e_agrupamento_do_disco() {
        assert_eq!(mapas().len(), 76);
        assert!(mapas().windows(2).all(|v| v[0].area < v[1].area));
        let mut total = [0usize; 3];
        for m in mapas() {
            assert!(m.pontos().count() <= 16);
            for (_, p) in m.pontos().filter(|(_, p)| !p.inacessivel) {
                total[0] += 1;
                total[1] += usize::from(p.item == 44);
                total[2] += usize::from(p.item == 69);
            }
        }
        assert_eq!(total, [237, 154, 26]);
        let margem = mapa(0).unwrap();
        let mut fila = [99, 99, 9, 99, 99].into_iter();
        assert_eq!(margem.sortear(|| fila.next().unwrap()), 0b11100);
        assert_eq!(margem.sortear(|| 99), 0);
        let mut chances = [0u16; 3];
        for valor in 0..100 {
            let mask = mapa(109).unwrap().sortear(|| valor);
            for (i, c) in chances.iter_mut().enumerate() {
                *c += (mask >> i) & 1;
            }
        }
        assert_eq!(chances, [3, 30, 40]);
    }

    #[test]
    fn amida_alternativas_exclusivas_e_flag_236() {
        let m = mapa(17).unwrap();
        let mut feliz = 0;
        for valor in 0..100 {
            let sorteio = m.sortear(|| valor);
            let itens: Vec<_> = m
                .pontos()
                .filter(|(i, _)| sorteio & (1 << i) != 0)
                .map(|(_, p)| p)
                .collect();
            for (i, p) in itens.iter().enumerate() {
                assert!(itens[..i].iter().all(|q| p.pos != q.pos));
                feliz += i32::from(p.item == 69);
            }
        }
        assert_eq!(feliz, 8);
        let mut c = Coleta::default();
        c.amida(true);
        c.povoar(17, &mut Vec::new());
        assert_eq!((c.ativos, c.sorte), (0, 0));
    }

    #[test]
    fn um_sorteio_por_visita_e_coleta_persistente() {
        let mut c: Coleta = serde_json::from_str(r#"{"sorte":473}"#).unwrap();
        let mut chao = vec![];
        c.povoar(109, &mut chao);
        let seed = c.sorte;
        c.povoar(109, &mut chao);
        assert_eq!(chao.len(), 3);
        assert_eq!(chao[0].item, 69);
        assert_eq!(c.sorte, seed);
        let mut premio = chao[0];
        premio.pos.0 += 1.;
        c.recolheu(&premio);
        assert_eq!(c.ativos, 7);
        c.recolheu(&chao.remove(0));
        let mut salvo: Coleta = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        chao.clear();
        salvo.povoar(109, &mut chao);
        assert_eq!(chao.len(), 2);
        assert!(chao.iter().all(|q| q.item == 44));
        assert_eq!(salvo.sorte, seed);
        for item in chao.drain(..) {
            salvo.recolheu(&item);
        }
        salvo.povoar(109, &mut chao);
        assert!(chao.is_empty());
        salvo.povoar(204, &mut chao);
        salvo.povoar(109, &mut chao);
        assert_ne!(salvo.sorte, seed);
    }
}
