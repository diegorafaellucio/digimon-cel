//! Criação na edição americana. Campos na ordem PV, PM, ATQ, DEF, VEL, INT.
//! Os limites, o cálculo dos quatro critérios e os relógios seguem as tabelas
//! do compêndio e as rotinas de partner_impl, evolution, evl e trn_reward
//! documentadas em https://github.com/jype0/dw_decomp/tree/main/src.
//!
//! O modo clássico avalia a evolução espontânea. A prévia anterior permite
//! escolher entre as formas elegíveis. Só a campanha clássica usa o ciclo de vida.
//! A saúde não depende da afinidade regional. A lesão corre em minutos
//! reais do relógio lógico, sem se antecipar nas viradas de hora. Os
//! pedidos de comida ficam suspensos enquanto o parceiro dorme. A energia
//! de criação é independente da saciedade de campo. O sorteio usa semente
//! salva. Fórmulas de lesão e repouso conferidas também na referência
//! https://w.atwiki.jp/digimon_world/pages/70.html.

use crate::jogo::Ficha;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

include!("ciclo.rs");
include!("fome_batalha.rs");

const SIGLAS: [&str; 6] = ["PV", "PM", "ATQ", "DEF", "VEL", "INT"];
// Placas da academia na ordem da área de treino do disco.
const ORDEM: [usize; 6] = [4, 0, 3, 2, 1, 5];

#[derive(Deserialize)]
struct Condicoes {
    parceiro: i32,
    atributos: [i32; 6],
    peso: i32,
    erros: i32,
    max_erros: bool,
    disciplina: i32,
    felicidade: i32,
    lutas: i32,
    max_lutas: bool,
    tecnicas: i32,
}
#[derive(Deserialize)]
struct Ganho {
    ganhos: [i32; 6],
    cansaco: i32,
}
#[derive(Deserialize)]
struct Rotina {
    perfil: u8,
    treino: [Ganho; 6],
    peso: i32,
    alimento: Option<u8>,
    energia: i32,
    limiar: i32,
    gasto: i32,
    banheiro: i32,
    tamanho: i32,
    horas: Vec<u8>,
    dormir: Option<u32>,
    acordar: Option<u32>,
    acordado: u32,
    sono: u32,
}
#[derive(Deserialize)]
struct Forma {
    nivel: u8,
    nome: String,
    requisitos: Option<Condicoes>,
    cuidados: Option<Rotina>,
    ganhos: Option<[i32; 6]>,
    golpes: Vec<u8>,
    afinidades: Vec<usize>,
    para: Vec<u32>,
}
#[derive(Deserialize)]
struct Guia {
    especies: Vec<Forma>,
}
fn forma(id: u32) -> Option<&'static Forma> {
    static GUIA: OnceLock<Guia> = OnceLock::new();
    GUIA.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/compendio.json"))
            .expect("Tabela de criação inválida")
    })
    .especies
    .get(id as usize)
}
fn rotina(id: u32) -> Option<&'static Rotina> {
    forma(id)?.cuidados.as_ref()
}

// TRN_REL.BIN 0x1608..0x1A80. O fator usa a aptidão, o estágio e os
// equipamentos da Academia Verde. A divisão é anterior ao ganho dos dois
// atributos. Usar g.ganhos já arredondado perderia pontos, inclusive de PV.
fn fator_academia(perfil: u8, nivel: u8, indice: usize, reforma: bool, repeticao: bool, manual: bool) -> i32 {
    let perfil = match perfil {
        0 => [10, 10, 10],
        1 => [10, 9, 11],
        2 => [9, 11, 10],
        3 => [11, 10, 9],
        _ => [8, 8, 8],
    };
    let base = match nivel {
        1 | 2 => 9,
        3 => 10,
        4 => 11,
        _ => 12,
    };
    let mut n = perfil[[0, 1, 2, 0, 2, 1][indice]] * base;
    let mut d = 10;
    if reforma {
        n *= 6;
        d *= 5;
    }
    if repeticao {
        n *= 6;
        d *= 5;
    }
    if manual {
        n *= 11;
        d *= 10;
    }
    n / d
}

const POSTOS_VERDES: [[i32; 6]; 6] = [
    [80, 0, 2, 0, 0, 0],
    [0, 80, 0, 2, 0, 0],
    [0, 0, 8, 0, 2, 0],
    [0, 0, 0, 8, 0, 2],
    [10, 0, 0, 0, 8, 0],
    [0, 10, 0, 0, 0, 8],
];

// O item substitui a rota natural (horas, atributos e afinidades). O campo
// parceiro de requisitos é um bônus da evolução natural, não uma trava do item.
pub(crate) fn estagio_item(alvo: u32) -> Option<u8> {
    let destino = forma(alvo)?;
    destino.ganhos.as_ref()?;
    destino.cuidados.as_ref()?;
    match destino.nivel {
        4 => Some(3),
        5 => Some(4),
        _ => None,
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Criacao {
    pub atributos: [i32; 6],
    pub peso: i32,
    pub disciplina: i32,
    pub felicidade: i32,
    pub erros: i32,
    pub lutas: i32,
    pub tecnicas: i32,
    pub cansaco: i32,
    // PARTNER_PARA + 0x66..0x72, na ordem dos atributos. A contagem de
    // treinos infantis atravessa evoluções e gerações.
    pub(crate) treinos_infantis: [i16; 6],
    saude: Saude,
    especie: u32,
    total: u32,
    // Minutos por compatibilidade com cartões antigos. O modo clássico
    // credita uma hora inteira a cada virada civil, inclusive à meia-noite.
    estagio: u32,
    // Equivalente transitório a GP−6CDA. Só a animação iniciada pela
    // mochila é uma evolução por item. Não persiste no cartão.
    #[serde(skip)]
    pub(crate) por_item: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hora_do_despertar: Option<u8>,
    fracao: f32,
    energia: i32,
    refeicao: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agenda_fome: Option<AgendaFome>,
    // 8013847E. Só contam ocorrências no chão, não o total de erros.
    sujeira: u8,
    // SLUS 800A92B4..9320. Registro 5 e seis máximos de 801384D6..E0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    antes_de_sukamon: Option<(u32, [i32; 6])>,
    // O sorteio pertence ao despertar, não à reabertura do cartão.
    kunemon_pendente: bool,
    sanitario: i32,
    prazo: i32,
    reforco: u8,
    duracao: u32,
    aprendidos: u64,
    sorte: u32,
}

impl Default for Criacao {
    // Leitura da partida de teste no começo da aventura americana.
    // PARTNER_ENTITY + 0x38 e + 0x48, PARTNER_PARA e RAISE_DATA[3].
    fn default() -> Self {
        Self {
            atributos: [800, 600, 80, 60, 70, 70],
            peso: 15,
            disciplina: 50,
            felicidade: 50,
            erros: 0,
            lutas: 0,
            tecnicas: 1,
            cansaco: 0,
            treinos_infantis: [0; 6],
            saude: Saude::default(),
            especie: 0,
            total: 0,
            estagio: 0,
            por_item: false,
            hora_do_despertar: None,
            fracao: 0.,
            energia: 20,
            refeicao: 0,
            agenda_fome: None,
            sujeira: 0,
            antes_de_sukamon: None,
            kunemon_pendente: false,
            sanitario: 240,
            prazo: 0,
            reforco: 0,
            duracao: 0,
            aprendidos: 1 << 2,
            sorte: 0x5d30ffba,
        }
    }
}

pub struct Progresso {
    pub pontos: u8,
    pub horas: u32,
    pub minimo: u32,
    pub pronto: bool,
    pub criterios: [String; 4],
    pub ok: [bool; 4],
}

impl Criacao {
    fn normalizar(&mut self) {
        for (i, n) in self.atributos.iter_mut().enumerate() {
            *n = (*n).clamp(1, if i < 2 { 9999 } else { 999 });
        }
        self.peso = self.peso.clamp(1, 99);
        self.disciplina = self.disciplina.clamp(0, 100);
        self.felicidade = self.felicidade.clamp(-100, 100);
        self.cansaco = self.cansaco.clamp(0, 100);
        self.tecnicas = self.aprendidos.count_ones() as i32;
        self.erros = self.erros.clamp(0, 9999);
        self.lutas = self.lutas.clamp(0, 9999);
    }
    fn sortear(&mut self, n: u32) -> i32 {
        self.sorte = self.sorte.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.sorte >> 8) % n) as i32
    }
    fn associar(&mut self, id: u32, agora: u32) {
        self.saude = Saude::default();
        self.kunemon_pendente = false;
        if id == 39 || self.especie == 39 {
            self.sujeira = 0;
        }
        self.especie = id;
        self.hora_do_despertar = None;
        self.refeicao = 0;
        self.agenda_fome = None;
        self.prazo = 0;
        if let Some(r) = rotina(id) {
            self.energia = r.limiar;
            self.peso = r.peso;
            self.sanitario = r.banheiro * 10;
            self.saude.ciclo(r, agora);
        } else {
            self.sanitario = 0;
        }
        if let Some(f) = forma(id) {
            if !f
                .golpes
                .iter()
                .any(|&k| k < 58 && self.aprendidos & (1 << k) != 0)
            {
                if let Some(&k) = f.golpes.iter().find(|&&k| k < 58) {
                    self.aprendidos |= 1 << k;
                }
            }
        }
        self.normalizar();
    }
    fn aliviar(&mut self, r: &Rotina, atendeu: bool) {
        if atendeu {
            self.felicidade += 2;
            self.disciplina += 2;
        } else {
            // 800A6C3C..64. A quantidade por acidente independe
            // do tamanho. Sukamon não alimenta o próprio contador.
            if self.especie != 39 {
                self.sujeira = self.sujeira.saturating_add(1).min(16);
            }
            self.erros += 1;
            self.felicidade -= 10;
            self.disciplina -= 5;
        }
        self.peso -= (r.tamanho + self.sortear(4)) / 4;
        self.sanitario = r.banheiro * 20; // A edição USA duplica este intervalo.
        self.prazo = 0;
        self.normalizar();
    }
}

// O relógio é salvo em minutos lógicos, não em quadros da batalha.
// A primeira lesão começa no minuto zero. None representa ausência de lesão.
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
struct Saude {
    lesao: Option<u32>,
    doente: bool,
    horas_doente: u16,
    inicio_infantil: Option<u32>,
    sono_perdido: u32,
    antecipacao: u32,
    acumulo: u32,
}

fn no_intervalo(m: u32, (inicio, fim): (u32, u32)) -> bool {
    (m % 1440 + 1440 - inicio) % 1440 < (fim + 1440 - inicio) % 1440
}

impl Saude {
    fn ciclo(&mut self, r: &Rotina, m: u32) {
        self.acumulo = 0;
        self.antecipacao = 0;
        // Nos dois estágios infantis a primeira janela é relativa ao
        // nascimento, evolução ou último despertar. 3h + 1h ou 7h + 3h.
        self.inicio_infantil = if r.dormir.is_none() {
            Some((m / 60 + r.acordado.saturating_sub(1)) % 24 * 60)
        } else {
            None
        };
    }
    fn faixa(&self, r: &Rotina, classico: bool) -> (u32, u32) {
        let inicio = r
            .dormir
            .map(|x| x * 60)
            .unwrap_or(self.inicio_infantil.unwrap_or(0))
            % 1440;
        let fim = r.acordar.map(|x| x * 60).unwrap_or(inicio + r.sono * 60) % 1440;
        let inicio = (inicio + 1440 - self.antecipacao.min(1439)) % 1440;
        // SLUS 800A5990–59C4 grava horas e minutos. Ao ligar o pedido de
        // sono em 800A5DB8–5E5C só compara horas. Conservar os dez minutos
        // de cada passo no cartão para o próximo cálculo de antecipação.
        let inicio = if classico { inicio / 60 * 60 } else { inicio };
        (inicio, fim)
    }
}

impl Criacao {
    fn adoecer(&mut self) {
        if !self.saude.doente {
            // SLUS 800C5A40..5A48 (comida) e 800A88D8..88E0
            // (lesão). O primeiro ponto acompanha a instalação da doença.
            self.saude.horas_doente = 1;
        }
        self.saude.doente = true;
        self.saude.lesao = None;
        self.saude.sono_perdido = 0;
    }
    fn passar_lesao(&mut self, minutos: u32) -> bool {
        let Some(t) = self.saude.lesao.as_mut() else {
            return false;
        };
        *t = t.saturating_add(minutos);
        if *t < 720 {
            return false;
        }
        self.adoecer();
        true
    }
    fn minuto_saude(
        &mut self,
        m: u32,
        rotina: Option<&Rotina>,
        campo: bool,
        classico: bool,
    ) -> Option<&'static str> {
        let mut msg = None;
        if self.passar_lesao(1) {
            msg = Some("A lesão piorou. Use um remédio.");
        }
        if let Some(r) = rotina {
            let anterior = no_intervalo((m + 1439) % 1440, self.saude.faixa(r, classico));
            // TRN_REL 1A84–1B30 e TRN2_REL 3280–332C somam o custo da
            // sessão e pulam uma hora. Só o campo acumula a antecipação.
            if campo && !anterior {
                self.saude.acumulo = self
                    .saude
                    .acumulo
                    .saturating_add(self.cansaco as u32 * 3 / 10);
                if m % 10 == 0 && self.saude.acumulo >= 180 {
                    let limite = if r.dormir.is_some() {
                        r.acordado
                    } else {
                        r.acordado.saturating_sub(1)
                    };
                    self.saude.antecipacao = self
                        .saude
                        .antecipacao
                        .saturating_add(10)
                        .min(limite * 60 - 10);
                    self.saude.acumulo = 0;
                }
            }
            let janela = self.saude.faixa(r, classico);
            let sono = no_intervalo(m, janela);
            if !anterior && sono {
                msg = msg.or(Some("Estou com sono. Vamos dormir?"))
            }
            if anterior {
                // A penalidade por ficar acordado depende do estágio.
                let intervalo = match r.sono {
                    1 => 10,
                    3 => 15,
                    _ => 60,
                };
                if campo && m % intervalo == 0 {
                    self.felicidade -= if intervalo == 60 { 2 } else { 1 };
                    self.disciplina -= if intervalo == 60 { 4 } else { 1 };
                }
                if m % 60 == 0 {
                    self.saude.sono_perdido = self.saude.sono_perdido.saturating_add(1);
                    if !self.saude.doente && self.saude.sono_perdido >= 10 {
                        // O acumulador da edição USA costuma estourar no
                        // 10º atraso. Usamos o limiar sem simular o estouro.
                        self.adoecer();
                        self.felicidade -= 20;
                        msg = Some("Seu parceiro adoeceu por falta de sono. Use um remédio.");
                    }
                }
                if !sono {
                    self.saude.ciclo(r, m);
                    self.erros += 1;
                    msg = msg.or(Some(
                        "Seu parceiro passou a noite acordado. Erro de cuidado +1",
                    ));
                }
            }
        }
        if self.saude.doente && m % 60 == 0 {
            self.felicidade -= 10;
            self.disciplina -= 5;
            self.cansaco += 5;
        }
        if campo && self.cansaco >= 80 && m % 5 == 0 {
            self.felicidade -= 2
        }
        self.normalizar();
        msg
    }
}

impl Ficha {
    pub(crate) fn preferido(&self, item: u8) -> bool {
        rotina(self.amigo).is_some_and(|r| r.alimento == Some(item))
    }
    pub fn pede_comida(&self) -> bool {
        self.criacao.refeicao > 0 && rotina(self.amigo).is_some_and(|r| self.criacao.energia < r.limiar)
    }

    // DG.SCN ajusta os campos diretamente. Comer no restaurante não
    // aplica bônus do alimento favorito nem antecipa a ida ao banheiro.
    pub(crate) fn servir(&mut self,e:&crate::cardapio::Efeito) {
        let Some(r)=rotina(self.amigo) else {return};
        let c=&mut self.criacao;
        for (v,d) in c.atributos.iter_mut().zip(e.ganhos) { *v+=d; }
        c.felicidade+=e.felicidade;
        c.disciplina+=e.disciplina;
        c.peso+=e.peso;
        c.cansaco+=e.cansaco;
        c.energia=(c.energia+e.energia).min(r.energia);
        if c.energia>=r.limiar && c.refeicao>0 {c.fechar_refeicao(self.minutos as u32)}
        c.normalizar();
        self.max=c.atributos[0];
    }
    /// Instantes de dormir e acordar em minutos do dia.
    pub fn horario_sono(&self) -> Option<(u32, u32)> {
        Some(self.criacao.saude.faixa(rotina(self.amigo)?, self.original))
    }
    pub fn sono(&self) -> bool {
        self.horario_sono()
            .is_some_and(|faixa| no_intervalo(self.minutos as u32, faixa))
    }
    pub fn ferido(&self) -> bool {
        self.criacao.saude.lesao.is_some()
    }
    pub fn doente(&self) -> bool {
        self.criacao.saude.doente
    }
    pub fn queixa(&self) -> Option<&'static str> {
        if self.doente() {
            return Some("Doente • use remédio");
        }
        if self.banheiro() {
            return Some("Preciso ir ao banheiro");
        }
        if self.ferido() {
            return Some("Lesão • use bandagem");
        }
        if self.pede_comida() {
            return Some("Estou com fome");
        }
        if self.sono() {
            return Some("Estou com sono");
        }
        if self.criacao.cansaco >= 80 {
            return Some("Preciso descansar");
        }
        None
    }
    pub(crate) fn tratar(&mut self, remedio: bool) -> Result<&'static str, &'static str> {
        if !self.ferido() && !self.doente() {
            return Err("Seu parceiro não está ferido nem doente.");
        }
        let c = &mut self.criacao;
        c.saude.lesao = None;
        if c.saude.doente {
            if !remedio && c.sortear(10) >= 2 {
                return Ok("A bandagem não curou a doença. Use um remédio.");
            }
            c.saude.doente = false;
            c.saude.horas_doente = 0;
            return Ok("Seu parceiro se recuperou da doença.");
        }
        Ok("A lesão do seu parceiro foi tratada.")
    }
}

impl Ficha {
    pub fn preparar_criacao(&mut self) {
        let c = &mut self.criacao;
        c.normalizar();
        if c.especie == self.amigo {
            if c.saude.inicio_infantil.is_none() {
                if let Some(r) = rotina(self.amigo).filter(|r| r.dormir.is_none()) {
                    c.saude.ciclo(r, self.minutos as u32);
                }
            }
            return;
        }
        if c.especie == 0 {
            // Migração de saves sem relógio individual. Usamos os dias já
            // passados e reaplicamos os contadores de treino sem cobrar tempo.
            c.total = self.dia.saturating_sub(1).saturating_mul(1440);
            c.estagio = c.total;
            c.aprendidos = match self.amigo {
                3 => 1 << 2,
                17 => 1 << 43,
                _ => 0,
            };
            if let Some(r) = rotina(self.amigo) {
                for (i, &n) in self.treino.iter().enumerate() {
                    for (k, &g) in r.treino[ORDEM[i]].ganhos.iter().enumerate() {
                        c.atributos[k] += g * n as i32;
                    }
                }
            }
        } else {
            c.estagio = 0;
            c.erros = 0;
            c.lutas = 0;
        }
        c.associar(self.amigo, self.minutos as u32);
    }
    // A idade sobe à meia-noite, mesmo no primeiro dia incompleto.
    pub fn idade(&self) -> u32 {
        self.dia.saturating_sub(if self.original { self.ciclo.nascimento } else { 1 })
    }
    pub fn banheiro(&self) -> bool {
        self.criacao.prazo > 0
    }
    pub fn usar_banheiro(&mut self) -> bool {
        if !self.banheiro() {
            return false;
        }
        let Some(r) = rotina(self.amigo) else {
            return false;
        };
        self.criacao.aliviar(r, true);
        true
    }
    pub fn sabe(&self, k: u8) -> bool {
        k < 58 && self.criacao.aprendidos & (1 << k) != 0
    }
    pub fn aprender(&mut self, k: u8) -> bool {
        if k >= 58 || self.sabe(k) {
            return false;
        }
        self.criacao.aprendidos |= 1 << k;
        self.criacao.tecnicas = self.criacao.aprendidos.count_ones() as i32;
        true
    }
    pub fn elogiar(&mut self) {
        let c = &mut self.criacao;
        c.felicidade += 2 + c.disciplina / 10;
        c.disciplina -= 5;
        c.normalizar()
    }
    pub fn repreender(&mut self) {
        self.criacao.felicidade -= 10;
        self.criacao.disciplina += 2;
        self.criacao.normalizar()
    }
    pub fn lutar(&mut self) {
        self.criacao.lutas = (self.criacao.lutas + 1).min(9999);
        // A divisão inteira do original só acrescenta 10 ao esgotar os PM.
        let c = &mut self.criacao;
        if self.original {
            // 800ABBFC antes de 800ABC08, uma vez por vitória.
            c.felicidade = (c.felicidade + 2).min(100);
        }
        c.cansaco = (c.cansaco + custo_de_batalha(self.pm)).min(100);
        if self.pv > 0 && !c.saude.doente && c.saude.lesao.is_none() {
            let chance = (c.cansaco - 100 * self.pv / self.max.max(1)).max(0);
            if chance > 0 && c.sortear(100) < chance {
                c.saude.lesao = Some(0)
            }
        }
    }
    pub fn ingerir(&mut self, id: u8) {
        let Some(r) = rotina(self.amigo) else { return };
        let c = &mut self.criacao;
        let (mut energia, peso, humor, repouso, disciplina) = match id {
            38 | 44 => (12, 1, 0, 0, 0),
            39 => (24, 2, 0, 0, 0),
            40 => (35, 3, 3, 5, 0),
            41 => (10, -2, 0, 0, 0),
            42 => (15, 3, 0, 0, 0),
            43 => (9, 1, 0, 50, 0),
            45 => (19, 2, 0, 0, 50),
            47 => (22, 2, 0, 0, 0),
            48 => (30, 3, 50, 0, 0),
            49 => (25, 2, 20, 20, 20),
            51 => (100, 10, 0, 0, 0),
            53 => (16, 2, 0, 0, 0),
            54 => (33, -5, 0, 0, 0),
            52 | 56..=61 => (20, 2, 0, 0, 0),
            55 => (24, 2, 0, 0, 0),
            62 => (8, 1, 0, 0, 0),
            63 => (12, 1, 0, 0, 0),
            64 => (22, 2, 0, 0, 0),
            66 => (49, 5, 0, 0, 0),
            67 => (35, 4, 0, 0, 0),
            68 => (30, 2, 0, 0, 0),
            69 => (15, 1, 30, 30, 0),
            70 => (50, 3, 50, 50, 0),
            _ => return,
        };
        let risco = match id {
            67 => 20,
            68 => 100,
            69 => 30,
            70 => 5,
            _ => 0,
        };
        if risco > 0 && !c.saude.doente && c.sortear(100) < risco {
            c.adoecer()
        }
        if Some(id) == r.alimento {
            energia = energia * 14 / 10;
            c.felicidade += 2;
        }
        c.energia = (c.energia + energia).min(r.energia);
        if c.refeicao == 0 {
            c.felicidade -= 3;
            c.disciplina -= 2;
        } else if c.energia >= r.limiar {
            c.felicidade += 5;
            c.disciplina += 1;
            c.fechar_refeicao(self.minutos as u32);
        }
        c.reforco = match id {
            41 => 0x29,
            42 => 0x16,
            47 => 0x3f,
            _ => 0,
        };
        c.duracao = if c.reforco == 0 { 0 } else { 360 };
        c.peso += peso;
        c.felicidade += humor;
        c.disciplina += disciplina;
        c.cansaco -= repouso;
        if c.prazo == 0 {
            c.sanitario = (c.sanitario - 10).max(0)
        }
        c.normalizar();
        // SLUS 800C41D4, 800C428C e 800C43D4. A doença do alimento e
        // a extensão de vida são efeitos independentes da mesma porção.
        if self.original {
            match id {
                67 => self.somar_longevidade(3),
                70 => self.somar_longevidade(20),
                _ => {}
            }
        }
    }

    // Recebe somente o intervalo passado em campo ou no treino. O relógio
    // global já foi atualizado. Cada minuto é visitado no máximo uma vez.
    pub fn tempo_criacao(&mut self, minutos: f32) -> Option<&'static str> {
        self.avancar_criacao(minutos, true)
    }

    fn avancar_criacao(&mut self, minutos: f32, campo: bool) -> Option<&'static str> {
        if !minutos.is_finite() || minutos <= 0. {
            return None;
        }
        let c = &mut self.criacao;
        // Conservar o campo dos cartões antigos, sem usá-lo como relógio.
        c.fracao = self.minutos.fract();
        let n = (minutos as u32).min(1440);
        if n == 0 {
            return None;
        }
        c.total = c.total.saturating_add(n);
        c.duracao = c.duracao.saturating_sub(n);
        let f = forma(self.amigo)?;
        let rotina = f.cuidados.as_ref();
        let mut msg = None;
        for passo in (0..n).rev() {
            let dia = (self.minutos.floor() as u32 + 1440 - passo) % 1440;
            if self.original {
                // SLUS 800DD15C–184 e TRN_REL 1E50–60. Um treino
                // percorre 60 minutos e cruza esta fronteira uma vez.
                if dia % 60 == 0 {
                    self.ciclo.passar(1, campo && dia % 240 == 0, c);
                    c.estagio = (c.estagio / 60 * 60).saturating_add(60);
                    c.hora_do_despertar = None;
                }
            } else {
                c.estagio = c.estagio.saturating_add(1);
            }
            let saude = c.minuto_saude(dia, rotina, campo, self.original);
            msg = saude.or(msg);
            let Some(r) = rotina else { continue };
            if c.prazo > 0 {
                c.prazo -= 1;
                if c.prazo == 0 {
                    c.aliviar(r, false);
                    msg = saude.or(Some("Não deu tempo de ir ao banheiro. Erro de cuidado +1"));
                }
            } else {
                c.sanitario -= 1;
                if c.sanitario <= 0 {
                    c.prazo = (c.disciplina + 20) * 60 / 100;
                    msg = saude.or(Some("Seu parceiro precisa de um banheiro ou penico."));
                }
            }
            let pedido = c.refeicao > 0;
            if pedido {
                c.refeicao -= 1;
                if c.refeicao == 0 {
                    c.fechar_refeicao(dia);
                }
                if c.refeicao == 0 && c.energia < r.limiar {
                    c.erros = (c.erros + 1).min(9999);
                    msg = msg.or(Some("Seu parceiro perdeu uma refeição. Erro de cuidado +1"));
                }
            }
            let nominal = if dia % 60 == 0 {
                c.energia = (c.energia - r.gasto).max(0);
                let h = dia / 60;
                match f.nivel {
                    1 => h % 2 == 0,
                    2 => h % 3 == 0,
                    _ => r.horas.contains(&(h as u8)),
                }
            } else { false };
            if !pedido && c.chegou_refeicao(1, nominal) {
                c.refeicao = 90;
                if c.energia < r.limiar {
                    msg = msg.or(Some("Hora de alimentar seu parceiro."))
                }
            }
            if c.energia == 0 && dia % 10 == 0 {
                c.peso = (c.peso - 1).max(1)
            }
        }
        msg
    }

    // Descanso legado do roteiro de verificação. A chamada antiga apenas
    // contabiliza o intervalo até 7h. O menu usa repousar e move o relógio.
    pub fn descansar(&mut self) {
        let minutos = 1860u32.saturating_sub(self.minutos as u32);
        self.dormir(minutos, minutos, 420);
    }

    fn avancar_hora(&mut self) {
        self.minutos += 60.;
        if self.minutos >= 1440. {
            self.dia += 1;
            self.minutos -= 1440.;
            self.feitos.fill(0);
            self.derrotou.clear();
        }
    }

    // GCAN11, 6925 / 6938 / 6937. O salto de 480 minutos usa
    // 800A8AE4 uma vez com oito horas. Não produz oito cobranças
    // de energia nem trata cada pedido novo como se já tivesse vencido.
    pub(crate) fn turno_balcao(&mut self) {
        let inicio = self.minutos.floor() as u32;
        for _ in 0..8 {
            self.avancar_hora();
        }
        let c = &mut self.criacao;
        c.fracao = self.minutos.fract();
        if self.original {
            // 800A8B84..8BFC avalia hora inicial + (salto % 4) antes
            // de 80103354 gravar o relógio. O turno dura oito horas.
            self.ciclo.passar(8, inicio / 60 == 0, c);
        }
        c.total = c.total.saturating_add(480);
        c.estagio = (c.estagio / 60 * 60).saturating_add(480);
        c.duracao = c.duracao.saturating_sub(480);
        c.hora_do_despertar = None;
        c.passar_lesao(480);
        let Some(f) = forma(self.amigo) else { return };
        let Some(r) = &f.cuidados else { return };

        // 800A8C60..8D74. Um prazo já aberto vence com a energia
        // de antes da dedução. Se apenas o próximo horário foi
        // ultrapassado, o pedido começa na volta ao campo.
        if c.refeicao > 0 {
            if c.energia < r.limiar {
                c.erros = (c.erros + 1).min(9999);
            }
            c.fechar_refeicao(self.minutos as u32);
        } else if c.chegou_refeicao(480, (1..=8).any(|q| {
            let h = (inicio / 60 + q) % 24;
            match f.nivel {
                1 => h % 2 == 0,
                2 => h % 3 == 0,
                _ => r.horas.contains(&(h as u8)),
            }
        })) {
            c.refeicao = 90;
        }
        c.energia = (c.energia - r.gasto).max(0);
        // 800A8D78..8DD0. Sem aviso, 48 unidades de dez minutos.
        // Com aviso, descontam-se 1.200 ticks, uma hora no relógio.
        if c.prazo > 0 {
            c.prazo -= 60;
            if c.prazo <= 0 {
                c.aliviar(r, false);
            }
        } else {
            c.sanitario -= 480;
            if c.sanitario <= 0 {
                c.prazo = (c.disciplina + 20) * 60 / 100;
            }
        }
    }

    pub(crate) fn tempo_copa(&mut self) {
        for _ in 0..6 {
            self.avancar_hora();
            self.avancar_criacao(60., false);
        }
    }
    pub(crate) fn repouso_besouros(&mut self) {
        self.avancar_hora();
        self.pv = (self.pv + 300).min(self.max);
        self.pm = (self.pm.max(0) + 300).min(self.criacao.atributos[1]);
        self.criacao.cansaco = (self.criacao.cansaco - 5).max(0);
        self.avancar_criacao(60., false);
    }
    pub(crate) fn repouso_clinica(&mut self) {
        self.avancar_hora();
        self.pv = (self.pv + 500).min(self.max);
        self.pm = (self.pm.max(0) + 500).min(self.criacao.atributos[1]);
        self.criacao.cansaco = (self.criacao.cansaco - 20).max(0);
        self.avancar_criacao(60., false);
    }

    // 800DDBD4..DCE8, 800E32E0..340C. Apenas o sono completo no
    // mapa MAYO02 sorteia Kunemon para as quatro formas infantis.
    pub(crate) fn repousar_no_mapa(&mut self, area: Option<usize>) -> &'static str {
        let tentar = self.original && area == Some(1) && self.sono()
            && matches!(self.amigo, 2 | 16 | 30 | 44) && !self.criacao.kunemon_pendente;
        let texto = self.repousar();
        if tentar && self.criacao.sortear(100) < 50 {
            self.criacao.kunemon_pendente = true;
        }
        texto
    }

    // A escolha especial do despertar precede a espera pela hora
    // seguinte. O teste de sujeira, como a evolução comum, vem depois
    // dessa espera e substitui qualquer candidato normal (800A9280..9324).
    pub(crate) fn forma_especial(&self) -> Option<u32> {
        if !self.original {
            return None;
        }
        let c = &self.criacao;
        if c.kunemon_pendente && matches!(self.amigo, 2 | 16 | 30 | 44) {
            return Some(32);
        }
        (c.sujeira >= 16 && self.amigo != 39
            && c.hora_do_despertar != Some((self.minutos as u32 % 1440 / 60) as u8))
            .then_some(39)
    }

    // A pausa breve usa o efeito da cadeira do Punimon. No PC ela está
    // disponível pelo menu em qualquer mapa. O sono obedece ao ciclo atual.
    pub fn repousar(&mut self) -> &'static str {
        if self.sono() {
            let r = rotina(self.amigo).unwrap();
            let (_, fim) = self.horario_sono().unwrap();
            let inicio = self.minutos as u32 % 1440;
            let duracao = (fim + 1440 - inicio) % 1440;
            let lesao = self.ferido();
            let pedido = self.banheiro();
            // No PS1 o relógio de evolução avança pela duração padrão,
            // mesmo quando o parceiro dorme mais tarde.
            self.dormir(duracao, r.sono * 60, fim);
            if self.original {
                // Descartar a fração de hora de cartões antigos. O salto
                // para o despertar já foi creditado em dormir (800A6460).
                self.criacao.estagio -= self.criacao.estagio % 60;
                self.criacao.hora_do_despertar = Some((fim / 60) as u8);
            }
            if fim < inicio {
                self.dia += 1;
                self.feitos.fill(0);
                self.derrotou.clear();
            }
            self.minutos = fim as f32;
            self.fome = (self.fome - 10.).max(0.);
            if lesao && self.doente() {
                return "A lesão piorou durante o sono. Use um remédio.";
            }
            if pedido {
                return "Dormiu sem ir ao banheiro. Erro de cuidado +1";
            }
            if self.doente() {
                return "Seu parceiro acordou doente. Use um remédio.";
            }
            if self.ferido() {
                return "Seu parceiro ainda está ferido. Use uma bandagem.";
            }
            return "Seu parceiro dormiu e acordou descansado.";
        }
        self.avancar_hora();
        self.pv = (self.pv + 300).min(self.max);
        self.pm = (self.pm.max(0) + 300).min(self.criacao.atributos[1]);
        self.criacao.cansaco = (self.criacao.cansaco - 10).max(0);
        self.avancar_criacao(60., false)
            .unwrap_or("Uma hora de descanso. Seu parceiro recuperou as forças.")
    }

    fn dormir(&mut self, tempo: u32, estagio: u32, fim: u32) {
        if self.original {
            // 800A63DC..6478 usa a diferença de horas civis até acordar,
            // independente do crédito fixo de estágio ou do minuto inicial.
            let horas = (fim / 60 + 24 - (self.minutos as u32 / 60) % 24) % 24;
            // 800A6744..6770 usa o mesmo intervalo para a doença,
            // sem a parcela de felicidade dos pulsos de campo.
            let horas = if horas == 0 { 24 } else { horas };
            self.ciclo.passar(horas as u16, false, &mut self.criacao);
        }
        let travesseiro = crate::bolsa::quantidade(self, 34) > 0;
        let c = &mut self.criacao;
        c.duracao = c.duracao.saturating_sub(tempo);
        c.total = c.total.saturating_add(tempo);
        c.estagio = c.estagio.saturating_add(estagio);
        c.fracao = 0.;
        c.refeicao = 0;
        c.agenda_fome = None;
        let mut fator = 100;
        if let Some(r) = rotina(self.amigo) {
            if c.prazo > 0 {
                c.aliviar(r, false)
            }
            c.peso -= r.peso / 10;
            let hora = self.minutos as u32 / 60;
            let inicio = c.saude.faixa(r, self.original).0 / 60;
            let horas =
                tempo.div_ceil(60) + u32::from(self.minutos as u32 % 60 > 0 && hora != inicio);
            fator = (horas * 100 / r.sono.max(1)) as i32;
            c.saude.ciclo(r, fim);
        }
        if travesseiro {
            fator = fator * 12 / 10
        }
        let rolagem = 70 + c.sortear(10);
        let recuperar =
            |atual: i32, max: i32| (atual + (max * rolagem / 100) * fator / 100).min(max);
        self.pv = recuperar(self.pv, self.max);
        self.pm = recuperar(self.pm.max(0), c.atributos[1]);
        c.cansaco -= (c.cansaco * (80 + c.sortear(20)) / 100) * fator / 100;
        c.saude.sono_perdido = 0;
        if c.saude.doente {
            c.felicidade -= 20;
            c.disciplina -= 10;
            c.cansaco += 10;
        } else if c.saude.lesao.is_some() {
            c.felicidade -= 10;
            c.disciplina -= 5;
            c.cansaco += 5;
            c.passar_lesao(tempo);
        }
        c.normalizar();
    }

    pub fn treinar(&mut self, i: usize) -> String {
        self.treinar_no_posto(i, false)
    }
    pub fn treinar_no_posto(&mut self, i: usize, gelo: bool) -> String {
        self.treinar_em(i, gelo.then_some(99))
    }

    pub(crate) fn treinar_em(&mut self, i: usize, area: Option<usize>) -> String {
        self.iniciar_treino(i, area);
        self.concluir_treino(i, area)
    }

    pub(crate) fn iniciar_treino(&mut self, i: usize, area: Option<usize>) {
        if self.original && area == Some(112) && forma(self.amigo).is_some_and(|f| matches!(f.nivel, 1 | 2)) {
            if let Some(&indice) = ORDEM.get(i) {
                let n = &mut self.criacao.treinos_infantis[indice];
                *n = n.wrapping_add(1);
            }
        }
    }

    pub(crate) fn concluir_treino(&mut self, i: usize, area: Option<usize>) -> String {
        let gelo = area == Some(99);
        let Some(&indice) = ORDEM.get(i) else {
            return String::new();
        };
        // Formas sem parâmetros de criação usam a rotina de treino neutra
        // de Agumon para continuar jogáveis. Não ganham rotas inventadas.
        let Some(r) = rotina(self.amigo).or_else(|| rotina(3)) else {
            return String::new();
        };
        let g = &r.treino[indice];
        // 0x18D4..0x1968. A numeração da rotina segue os atributos,
        // diferente da ordem dos postos selecionáveis no mapa do PC.
        let manual = crate::bolsa::quantidade(self, 33) > 0;
        // TRN_REL também paga a aula de Cherrymon com a rotina verde.
        let verde = area == Some(112) || (area == Some(119) && indice == 5);
        let fator = (self.original && verde).then(|| {
            let recrutado = if matches!(indice, 0 | 3 | 4) { 19 } else { 51 };
            let nivel = forma(self.amigo).filter(|f| f.cuidados.is_some()).map_or(3, |f| f.nivel);
            // A aula grava inteligência, mas o cálculo original consulta PM.
            let contador = if indice == 5 { 1 } else { indice };
            let repeticao = self.criacao.treinos_infantis[contador] >= 10;
            fator_academia(r.perfil, nivel, indice, self.campanha.recrutou(recrutado), repeticao, manual)
        });
        let c = &mut self.criacao;
        let mut ganhos = vec![];
        let mut valores = if fator.is_some() { POSTOS_VERDES[indice] } else { g.ganhos };
        // ICSA03 eventos 81/84 especificam PV + DEF e DEF + VEL.
        // Para o segundo atributo use o ganho secundário da mesma espécie.
        match (gelo, indice) {
            (true, 0) => {
                valores[2] = 0;
                valores[3] = r.treino[1].ganhos[3];
            }
            (true, 3) => {
                valores[5] = 0;
                valores[4] = r.treino[2].ganhos[4];
            }
            _ => {}
        }
        for (k, &valor) in valores.iter().enumerate() {
            let antes = c.atributos[k];
            let bit = [16, 32, 1, 2, 4, 8][k];
            let reforco = if c.duracao > 0 && c.reforco & bit != 0 {
                if c.reforco == 0x3f { 15 } else { 12 }
            } else { 10 };
            let mut valor = if let Some(fator) = fator {
                // O reforço temporário é aplicado antes da divisão por atributo.
                if valor == 0 { 0 } else { (valor * fator * reforco / 100).max(1) }
            } else {
                // Os outros locais preservam seus ganhos e arredondamentos.
                let base = if manual { valor * 11 / 10 } else { valor };
                base * reforco / 10
            };
            if c.cansaco == 100 && valor > 0 {
                valor = 1
            }
            c.atributos[k] = (antes + valor).min(if k < 2 { 9999 } else { 999 });
            if c.atributos[k] > antes {
                ganhos.push(format!("{} +{}", SIGLAS[k], c.atributos[k] - antes));
            }
        }
        c.cansaco += g.cansaco;
        c.energia = (c.energia - 1).max(0);
        c.felicidade -= 1;
        if c.cansaco >= 70 {
            c.felicidade -= 3;
            c.disciplina -= 3;
        }
        c.normalizar();
        self.avancar_hora();
        let aviso = self.avancar_criacao(60., false);
        if indice == 5 && self.estudar() {
            ganhos.push("Nova técnica".into())
        }
        if let Some(aviso) = aviso {
            return aviso.to_string();
        }
        if ganhos.is_empty() {
            "Atributos no limite".into()
        } else {
            ganhos.join("   •   ")
        }
    }

    fn estudar(&mut self) -> bool {
        // TRN_REL.BIN, 0x694C e 0x6984. A tabela de afinidades exportada
        // omite lacunas entre especialidades, logo os índices são compactos.
        const LISTA: [[u8; 8]; 7] = [
            [2, 5, 0, 4, 3, 1, 6, 7],
            [43, 44, 42, 46, 45, 41, 40, 47],
            [12, 10, 13, 9, 11, 14, 8, 15],
            [37, 38, 32, 35, 34, 36, 39, 33],
            [23, 19, 20, 21, 18, 16, 17, 22],
            [24, 26, 31, 27, 30, 28, 25, 29],
            [55, 49, 50, 53, 54, 51, 52, 56],
        ];
        const CHANCES: [[i32; 3]; 8] = [
            [0, 15, 10],
            [25, 13, 8],
            [22, 11, 7],
            [20, 9, 5],
            [18, 8, 2],
            [15, 7, 0],
            [12, 6, 0],
            [10, 5, 0],
        ];
        let Some(f) = forma(self.amigo) else {
            return false;
        };
        let mut escolhido = (0, 0);
        for (i, &tipo) in f.afinidades.iter().take(3).enumerate() {
            for (k, &m) in LISTA[tipo].iter().enumerate() {
                if !self.sabe(m) && f.golpes.contains(&m) {
                    if CHANCES[k][i] > escolhido.0 {
                        escolhido = (CHANCES[k][i], m)
                    }
                    break;
                }
            }
        }
        self.criacao.sortear(100) < escolhido.0 && self.aprender(escolhido.1)
    }

    pub fn progresso(&self, alvo: u32) -> Progresso {
        let c = &self.criacao;
        let origem = forma(self.amigo);
        let nivel = origem.map_or(0, |f| f.nivel);
        let minimo = match nivel {
            1 => 6,
            2 => 24,
            3 => 72,
            4 => 144,
            _ => 0,
        };
        let mut p = Progresso {
            pontos: 0,
            horas: c.estagio / 60,
            minimo,
            pronto: false,
            ok: [false; 4],
            criterios: std::array::from_fn(|_| String::new()),
        };
        if alvo == 11 && nivel == 3 && rotina(self.amigo).is_some() {
            p.minimo = 96;
            let sem_opcao = origem.is_some_and(|f| {
                f.para
                    .iter()
                    .all(|&id| id == 11 || id == 62 || !self.progresso(id).pronto)
            });
            p.pronto = p.horas >= 96 && sem_opcao;
            p.ok[0] = sem_opcao;
            p.pontos = if sem_opcao { 1 } else { 0 };
            p.criterios[0] = "Sem outra forma disponível".into();
            return p;
        }
        if !origem.is_some_and(|f| f.para.contains(&alvo)) || alvo == 62 {
            return p;
        }
        if nivel == 1 {
            p.pronto = p.horas >= p.minimo;
            p.criterios[0] = "Primeira evolução por tempo".into();
            p.ok[0] = p.pronto;
            p.pontos = p.pronto as u8;
            return p;
        }
        let Some(f) = forma(alvo) else { return p };
        let Some(r) = &f.requisitos else { return p };
        let mut stats = c.atributos;
        stats[0] /= 10;
        stats[1] /= 10;
        let mut requisitos = Vec::new();
        if f.nivel == 3 {
            let k = (0..6).max_by_key(|&i| stats[i]).unwrap();
            p.ok[0] = r.atributos[k] == 1;
            for (i, &v) in r.atributos.iter().enumerate() {
                if v == 1 {
                    requisitos.push(SIGLAS[i].to_owned())
                }
            }
            p.criterios[0] = format!("Maior atributo   {}", requisitos.join(" ou "));
        } else {
            p.ok[0] = (0..6).all(|k| stats[k] >= r.atributos[k]);
            for (i, &v) in r.atributos.iter().enumerate() {
                if v > 0 {
                    requisitos.push(format!("{} {}", SIGLAS[i], v * if i < 2 { 10 } else { 1 }))
                }
            }
            p.criterios[0] = requisitos.join("  ");
        }
        p.ok[1] = if r.max_erros {
            c.erros <= r.erros
        } else {
            c.erros >= r.erros
        };
        p.criterios[1] = format!(
            "Erros de cuidado   {} {} {}",
            c.erros,
            if r.max_erros { "<=" } else { ">=" },
            r.erros
        );
        p.ok[2] = (c.peso - r.peso).abs() <= 5;
        p.criterios[2] = format!(
            "Peso   {}   •   alvo de {} a {}",
            c.peso,
            r.peso - 5,
            r.peso + 5
        );
        let mut bonus = vec![];
        if r.parceiro >= 0 {
            if let Some(anterior) = forma(r.parceiro as u32) {
                bonus.push(anterior.nome.clone())
            }
            p.ok[3] = self.amigo as i32 == r.parceiro;
        }
        for (nome, n, min) in [
            ("disciplina", c.disciplina, r.disciplina),
            ("felicidade", c.felicidade, r.felicidade),
            ("técnicas", c.tecnicas, r.tecnicas),
        ] {
            if min != -1 {
                p.ok[3] |= n >= min;
                if min > 0 {
                    bonus.push(format!("{nome} {min}+"))
                }
            }
        }
        if r.lutas != -1 {
            p.ok[3] |= if r.max_lutas {
                c.lutas <= r.lutas
            } else {
                c.lutas >= r.lutas
            };
            if r.lutas >= 0 {
                bonus.push(if r.max_lutas {
                    format!("até {} lutas", r.lutas)
                } else {
                    format!("{}+ lutas", r.lutas)
                })
            }
        }
        p.criterios[3] = if bonus.is_empty() && p.ok[3] {
            "Bônus automático".into()
        } else {
            bonus.join(" ou ")
        };
        p.pontos = p.ok.iter().filter(|&&ok| ok).count() as u8;
        p.pronto = p.pontos >= 3 && p.horas >= p.minimo;
        p
    }

    /// As seis opções seguem a ordem do disco. O acumulador da média
    /// é zerado quando muda a candidata líder, como na rotina americana.
    pub fn natural(&self) -> Option<u32> {
        // SLUS 800A6674 e 800A90D8–9124. Suspender só a escolha
        // espontânea, sem ocultar os requisitos ou impedir o uso de itens.
        if self.original
            && self.criacao.hora_do_despertar == Some((self.minutos as u32 % 1440 / 60) as u8)
        {
            return None;
        }
        let origem = forma(self.amigo)?;
        let horas = self.criacao.estagio / 60;
        let min = match origem.nivel {
            1 => 6,
            2 => 24,
            3 => 72,
            4 => 144,
            _ => return None,
        };
        if horas < min {
            return None;
        }
        let mut melhor = None;
        let mut valor = 0;
        let (mut soma, mut cont) = (0, 0);
        for &id in &origem.para {
            let Some(alvo) = forma(id).filter(|f| f.ganhos.is_some()) else {
                continue;
            };
            let p = self.progresso(id);
            if !p.pronto {
                continue;
            }
            if origem.nivel == 1 {
                return Some(id);
            }
            let mut pontos = i32::from(p.pontos);
            if let Some(prev) = melhor {
                match (self.criados.contains(&prev), self.criados.contains(&id)) {
                    (false, true) => continue,
                    (true, false) => pontos += 1,
                    _ => {}
                }
            }
            let nota = if origem.nivel == 2 {
                pontos
            } else {
                let Some(req) = &alvo.requisitos else {
                    continue;
                };
                for (k, &v) in req.atributos.iter().enumerate() {
                    if v != -1 {
                        soma += self.criacao.atributos[k] / if k < 2 { 10 } else { 1 };
                        cont += 1;
                    }
                }
                if cont == 0 {
                    continue;
                }
                soma /= cont;
                soma
            };
            if nota > valor {
                valor = nota;
                melhor = Some(id);
                soma = 0;
                cont = 0;
            }
        }
        melhor.or_else(|| (origem.nivel == 3 && horas >= 96).then_some(11))
    }
    pub fn formas_criacao(&self, mut opcoes: Vec<u32>) -> Vec<u32> {
        if self.progresso(11).pronto && !opcoes.contains(&11) {
            opcoes.push(11)
        }
        opcoes
    }

    pub(crate) fn validar_item_evolucao(&self, alvo: u32) -> Result<(), &'static str> {
        let esperado = estagio_item(alvo).ok_or("Este item não tem uma evolução disponível.")?;
        if !forma(self.amigo).is_some_and(|f| f.nivel == esperado && f.cuidados.is_some()) {
            return Err(if esperado == 3 {
                "Seu parceiro precisa estar no estágio Rookie."
            } else {
                "Seu parceiro precisa estar no estágio Champion."
            });
        }
        Ok(())
    }

    // SLUS 800C45DC..46F8. Os chips DV alteram dois atributos máximos
    // em conjunto. Não repõem os PV ou PM correntes.
    pub(crate) fn chip_dv(&mut self, id: u8) -> Result<(), &'static str> {
        let (indices, valor, limite) = match id {
            29 => ([2, 5], 100, 999),
            30 => ([3, 4], 100, 999),
            31 => ([0, 1], 1000, 9999),
            _ => return Err("Este item não é um Chip DV."),
        };
        let a = &mut self.criacao.atributos;
        if indices.iter().all(|&i| a[i] >= limite) {
            return Err("Os dois atributos já atingiram o limite.");
        }
        for i in indices {
            a[i] = (a[i] + valor).min(limite);
        }
        if id == 31 {
            self.max = a[0];
        }
        self.somar_longevidade(-24);
        if self.criacao.sortear(100) < 10 {
            self.campanha.alterar_nivel(-1);
        }
        Ok(())
    }

    pub(crate) fn origem_sukamon(&self) -> Option<u32> {
        if self.amigo != 39 || !self.original { return None; }
        let (id, a) = self.criacao.antes_de_sukamon?;
        if !matches!(id, 1..=61 | 63..=65) || id == 39
            || forma(id)?.ganhos.is_none() || rotina(id).is_none()
            || a.iter().enumerate().any(|(i, &v)| !(1..=if i < 2 {9999} else {999}).contains(&v))
        {
            return None;
        }
        Some(id)
    }

    pub fn digievoluir(&mut self, alvo: u32) {
        let Some(destino) = forma(alvo) else { return };
        let Some(ganhos) = destino.ganhos else { return };
        let por_item = std::mem::take(&mut self.criacao.por_item);
        let origem = self.origem_sukamon();
        let anterior = self.criacao.antes_de_sukamon.take();
        if self.original && alvo == 39 && self.amigo != 39 {
            self.criacao.antes_de_sukamon = Some((self.amigo, self.criacao.atributos));
        }
        // EVL_REL 3400..347C e 3B34..3B40. A forma infantil e as
        // quatro formas especiais têm escala própria, sem bônus de
        // treinador. O item também desvia da escala de Numemon.
        if !por_item {
            // EVL_REL 3434..344C, 3B34..3B50 e 3C80..3DDC.
            // Ao sair de 39, recuperar a base e metade da diferença
            // treinada. A divisão com sinal trunca em direção a zero.
            let reverter = anterior.filter(|_| origem.is_some());
            let escala = matches!(alvo, 6 | 11 | 39 | 53) || destino.nivel < 3;
            for (i, v) in self.criacao.atributos.iter_mut().enumerate() {
                let g = ganhos[i];
                *v = if let Some((_, base)) = reverter {
                    base[i] + (*v - base[i] / 2) / 2
                } else if escala {
                    *v * ganhos[5] / 10
                } else if *v >= g {
                    *v + g / 10
                } else {
                    (*v + g) / 2
                };
            }
            if self.original {
                // EVL_REL 36E4..3758, 37AC..37D8 e SLUS 800ACBF4.
                if !escala && self.amigo != 39 && matches!(destino.nivel, 4 | 5) {
                    let chance = if destino.nivel == 5 { 100 } else { 20 };
                    if self.criacao.sortear(100) < chance {
                        self.campanha.alterar_nivel(1);
                    }
                }
                if destino.nivel == 5 {
                    self.somar_longevidade(96);
                }
            }
        }
        let c = &mut self.criacao;
        self.amigo = alvo;
        c.erros = 0;
        c.lutas = 0;
        c.estagio = 0;
        c.cansaco = 0;
        c.associar(alvo, self.minutos as u32);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ficha(id: u32) -> Ficha {
        let mut f = Ficha::default();
        f.amigo = id;
        f.preparar_criacao();
        f
    }

    #[test]
    fn remonta_saves_uma_unica_vez() {
        let mut f = Ficha::default();
        f.dia = 4;
        f.treino = [0, 1, 1, 0, 0, 0];
        f.preparar_criacao();
        assert_eq!(f.criacao.atributos, [880, 600, 82, 68, 70, 72]);
        let mut nova: Ficha = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
        nova.preparar_criacao();
        assert_eq!(nova.criacao.atributos, f.criacao.atributos);
        assert_eq!(nova.progresso(5).horas, 72);
        assert_eq!(nova.idade(), 3);
        assert!(nova.sabe(2));
        assert!(ficha(17).sabe(43));
    }

    fn jogo_relogio() -> crate::jogo::Jogo {
        let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j=crate::jogo::Jogo::novo(&dir,Default::default());
        j.f=ficha(3);
        j.f.original=true;
        j.f.minutos=480.;
        j
    }

    #[test]
    fn turno_de_oito_horas_mantem_prazo_dos_novos_pedidos() {
        let mut j = jogo_relogio();
        let f = &mut j.f;
        f.minutos = 480.5;
        f.criacao.energia = rotina(3).unwrap().limiar;
        f.criacao.sanitario = 1;
        f.criacao.disciplina = 50;
        f.criacao.hora_do_despertar = Some(4);
        let antes = f.criacao.energia;
        let erros = f.criacao.erros;
        f.turno_balcao();
        let c = &f.criacao;
        assert_eq!((f.minutos,c.fracao,c.total,c.estagio), (960.5,0.5,480,480));
        assert_eq!(c.hora_do_despertar,None);
        assert_eq!((c.refeicao,c.prazo,c.erros), (90,42,erros));
        assert_eq!(c.energia, (antes - rotina(3).unwrap().gasto).max(0));
        assert!(f.banheiro() && f.pede_comida());
        j.relogio(0.5);
        let c = &j.f.criacao;
        assert_eq!((c.refeicao,c.prazo,c.estagio), (89,41,480));
    }

    #[test]
    fn turno_acerta_pendencias_sem_cobrar_duas_vezes() {
        let mut j = jogo_relogio();
        let f = &mut j.f;
        f.minutos = 1225.;
        f.criacao.prazo = 35;
        f.criacao.refeicao = 90;
        f.criacao.energia = rotina(3).unwrap().limiar - 1;
        let erros = f.criacao.erros;
        let dia = f.dia;
        f.turno_balcao();
        assert_eq!((f.dia,f.minutos), (dia + 1,265.));
        let c = &f.criacao;
        assert_eq!((c.prazo,c.refeicao,c.erros), (0,0,erros + 2));
        assert_eq!(c.sanitario, rotina(3).unwrap().banheiro * 20);
    }

    #[test]
    fn campo_e_treino_nao_saltam_a_refeicao_das_nove() {
        let mut j=jogo_relogio();
        for _ in 0..1195 {j.relogio(0.05);}
        assert!((539.5..540.).contains(&j.f.minutos));
        assert_eq!(j.f.criacao.total,59);
        assert!(!j.f.pede_comida());
        j.f.treinar(0);
        assert!((599.5..600.).contains(&j.f.minutos));
        let c=&j.f.criacao;
        assert_eq!((c.total,c.energia,c.refeicao),(119,14,31));
        assert!(j.f.pede_comida());

        // Simular a recarga em memória. A parte decimal de um cartão
        // anterior não pode adiantar nem duplicar o próximo minuto.
        j.f.criacao.fracao=0.998;
        j.f=serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        for _ in 0..5 {j.relogio(0.05);}
        assert!(j.f.minutos<600.);
        assert_eq!(j.f.criacao.total,119);
        j.relogio(0.05);
        assert!(j.f.minutos>=600.);
        let c=&j.f.criacao;
        assert_eq!((c.total,c.energia,c.refeicao),(120,9,30));
    }

    #[test]
    fn campo_atravessa_meia_noite_uma_unica_vez() {
        let mut j=jogo_relogio();
        j.f.minutos=1439.75;
        let dia=j.f.dia;
        let energia=j.f.criacao.energia;
        j.relogio(0.125);
        assert_eq!((j.f.dia,j.f.criacao.total),(dia,0));
        assert_eq!(j.f.progresso(5).horas, 0);
        j.relogio(0.125);
        assert_eq!((j.f.dia,j.f.minutos,j.f.criacao.total),(dia+1,0.,1));
        assert_eq!(j.f.progresso(5).horas, 1);
        assert_eq!(j.f.criacao.energia,energia-5);
        j.relogio(0.875);
        assert_eq!(j.f.criacao.total,1);
        j.relogio(0.125);
        assert_eq!(j.f.criacao.total,2);
        assert_eq!(j.f.progresso(5).horas, 1);
        assert_eq!(j.f.criacao.energia,energia-5);
    }

    #[test]
    fn estagio_classico_respeita_a_hora_civil_do_cartao_antigo() {
        let mut j = jogo_relogio();
        j.f.minutos = 510.25;
        j.f.criacao.estagio = 70 * 60 + 59;
        let dados = serde_json::to_value(&j.f).unwrap();
        assert!(dados["criacao"].get("hora_do_despertar").is_none());
        j.f = serde_json::from_value(dados).unwrap();
        j.f.preparar_criacao();
        j.relogio(29.5);
        assert_eq!(j.f.progresso(5).horas, 70);
        j.relogio(0.25);
        assert_eq!((j.f.minutos, j.f.criacao.estagio), (540., 71 * 60));
        j.f.treinar(0);
        assert_eq!((j.f.minutos, j.f.criacao.estagio), (600., 72 * 60));
    }

    #[test]
    fn sono_classico_credita_nove_horas_e_aguarda_virada_apos_recarga() {
        for (inicio, dia, minutos) in [(1180., 2, 500), (1420., 2, 260), (30., 1, 210)] {
            let mut j = jogo_relogio();
            j.f.minutos = inicio;
            j.f.criacao.estagio = 63 * 60 + 40;
            j.f.criacao.atributos = [800, 600, 140, 100, 100, 100];
            j.f.criacao.peso = 30;
            j.f.repousar();
            assert_eq!((j.f.dia, j.f.minutos, j.f.criacao.total), (dia, 240., minutos));
            assert_eq!(j.f.criacao.estagio, 72 * 60);
            assert!(j.f.progresso(5).pronto);
            assert_eq!(j.f.natural(), None);
            j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
            j.f.preparar_criacao();
            j.relogio(59.75);
            assert_eq!(j.f.progresso(5).horas, 72);
            assert_eq!(j.f.natural(), None);
            j.relogio(0.25);
            assert_eq!(j.f.progresso(5).horas, 73);
            assert_eq!(j.f.natural(), Some(5));
        }
    }

    #[test]
    fn treino_classico_libera_despertar_sem_duplicar_meia_noite() {
        let mut j = jogo_relogio();
        j.f.minutos = 1439.75;
        j.f.treinar(0);
        assert_eq!((j.f.dia, j.f.minutos, j.f.progresso(5).horas), (2, 59.75, 1));
        j.f.repousar();
        assert_eq!((j.f.dia, j.f.minutos, j.f.progresso(5).horas), (2, 240., 10));
        assert_eq!(j.f.criacao.hora_do_despertar, Some(4));
        j.f.treinar(0);
        assert_eq!(j.f.criacao.hora_do_despertar, None);
        assert_eq!(j.f.progresso(5).horas, 11);
    }

    #[test]
    fn academia_verde_confere_as_aptidoes_do_disco() {
        for id in 1..=65 {
            let Some(r) = rotina(id) else { continue };
            for (indice, posto) in POSTOS_VERDES.iter().enumerate() {
                let f = fator_academia(r.perfil, forma(id).unwrap().nivel, indice, false, false, false);
                let previstos = (*posto).map(|v| if v == 0 { 0 } else { (v * f / 10).max(1) });
                assert_eq!(previstos, r.treino[indice].ganhos, "id {id}, posto {indice}");
            }
        }
    }

    fn academia(id: u32, flags: &[u16]) -> Ficha {
        let mut f = ficha(id);
        f.original = true;
        f.campanha = serde_json::from_value(serde_json::json!({"flags": flags})).unwrap();
        f.criacao.atributos = [800, 600, 80, 60, 70, 70];
        f.criacao.cansaco = 0;
        f
    }

    fn rendimento(f: &mut Ficha, i: usize, area: usize) -> [i32; 6] {
        let antes = f.criacao.atributos;
        f.treinar_em(i, Some(area));
        std::array::from_fn(|k| f.criacao.atributos[k] - antes[k])
    }

    #[test]
    fn repeticao_decima_sessao_e_multiplicadores() {
        for (n, flags, manual, pv, atq) in [
            (8, &[][..], false, 72, 1), (9, &[], false, 80, 2),
            (19, &[251], false, 80, 2), (9, &[219], false, 96, 2),
            (9, &[219], true, 112, 2),
        ] {
            let mut f = academia(2, flags);
            f.criacao.treinos_infantis[0] = n;
            if manual { assert!(crate::bolsa::receber(&mut f, 33, 1)); }
            assert_eq!(rendimento(&mut f, 1, 112), [pv, 0, atq, 0, 0, 0]);
            assert_eq!(f.criacao.treinos_infantis[0], n + 1);
        }
    }

    #[test]
    fn repeticao_herdada_e_cartao_antigo() {
        let mut f = academia(3, &[]);
        for _ in 0..10 { f.treinar_em(1, Some(112)); }
        assert_eq!(f.criacao.treinos_infantis, [0; 6]);
        let mut f = academia(2, &[]);
        f.criacao.treinos_infantis = [10, 1, 2, 3, 4, 5];
        let mut dados = serde_json::to_value(&f.criacao).unwrap();
        f.criacao = serde_json::from_value(dados.clone()).unwrap();
        f.amigo = 3;
        f.preparar_criacao();
        assert_eq!(rendimento(&mut f, 1, 112), [96, 0, 2, 0, 0, 0]);
        assert_eq!(f.criacao.treinos_infantis, [10, 1, 2, 3, 4, 5]);
        dados.as_object_mut().unwrap().remove("treinos_infantis");
        let antiga: Criacao = serde_json::from_value(dados).unwrap();
        assert_eq!(antiga.treinos_infantis, [0; 6]);
    }

    #[test]
    fn repeticao_aula_cherrymon_usa_pm_sem_incrementar() {
        let mut f = academia(2, &[]);
        f.criacao.treinos_infantis = [0, 9, 0, 0, 0, 9];
        assert_eq!(rendimento(&mut f, 5, 112), [0, 9, 0, 0, 0, 7]);
        assert_eq!(f.criacao.treinos_infantis, [0, 9, 0, 0, 0, 10]);
        f.treinar_em(4, Some(112));
        assert_eq!(rendimento(&mut f, 5, 112), [0, 10, 0, 0, 0, 8]);
        assert_eq!(rendimento(&mut f, 5, 119), [0, 10, 0, 0, 0, 8]);
        assert_eq!(f.criacao.treinos_infantis, [0, 10, 0, 0, 0, 11]);
    }

    #[test]
    fn repeticao_seis_postos_so_na_academia() {
        for id in [1, 2] {
            for (posto, indice) in [4, 0, 3, 2, 1, 5].into_iter().enumerate() {
                let mut f = academia(id, &[]);
                f.treinar_em(posto, Some(112));
                let mut ns = [0; 6];
                ns[indice] = 1;
                assert_eq!(f.criacao.treinos_infantis, ns);
                for area in [78, 99, 107, 108, 165] {
                    let mut a = academia(id, &[]);
                    let mut b = academia(id, &[]);
                    b.criacao.treinos_infantis = [10; 6];
                    assert_eq!(rendimento(&mut a, posto, area), rendimento(&mut b, posto, area));
                    assert_eq!(b.criacao.treinos_infantis, [10; 6]);
                }
            }
        }
    }

    #[test]
    fn academia_verde_separa_as_duas_reformas() {
        let comuns = [
            [10, 0, 0, 0, 8, 0], [80, 0, 2, 0, 0, 0], [0, 0, 0, 8, 0, 2],
            [0, 0, 8, 0, 2, 0], [0, 80, 0, 2, 0, 0], [0, 10, 0, 0, 0, 8],
        ];
        let novos = [
            [12, 0, 0, 0, 9, 0], [96, 0, 2, 0, 0, 0], [0, 0, 0, 9, 0, 2],
            [0, 0, 9, 0, 2, 0], [0, 96, 0, 2, 0, 0], [0, 12, 0, 0, 0, 9],
        ];
        for flags in [&[][..], &[219][..], &[251][..], &[219, 251][..]] {
            for i in 0..6 {
                let mut f = academia(3, flags);
                let antes = f.criacao.atributos;
                f.treinar_em(i, Some(112));
                let dif: [i32; 6] = std::array::from_fn(|k| f.criacao.atributos[k] - antes[k]);
                let ativo = flags.contains(&(if i < 3 { 219 } else { 251 }));
                assert_eq!(dif, if ativo { novos[i] } else { comuns[i] }, "{flags:?} {i}");
            }
        }
    }

    #[test]
    fn academia_verde_arredonda_antes_de_calcular_os_atributos() {
        // Greymon, aptidão 10 e nível 4. 10*11*6/50 -> 13.
        let mut f = academia(5, &[219]);
        f.treinar_em(1, Some(112));
        assert_eq!(f.criacao.atributos, [904, 600, 82, 60, 70, 70]);
        // Com manual, 10*11*6*11/500 -> 14 antes do ganho de PV.
        let mut f = academia(5, &[219]);
        assert!(crate::bolsa::receber(&mut f, 33, 1));
        f.treinar_em(1, Some(112));
        assert_eq!(f.criacao.atributos, [912, 600, 82, 60, 70, 70]);
        // Reforço de 50% só após obter o fator. 8*12*15/100 -> 14.
        let mut f = academia(3, &[219]);
        f.criacao.reforco = 0x3f;
        f.criacao.duracao = 360;
        f.treinar_em(2, Some(112));
        assert_eq!(f.criacao.atributos, [800, 600, 80, 74, 70, 73]);
        let mut f = academia(3, &[219, 251]);
        f.treinar_em(1, Some(107));
        assert_eq!(f.criacao.atributos, [880, 600, 82, 60, 70, 70]);
        let mut f = academia(3, &[219, 251]);
        f.treinar_em(1, Some(99));
        assert_eq!(f.criacao.atributos, [880, 600, 80, 62, 70, 70]);
    }

    #[test]
    fn seis_placas_do_treino() {
        for (i, v) in [
            [810, 600, 80, 60, 78, 70],
            [880, 600, 82, 60, 70, 70],
            [800, 600, 80, 68, 70, 72],
            [800, 600, 88, 60, 72, 70],
            [800, 680, 80, 62, 70, 70],
            [800, 610, 80, 60, 70, 78],
        ]
        .into_iter()
        .enumerate()
        {
            let mut f = ficha(3);
            f.treinar(i);
            assert_eq!(f.criacao.atributos, v);
            assert_eq!(f.progresso(5).horas, 1);
        }
    }

    #[test]
    fn banheiro_prazo_e_erro() {
        let mut f = ficha(3);
        f.minutos += 240.;
        f.tempo_criacao(240.);
        assert!(f.banheiro());
        let mut tarde = f.clone();
        assert!(f.usar_banheiro());
        assert!(!f.banheiro() && !f.usar_banheiro());
        assert_eq!(f.criacao.disciplina, 52);
        tarde.minutos += 42.;
        tarde.tempo_criacao(42.);
        assert_eq!(tarde.criacao.erros, f.criacao.erros + 1);
        assert!(!tarde.usar_banheiro());
    }

    #[test]
    fn prioridade_de_evolucao_por_atributos_e_historico() {
        let mut f = ficha(3);
        f.criacao.atributos = [800, 600, 200, 100, 100, 100];
        f.criacao.peso = 25;
        f.criacao.disciplina = 90;
        f.criacao.lutas = 10;
        assert_eq!(f.natural(), None);
        f.criacao.estagio = 72 * 60;
        assert_eq!(f.natural(), Some(9));
        f.criados.push(9);
        assert_eq!(f.natural(), Some(5));
    }
    #[test]
    fn greymon_exige_tempo_e_tres_pontos() {
        let mut f = ficha(3);
        f.criacao.atributos = [800, 600, 100, 100, 100, 100];
        f.criacao.peso = 25;
        f.criacao.erros = 1;
        f.criacao.estagio = 72 * 60 - 1;
        assert_eq!(f.progresso(5).pontos, 3);
        assert!(!f.progresso(5).pronto);
        f.criacao.estagio += 1;
        assert!(f.progresso(5).pronto);
        f.criacao.peso = 24;
        assert!(!f.progresso(5).pronto);
        f.criacao.disciplina = 90;
        assert!(f.progresso(5).pronto);
        f.digievoluir(5);
        assert_eq!(f.criacao.atributos, [1400, 1050, 150, 150, 150, 150]);
        assert_eq!(f.criacao.peso, 30);
        assert_eq!(f.progresso(12).horas, 0);
        assert_eq!(f.criacao.erros, 0);
    }

    #[test]
    fn crias_evoluem_na_virada_de_seis_e_vinte_e_quatro_horas() {
        for (ovo, cria, ramos) in [
            (1, 2, [3, 17]),
            (15, 16, [18, 57]),
            (29, 30, [31, 45]),
            (43, 44, [46, 4]),
        ] {
            let mut f = ficha(ovo);
            f.original = true;
            let vida = f.longevidade();
            let nivel = f.campanha.nivel_treinador();
            let atributos = f.criacao.atributos;
            f.criacao.estagio = 6 * 60 - 1;
            assert_eq!(f.natural(), None);
            f.criacao.estagio += 1;
            assert_eq!(f.natural(), Some(cria));
            f.digievoluir(cria);
            assert_eq!(f.criacao.atributos, atributos);
            assert_eq!(f.criacao.estagio, 0);
            f.criacao.estagio = 24 * 60 - 1;
            assert_eq!(f.natural(), None);
            f.criacao.estagio += 1;
            let novato = f.natural().unwrap();
            assert!(ramos.contains(&novato));
            f.digievoluir(novato);
            assert_eq!(f.longevidade(), vida);
            assert_eq!(f.campanha.nivel_treinador(), nivel);
        }
    }

    #[test]
    fn numemon_por_tempo_conserva_nivel_e_escala_atributos() {
        for id in [3, 17] {
            let mut f = ficha(id);
            f.original = true;
            f.criacao.atributos = [810, 600, 76, 61, 52, 55];
            f.criacao.peso = 49;
            f.criacao.estagio = 96 * 60 - 1;
            assert_eq!(f.natural(), None);
            f.criacao.estagio += 1;
            assert_eq!(f.natural(), Some(11));
            let nivel = f.campanha.nivel_treinador();
            let vida = f.longevidade();
            f.digievoluir(11);
            assert_eq!(f.criacao.atributos, [648, 480, 60, 48, 41, 44]);
            assert_eq!(f.campanha.nivel_treinador(), nivel);
            assert_eq!(f.longevidade(), vida);
            f.digievoluir(14);
            assert_eq!(f.longevidade(), vida + 96);
            assert_eq!(f.campanha.nivel_treinador(), (nivel + 1).min(10));
        }
    }

    #[test]
    fn chip_duplo_e_alimentos_do_ciclo() {
        let mut f = ficha(3);
        f.original = true;
        f.criacao.atributos = [800, 600, 80, 60, 70, 70];
        let vida = f.longevidade();
        f.ingerir(67);
        f.ingerir(70);
        assert_eq!(f.longevidade(), vida + 23);
        let atuais = (f.pv, f.pm);
        for id in 29..=31 {
            f.chip_dv(id).unwrap();
        }
        assert_eq!(f.criacao.atributos, [1800, 1600, 180, 160, 170, 170]);
        assert_eq!((f.pv, f.pm), atuais);
        assert_eq!(f.longevidade(), (vida + 23 - 72).max(0));
    }

    #[test]
    fn numemon_so_sem_outra_rota() {
        let mut f = ficha(3);
        f.criacao.estagio = 96 * 60;
        f.criacao.peso = 1;
        assert_eq!(f.formas_criacao(vec![5]), vec![5, 11]);
        f.criacao.peso = 30;
        f.criacao.disciplina = 90;
        assert_eq!(f.formas_criacao(vec![5]), vec![5]);
    }

    #[test]
    fn sono_por_estagio_e_especie() {
        for (id, inicio, fim) in [
            (1, 11, 12),
            (2, 15, 18),
            (3, 19, 4),
            (4, 22, 7),
            (38, 7, 16),
            (60, 10, 19),
        ] {
            let mut f = ficha(id);
            assert_eq!(f.horario_sono(), Some((inicio * 60, fim * 60)));
            f.minutos = (inicio * 60) as f32;
            assert!(f.sono());
            f.pv = 1;
            f.max = 800;
            f.pm = 0;
            f.repousar();
            assert_eq!(f.minutos, (fim * 60) as f32);
            assert_eq!(f.dia, if fim < inicio { 2 } else { 1 });
            assert!(!f.sono());
            assert!((561..=633).contains(&f.pv));
            assert!((420..=474).contains(&f.pm));
            assert_eq!(f.criacao.estagio, rotina(id).unwrap().sono * 60);
        }
    }

    #[test]
    fn pausa_breve_e_cansaco() {
        let mut f = ficha(3);
        f.max = 800;
        f.pv = 25;
        f.pm = 20;
        f.criacao.cansaco = 90;
        assert!(f.queixa().is_some());
        f.repousar();
        assert_eq!((f.minutos, f.pv, f.pm), (570., 325, 320));
        assert_eq!(f.criacao.cansaco, 80);
        assert_eq!(f.horario_sono(), Some((1140, 240)));
        f.minutos += 10.;
        f.tempo_criacao(10.);
        assert_eq!(f.horario_sono(), Some((1130, 240)));
    }

    #[test]
    fn fadiga_classica_pede_sono_na_hora_inteira_em_agumon_e_greymon() {
        for id in [3, 5] {
            let mut f = ficha(id);
            f.original = true;
            f.minutos = 1060.; // 17:40
            f.criacao.cansaco = 60;
            assert_eq!(f.horario_sono(), Some((1140, 240)));
            f.minutos += 10.;
            f.tempo_criacao(10.);
            assert_eq!(f.criacao.saude.antecipacao, 10);
            assert_eq!(f.horario_sono(), Some((1080, 240)));
            assert!(!f.sono());
            f.criacao.cansaco = 0;
            f = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
            f.preparar_criacao();
            f.minutos += 9.;
            f.tempo_criacao(9.);
            assert!(!f.sono());
            f.minutos += 1.;
            f.tempo_criacao(1.);
            assert!(f.sono());
            assert_eq!(f.criacao.saude.sono_perdido, 0);
            f.repousar();
            assert_eq!(f.minutos, 240.);
            assert_eq!(f.horario_sono(), Some((1140, 240)));
            assert_eq!(f.criacao.saude.antecipacao, 0);
        }
    }

    #[test]
    fn fadiga_classica_treino_pula_a_hora_e_o_campo_recalcula_o_sono() {
        for id in [3, 5] {
            let mut f = ficha(id);
            f.original = true;
            f.minutos = 1050.; // 17:30
            f.criacao.cansaco = 50;
            f.criacao.saude.acumulo = 165;
            f.treinar(1); // PV, custo de 10
            assert_eq!((f.minutos, f.criacao.cansaco), (1110., 60));
            assert_eq!(f.criacao.saude.acumulo, 165);
            assert_eq!(f.criacao.saude.antecipacao, 0);
            assert!(!f.sono());
            f.minutos += 9.;
            f.tempo_criacao(9.);
            assert!(!f.sono());
            f.minutos += 1.;
            assert_eq!(f.tempo_criacao(1.), Some("Estou com sono. Vamos dormir?"));
            assert!(f.sono());
            assert_eq!(f.criacao.saude.acumulo, 0);
            assert_eq!(f.criacao.saude.sono_perdido, 0);
            f.treinar(5);
            assert_eq!(f.criacao.saude.sono_perdido, 1);
            assert_eq!(f.criacao.saude.antecipacao, 10);
        }
    }

    #[test]
    fn fadiga_classica_preserva_passos_ate_evoluir() {
        let mut f = ficha(3);
        f.original = true;
        f.minutos = 540.;
        f.criacao.cansaco = 60;
        f.tempo_criacao(60.);
        assert_eq!(f.criacao.saude.antecipacao, 60);
        assert_eq!(f.horario_sono(), Some((1080, 240)));
        f.minutos += 10.;
        f.tempo_criacao(10.);
        assert_eq!(f.criacao.saude.antecipacao, 70);
        assert_eq!(f.horario_sono(), Some((1020, 240)));
        f.digievoluir(5);
        assert_eq!(f.criacao.cansaco, 0);
        assert_eq!(f.criacao.saude.antecipacao, 0);
        assert_eq!(f.horario_sono(), Some((1140, 240)));
    }

    #[test]
    fn lesao_dura_doze_horas_mesmo_ao_carregar() {
        let mut f = ficha(3);
        f.criacao.cansaco = 100;
        f.max = 800;
        f.pv = 1;
        f.lutar();
        assert!(f.ferido());
        f.minutos += 719.;
        f.tempo_criacao(719.);
        let mut g: Ficha = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
        g.preparar_criacao();
        assert!(g.ferido() && !g.doente());
        g.minutos += 1.;
        g.tempo_criacao(1.);
        assert!(g.doente() && !g.ferido());
        g.tempo_criacao(1440.);
        assert_eq!((g.pv, g.amigo, g.missao), (f.pv, f.amigo, f.missao));
        assert!(g.doente());
    }

    #[test]
    fn ignorar_sono_provoca_erro_e_doenca() {
        let mut f = ficha(3);
        f.minutos = 240.;
        f.tempo_criacao(540.);
        assert!(f.criacao.erros > 0);
        assert!(!f.doente());
        f.minutos = 1200.;
        f.tempo_criacao(60.);
        assert!(f.doente());
        assert!(f.queixa().unwrap().contains("remédio"));
    }
}

#[cfg(test)]
mod formas_especiais {
    use super::*;
    use crate::{
        jogo::{Jogo, Modo},
        original,
        som::Som,
    };
    use std::path::Path;

    fn ficha(id: u32) -> Ficha {
        let mut f = Ficha {
            original: true,
            amigo: id,
            ..Default::default()
        };
        f.preparar_criacao();
        f
    }

    fn dormir(id: u32, mapa: usize, resultado: i32) -> Ficha {
        let mut f = ficha(id);
        f.minutos = f.horario_sono().unwrap().0 as f32;
        assert!(f.sono());
        // Encontrar uma semente com a rolagem pretendida após o sono.
        for seed in 0..10_000 {
            f.criacao.sorte = seed;
            let mut referencia = f.clone();
            referencia.repousar();
            if referencia.criacao.sortear(100) == resultado {
                f.repousar_no_mapa(Some(mapa));
                return f;
            }
        }
        panic!("Sorteio ausente")
    }

    fn recarregar(f: &Ficha) -> Ficha {
        let mut novo: Ficha = serde_json::from_slice(&serde_json::to_vec(f).unwrap()).unwrap();
        novo.preparar_criacao();
        novo
    }

    #[test]
    fn quatro_infantis_mapa_e_limite_do_sorteio() {
        for id in [2, 16, 30, 44] {
            let f = dormir(id, 1, 49);
            assert_eq!(f.forma_especial(), Some(32));
            assert_eq!(recarregar(&f).forma_especial(), Some(32));
            assert_eq!(dormir(id, 1, 50).forma_especial(), None);
            assert_eq!(dormir(id, 0, 49).forma_especial(), None);
            let mut g = ficha(id);
            g.minutos = g.horario_sono().unwrap().1 as f32;
            assert!(!g.sono());
            g.repousar_no_mapa(Some(1));
            assert_eq!(g.forma_especial(), None);
        }
        assert_eq!(dormir(3, 1, 49).forma_especial(), None);
    }

    fn acidente(f: &mut Ficha) {
        f.criacao.prazo = 1;
        f.tempo_criacao(1.);
    }

    #[test]
    fn so_o_decimo_sexto_acidente_dispara_sukamon() {
        let mut f = ficha(3);
        f.criacao.erros = 200;
        for _ in 0..16 {
            f.criacao.prazo = 1;
            assert!(f.usar_banheiro());
        }
        assert_eq!(f.criacao.sujeira, 0);
        for _ in 0..15 {
            acidente(&mut f);
        }
        let mut f = recarregar(&f);
        assert_eq!(f.criacao.sujeira, 15);
        assert_eq!(f.forma_especial(), None);
        f.digievoluir(5);
        assert_eq!(f.criacao.sujeira, 15);
        acidente(&mut f);
        assert_eq!(recarregar(&f).forma_especial(), Some(39));
        f.original = false;
        assert_eq!(f.forma_especial(), None);
        f.original = true;
        f.digievoluir(39);
        for _ in 0..18 {
            acidente(&mut f);
        }
        assert_eq!(f.criacao.sujeira, 0);
        assert_eq!(f.forma_especial(), None);
    }

    #[test]
    fn dormir_com_pedido_aberto_e_migracao_sem_inferir_acidentes() {
        let mut f = ficha(3);
        f.minutos = f.horario_sono().unwrap().0 as f32;
        f.criacao.sujeira = 15;
        f.criacao.prazo = 1;
        f.repousar_no_mapa(Some(1));
        assert_eq!(f.criacao.sujeira, 16);
        assert_eq!(f.forma_especial(), None);
        f.minutos += 60.;
        assert_eq!(f.forma_especial(), Some(39));
        let mut v = serde_json::to_value(&f).unwrap();
        let c = v["criacao"].as_object_mut().unwrap();
        c.remove("sujeira");
        c.remove("kunemon_pendente");
        let antigo: Ficha = serde_json::from_value(v).unwrap();
        assert_eq!(antigo.forma_especial(), None);
    }

    #[test]
    fn respeita_acoes_e_registra_apenas_apos_a_animacao() {
        let mut s = Som::silencioso();
        let mundo = crate::paisagem::Mundo::novo(Path::new("sem-cenarios-de-teste"));
        for alvo in [32, 39] {
            let mut j = Jogo::novo(Path::new("recursos"), Default::default());
            j.pc.ativo = true;
            j.pc.posicao = Some((1, (150., 130.)));
            j.f = if alvo == 32 {
                dormir(2, 1, 49)
            } else {
                ficha(3)
            };
            j.preparar(true);
            j.f.criados = (1..=61).filter(|id| *id != alvo).collect();
            let nivel = j.f.campanha.nivel_treinador();
            if alvo == 39 {
                for _ in 0..16 {
                    acidente(&mut j.f);
                }
            }
            for modo in [Modo::Batalha, Modo::Conversa, Modo::Atlas] {
                j.modo = modo;
                j.pc.ciclo_protegido = modo == Modo::Atlas;
                original::atualizar(&mut j, Default::default(), 0.05, &mut s);
                assert!(j.modo == modo);
            }
            j.pc.ciclo_protegido = false;
            crate::higiene::iniciar(&mut j.pc, &j.f, crate::higiene::Uso::Campo);
            original::atualizar(&mut j, Default::default(), 0.05, &mut s);
            assert!(j.modo == Modo::Atlas);
            crate::higiene::atualizar(&mut j, 15., &mut s);
            original::atualizar(&mut j, Default::default(), 0.05, &mut s);
            assert!(j.modo == Modo::Evoluir);
            assert_eq!(j.formas, [alvo]);
            assert!(!j.f.criados.contains(&alvo));
            assert!(!j.f.campanha.flag(370));
            j.atualizar(Default::default(), 2.5, &mut s, &mundo);
            assert_eq!(j.f.amigo, alvo);
            j.preparar(false);
            assert_eq!(j.f.criados.iter().filter(|&&id| id == alvo).count(), 1);
            assert_eq!(j.f.forma_especial(), None);
            j.f.medalhas_de_campo();
            assert!(j.f.campanha.flag(370));
            assert_eq!(j.f.campanha.nivel_treinador(), nivel + 1);
            assert_eq!(j.f.medalhas_de_campo(), 0);
        }
    }
}
