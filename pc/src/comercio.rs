//! ROOM06, ROOM07 e a feira sazonal da Savana Gear.
use super::{dados, Campanha, Posicao};
use crate::{
    bolsa,
    elenco::Npc,
    janela::*,
    jogo::{Ficha, Jogo, Modo},
    som::Som,
    tela::*,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Balcao {
    #[serde(flatten)]
    ator: Posicao,
    flag: u16,
    turno: u32,
    visita: u16,
}
#[derive(Deserialize)]
pub(super) struct Comercio {
    porta: Vec<(usize, usize)>,
    bloqueios: Vec<(usize, usize, usize)>,
    terreo: [Balcao; 4],
    andar: [Balcao; 4],
    piximon: Posicao,
    punimon: Posicao,
    ninjamon: Posicao,
    mercadores: [Posicao; 2],
    prateleiras: [Vec<u8>; 4],
    exclusivos: [u8; 4],
    especiais: [Vec<u8>; 4],
    cartas: Catalogo,
}
fn regras() -> &'static Comercio {
    &dados().comercio
}
pub fn porta(grade: Option<(f32, f32)>) -> bool {
    grade.is_some_and(|(x, y)| regras().porta.contains(&(x as usize, y as usize)))
}
pub fn parede(grade: Option<(f32, f32)>) -> bool {
    grade.is_some_and(|(x, y)| {
        regras()
            .bloqueios
            .iter()
            .any(|&(l, a, b)| l == y as usize && (a..=b).contains(&(x as usize)))
    })
}
pub fn feira(dia: u32) -> bool {
    dia.saturating_sub(1) % 30 < 15
}

impl Campanha {
    fn balcoes(&self, superior: bool) -> &'static [Balcao; 4] {
        if superior {
            &regras().andar
        } else {
            &regras().terreo
        }
    }
    pub fn loja(&self) -> bool {
        self.balcoes(false)
            .iter()
            .any(|b| self.flags.contains(&b.flag))
    }
    pub fn escada(&self) -> bool {
        self.balcoes(true)
            .iter()
            .any(|b| self.flags.contains(&b.flag))
    }
    fn equipe(&self) -> usize {
        self.balcoes(false)
            .iter()
            .filter(|b| self.flags.contains(&b.visita))
            .count()
    }
    pub fn maquina_cartas(&self) -> bool {
        self.equipe() >= 3
    }
    // MAPHEAD primeiro apresenta o novo vendedor, depois usa o turno de seis horas.
    fn indice(&self, superior: bool) -> Option<usize> {
        if let Some((i, _)) = self.plantao.filter(|(i, _)| *i < 4) {
            return Some(i);
        }
        let lista = self.balcoes(superior);
        lista
            .iter()
            .position(|b| self.flags.contains(&b.flag) && !self.flags.contains(&b.visita))
            .or_else(|| {
                lista
                    .iter()
                    .position(|b| self.flags.contains(&b.flag) && self.hora / 6 == b.turno / 6)
            })
            .or_else(|| lista.iter().position(|b| self.flags.contains(&b.flag)))
    }
    fn piximon(&self) -> bool {
        if let Some((_, pix)) = self.plantao {
            return pix;
        }
        self.recrutou(55)
            && self.sorte % 10 <= 1
            && !self
                .balcoes(false)
                .iter()
                .any(|b| self.flags.contains(&b.flag) && !self.flags.contains(&b.visita))
    }
    pub(super) fn comerciantes(&mut self, area: usize, ns: &mut Vec<Npc>) {
        match area {
            216 | 217 => {
                let alto = area == 217;
                ns.clear();
                if let Some(i) = self.indice(alto) {
                    // A equipe e a aparição de Piximon são fixadas ao entrar.
                    // Comprar uma carta usa o sorteador, mas não muda o turno.
                    self.plantao = Some((i, !alto && self.piximon()));
                    self.balcoes(alto)[i].ator.inserir(ns, false, None);
                }
                if alto {
                    if self.recrutou(58) {
                        regras().ninjamon.inserir(ns, false, None);
                    }
                } else {
                    regras().punimon.inserir(ns, false, None);
                    if self.piximon() {
                        regras().piximon.inserir(ns, false, None);
                    }
                }
            }
            131 => {
                ns.clear();
                for m in regras().mercadores {
                    ns.push(Npc {
                        id: m.id,
                        p: m.p,
                        ang: m.ang,
                        combate: false,
                        pv: 500,
                        bits: 0,
                    });
                }
            }
            _ => {}
        }
    }
    fn estoque(&self, superior: bool, i: usize) -> Vec<u8> {
        if superior {
            return regras().especiais[i].clone();
        }
        let nivel = match self.equipe() {
            0 | 1 => 0,
            2 | 3 => 1,
            _ => 2,
        };
        let mut v = regras().prateleiras[nivel].clone();
        v.push(regras().exclusivos[i]);
        v.sort_unstable();
        v
    }
    pub fn dica_loja(&self) -> Option<&'static str> {
        match (self.local?, self.celula) {
            (216, 81) if self.loja() => Some("X    Comprar ou vender itens"),
            (216, 82) if self.piximon() => Some("X    Falar com Piximon"),
            (216, 83) if self.maquina_cartas() => Some("X    Máquina de cartas"),
            (131, 81) => Some("X    Loja de cartas"),
            (131, 82) => Some("X    Loja de usados"),
            _ => None,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Etapa {
    #[default]
    Fora,
    Manual,
    Maquina,
    Resultado(u8, bool),
    Venda,
    Mercado,
    Pacote,
    Abrir([u8; 3], usize),
    Negociar(bool),
    Usados,
    Recompra(Option<u8>, u8),
}
use Etapa::*;

fn atender(j: &mut Jogo, alto: bool) {
    let c = &mut j.f.campanha;
    let Some(i) = c.indice(alto) else { return };
    let b = &c.balcoes(alto)[i];
    if c.marcar(b.visita) {
        let texto = if alto {
            [
                "Olá, amigos! Minha loja tem coisas bem diferentes.",
                "Olhe só! Trouxe itens que você não encontra em qualquer lugar.",
                "Sabia que viria. Consegue dominar o poder destes discos?",
                "Adoro lugares escuros. Esta loja é perfeita!",
            ][i]
        } else if c.equipe() == 1 {
            ["Bem-vindo à minha loja! Vou vender todo tipo de item. Com mais ajudantes posso trazer novidades.","Abri uma loja de itens. Com mais ajudantes vou poder oferecer uma variedade maior.","Resolvi abrir uma loja de itens. Volte sempre! Ainda temos poucas coisas, mas logo vamos crescer.","Abri uma loja de itens! Conforme a cidade crescer, vamos ter mais produtos."][i]
        } else {
            [
                "Comecei a ajudar na loja! Compre bastante, hein?",
                "A partir de hoje vou trabalhar aqui. Volte sempre!",
                "Decidi ajudar na loja. Pode vir quando quiser!",
                "É o lugar perfeito para mim. Vou trabalhar muito!",
            ][i]
        };
        let autor = j.nome(b.ator.id).to_string();
        j.dizer(&autor, texto);
        return;
    }
    let estoque = c.estoque(alto, i);
    bolsa::comercio(
        j,
        if alto {
            "Loja especial"
        } else {
            "Loja de itens"
        },
        estoque,
    )
}

pub fn agir(j: &mut Jogo, area: usize, id: u32) -> bool {
    let c = &j.f.campanha;
    match (area,id){
        (216,151|163|153|165)=>atender(j,false),
        (217,135|170|137|130)=>atender(j,true),
        (216,15)=>j.dizer("Punimon","Se faltar espaço na mochila, procure um chaveiro. Vale a pena voltar aos lugares que você já explorou."),
        (217,175) => return super::falar_loja_ninjamon(j),
        (216,173) if c.piximon()=>mostrar(j,Manual,"Piximon","Com o Manual de treino você melhora os resultados na academia. Custa 50.000 Bits. Vai levar?"),
        (125,127) if c.album.qtd(30)>0=>mostrar(j,Venda,"DemiMeramon","Coleciono cartas de Meramon. Você me vende uma por 1.500 Bits?"),
        _=>return false,
    }
    true
}
pub fn ponto(j: &mut Jogo) {
    match (j.f.campanha.local, j.f.campanha.celula) {
        (Some(216), 81) => atender(j, false),
        (Some(216), 82) => {
            agir(j, 216, 173);
        }
        (Some(216), 83) => mostrar(
            j,
            Maquina,
            "Máquina de cartas",
            "Cada carta custa 100 Bits. Quer tentar?",
        ),
        (Some(131), 81) => abrir_feira(j),
        (Some(131), 82) => mostrar(j, Usados, "Loja de usados", "O que você procura?"),
        _ => {}
    }
}
fn mostrar(j: &mut Jogo, e: Etapa, nome: &str, msg: &str) {
    j.pc.comercio = e;
    j.pc.resposta = None;
    j.escolha = 0;
    j.dizer(nome, msg)
}
#[path="recompra.rs"]
pub(crate) mod recompra;
include!("cartas.rs");

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn calendario_e_turnos_das_lojas() {
        for d in 1..=90 {
            assert_eq!(feira(d), (d - 1) % 30 < 15)
        }
        let mut c = Campanha::default();
        assert!(!c.loja() && !c.escada() && !c.maquina_cartas());
        for (i, flag) in [231, 245, 233, 247].into_iter().enumerate() {
            c.marcar(flag);
            assert_eq!(c.indice(false), Some(i));
            c.marcar(65 + i as u16);
            assert_eq!(c.maquina_cartas(), i >= 2);
            assert_eq!(c.estoque(false, i).len(), [11, 13, 13, 16][i]);
        }
        for (i, flag) in [211, 252, 213, 206].into_iter().enumerate() {
            c.marcar(flag);
            assert_eq!(c.indice(true), Some(i));
            c.marcar(70 + i as u16);
        }
        for hora in 0..24 {
            c.hora = hora;
            assert_eq!(c.indice(false), Some([2, 1, 0, 3][hora as usize / 6]));
            assert_eq!(c.indice(true), Some(hora as usize / 6))
        }
    }
    #[test]
    fn tabelas_de_sorteio_e_66_artes_do_disco() {
        for (pacote, esperado) in [(false, [1, 2, 7, 20, 70]), (true, [1, 4, 15, 30, 50])] {
            let mut quantidades = [0; 5];
            for i in 0..100 {
                quantidades[grupo(i, pacote)] += 1
            }
            assert_eq!(quantidades, esperado)
        }
        for i in 0..66 {
            let pixels = arte(i);
            assert_eq!(pixels.len(), 150 * 180);
            assert!(pixels.iter().any(|&p| p != pixels[0]));
            assert!(!nome(i).is_empty())
        }
    }
    #[test]
    fn limite_de_copias_saldo_e_revenda() {
        let mut f = Ficha {
            dinheiro: 99,
            ..Default::default()
        };
        assert!(maquina(&mut f).is_none());
        assert_eq!(f.dinheiro, 99);
        f.dinheiro = 100;
        let (id, ok) = maquina(&mut f).unwrap();
        assert!(ok && (1..=64).contains(&id));
        assert_eq!(f.dinheiro, 0);
        for i in 0..9 {
            assert_eq!(f.campanha.album.receber(30), i + u8::from(id == 30) < 9)
        }
        assert!(!f.campanha.album.receber(30));
        assert_eq!(f.campanha.album.qtd(30), 9);
        f = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
        assert!(vender(&mut f, 30, 1500));
        assert_eq!((f.campanha.album.qtd(30), f.dinheiro), (8, 1500));
        f.dinheiro = 999990;
        assert!(!vender(&mut f, 30, 1500));
        assert_eq!(f.campanha.album.qtd(30), 8);
        for i in [0, 65] {
            assert!(f.campanha.album.receber(i));
            assert!(!f.campanha.album.retirar(i))
        }
    }
}
