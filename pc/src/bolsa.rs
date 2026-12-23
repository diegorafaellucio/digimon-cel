//! Itens do compêndio. A bolsa guarda só as pilhas do jogador. A carne
//! usa o mesmo contador da alimentação, de Palmon e das recompensas.
use crate::{
    janela::{Teclas, BAIXO, CIMA, DIR, ESQ, MENU, OK, VOLTAR},
    jogo::{Ficha, Jogo, Modo},
    mapas::INICIO,
    som::Som,
    tela::{lerp, Tela, H, INK, LIGHT, MINT, NAVY, SUN, W, WHITE},
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

#[path = "mochila.rs"]
mod mochila;
pub(crate) use mochila::sincronizar as ordenar_pilhas;

const CARNE: u8 = 38;
const PILOTO: u8 = 22;
const LIMITE: i32 = 99;
const LOJA: [u8; 49] = [
    CARNE, 0, 1, PILOTO, 32, 13, 14, 39, 44, 48, 52, 40, 2, 3, 62, 23, 24, 26, 27, 28, 4, 5, 6, 7,
    25, 41, 42, 43, 45, 47, 49, 51, 53, 54, 55, 34, 33, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20,
    21,
];

#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bolsa(BTreeMap<u8, u16>);
impl Default for Bolsa {
    fn default() -> Self {
        Self(BTreeMap::from([(0, 2), (PILOTO, 1)]))
    }
}

#[derive(Deserialize)]
struct Produto {
    pt: String,
    preco: i32,
    evolui: Option<u32>,
    #[serde(default)]
    cor: u8,
    #[serde(default)]
    descartavel: bool,
}
#[derive(Deserialize)]
struct Premio {
    item: u8,
    chance: u8,
}
#[derive(Default, Deserialize)]
pub struct Catalogo {
    itens: Vec<Produto>,
    especies: Vec<Premio>,
    #[serde(skip)]
    vender: bool,
    #[serde(skip)]
    mensagem: String,
    #[serde(skip)]
    erro: bool,
    #[serde(skip)]
    controle: mochila::Controle,
    #[serde(skip)]
    balcao: Option<(&'static str, Vec<u8>)>,
}

impl Catalogo {
    pub fn novo(dir: &Path) -> Self {
        std::fs::read(dir.join("dados/compendio.json"))
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default()
    }
    pub(crate) fn nome(&self, id: u8) -> &str {
        self.itens
            .get(id as usize)
            .map(|i| i.pt.as_str())
            .unwrap_or("Item")
    }
    pub(crate) fn preco_disco(&self,id:u8)->i32 {
        self.itens.get(id as usize).map_or(0,|p|p.preco).max(0)
    }
    // Escala de preços do PC. Uma carne continua a custar 25 Bits.
    pub(crate) fn preco(&self, id: u8) -> i32 {
        let valor = self.preco_disco(id);
        if self.balcao.is_some() {
            return if self.vender { valor / 2 } else { valor };
        }
        let compra = if valor <= 300 {
            valor / 2
        } else {
            150 + (valor - 300) / 6
        }
        .min(600);
        if self.vender {
            compra / 2
        } else {
            compra
        }
    }
    fn recado(&mut self, msg: impl Into<String>, erro: bool) {
        self.mensagem = msg.into();
        self.erro = erro;
    }
}

pub(crate) fn pode_descartar(j:&Jogo,id:u8)->bool{mochila::descartavel(j,id)}

pub fn quantidade(f: &Ficha, id: u8) -> i32 {
    if id == CARNE {
        f.comida.max(0)
    } else {
        f.bolsa.0.get(&id).copied().unwrap_or(0) as i32
    }
}

// Pilhas antigas acima do limite ainda permitem consumir ou vender.
pub(crate) fn mudar(f: &mut Ficha, id: u8, delta: i32) -> bool {
    let atual = quantidade(f, id);
    let Some(novo) = atual.checked_add(delta) else {
        return false;
    };
    if id == u8::MAX || novo < 0 || (delta > 0 && novo > LIMITE) {
        return false;
    }
    if f.original && atual == 0 && novo > 0 && !mochila::tem_espaco(f) {
        return false;
    }
    if id == CARNE {
        f.comida = novo
    } else if novo == 0 {
        f.bolsa.0.remove(&id);
    } else {
        f.bolsa.0.insert(id, novo as u16);
    }
    if f.original && (atual == 0 || novo == 0) {
        mochila::sincronizar(f);
    }
    true
}

pub(crate) fn cabe_uma(f: &Ficha, id: u8) -> bool {
    let n = quantidade(f, id);
    n < LIMITE && (n != 0 || !f.original || mochila::tem_espaco(f))
}

/// Recompensas entram na pilha existente ou no primeiro espaço vazio.
pub fn receber(f: &mut Ficha, id: u8, n: i32) -> bool {
    if n <= 0 {
        return false;
    }
    if id == CARNE && !f.original {
        f.comida = f.comida.saturating_add(n);
        return true;
    }
    let cabe = n.min(LIMITE - quantidade(f, id));
    cabe > 0 && mudar(f, id, cabe)
}

/// Entrega única na conversa com Tokomon. O roteiro controla a flag da conversa.
pub fn kit_inicial(f: &mut Ficha) {
    for (id, n) in [(0, 3), (CARNE, 3), (4, 3), (11, 1), (13, 2), (14, 1)] {
        let antes = quantidade(f, id);
        receber(f, id, n);
        // Se a conversa foi adiada até a mochila lotar, o restante vai ao banco.
        let saldo = n - (quantidade(f, id) - antes);
        if saldo > 0 {
            let reserva = f.banco.0.entry(id).or_default();
            if *reserva < LIMITE as u16 {
                *reserva = (*reserva + saldo as u16).min(LIMITE as u16);
            }
        }
    }
}

pub fn vazia() -> Bolsa {
    Bolsa(BTreeMap::new())
}

pub fn banco(j: &mut Jogo) {
    abrir(j, false);
    j.modo = Modo::Banco;
}

pub(crate) fn guardado(f: &Ficha, id: u8) -> i32 {
    f.banco.0.get(&id).copied().unwrap_or(0) as i32
}

fn transferir(j: &mut Jogo, id: u8) -> Result<String, &'static str> {
    let n = guardado(&j.f, id);
    let retirar = j.itens.vender;
    if retirar && n == 0 {
        return Err("Sem unidades depositadas.");
    }
    if !retirar && n >= LIMITE {
        return Err("Você já guardou 99 unidades desse item.");
    }
    if !mudar(&mut j.f, id, if retirar { 1 } else { -1 }) {
        return Err(if retirar {
            "Mochila cheia para este item."
        } else {
            "Item indisponível."
        });
    }
    let novo = if retirar { n - 1 } else { n + 1 };
    if novo == 0 {
        j.f.banco.0.remove(&id);
    } else {
        j.f.banco.0.insert(id, novo as u16);
    }
    Ok(format!(
        "{}   •   {}   •   No banco   × {novo}",
        if retirar { "Retirada" } else { "Depósito" },
        j.itens.nome(id)
    ))
}

pub(crate) fn lista(j: &Jogo) -> Vec<u8> {
    if j.modo == Modo::Banco && j.itens.vender {
        return j
            .f
            .banco
            .0
            .iter()
            .filter_map(|(&id, &n)| (n > 0 && (id as usize) < j.itens.itens.len()).then_some(id))
            .collect();
    }
    if j.modo == Modo::Loja && !j.itens.vender {
        return j
            .itens
            .balcao
            .as_ref()
            .map(|(_, v)| v.as_slice())
            .unwrap_or(&LOJA)
            .iter()
            .copied()
            .filter(|&id| j.itens.preco(id) > 0)
            .collect();
    }
    let mut v = vec![];
    for id in LOJA.into_iter().chain(j.f.bolsa.0.keys().copied()) {
        if quantidade(&j.f, id) > 0 && (id as usize) < j.itens.itens.len() && !v.contains(&id) {
            v.push(id);
        }
    }
    v
}

pub fn comercio(j: &mut Jogo, titulo: &'static str, itens: Vec<u8>) {
    abrir(j, true);
    j.itens.balcao = Some((titulo, itens));
}

pub fn abrir(j: &mut Jogo, loja: bool) {
    j.itens.balcao = None;
    j.modo = if loja { Modo::Loja } else { Modo::Bolsa };
    j.escolha = 0;
    j.anda = false;
    j.segue = false;
    j.dura = 0.;
    j.itens.vender = false;
    j.itens.recado("", false);
    if j.f.original && !loja {
        mochila::sincronizar(&mut j.f);
        j.itens.controle = Default::default();
    }
}

#[derive(Clone, Copy)]
pub struct Queda {
    pub area: usize,
    pub pos: (f32, f32),
    pub item: u8,
}

pub fn deixar_premio(j: &mut Jogo, area: usize, id: u32, pos: (f32, f32), sorte: i32) {
    let Some(&Premio { item, chance }) = j.itens.especies.get(id as usize) else {
        return;
    };
    if sorte < chance as i32 && (item as usize) < j.itens.itens.len() {
        j.f.no_chao.push(Queda { area, pos, item });
    }
}

pub fn recolher(j: &mut Jogo, indice: usize) {
    let Some(&Queda { item, .. }) = j.f.no_chao.get(indice) else {
        return;
    };
    if mudar(&mut j.f, item, 1) {
        let premio = j.f.no_chao.remove(indice);
        if j.f.original {
            j.f.campanha.abrir_bau(&premio);
            j.f.coleta.recolheu(&premio);
        }
        j.aviso(format!("{}   +1", j.itens.nome(item)));
    } else {
        j.aviso("Mochila cheia. Libere espaço antes de recolher o item.");
    }
}

pub fn premio(j: &mut Jogo, id: u32) {
    let Some(&Premio { item, chance }) = j.itens.especies.get(id as usize) else {
        return;
    };
    if chance == 0 || item as usize >= j.itens.itens.len() {
        return;
    }
    // Sorteio reproduzível para a mesma vitória. Não depende do relógio do PC.
    let f = &j.f;
    let mut x =
        f.dia.wrapping_mul(0x9e3779b9) ^ f.xp.rotate_left(7) ^ (f.m as u32).rotate_left(17) ^ id;
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    if (x ^ (x >> 16)) % 100 >= chance as u32 {
        return;
    }
    if mudar(&mut j.f, item, 1) {
        j.aviso(format!("Item extra   •   {}   +1", j.itens.nome(item)));
    } else {
        j.aviso(format!(
            "Sem espaço para mais um item   •   {}",
            j.itens.nome(item)
        ))
    }
}

#[derive(Clone, Copy)]
enum Efeito {
    Batalha,
    Cura(i32, i32),
    Refeicao(i32, i32, i32),
    Treino(usize, i32),
    Volta,
    Penico,
    Tratamento,
    Equipamento,
    Venda,
}

fn efeito(id: u8) -> Efeito {
    use Efeito::*;
    match id {
        0 => Cura(500, 0),
        1 => Cura(1500, 0),
        2 => Cura(5000, 0),
        3 | 52 => Cura(9999, 0),
        53 => Cura(0, 9999),
        121 => Cura(0, 1000),
        55 => Cura(1000, 1000),
        4 => Cura(0, 500),
        5 => Cura(0, 1500),
        6 => Cura(0, 5000),
        7 => Cura(1500, 1500),
        8 | 10 | 11 | 15..=21 => Batalha,
        9 => Cura(1500, 1500),
        12 => Cura(9999, 0),
        67 => Cura(9999, 9999),
        13 | 14 => Tratamento,
        PILOTO => Volta,
        32 => Penico,
        33 | 34 => Equipamento,
        23 => Treino(2, 50),
        24 => Treino(3, 50),
        25 => Treino(5, 50),
        26 => Treino(4, 50),
        27 => Treino(0, 500),
        28 => Treino(1, 500),
        29 => Treino(2, 100),
        30 => Treino(3, 100),
        31 => Treino(0, 1000),
        56 => Treino(2, 20),
        57 => Treino(3, 20),
        58 => Treino(4, 20),
        59 => Treino(5, 20),
        60 => Treino(0, 200),
        61 => Treino(1, 200),
        CARNE => Refeicao(36, 42, 4),
        39 => Refeicao(65, 70, 6),
        40 => Refeicao(100, 120, 8),
        41 => Refeicao(10, 0, 0),
        42 => Refeicao(15, 0, 0),
        43 => Refeicao(9, 0, 0),
        44 => Refeicao(24, 12, 2),
        45 => Refeicao(19, 0, 0),
        47 => Refeicao(22, 0, 0),
        48 => Refeicao(12, 0, 15),
        49 => Refeicao(20, 0, 8),
        51 => Refeicao(100, 0, 0),
        54 => Refeicao(33, 0, 0),
        62 => Refeicao(25, 0, 2),
        63 => Refeicao(45, 0, 3),
        64 | 66 => Refeicao(85, 0, 5),
        68 => Refeicao(30, 0, 0),
        69 => Refeicao(15, 0, 0),
        70 => Refeicao(50, 0, 0),
        _ => Venda,
    }
}

// O duelo fica fora de Jogo enquanto os comandos são processados. Não
// confundir suas condições temporárias com as doenças de criação.
pub(crate) fn usar_em_batalha(
    j: &mut Jogo,
    l: &mut crate::combate::Duelo,
    id: u8,
    s: &mut Som,
) -> Result<String, &'static str> {
    if quantidade(&j.f, id) == 0 {
        return Err("Este item acabou.");
    }
    match id {
        0..=7 => usar(j, id, s),
        8..=12 | 15..=21 => {
            let resposta = l.disco(&mut j.f, id)?;
            mudar(&mut j.f, id, -1);
            Ok(resposta.to_string())
        }
        _ => Err("Este item não está disponível em batalha."),
    }
}

pub fn usar(j: &mut Jogo, id: u8, s: &mut Som) -> Result<String, &'static str> {
    use Efeito::*;
    if j.f.original
        && j.itens
            .itens
            .get(id as usize)
            .is_some_and(|p| !p.descartavel)
    {
        return Err("Este item é usado durante a aventura.");
    }
    let f = &mut j.f;
    if quantidade(f, id) == 0 {
        return Err("Este item acabou.");
    }
    if f.original {
        if let Some(alvo) = j.itens.itens.get(id as usize).and_then(|p| p.evolui) {
            f.validar_item_evolucao(alvo)?;
            if j.modo != Modo::Bolsa || j.luta.is_some() {
                return Err("Use este item na mochila fora da batalha.");
            }
            if !mudar(f, id, -1) {
                return Err("Este item acabou.");
            }
            // O item autoriza a nova forma sem bônus de vida,
            // atributos ou nível do treinador (SLUS 800C3938).
            f.criacao.por_item = true;
            j.anterior = f.amigo;
            j.formas = vec![alvo];
            j.escolha = 0;
            j.efeito = 2.4;
            j.modo = Modo::Evoluir;
            j.dura = 0.;
            s.efeito(4);
            return Ok(String::new());
        }
        if id == 83 {
            return Err("O Anel elétrico não tem uma evolução disponível.");
        }
    }
    let saudavel = !f.doente();
    match efeito(id) {
        Batalha => return Err("Use este disco na aba de itens durante a batalha."),
        Tratamento => {
            let resposta = f.tratar(id == 14)?;
            mudar(f, id, -1);
            return Ok(resposta.into());
        }
        Cura(pv, pm) => {
            let max_pm = f.criacao.atributos[1];
            // O Digirobalo continua sendo alimento com os PV e PM cheios.
            if !(id == 67 && f.original)
                && (pv == 0 || f.pv >= f.max)
                && (pm == 0 || f.pm < 0 || f.pm >= max_pm)
            {
                return Err(match (pv, pm) {
                    (0, _) => "Os PM do seu parceiro já estão no máximo.",
                    (_, 0) => "Seu parceiro já está com a vida cheia.",
                    _ => "Os PV e PM do seu parceiro já estão no máximo.",
                });
            }
            f.pv = (f.pv + pv).min(f.max);
            if f.pm >= 0 {
                f.pm = (f.pm + pm).min(max_pm)
            }
        }
        Refeicao(fome, pv, laco) => {
            // É possível alimentar para corrigir peso ou usar o efeito
            // de treino mesmo com a saciedade de campo cheia.
            if id == CARNE {
                f.alimentar();
                if f.original && f.comida == 0 {
                    mochila::sincronizar(f);
                }
                return Ok("Seu parceiro comeu uma porção de carne.".into());
            }
            f.fome = (f.fome + fome as f32).min(100.);
            f.pv = (f.pv + pv).min(f.max);
            f.laço = f.laço.saturating_add(laco).min(100);
        }
        Treino(..) if (29..=31).contains(&id) => {
            if !f.original {
                return Err("Gabumon compra este item na praça.");
            }
            f.chip_dv(id)?;
        }
        Treino(i, valor) => {
            let antes = f.criacao.atributos[i];
            let novo = (antes + valor).min(if i < 2 { 9999 } else { 999 });
            if novo <= antes {
                return Err("Este atributo já atingiu o limite.");
            }
            f.criacao.atributos[i] = novo;
            // Chips e alimentos especiais não ocupam sessões de treino.
            if i == 0 {
                f.max = novo;
                f.pv = (f.pv + novo - antes).min(novo);
            } else if i == 1 {
                f.pm = if f.pm < 0 {
                    novo
                } else {
                    (f.pm + novo - antes).min(novo)
                };
            }
        }
        Penico => {
            if !f.usar_banheiro() {
                return Err("Seu parceiro ainda não precisa de banheiro.");
            }
            crate::higiene::iniciar(&mut j.pc, f, crate::higiene::Uso::Penico);
        }
        Volta => {
            if j.explorando.map_or(f.m == 0, |area| area == 204) {
                return Err("Você já está na Cidade Arquivo.");
            }
            mudar(f, id, -1);
            j.modo = Modo::Campo;
            j.escolha = 0;
            j.viajar(0, INICIO, s);
            j.aviso("Piloto automático   •   Cidade Arquivo");
            return Ok(String::new());
        }
        Equipamento => return Err("O efeito já está ativo na mochila."),
        Venda => return Err("Gabumon compra este item na praça."),
    }
    f.ingerir(id);
    mudar(f, id, -1);
    if saudavel && f.doente() {
        return Ok("Seu parceiro adoeceu após comer. Use um remédio.".into());
    }
    Ok(format!("Você usou {}.", j.itens.nome(id)))
}

fn negociar(j: &mut Jogo, id: u8) -> Result<String, &'static str> {
    if j.f.original
        && j.itens.vender
        && j.itens
            .itens
            .get(id as usize)
            .is_some_and(|p| !p.descartavel)
    {
        return Err("Este item é importante e não pode ser vendido.");
    }
    let preco = j.itens.preco(id);
    if preco < 1 {
        return Err("Este item não está à venda.");
    }
    let venda = j.itens.vender;
    let saldo =
        j.f.dinheiro
            .checked_add(if venda { preco } else { -preco })
            .ok_or("Saldo fora do limite.")?;
    if j.itens.balcao.is_some() && venda && saldo > 999999 {
        return Err("Seu saldo atingiu o limite de Bits.");
    }
    if saldo < 0 {
        return Err("Você precisa de mais Bits.");
    }
    if !mudar(&mut j.f, id, if venda { -1 } else { 1 }) {
        return Err(if venda {
            "Este item acabou."
        } else if quantidade(&j.f, id) == 0 {
            "Mochila cheia. Deposite uma pilha no banco."
        } else {
            "Você já tem 99 unidades deste item."
        });
    }
    j.f.dinheiro = saldo;
    Ok(format!(
        "{}   •   {}   •   {:+} Bits",
        if venda { "Venda" } else { "Compra" },
        j.itens.nome(id),
        if venda { preco } else { -preco }
    ))
}

pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) {
    if j.f.original && j.modo == Modo::Bolsa {
        return mochila::atualizar(j, k, s);
    }
    let banco = j.modo == Modo::Banco;
    let loja = j.modo == Modo::Loja || banco;
    if !loja && j.modo != Modo::Bolsa {
        return;
    }
    if k.nova(MENU | VOLTAR) {
        j.modo = if j.itens.balcao.take().is_some() || (banco && j.f.original) {
            Modo::Atlas
        } else if loja {
            Modo::Campo
        } else {
            Modo::Menu
        };
        j.escolha = if loja { 0 } else { 10 };
        s.efeito(0);
        return;
    }
    if loja && k.nova(ESQ | DIR) {
        j.itens.vender = !j.itens.vender;
        j.itens.recado("", false);
        j.escolha = 0;
        s.efeito(0);
        return;
    }
    let v = lista(j);
    if v.is_empty() {
        return;
    }
    if k.nova(CIMA | BAIXO) {
        j.escolha = (j.escolha + if k.nova(BAIXO) { 1 } else { v.len() - 1 }) % v.len();
        j.itens.recado("", false);
        s.efeito(0);
        return;
    }
    if !k.nova(OK) {
        return;
    }
    let Some(&id) = v.get(j.escolha) else { return };
    let r = if banco {
        transferir(j, id)
    } else if loja {
        negociar(j, id)
    } else {
        usar(j, id, s)
    };
    match r {
        Ok(msg) => {
            s.efeito(if loja { 4 } else { 2 });
            j.itens.recado(msg, false)
        }
        Err(msg) => {
            s.efeito(0);
            j.itens.recado(msg, true)
        }
    }
    j.escolha = j.escolha.min(lista(j).len().saturating_sub(1));
}

fn legenda(id: u8) -> (&'static str, String, String) {
    use Efeito::*;
    match efeito(id) {
        Batalha => (
            "BATALHA",
            match id {
                8 => "Remove as condições de batalha.",
                10 => "Impede novas condições na luta.",
                11 => "Recupera o parceiro com 50% dos PV.",
                15 => "Ataque   +20",
                16 => "Defesa   +20",
                17 => "Velocidade   +20",
                18 => "ATQ, DEF e VEL   +20",
                19 => "Ataque   +50",
                20 => "Defesa   +50",
                _ => "Velocidade   +50",
            }
            .into(),
            match id {
                11 => "Use antes do fim da contagem.",
                10 => "Não cura as condições já presentes.",
                15..=21 => "O reforço dura até o fim da batalha.",
                _ => "Abra os itens com Tab na luta.",
            }
            .into(),
        ),
        Cura(..) if id == 67 => (
            "ALIMENTO",
            "PV e PM completos   •   Vida +3 h".into(),
            "Risco de doença   20%".into(),
        ),
        Refeicao(..) if id == 70 => (
            "ALIMENTO",
            "Vida +20 h   •   Peso +3".into(),
            "Risco de doença   5%".into(),
        ),
        Treino(..) if (29..=31).contains(&id) => (
            "CHIP DV",
            match id {
                29 => "ATQ e INT +100   •   Vida −24 h",
                30 => "DEF e VEL +100   •   Vida −24 h",
                _ => "PV e PM +1000   •   Vida −24 h",
            }.into(),
            "Risco de perder um nível   10%".into(),
        ),
        Cura(..) if id == 9 => (
            "RECUPERAÇÃO",
            "Recupera até 1500 PV e PM.".into(),
            "Remove as condições de batalha.".into(),
        ),
        Cura(..) if id == 12 => (
            "RECUPERAÇÃO",
            "Restaura todos os PV após desmaio".into(),
            "e remove as condições de batalha.".into(),
        ),
        Tratamento => (
            "SAÚDE",
            "Cura uma lesão.".into(),
            if id == 13 {
                "Chance de curar doença   20%".into()
            } else {
                "Também cura doenças.".into()
            },
        ),
        Equipamento => (
            "ACESSÓRIO",
            if id == 33 {
                "Treinos rendem 10% a mais.".into()
            } else {
                "Recupera 20% mais cansaço ao dormir.".into()
            },
            "Basta ter um na mochila.".into(),
        ),
        Penico => (
            "CUIDADO",
            "Atende o pedido de banheiro".into(),
            "em qualquer lugar da ilha.".into(),
        ),
        Volta => (
            "VIAGEM",
            "Leva você e seu parceiro de volta".into(),
            "à Cidade Arquivo.".into(),
        ),
        Cura(pv, pm) => {
            let alvo = if pv == 0 {
                "PM"
            } else if pm == 0 {
                "PV"
            } else {
                "PV e PM"
            };
            let n = pv.max(pm);
            (
                "RECUPERAÇÃO",
                if n >= 9999 {
                    format!("Restaura todos os {alvo}.")
                } else {
                    format!("Recupera até {n} {alvo}.")
                },
                "O excesso se perde.".into(),
            )
        }
        Treino(i, n) => (
            "TREINO",
            format!(
                "{}   +{n}",
                [
                    "PV máximos",
                    "PM máximos",
                    "Ataque",
                    "Defesa",
                    "Velocidade",
                    "Inteligência"
                ][i]
            ),
            format!("Limite do atributo   {}", if i < 2 { 9999 } else { 999 }),
        ),
        Refeicao(..) if matches!(id, 41 | 42 | 47) => (
            "ALIMENTO",
            match id {
                41 => "ATQ, INT e PM   +20%   •   Peso −2",
                42 => "DEF, VEL e PV   +20%   •   Peso +3",
                _ => "Todos os treinos   +50%   •   Peso +2",
            }
            .into(),
            "Por 6 horas ou até a próxima refeição.".into(),
        ),
        Refeicao(..) if matches!(id, 43 | 45 | 48 | 49 | 51 | 54) => (
            "ALIMENTO",
            match id {
                43 => "Cansaço −50   •   Peso +1",
                45 => "Disciplina +50   •   Peso +2",
                48 => "Felicidade +50   •   Peso +3",
                49 => "Felicidade e disciplina +20",
                51 => "Saciedade +100   •   Peso +10",
                _ => "Saciedade +33   •   Peso −5",
            }
            .into(),
            if id == 49 {
                "Cansaço −20   •   Peso +2".into()
            } else {
                "Alimenta seu parceiro.".into()
            },
        ),
        Refeicao(..) if (68..=70).contains(&id) => (
            "ALIMENTO",
            "Pode causar doença.".into(),
            format!(
                "Risco   {}%",
                match id {
                    68 => 100,
                    69 => 30,
                    _ => 5,
                }
            ),
        ),
        Refeicao(a, b, c) => (
            "ALIMENTO",
            format!("Saciedade   +{a}      Laço   +{c}"),
            if b > 0 {
                format!("Recupera até {b} PV.")
            } else {
                "Alimenta seu parceiro.".into()
            },
        ),
        Venda => (
            "TROCA",
            "Leve este item até a praça.".into(),
            "Gabumon troca por Bits.".into(),
        ),
    }
}

fn cor(id: u8) -> u32 {
    if (62..=67).contains(&id) {
        return [0x68baff, 0x61dbc9, 0xff9677, 0x547ca8, 0xe7c670, 0xb4a3fa][(id-62) as usize];
    }
    match efeito(id) {
        Efeito::Batalha => match id {
            8 => 0xd09cff,
            10 => 0x62d2ff,
            11 => 0xffdfa1,
            15 | 19 => 0xff8b76,
            16 | 20 => 0x5ac7ff,
            17 | 21 => 0x95e373,
            _ => SUN,
        },
        Efeito::Cura(..) => match id {
            4..=6 => 0x55bcff,
            7 | 9 => 0xce8bff,
            1 => 0x5ceccc,
            2 => 0xa592ff,
            3 => SUN,
            _ => 0xff7483,
        },
        Efeito::Tratamento => {
            if id == 13 {
                0xf6c388
            } else {
                0x70e0ae
            }
        }
        Efeito::Volta => 0x59c8ff,
        Efeito::Penico => 0x8ee5c4,
        Efeito::Treino(i, _) => [0xff8d78, 0x80d9ff, 0xff9963, 0xb4a9ff, 0xffcf65, 0x95e372][i],
        Efeito::Refeicao(..) => match id {
            41 => 0xff9557,
            42 | 43 | 47 => 0x93d96c,
            45 => 0xbde4ff,
            51 => 0xffbb50,
            54 => 0xb0d969,
            39 => 0xff8e4c,
            40 => 0xef5565,
            48 => 0x68baff,
            52 => SUN,
            _ => 0xff7867,
        },
        Efeito::Equipamento => 0xe9d796,
        Efeito::Venda => 0xc3affe,
    }
}

// Ilustrações paramétricas recortadas em coordenadas locais. A mesma
// silhueta aparece em miniatura na lista e ampliada no cartão do item.
include!("pecas_da_feira.rs");

fn pigmento(id: u8, x: f32, y: f32, c: u32) -> u32 {
    let circulo = |a: f32, b: f32, r: f32| (x - a) * (x - a) + (y - b) * (y - b) < r * r;
    let off = 0x08192b;
    let esc = lerp(c, off, 93);
    let sol = lerp(c, WHITE, 104);
    let (u, v) = (x * 0.81 - y * 0.586, x * 0.586 + y * 0.81);
    let lado = x.abs();
    // A truta e o sexto peixe não fazem parte das refeições comuns.
    // O desenho de peixe vale também para os itens de permuta e pesca.
    if (62..=67).contains(&id) {
        let a = v.abs();
        let mancha = (u-10.).hypot(v+1.3);
        if ((u-1.7)/15.6).powi(2) + (v/8.35).powi(2) < 1. {
            if mancha < 1.75 {return off;}
            if mancha < 3. || v > 4.3 {return WHITE;}
            if (u-5.5+v*v*0.042).abs() < 0.75 {return esc;}
            if v < -3.3 {return esc;}
            if id == 65 {
                if (v-1.6).abs()<1.4 {return 0xefaf86;}
                if (v+1.55).abs()<0.92 && ((u+13.)%4.-2.).abs()<1. {return off;}
            }
            return if v > 1.5 {sol} else {c};
        }
        if (-19. ..-9.).contains(&u) && a < -u-9. && a > (-u-15.)*0.92
            || (-8. ..4.).contains(&u) && v < -5. && v > -13.+(u+5.).abs()*0.78
            || (-4. ..3.).contains(&u) && v > 5. && v < 11.-(u+3.).abs()*0.6 {
            return if id==65 {0xe39272} else {esc};
        }
        return 0;
    }
    if id == 109 || id == 127 {
        // Banana dourada e de metal. Um arco afilado e uma faixa de luz
        // acompanham a curvatura da fruta, inclusive na miniatura do banco.
        let metal = id == 127;
        let borda = if metal { 0x414d69 } else { 0x743717 };
        let luz = if metal { 0xd6f6ff } else { 0xfff49c };
        let base = if metal { 0x82afcd } else { 0xffc426 };
        let sombra = if metal { 0x597693 } else { 0xe77c10 };
        let (u, v) = (x * 0.89 - y * 0.456, y * 0.89 + x * 0.456);
        if (u - 15.).hypot(v + 11.) < 2.6 || (u - 14.).abs() < 2.1 && (-11. ..-5.).contains(&v) {
            return if v < -10. || u > 15. { borda } else { base };
        }
        if (-18. ..16.).contains(&u) {
            let k = (u + 1.) / 17.;
            let r = 1.5 + 5.0 * (1. - k * k);
            let w = v - 6. + 12. * k * k;
            if w.abs() < r {
                if w.abs() > r - 1. || u < -15.5 {
                    return borda;
                }
                return if w > r * 0.32 {
                    sombra
                } else if w < -r * 0.34 {
                    luz
                } else {
                    base
                };
            }
        }
        if (x + 7.).abs() * 1.45 + (y + 10.).abs() < 5.
            || (x - 14.).abs() * 1.38 + (y - 6.).abs() < 3.5
        {
            return luz;
        }
        return 0;
    }
    if id == 118 {
        // Tabuleta com topo chanfrado, moldura de bronze e o selo do leão.
        let (u, v) = (x + y * 0.10, y - x * 0.14);
        let a = u.abs();
        if a > 14. || v.abs() > 17. || a - v > 26. || a + v > 29. {
            return 0;
        }
        if a > 12. || v.abs() > 15. || a - v > 24. {
            return off;
        }
        if u > 10. || v > 12. {
            return 0x415161;
        }
        if u < -10. || v < -13. || a - v > 21. {
            return 0xffde9b;
        }
        if a > 8. || v.abs() > 11. || a - v > 18. {
            return 0xcc9143;
        }
        let d = (v + 3.).abs() + a * 0.62;
        if d < 6.4 {
            if (v + 4. - a * 0.22).abs() < 1. && a > 1.7 {
                return off;
            }
            return if a < 1.8 && v > -2. {
                0xfff0b7
            } else {
                0xffb945
            };
        }
        if ((v - 5.).abs() < 0.9 && a < 6.) || ((v - 8.).abs() < 0.9 && a < 4.) {
            return 0x9ff9da;
        }
        return if u + v > 0. { 0x31535d } else { 0x45747a };
    }
    if matches!(id, 41 | 42 | 121) {
        // As três ilustrações da horta aparecem no balcão, na mochila
        // e no banco. As folhas e a raiz são orientadas pela diagonal.
        let (w, h) = if id == 121 { (x, y) } else { (v, -u) };
        let folha = |px: f32, py: f32, dx: f32, dy: f32, b: f32| {
            let s = ((w - px) * dx + (h - py) * dy) / (dx * dx + dy * dy);
            let d = (w - px - s * dx).hypot(h - py - s * dy);
            (0.0..1.).contains(&s) && d < 4. * b * s * (1. - s)
        };
        if id == 121 && circulo(0., 5., 13.) {
            return if circulo(-5., 0., 3.2) || circulo(5., 10., 1.6) {
                WHITE
            } else if !circulo(-1., 3., 12.) {
                0x154585
            } else if !circulo(-2., 0., 11.) {
                0x2377d5
            } else if y < 1. {
                0x91ffff
            } else {
                0x2de2ea
            };
        }
        let base = if id == 121 { -6. } else { -9. };
        if folha(0., base + 2., 0., -13., 3.5) {
            return if w < 0. { 0xc4ef4a } else { 0x62b928 };
        }
        if folha(0., base, -11., -7., 3.4) || folha(0., base, 10., -7.5, 3.8) {
            return if h < base - 3. { 0xa2e233 } else { 0x3e992d };
        }
        if id == 41 && (-10.0..19.).contains(&h) {
            let r = ((19. - h) * 0.315 + 0.5).min(8.8);
            if w.abs() < r && h > (w * w / 19.) - 10. {
                if (h - 1.).abs() < 0.72 && w > 0. || (h - 6.).abs() < 0.8 && w < 0. {
                    return 0xc25320;
                }
                return if w > r * 0.42 {
                    0xdb501c
                } else if w < -r * 0.46 {
                    0xffcc53
                } else {
                    0xff8820
                };
            }
        }
        if id == 42 {
            let d = (w / 10.).hypot(h / 11.);
            if d <= 1. {
                return if (w + 4.).hypot(h + 5.) < 2. {
                    WHITE
                } else if h > 4. + w * 0.35 {
                    if w > 3. {
                        0x7ccac6
                    } else {
                        WHITE
                    }
                } else if w > 4. || h > 2. {
                    0xbd2772
                } else {
                    0xff508d
                };
            }
            if h > 7. && h < 18. && (w - 0.25 * (h - 10.)).abs() < (19. - h) * 0.22 {
                return WHITE;
            }
        }
        return 0;
    }
    match efeito(id) {
        Efeito::Tratamento if id == 13 => {
            if (u.abs() - 12.).max(0.).hypot(v) < 6.5 {
                if u.abs() < 6.5 && v.abs() < 5. {
                    return if v > 3.5 { 0xebdbc3 } else { WHITE };
                }
                if (u.abs() - 10.).rem_euclid(4.).hypot((v.abs() - 1.5).abs()) < 1. {
                    return 0xc17b4d;
                }
                return if v > 4. {
                    esc
                } else if v < -4. {
                    sol
                } else {
                    c
                };
            }
        }
        Efeito::Cura(..) | Efeito::Tratamento if id != 52 => {
            if lado < 9. && y < -5. && y > -19. {
                if y < -14. && lado < 6. {
                    return if y < -17. { 0xffd382 } else { 0xaf6138 };
                }
                if y >= -14. && y < -10. {
                    return if y < -12. { WHITE } else { 0x6fa9b4 };
                }
                if y >= -10. && lado < 6. {
                    return if x < -2. { WHITE } else { 0x94c7d2 };
                }
            }
            if circulo(0., 4., 13.8) {
                if !circulo(0., 4., 12.) || circulo(-6., -3., 1.35) {
                    return WHITE;
                }
                if y < -1. + x * 0.08 {
                    return 0x97c3d1;
                }
                if (lado < 2. && y > 0. && y < 11.) || (lado < 5.5 && (y - 5.5).abs() < 2.) {
                    return WHITE;
                }
                if circulo(-8., 1., 1.4) {
                    return sol;
                }
                return if !circulo(-2., 2., 11.) {
                    esc
                } else if y < 1. {
                    sol
                } else {
                    c
                };
            }
        }
        Efeito::Penico => {
            if lado < 17. && (y - 1.).abs() < 4. {
                return if y < 1. { WHITE } else { c };
            }
            if lado < 15. - y * 0.45 && y > 0. && y < 14. {
                return if y > 11. { esc } else { c };
            }
            if u.abs() < 14. && (v + 10.).abs() < 3. {
                return WHITE;
            }
        }
        Efeito::Volta => {
            if circulo(0., 0., 18.) {
                if !circulo(0., 0., 16.) {
                    return 0xf7ce73;
                }
                if !circulo(0., 0., 14.) {
                    return 0xb77b3f;
                }
                if u.abs() < 7. - v.abs() * 0.45 {
                    return if v < 0. {
                        if u > 0. {
                            MINT
                        } else {
                            WHITE
                        }
                    } else if u > 0. {
                        0xff885c
                    } else {
                        0xc24639
                    };
                }
                if (lado < 1. || y.abs() < 1.) && !circulo(0., 0., 10.) {
                    return SUN;
                }
                return 0x215076;
            }
        }
        Efeito::Batalha | Efeito::Treino(..) | Efeito::Equipamento | Efeito::Venda => {
            if u.abs() < 14.5 && v.abs() < 14.5 {
                if u.abs() > 12. || v.abs() > 12. {
                    return if u + v > 3. { esc } else { sol };
                }
                if u.abs() < 8. && v.abs() < 8. {
                    if u.abs() > 6.6 || v.abs() > 6.6 {
                        return c;
                    }
                    if u.abs() + v.abs() < 4.8 {
                        return if v > 0. { c } else { WHITE };
                    }
                }
                if (u.abs() > 8. && v.abs() < 6. && v.rem_euclid(4.) < 1.)
                    || (v.abs() > 8. && u.abs() < 6. && u.rem_euclid(4.) < 1.)
                {
                    return esc;
                }
                return 0x194760;
            }
            if (u.abs() < 18. && v.abs() < 10. && v.rem_euclid(5.) < 3.)
                || (v.abs() < 18. && u.abs() < 10. && u.rem_euclid(5.) < 3.)
            {
                return SUN;
            }
        }
        _ if id == 44 => {
            if y < 2. && circulo(0., 1., 16.) {
                if circulo(-6., -8., 3.6) || circulo(6., -4., 4.) {
                    return WHITE;
                }
                return if y < -1. { c } else { esc };
            }
            if circulo(0., 9., 8.) || (lado < 6. && y > 1. && y < 10.) {
                return if y < 5. || x > 4. { 0xdd9a5d } else { 0xffe4a4 };
            }
        }
        _ if id == 48 || id == 52 => {
            if circulo(-4., 3., 11.) || circulo(5., 3., 10.5) {
                if circulo(-8., -2., 2.7) {
                    return WHITE;
                }
                return if y > 9. || x > 9. { esc } else { c };
            }
            if ((x - 5.) / 7.).powi(2) + ((y + 12. + x * 0.28) / 3.5).powi(2) < 1. {
                return 0x9ce349;
            }
            if y > -14. && y < 0. && (x - y * 0.29).abs() < 1.4 {
                return 0xbd7d48;
            }
        }
        _ => {
            if ((u - 1.) / 12.).powi(2) + (v / 13.5).powi(2) < 1. {
                if (u - 5.).powi(2) + (v * 0.79).powi(2) < 48. {
                    if (u - 5.).powi(2) + v * v < 8. {
                        return WHITE;
                    }
                    return if (u - 5.).powi(2) + (v * 0.79).powi(2) < 30. {
                        c
                    } else {
                        0xffd696
                    };
                }
                return if v > 6. || u < -7. {
                    0x994333
                } else {
                    0xcb6540
                };
            }
            if ((u < -5. && u > -17.) || (u > 7. && u < 17.)) && v.abs() < 3.
                || (u.abs() - 16.).powi(2) + (v.abs() - 2.5).powi(2) < 9.
            {
                return WHITE;
            }
        }
    }
    0
}

pub(crate) fn icone(t: &mut Tela, x: i32, y: i32, id: u8, r: i32) {
    let c = cor(id);
    let escala = 21. / r as f32;
    for b in -r..r {
        for a in -r..r {
            let (px, py) = ((x + a) as usize, (y + b) as usize);
            if px >= W || py >= H {
                continue;
            }
            let (u, v) = ((a as f32 + 0.5) * escala, (b as f32 + 0.5) * escala);
            if matches!(id,56|84|120) {
                t.px[py * W + px] = suavizar_peca(id,u,v,escala,t.px[py * W + px]);
                continue;
            }
            let p = pigmento(id, u, v, c);
            if p != 0 {
                t.px[py * W + px] = p
            } else if pigmento(id, u, v - 1.4, c) != 0 {
                t.px[py * W + px] = 0x030f1c
            }
        }
    }
}

pub fn desenhar(t: &mut Tela, j: &Jogo) {
    if j.f.original && j.modo == Modo::Bolsa {
        return mochila::desenhar(t, j);
    }
    let cat = &j.itens;
    let banco = j.modo == Modo::Banco;
    let loja = j.modo == Modo::Loja || banco;
    let venda = loja && cat.vender;
    let f = &j.f;
    let itens = lista(j);
    let total = itens.len();
    let ini = j.escolha.saturating_sub(3).min(total.saturating_sub(7));
    t.dim(INK, 146);
    t.painel(94, 42, 1092, 626);
    t.texto(
        132,
        88,
        if banco {
            "Banco de itens"
        } else if loja {
            cat.balcao
                .as_ref()
                .map_or("Loja do Gabumon", |(titulo, _)| *titulo)
        } else {
            "Mochila"
        },
        33,
        WHITE,
    );
    if loja {
        let abas = if banco {
            ["Depositar", "Retirar"]
        } else {
            ["Comprar", "Vender"]
        };
        for (i, txt) in abas.into_iter().enumerate() {
            let sel = (i == 1) == venda;
            let x = 507 + 136 * i as i32;
            t.caixa(x, 68, 130, 41, 11, if sel { MINT } else { NAVY }, 256);
            t.centro(x + 65, 88, txt, 19, if sel { INK } else { LIGHT });
        }
    }
    t.caixa(917, 67, 230, 44, 13, 0x283c49, 256);
    t.caixa(936, 77, 24, 24, 12, 0xa77631, 256);
    t.caixa(936, 75, 24, 24, 12, SUN, 256);
    t.centro(948, 87, "B", 15, 0x764629);
    t.centro(1050, 89, &format!("{} Bits", f.dinheiro), 22, SUN);
    t.caixa(129, 124, 1017, 1, 0, LIGHT, 71);
    t.texto(143, 152, "ITEM", 15, LIGHT);
    t.centro(506, 152, "POSSE", 15, LIGHT);
    t.centro(
        621,
        152,
        if banco {
            "GUARDADO"
        } else if loja {
            "PREÇO"
        } else {
            "TIPO"
        },
        15,
        LIGHT,
    );
    for (i, &id) in itens.iter().enumerate().skip(ini).take(7) {
        let y = 196 + 54 * (i - ini) as i32;
        let sel = i == j.escolha;
        t.caixa(129, y - 24, 561, 49, 12, if sel { MINT } else { NAVY }, 256);
        t.caixa(139, y - 19, 40, 39, 10, INK, 235);
        icone(t, 159, y, id, 19);
        let tinta = if sel { INK } else { WHITE };
        t.texto(193, y, cat.nome(id), 20, tinta);
        t.centro(
            506,
            y,
            &format!("× {}", quantidade(f, id)),
            18,
            if sel { INK } else { LIGHT },
        );
        let valor = if banco {
            format!("× {}", guardado(f, id))
        } else if loja {
            cat.preco(id).to_string()
        } else {
            match efeito(id) {
                Efeito::Batalha => "Batalha",
                Efeito::Tratamento => "Saúde",
                Efeito::Penico => "Higiene",
                Efeito::Cura(..) => "Cura",
                Efeito::Volta => "Viagem",
                Efeito::Treino(..) => "Treino",
                Efeito::Equipamento => "Acessório",
                Efeito::Venda => "Troca",
                Efeito::Refeicao(..) => "Alimento",
            }
            .to_string()
        };
        t.centro(
            621,
            y,
            &valor,
            17,
            if sel {
                INK
            } else if loja {
                SUN
            } else {
                LIGHT
            },
        );
    }
    if total > 7 {
        t.caixa(701, 173, 5, 370, 2, NAVY, 256);
        let h = 370 * 7 / total as i32;
        t.caixa(
            701,
            173 + (370 - h) * ini as i32 / (total - 7) as i32,
            5,
            h,
            2,
            MINT,
            256,
        );
    }
    t.caixa(725, 146, 424, 402, 17, NAVY, 256);
    if let Some(&id) = itens.get(j.escolha) {
        let (tipo, a, b) = legenda(id);
        let cor = cor(id);
        t.caixa(865, 160, 144, 144, 72, cor, 19);
        t.caixa(875, 170, 124, 124, 62, cor, 26);
        icone(t, 937, 230, id, 66);
        t.centro(937, 325, cat.nome(id), 26, WHITE);
        t.centro(937, 357, tipo, 15, cor);
        t.centro(937, 394, &a, 18, WHITE);
        t.centro(937, 420, &b, 18, LIGHT);
        t.caixa(753, 446, 367, 1, 0, LIGHT, 62);
        if banco {
            t.centro(
                937,
                493,
                &format!(
                    "Mochila    {}      •      Banco    {}",
                    quantidade(f, id),
                    guardado(f, id)
                ),
                20,
                SUN,
            );
        } else if loja {
            let preco = cat.preco(id);
            let saldo = f
                .dinheiro
                .saturating_add(if venda { preco } else { -preco });
            let msg = if saldo < 0 {
                format!("Faltam {} Bits", saldo.saturating_neg())
            } else {
                format!("Saldo depois   •   {saldo} Bits")
            };
            t.centro(937, 493, &msg, 21, if saldo < 0 { 0xff9e85 } else { SUN });
        } else {
            for (i, (nome, v, max, c)) in [
                ("PV", f.pv, f.max, MINT),
                ("PM", f.pm.max(0), f.criacao.atributos[1], 0x6cb8ff),
                ("Saciedade", f.fome as i32, 100, SUN),
                ("Laço", f.laço, 100, 0xff9ab5),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 745 + i as i32 * 97;
                t.centro(x + 46, 469, nome, 15, LIGHT);
                t.centro(x + 46, 500, &format!("{v} / {max}"), 16, WHITE);
                t.barra(x + 4, 520, 84, 7, v as f32 / max as f32, c);
            }
        }
    } else {
        t.centro(
            405,
            322,
            if banco && venda {
                "O banco está vazio."
            } else {
                "A mochila está vazia."
            },
            24,
            WHITE,
        );
        t.centro(
            937,
            327,
            if banco {
                "Guarde aqui seus itens"
            } else {
                "Visite Palmon na cidade"
            },
            21,
            MINT,
        );
        t.centro(
            937,
            362,
            if banco {
                "sem gastar Bits."
            } else {
                "para receber carne todo dia."
            },
            19,
            LIGHT,
        );
    }
    let dica = if !cat.mensagem.is_empty() {
        cat.mensagem.as_str()
    } else if banco {
        "Transfira uma unidade por vez. Há espaço para 99 de cada item."
    } else if loja && venda {
        "Cada venda troca uma unidade por Bits."
    } else if loja {
        "Escolha o que levar para a próxima aventura."
    } else {
        "Escolha um item para usar no seu parceiro."
    };
    t.texto(138, 581, dica, 18, if cat.erro { 0xff9d8a } else { MINT });
    if total > 0 {
        t.centro(
            1076,
            581,
            &format!("{}  /  {total}", j.escolha + 1),
            17,
            LIGHT,
        )
    }
    t.caixa(129, 605, 1017, 1, 0, LIGHT, 71);
    let acao = if banco {
        if venda {
            "Retirar"
        } else {
            "Depositar"
        }
    } else if venda {
        "Vender"
    } else if loja {
        "Comprar"
    } else if itens.get(j.escolha).is_some_and(|id| matches!(id, 33 | 34)) {
        "Conferir"
    } else {
        "Usar"
    };
    t.texto(138, 632, "Cima / baixo    Selecionar", 17, LIGHT);
    if loja {
        t.texto(436, 632, "Esquerda / direita    Trocar aba", 17, LIGHT)
    }
    t.texto(816, 632, &format!("X    {acao}"), 18, SUN);
    t.texto(1021, 632, "Esc    Voltar", 17, LIGHT);
}

#[cfg(test)]
mod testes {
    #[test]
    fn seis_peixes_com_cauda_e_cores_distintas() {
        let mut cores = std::collections::HashSet::new();
        for id in 62..=67 {
            let c = cor(id);
            assert!(cores.insert(c));
            assert_ne!(pigmento(id, -10.04, 13.2, c), 0);
            assert_eq!(pigmento(id, 7.334, -6.913, c), 0x08192b);
        }
    }

    use super::*;

    fn partida() -> Jogo {
        let dir = Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos");
        // Caminho vazio nunca seleciona um save. Todos os testes ficam em RAM.
        let mut j = Jogo::novo(&dir, Default::default());
        j.preparar(true);
        j
    }

    fn tecla(j: &mut Jogo, s: &mut Som, b: u32) {
        atualizar(
            j,
            Teclas {
                pressionadas: b,
                novas: b,
                ..Default::default()
            },
            s,
        )
    }

    fn historia() -> Jogo {
        let mut j = partida();
        j.f.original = true;
        j.f.comida = 0;
        j.f.bolsa = vazia();
        kit_inicial(&mut j.f);
        abrir(&mut j, false);
        j
    }

    #[test]
    fn todos_os_itens_de_evolucao_com_destino_jogavel() {
        let mut j = historia();
        let mut s = Som::silencioso();
        let mut totais = [0; 2];
        for id in 71..=127 {
            let Some(alvo) = j.itens.itens.get(id as usize).and_then(|it| it.evolui) else {
                continue;
            };
            if id == 114 {
                continue;
            }
            let estagio = crate::criacao::estagio_item(alvo).unwrap();
            totais[(estagio - 3) as usize] += 1;
            j.f.amigo = if estagio == 3 { 3 } else { 5 };
            j.modo = Modo::Bolsa;
            assert!(receber(&mut j.f, id, 1));
            assert!(usar(&mut j, id, &mut s).is_ok());
            assert!(j.modo == Modo::Evoluir);
            assert_eq!(j.formas, vec![alvo]);
            assert_eq!(quantidade(&j.f, id), 0);
        }
        assert_eq!(totais, [28, 17]);
    }

    #[test]
    fn garras_e_banana_seguem_a_animacao_e_reequipam() {
        let mut j = historia();
        let mut s = Som::silencioso();
        let mundo = crate::paisagem::Mundo::novo(Path::new("sem-cenarios-de-teste"));
        for (item, de, para) in [(71, 3, 5), (109, 5, 42)] {
            assert_eq!(j.f.amigo, de);
            let atributos = j.f.criacao.atributos;
            let nivel = j.f.campanha.nivel_treinador();
            let vida = j.f.longevidade();
            j.f.pv = 37;
            j.f.pm = 8;
            assert!(receber(&mut j.f, item, 1));
            abrir(&mut j, false);
            j.escolha = j.f.ordem_itens.iter().position(|&i| i == item).unwrap();
            tecla(&mut j, &mut s, OK);
            tecla(&mut j, &mut s, OK);
            assert!(j.modo == Modo::Evoluir);
            assert_eq!((j.anterior, j.f.amigo, j.escolha), (de, de, 0));
            assert_eq!(j.formas, vec![para]);
            assert_eq!(quantidade(&j.f, item), 0);
            assert!(!j.f.ordem_itens.contains(&item));
            j.atualizar(Teclas::default(), 2.5, &mut s, &mundo);
            assert!(j.modo == Modo::Atlas);
            assert_eq!(j.f.amigo, para);
            assert_eq!(j.f.criacao.atributos, atributos);
            assert_eq!((j.f.pv, j.f.pm), (37, 8));
            assert_eq!(j.f.campanha.nivel_treinador(), nivel);
            assert_eq!(j.f.longevidade(), vida);
            assert!(!j.f.criacao.por_item);
            assert!(j.f.criados.contains(&para));
            assert!(!j.f.equipados.is_empty());
        }
    }

    #[test]
    fn evolucao_invalida_preserva_a_pilha_e_o_parceiro() {
        let mut j = historia();
        let mut s = Som::silencioso();
        for (item, de) in [(71, 2), (109, 3), (71, 5), (109, 42), (83, 3), (114, 5)] {
            j.f.amigo = de;
            assert!(receber(&mut j.f, item, 2));
            let antes = j.f.ordem_itens.clone();
            assert!(usar(&mut j, item, &mut s).is_err());
            assert!(j.modo == Modo::Bolsa);
            assert_eq!(j.f.amigo, de);
            assert_eq!(j.f.ordem_itens, antes);
            assert_eq!(quantidade(&j.f, item), 2);
            assert!(mudar(&mut j.f, item, -2));
        }
    }

    #[test]
    fn kit_de_tokomon_e_uso_com_retorno_ao_menu() {
        let mut j = historia();
        let mut s = Som::silencioso();
        assert_eq!(
            &j.f.ordem_itens,
            [0, CARNE, 4, 11, 13, 14, 255, 255, 255, 255].as_slice()
        );
        for (id, n) in [(0, 3), (CARNE, 3), (4, 3), (11, 1), (13, 2), (14, 1)] {
            assert_eq!(quantidade(&j.f, id), n);
        }
        j.f.pv = 1;
        for k in [OK, OK, DIR, OK, OK, VOLTAR] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(quantidade(&j.f, 0), 2);
        assert_eq!(j.f.comida, 2);
        assert_eq!(j.f.pv, 543.min(j.f.max));
        assert!(j.modo == Modo::Menu && j.escolha == 0);
    }

    #[test]
    fn mover_trocar_ordenar_e_reabrir_no_mesmo_espaco() {
        let mut j = historia();
        let mut s = Som::silencioso();
        for k in [OK, BAIXO, OK, DIR, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(&j.f.ordem_itens[..2], &[CARNE, 0]);
        for k in [OK, BAIXO, OK, CIMA, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(j.f.ordem_itens[9], 0);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        abrir(&mut j, false);
        assert_eq!(j.f.ordem_itens[9], 0);
        assert_eq!(j.f.ordem_itens[1], 255);
        for k in [OK, BAIXO, BAIXO, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(&j.f.ordem_itens[..7], &[0, 4, 11, 13, 14, CARNE, 255]);
    }

    #[test]
    fn descarte_exige_confirmacao_e_respeita_itens_chave() {
        let mut j = historia();
        let mut s = Som::silencioso();
        for k in [OK, CIMA, OK, DIR, OK, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(quantidade(&j.f, 0), 3);
        for k in [OK, CIMA, OK, DIR, OK, CIMA, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(quantidade(&j.f, 0), 1);
        for k in [OK, CIMA, OK, CIMA, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(j.f.ordem_itens[0], 255);
        assert!(receber(&mut j.f, 115, 1));
        for k in [OK, CIMA, OK] {
            tecla(&mut j, &mut s, k)
        }
        assert_eq!(quantidade(&j.f, 115), 1);
        assert!(j.itens.erro);
        j.itens.vender = true;
        assert!(negociar(&mut j, 115).is_err());
        assert_eq!(quantidade(&j.f, 115), 1);
    }

    #[test]
    fn restauracao_de_uma_mochila_antiga_com_mais_de_dez_tipos() {
        let mut j = historia();
        for id in 0..11 {
            j.f.bolsa.0.insert(id, 1);
        }
        j.f.ordem_itens = vec![0, 0, 124, 255, 4];
        abrir(&mut j, false);
        assert_eq!(j.f.ordem_itens.len(), 20);
        assert_eq!(j.f.ordem_itens[0], 0);
        assert_eq!(j.f.ordem_itens[4], 4);
        for id in (0..=11).chain([13, 14, CARNE]) {
            assert_eq!(j.f.ordem_itens.iter().filter(|&&x| x == id).count(), 1);
        }
        let mut s = Som::silencioso();
        for _ in 0..5 {
            tecla(&mut j, &mut s, BAIXO)
        }
        assert_eq!(j.escolha, 10);
        assert!(!receber(&mut j.f, 12, 1));
        for id in 0..5 {
            assert!(mudar(&mut j.f, id, -1))
        }
        assert_eq!(j.f.ordem_itens.len(), 10);
        assert!(j.f.ordem_itens.contains(&CARNE));
        assert!(j.f.ordem_itens.contains(&11));
    }

    #[test]
    fn nanimon_expande_sem_perder_pilhas_ou_espacos() {
        let mut j = historia();
        for (flags, limite) in [(vec![47], 20usize), (vec![47, 48], 30)] {
            j.f.campanha = serde_json::from_value(serde_json::json!({"flags":flags})).unwrap();
            abrir(&mut j, false);
            assert_eq!(j.f.ordem_itens.len(), limite);
            for i in 0..limite as u8 {
                if quantidade(&j.f, i) == 0 && i != 3 {
                    assert!(receber(&mut j.f, i, 1));
                }
            }
            assert!(!receber(&mut j.f, 3, 1));
            assert!(receber(&mut j.f, 0, 1));
            j.f.banco.0.insert(3, 1);
            j.itens.vender = true;
            assert!(transferir(&mut j, 3).is_err());
            assert_eq!(guardado(&j.f, 3), 1);
            let ultimo = j.f.ordem_itens[limite-1];
            j.itens.vender = false;
            assert!(transferir(&mut j, ultimo).is_ok());
            j.itens.vender = true;
            assert!(transferir(&mut j, 3).is_ok());
            assert_eq!(j.f.ordem_itens[limite-1], 3);
            assert_eq!(guardado(&j.f, 3), 0);
            j.itens.vender = false;
            assert!(transferir(&mut j, 3).is_ok());
            j.itens.vender = true;
            assert!(transferir(&mut j, ultimo).is_ok());
            j.f.ordem_itens.swap(0, limite-1);
            let ordem = j.f.ordem_itens.clone();
            j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
            abrir(&mut j, false);
            assert_eq!(j.f.ordem_itens, ordem);
        }
    }

    #[test]
    fn limite_da_historia_em_premios_banco_e_loja() {
        let mut j = historia();
        for id in [1, 2, 3, 5] {
            assert!(receber(&mut j.f, id, 1))
        }
        assert!(receber(&mut j.f, 5, 99));
        assert_eq!(quantidade(&j.f, 5), 99);
        assert!(!receber(&mut j.f, 5, 1));
        assert!(!receber(&mut j.f, 6, 1));
        j.f.dinheiro = 10000;
        assert!(negociar(&mut j, 6).is_err());
        assert_eq!(j.f.dinheiro, 10000);
        j.f.banco.0.insert(6, 3);
        j.itens.vender = true;
        assert!(transferir(&mut j, 6).is_err());
        assert_eq!(guardado(&j.f, 6), 3);
        assert!(mudar(&mut j.f, 1, -1));
        assert!(transferir(&mut j, 6).is_ok());
        assert_eq!(guardado(&j.f, 6), 2);
        assert_eq!(j.f.ordem_itens[6], 6);
    }

    #[test]
    fn compra_venda_e_saldo_insuficiente() {
        let mut j = partida();
        let mut s = Som::silencioso();
        abrir(&mut j, true);
        assert_eq!(lista(&j).first(), Some(&CARNE));
        let saldo = j.f.dinheiro;
        let n = j.f.comida;
        tecla(&mut j, &mut s, OK);
        assert_eq!((j.f.comida, j.f.dinheiro), (n + 1, saldo - 25));
        tecla(&mut j, &mut s, DIR);
        tecla(&mut j, &mut s, OK);
        assert_eq!((j.f.comida, j.f.dinheiro), (n, saldo - 13));
        tecla(&mut j, &mut s, ESQ);
        j.f.dinheiro = 0;
        tecla(&mut j, &mut s, OK);
        assert_eq!((j.f.comida, j.f.dinheiro), (n, 0));
        assert!(j.itens.erro);
    }

    #[test]
    fn banco_preserva_pilhas_no_save_e_respeita_o_limite() {
        let mut j = partida();
        let mut s = Som::silencioso();
        let n = j.f.comida;
        let saldo = j.f.dinheiro;
        banco(&mut j);
        tecla(&mut j, &mut s, OK);
        assert_eq!((j.f.comida, guardado(&j.f, CARNE)), (n - 1, 1));
        assert!(!j.f.bolsa.0.contains_key(&CARNE));
        transferir(&mut j, 0).unwrap();
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        assert_eq!((quantidade(&j.f, 0), guardado(&j.f, 0)), (1, 1));
        tecla(&mut j, &mut s, DIR);
        transferir(&mut j, CARNE).unwrap();
        assert_eq!((j.f.comida, guardado(&j.f, CARNE)), (n, 0));
        j.f.bolsa.0.insert(0, 99);
        assert!(transferir(&mut j, 0).is_err());
        assert_eq!((quantidade(&j.f, 0), guardado(&j.f, 0)), (99, 1));
        assert_eq!(j.f.dinheiro, saldo);
    }

    #[test]
    fn piloto_usa_a_area_atual_da_exploracao() {
        let mut j = partida();
        let mut s = Som::silencioso();
        j.f.m = 4;
        j.explorando = Some(204);
        assert!(usar(&mut j, PILOTO, &mut s).is_err());
        assert_eq!(quantidade(&j.f, PILOTO), 1);
        j.f.m = 0;
        j.explorando = Some(13);
        assert!(usar(&mut j, PILOTO, &mut s).is_ok());
        assert_eq!(quantidade(&j.f, PILOTO), 0);
        assert_eq!(j.viagem.as_ref().unwrap().d, 0);
    }

    #[test]
    fn mochila_atende_banheiro_e_retorna_a_vila() {
        let mut j = partida();
        let mut s = Som::silencioso();
        abrir(&mut j, false);
        mudar(&mut j.f, 32, 1);
        assert!(usar(&mut j, 32, &mut s).is_err());
        assert_eq!(quantidade(&j.f, 32), 1);
        j.f.minutos += 240.;
        j.f.tempo_criacao(240.);
        assert!(j.f.banheiro());
        usar(&mut j, 32, &mut s).unwrap();
        assert!(!j.f.banheiro());
        assert_eq!(quantidade(&j.f, 32), 0);
        assert!(usar(&mut j, PILOTO, &mut s).is_err());
        j.f.m = 2;
        usar(&mut j, PILOTO, &mut s).unwrap();
        assert_eq!(j.viagem.as_ref().unwrap().d, 0);
        assert_eq!(quantidade(&j.f, PILOTO), 0);
    }

    #[test]
    fn discos_chips_e_limites() {
        let mut j = partida();
        let mut s = Som::silencioso();
        assert!(usar(&mut j, 0, &mut s).is_err());
        assert_eq!(quantidade(&j.f, 0), 2);
        j.f.pv = 30;
        usar(&mut j, 0, &mut s).unwrap();
        assert_eq!(j.f.pv, 530);
        j.f.pm = 22;
        mudar(&mut j.f, 4, 1);
        usar(&mut j, 4, &mut s).unwrap();
        assert_eq!(j.f.pm, 522);
        mudar(&mut j.f, 7, 1);
        usar(&mut j, 7, &mut s).unwrap();
        assert_eq!((j.f.pv, j.f.pm), (800, 600));
        for id in 23..=28 {
            mudar(&mut j.f, id, 1);
            usar(&mut j, id, &mut s).unwrap();
        }
        assert_eq!(j.f.criacao.atributos, [1300, 1100, 130, 110, 120, 120]);
        assert_eq!(j.f.max, 1300);
        j.f.criacao.atributos[0] = 9900;
        j.preparar(true);
        mudar(&mut j.f, 27, 1);
        usar(&mut j, 27, &mut s).unwrap();
        assert_eq!(j.f.max, 9999);
        assert_eq!(j.f.criacao.atributos[0], 9999);
    }

    #[test]
    fn partida_antiga_recebe_mochila_sem_duplicar_no_banco() {
        let mut dados = serde_json::to_value(Ficha::default()).unwrap();
        for campo in ["bolsa", "banco", "criacao", "pm"] {
            dados.as_object_mut().unwrap().remove(campo);
        }
        let mut f: Ficha = serde_json::from_value(dados).unwrap();
        f.preparar_criacao();
        assert_eq!(quantidade(&f, 0), 2);
        assert_eq!(quantidade(&f, PILOTO), 1);
        assert!(f.banco.0.is_empty());
        assert_eq!(f.pm, -1);
        assert_eq!(f.criacao.atributos, [800, 600, 80, 60, 70, 70]);
    }

    #[test]
    fn bandagem_e_remedio() {
        let mut j = partida();
        let mut s = Som::silencioso();
        for id in [13, 14] {
            mudar(&mut j.f, id, 1);
            assert!(usar(&mut j, id, &mut s).is_err());
            assert_eq!(quantidade(&j.f, id), 1);
        }
        j.f.pv = 1;
        j.f.criacao.cansaco = 100;
        j.f.lutar();
        assert!(j.f.ferido());
        usar(&mut j, 13, &mut s).unwrap();
        assert_eq!(quantidade(&j.f, 13), 0);
        assert!(!j.f.ferido());
        mudar(&mut j.f, 68, 1);
        usar(&mut j, 68, &mut s).unwrap();
        assert!(j.f.doente());
        usar(&mut j, 14, &mut s).unwrap();
        assert_eq!(quantidade(&j.f, 14), 0);
        assert!(!j.f.doente());
        assert_eq!(j.f.pv, 1);
    }
}
