//! Encontros adaptados de DG.SCN e MAPHEAD.SCN. O compilador preserva os
//! offsets de origem e os textos em inglês junto da versão em português.
//! O estado persistente guarda gatilhos e contadores, sem copiar o roteiro.
use crate::elenco::Npc;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[path = "balcao.rs"]
pub mod balcao;
#[path = "comercio.rs"]
pub mod comercio;
#[path="banca.rs"]
pub mod banca;
#[path = "tesouros.rs"]
pub mod tesouros;

#[derive(Clone, Debug, Deserialize)]
pub struct Linha {
    pub ator: u32,
    pub casa: bool,
    pub texto: String,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Campanha {
    flags: Vec<u16>,
    dialogos: Vec<(u16, u8)>,
    // O sorteio dos encontros raros ocorre na entrada, nunca por quadro.
    local: Option<usize>,
    // MAPHEAD escolhe o grupo na entrada. Recrutar durante a visita
    // não deve trocar o interlocutor pelos inimigos da próxima visita.
    #[serde(skip)]
    despedida: Option<(usize, Option<u32>)>,
    #[serde(skip)]
    pub grey: Option<CenaGrey>,
    #[serde(skip)]
    ninjamon: RoteiroNinjamon,
    #[serde(skip)]
    kokatorimon: VisitaKokatorimon,
    #[serde(skip)]
    visita_bosque: VisitaBosque,
    #[serde(skip)]
    visita_canion: VisitaCanion,
    #[serde(skip)]
    visita_fabrica: VisitaFabrica,
    #[serde(skip)]
    visita_leomon: VisitaLeomon,
    #[serde(skip)]
    etemon: VisitaEtemon,
    #[serde(skip)]
    garurumon: VisitaGarurumon,
    #[serde(skip)]
    frigimon: Option<(CenaFrigimon, u8)>,
    #[serde(skip)]
    skull: VisitaSkullGreymon,
    #[serde(skip)]
    visita_monte: VisitaMonte,
    #[serde(skip)]
    visita_final: VisitaFinal,
    #[serde(skip)]
    raro: VisitaRaro,
    #[serde(skip)]
    trajeto_raro: TrajetoRaro,
    #[serde(skip)]
    cena_verde: Option<(CenaVegiemon, u8)>,
    #[serde(skip)]
    afastar_broto: bool,
    #[serde(skip)]
    etemon_partiu: bool,
    #[serde(skip)]
    bakemon: Bakemon,
    sorte: u32,
    dia: u32,
    hora: u32,
    celula: u8,
    parceiro: u32,
    #[serde(skip)]
    coral_formado: bool,
    dia_luta: Option<u32>,
    embarque: Option<(usize, usize)>,
    falas: std::collections::VecDeque<(u32, String)>,
    amida: Amida,
    escavacao: Escavacao,
    #[serde(skip_serializing_if = "Option::is_none")]
    busca: Option<tesouros::Busca>,
    album: comercio::Album,
    // Capturas no lago e na praia. Campanha já usa serde(default) para cartões antigos.
    pub(crate) peixes_pescados: u32,
    #[serde(skip_serializing_if="std::collections::BTreeMap::is_empty")]
    recuperaveis: std::collections::BTreeMap<u8,u8>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) perdas: Option<(usize,usize)>,
    merito: u32,
    nevoa: Nevoa,
    pantano: Pantano,
    nivel: u8,
    copias: EstadoCopias,
    #[serde(skip_serializing_if="Option::is_none")]
    premio_curling: Option<u8>,
    #[serde(skip_serializing_if="Option::is_none")]
    inscricao: Option<torneio::Inscricao>,
    #[serde(skip_serializing_if="Option::is_none")]
    premio_copa: Option<u8>,
    #[serde(skip_serializing_if="Option::is_none")]
    lote_arena: Option<u8>,
    // Títulos, eliminações e número de duelos vencidos nos dois estádios.
    torneios: [u32; 3],
    #[serde(skip_serializing_if="Option::is_none")]
    chef: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plantao: Option<(usize, bool)>,
    #[serde(skip)]
    aula_ninjamon: AulaNinjamon,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Acao {
    Fala(String),
    Batalha,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Adversario {
    pub pv: i32,
    pub pm: i32,
    pub atq: i32,
    pub def: i32,
    pub vel: i32,
    pub int: i32,
    pub bits: i32,
    pub golpes: [usize; 4],
    pub pesos: [i32; 4],
}

#[derive(Clone, Copy, Deserialize)]
struct Posicao {
    area: usize,
    id: u32,
    p: (f32, f32),
    ang: f32,
}

#[derive(Deserialize)]
struct FalaEvento {
    ator: u32,
    texto: String,
    #[serde(rename = "final")]
    desfecho: bool,
}

#[derive(Deserialize)]
struct Encontro {
    #[serde(flatten)]
    ator: Posicao,
    nome: String,
    especie: u32,
    flag: u16,
    pontos: u32,
    exclusivo: bool,
    vitorias: u8,
    ficha: Option<Adversario>,
    falas: Vec<FalaEvento>,
    #[serde(default)]
    itens: Vec<u8>,
    pv_revanche: Option<i32>,
    fuga: Option<(f32, f32)>,
    #[serde(default)]
    cantos: Vec<(f32, f32)>,
}

#[derive(Deserialize)]
struct Noticia {
    especie: u32,
    flag: u16,
    textos: Vec<String>,
}

#[derive(Deserialize)]
struct PisoHorta {
    tanemon: Vec<(usize, usize)>,
    fruta: Vec<(usize, usize)>,
    pos: (f32, f32),
}

#[derive(Deserialize)]
struct Dados {
    abertura: Vec<Linha>,
    encontros: Vec<Encontro>,
    moradores: Vec<Posicao>,
    noticias: Vec<Noticia>,
    cidade: Vec<Posicao>,
    horta: PisoHorta,
    tiros: Vec<Zona>,
    clinica: Consultorio,
    tunel: Tunel,
    fabrica: Fabrica,
    canion: Canion,
    savana: Savana,
    bosque: Bosque,
    inverno: Inverno,
    curling: curling::Dados,
    lago: Lago,
    brinquedos: Brinquedos,
    mansao: Mansao,
    nanimon: Vec<Esconderijo>,
    monte: Monte,
    desfecho: Desfecho,
    balcao: balcao::Loja,
    tesouros: tesouros::Loja,
    comercio: comercio::Comercio,
    maquinas: Vec<crate::maquina::Maquina>,
}

/// Interações de TWNA03 aplicadas sobre o piso de TWNA01.
pub fn ponto_horta(col: usize, lin: usize) -> u8 {
    let h = &dados().horta;
    if h.tanemon.contains(&(col, lin)) {
        81
    } else if h.fruta.contains(&(col, lin)) {
        83
    } else {
        0
    }
}

fn dados() -> &'static Dados {
    static TAB: OnceLock<Dados> = OnceLock::new();
    TAB.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/campanha.json"))
            .expect("tabela de campanha embutida inválida")
    })
}
pub fn abertura() -> &'static [Linha] {
    &dados().abertura
}

fn encontro(area: usize, id: u32) -> Option<&'static Encontro> {
    dados()
        .encontros
        .iter()
        .find(|e| e.ator.area == area && e.ator.id == id)
}

// MIST06, evento 5 de DG.SCN. A primeira fala (344380) precede o
// combate (344414) e não pertence à fila de dez falas da vitória.
pub fn abertura_duelo(area: usize, id: u32) -> Option<&'static str> {
    if !matches!((area, id), (120, 139) | (72, 151)) {
        return None;
    }
    let fala = encontro(area, id)?.falas.first()?;
    (!fala.desfecho && fala.ator == id).then_some(fala.texto.as_str())
}

pub fn adversario(area: usize, id: u32) -> Option<Adversario> {
    if (area,id)==(139,109) {return Some(atores_pantano(139)[4].ficha)}
    if area == 225 { return chefe_final(id).map(|c| c.ficha); }
    if let Some(f)=ficha_copia(area,id){return Some(f)}
    if let Some(c) = chefe_monte(area).filter(|n| n.pos.id == id) {
        return Some(c.ficha);
    }
    if let Some(c) = chefe_mansao(area, id) {
        return Some(c.ficha);
    }
    // Somente o chefe das caixas é duelo de roteiro. Os guardas
    // podem chamar reforços depois da fala de abordagem.
    if (area, id) == (151, 70) {
        return guarda_brinquedo(area, id);
    }
    if let Some(b) = duelo_bosque(area, id) {
        return Some(b.ficha);
    }
    if (area, id) == (27, 158) {
        return Some(dados().tunel.duelo);
    }
    if (area, id) == (160, 161) {
        return encontro(159, 161)?.ficha;
    }
    encontro(area, id)?.ficha
}

impl Posicao {
    fn inserir(&self, npcs: &mut Vec<Npc>, combate: bool, ficha: Option<Adversario>) {
        // Há NPCs com o mesmo ATC na mesma área. Em eventos com diálogo,
        // o único interlocutor controlado aqui é a ocorrência certa no MAP.
        npcs.retain(|n| n.id != self.id);
        npcs.push(Npc {
            id: self.id,
            p: self.p,
            ang: self.ang,
            combate,
            pv: ficha.map_or(500, |f| f.pv),
            bits: ficha.map_or(0, |f| f.bits),
        });
    }
}

impl Campanha {
    pub(crate) fn alterar_nivel(&mut self, delta: i32) {
        self.nivel = i32::from(self.nivel_treinador()).saturating_add(delta).clamp(0, 10) as u8;
    }

    pub(crate) fn livre_para_berco(&self) -> bool {
        self.falas.is_empty() && self.embarque.is_none()
    }

    pub(crate) fn voltar_do_berco(&mut self) {
        // DOOA_REL 47A4..47F0. Os dois destinos usam a entrada 1.
        let casa = if self.flags.contains(&220) || self.flags.contains(&214)
            || self.prosperidade() >= 50 { 205 } else { 218 };
        self.embarque = Some((casa, 1));
    }

    pub fn parceiro(&mut self, id: u32) {
        self.parceiro = id
    }

    /// O embarque do evento MAYO05/51 só ocorre após a última caixa.
    pub fn travessia(&mut self) -> Option<(usize, usize)> {
        if self.falas.is_empty() {
            self.embarque.take()
        } else {
            None
        }
    }

    /// A célula é o código de evento da grade física do MAP, não um
    /// retângulo aproximado da tela. A campanha segue o calendário da ficha.
    pub fn campo(&mut self, area: usize, celula: u8, dia: u32) {
        let entrou = self.local != Some(area);
        self.entrar(area);
        self.celula = celula;
        self.dia = dia;
        if entrou && area == 32 && self.prazo_atalho() {
            self.marcar(126);
        }
        match (area, celula) {
            (3, _) if celula != 51 && self.etemon == VisitaEtemon::Afastar => {
                self.etemon = VisitaEtemon::Livre;
            }
            (9, _) if celula != 51 && self.ninjamon == RoteiroNinjamon::Afastar => {
                self.ninjamon = RoteiroNinjamon::Livre;
            }
            // O evento 53 de TROP00 reconhece a ponte pelo lado da selva.
            (11, 53) if self.marcar(185) => {
                self.falas.push_back((0, "Olha, uma ponte!".into()));
            }
            (73, 61..=64) => self.mudar(191 + (celula - 61) as u16, 0),
            // Ao recusar, o roteiro tira o treinador da faixa. Permitir
            // nova abordagem automática só quando ele retornar à célula.
            (82, _) if celula != 51 && self.etapa(187) == 1 => self.mudar(187, 0),
            _ => {}
        }
    }

    pub fn duelo_solo(&self, area: usize, id: u32) -> bool {
        // Apenas a revanche de Garurumon retira o treinador e os comandos.
        (area, id) == (95, 144) && self.flags.contains(&195) && !self.recrutou(22)
    }
    pub fn adversario(&self, area: usize, id: u32) -> Option<Adversario> {
        if (148..=150).contains(&area) {
            return guarda_brinquedo(area, id);
        }
        if matches!(area,116..=118|121|138|139) && !matches!(id,168|109) {
            if let Some(n)=atores_pantano(area).iter().find(|n|n.pos.id==id) {return Some(n.ficha)}
        }
        if let Some(n) = self.ficha_canion(area, id) {
            return Some(n);
        }
        let mut a = adversario(area, id)?;
        let Some(e) = encontro(area, id) else {
            return Some(a);
        };
        if self.duelo_solo(area, id) && self.ferido_garurumon() {
            a.pv = e.pv_revanche.unwrap_or(a.pv);
        }
        Some(a)
    }

    fn litoral(&self) -> bool {
        self.local == Some(5)
            && !self.recrutou(49)
            && ((15..=19).contains(&self.hora) || self.flags.contains(&185))
    }
    fn espera(&self) -> Option<u8> {
        if self.local != Some(73)
            || self.recrutou(45)
            || self.etapa(245) < 2
            || !(51..=54).contains(&self.celula)
        {
            return None;
        }
        let canto = self.celula - 51;
        (canto != self.etapa(112) && self.etapa(191 + canto as u16) == 0).then_some(canto)
    }
    pub fn maquina(&self) -> Option<crate::maquina::Maquina> {
        let id = self.local?;
        dados()
            .maquinas
            .iter()
            .find(|m| m.area == id && m.celula == self.celula)
            .copied()
    }
    pub fn ponto(&self) -> Option<&'static str> {
        if self.litoral() && self.celula == 51 {
            return Some(if self.flags.contains(&185) {
                "[X] Falar com Coelamon"
            } else {
                "[X] Chamar Coelamon    [C] Conversar"
            });
        }
        self.espera().map(|_| "[X] Esperar Biyomon    [C] Seguir")
    }
    fn trocar_canto(&mut self) {
        let atual = self.etapa(112);
        // STORE_RANDOM(3) com repetição até mudar de destino. Uma visita
        // com uma sequência de sorteios reproduzível mesmo após salvar.
        let novo = loop {
            self.sortear();
            let k = (self.sorte & 3) as u8;
            if k != atual {
                break k;
            }
        };
        self.mudar(112, novo);
    }
    fn embarcar(&mut self, segunda: bool) -> Option<String> {
        let e = encontro(5, 49)?;
        if self.flags.contains(&185) {
            self.concluir(e);
            self.falas.push_front((0, "A ponte foi consertada!".into()));
            return self.proxima_fala().map(|(_, s)| s);
        }
        let primeira = self.marcar(96);
        let resposta = if primeira {
            if segunda {
                "Agora que você mencionou..."
            } else {
                "Sim, procuramos por toda parte!"
            }
        } else {
            "Coelamon!"
        };
        let falas = if primeira {
            if segunda {
                &[12, 13, 14, 16, 17, 18][..]
            } else {
                &[11, 13, 14, 16, 17, 18][..]
            }
        } else {
            &[15, 16, 17, 18][..]
        };
        self.enfileirar(e, falas);
        self.embarque = Some((12, 4));
        Some(resposta.into())
    }
    fn enfileirar(&mut self, e: &Encontro, indices: &[usize]) {
        self.falas.extend(
            indices
                .iter()
                .filter_map(|&i| e.falas.get(i))
                .map(|f| (f.ator, f.texto.clone())),
        );
    }
    pub fn agir_no_ponto(&mut self, segunda: bool) -> Option<String> {
        if self.litoral() && self.celula == 51 {
            return self.embarcar(segunda);
        }
        let canto = self.espera()?;
        self.mudar(191 + canto as u16, 1);
        if segunda {
            return Some("É melhor seguir.".into());
        }
        self.trocar_canto();
        if self.etapa(112) == canto {
            self.concluir(encontro(73, 163)?);
            self.despedida = Some((73, Some(163)));
        } else {
            self.falas
                .push_back((0, "Ele foi para o lugar errado!".into()))
        }
        Some("Muito bem, espante Biyomon!".into())
    }
    pub fn revanche_patamon(&self) -> bool {
        matches!(self.etapa(231), 1 | 2) && self.local == Some(72)
    }
    pub fn derrota_patamon(&mut self) {
        self.mudar(231, 0);
    }
    fn greymon_armado(&self) -> bool {
        self.local == Some(204) && self.flags.contains(&87) && !self.flags.contains(&205)
    }

    pub(crate) fn iniciar_greymon(&mut self, celula: u8) -> bool {
        if celula != 57 || !self.greymon_armado() || self.grey.is_some()
            || !self.falas.is_empty() || self.despedida.is_some()
        {
            return false;
        }
        let Some(e) = encontro(204, 129).filter(|e| e.falas.len() >= 12 && e.ficha.is_some())
        else { return false };
        self.flags.retain(|&f| f != 87); // 478000
        self.mudar(205, 0); // descartar etapa antiga do NPC de campo
        self.grey = Some(CenaGrey::nova());
        self.enfileirar(e, &[0, 1, 2, 3, 4, 5, 6, 7]);
        true
    }

    // Ao concluir a corrida após a fala 7, antes de j.desafiar.
    pub(crate) fn inimigo_greymon(&mut self) -> Option<Npc> {
        let cena = self.grey.as_mut()?;
        if self.local != Some(204) || cena.duelo || cena.fala != 7
            || !self.falas.is_empty() || self.despedida.is_some()
        {
            return None;
        }
        let e = encontro(204, 129)?;
        let ficha = e.ficha?;
        cena.duelo = true;
        Some(Npc {
            id: e.ator.id, p: e.ator.p, ang: e.ator.ang, combate: true,
            pv: ficha.pv, bits: ficha.bits,
        })
    }

    // Só no Atlas, depois do retorno antecipado de j.luta.is_some().
    pub(crate) fn retorno_greymon(&mut self) {
        if self.grey.as_ref().is_some_and(|g| g.duelo) {
            // Fuga ou derrota. A vitória já teria trocado o estado.
            // 87 segue apagada até nova visita a Jijimon.
            self.grey = None;
        }
    }

    pub fn proxima_fala(&mut self) -> Option<(u32, String)> {
        let fala = self.falas.pop_front();
        self.continuar_bosque(fala.is_some());
        self.continuar_canion(fala.is_some());
        self.continuar_fabrica(fala.is_some());
        self.continuar_ninjamon(fala.is_some());
        self.continuar_kokatorimon(fala.is_some());
        self.continuar_leomon(fala.is_some());
        self.continuar_etemon(fala.is_some());
        self.continuar_garurumon(fala.is_some());
        self.continuar_raro(fala.is_some());
        if let Some(cena) = self.grey.as_mut() {
            if fala.is_some() {
                let ultima: u8 = if matches!(self.despedida, Some((204, _))) { 11 } else { 7 };
                cena.fala = ultima.saturating_sub(self.falas.len() as u8);
            }
        }
        if fala.is_none() && self.despedida == Some((204, Some(129))) {
            self.grey = None;
            self.despedida = None; // fila interrompida sem o anúncio
        }
        // O tratamento normal de despedida já remove 129 ao exibir 255.
        // DG.SCN 479114–479122 só efetiva o crédito ao FECHAR 255.
        if fala.is_none() && self.despedida == Some((204, None)) {
            self.despedida = None;
            self.grey = None;
            self.marcar(87);
            self.marcar(205); // +2 por moradores(), sem somar manualmente
        }
        self.continuar_bakemon(fala.as_ref().map(|x| x.0));
        self.continuar_aula_ninjamon(fala.is_some());
        if fala.is_none() {
            self.fechar_obra();
        }
        // GIAS04 e BETL04 usam planos específicos até o fim da conversa.
        // O mirante continua bloqueando os rivais até a próxima visita.
        // GIAS03 203894 remove o ator antes do anúncio. Só 203964/68
        // efetivam a entrada na cidade. Os encontros voltam na próxima visita.
        if fala.is_none() && self.despedida == Some((72, None)) {
            self.marcar(231);
        }
        // BETL03 299806 e BETL04 303864. O último texto precede o crédito.
        if fala.is_none() && self.despedida == Some((107,None)) {
            self.marcar(219);
        }
        if fala.is_none() && self.despedida == Some((108, None)) {
            self.marcar(251);
        }
        // FRZL15 689260 retira Penguinmon antes do anúncio de 689274.
        // Só ao fechar o aviso o roteiro executa 689338 e 689342.
        if fala.is_none() && self.despedida == Some((134, None)) {
            self.marcar(257);
        }
        // TUNN08 114672. A vitória mantém Meramon até a fala de despedida.
        // A cidade só recebe os dois pontos quando o anúncio for fechado.
        if fala.is_none() && self.despedida == Some((31, None)) {
            self.marcar(209);
        }
        if fala.is_none() && matches!(self.despedida, Some((31 | 32 | 73 | 107 | 108 | 134, _))) {
            self.despedida = None;
        }
        // A narração de GIAS04 em 207710 ainda antecede duas falas de
        // Biyomon. Só o anúncio de 207974 ocorre depois da saída do ator.
        if let Some((_, Some(ator))) = self.despedida {
            if fala.is_none() || (matches!(fala, Some((255, _)))
                && !self.falas.iter().any(|(id, _)| *id == ator)) {
                self.despedida = self.despedida.map(|(area, _)| (area, None));
            }
        }
        fala
    }
    pub fn interlocutor_presente(&self) -> bool {
        // O laço principal só refaz o fundo da conversa quando este valor
        // muda. Em DGHA02 isso ocorre tanto no erro quanto no anúncio.
        matches!(self.despedida, Some((_, Some(_)))) || matches!(self.fala_bakemon(), Some(0..=7))
    }
    pub fn elenco_despedida(&self, area: usize, npcs: &mut Vec<Npc>) {
        let Some((local, ator)) = self.despedida else { return };
        if area == 204 && local == 204 {
            npcs.retain(|n| matches!(n.id, 44 | 164 | 147 | 146));
            if let Some(e) = ator.and_then(|id| encontro(area, id)) {
                e.ator.inserir(npcs, false, e.ficha);
            }
            return;
        }
        if area != local { return; }
        if matches!(area,107|108) {
            // Mesmo modelo em três posições. Só o primeiro deixa a academia.
            if ator.is_none() {
                let alvo=&dados().lago.atores[if area==107 {0}else{3}];
                npcs.retain(|n|n.id!=alvo.id || n.p!=alvo.p);
            }
            return;
        }
        if area == 134 {
            // Mojyamon continua disponível na praia.
            if ator.is_none() { npcs.retain(|n| n.id != 57); }
            return;
        }
        npcs.clear();
        // A posição de Biyomon depende do canto escolhido, não do MAP inicial.
        if area == 73 { return; }
        if area == 32 {
            if ator.is_some() {
                Posicao{area,id:158,p:(132.379,97.861),ang:-std::f32::consts::FRAC_PI_2}.inserir(npcs,false,None);
            }
            return;
        }
        if let Some(e) = ator.and_then(|id| encontro(area, id)) {
            e.ator.inserir(npcs, false, None);
        }
    }
    #[cfg(test)]
    pub fn trocou_no_leste(&self) -> bool {
        self.flags.contains(&8)
    }
    pub(crate) fn flag(&self, numero: u16) -> bool {
        self.flags.contains(&numero)
    }
    fn marcar(&mut self, flag: u16) -> bool {
        if self.flags.contains(&flag) {
            return false;
        }
        self.flags.push(flag);
        true
    }
    /// Flag do brinde de Tokomon. Chamar ao entregar a pilha de itens.
    pub fn kit_tokomon(&mut self) -> bool {
        self.marcar(56)
    }
    fn moradores(&self) -> impl Iterator<Item = &'static Encontro> + '_ {
        dados()
            .encontros
            .iter()
            .filter(|e| self.flags.contains(&e.flag))
    }
    pub fn prosperidade(&self) -> u32 {
        self.moradores().map(|e| e.pontos).sum()
    }
    pub fn recrutou(&self, id: u32) -> bool {
        self.moradores().any(|e| e.ator.id == id || e.especie == id)
    }
    // DG.SCN 163/52. A reforma também antecede o final da campanha.
    pub fn casa_reformada(&self)->bool {
        self.flags.contains(&220) || self.flags.contains(&214)
            || self.prosperidade()>=50 || self.finalizou()
    }
    pub fn variante_vila(&self)->Option<usize>{
        let horta=if self.flags.contains(&225) {2} else if self.flags.contains(&246){1}else{0};
        let i=horta+3*usize::from(self.flags.contains(&221))+6*usize::from(self.casa_reformada());
        (self.flags.contains(&203) || i>0 || self.flags.contains(&238)).then_some(i)
    }
    pub fn cidade(&self) -> Vec<u32> {
        self.moradores().map(|e| e.especie).collect()
    }
    pub fn objetivo(&self) -> &'static str {
        if !self.recrutou(3) {
            "Explore a Floresta Nativa, nos arredores da cidade."
        } else if !self.recrutou(46) {
            "Fale com Palmon na clareira da floresta."
        } else if !self.recrutou(32) {
            "Procure Kunemon na árvore e leve comida."
        } else if !self.recrutou(4) {
            "Procure Betamon na selva tropical."
        } else if !self.recrutou(36) {
            "Atravesse os três corredores na Floresta Amida, na Selva Tropical."
        } else if !self.flags.contains(&53) {
            "Visite Centarumon na clínica, a sudoeste da praça."
        } else if !self.recrutou(33) {
            "Leve um item de cura para Unimon no Monte Panorama."
        } else if !self.recrutou(17) {
            "Explore a mata de neblina em busca de Gabumon."
        } else {
            "Reúna os Digimon da ilha na Cidade Arquivo."
        }
    }

    fn etapa(&self, flag: u16) -> u8 {
        self.dialogos
            .iter()
            .find(|x| x.0 == flag)
            .map_or(0, |x| x.1)
    }
    fn mudar(&mut self, flag: u16, etapa: u8) {
        self.dialogos.retain(|x| x.0 != flag);
        if etapa != 0 {
            self.dialogos.push((flag, etapa))
        }
    }
    fn entrar(&mut self, area: usize) {
        if self.local == Some(area) {
            return;
        }
        self.coral_formado=false;
        // As revanches de Patamon fazem parte da mesma sequência. As
        // respostas de Bakemon e desafios pendentes também são locais.
        for flag in [
            144, 187, 97, 313, 228, 208, 189, 242, 338, 140, 230, 231, 237, 213, 255, 227, 245,
            258, 112, 191, 192, 193, 194, 205, 222,
        ] {
            self.mudar(flag, 0)
        }
        if self.local == Some(17) || area == 17 {
            self.amida = Amida::default();
        }
        self.celula = 0;
        self.grey = None;
        self.sair_ninjamon();
        self.sair_kokatorimon();
        if self.fala_vademon().is_some() || self.visita_bosque.proxima_vademon.is_some() {
            self.falas.clear();
        }
        self.visita_bosque = VisitaBosque::default();
        self.entrar_leomon(area);
        self.sair_etemon();
        self.sair_garurumon();
        self.frigimon = None;
        self.skull = VisitaSkullGreymon::default();
        self.deixar_raro();
        self.sair_vegiemon();
        if area == 85 {
            self.flags.retain(|&flag| flag != 97);
        }
        self.chegada_monte(area);
        self.chegada_final();
        self.chegada_copias(area);
        self.entrar_fabrica(area);
        self.inicio_canion(area);
        if area==145 {self.flags.retain(|&v| v!=116);}
        self.porta_sorteada(area);
        self.despedida = None;
        self.bakemon = Bakemon::Livre;
        self.local = Some(area);
        self.interromper_aula_ninjamon();
        self.plantao = None;
        self.chef = None;
        self.sortear();
        self.rotas_nevoa(area);
        if area==139 {
            self.pantano.otamamon=self.sorte%3==0 && !self.flags.contains(&309);
        }
        if area==235 {
            self.mudar(122, u8::from(self.recrutou(27) && self.sorte % 8 == 0));
        }
    }
    #[cfg(test)]
    pub(crate) fn semente_ensaio(&mut self, semente:u32) {
        assert_ne!(semente,0);
        self.sorte=semente;
    }
    fn sortear(&mut self) {
        if self.sorte == 0 {
            self.sorte = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |t| t.subsec_nanos().max(1));
        }
        self.sorte ^= self.sorte << 13;
        self.sorte ^= self.sorte >> 17;
        self.sorte ^= self.sorte << 5;
    }
    pub fn povoar_hora(&mut self, area: usize, hora: u32, npcs: &mut Vec<Npc>) {
        self.entrar(area);
        self.hora = hora % 24;
        self.chegada_kokatorimon(area);
        if area == 209 {
            self.cacadores(npcs);
        }
        if area == 112 {
            // TRAI00.MAP 209076 e 209166. MAPHEAD testa os dois
            // moradores independentemente. Preservar o resto do elenco.
            for (id, flag, p, ang) in [
                (141, 219, (299.603, 167.042), -0.98206),
                (169, 251, (599.352, 155.787), 0.17591),
            ] {
                npcs.retain(|n| n.id != id);
                if self.flags.contains(&flag) {
                    Posicao { area, id, p, ang }.inserir(npcs, false, None);
                }
            }
        }
        if area==211 && self.recrutou(3) {
            // ROOM02, atendente do balcão (MAP, índice 0).
            Posicao{area,id:3,p:(321.684,218.391),ang:-1.22739}.inserir(npcs,false,None);
        }
        if area == 213 {
            npcs.retain(|n| n.id != 156);
            if self.recrutou(36) {
                dados().clinica.ator.inserir(npcs, false, None);
            }
        }
        for m in dados().moradores.iter().filter(|m| m.area == area) {
            m.inserir(npcs, false, None)
        }
        if area == 204 && (self.recrutou(46) || self.recrutou(25)) {
            npcs.retain(|n| !matches!(n.id, 44 | 164 | 147));
            if self.recrutou(46) && (7..19).contains(&self.hora) {
                let pos = Posicao {
                    area,
                    id: 44,
                    p: dados().horta.pos,
                    ang: 0.,
                };
                pos.inserir(npcs, false, None);
            }
        }
        for m in dados()
            .cidade
            .iter()
            .filter(|m| m.area == area && self.recrutou(m.id))
        {
            // A primeira passagem da praça em MAPHEAD inclui os encontros
            // pendentes. Elecmon só aparece à noite. O mapa tem três vagas.
            match m.id {
                164 if self.recrutou(25) => continue,
                140 if (7..19).contains(&(hora % 24)) => continue,
                157 if self.flags.contains(&77) => continue,
                152 if self.flags.contains(&79) => continue,
                140 if self.flags.contains(&80) => continue,
                _ => {}
            }
            if area != 180 || npcs.len() < 3 {
                m.inserir(npcs, false, None)
            }
        }
        self.elenco_fabrica(area, npcs);
        self.equipe_tunel(area, npcs);
        self.elenco_canion(area, npcs);
        if area == 9 && self.ninjamon == RoteiroNinjamon::Despediu {
            // MAPHEAD só escolhe o vendedor ou o grupo de campo na próxima entrada.
            npcs.retain(|n| !matches!(n.id, 86 | 96 | 162));
        } else {
            self.elenco_savana(area, npcs);
        }
        self.elenco_bosque(area, npcs);
        self.elenco_gelo(area, npcs);
        self.elenco_curling(area, npcs);
        torneio::povoar(area, npcs);
        self.salao(area, npcs);
        self.elenco_lago(area, npcs);
        self.elenco_brinquedos(area, npcs);
        self.elenco_mansao(area, npcs);
        self.comerciantes(area, npcs);
        self.elenco_nanimon(area, npcs);
        self.elenco_monte(area, npcs);
        self.elenco_final(area, npcs);
        if let Some(cena) = CenaRaro::do_mapa(area) {
            self.elenco_raro(cena, npcs);
            return;
        }
        if area == 95 {
            self.elenco_garurumon(npcs);
            return;
        }
        for e in dados().encontros.iter().filter(|e| e.ator.area == area) {
            if matches!(
                e.especie,
                6 | 7 | 8 | 10 | 11 | 12 | 14 | 19 | 51 | 20 | 23 | 24 | 26 | 28 | 34 | 52 | 53 | 54 | 56
            ) {
                continue;
            }
            npcs.retain(|n| n.id != e.ator.id);
            if e.especie == 40 {
                e.ator.inserir(npcs, false, None);
                continue;
            }
            if e.especie == 41 && (self.computador() != 159
                || self.fala_fabrica() == Some((CenaFabrica::Restaurado, 7))) {
                continue;
            }
            if self.flags.contains(&e.flag) {
                continue;
            }
            match e.especie {
                21 if area == 129 => continue, // GCAN10 carrega 143, mas só o mostra depois da fala 2.
                42 => continue, // Etemon entra de cima só na emboscada da árvore.
                48 if !self.flag(196) || self.fala_leomon() == Some((CenaLeomon::Convite, 15)) => continue,
                35 if !self.flags.contains(&181) || !self.flags.contains(&182) => continue,
                9 if !self.rocha_removida() => continue,
                38 if !self.recrutou(9) => continue,
                36 => continue, // A posição depende da porta de Amida.
                33 if !self.flags.contains(&53) => continue,
                25 if self.etapa(225) != 1 => continue,
                50 => continue, // MAPHEAD escolhe a patrulha uma única vez na entrada.
                5 => continue, // Greymon só vem pelo evento 57
                58 => continue, // MAYO08A só mostra o ator pelo roteiro da célula 51.
                49 if !self.litoral() || self.celula != 51 => continue,
                _ => {}
            }
            // O bloco MAPHEAD desses encontros salta sobre os inimigos
            // de dia/noite. Quando o morador parte, o elenco comum retorna.
            if e.exclusivo {
                npcs.clear()
            }
            let mut pos = e.ator;
            if area==32 && e.especie==38 && self.atalho_aberto() {
                pos.p=(132.379,97.861);
                pos.ang=-std::f32::consts::FRAC_PI_2;
            }
            if e.especie == 45 {
                pos.p = match self.etapa(245) {
                    0 => pos.p,
                    1 => e.fuga.unwrap_or(pos.p),
                    _ => e
                        .cantos
                        .get(self.etapa(112) as usize)
                        .copied()
                        .unwrap_or(pos.p),
                }
            }
            pos.inserir(
                npcs,
                matches!(e.especie, 3 | 17),
                self.adversario(area, pos.id),
            )
        }
        if area == 35 { self.elenco_cemiterio(npcs); }
        self.elenco_copias(area,npcs);
        self.elenco_banca(area,npcs);
        self.elenco_expresso(area,npcs);
        self.elenco_pantano(area,npcs);
        if area == 204 { self.escultor_kokatorimon(npcs); }
        if area == 204 && (self.greymon_armado() || self.grey.is_some()) {
            // MAPHEAD 9366 preserva a horta e Whamon.
            npcs.retain(|n| matches!(n.id, 44 | 164 | 147 | 146));
        }
    }
    /// Aplicar só ao oferecer comida. O inventário debita uma unidade se true.
    pub fn alimentar(&mut self, area: usize, id: u32) -> bool {
        if (area, id) != (1, 152) || self.recrutou(id) || self.etapa(232) != 0 {
            return false;
        }
        self.mudar(232, 1);
        true
    }
    fn concluir(&mut self, e: &Encontro) -> String {
        self.marcar(e.flag);
        self.mudar(e.flag, 0);
        self.falas.extend(
            e.falas
                .iter()
                .filter(|f| f.desfecho)
                .map(|f| (f.ator, f.texto.clone())),
        );
        format!(
            "{} entrou para a cidade!  +{} de prosperidade",
            e.nome, e.pontos
        )
    }
    fn aceitar(&mut self, e: &Encontro) -> Acao {
        self.concluir(e);
        Acao::Fala(self.proxima_fala().map(|(_, s)| s).unwrap_or_default())
    }
    pub fn interagir(&mut self, area: usize, id: u32) -> Option<Acao> {
        self.responder(area, id, false)
    }
    /// Em caixas de escolha, X corresponde à primeira opção e C à segunda.
    pub fn responder(&mut self, area: usize, id: u32, segunda: bool) -> Option<Acao> {
        use Acao::{Batalha, Fala};
        if matches!(area, 49 | 67 | 146) || (area,id)==(134,57) {
            return None;
        }
        if matches!((area, id), (25, 154) | (127, 155) | (129, 143) | (142, 146)) {
            return None;
        }
        if matches!(
            (area, id),
            (31, 133) | (32, 158) | (157, 160) | (159 | 160, 161) | (220, 135)
        ) {
            return None;
        }
        match (area,id) {
            (218 | 205,117)=>{
                if !self.recrutou(3) {
                    return Some(Fala("Explore a Floresta Nativa, logo nos arredores da cidade.".into()))
                }
                // DG.SCN 210/51 primeiro desvia os bebês e novatos para o
                // boletim 221/5. Somente depois confere a prosperidade.
                if self.prosperidade()>=15 && !self.recrutou(5) &&
                    !matches!(self.parceiro,0..=4|15..=18|29..=32|43..=46) {
                    self.marcar(87);
                }
                if let Some(txt) = self.anunciar_monte() {return Some(Fala(txt));}
                for n in &dados().noticias {
                    if self.recrutou(n.especie) && self.marcar(n.flag){
                        self.falas.extend(n.textos.iter().skip(1).map(|s|(117,s.clone())));
                        return Some(Fala(n.textos[0].clone()))
                    }
                }
                if self.prosperidade()==100 {
                    if self.nivel<10 && self.marcar(216) {
                        self.nivel+=1;
                        self.marcar(375);
                        self.falas.push_back((255,"Seu nível de treinador subiu! Você ganhou a medalha Cidade próspera.".into()));
                    }
                    return Some(Fala("A prosperidade da cidade chegou a 100. Está fantástica! Não tenho mais nada a acrescentar.".into()));
                }
                if self.flags.contains(&354) && !self.flags.contains(&50) {
                    return Some(Fala(format!("A prosperidade da cidade está em {}. A entrada do Monte Infinito fica atrás da cachoeira ao norte.",self.prosperidade())))
                }
                return Some(Fala(format!("A prosperidade da cidade está em {}. {}",self.prosperidade(),self.objetivo())))
            },
            // DG.SCN 108/6 e 108/7. Os aparelhos já estão reformados
            // desde o recrutamento. Ouvir o morador não reaplica o bônus.
            (112, 141 | 169) if self.recrutou(id) => {
                self.falas.push_back((id, "Melhorei os aparelhos. Treine bastante!".into()));
                return Some(Fala("Passei pela cidade, mas lá é urbano demais para mim. Vim para cá.".into()));
            }
            (218,1)=>return Some(Fala("Converse com Tsunomon e Yuramon sempre que puder.".into())),
            (218,30)=>return Some(Fala("Os Digimon têm horários diferentes. Se não encontrar um deles, tente vir em outra hora do dia.".into())),
            (204,168)=>return self.conversa_escultor(),
            (204,43)=>return Some(Fala("A Floresta Nativa cerca a cidade. O campo de treino fica a oeste. A selva tropical fica a leste, do outro lado do rio.".into())),
            (180,172) if self.recrutou(54)=>{
                self.falas.push_back((172, PRACA_MONTE[1].into()));
                return Some(Fala(PRACA_MONTE[0].into()));
            }
            (180,16)=>{
                let txt=if self.flags.contains(&185) {
                    "Você viu a ponte do leste consertada? Trabalhamos muito!"
                }else{
                    "Estamos consertando a ponte. Dizem que um Digimon raro aparece na costa ao sul no fim da tarde."
                };
                return Some(Fala(txt.into()))
            },
            (180,157)=>{
                self.marcar(77);
                self.falas.push_back((0,"Ainda não consigo entender o que ele diz.".into()));
                return Some(Fala("Bakke. Bah Kkea.".into()))
            }
            (180,152)=>{
                self.marcar(79);
                return Some(Fala("Hummm. Vi umas plantas deliciosas, então resolvi comer.".into()))
            }
            (180,140)=>{
                self.marcar(80);
                return Some(Fala("O que achou? Acendi a luz. Está claro o bastante?".into()))
            }
            (180,128)=>return Some(Fala("Ah, que frescor! É tão agradável.".into())),
            _=>{}
        }
        let e = encontro(area, id)?;
        if self.flags.contains(&e.flag) {
            return None;
        }
        let k = self.etapa(e.flag);
        let fala = match e.especie {
            // O evento da célula 51 verifica o broto, a fruta e a escolha.
            6 | 7 | 8 | 12 | 20 | 23 | 25 | 28 | 36 | 33 | 42 | 48 | 52 | 53 | 54 | 56 => return None,
            5 | 50 | 58 => return None,
            22 => return None, // Conversa e as duas lutas em roteiro_garurumon.rs.
            49 => return self.agir_no_ponto(segunda).map(Fala),
            45 if k == 0 => {
                self.mudar(e.flag, 1);
                self.mudar(112, 1);
                self.falas.push_back((163, "De jeito nenhum!".into()));
                self.falas.push_back((0, "Espere!".into()));
                "Quem é?"
            }
            45 => {
                self.mudar(e.flag, 2);
                self.trocar_canto();
                self.falas.push_back((163, "Tchau!".into()));
                self.falas
                    .push_back((0, "Assim vamos ficar andando em círculos.".into()));
                self.falas
                    .push_back((0, "Talvez seja melhor esperar aqui.".into()));
                "Aqui estou de novo."
            }
            46 if k < 3 => {
                self.mudar(e.flag, k + 1);
                ["...", "Uma flor.", "Eu sou uma flor."][k as usize]
            }
            32 if k == 0 => "Estou com fome...   [C] Oferecer carne",
            18 if k < 2 => {
                self.mudar(e.flag, k + 1);
                [
                    "Ha, ha! Se encostar em mim, vai levar um choque!",
                    "Você não quer ficar aqui?",
                ][k as usize]
            }
            37 => return self.avancar_bakemon(segunda),
            13 | 27 | 55 => return None, // Convites de roteiro_raro.rs.
            31 if k > 0 && segunda => {
                self.mudar(e.flag, 0);
                e.falas.get(13)?.texto.as_str()
            }
            _ if e.vitorias == 0 => return Some(self.aceitar(e)),
            _ => return Some(Batalha),
        };
        Some(Fala(fala.into()))
    }
    /// Uma vitória comum ou uma espécie idêntica em outra área não conta.
    pub fn vitoria(&mut self, area: usize, id: u32) -> Option<String> {
        if (area,id)==(139,109) {return self.vitoria_otamamon()}
        if area == 225 { return self.vitoria_final(id); }
        if id==115 {return self.vitoria_copia(area,id);}
        if chefe_monte(area).is_some_and(|n| n.pos.id == id) {
            return self.vitoria_monte(area,id);
        }
        if let Some(b) = duelo_bosque(area, id) {
            return self.vitoria_bosque(b);
        }
        match (area, id) {
            (25, 154) => return None,
            (68, 90) | (221, 148) => return self.vitoria_mansao(area, id),
            (40, 3) => return self.vitoria_guarda(),
            (129, 143) => return self.vitoria_ninho(),
            _ => {}
        }
        if matches!((area, id), (27, 158) | (31, 133)) {
            return self.vitoria_tunel(area, id);
        }
        if matches!((area, id), (159 | 160, 161) | (220, 135)) {
            return self.vitoria_fabrica(area, id);
        }
        let e = encontro(area, id)?;
        if e.especie == 31 && matches!(self.despedida, Some((72, _))) { return None; }
        let k = self.etapa(e.flag);
        if self.flags.contains(&e.flag) || e.vitorias == 0 {
            return None;
        }
        match e.especie {
            42 => return self.vitoria_etemon(e),
            5 if self.local != Some(204) || !self.grey.as_ref().is_some_and(|g| g.duelo) => return None,
            5 => {
                self.grey = Some(CenaGrey::vitoria());
                self.despedida = Some((204, Some(129)));
                self.enfileirar(e, &[8, 9, 10, 11]);
                return Some("Greymon quer conversar.".into());
            }
            50 => return self.vitoria_kokatorimon(e),
            58 => return self.vitoria_ninjamon(e),
            22 => return self.vitoria_garurumon(e),
            46 if k < 3 => return None,
            13 | 27 | 55 => return self.vitoria_raro(area, id),
            32 if k == 0 => return None,
            31 if k + 1 < e.vitorias => {
                let pergunta = &e.falas.get(if k == 0 { 1 } else { 3 })?.texto;
                self.mudar(e.flag, k + 1);
                return Some(format!("{pergunta}  [X] Sim  [C] Não"));
            }
            31 => {
                self.mudar(e.flag, 0);
                self.despedida = Some((72, Some(id)));
                self.enfileirar(e, &[5, 6, 7, 8, 9, 10, 11, 12]);
                return Some(e.falas.get(5)?.texto.clone());
            }
            _ => {}
        }
        if matches!((area, id), (109, 3) | (2, 164) | (1, 152) | (120, 139)) {
            self.despedida = Some((area, Some(id)));
        }
        Some(self.concluir(e))
    }
}

include!("horta.rs");
include!("bakemon.rs");
include!("amida.rs");
include!("tunel.rs");
include!("greymon.rs");
include!("roteiro_ninjamon.rs");
include!("roteiro_kokatorimon.rs");
include!("fatorial.rs");
include!("canion.rs");
include!("travessia_canion.rs");
include!("shellmon.rs");
include!("whamon.rs");
include!("ogremon.rs");
include!("palco_fabrica.rs");
include!("palco_ninjamon.rs");
include!("fumaca_ninjamon.rs");
include!("palco_guardas.rs");
include!("palco_giromon.rs");
include!("savana.rs");
include!("roteiro_etemon.rs");
include!("controle_etemon.rs");
include!("palco_etemon.rs");
include!("palco_leomon.rs");
include!("palco_kokatorimon.rs");
include!("leomon_resgate.rs");
include!("leomon_convite.rs");
include!("leomon_pedra.rs");
include!("patamon.rs");
include!("bosque.rs");
include!("roteiro_vademon.rs");
include!("palco_vademon.rs");
include!("roteiro_garurumon.rs");
include!("palco_garurumon.rs");
include!("roteiro_raro.rs");
include!("patrulha_raro.rs");
include!("palco_raro.rs");
include!("roteiro_vegiemon.rs");
include!("palco_vegiemon.rs");
include!("inverno.rs");
include!("palco_mojyamon.rs");
include!("roteiro_frigimon.rs");
include!("palco_frigimon.rs");
include!("arquivista-angemon.rs");
include!("loja_ninjamon.rs");
#[path="medalhas_campo.rs"]
mod medalhas_campo;
#[path="curling.rs"]
pub mod curling;
#[path="restaurante.rs"]
pub mod restaurante;
#[path="vitrola.rs"]
pub mod vitrola;
#[path="torneio.rs"]
pub mod torneio;
#[path="expresso.rs"]
pub mod expresso;
include!("lago.rs");
include!("besouros.rs");
include!("tyrannomon.rs");
include!("nevoa.rs");
include!("pantano.rs");
include!("brinquedos.rs");
include!("palco_fantasia.rs");
include!("roteiro_fantasia.rs");
include!("palco_tinmon.rs");
include!("roteiro_tinmon.rs");
include!("mansao.rs");
include!("roteiro_skullgreymon.rs");
include!("palco_skullgreymon.rs");
include!("nanimon.rs");
include!("monte.rs");
include!("roteiro_monte.rs");
include!("palco_monte.rs");
include!("desfecho.rs");
include!("filmes.rs");
include!("roteiro_desfecho.rs");
include!("palco_desfecho.rs");
include!("copias.rs");

#[cfg(test)]
mod testes {
    use super::{Acao::*, *};
    use crate::{
        colisao::{andar, distancia, separacao},
        elenco::Elenco,
        ilha::{Area, Ilha},
    };
    use std::{
        collections::{HashSet, VecDeque},
        path::Path,
    };

    fn restaurar(c: &Campanha) -> Campanha {
        serde_json::from_slice(&serde_json::to_vec(c).unwrap()).unwrap()
    }

    // Conferir cada recompensa nos marcos do disco, inclusive os
    // recrutamentos que dão os mesmos pontos por caminhos alternativos.
    fn pontos_implementados() -> u32 {
        let d: serde_json::Value =
            serde_json::from_str(include_str!("../recursos/dados/campanha.json")).unwrap();
        let mut usados = HashSet::new();
        let mut total = 0;
        for e in &dados().encontros {
            let (i, m) = d["marcos"]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
                .find(|(_, m)| m["flags"].as_array().unwrap().iter().any(|f| *f == e.flag))
                .unwrap();
            assert!(usados.insert(e.flag), "Recompensa repetida para {}", e.nome);
            let flags = m["flags"].as_array().unwrap();
            if flags[0] == e.flag {
                let soma: u32 = flags.iter().map(|f| {
                    dados().encontros.iter().find(|n| *f == n.flag)
                        .unwrap_or_else(|| panic!("Marco {} incompleto", i + 1)).pontos
                }).sum();
                assert_eq!(soma, m["pontos"].as_u64().unwrap() as u32);
            }
            total += e.pontos;
        }
        total
    }
    #[test]
    fn roteiro_e_prosperidade() {
        assert_eq!(pontos_implementados(), 100);
        let d: serde_json::Value =
            serde_json::from_str(include_str!("../recursos/dados/campanha.json")).unwrap();
        let marcos = d["marcos"].as_array().unwrap();
        assert_eq!(marcos.len(), 48);
        assert_eq!(
            marcos
                .iter()
                .map(|m| m["pontos"].as_u64().unwrap())
                .sum::<u64>(),
            100
        );
        assert_eq!(
            d["inicial"]["kit"],
            serde_json::json!([[0, 3], [38, 3], [4, 3], [11, 1], [13, 2], [14, 1]])
        );
        let a = abertura();
        assert_eq!(a.len(), 62);
        assert!(a[..31].iter().all(|l| !l.casa));
        assert!(a[31..].iter().all(|l| l.casa));
        assert_eq!((a[0].ator, a[1].ator, a[2].ator), (117, 29, 0));
        assert!(a[16].texto.contains("{jogador}"));
        assert_eq!(
            a.iter().filter(|l| l.texto.contains("{parceiro}")).count(),
            3
        );
        let mut c: Campanha = serde_json::from_str("{}").unwrap();
        assert!(c.kit_tokomon());
        assert!(!restaurar(&c).kit_tokomon());
        assert_eq!(c.prosperidade(), 0);
        assert!(c.vitoria(1, 3).is_none());
        assert!(c.vitoria(109, 3).is_some());
        assert_eq!(c.prosperidade(), 1);
        assert!(restaurar(&c).vitoria(109, 3).is_none());
        assert_eq!(adversario(109, 3).unwrap().pv, 400);
        assert_eq!(adversario(120, 139).unwrap().pv, 2000);
        assert_eq!(adversario(2, 164).unwrap().golpes, [37, 32, 20, 98]);
    }

    #[test]
    fn conversas_fome_e_revanches() {
        let mut c = Campanha::default();
        for _ in 0..3 {
            assert!(c.vitoria(2, 164).is_none());
            assert!(matches!(c.interagir(2, 164), Some(Fala(_))));
            c = restaurar(&c);
        }
        assert_eq!(c.interagir(2, 164), Some(Batalha));
        assert!(c.vitoria(2, 164).is_some());
        assert!(c.recrutou(46) && c.recrutou(164));
        assert!(c.interagir(2, 164).is_none());
        assert!(c.vitoria(1, 152).is_none());
        assert!(matches!(c.interagir(1, 152), Some(Fala(_))));
        assert!(!c.alimentar(2, 152));
        assert!(c.alimentar(1, 152));
        assert!(!c.alimentar(1, 152));
        assert_eq!(c.interagir(1, 152), Some(Batalha));
        assert!(c.vitoria(1, 152).is_some());
        assert!(!c.alimentar(1, 152));
        // Concluir a fila de Palmon e Kunemon antes de mudar de mapa.
        while c.proxima_fala().is_some() {}
        c.povoar_hora(72, 8, &mut vec![]);
        for i in 1..=3 {
            let mut ns = vec![];
            c.povoar_hora(72, 8, &mut ns);
            assert_eq!(ns.len(), 1);
            assert_eq!(c.interagir(72, 151), Some(Batalha));
            assert!(c.vitoria(72, 151).is_some());
            assert!(!c.recrutou(31));
            if i == 3 {
                for id in [151, 0, 151, 0, 151, 0, 151, 255] {
                    assert_eq!(c.proxima_fala().unwrap().0, id);
                    assert_eq!(c.interlocutor_presente(), id != 255);
                    assert!(!c.recrutou(31));
                }
                assert!(c.proxima_fala().is_none());
            }
            c = restaurar(&c);
            assert_eq!(c.recrutou(31), i == 3);
        }
        for i in 1..=3 {
            assert!(matches!(c.interagir(71, 140), Some(Fala(_))));
            assert_eq!(c.recrutou(18), i == 3);
        }
        assert_eq!(c.prosperidade(), 4);
    }

    #[test]
    fn escolhas_hora_e_sorteio() {
        let mut c = Campanha::default();
        c.entrar(35);
        for _ in 0..7 { c.interagir(35,157).unwrap(); }
        c.interagir(35,157).unwrap();
        assert!(!c.recrutou(37));
        assert!(c.proxima_fala().is_none());
        c.entrar(34);
        c.entrar(35);
        for _ in 0..7 { c.interagir(35,157).unwrap(); }
        c.responder(35,157,true).unwrap();
        while c.proxima_fala().is_some() {}
        assert!(c.recrutou(37));
        for hora in 0..24 {
            let mut ns = vec![];
            c.entrar(116); // Cada horário corresponde a uma nova entrada em MIST03.
            c.povoar_hora(117, hora, &mut ns);
            assert_eq!(ns.iter().any(|n| n.id == 168), (4..=6).contains(&hora));
        }
        for (a, id) in [(19, 137), (12, 173), (153, 149)] {
            for k in 0..100 {
                c.entrar(0); // O sorteio vale para uma única visita.
                c.entrar(a);
                c.sorte = k;
                let mut ns = vec![];
                c.povoar_hora(a, 13, &mut ns);
                assert_eq!(ns.iter().any(|n| n.id == id), k <= 2);
                assert_eq!(c.sorte, k);
            }
        }
    }

    /// A malha da caminhada já projeta o piso em perspectiva. Fazer uma
    /// busca com passos de 5×4 px, interpolados pelo mesmo resolvedor da
    /// caminhada, e excluir os pontos onde X acionaria uma porta antes do NPC.
    fn acessivel(a: &Area, ns: &[Npc], alvo: Npc) -> bool {
        acessivel_desde(a, ns, alvo, a.inicio())
    }

    pub(super) fn acessivel_desde(a: &Area, ns: &[Npc], alvo: Npc, inicio: (f32, f32)) -> bool {
        let raio = (separacao(0, alvo.id) + 21.).max(48.);
        percorre(a, ns, inicio, |p| {
            let d = distancia(p, alvo.p);
            d < raio
                && d >= separacao(0, alvo.id)
                && ns.iter().all(|n| distancia(p, n.p) >= d)
                && a.saida(p.0, p.1).is_none()
                && (a.id != 204 || crate::portas::perto(p).is_none())
                && a.saidas.iter().all(|s| (s.x - p.0).hypot(s.y - p.1) >= 36.)
        })
    }
    fn percorre(
        a: &Area,
        ns: &[Npc],
        inicio: (f32, f32),
        fim: impl Fn((f32, f32)) -> bool,
    ) -> bool {
        caminho(ns, inicio, |x, y| a.livre(x, y), fim)
    }
    fn caminho(
        ns: &[Npc],
        inicio: (f32, f32),
        piso: impl Fn(f32, f32) -> bool + Copy,
        fim: impl Fn((f32, f32)) -> bool,
    ) -> bool {
        assert!(piso(inicio.0, inicio.1));
        let obs: Vec<_> = ns.iter().map(|n| (n.id, n.p)).collect();
        let (x0, y0) = andar(inicio, (0., 0.), &obs, piso);
        let mut fila = VecDeque::from([(0i32, 0i32)]);
        let mut vistos = HashSet::from([(0i32, 0i32)]);
        while let Some((i, j)) = fila.pop_front() {
            let p = (x0 + i as f32 * 5., y0 + j as f32 * 4.);
            if fim(p) {
                return true;
            }
            for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let b = (i + di, j + dj);
                if vistos.contains(&b) {
                    continue;
                }
                let v = (di as f32 * 5., dj as f32 * 4.);
                let q = (p.0 + v.0, p.1 + v.1);
                if piso(q.0, q.1) && distancia(andar(p, v, &obs, piso), q) < 0.01 {
                    fila.push_back(b);
                    vistos.insert(b);
                }
            }
        }
        false
    }

    fn continuar(c: &mut Campanha) {
        while let Some((_, texto)) = c.proxima_fala() {
            assert!(!texto.is_empty() && !texto.contains('{'), "{texto}");
        }
    }
    fn presentes(c: &mut Campanha, a: usize, dia: u32, h: u32, cel: u8) -> Vec<Npc> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut ns = Elenco::novo(&dir).em(a, h);
        c.campo(a, cel, dia);
        c.povoar_hora(a, h, &mut ns);
        ns
    }
    #[test]
    fn grupo_do_mirante_so_reaparece_na_proxima_visita() {
        let mut c = Campanha::default();
        let mut ns = presentes(&mut c, 120, 2, 10, 0);
        assert_eq!(ns.len(), 1);
        assert_eq!(ns[0].id, 139);
        assert!(c.vitoria(120,139).is_some());
        assert!(c.recrutou(17));
        // O elenco da visita não é uma condição persistente do cartão.
        assert!(restaurar(&c).despedida.is_none());
        assert!(c.interlocutor_presente());
        for _ in 0..8 {
            assert_ne!(c.proxima_fala().unwrap().0,255);
            c.elenco_despedida(120,&mut ns);
            assert_eq!(ns.len(),1);
            assert_eq!(ns[0].id,139);
            assert!(!ns[0].combate);
        }
        assert_eq!(c.proxima_fala().unwrap().0,255);
        c.elenco_despedida(120,&mut ns);
        assert!(ns.is_empty());
        continuar(&mut c);
        let mut ns=presentes(&mut c,120,2,10,0);
        c.elenco_despedida(120,&mut ns);
        assert!(ns.is_empty());
        c.campo(115,0,2);
        let mut ns=presentes(&mut c,120,2,10,0);
        c.elenco_despedida(120,&mut ns);
        assert!(!ns.is_empty() && ns.iter().all(|n| n.id!=139));
        assert!(c.vitoria(120,139).is_none());
    }

    fn desafio_garurumon(c: &mut Campanha) {
        assert!(c.convidar_garurumon());
        while c.mais_falas() {
            assert!(c.proxima_fala().is_some());
        }
        assert_eq!(c.aceitar_garurumon().unwrap().id, 144);
        assert!(c.vitoria(95,144).is_some());
        while c.mais_falas() {
            assert!(c.proxima_fala().is_some());
        }
        assert!(matches!(c.fala_garurumon(), Some(6 | 16)));
        c.fechar_garurumon();
        assert!(c.proxima_fala().is_none());
    }
    fn alcanca_celula(ilha: &Ilha, area: usize, ns: &[Npc], cel: u8) {
        let a = ilha.area(area).unwrap();
        assert!(
            percorre(a, ns, a.inicio(), |p| a.celula(p.0, p.1) == cel),
            "Sem caminho até {} / evento {cel}",
            a.codigo
        );
    }
    #[test]
    fn banco_e_cume_alcancaveis_pelo_piso(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha=Ilha::nova(&dir);
        let mut c=Campanha::default();
        c.marcar(203);
        let v=ilha.area(204).unwrap();
        assert!(percorre(v,&[],v.spawn(2).unwrap(),|p|v.celula(p.0,p.1)==113));
        assert!(v.livre(226.,415.));
        let b=ilha.area(211).unwrap();
        assert!(percorre(b,&[],b.spawn(0).unwrap(),|p|b.celula(p.0,p.1)==81));
        let a=ilha.area(225).unwrap();
        for chefe in [116,174] {
            let mut ns=Vec::new();
            c.povoar_hora(225,8,&mut ns);
            assert_eq!(ns.iter().map(|n|n.id).collect::<Vec<_>>(),[chefe]);
            assert!(percorre(a,&ns,a.spawn(0).unwrap(),|p|a.celula(p.0,p.1)==51));
            c.marcar(50);
        }
        c.marcar(256);
        let mut ns=Vec::new();
        c.povoar_hora(225,8,&mut ns);
        assert!(ns.is_empty());
    }
    #[test]
    fn evento_final_nao_duplica_recompensas() {
        let mut c=Campanha::default();
        assert!(c.vitoria(225,115).is_none());
        assert!(c.vitoria(225,174).is_none());
        c.entrar(225);
        c.mudar(50,2);
        assert!(c.vitoria(225,174).is_none());
        assert_eq!(c.prosperidade(),0);
        assert!(c.vitoria(225,115).is_some());
        assert_eq!(c.prosperidade(),0);
        assert!(c.vitoria(225,115).is_none());
        assert!(c.travessia().is_none());
        c.creditar_desfecho(CenaDesfecho::Machinedramon);
        assert_eq!(c.prosperidade(),7);
        assert_eq!(c.travessia(),Some((236,0)));
        let mut c=restaurar(&c);
        c.nivel=10;
        assert!(c.volta_final());
        assert_eq!(c.nivel_treinador(),10);
        assert_eq!(c.album.qtd(65),1);
        assert!(c.medalha_final());
        let mut c=restaurar(&c);
        assert!(!c.volta_final());
        assert_eq!(c.album.qtd(65),1);
        assert_eq!(c.prosperidade(),7);
    }
    #[test]
    fn monte_condicoes_e_passagens() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let elenco = Elenco::novo(&dir);
        let mut c = Campanha::default();
        c.parceiro(9);
        for f in [203,205] {c.marcar(f);}
        for e in &dados().encontros {
            if e.flag!=254 && c.prosperidade()+e.pontos<=49 {c.marcar(e.flag);}
        }
        assert_eq!(c.prosperidade(),49);
        assert!(c.anunciar_monte().is_none());
        let flag=dados().encontros.iter().find(|e| e.pontos==1 && !c.flags.contains(&e.flag)).unwrap().flag;
        c.marcar(flag);
        c.parceiro(3);
        assert!(c.anunciar_monte().is_none());
        c.parceiro(9);
        assert!(c.anunciar_monte().is_some());
        let cidade=ilha.area(204).unwrap();
        c.marcar(88);
        let mut ns=elenco.em(204,9);
        c.povoar_hora(204,9,&mut ns);
        assert!(percorre(cidade,&ns,cidade.spawn(2).unwrap(),|p| c.passagem_monte(cidade.grade(p.0,p.1))), "cachoeira");
        let (x,y)=volta_monte();
        assert!(cidade.livre(x,y));
        for (id,k,g) in [(166,0,51),(167,1,52),(210,0,51),(212,0,51),(219,0,51),(247,0,53),(247,0,51),(248,1,51),(249,0,51),(253,0,51),(254,0,53),(254,0,51),(222,0,53),(222,0,52)] {
            let a=ilha.area(id).unwrap();
            if matches!((id,g),(247,51)|(222,52)) {
                // A iteração anterior alcançou a faixa 53. Vencer o duelo
                // deve remover o guarda obrigatório antes de tentar o portal.
                let chefe=chefe_monte(id).unwrap();
                c.visita_monte.duelo=true;
                c.mudar(flag_monte(id),3);
                assert!(c.vitoria(id,chefe.pos.id).is_some());
                assert!(c.vitoria(id,chefe.pos.id).is_none());
                assert!(!c.flag(flag_monte(id)));
                c.fechar_guarda(id);
                assert_eq!(c.prosperidade(),50);
            }
            let mut ns=elenco.em(id,8);
            c.povoar_hora(id,8,&mut ns);
            let origem = a.spawn(k).unwrap();
            while !percorre(a, &ns, origem, |p| a.celula(p.0, p.1)==g) {
                // Um guarda em um corredor é removido só se houver caminho
                // para abordá-lo. NPCs de diálogo não podem ser descartados.
                let i = ns.iter().position(|n| n.combate && acessivel_desde(a,&ns,*n,origem))
                    .unwrap_or_else(||panic!("piso {id}/{g} desde {origem:?}, NPCs {ns:?}"));
                eprintln!("piso {id}/{g} exige abrir caminho por {:?}", ns[i]);
                ns.remove(i);
            }
        }
        let (x,y)=recuo_monte();
        assert!(ilha.area(254).unwrap().livre(x,y));
    }

    #[test]
    fn nanimon_locais_e_ordens() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let elenco = Elenco::novo(&dir);
        let mut c = Campanha::default();
        for n in &dados().nanimon {
            let a = n.ator.area;
            let mut ns = elenco.em(a, 12);
            c.povoar_hora(a, 12, &mut ns);
            assert!(ns.iter().all(|m| m.id != 171));
            assert!(c.interagir(a, 171).is_none());
            for &f in &n.exige { c.marcar(f); }
            c.povoar_hora(a, 12, &mut ns);
            assert_eq!(ns.iter().filter(|m| m.id == 171).count(), 1);
            let npc = ns.iter().find(|m| m.id == 171).unwrap();
            assert!(!npc.combate && acessivel(ilha.area(a).unwrap(), &ns, *npc), "mapa {a}");
        }
        // Cada local pode ser o primeiro ou o último. Salvar entre visitas.
        let p = c.prosperidade();
        for i in 0..5 {
            let mut v = c.clone();
            for j in 0..5 {
                let a = dados().nanimon[(i+j)%5].ator.area;
                v.entrar(a);
                assert_eq!(v.concluir_fuga(a), match j {0=>Some(20),4=>Some(30),_=>None});
                v = restaurar(&v);
                assert!(v.concluir_fuga(a).is_none());
                assert!(v.esconderijo(a).is_none());
                assert_eq!(v.prosperidade(), p + u32::from(j == 4));
                assert_eq!(v.recrutou(53), j == 4);
            }
        }
    }

    #[test]
    fn mansao_portas_objetos_e_piso() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let e = Elenco::novo(&dir);
        let mut c = Campanha::default();
        for &(id, k, d, n, _) in &dados().mansao.portas {
            let a = ilha.area(id).unwrap();
            let b = ilha.area(d).unwrap();
            assert!(
                b.spawn(n).is_some(),
                "{} / {k} -> {} / {n}",
                a.codigo,
                b.codigo
            );
            alcanca_celula(&ilha, id, &e.em(id, 9), k);
        }
        for (id, k) in [
            (51, 51),
            (55, 81),
            (56, 83),
            (57, 120),
            (64, 81),
            (66, 110),
            (68, 51),
            (68, 111),
            (221, 51),
        ] {
            alcanca_celula(&ilha, id, &e.em(id, 9), k);
        }
        for b in &dados().mansao.baus {
            let a = ilha.area(b.area).unwrap();
            assert!(
                percorre(a, &[], a.inicio(), |p| distancia(p, b.p) < 44.),
                "Baú {} em {}",
                b.flag,
                a.codigo
            );
        }
        for (id, n) in [(66, 0), (67, 0)] {
            let a = ilha.area(id).unwrap();
            let mut ns = e.em(id, 9);
            c.povoar_hora(id, 9, &mut ns);
            assert!(
                acessivel_desde(
                    a,
                    &ns,
                    *ns.iter().find(|n| n.id == 177).unwrap(),
                    a.spawn(n).unwrap()
                ),
                "Myotismon em {id}"
            );
        }
        let a = ilha.area(35).unwrap();
        assert!(percorre(
            a,
            &e.em(35, 9),
            a.spawn(0).unwrap(),
            |p| distancia(p, dados().mansao.bife) < 44.
        ));
    }
    #[test]
    fn mansao_trajetos_desde_o_cemiterio() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let elenco = Elenco::novo(&dir);
        let mut c = Campanha::default();
        for (area, entrada, evento, destino) in [
            (35, 1, 51, 52),
            (52, 0, 83, 57),
            (57, 2, 82, 56),
            (56, 0, 81, 54),
            (54, 1, 82, 55),
            (55, 0, 81, 0),
            (55, 0, 82, 52),
            (57, 2, 81, 58),
            (58, 0, 111, 51),
            (51, 0, 51, 63),
            (63, 2, 82, 53),
            (53, 2, 83, 63),
            (63, 0, 81, 62),
            (62, 0, 82, 66),
            (66, 0, 110, 62),
            (62, 1, 81, 63),
            (63, 1, 82, 53),
            (53, 2, 113, 52),
            (52, 6, 58, 35),
            (52, 0, 81, 60),
            (60, 0, 82, 68),
            (68, 0, 51, 0),
            (68, 0, 111, 67),
            (67, 0, 111, 221),
            (221, 0, 51, 0),
            (221, 0, 110, 67),
            (67, 1, 110, 68),
            (68, 1, 110, 60),
            (60, 1, 81, 52),
        ] {
            let a = ilha.area(area).unwrap();
            let p = a.spawn(entrada).unwrap();
            let ns = elenco.em(area, 9);
            let fixa = a.saidas.iter().find(|s| s.gatilho == evento);
            if destino != 0 {
                assert_eq!(
                    passagem_mansao(area, evento)
                        .map(|v| v.0)
                        .or_else(|| fixa.map(|s| s.destino)),
                    Some(destino),
                    "porta {area} / {evento}"
                );
            }
            assert!(
                percorre(a, &ns, p, |q| a.celula(q.0, q.1) == evento
                    || fixa.is_some_and(|s| (q.0 - s.x).hypot(q.1 - s.y) < 16.)),
                "trajeto {area} / {entrada} -> {evento}"
            );
        }
        let a = ilha.area(67).unwrap();
        let mut ns = vec![];
        c.povoar_hora(67, 9, &mut ns);
        assert!(acessivel_desde(
            a,
            &ns,
            *ns.iter().find(|n| n.id == 177).unwrap(),
            a.spawn(1).unwrap()
        ));
    }
    #[test]
    fn mansao_travas_e_recompensa_persistem() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = crate::jogo::Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.bolsa = crate::bolsa::vazia();
        j.f.comida = 0;
        j.f.ordem_itens.clear();
        assert!(j.f.campanha.porta_mansao(52, 84, &j.f).is_none());
        assert!(j.f.campanha.porta_mansao(52, 81, &j.f).is_none());
        for i in 0..10 {
            assert!(crate::bolsa::receber(&mut j.f, i, 1));
        }
        let mut s=crate::som::Som::silencioso();
        let concluir = |j:&mut crate::jogo::Jogo,s:&mut crate::som::Som| {
            for _ in 0..40 {
                if j.f.campanha.fala_skullgreymon().is_none() || j.modo==crate::jogo::Modo::Bolsa{return;}
                assert!(animar_skullgreymon(j,crate::janela::Teclas{novas:crate::janela::OK,..Default::default()},1.,s));
            }
            panic!("Não encerrou a conversa da chave");
        };
        j.f.campanha.campo(55,81,1);
        assert!(cena_mansao(&mut j, 55, 81, true));
        concluir(&mut j,&mut s);
        assert_eq!(j.modo,crate::jogo::Modo::Bolsa);
        assert!(terminar_chave(&mut j,None));
        assert!(!j.f.campanha.flag(110));
        assert!(crate::bolsa::mudar(&mut j.f, 0, -1));
        assert!(cena_mansao(&mut j, 55, 81, true));
        concluir(&mut j,&mut s);
        assert!(j.f.campanha.flag(110));
        j.f.campanha.campo(52,84,1);
        assert!(cena_mansao(&mut j, 52, 84, true));
        concluir(&mut j,&mut s);
        assert_eq!(j.f.campanha.travessia(),Some((55,1)));
        assert!(crate::bolsa::mudar(&mut j.f, 119, -1));
        let mut c = restaurar(&j.f.campanha);
        assert_eq!(c.porta_mansao(52, 84, &j.f), Some((55, 1)));
        assert_eq!(c.porta_mansao(55, 82, &j.f), Some((52, 4)));
        assert!(c.porta_mansao(52, 85, &j.f).is_none());
        assert!(c.porta_mansao(53, 83, &j.f).is_none());
        assert!(c.vitoria(221, 148).is_none());
        let mut itens = vec![];
        for b in &dados().mansao.baus {
            c.baus_canion(b.area, &mut itens);
            let q = itens
                .iter()
                .find(|q| q.pos == b.p && q.area == b.area)
                .unwrap();
            c.abrir_bau(q);
        }
        itens.clear();
        for b in &dados().mansao.baus {
            restaurar(&c).baus_canion(b.area, &mut itens);
        }
        assert!(itens.is_empty());
    }
    #[test]
    fn greymon_e_ninjamon_respeitam_gatilhos() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        let sem = presentes(&mut c, 9, 2, 16, 51);
        assert!(!sem.iter().any(|n| n.id == 175));
        assert_eq!(c.interagir(9, 175), None);
        c.marcar(213);
        let antes = presentes(&mut c, 9, 2, 16, 0);
        assert!(!antes.iter().any(|n| n.id == 175));
        alcanca_celula(&ilha, 9, &antes, 51);
        let ns = presentes(&mut c, 9, 2, 16, 51);
        assert!(!ns.iter().any(|n| n.id == 175));
        assert!(c.iniciar_ninjamon(51));
        for i in 0..=4 {
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_ninjamon(), Some(i));
        }
        let ninja = c.desafiar_ninjamon(false).unwrap();
        assert!(c.vitoria(9, ninja.id).is_some());
        continuar(&mut c);
        assert_eq!(c.prosperidade(), 5);
        assert!(c.recrutou(58));
        c.campo(218, 0, 2);
        c.parceiro(5);
        for f in [203, 217, 246, 232, 204, 218, 231, 250] {
            c.marcar(f);
        }
        assert_eq!(c.prosperidade(), 14);
        c.interagir(218, 117);
        continuar(&mut c);
        assert!(!c.flags.contains(&87));
        c.marcar(239);
        assert_eq!(c.prosperidade(), 15);
        c.parceiro(3);
        c.interagir(218, 117);
        continuar(&mut c);
        assert!(!c.flags.contains(&87));
        c.parceiro(5);
        c.interagir(218, 117);
        continuar(&mut c);
        assert!(c.flags.contains(&87));
        let ns = presentes(&mut c, 204, 2, 16, 0);
        assert!(!ns.iter().any(|n| n.id == 129));
        assert!(c.interagir(204, 129).is_none());
        let base = ilha.area(204).unwrap();
        for i in 168..=179 {
            let v = ilha.area(i).unwrap();
            let p = v.spawn(2).unwrap();
            assert_ne!(base.celula(p.0, p.1), 57);
            assert_eq!(v.celula(p.0, p.1) == 57, i >= 174, "{}", v.codigo);
            assert!(caminho(&ns, p,
                |x, y| crate::passeio::piso_vila(base, Some(v), (x, y)),
                |q| v.celula(q.0, q.1) == 57), "{}", v.codigo);
        }
        let mut c = restaurar(&c);
        assert!(!c.iniciar_greymon(0));
        assert!(c.iniciar_greymon(57));
        assert!(!c.flags.contains(&87));
        assert!(!c.iniciar_greymon(57));
        let e = encontro(204, 129).unwrap();
        for i in 0..8 {
            let f = &e.falas[i];
            assert_eq!(c.proxima_fala(), Some((f.ator, f.texto.clone())));
            assert_eq!(c.grey.as_ref().unwrap().fala as usize, i);
            if i < 7 { assert!(c.inimigo_greymon().is_none()); }
            assert!(c.vitoria(204, 129).is_none());
        }
        let n = c.inimigo_greymon().unwrap();
        assert!(c.inimigo_greymon().is_none());
        assert_eq!((n.id, n.pv, n.bits), (129, 4800, 2900));
        let mut perdeu = c.clone();
        perdeu.retorno_greymon();
        assert!(perdeu.grey.is_none());
        assert!(perdeu.vitoria(204, 129).is_none());
        assert!(!perdeu.iniciar_greymon(57));
        assert!(!perdeu.flags.contains(&87) && !perdeu.recrutou(5));
        perdeu.campo(218, 0, 2);
        perdeu.interagir(218, 117).unwrap();
        continuar(&mut perdeu);
        perdeu.campo(204, 0, 2);
        assert!(perdeu.iniciar_greymon(57));

        assert!(c.vitoria(204, 129).is_some());
        assert!(c.vitoria(204, 129).is_none());
        c.retorno_greymon();
        for i in 8..12 {
            let f = &e.falas[i];
            assert_eq!(c.proxima_fala(), Some((f.ator, f.texto.clone())));
            assert_eq!(c.grey.as_ref().unwrap().fala as usize, i);
            let mut turma = ns.clone();
            c.elenco_despedida(204, &mut turma);
            assert_eq!(turma.iter().any(|n| n.id == 129), i < 11);
            assert!(!c.flags.contains(&87) && !c.recrutou(5));
            assert_eq!(c.prosperidade(), 15);
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.proxima_fala().is_none());
        assert!(c.flags.contains(&87) && c.recrutou(5));
        assert!(c.grey.is_none());
        assert!(!c.flags.contains(&577));
        assert!(!c.iniciar_greymon(57));
        assert_eq!(c.prosperidade(), 17);
        assert!(!presentes(&mut c, 204, 2, 16, 0).iter().any(|n| n.id == 129));
    }
    #[test]
    fn garurumon_em_dias_diferentes() {
        let mut c = Campanha::default();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let ns = presentes(&mut c, 95, 8, 10, 0);
        assert_eq!(ns.len(), 1);
        assert!(acessivel(ilha.area(95).unwrap(), &ns, ns[0]));
        assert!(!c.duelo_solo(95, 144));
        assert_eq!(c.adversario(95, 144).unwrap().pv, 4200);
        desafio_garurumon(&mut c);
        assert!(!c.recrutou(22));
        assert_eq!(c.interagir(95, 144), None);
        for (dia, h) in [(8, 16), (8, 18), (9, 14)] {
            c.campo(94, 0, dia);
            assert!(!presentes(&mut c, 95, dia, h, 0).iter().any(|n| n.id == 144));
            assert!(c.vitoria(95, 144).is_none());
        }
        for (h, pv) in [(15, 2100), (16, 2100), (17, 4200), (23, 4200)] {
            let mut volta = restaurar(&c);
            let ns = presentes(&mut volta, 95, 9, h, 0);
            assert_eq!(ns.len(), 1);
            assert_eq!(ns[0].pv, pv);
            assert!(volta.duelo_solo(95, 144));
            assert_eq!(volta.adversario(95, 144).unwrap().pv, pv);
            desafio_garurumon(&mut volta);
            assert!(volta.recrutou(22));
            assert_eq!(volta.prosperidade(), 2);
        }
    }
    #[test]
    fn coelamon_margem_ponte_e_retorno() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        for segunda in [false, true] {
            let mut c = Campanha::default();
            let ns = presentes(&mut c, 5, 3, 14, 0);
            alcanca_celula(&ilha, 5, &ns, 51);
            for h in 0..24 {
                presentes(&mut c, 5, 3, h, 51);
                assert_eq!(c.ponto().is_some(), (15..=19).contains(&h));
            }
            presentes(&mut c, 5, 3, 18, 51);
            assert!(c.agir_no_ponto(segunda).is_some());
            assert!(c.travessia().is_none());
            continuar(&mut c);
            let (destino, spawn) = c.travessia().unwrap();
            assert_eq!((destino, spawn), (12, 4));
            assert!(ilha.area(destino).unwrap().spawn(spawn).is_some());
            assert!(c.travessia().is_none());
            assert!(!c.recrutou(49));
            let ns = presentes(&mut c, 11, 3, 18, 0);
            alcanca_celula(&ilha, 11, &ns, 53);
            presentes(&mut c, 11, 3, 18, 53);
            c = restaurar(&c);
            presentes(&mut c, 5, 4, 8, 51);
            assert!(c.agir_no_ponto(false).is_some());
            continuar(&mut c);
            assert!(c.travessia().is_none());
            assert!(c.recrutou(49));
            assert_eq!(c.prosperidade(), 2);
            assert!(c.ponto().is_none());
        }
    }
    #[test]
    fn biyomon_so_entra_apos_emboscada() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        let a = ilha.area(73).unwrap();
        let ns = presentes(&mut c, 73, 1, 15, 51);
        assert_eq!(ns.len(), 1);
        let origem = ns[0].p;
        assert!(acessivel(a, &ns, ns[0]));
        assert!(c.ponto().is_none());
        c.interagir(73, 163);
        continuar(&mut c);
        let ns = presentes(&mut c, 73, 1, 15, 51);
        assert_ne!(ns[0].p, origem);
        assert!(acessivel(a, &ns, ns[0]));
        assert!(c.ponto().is_none());
        c.interagir(73, 163);
        continuar(&mut c);
        assert!(!c.recrutou(45));
        for canto in 0..4 {
            c.mudar(112, canto);
            let ns = presentes(&mut c, 73, 1, 15, 51 + canto);
            assert!(c.ponto().is_none());
            assert!(acessivel(a, &ns, ns[0]));
            for destino in 0..4 {
                if destino != canto {
                    alcanca_celula(&ilha, 73, &ns, 51 + destino);
                }
            }
        }
        let mut resultados = HashSet::new();
        for seed in 1..=16 {
            let mut t = c.clone();
            t.sorte = seed;
            presentes(&mut t, 73, 1, 15, 51);
            assert!(t.ponto().is_some());
            assert!(t.agir_no_ponto(true).is_some());
            assert!(t.ponto().is_none());
            assert!(!t.recrutou(45));
            presentes(&mut t, 73, 1, 15, 61);
            presentes(&mut t, 73, 1, 15, 51);
            assert!(t.agir_no_ponto(false).is_some());
            continuar(&mut t);
            resultados.insert(t.prosperidade());
        }
        assert_eq!(resultados, HashSet::from([0, 1]));
    }
    #[test]
    fn conversa_na_casa_e_kit_unico() {
        let mut c = Campanha::default();
        assert!(c.vitoria(109, 3).is_some());
        let mut c = restaurar(&c);
        let falas: Vec<_> = std::iter::from_fn(|| c.proxima_fala()).collect();
        assert_eq!(falas.len(), 12);
        assert_eq!(falas[0], (3, "Perdi. Droga!".into()));
        assert_eq!(falas[10], (255, "Agumon entrou para a cidade!".into()));
        assert_eq!(falas[11].0, 0);
        assert_eq!(c.interagir(218, 117), Some(Fala("Você conseguiu!".into())));
        assert_eq!(c.proxima_fala().unwrap().0, 117);
        assert_eq!(c.proxima_fala().unwrap().0, 117);
        assert!(c.proxima_fala().is_none());
        assert_ne!(c.interagir(218, 117), Some(Fala("Você conseguiu!".into())));
        assert!(c.kit_tokomon());
        assert!(!restaurar(&c).kit_tokomon());
        assert_eq!(c.prosperidade(), 1);
    }

    #[test]
    fn saida_da_abertura_e_pontos_da_vila() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let elenco = Elenco::novo(&dir);
        let cidade = ilha.area(204).unwrap();
        let casa = ilha.area(218).unwrap();
        let entrada = cidade
            .saidas
            .iter()
            .find(|s| s.destino == 218)
            .unwrap()
            .chegada;
        let mut c = Campanha::default();
        for (a, inicio, ids) in [
            (cidade, (417.901, 381.540), vec![43, 44]),
            (casa, entrada, vec![117, 30, 1]),
            (casa, (352.589, 245.899), vec![117, 30, 1]),
        ] {
            let mut ns = elenco.em(a.id, 8);
            c.povoar_hora(a.id, 8, &mut ns);
            assert_eq!(ids.len(), ns.len());
            for id in ids {
                let n = *ns.iter().find(|n| n.id == id).unwrap();
                assert!(
                    acessivel_desde(a, &ns, n, inicio),
                    "Sem acesso ao NPC {id} partindo de {inicio:?}"
                );
            }
        }
        c.marcar(246);
        let mut ns = elenco.em(204, 8);
        c.povoar_hora(204, 8, &mut ns);
        assert_eq!(ns.iter().find(|n| n.id == 44).unwrap().p, dados().horta.pos);
        assert!(acessivel(
            cidade,
            &ns,
            *ns.iter().find(|n| n.id == 164).unwrap()
        ));
    }
    #[test]
    fn caminhos_restaurante_banca_e_vitrola() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha=Ilha::nova(&dir);
        let a=ilha.area(180).unwrap();
        let variante=ilha.area(182).unwrap();
        let porta=(597.87,161.15);
        let mut c=Campanha::default();
        assert!(restaurante::porta(&c,a,&ilha,porta).is_none());
        for f in [204,249,209,236,205]{c.marcar(f);}
        let ns=presentes(&mut c,180,1,12,0);
        let livre=|x:f32,y:f32| a.livre(x,y) && !banca::parede(a.grade(x,y))
            && !restaurante::parede(Some(variante),(x,y))
            && !curling::parede(ilha.area(184),(x,y))
            && !crate::passeio::fachada(x,y);
        let entrada=a.spawn(1).unwrap();
        assert!(caminho(&ns,entrada,livre,|p|banca::balcao(a.grade(p.0,p.1))));
        assert!(caminho(&ns,entrada,livre,|p|variante.celula(p.0,p.1)==55));
        let mut pontos=0;
        for y in 0..100 {for x in 0..100 {
            let p=variante.projetar(x as f32+0.5,y as f32+0.5);
            if variante.celula(p.0,p.1)!=55{continue}
            pontos+=1;
            assert!(livre(p.0,p.1));
            assert_eq!(restaurante::porta(&c,a,&ilha,p).unwrap().destino,214);
        }}
        assert_eq!(pontos,17);
        for id in [214,215]{
            if id==215{c.marcar(241);}
            let s=restaurante::porta(&c,a,&ilha,porta).unwrap();
            assert_eq!(s.destino,id);
            let sala=ilha.area(id).unwrap();
            let ns=presentes(&mut c,id,1,12,0);
            for cel in [81,51] {
                assert!(percorre(sala,&ns,s.chegada,|p|sala.celula(p.0,p.1)==cel),"sala {id}, evento {cel}");
            }
            if id==215 {
                let n=ns.iter().find(|n|n.id==161).unwrap();
                assert!(acessivel_desde(sala,&ns,*n,s.chegada))
            }
            let volta=restaurante::porta(&c,sala,&ilha,(73.02,275.45)).unwrap();
            assert_eq!(volta.destino,180);
            assert!(livre(volta.chegada.0,volta.chegada.1));
        }
    }
    #[test]
    fn caminhos_vila() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let vila = ilha.area(204).unwrap();
        let inicio = vila.spawn(2).unwrap();
        let mut indices = HashSet::new();
        assert!(Campanha::default().variante_vila().is_none());
        for i in 0..12 {
            let mut c = Campanha::default();
            c.marcar(203);
            if i%3>=1 { c.marcar(246); }
            if i%3==2 { c.marcar(225); }
            if i%6>=3 { c.marcar(221); }
            if i>=6 { c.marcar(if i==6 {214} else {220}); }
            assert_eq!(c.variante_vila(),Some(i));
            let area = ilha.area(168+i).unwrap();
            assert!(indices.insert(crate::paisagem::variante_vila(&area.codigo).unwrap()));
            let ns = presentes(&mut c,204,15,12,0);
            let piso = |x,y| crate::passeio::piso_vila(vila, Some(area), (x,y));
            let id = [44,164,147][i%3];
            let n = ns.iter().find(|n|n.id==id).unwrap();
            assert!(caminho(&ns,inicio,piso,|p|distancia(n.p,p)<(separacao(0,id)+21.).max(48.)), "horta {i}");
            for ponto in [30,31] {
                assert!(caminho(&ns,inicio,piso,|p|crate::portas::perto(p).is_some_and(|(k,_)| k==ponto)), "serviço {ponto} na vila {i}");
            }
            assert!(caminho(&ns,inicio,piso,|p|vila.celula(p.0,p.1)==113),"entrada do banco {i}");
            if i%6>=3 {
                assert!(caminho(&ns,inicio,piso,|p|area.celula(p.0,p.1)==53),"expresso {i}");
            }
            if i>=6 {
                assert!(caminho(&ns,inicio,piso,|p|area.celula(p.0,p.1)==52),"casa {i}");
            }
        }
    }
    #[test]
    fn a_praca_recebe_moradores_sem_sobreposicao() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let a = ilha.area(180).unwrap();
        let elenco = Elenco::novo(&dir);
        let mut c = Campanha::default();
        for flag in [204, 218, 232, 237] {
            c.marcar(flag);
        }
        for (h, esperado) in [(12, 157), (12, 152), (21, 140)] {
            let mut ns = elenco.em(180, h);
            c.povoar_hora(180, h, &mut ns);
            assert!(ns.iter().any(|n| n.id == esperado));
            assert_eq!(ns.iter().any(|n| n.id == 140), h == 21);
            for n in &ns {
                assert!(acessivel(a, &ns, *n), "Sem acesso a {}", n.id);
                assert!(ns
                    .iter()
                    .filter(|q| q.id != n.id)
                    .all(|q| distancia(q.p, n.p) >= separacao(q.id, n.id)));
            }
            assert!(matches!(c.interagir(180, esperado), Some(Fala(_))));
            while c.proxima_fala().is_some() {}
        }
    }
    #[test]
    fn broto_e_colheita_seguem_o_mapa_original() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let cidade = ilha.area(204).unwrap();
        let selva = ilha.area(14).unwrap();
        let mut c = Campanha::default();
        c.marcar(246);
        let ns = presentes(&mut c, 204, 15, 7, 0);
        assert_eq!(dados().horta.tanemon.len(), 14);
        assert_eq!(dados().horta.fruta.len(), 11);
        for (cod, ponto) in [(81, PontoVerde::Tanemon), (83, PontoVerde::Fruta)] {
            assert!(percorre(cidade, &ns, (417.901, 381.540), |p| {
                let grade = cidade.grade(p.0, p.1);
                let (col, lin) = grade.unwrap();
                ponto_horta(col as usize, lin as usize) == cod
                    && c.verde(grade, 0) == Some(ponto)
                    && crate::portas::perto(p).is_none()
            }));
        }
        assert_eq!(ns.iter().filter(|n| n.id == 164).count(), 1);
        assert!(!ns.iter().any(|n| n.id == 147));
        for h in [6, 7, 18, 19] {
            let n = presentes(&mut c, 204, 15, h, 0);
            assert_eq!(n.iter().any(|n| n.id == 44), (7..19).contains(&h));
        }
        let ns = presentes(&mut c, 14, 15, 9, 51);
        assert!(!ns.iter().any(|n| n.id == 147));
        alcanca_celula(&ilha, 14, &ns, 51);
        assert_ne!(c.interagir(14, 147), Some(Batalha));
        assert!(!c.recrutou(25));
        c.marcar(86);
        assert!(c.examinar_broto());
        c.marcar(186); // fim da aproximação antes da fala 2
        continuar(&mut c);
        assert!(c.ofertar_planta(Some(121)));
        continuar(&mut c);
        let ns = presentes(&mut c, 14, 15, 9, 51);
        let vege = *ns.iter().find(|n| n.id == 147).unwrap();
        assert!(!vege.combate && acessivel(selva, &ns, vege));
        assert!(c.interagir(14, 147).is_none());
        assert!(!c.recrutou(25));
        c.legumes(false);
        continuar(&mut c);
        assert!(!c.recrutou(25));
        c.creditar_vegiemon(); // fim da animação de volta ao campo
        let ns = presentes(&mut c, 204, 15, 9, 0);
        assert!(!ns.iter().any(|n| n.id == 164));
        assert_eq!(ns.iter().filter(|n| n.id == 147).count(), 1);
        assert!(acessivel(
            cidade,
            &ns,
            *ns.iter().find(|n| n.id == 147).unwrap()
        ));
        assert_eq!(c.prosperidade(), 3);
    }

    #[test]
    fn maquinas_sobre_as_celulas_do_disco() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        for id in [8, 11, 74] {
            let ns = presentes(&mut c, id, 1, 12, 0);
            assert!(c.maquina().is_none());
            alcanca_celula(&ilha, id, &ns, 81);
            c.campo(id, 81, 1);
            assert_eq!(c.maquina().unwrap().area, id)
        }
    }
    #[test]
    fn tunel_rotas_com_atores_do_disco() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        for (id, esp) in [
            (26, 158),
            (27, 158),
            (28, 158),
            (29, 158),
            (31, 133),
            (32, 158),
        ] {
            if id == 31 {
                c.marcar(120);
            }
            if id == 32 {
                c.marcar(209);
            }
            let ns = presentes(&mut c, id, 1, 12, 0);
            let a = ilha.area(id).unwrap();
            let n = *ns.iter().find(|n| n.id == esp).unwrap();
            let p = a.spawn(0).unwrap();
            assert!(acessivel_desde(a, &ns, n, p), "Não alcança {}", a.codigo);
            if id == 29 {
                assert!(caminho(
                    &ns,
                    p,
                    |x, y| a.livre(x, y) && !crate::passeio::rocha(x, y),
                    |q| distancia(q, n.p) < separacao(0, n.id) + 21. && a.saida(q.0, q.1).is_none()
                ));
                assert!(
                    percorre(a, &ns, p, |q| a.celula(q.0, q.1) == 51),
                    "Sem passagem até a lava após remover a rocha"
                );
                assert!(
                    percorre(a, &ns, a.spawn(1).unwrap(), |q| a.celula(q.0, q.1) == 110),
                    "Sem caminho de volta ao lago"
                );
            }
        }
        for (id, slot, k) in [
            (28, 0, 81),
            (24, 1, 51),
            (30, 0, 111),
            (30, 1, 110),
            (31, 0, 51),
            (23, 2, 110),
            (23, 2, 111),
        ] {
            let ns = presentes(&mut c, id, 1, 12, 0);
            let a = ilha.area(id).unwrap();
            assert!(
                percorre(a, &ns, a.spawn(slot).unwrap(), |p| a.celula(p.0, p.1) == k),
                "{} evento {k}",
                a.codigo
            );
        }
    }

    #[test]
    fn tunel_habitantes_do_vulcao_e_ajudantes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        for (id, qtd) in [(24, 1), (25, 3)] {
            for estado in [CaixaTerra::Cheia, CaixaTerra::Vazia, CaixaTerra::Livre] {
                c.escavacao.caixa = estado;
                let ns = presentes(&mut c, id, 5, 18, 0);
                assert_eq!(ns.len(), qtd);
                for n in ns {
                    assert_eq!((n.id, n.combate), (80, !c.carregando()));
                    assert!(dados().tunel.ajudantes.iter().any(|d| d.corresponde(id, n)));
                }
                assert_eq!(c.bloqueio_tunel(25, 26).is_some(), c.carregando());
            }
        }
        for (id, qtd) in [(33, 2), (123, 1), (125, 1)] {
            let ns = presentes(&mut c, id, 5, 18, 0);
            let a = ilha.area(id).unwrap();
            assert_eq!(ns.len(), qtd);
            for n in &ns {
                assert!(dados()
                    .tunel
                    .lava_fria
                    .iter()
                    .any(|d| d.corresponde(id, *n)));
                assert!(
                    acessivel_desde(a, &ns, *n, a.inicio()),
                    "Sem conversa em {id} para {:?}",
                    n.p
                );
            }
        }
    }
    #[test]
    fn tunel_terra_por_viagem_ou_por_dia() {
        let mut c = Campanha::default();
        let n = presentes(&mut c, 28, 4, 9, 0)
            .into_iter()
            .find(|n| n.id == 158)
            .unwrap();
        c.conversa_tunel(28, n, 0);
        assert_eq!(c.escavacao.inicio, None);
        continuar(&mut c);
        c.marcar(140);
        assert!(matches!(c.conversa_tunel(28, n, 0).0, EventoTunel::Oferta));
        continuar(&mut c);
        let mut espera = restaurar(&c);
        espera.campo(28, 0, 8);
        assert!(espera.bloqueio_tunel(28, 29).is_some());
        espera.campo(28, 0, 9);
        assert!(espera.bloqueio_tunel(28, 29).is_none());
        assert!(matches!(c.conversa_tunel(28, n, 70).0, EventoTunel::Fora));
        continuar(&mut c);
        for i in 1..=10 {
            assert!(!c.retirou_terra());
            c.escavacao.caixa = CaixaTerra::Aceita;
            c.campo(28, 81, 4);
            assert!(c.usar_caixa().is_some());
            assert!(c.usar_caixa().is_none());
            assert!(c.bloqueio_tunel(25, 126).is_some());
            c.campo(24, 51, 4);
            assert!(c.usar_caixa().is_some());
            assert!(c.usar_caixa().is_none());
            assert!(c.bloqueio_tunel(24, 7).is_some());
            c = restaurar(&c);
            c.campo(28, 51, 4);
            assert!(c.conversa_tunel(28, n, 0).1);
            assert!(!c.conversa_tunel(28, n, 0).1);
            assert_eq!(c.escavacao.viagens, i);
            continuar(&mut c);
        }
        assert!(c.retirou_terra());
        assert!(c.bloqueio_tunel(28, 29).is_none());
        assert!(presentes(&mut c, 28, 4, 9, 81).iter().all(|n| n.id != 158));
    }

    #[test]
    fn tunel_retorno_apos_tres_viradas_e_anuncio_unico() {
        let mut c=Campanha::default();
        c.marcar(209);
        let ator=|c:&mut Campanha,dia|presentes(c,32,dia,12,52).into_iter().find(|n|n.id==158).unwrap();
        let n=ator(&mut c,6);
        c.conversa_tunel(32,n,0);
        assert!(c.proxima_fala().is_some());
        assert!(c.escavacao.atalho.is_none() && !c.flags.contains(&353));
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.escavacao.atalho,Some(6));
        c=restaurar(&c);
        let n=ator(&mut c,8);
        c.conversa_tunel(32,n,0);
        continuar(&mut c);
        assert_eq!(c.escavacao.atalho,Some(6));
        assert!(!c.atalho_aberto());
        c.campo(32,52,9);
        assert!(!c.atalho_aberto());
        c.campo(123,0,9);
        let n=ator(&mut c,9);
        assert_eq!(n.p,(132.379,97.861));
        assert!(c.atalho_aberto());
        c.conversa_tunel(32,n,0);
        for i in 1..=7 {
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.interlocutor_presente(),i<7);
            assert!(!c.recrutou(38));
            assert_eq!(c.prosperidade(),2);
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.recrutou(38));
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.prosperidade(),4);
    }
    #[test]
    fn tunel_rocha_revanche_e_credito_unico() {
        let mut c = Campanha::default();
        c.escavacao.viagens = 10;
        let d = presentes(&mut c, 29, 3, 12, 0)
            .into_iter()
            .find(|n| n.id == 158)
            .unwrap();
        for id in 1..=57 {
            c.parceiro(id);
            if dados().tunel.pequenos.contains(&id) {
                c.conversa_tunel(29, d, 0);
                assert!(!c.rocha_removida());
                assert!(c.bloqueio_tunel(29, 30).is_some());
                c.falas.clear()
            }
        }
        c.parceiro(5);
        c.conversa_tunel(29, d, 0);
        for _ in 0..12 {
            assert!(c.proxima_fala().is_some());
            assert!(!c.rocha_removida());
            assert!(c.travessia().is_none());
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.rocha_removida());
        assert_eq!(c.travessia(),Some((30,0)));
        assert!(c.proxima_fala().is_none() && c.travessia().is_none());
        let n = presentes(&mut c, 31, 3, 12, 51)
            .into_iter()
            .find(|n| n.id == 133)
            .unwrap();
        assert!(c.vitoria(31, 133).is_none());
        c.conversa_tunel(31, n, 0);
        assert_eq!(c.falas.len(), 7);
        continuar(&mut c);
        c.entrar(30);
        c.entrar(31);
        assert!(c.vitoria(31, 133).is_none());
        c.conversa_tunel(31, n, 0);
        assert_eq!(c.falas.len(), 1);
        continuar(&mut c);
        assert!(c.vitoria(31, 133).is_some());
        assert_eq!(c.falas.len(), 10);
        assert!(c.vitoria(31, 133).is_none());
        for i in 0..10 {
            let fala=c.proxima_fala().unwrap();
            assert_eq!(fala.0==255,i==9);
            assert_eq!(c.interlocutor_presente(),i!=9);
            assert!(!c.recrutou(9));
            assert_eq!(c.prosperidade(),0);
        }
        assert!(c.proxima_fala().is_none());
        assert!(c.recrutou(9));
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.prosperidade(), 2)
    }

    #[test]
    fn acesso_ao_comercio_em_ambos_os_andares_e_na_feira() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        for f in [231, 245, 233, 236, 213, 258, 65, 66, 67] {
            c.marcar(f);
        }
        let a = ilha.area(180).unwrap();
        let ns = presentes(&mut c, 180, 1, 17, 0);
        let piso = |x, y| {
            a.livre(x, y) && !comercio::parede(a.grade(x, y)) && !crate::passeio::fachada(x, y)
        };
        for chegada in [a.spawn(1).unwrap(), (250.649, 208.373)] {
            assert!(caminho(&ns, chegada, piso, |p| comercio::porta(
                a.grade(p.0, p.1)
            )));
            assert!(caminho(&ns, chegada, piso, |p| porta_clinica(
                a.grade(p.0, p.1)
            )));
        }
        for (id, pontos, inicio) in [
            (216, &[52, 81, 82, 83][..], (340.527, 222.902)),
            (
                131,
                &[81, 82, 110][..],
                ilha.area(131).unwrap().spawn(0).unwrap(),
            ),
        ] {
            let a = ilha.area(id).unwrap();
            let mut ns = presentes(&mut c, id, 1, 17, 0);
            if id == 216 {
                ns.retain(|n| n.id == 15)
            }
            for &k in pontos {
                assert!(
                    percorre(a, &ns, inicio, |p| a.celula(p.0, p.1) == k),
                    "{} sem acesso a {k}",
                    a.codigo
                );
            }
        }
        let a = ilha.area(217).unwrap();
        let ns = presentes(&mut c, 217, 1, 17, 0);
        for n in &ns {
            assert!(
                acessivel_desde(a, &ns, *n, a.spawn(0).unwrap()),
                "NPC {}",
                n.id
            );
        }
    }

    #[test]
    fn tesouros_porta_balcao_ajudante_e_retorno() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        c.marcar(238);
        let vila = ilha.area(204).unwrap();
        let loja = ilha.area(209).unwrap();
        let ns = presentes(&mut c, 204, 1, 12, 0);
        assert!(percorre(vila, &ns, vila.inicio(), |p| tesouros::porta(
            vila.grade(p.0, p.1)
        )));
        assert!(!tesouros::porta(vila.grade(421., 455.)));
        let s = loja.saidas.iter().find(|s| s.gatilho == 51).unwrap();
        assert!(vila.livre(s.chegada.0, s.chegada.1));
        assert!(!tesouros::porta(vila.grade(s.chegada.0, s.chegada.1)));
        let entrada = loja.spawn(0).unwrap();
        for aux in [false, true] {
            if aux {
                c.marcar(217);
            }
            let ns = presentes(&mut c, 209, 1, 12, 0);
            for k in [51, 81] {
                assert!(percorre(loja, &ns, entrada, |p| loja.celula(p.0, p.1) == k));
            }
            if aux {
                let gabumon = *ns.iter().find(|n| n.id == 139).unwrap();
                assert!(acessivel_desde(loja, &ns, gabumon, entrada));
            }
        }
    }

    #[test]
    fn acesso_clinica_e_unimon() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        c.marcar(236);
        let praca = ilha.area(180).unwrap();
        let ns = presentes(&mut c, 180, 1, 12, 0);
        let piso = |x, y| praca.livre(x, y) && !crate::passeio::fachada(x, y);
        assert!(caminho(&ns, praca.spawn(1).unwrap(), piso, |p| {
            porta_clinica(praca.grade(p.0, p.1))
        }));
        for (area, id) in [(213, 156), (233, 153)] {
            let ns = presentes(&mut c, area, 1, 12, 0);
            let a = ilha.area(area).unwrap();
            let n = *ns.iter().find(|n| n.id == id).unwrap();
            assert!(
                acessivel_desde(a, &ns, n, a.spawn(0).unwrap()),
                "Sem caminho em {}",
                a.codigo
            );
            if area == 213 {
                assert!(c.consultar());
                // A interface substitui o nome ao exibir a primeira fala.
                assert!(c.proxima_fala().unwrap().1.contains("{jogador}"));
                while c.proxima_fala().is_some() {}
            }
        }
    }

    #[test]
    fn savana_caminhos_ate_os_gatilhos_e_atores() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        for h in [1, 13] {
            let mut c = Campanha::default();
            let ausentes = presentes(&mut c, 78, 1, h, 0);
            assert!(ausentes.iter().all(|n| n.id != 166));
            for (id, k, cel) in [
                (3, 0, 51),
                (3, 1, 81),
                (3, 2, 51),
                (76, 0, 51),
                (113, 0, 51),
                (113, 0, 52),
                (114, 0, 111),
                (126, 0, 111),
                (78, 0, 51),
            ] {
                if id == 78 {
                    c.marcar(196);
                }
                let a = ilha.area(id).unwrap();
                let inicio = a.spawn(k).unwrap();
                let ns = presentes(&mut c, id, 1, h, 0);
                assert!(
                    percorre(a, &ns, inicio, |p| a.celula(p.0, p.1) == cel),
                    "{} k={k}, célula {cel}",
                    a.codigo
                );
                if id == 78 || id == 114 {
                    let n = ns
                        .iter()
                        .find(|n| n.id == if id == 78 { 166 } else { 158 })
                        .unwrap();
                    assert!(!n.combate && acessivel_desde(a, &ns, *n, inicio));
                }
            }
            assert!(ilha.area(3).unwrap().livre(etemon().p.0, etemon().p.1));
        }
    }
    #[test]
    fn bosque_relogio_fome_virada_de_dia() {
        let mut j = partida_savana();
        for (a, escala) in [
            (17, 1.),
            (79, 0.5),
            (80, 0.5),
            (81, 0.5),
            (82, 0.5),
            (83, 2.),
            (84, 2.),
            (85, 2.),
            (86, 2.),
            (87, 2.),
            (234, 1.),
        ] {
            j.pc.posicao = Some((a, (0., 0.)));
            j.f.minutos = 300.;
            j.f.fome = 80.;
            j.relogio(10.);
            assert_eq!(j.f.minutos, 300. + escala * 10.);
            assert!((j.f.fome - (80. - 1.1 * escala)).abs() < 0.001);
        }
        let d = j.f.dia;
        j.pc.posicao = Some((83, (0., 0.)));
        j.f.minutos = 1439.;
        j.relogio(1.);
        assert_eq!((j.f.dia, j.f.minutos), (d + 1, 1.));
    }
    #[test]
    fn bosque_gatilhos_e_guardas_com_os_atores() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for h in [1, 13] {
            let mut c = Campanha::default();
            for (a, k, cel) in [
                (79, 0, 51),
                (79, 0, 120),
                (80, 0, 111),
                (81, 0, 110),
                (81, 0, 81),
                (81, 0, 82),
                (82, 0, 51),
                (83, 0, 51),
                (19, 0, 81),
                (180, 2, 82),
                (234, 0, 51),
                (234, 1, 51),
            ] {
                let area = ilha.area(a).unwrap();
                let ns = presentes(&mut c, a, 1, h, 0);
                assert!(
                    percorre(area, &ns, area.spawn(k).unwrap(), |p| area.celula(p.0, p.1)
                        == cel),
                    "Sem acesso {a}/{k}/{cel} às {h}h"
                )
            }
            c.marcar(187);
            for (a, k, id) in [(82, 1, 132), (85, 0, 106), (86, 0, 113)] {
                let area = ilha.area(a).unwrap();
                let ns = presentes(&mut c, a, 1, h, 0);
                let alvo = ns.iter().find(|n| n.id == id).unwrap();
                assert!(
                    !alvo.combate && acessivel_desde(area, &ns, *alvo, area.spawn(k).unwrap()),
                    "Sem acesso a {id} em {a}, {h}h"
                );
            }
        }
    }
    #[test]
    fn bosque_entrada_adia_a_passagem_e_preserva_o_elenco_da_visita() {
        let mut j = partida_savana();
        j.f.campanha.campo(79, 51, 1);
        assert!(cena_bosque(&mut j, 79, 51, false));
        assert_eq!(j.f.campanha.fala_bosque(), Some((CenaBosque::Entrada, 0)));
        let c = &mut j.f.campanha;
        for i in 1..=3 {
            c.proxima_fala().unwrap();
            assert_eq!(c.fala_bosque(), Some((CenaBosque::Entrada, i)));
        }
        c.saida_guarda();
        assert!(c.bloqueio_bosque(79, 80));
        c.mudar(144, 1);
        assert!(c.vitoria(79, 132).is_some());
        assert!(c.vitoria(79, 132).is_none());
        for i in 4..=25 {
            c.proxima_fala().unwrap();
            assert_eq!(c.fala_bosque(), Some((CenaBosque::Entrada, i)));
            assert!(!c.flag(144));
        }
        assert_eq!(presentes(c, 79, 1, 10, 51)[0].id, 132);
        c.saida_guarda();
        assert!(c.flag(144) && !c.recrutou(8));
        assert_eq!(c.fala_bosque(), Some((CenaBosque::Entrada, 25)));
        assert!(c.proxima_fala().is_none());
        assert!(presentes(c, 79, 1, 10, 51).is_empty());
        c.entrar(80);
        assert!(presentes(c, 79, 1, 10, 51).iter().any(|n| matches!(n.id, 67 | 88)));
    }

    #[test]
    fn bosque_aviso_recusa_permissao_e_tempo_acelerado() {
        use crate::janela::{COMPARAR, OK, Teclas, VOLTAR};
        use CenaBosque::{Portao, Tempo};
        for tecla in [COMPARAR, OK, VOLTAR] {
            let mut j = partida_savana();
            j.f.campanha.campo(82, 0, 1);
            assert!(falar_bosque(&mut j, 82, 132));
            assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, 14)));
            continuar(&mut j.f.campanha);
            assert!(!j.f.campanha.flag(187));
            j.f.campanha.campo(82, 51, 1);
            assert!(cena_bosque(&mut j, 82, 51, false));
            for i in 0..=4 {
                if i > 0 { assert!(crate::original::continuacao(&mut j)); }
                assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, i)));
            }
            assert!(avancar_bosque(&mut j, Teclas { novas: tecla, ..Default::default() }));
            if tecla == COMPARAR {
                assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, 16)));
                assert!(!crate::original::continuacao(&mut j));
                assert!(!cena_bosque(&mut j, 82, 51, false));
                assert!(j.f.campanha.bloqueio_bosque(82, 83));
                j.f.campanha.campo(82, 0, 1);
                j.f.campanha.campo(82, 51, 1);
                assert!(cena_bosque(&mut j, 82, 51, false));
                continue;
            }
            for i in 5..=15 {
                if i > 5 { assert!(crate::original::continuacao(&mut j)); }
                assert_eq!(j.f.campanha.fala_bosque(), Some((Portao, i)));
                assert_eq!(j.f.campanha.flag(187), i >= 14);
            }
            assert!(!crate::original::continuacao(&mut j));
            assert!(!j.f.campanha.bloqueio_bosque(82, 83));
            j.f.campanha.campo(83, 51, 1);
            assert!(cena_bosque(&mut j, 83, 51, false));
            assert_eq!(j.f.campanha.fala_bosque(), Some((Tempo, 0)));
            assert!(crate::original::continuacao(&mut j));
            assert_eq!(j.f.campanha.fala_bosque(), Some((Tempo, 1)));
            assert!(!j.f.campanha.flag(188));
            assert!(!crate::original::continuacao(&mut j));
            assert!(j.f.campanha.flag(188));
            assert!(!cena_bosque(&mut j, 83, 51, false));
        }
    }

    #[test]
    fn bosque_meteorito_desvios_fala_final_sem_ator_e_flag_313() {
        use crate::janela::{COMPARAR, OK, Teclas, VOLTAR};
        for tecla in [OK, COMPARAR, VOLTAR] {
            let mut j = partida_savana();
            j.f.campanha.campo(86, 0, 1);
            assert!(falar_bosque(&mut j, 86, 113));
            assert_eq!(j.f.campanha.fala_bosque(), Some((CenaBosque::Meteoro, 0)));
            assert!(crate::original::continuacao(&mut j));
            assert!(avancar_bosque(&mut j, Teclas { novas: tecla, ..Default::default() }));
            let ramo = if tecla == COMPARAR { 22..24 } else { 2..5 };
            for (k, i) in ramo.chain(5..13).enumerate() {
                if k > 0 { assert!(crate::original::continuacao(&mut j)); }
                assert_eq!(j.f.campanha.fala_bosque(), Some((CenaBosque::Meteoro, i)));
                if matches!(i, 4 | 7 | 23) { assert!(j.autor.starts_with("???")); }
            }
            assert!(matches!(j.pc.bosque, EventoBosque::Combate(86)));
            let c = &mut j.f.campanha;
            c.mudar(313, 1);
            assert!(c.vitoria(86, 113).is_some());
            for i in 13..=21 {
                c.proxima_fala().unwrap();
                assert_eq!(c.fala_bosque(), Some((CenaBosque::Meteoro, i)));
                assert!(!c.flag(313));
                assert_eq!(presentes(c, 86, 1, 10, 0).iter().any(|n| n.id == 113), i < 21);
            }
            assert!(c.proxima_fala().is_none());
            assert!(c.flag(313) && !c.flag(208));
            assert!(c.vitoria(86, 113).is_none());
        }
    }

    #[test]
    fn bosque_mestre_no_regresso_e_credito_depois_do_anuncio() {
        use CenaBosque::{Mestre, Regresso};
        let mut j = partida_savana();
        j.f.campanha.campo(82, 0, 1);
        j.f.campanha.marcar(187);
        // A verificação de 188 tem precedência, mesmo com 313 já ativa.
        j.f.campanha.marcar(313);
        assert!(falar_bosque(&mut j, 82, 132));
        assert_eq!(j.f.campanha.fala_bosque(), Some((Regresso, 0)));
        continuar(&mut j.f.campanha);
        j.f.campanha.flags.retain(|&f| f != 313);
        j.f.campanha.marcar(188);
        assert!(falar_bosque(&mut j, 82, 132));
        assert_eq!(j.f.campanha.fala_bosque(), Some((Regresso, 2)));
        continuar(&mut j.f.campanha);
        j.f.campanha.marcar(313);
        let pontos = j.f.campanha.prosperidade();
        assert!(falar_bosque(&mut j, 82, 132));
        for i in 6..=25 {
            if i > 6 { assert!(crate::original::continuacao(&mut j)); }
            let c = &mut j.f.campanha;
            assert_eq!(c.fala_bosque(), Some((Regresso, i)));
            let ns = presentes(c, 82, 1, 10, 0);
            assert_eq!(ns.iter().filter(|n| n.id == 132).count(), usize::from(i < 24));
            assert_eq!(ns.iter().filter(|n| n.id == 124).count(), usize::from(i >= 10));
            assert_eq!(c.flag(208), i == 25);
            assert_eq!(c.prosperidade(), pontos + if i == 25 { 2 } else { 0 });
        }
        assert!(!crate::original::continuacao(&mut j));
        let mestre = |c: &mut Campanha| {
            presentes(c, 82, 1, 10, 0).into_iter().find(|n| n.id == 124).unwrap().p
        };
        assert_eq!(mestre(&mut j.f.campanha), (264.856, 166.431));
        j.f.campanha.entrar(83);
        assert_eq!(mestre(&mut j.f.campanha), dados().bosque.mestre.p);
        assert!(!falar_bosque(&mut j, 82, 132));
        assert!(falar_bosque(&mut j, 82, 124));
        assert_eq!(j.f.campanha.fala_bosque(), Some((Mestre, 0)));
        continuar(&mut j.f.campanha);
        assert_eq!(restaurar(&j.f.campanha).prosperidade(), pontos + 2);
    }

    #[test]
    fn bosque_vitoria_so_apos_duelo_e_revanche_na_espinha() {
        let mut c = Campanha::default();
        for b in &dados().bosque.duelos {
            let (a, id) = (b.ator.area, b.ator.id);
            c.entrar(a);
            assert!(!c.duelo_solo(a, id));
            assert!(c.vitoria(a, id).is_none());
            c.mudar(b.flag, 1);
            assert!(c.vitoria(a, id).is_some());
            assert!(c.vitoria(a, id).is_none());
            assert_eq!(c.falas.len(), b.falas.iter().filter(|f| f.desfecho).count());
            continuar(&mut c);
            assert!(!presentes(&mut c, a, 1, 8, 0).iter().any(|n| n.id == id));
            c = restaurar(&c);
            c.entrar(84);
            assert_eq!(
                presentes(&mut c, a, 1, 8, 0).iter().any(|n| n.id == id),
                a == 85
            );
            assert!(!c.recrutou(8));
        }
    }
    #[test]
    fn bosque_jornal_preserva_a_sequencia_e_os_limites() {
        let mut j = partida_savana();
        j.f.campanha.entrar(180);
        assert!(!cena_bosque(&mut j, 180, 82, true));
        let c = &mut j.f.campanha;
        assert!(c.disponivel(1));
        assert!(!(2..=8).any(|n| c.disponivel(n)));
        c.marcar(118);
        c.marcar(128);
        c.marcar(266);
        assert!(c.disponivel(2));
        c.ler_edicao(2);
        c.marcar(154);
        // A edição 6 só dispara o sumiço antes do resgate da edição 7.
        for e in dados().encontros.iter().filter(|e| e.flag != 226) {
            c.marcar(e.flag);
            for (n, min) in [(3, 15), (4, 20), (5, 25), (6, 35), (8, 45)] {
                assert_eq!(c.disponivel(n), c.prosperidade() >= min);
            }
        }
        c.ler_edicao(6);
        assert!(c.flags.contains(&356) && !c.flags.contains(&266));
        c.marcar(226);
        assert!(c.disponivel(7));
        c.ler_edicao(7);
        assert!(c.flags.contains(&325));
        c.marcar(266);
        c.ler_edicao(6);
        assert!(
            c.flags.contains(&266),
            "reler a notícia não desfaz o resgate"
        );
        assert_eq!(restaurar(c).circulos(), Some(crate::paisagem::CIRCULO_2));
        c.ler_edicao(8);
        assert_eq!(restaurar(c).circulos(), Some(crate::paisagem::CIRCULO_3));
    }
    #[test]
    fn balcao_caminho_do_canion_ao_caixa_e_retorno() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut c = Campanha::default();
        for (a, k, sp, d, v) in [(44, 112, 0, 49, 0), (49, 110, 0, 44, 2)] {
            let mapa = ilha.area(a).unwrap();
            let ns = presentes(&mut c, a, 1, 8, 0);
            let inicio = mapa.spawn(sp).unwrap();
            assert_eq!(balcao::porta(a, k), Some((d, v)));
            assert!(ilha.area(d).unwrap().spawn(v).is_some());
            assert!(
                percorre(mapa, &ns, inicio, |p| mapa.celula(p.0, p.1) == k),
                "acesso {a} / {k}"
            );
            if a == 49 {
                assert_eq!(ns.iter().filter(|n| n.id == 165).count(), 1);
                assert!(percorre(mapa, &ns, inicio, |p| mapa.celula(p.0, p.1) == 81));
            }
        }
        c.marcar(247);
        let mut c = restaurar(&c);
        assert!(!presentes(&mut c, 49, 1, 8, 0).iter().any(|n| n.id == 165));
        assert!(presentes(&mut c, 216, 1, 8, 0).iter().any(|n| n.id == 165));
    }
    #[test]
    fn brinquedos_caminhos_nas_salas_e_volta() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut c = Campanha::default();
        c.parceiro(11);
        for (mapa, evento) in [
            (145, 81),
            (146, 51),
            (147, 81),
            (148, 51),
            (149, 51),
            (150, 51),
            (151, 51),
            (151, 81),
        ] {
            let a = ilha.area(mapa).unwrap();
            let ns = presentes(&mut c, mapa, 1, 8, 0)
                .into_iter()
                .filter(|n| !n.combate)
                .collect::<Vec<_>>();
            if mapa == 146 {
                assert_eq!(ns.iter().filter(|n| n.id == 123).count(), 3)
            }
            let partida = a.spawn(0).unwrap();
            let alcanca = |k| {
                percorre(a, &ns, partida, |p| {
                    celula_brinquedo(mapa, a.celula(p.0, p.1), p) == k
                })
            };
            assert!(alcanca(evento), "Sem acesso em {mapa} a {evento}");
            if (148..=150).contains(&mapa) {
                for k in 81..=83 {
                    assert!(
                        alcanca(k),
                        "Sem acesso à porta {k} de {mapa} depois das lutas"
                    )
                }
            }
            if mapa >= 148 {
                let (d, i) = c.porta_brinquedo(mapa, 51).unwrap();
                assert!(ilha.area(d).unwrap().spawn(i).is_some());
            }
        }
        let ns = presentes(&mut c, 144, 1, 8, 0);
        assert!(ns.is_empty());
        c.marcar(214);
        let a = ilha.area(144).unwrap();
        let ns = presentes(&mut c, 144, 1, 8, 0);
        assert_eq!(ns.len(), 3);
        for n in &ns {
            assert!(
                acessivel_desde(a, &ns, *n, a.spawn(0).unwrap()),
                "Praça {}",
                n.id
            )
        }
    }
    #[test]
    fn brinquedos_sorteio_persistente_dano_e_retorno_livre() {
        let mut j = partida_savana();
        let mut escolhas = [false; 3];
        for seed in 1..=96 {
            let c = &mut j.f.campanha;
            c.sorte = seed;
            c.entrar(147);
            c.entrar(148);
            let portas = |c: &Campanha| {
                (81..=83)
                    .filter(|&k| c.porta_brinquedo(148, k).is_some())
                    .collect::<Vec<_>>()
            };
            let p = portas(c);
            assert_eq!(p.len(), 1);
            escolhas[(p[0] - 81) as usize] = true;
            let mut copia = restaurar(c);
            copia.entrar(148);
            assert_eq!(portas(&copia), p);
            copia.marcar(270);
            assert_eq!(portas(&copia).len(), 3);
            j.f.pv = 1;
            j.f.max = 5200;
            assert!(cena_brinquedo(&mut j, 148, 81 + (p[0] - 80) % 3, true));
            assert_eq!(j.f.pv, 1);
        }
        assert_eq!(escolhas, [true; 3])
    }
    #[test]
    fn brinquedos_fantasia_e_engrenagem_com_mochila_cheia() {
        use crate::bolsa::{mudar, quantidade, receber};
        let mut j = partida_savana();
        j.f.amigo = 3;
        assert!(fantasia(&mut j));
        assert!(matches!(j.pc.brinquedo, EventoBrinquedo::Fora));
        j.f.campanha.falas.clear();
        j.pc.fantasia=None;
        let terminar=|j:&mut crate::jogo::Jogo|{
            let mut s=crate::som::Som::silencioso();
            for _ in 0..1200{
                if j.pc.tinmon.is_none(){return;}
                let tecla=crate::janela::Teclas{novas:crate::janela::OK,..Default::default()};
                assert!(animar_tinmon(j,tecla,1./30.,&mut s));
            }
            panic!("Tinmon não concluiu a conversa");
        };
        assert!(tinmon(&mut j));
        terminar(&mut j);
        assert!(j.f.campanha.porta_brinquedo(147, 81).is_none());
        j.f.amigo = 14;
        assert!(tinmon(&mut j));
        assert!(!j.f.campanha.flag(349));
        terminar(&mut j);
        assert_eq!(j.f.campanha.porta_brinquedo(147, 81), Some((148, 0)));
        for i in 0..32 {
            if !receber(&mut j.f, i, 1) {
                break;
            }
        }
        j.f.campanha.mudar(271, 6);
        assert!(derrotar_urso(&mut j).is_some());
        assert_eq!(quantidade(&j.f, 120), 0);
        assert_eq!(j.f.campanha.prosperidade(), 0);
        j.f.campanha = restaurar(&j.f.campanha);
        continuar(&mut j.f.campanha);
        assert!(mudar(&mut j.f, 0, -1));
        assert!(caixas(&mut j));
        continuar(&mut j.f.campanha);
        assert_eq!(quantidade(&j.f, 120), 1);
        assert!(derrotar_urso(&mut j).is_none());
        assert!(tinmon(&mut j));
        assert_eq!(quantidade(&j.f, 120), 0);
        assert_eq!(j.f.campanha.prosperidade(),0);
        terminar(&mut j);
        assert!(tinmon(&mut j));
        terminar(&mut j);
        assert_eq!(j.f.campanha.prosperidade(), 3);
        assert_eq!(restaurar(&j.f.campanha).prosperidade(), 3);
        assert!(!fantasia(&mut j))
    }
    #[test]
    fn tinmon_recusa_bis_e_retorno_sem_repetir_creditos() {
        use crate::janela::{BAIXO, CLICK, OK, Teclas, VOLTAR};
        use crate::jogo::Modo;
        let mut j=partida_savana();
        let mut s=crate::som::Som::silencioso();
        j.f.amigo=14;
        j.f.campanha.entrar(146);
        j.f.campanha.marcar(349);
        j.f.campanha.marcar(270);
        let tecla=|novas|Teclas{novas,..Default::default()};
        let andar=|j:&mut crate::jogo::Jogo,tecla:Teclas,s:&mut crate::som::Som|{
            assert!(animar_tinmon(j,tecla,1./30.,s));
        };
        // O resgate sem a peça não concede o convite.
        assert!(tinmon(&mut j));
        assert_eq!(j.pc.tinmon.unwrap().i,16);
        for _ in 0..200 {
            if j.pc.tinmon.is_none(){break;}
            andar(&mut j,tecla(OK),&mut s);
        }
        assert!(j.pc.tinmon.is_none() && !j.f.campanha.flag(350));
        assert_eq!(j.f.campanha.prosperidade(),0);
        assert!(crate::bolsa::receber(&mut j.f,120,1));
        assert!(tinmon(&mut j));
        for _ in 0..1200 {
            if j.pc.tinmon.is_none(){break;}
            andar(&mut j,tecla(OK),&mut s);
        }
        assert!(j.pc.tinmon.is_none() && j.f.campanha.coral_formado);
        assert_eq!(j.f.campanha.prosperidade(),3);
        let mut atores=vec![];
        j.f.campanha.elenco_brinquedos(146,&mut atores);
        assert_eq!(atores.len(),4);
        assert_eq!(atores[1].p,HAGU_TIN);
        for (i,&n) in atores.iter().enumerate().skip(1){
            assert!(falar_brinquedo(&mut j,146,n));
            assert_eq!(j.pc.tinmon.unwrap().i,32+i as u8);
            for _ in 0..3 {andar(&mut j,tecla(OK),&mut s);}
            assert!(j.pc.tinmon.is_none());
        }
        j.f.campanha.entrar(144);
        j.f.campanha.entrar(146);
        assert!(!j.f.campanha.coral_formado);
        for escolha in [0,1,2,3] {
            assert!(tinmon(&mut j));
            assert_eq!(j.pc.tinmon.unwrap().i,19);
            andar(&mut j,tecla(OK),&mut s);
            assert_eq!(j.pc.tinmon.unwrap().i,20);
            assert!(matches!(j.pc.brinquedo,EventoBrinquedo::Coral));
            match escolha {
                0=>andar(&mut j,tecla(VOLTAR),&mut s),
                1=>{
                    andar(&mut j,tecla(BAIXO),&mut s);
                    andar(&mut j,tecla(OK),&mut s);
                }
                2=>{
                    andar(&mut j,Teclas{mouse:(0,0),..tecla(CLICK)},&mut s);
                    assert_eq!(j.pc.tinmon.unwrap().i,20);
                    andar(&mut j,Teclas{mouse:(760,374),..tecla(CLICK)},&mut s);
                }
                _=>andar(&mut j,tecla(OK),&mut s),
            }
            if escolha>=2{
                let f=j.pc.tinmon.unwrap();
                assert!(f.bis && f.musica && f.movimento);
                assert_eq!(f.duracao(),if escolha==2 {100.}else{10.});
                let mut falas=vec![];
                for _ in 0..500{
                    let Some(a)=j.pc.tinmon else {break};
                    if !a.movimento{falas.push(a.i);}
                    andar(&mut j,tecla(OK),&mut s);
                }
                assert_eq!(falas,[4,5,6,7,8,9]);
            }
            assert!(j.pc.tinmon.is_none());
            assert_eq!(j.modo,Modo::Atlas);
            assert_ne!(j.faixa(),crate::som::VITROLA);
            assert_eq!(j.f.campanha.prosperidade(),3);
            assert_eq!(crate::bolsa::quantidade(&j.f,120),0);
        }
    }
    #[test]
    fn brinquedos_guardas_entram_juntos_depois_da_fala() {
        let mut j = partida_savana();
        j.f.amigo = 14;
        j.f.minutos = 480.;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        for (a, qtd) in [(150, 2), (149, 2), (148, 3)] {
            let ns = presentes(&mut j.f.campanha, a, 1, 8, 0);
            assert_eq!(ns.iter().filter(|n| n.combate).count(), qtd);
            let n = ns[1];
            let outros = crate::grupo::no_campo(n, &ns, &j.f, n.p, n.p, ilha.area(a).unwrap(), 0);
            assert_eq!(outros.len(), qtd - 1);
            assert!(falar_brinquedo(&mut j, a, n));
            assert!(j.luta.is_none());
            j.pc.brinquedo = EventoBrinquedo::Grupo(a, n, outros, n.p);
            assert!(avancar_brinquedo(
                &mut j,
                crate::janela::Teclas {
                    novas: crate::janela::OK,
                    ..Default::default()
                }
            ));
            assert_eq!(j.luta.take().unwrap().oponentes().len(), qtd);
        }
    }
    #[test]
    fn brinquedos_troca_de_cartas_e_fichas_de_duelo() {
        let mut j = partida_savana();
        let mut cartas = vec![0u8; 66];
        for i in [19, 24, 57] {
            cartas[i] = 1
        }
        j.f.campanha = serde_json::from_value(
            serde_json::json!({"flags":[214,350],"album":{"copias":cartas}}),
        )
        .unwrap();
        let n = presentes(&mut j.f.campanha, 144, 1, 12, 0)[0];
        let tecla = |novas| crate::janela::Teclas {
            novas,
            ..Default::default()
        };
        for k in [crate::janela::COMPARAR, crate::janela::OK] {
            assert!(falar_brinquedo(&mut j, 144, n));
            assert!(avancar_brinquedo(&mut j, tecla(k)));
            for i in [19, 24, 57] {
                assert_eq!(
                    j.f.campanha.album.qtd(i),
                    if k == crate::janela::OK { 0 } else { 1 }
                )
            }
        }
        assert_eq!(crate::bolsa::quantidade(&j.f, 107), 1);
        for (a, id, pv, bits) in [
            (148, 84, 2600, 1200),
            (149, 76, 4000, 1400),
            (150, 98, 3100, 4500),
            (151, 70, 5200, 3500),
        ] {
            assert_eq!(adversario(a, id).is_some(), a == 151);
            let f = j.f.campanha.adversario(a, id).unwrap();
            assert_eq!((f.pv, f.bits), (pv, bits));
            assert_eq!(f.pesos.iter().sum::<i32>(), 100);
        }
    }
    #[test]
    fn lago_caminhos_as_varas_e_aos_besouros() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut c = Campanha::default();
        for (a, cel) in [
            (6, 81),
            (8, 82),
            (165, 51),
            (165, 82),
            (141, 81),
            (105, 81),
            (106, 81),
            (107, 81),
            (107, 83),
            (108, 84),
            (108, 85),
        ] {
            let mut ns = presentes(&mut c, a, 1, 8, 0);
            ns.retain(|n| !n.combate);
            alcanca_celula(&ilha, a, &ns, cel)
        }
        for id in [107, 108] {
            let a = ilha.area(id).unwrap();
            let ns = presentes(&mut c, id, 1, 8, 0);
            assert_eq!(ns.len(), 3);
            for n in &ns {
                assert!(
                    acessivel_desde(a, &ns, *n, a.spawn(0).unwrap()),
                    "{} {:?}",
                    id,
                    n.p
                );
            }
        }
    }
    #[test]
    fn lago_merito_debita_uma_vez_e_preserva_album() {
        let mut j = partida_savana();
        let ok = crate::janela::Teclas {
            novas: crate::janela::OK,
            ..Default::default()
        };
        j.f.campanha.album = serde_json::from_value(serde_json::json!({"copias":[1,3]})).unwrap();
        for i in 1..=3 {
            j.pc.lago = EventoLago::Entregar;
            assert!(avancar_lago(&mut j, ok));
            assert_eq!(j.f.campanha.merito, i * 100);
        }
        assert!(j.f.campanha.album.ofertas_lago().is_empty());
        j.f.campanha = restaurar(&j.f.campanha);
        for _ in 0..2 {
            j.pc.lago = EventoLago::Premios;
            j.escolha = dados()
                .lago
                .premios
                .iter()
                .position(|x| x.0 == 117)
                .unwrap();
            avancar_lago(&mut j, ok);
            assert_eq!(j.f.campanha.merito, 0);
            assert_eq!(j.f.campanha.vara(), Some(1));
            j.f.campanha.merito = 0;
        }
        j.f.campanha.merito = 300;
        avancar_lago(&mut j, ok);
        assert_eq!(j.f.campanha.merito, 300);
        assert_eq!(restaurar(&j.f.campanha).vara(), Some(1));
    }
    #[test]
    fn lago_guardiao_pedidos_e_credito_unico() {
        let mut j = partida_savana();
        let ok = crate::janela::Teclas {
            novas: crate::janela::OK,
            ..Default::default()
        };
        for id in [21, 18, 16] {
            j.pc.lago = EventoLago::Guardiao;
            j.escolha = 1;
            assert!(!j.f.sabe(id));
            avancar_lago(&mut j, ok);
            assert!(j.f.sabe(id));
            j.f.campanha.falas.clear();
        }
        j.pc.lago = EventoLago::Guardiao;
        j.escolha = 2;
        avancar_lago(&mut j, ok);
        assert_eq!(crate::bolsa::quantidade(&j.f, 91), 1);
        assert!(!j.f.campanha.recrutou(10));
        j.f.campanha.falas.clear();
        for _ in 0..2 {
            j.pc.lago = EventoLago::Guardiao;
            j.escolha = 0;
            avancar_lago(&mut j, ok);
            assert_eq!(j.f.campanha.prosperidade(), 2);
            assert_eq!(crate::bolsa::quantidade(&j.f, 115), 1);
            j.f.campanha.falas.clear();
        }
    }
    #[test]
    fn lago_besouros_exigem_resposta_e_arena() {
        let mut j = partida_savana();
        for (a, n, flag, etapa) in [
            (107, 141, 219, EventoLago::Kabuteri),
            (108, 169, 251, EventoLago::Kuwa),
        ] {
            for op in [0, 1, 1] {
                let ns = presentes(&mut j.f.campanha, a, 1, 8, 0);
                let alvo = ns
                    .iter()
                    .find(|i| i.id == n && i.p == encontro(a, n).unwrap().ator.p)
                    .unwrap();
                j.modo = crate::jogo::Modo::Atlas;
                assert!(falar_lago(&mut j, a, *alvo));
                j.f.campanha.falas.clear();
                if a == 107 && !j.f.campanha.recrutou(5) {
                    assert_eq!(j.pc.lago, EventoLago::Fora);
                    j.f.campanha.marcar(205);
                    continue;
                }
                assert_eq!(j.pc.lago, etapa);
                j.escolha = op;
                avancar_lago(
                    &mut j,
                    crate::janela::Teclas {
                        novas: crate::janela::OK,
                        ..Default::default()
                    },
                );
                assert!(!j.f.campanha.flags.contains(&flag));
                while j.f.campanha.proxima_fala().is_some() {}
                assert_eq!(j.f.campanha.flags.contains(&flag), op == 1);
                if op == 1 {
                    break;
                }
            }
            assert_eq!(presentes(&mut j.f.campanha, a, 1, 8, 0).len(), 2)
        }
    }
    #[test]
    fn inverno_caminhos_e_portais() {
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut c = Campanha::default();
        for warp in &dados().inverno.portais {
            let d = ilha.area(warp.destino).unwrap();
            assert!(
                d.spawn(warp.entrada).is_some(),
                "Destino inválido em {}/{}",
                warp.area,
                warp.celula
            );
        }
        for (id, k, cel) in [
            (90, 2, 120),
            (94, 0, 52),
            (97, 0, 51),
            (97, 0, 52),
            (98, 0, 53),
            (98, 0, 52),
            (99, 0, 81),
            (99, 0, 84),
            (100, 0, 52),
            (100, 1, 51),
            (101, 0, 52),
            (101, 0, 53),
            (101, 0, 54),
            (101, 0, 55),
            (102, 0, 51),
            (102, 0, 52),
            (103, 0, 52),
            (103, 0, 53),
            (132, 0, 113),
            (134, 0, 51),
        ] {
            let a = ilha.area(id).unwrap();
            let mut ns = presentes(&mut c, id, 1, 12, 0);
            // O jogador pode eliminar adversários em corredores.
            ns.retain(|n| !n.combate);
            assert!(
                percorre(a, &ns, a.spawn(k).unwrap(), |p| a.celula(p.0, p.1) == cel),
                "Falha no acesso a {id}/{k}/{cel}"
            );
        }
        // FRZL15 tem duas margens desconectadas. A saída 111 e o
        // balcão de Mojyamon pertencem à entrada sul de FRZL13/113.
        let praia = ilha.area(134).unwrap();
        let ns = presentes(&mut c, 134, 1, 12, 0);
        let sul = praia.spawn(1).unwrap();
        let norte = praia.spawn(0).unwrap();
        let mojya = ns.iter().find(|n|n.id==170).copied().unwrap();
        assert!(acessivel_desde(praia,&ns,mojya,sul));
        assert!(!acessivel_desde(praia,&ns,mojya,norte));
        assert!(percorre(praia,&ns,sul,|p| praia.saida(p.0,p.1).is_some_and(|s| s.gatilho==111)));
        c.marcar(133);
        for id in [133, 137] {
            let a = ilha.area(id).unwrap();
            let ns = presentes(&mut c, id, 1, 12, 0);
            assert_eq!(ns.len(), if id == 133 { 2 } else { 1 });
            for n in &ns {
                assert!(
                    acessivel_desde(a, &ns, *n, a.spawn(0).unwrap()),
                    "Sem acesso a {} em {} {:?}",
                    n.id,
                    id,
                    n.p
                )
            }
        }
    }
    #[test]
    fn inverno_estatua_requer_pista_e_luz() {
        let mut j = partida_savana();
        assert!(j.dados.vacina(3) && !j.dados.vacina(17));
        assert!(j.f.campanha.bloqueio_gelo(92, 97, false).is_some());
        assert!(j.f.campanha.bloqueio_gelo(92, 97, true).is_none());
        assert!(!cena_gelo(&mut j, 97, 52, true));
        fn avancar(j:&mut crate::jogo::Jogo) {
            let k=crate::janela::Teclas {novas:crate::janela::OK,..Default::default()};
            if !avancar_gelo(j,k) && !crate::original::continuacao(j) {
                j.modo=crate::jogo::Modo::Atlas;
            }
        }
        assert!(cena_gelo(&mut j,97,51,false));
        assert!(j.f.campanha.bloqueio_gelo(97,98,true).is_some());
        avancar(&mut j);
        assert!(!j.f.campanha.flags.contains(&324));
        avancar(&mut j);
        assert!(j.f.campanha.flags.contains(&324));
        assert!(cena_gelo(&mut j,97,52,false));
        avancar(&mut j);
        assert!(j.f.campanha.bloqueio_gelo(97,98,true).is_some());
        avancar(&mut j);
        assert!(j.f.campanha.bloqueio_gelo(97,98,true).is_none());
        assert!(j.f.campanha.estatua_gelo().is_some());
        assert!(!cena_gelo(&mut j,97,51,false));
        j.f.campanha.entrada_santuario(98,51);
        assert!(!cena_gelo(&mut j,97,0,false));
        assert!(cena_gelo(&mut j,102,52,false));
        for i in 1..=5 {
            assert_eq!(fase_santuario(&j),if i<5 {FaseSantuario::Luz} else {FaseSantuario::Escuro});
            assert!(j.f.campanha.brilho_gelo());
            avancar(&mut j);
        }
        assert!(!j.f.campanha.brilho_gelo());
        assert!(!cena_gelo(&mut j,102,52,true));
        j.f.campanha=restaurar(&j.f.campanha);
        assert!(j.f.campanha.estatua_gelo().is_none());
        for (de,porta) in [(101,54),(92,110),(98,53)] {
            j.f.campanha.entrada_santuario(de,porta);
            assert!(!cena_gelo(&mut j,97,0,false));
        }
        j.f.campanha.entrada_santuario(98,51);
        assert!(cena_gelo(&mut j,97,0,false));
        for i in 1..=14 {
            assert_eq!(fase_santuario(&j),match i {
                1|2=>FaseSantuario::Pedestal,14=>FaseSantuario::Anuncio,_=>FaseSantuario::Angemon
            });
            assert!(!j.f.campanha.recrutou(20));
            assert_eq!(j.f.campanha.prosperidade(),0);
            avancar(&mut j);
        }
        assert!(j.f.campanha.recrutou(20));
        j.f.campanha.entrada_santuario(98,51);
        assert!(!cena_gelo(&mut j,97,0,false));
        assert_eq!(j.f.campanha.prosperidade(),2);
    }
    #[test]
    fn inverno_resgate_so_uma_vez() {
        let mut j = partida_savana();
        let c = &mut j.f.campanha;
        for r in &dados().inverno.frio {
            for id in [3, 5, 21, 17, 22, 23, 37] {
                c.parceiro(id);
                assert_eq!(
                    c.resgate_gelo(r.area, r.celula),
                    matches!(id, 3 | 5) || id == 21 && r.area != 134
                );
            }
        }
        c.parceiro(3);
        assert!(c.resgate_gelo(88, 53) && !c.resgate_gelo(88, 51));
        assert!(c.bloqueio_gelo(94, 137, true).is_some());
        assert!(!cena_gelo(&mut j, 88, 53, false));
        j.f.campanha.marcar(133);
        assert!(!restaurar(&j.f.campanha).resgate_gelo(88, 53));
    }
    #[test]
    fn inverno_tres_ordens_de_permutas_e_credito_unico() {
        for ultimo in 0..3 {
            let mut j = partida_savana();
            for k in 1..=3 {
                let n = (ultimo + k) % 3;
                let m = &dados().inverno.trocas[n];
                j.f.campanha.entrar(m.ator.area);
                assert!(oferecer_gelo(&mut j, n));
                for i in 0..3 {
                    let (item, premio) = (m.ofertas[i], m.premios[i]);
                    assert!(crate::bolsa::receber(&mut j.f, item, 1));
                    let q = crate::bolsa::quantidade(&j.f, premio);
                    trocar_gelo(&mut j, n, i);
                    assert_eq!(crate::bolsa::quantidade(&j.f, premio), q + 1);
                    assert!(!j.f.campanha.recrutou(52));
                    let ok = || crate::janela::Teclas { novas: crate::janela::OK, ..Default::default() };
                    assert!(avancar_gelo(&mut j, ok()));
                    if k == 3 && i == 2 {
                        for _ in 0..2 {
                            assert!(avancar_gelo(&mut j, ok()));
                        }
                        assert_eq!(j.pc.saida_mojyamon, Some(0.));
                        let fim = if ultimo == 2 { 65. } else { 60. };
                        let mut som = crate::som::Som::silencioso();
                        assert!(animar_mojyamon(&mut j, ok(), (fim - 1.)/20., &mut som));
                        assert!(!j.f.campanha.flag(252) && !j.f.campanha.flag(m.partida));
                        assert_eq!(j.pc.saida_mojyamon, Some(fim - 1.));
                        assert!(animar_mojyamon(&mut j, ok(), 0.05, &mut som));
                        assert_eq!(j.pc.saida_mojyamon, None);
                        assert_eq!(j.pc.inverno, EventoGelo::Anuncio { posto: n });
                        assert_eq!(j.f.campanha.prosperidade(), 0);
                        assert!(avancar_gelo(&mut j, ok()));
                    }
                    assert_eq!(j.f.campanha.recrutou(52), k == 3 && i == 2);
                    j.f.campanha = restaurar(&j.f.campanha);
                }
            }
            assert_eq!(j.f.campanha.trocas_feitas(), 9);
            assert_eq!(j.f.campanha.prosperidade(), 2);
            assert!(!oferecer_gelo(&mut j, ultimo));
            let outro = (ultimo + 1) % 3;
            let m = &dados().inverno.trocas[outro];
            j.f.campanha.entrar(m.ator.area);
            assert!(oferecer_gelo(&mut j, outro));
            assert!(crate::bolsa::receber(&mut j.f, m.ofertas[0], 1));
            trocar_gelo(&mut j, outro, 0);
            assert_eq!(j.f.campanha.prosperidade(), 2);
            assert_eq!(
                j.f.campanha
                    .flags
                    .iter()
                    .filter(|n| (107..=109).contains(*n))
                    .count(),
                1
            );
        }
    }
    #[test]
    fn inverno_permutas_nao_perdem_itens() {
        let mut j = partida_savana();
        j.f.campanha.entrar(134);
        assert!(oferecer_gelo(&mut j, 0));
        trocar_gelo(&mut j, 0, 0);
        assert_eq!(j.f.campanha.trocas_feitas(), 0);
        assert!(crate::bolsa::receber(&mut j.f, 44, 1));
        assert!(crate::bolsa::receber(&mut j.f, 1, 99));
        let antes = serde_json::to_vec(&j.f).unwrap();
        trocar_gelo(&mut j, 0, 0);
        assert_eq!(antes, serde_json::to_vec(&j.f).unwrap());
        assert!(crate::bolsa::mudar(&mut j.f, 1, -1));
        trocar_gelo(&mut j, 0, 0);
        assert_eq!(j.f.campanha.trocas_feitas(), 1);
        assert_eq!(crate::bolsa::quantidade(&j.f, 1), 99);
    }
    fn partida_savana() -> crate::jogo::Jogo {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = crate::jogo::Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.comida = 0;
        j.f.bolsa = crate::bolsa::vazia();
        j
    }
    #[test]
    fn academia_verde_moradores_e_placas_seguem_o_roteiro() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let a = ilha.area(112).unwrap();
        for flags in [&[][..], &[219][..], &[251][..], &[219, 251][..]] {
            let mut j = partida_savana();
            j.pc.posicao = Some((112, a.spawn(0).unwrap()));
            for &flag in flags { j.f.campanha.marcar(flag); }
            let ns = presentes(&mut j.f.campanha, 112, 3, 8, 0);
            let pontos = j.f.campanha.prosperidade();
            for (id, flag) in [(141, 219), (169, 251)] {
                let ativo = flags.contains(&flag);
                assert_eq!(ns.iter().filter(|n| n.id == id).count(), usize::from(ativo));
                if ativo {
                    let n = *ns.iter().find(|n| n.id == id).unwrap();
                    assert!(!n.combate && a.livre(n.p.0, n.p.1));
                    assert!(acessivel_desde(a, &ns, n, a.spawn(0).unwrap()));
                    assert!(matches!(j.f.campanha.interagir(112, id), Some(Fala(_))));
                    assert_eq!(j.f.campanha.proxima_fala().unwrap().0, id);
                    assert!(j.f.campanha.proxima_fala().is_none());
                } else {
                    assert!(j.f.campanha.interagir(112, id).is_none());
                }
            }
            for i in 0..6 {
                j.pc.posto = i;
                let placa = crate::original::posto_treino(&j);
                if flags.len() == 2 {
                    let celula = [85, 81, 84, 83, 82, 86][i];
                    assert!(percorre(a, &ns, a.spawn(0).unwrap(), |p| a.celula(p.0, p.1) == celula));
                }
                assert_eq!(placa.contains("revisada"), flags.contains(&219));
            }
            assert_eq!(j.f.campanha.prosperidade(), pontos);
        }
    }

    #[test]
    fn savana_banana_dourada_so_debita_na_entrega() {
        let mut j = partida_savana();
        let c = &mut j.f.campanha;
        c.marcar(242);
        assert!(!presentes(c, 9, 1, 13, 0).iter().any(|n| n.id == 162));
        c.marcar(258);
        let ns = presentes(c, 9, 1, 13, 0);
        assert_eq!(ns.len(), 1);
        assert_eq!(ns[0].id, 162);
        let ilha = Ilha::nova(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let a = ilha.area(9).unwrap();
        assert!(acessivel_desde(a, &ns, ns[0], a.spawn(0).unwrap()));
        j.f.jogador = "Diego".into();
        use crate::bolsa::{quantidade, receber};
        use crate::janela::{Teclas, CIMA, OK, COMPARAR};
        use crate::jogo::Modo;
        use CenaEtemon::Vendedor;
        let conversar = |j: &mut crate::jogo::Jogo| {
            assert!(falar_savana(j, 9, 162));
            for i in 0..=3 {
                assert_eq!(j.f.campanha.fala_etemon(),Some((Vendedor,i)));
                assert_eq!(j.autor, "Etemon");
                if i == 2 { assert_eq!(j.fala, "Ei, Diego!"); }
                fechar_fala_etemon(j, false);
            }
            if j.f.dinheiro >= 50000 {
                for i in 4..=6 {
                    assert_eq!(j.f.campanha.fala_etemon(),Some((Vendedor,i)));
                    fechar_fala_etemon(j, false);
                }
                assert_eq!(j.f.campanha.fala_etemon(),Some((Vendedor,7)));
            }
        };
        j.f.dinheiro = 49999;
        conversar(&mut j);
        assert_eq!(j.modo,Modo::Atlas);
        assert_eq!(j.f.campanha.fala_etemon(),None);
        assert_eq!(j.f.dinheiro, 49999);
        j.f.dinheiro = 50000;
        conversar(&mut j);
        fechar_fala_etemon(&mut j, true);
        assert_eq!(j.f.campanha.fala_etemon(),Some((Vendedor,11)));
        fechar_fala_etemon(&mut j, false);
        assert_eq!(j.f.dinheiro,50000);
        assert_eq!(quantidade(&j.f,109),0);
        let mut lote = partida_savana();
        lote.f = j.f.clone();
        assert!(receber(&mut lote.f,109,99));
        conversar(&mut lote);
        fechar_fala_etemon(&mut lote,false);
        assert_eq!(lote.f.campanha.fala_etemon(),Some((Vendedor,8)));
        assert_eq!((lote.f.dinheiro,quantidade(&lote.f,109)),(50000,99));
        for id in 0..10 {
            assert!(receber(&mut j.f, id, 2));
        }
        let ordem = j.f.ordem_itens.clone();
        let mut s = crate::som::Som::silencioso();
        for cancelar in [true,false] {
            conversar(&mut j);
            fechar_fala_etemon(&mut j, false);
            assert_eq!(j.f.campanha.fala_etemon(),Some((Vendedor,9)));
            fechar_fala_etemon(&mut j, false);
            assert_eq!(j.modo,Modo::Bolsa);
            assert_eq!((j.f.dinheiro,quantidade(&j.f,109)),(50000,0));
            assert!(!terminar_banana(&mut j,Some((0,1))));
            let teclas: &[u32] = if cancelar { &[COMPARAR] } else { &[OK,CIMA,OK] };
            for &novas in teclas {
                crate::bolsa::atualizar(&mut j,Teclas { novas, ..Default::default() },&mut s);
            }
            if cancelar {
                assert_eq!(j.modo,Modo::Atlas);
                assert_eq!(j.f.ordem_itens,ordem);
                assert_eq!((j.f.dinheiro,quantidade(&j.f,109)),(50000,0));
            }
        }
        assert_eq!(j.f.campanha.fala_etemon(),Some((Vendedor,10)));
        assert!(!terminar_banana(&mut j,Some((0,2))));
        fechar_fala_etemon(&mut j,false);
        assert_eq!((j.f.dinheiro,quantidade(&j.f,109)),(0,1));
        assert_eq!(quantidade(&j.f,0),0);
        assert_eq!(quantidade(&j.f,1),2);
    }
    fn paginas_leomon(j: &mut crate::jogo::Jogo, cena: CenaLeomon, paginas: &[u8]) {
        for (n, &i) in paginas.iter().enumerate() {
            assert_eq!(j.f.campanha.fala_leomon(), Some((cena, i)));
            assert_eq!(avancar_leomon(j), n + 1 < paginas.len());
        }
        assert!(j.f.campanha.fala_leomon().is_none());
    }

    #[test]
    fn savana_pedra_unica_bolsa_cheia_e_entrega() {
        use crate::bolsa::{mudar, quantidade, receber};
        use CenaLeomon::*;
        let mut j = partida_savana();
        for id in 0..10 {
            assert!(receber(&mut j.f, id, 1));
        }
        // LEOM01/52 não exige o panorama anterior nem o resgate.
        j.f.campanha.campo(113, 52, 1);
        assert!(cena_savana(&mut j, 113, 52, false));
        assert_eq!(j.f.campanha.fala_leomon(), Some((Pedra, 0)));
        assert!(avancar_leomon(&mut j));
        assert!(!j.f.campanha.tabuleta_visivel());
        for i in 1..=4 {
            assert_eq!(j.f.campanha.fala_leomon(), Some((Pedra, i)));
            assert!(avancar_leomon(&mut j));
        }
        assert_eq!(j.modo, crate::jogo::Modo::Bolsa);
        let voltar = crate::janela::Teclas {
            novas: crate::janela::VOLTAR,
            ..Default::default()
        };
        crate::bolsa::atualizar(&mut j, voltar, &mut crate::som::Som::silencioso());
        assert_eq!(j.modo, crate::jogo::Modo::Atlas);
        assert!(j.f.campanha.fala_leomon().is_none());
        assert!(!j.f.campanha.flag(135));
        assert!(j.f.campanha.tabuleta_visivel());
        assert_eq!(quantidade(&j.f, 118), 0);
        assert!(!cena_savana(&mut j, 113, 52, false));
        assert!(mudar(&mut j.f, 3, -1));
        assert!(cena_savana(&mut j, 113, 52, true));
        assert_eq!(quantidade(&j.f, 118), 1);
        assert!(!j.f.campanha.flag(135));
        assert!(!cena_savana(&mut j, 113, 52, true));
        paginas_leomon(&mut j, Pedra, &[5]);
        assert!(j.f.campanha.flag(135));
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        assert!(!j.f.campanha.tabuleta_visivel());
        assert_eq!(quantidade(&j.f, 118), 1);
        assert!(!cena_savana(&mut j, 113, 52, true));
        j.f.campanha.campo(78, 51, 1);
        assert!(!falar_savana(&mut j, 78, 166));
        assert!(j.f.campanha.interagir(78, 166).is_none());
        assert_eq!(quantidade(&j.f, 118), 1);
        j.f.campanha.campo(76, 52, 1);
        assert!(!cena_savana(&mut j, 76, 52, false));
        assert!(j.f.campanha.flag(338));
        assert!(!cena_savana(&mut j, 76, 51, false));
        j.f.campanha.campo(74, 0, 1);
        j.f.campanha.campo(76, 51, 1);
        assert!(!j.f.campanha.flag(338));
        assert!(cena_savana(&mut j, 76, 51, false));
        assert!(j.f.campanha.em_resgate());
        assert!(!j.f.campanha.flag(196));
        j.f.campanha.creditar_resgate();
        assert!(j.f.campanha.flag(196));
        assert!(presentes(&mut j.f.campanha, 76, 1, 12, 51).is_empty());
        for i in 0..3 {
            assert_eq!(j.f.campanha.fala_leomon(), Some((Resgate, i)));
            assert!(avancar_leomon(&mut j));
        }
        assert_eq!(j.autor, "???");
        paginas_leomon(&mut j, Resgate, &[3, 4, 5, 6, 7, 8, 9, 10]);
        assert!(!j.f.campanha.em_resgate());
        assert!(presentes(&mut j.f.campanha, 76, 1, 12, 51).is_empty());
        assert!(!cena_savana(&mut j, 76, 51, false));
        j.f.campanha.campo(78, 51, 1);
        assert!(cena_savana(&mut j, 78, 51, false));
        assert!(!j.f.campanha.flag(189));
        j.f.campanha.creditar_convite();
        assert!(j.f.campanha.flag(189));
        for i in 0..=4 {
            assert_eq!(j.f.campanha.fala_leomon(), Some((Convite, i)));
            assert_eq!(quantidade(&j.f, 118), 1);
            assert!(avancar_leomon(&mut j));
        }
        assert_eq!(quantidade(&j.f, 118), 0);
        for i in 8..=15 {
            assert_eq!(j.f.campanha.fala_leomon(), Some((Convite, i)));
            assert_eq!(j.f.campanha.prosperidade(), 0);
            let ns = presentes(&mut j.f.campanha, 78, 1, 12, 51);
            assert_eq!(ns.iter().any(|n| n.id == 166), i < 15);
            assert_eq!(avancar_leomon(&mut j), i < 15);
        }
        assert_eq!(j.f.campanha.prosperidade(), 2);
        assert!(!falar_savana(&mut j, 78, 166));
        assert!(restaurar(&j.f.campanha).recrutou(48));
    }

    #[test]
    fn savana_descarte_exige_confirmacao_reabre_e_entrega_uma_vez() {
        use crate::bolsa::{quantidade, receber};
        use crate::janela::{Teclas, BAIXO, CIMA, COMPARAR, DIR, OK};
        use crate::jogo::Modo;
        use CenaLeomon::Pedra;
        let mut j = partida_savana();
        let mut s = crate::som::Som::silencioso();
        let mut teclas = |j: &mut crate::jogo::Jogo, botoes: &[u32]| {
            for &novas in botoes {
                assert_eq!(j.modo, Modo::Bolsa);
                crate::bolsa::atualizar(j, Teclas { novas, ..Default::default() }, &mut s);
            }
        };
        assert!(receber(&mut j.f, 115, 1)); // Flauta azul, protegida
        assert!(receber(&mut j.f, 38, 4)); // pilha de carne, fora de f.bolsa
        for id in 0..8 {
            assert!(receber(&mut j.f, id, 2));
        }
        let ordem = j.f.ordem_itens.clone();
        j.f.campanha.campo(113, 52, 1);
        assert!(cena_savana(&mut j, 113, 52, false));
        for i in 0..=4 {
            assert_eq!(j.f.campanha.fala_leomon(), Some((Pedra, i)));
            assert!(avancar_leomon(&mut j));
        }
        // Item-chave, resposta padrão Não, recuo na confirmação e na grade.
        teclas(&mut j, &[OK, DIR, OK, OK, OK, BAIXO, COMPARAR, COMPARAR]);
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.f.ordem_itens, ordem);
        assert_eq!(j.f.comida, 4);
        assert_eq!(quantidade(&j.f, 115), 1);
        assert_eq!(quantidade(&j.f, 118), 0);
        assert!(j.f.campanha.tabuleta_visivel());
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        j.f.campanha.campo(113, 52, 1);
        assert!(!cena_savana(&mut j, 113, 52, false));
        assert!(cena_savana(&mut j, 113, 52, true));
        assert_eq!(j.f.campanha.fala_leomon(), Some((Pedra, 4)));
        assert!(avancar_leomon(&mut j));
        // A pilha precisa continuar idêntica à que foi mostrada.
        teclas(&mut j, &[DIR, OK, CIMA]);
        assert!(receber(&mut j.f, 38, 1));
        teclas(&mut j, &[OK]);
        assert_eq!(j.f.comida, 5);
        assert_eq!(quantidade(&j.f, 118), 0);
        teclas(&mut j, &[OK, CIMA, OK]);
        assert_eq!(j.modo, Modo::Conversa);
        assert_eq!(j.f.comida, 0);
        assert_eq!(quantidade(&j.f, 118), 1);
        assert_eq!(j.f.ordem_itens[1], 118);
        for id in 0..8 {
            assert_eq!(quantidade(&j.f, id), 2);
        }
        assert_eq!(quantidade(&j.f, 115), 1);
        assert!(!j.f.campanha.flag(135));
        assert!(!terminar_tabuleta(&mut j, Some((0, 2))));
        paginas_leomon(&mut j, Pedra, &[5]);
        assert!(j.f.campanha.flag(135));
        assert!(!cena_savana(&mut j, 113, 52, true));
    }

    #[test]
    fn savana_descarte_por_clique_separa_selecao_e_autorizacao() {
        use crate::bolsa::{quantidade, receber};
        use crate::janela::{Teclas, CLICK};
        use crate::jogo::Modo;
        let mut j = partida_savana();
        for id in 0..10 {
            assert!(receber(&mut j.f, id, 2));
        }
        let mut s = crate::som::Som::silencioso();
        let mut clicar = |j: &mut crate::jogo::Jogo, mouse| {
            crate::bolsa::atualizar(j, Teclas { novas: CLICK, mouse, ..Default::default() }, &mut s);
        };
        j.f.campanha.campo(113, 52, 1);
        assert!(cena_savana(&mut j, 113, 52, false));
        for _ in 0..5 {
            assert!(avancar_leomon(&mut j));
        }
        clicar(&mut j, (944, 533));
        assert_eq!(j.modo, Modo::Atlas);
        assert!(cena_savana(&mut j, 113, 52, true));
        assert!(avancar_leomon(&mut j));
        clicar(&mut j, (245, 96));
        clicar(&mut j, (245, 96)); // duplo clique na pilha não confirma
        clicar(&mut j, (245, 215)); // Não
        assert_eq!(quantidade(&j.f, 0), 2);
        assert_eq!(quantidade(&j.f, 118), 0);
        clicar(&mut j, (245, 96));
        clicar(&mut j, (245, 165)); // Sim
        assert_eq!(j.modo, Modo::Conversa);
        assert_eq!(quantidade(&j.f, 0), 0);
        assert_eq!(quantidade(&j.f, 118), 1);
        paginas_leomon(&mut j, CenaLeomon::Pedra, &[5]);
    }

    #[test]
    fn savana_descarte_nao_perde_item_se_mochila_antiga_excede_limite() {
        use crate::bolsa::{quantidade, receber};
        let mut j = partida_savana();
        j.f.original = false;
        for id in 0..11 {
            assert!(receber(&mut j.f, id, 1));
        }
        j.f.original = true;
        j.f.campanha.campo(113, 52, 1);
        assert!(cena_savana(&mut j, 113, 52, false));
        for _ in 0..5 {
            assert!(avancar_leomon(&mut j));
        }
        assert_eq!(j.modo, crate::jogo::Modo::Bolsa);
        let antes = serde_json::to_vec(&j.f).unwrap();
        assert!(!terminar_tabuleta(&mut j, Some((0, 1))));
        assert_eq!(serde_json::to_vec(&j.f).unwrap(), antes);
        assert!(terminar_tabuleta(&mut j, None));
        assert_eq!(quantidade(&j.f, 0), 1);
        assert_eq!(quantidade(&j.f, 118), 0);
        assert!(j.f.campanha.tabuleta_visivel());
    }

    #[test]
    fn savana_convite_repetido_e_panorama_unico() {
        use CenaLeomon::*;
        let mut j = partida_savana();
        j.f.campanha.marcar(196);
        j.f.campanha.campo(78, 51, 1);
        assert!(cena_savana(&mut j, 78, 51, false));
        paginas_leomon(&mut j, Convite, &[0, 1, 2, 3, 4, 5, 6, 7]);
        j.f.campanha = restaurar(&j.f.campanha);
        j.f.campanha.campo(78, 51, 1);
        assert!(!cena_savana(&mut j, 78, 51, false));
        assert!(falar_savana(&mut j, 78, 166));
        paginas_leomon(&mut j, Convite, &[16, 5, 6, 7]);
        assert!(!j.f.campanha.flag(248));
        j.f.campanha.campo(114, 0, 1);
        assert!(falar_savana(&mut j, 114, 158));
        paginas_leomon(&mut j, Mineiro, &[0]);
        j.f.campanha.campo(113, 51, 1);
        assert!(cena_savana(&mut j, 113, 51, false));
        assert!(!j.f.campanha.flag(134));
        paginas_leomon(&mut j, Monumento, &[0]);
        assert!(j.f.campanha.flag(134));
        assert!(!cena_savana(&mut j, 113, 51, false));
        assert!(cena_savana(&mut j, 113, 52, false));
        paginas_leomon(&mut j, Pedra, &[0, 1, 2, 3, 5]);
        j.f.campanha.campo(78, 51, 2);
        assert!(!cena_savana(&mut j, 78, 51, false));
        assert!(falar_savana(&mut j, 78, 166));
        assert_eq!(crate::bolsa::quantidade(&j.f, 118), 1);
        paginas_leomon(&mut j, Convite, &[16, 8, 9, 10, 11, 12, 13, 14, 15]);
        assert_eq!(crate::bolsa::quantidade(&j.f, 118), 0);
        assert_eq!(j.f.campanha.prosperidade(), 2);
        assert!(!avancar_leomon(&mut j));
    }
    #[test]
    fn savana_emboscada_de_etemon_limites_e_credito() {
        let mut j = partida_savana();
        // Uma cidade fixa com 49 pontos. Novos moradores não devem
        // liberar a emboscada antes da chegada de Agumon neste teste.
        for flag in [
            246, 232, 217, 204, 218, 231, 250, 237, 239, 255, 213, 227, 205, 258, 222, 249, 245,
            236, 233, 209, 238, 241, 211, 234, 235, 224, 221,
        ] {
            j.f.campanha.marcar(flag);
        }
        assert_eq!(j.f.campanha.prosperidade(), 49);
        j.f.campanha.campo(3, 51, 1);
        assert!(!cena_savana(&mut j, 3, 51, false));
        j.f.campanha.marcar(203);
        assert_eq!(j.f.campanha.prosperidade(), 50);
        assert!(cena_savana(&mut j, 3, 51, false));
        assert!(j.f.campanha.vitoria(3, 162).is_none());
        use crate::janela::{Teclas,OK};
        use CenaEtemon::{Arvore, Inscricao};
        let mut s = crate::som::Som::silencioso();
        for (pv,sobra) in [(60,1),(711,409)] {
            j.f.max = 1009;
            j.f.pv = pv;
            assert_eq!(j.f.campanha.fala_etemon(),Some((Arvore,0)));
            assert!(animar_etemon(&mut j,Teclas::default(),30.,&mut s));
            let ok = Teclas { novas: OK, ..Default::default() };
            assert!(animar_etemon(&mut j,ok,0.05,&mut s));
            assert_eq!(j.f.campanha.fala_etemon(),Some((Arvore,1)));
            assert!(animar_etemon(&mut j,ok,0.05,&mut s));
            assert_eq!(j.pc.cena_etemon.unwrap().fim,42.);
            for (dt,esperado) in [(0.55,pv),(0.05,sobra),(1.45,sobra)] {
                assert!(animar_etemon(&mut j,ok,dt,&mut s));
                assert!(j.luta.is_none());
                assert_eq!(j.f.pv,esperado);
            }
            assert!(animar_etemon(&mut j,ok,0.05,&mut s));
            assert_eq!(j.f.pv,sobra);
            let l = j.luta.take().unwrap();
            assert_eq!(l.oponentes().len(),1);
            assert_eq!(l.ativo().id,162);
            let a = j.f.campanha.adversario(3,162).unwrap();
            assert_eq!((a.pv,a.pm,a.atq,a.def,a.vel,a.int,a.bits),(5600,5600,700,580,530,600,7777));
            assert_eq!(a.golpes,[44,47,42,92]);
            assert_eq!(a.pesos,[40,20,30,10]);
            if pv == 60 {
                assert!(j.f.campanha.retorno_etemon());
                assert!(j.f.campanha.vitoria(3,162).is_none());
                assert!(!cena_savana(&mut j,3,51,false));
                j.f.campanha.campo(3,0,1);
                j.f.campanha.campo(3,51,1);
                assert!(cena_savana(&mut j,3,51,false));
            }
        }
        assert!(j.f.campanha.vitoria(3, 162).is_some());
        assert!(!j.f.campanha.retorno_etemon());
        assert!(j.f.campanha.vitoria(3, 162).is_none());
        assert!(crate::original::continuacao(&mut j));
        for i in 2..=6 {
            assert_eq!(j.f.campanha.fala_etemon(),Some((Arvore,i)));
            assert_eq!(j.f.campanha.prosperidade(),50);
            assert!(!j.f.campanha.flag(242));
            if i == 4 { j.pc.tempo_fala = 0.85; }
            if i == 5 { assert_eq!(j.pc.tempo_fala,0.85); }
            fechar_fala_etemon(&mut j,false);
        }
        assert_eq!(j.f.campanha.prosperidade(), 53);
        assert!(!cena_savana(&mut j, 3, 51, false));
        assert!(restaurar(&j.f.campanha).flag(242));
        j.f.campanha.campo(3,81,1);
        assert!(cena_savana(&mut j,3,81,true));
        for i in 0..=1 {
            assert_eq!(j.f.campanha.fala_etemon(),Some((Inscricao,i)));
            fechar_fala_etemon(&mut j,false);
        }
        assert!(j.f.campanha.etemon_partiu);
        assert_eq!(j.f.campanha.fala_etemon(),None);
        j.f.campanha.campo(1,0,1);
        assert!(!j.f.campanha.etemon_partiu);
    }

    #[test]
    fn savana_inscricao_nao_exige_prosperidade_e_nao_ativa_a_emboscada() {
        let mut j = partida_savana();
        j.f.campanha.campo(3,81,1);
        assert!(!cena_savana(&mut j,3,81,false));
        assert!(cena_savana(&mut j,3,81,true));
        assert_eq!(j.pc.cena_etemon.unwrap().fim,20.);
        let hp = j.f.pv;
        for i in 0..=2 {
            assert_eq!(j.f.campanha.fala_etemon(),Some((CenaEtemon::Inscricao,i)));
            fechar_fala_etemon(&mut j,false);
        }
        assert_eq!(j.f.pv,hp);
        assert!(j.luta.is_none() && !j.f.campanha.flag(242));
        assert_eq!(j.f.campanha.fala_etemon(),None);
    }
    #[test]
    fn canion_encontros_na_ordem_do_disco() {
        let mut c = Campanha::default();
        assert!(!c.rumor());
        for f in [203, 231, 209, 246, 204] {
            c.marcar(f);
        }
        assert!(c.rumor());
        assert!(c.flags.contains(&124) && !c.flags.contains(&197));
        while c.proxima_fala().is_some() {}
        c.marcar(103);
        assert!(c.rumor());
        while c.proxima_fala().is_some() {}
        for (a, ids, vida) in [
            (43, [154, 3, 3], [3600, 900, 900]),
            (48, [154, 3, 3], [4000, 1100, 1100]),
            (143, [154, 139, 112], [4400, 1800, 4500]),
            (25, [3, 3, 154], [500, 500, 3600]),
        ] {
            c.entrar(a);
            assert!(c.perseguicao(a));
            assert!(c.vitoria_bando(a, ids).is_none());
            c.briga(a);
            while c.mais_falas() { c.proxima_fala(); }
            let g = c.grupo_roteiro(a, ids[0]).unwrap();
            assert_eq!(g.map(|n| n.id), ids);
            assert_eq!(g.map(|n| c.adversario(a, n.id).unwrap().pv), vida);
            assert!(c.vitoria_bando(a, [154, 139, 3]).is_none());
            assert!(c.vitoria_bando(a, ids).is_some());
            assert!(c.vitoria_bando(a, ids).is_none());
            while c.proxima_fala().is_some() {}
            assert!(!c.perseguicao(a));
            if a == 43 {
                c.marcar(200);
            }
            if a == 48 {
                c.entrar(37);
                assert_eq!(c.plataforma(), 39);
                c.entrar(39);
                c.grito();
                assert!(!c.flag(182));
                while c.proxima_fala().is_some() {}
                assert!(c.flag(182));
                c.entrar(37);
                c.entrar(48);
                assert_eq!(c.plataforma(), 127);
                let ns = presentes(&mut c, 127, 1, 12, 0);
                assert!(ns.iter().any(|n| n.id == 155))
            }
            c = restaurar(&c)
        }
        assert!(c.recrutou(34));
        assert!(c.flags.contains(&150));
    }
    #[test]
    fn canion_tesouros_do_disco() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let mut c = Campanha::default();
        for f in [175, 198, 200, 150, 224] {
            c.marcar(f);
        }
        assert_eq!(dados().canion.baus.len(), 15);
        let mut chao = Vec::new();
        for b in &dados().canion.baus {
            let a = ilha.area(b.area).unwrap();
            let ns = presentes(&mut c, b.area, 1, 8, 0);
            assert!(
                (0..=2)
                    .filter_map(|k| a.spawn(k))
                    .any(|p| percorre(a, &ns, p, |q| distancia(q, b.p) < 44.)),
                "baú {} em {}",
                b.flag,
                b.area
            );
            chao.clear();
            c.baus_canion(b.area, &mut chao);
            c.baus_canion(b.area, &mut chao);
            if b.area == 127 {
                assert!(chao.is_empty());
                continue;
            }
            assert_eq!(chao.iter().filter(|q| q.pos == b.p).count(), 1);
            c.abrir_bau(chao.iter().find(|q| q.pos == b.p).unwrap());
            c = restaurar(&c);
            chao.clear();
            c.baus_canion(b.area, &mut chao);
            assert!(!chao.iter().any(|q| q.pos == b.p));
        }
    }
    #[test]
    fn canion_acesso_aos_elevadores_e_cais() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        for h in [8, 22] {
            let mut c = Campanha::default();
            for f in [124, 197, 200, 175, 176, 181, 182, 150, 224] {
                c.marcar(f);
            }
            for (a, k, cel) in [
                (36, 0, 53),
                (43, 0, 51),
                (38, 0, 82),
                (41, 2, 81),
                (48, 0, 51),
                (37, 3, 81),
                (48, 1, 51),
                (129, 0, 51),
                (135, 0, 81),
                (142, 2, 81),
                (152, 1, 81),
                (204, 0, 55),
                (25, 0, 51),
            ] {
                let t = ilha.area(a).unwrap();
                let ns = presentes(&mut c, a, 1, h, 0);
                let p = t.spawn(k).unwrap_or_else(|| panic!("entrada {a}"));
                assert!(
                    percorre(t, &ns, p, |q| if a == 204 {
                        c.dica_canion(204, 0, t.grade(q.0, q.1)).is_some()
                    } else {
                        t.celula(q.0, q.1) == cel
                    }),
                    "evento {a} {cel} {h}h"
                );
            }
            for (a, k, id) in [(127, 1, 155), (204, 0, 43)] {
                let t = ilha.area(a).unwrap();
                let ns = presentes(&mut c, a, 1, h, 0);
                assert!(
                    acessivel_desde(
                        t,
                        &ns,
                        *ns.iter().find(|n| n.id == id).unwrap(),
                        t.spawn(k).unwrap()
                    ),
                    "ator {a} {id} {h}"
                );
            }
        }
    }
    #[test]
    fn fabrica_turnos_sao_por_entrada() {
        for m in [0, 5, 6, 714, 715, 720, 725, 726, 1434, 1435, 1439] {
            let mut c = Campanha::default();
            c.turno_fabrica(155, m);
            let ns = presentes(&mut c, 155, 1, m / 60, 0);
            let guarda = (6..715).contains(&(m % 720));
            assert_eq!(
                ns.iter().filter(|n| n.id == 92 && !n.combate).count(),
                if guarda { 2 } else { 0 },
                "{m}"
            );
            c.turno_fabrica(155, (m + 100) % 1440);
            assert_eq!(c.fiscalizacao(), guarda);
            c.entrar(161);
            c.turno_fabrica(155, 400);
            assert!(!restaurar(&c).fiscalizacao());
        }
    }

    #[test]
    fn fabrica_duelos_e_reparo() {
        use CenaFabrica::*;
        let mut c = Campanha::default();
        assert_eq!(adversario(160, 161).unwrap().pv, 5700);
        assert_eq!(adversario(220, 135).unwrap().pv, 200);
        c.entrar(160);
        assert!(c.vitoria(160, 161).is_none());
        c.mudar(344, 1);
        c.trecho_fabrica(Pane, &dados().fabrica.giromon.falas, 0..6);
        while c.mais_falas() { c.proxima_fala(); }
        assert_eq!(c.fala_fabrica(), Some((Pane, 5)));
        assert!(c.vitoria(160, 161).is_some());
        assert!(!c.recrutou(41));
        assert!(c.vitoria(160, 161).is_none());
        while c.mais_falas() { c.proxima_fala(); }
        assert_eq!(c.fala_fabrica(), Some((Pane, 7)));
        assert!(!c.flag(344));
        c.concluir_pane();
        assert!(c.flag(344));
        assert!(c.proxima_fala().is_none());
        c.entrar(220);
        c.mudar(211, 1);
        assert!(c.vitoria(220, 135).is_none());
        c.entrar(157);
        c.andromon();
        assert!(!c.flag(341));
        while c.proxima_fala().is_some() {}
        assert!(c.flags.contains(&341));
        c.entrar(220);
        c.mudar(211, 1);
        c.trecho_fabrica(Numemon, &encontro(220, 135).unwrap().falas, 0..4);
        while c.mais_falas() { c.proxima_fala(); }
        assert!(c.vitoria(220, 135).is_some());
        assert!(c.vitoria(220, 135).is_none());
        for i in 4..=14 {
            assert!(c.proxima_fala().is_some());
            assert_eq!(c.fala_fabrica(), Some((Numemon, i)));
            assert_eq!(c.prosperidade(), 0);
            let mut elenco = vec![];
            c.elenco_fabrica(220, &mut elenco);
            if i == 14 {
                assert!(elenco.is_empty());
            } else {
                assert_eq!(elenco[0].p, (635.035, 338.742));
            }
        }
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.prosperidade(), 1);
        c.entrar(157);
        c.andromon();
        assert!(!c.flag(328));
        while c.proxima_fala().is_some() {}
        assert!(c.flags.contains(&328));
        for f in [231, 209, 236, 205] {
            c.entrar(180);
            assert_eq!(c.computador(), 160);
            c.entrar(157);
            c.marcar(f);
        }
        c.entrar(180);
        c = restaurar(&c);
        assert_eq!(c.computador(), 159);
        c.entrar(157);
        c.andromon();
        assert!(!c.flag(330));
        while c.proxima_fala().is_some() {}
        assert!(c.flags.contains(&330));
        assert!(!c.recrutou(40));
        c.andromon();
        assert!(!c.recrutou(40));
        while c.proxima_fala().is_some() {}
        assert!(c.recrutou(40));
        let soma = c.prosperidade();
        c.andromon();
        while c.proxima_fala().is_some() {}
        assert_eq!(c.prosperidade(), soma);
        c.entrar(159);
        c.trecho_fabrica(Restaurado, &encontro(159, 161).unwrap().falas, 0..8);
        while c.mais_falas() { c.proxima_fala(); }
        assert_eq!(c.fala_fabrica(), Some((Restaurado, 7)));
        assert!(!c.recrutou(41));
        assert!(c.proxima_fala().is_none());
        assert_eq!(c.prosperidade(), soma + 3);
        for e in &dados().encontros {
            c.marcar(e.flag);
        }
        assert_eq!(c.prosperidade(), pontos_implementados());
        assert_eq!(c.galeria_sul(), 126);
    }

    #[test]
    fn fabrica_caminhos_com_elenco() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        for h in [8, 22] {
            let mut c = Campanha::default();
            for (id, k, alvo, portas) in [
                (155, 1, 92, vec![51]),
                (157, 0, 160, vec![51]),
                (160, 0, 161, vec![51]),
                (158, 0, 0, vec![81, 82, 110]),
                (162, 0, 92, vec![]),
                (220, 0, 135, vec![51]),
                (159, 0, 161, vec![]),
            ] {
                if id == 159 {
                    c.marcar(329);
                    c.marcar(209);
                }
                let a = ilha.area(id).unwrap();
                let ns = presentes(&mut c, id, 1, h, 0);
                let p = a.spawn(k).unwrap_or_else(|| panic!("entrada {id}"));
                if alvo != 0 {
                    let n = *ns
                        .iter()
                        .find(|n| n.id == alvo && !n.combate)
                        .unwrap_or_else(|| panic!("ator {id}"));
                    assert!(acessivel_desde(a, &ns, n, p), "personagem {id} {h}");
                }
                for porta in portas {
                    assert!(
                        percorre(a, &ns, p, |q| a.celula(q.0, q.1) == porta),
                        "porta {porta} em {id} {h}"
                    );
                }
                if matches!(id, 159 | 160 | 162) {
                    let saida = if id == 162 {
                        (341., 496.)
                    } else {
                        (614., 739.)
                    };
                    assert!(
                        percorre(a, &ns, p, |q| distancia(q, saida) < 32.),
                        "volta {id}"
                    );
                }
            }
        }
    }
    #[test]
    fn da_cidade_ate_cada_encontro() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let ilha = Ilha::nova(&dir);
        let elenco = Elenco::novo(&dir);
        let mut chegadas = std::collections::HashMap::from([(204usize, (417.901, 381.540))]);
        let mut fila = VecDeque::from([204usize]);
        while let Some(area) = fila.pop_front() {
            for s in &ilha.area(area).unwrap().saidas {
                if let std::collections::hash_map::Entry::Vacant(v) = chegadas.entry(s.destino) {
                    v.insert(s.chegada);
                    fila.push_back(s.destino);
                }
            }
        }
        let mut c = Campanha::default();
        for e in dados().encontros.iter().filter(|e| {
            !matches!(
                e.especie,
                5 | 58
                    | 53
                    | 54
                    | 22
                    | 45
                    | 49
                    | 25
                    | 33
                    | 36
                    | 9
                    | 38
                    | 11
                    | 40
                    | 41
                    | 21
                    | 24
                    | 34
                    | 35
                    | 42
                    | 48
                    | 8
                    | 28
                    | 20
                    | 23
                    | 10
                    | 19
                    | 51
                    | 52
                    | 6 | 7 | 12 | 56 // Confrontos do cume verificados no desfecho.
                    | 26 // A cela depende das portas e dos duelos testados em mansao_*.
                    | 47 // A loja GCAN11 tem teste de entrada e turno próprio.
                    | 14 // Há três Tinmon. O caminho e a entrega são testados em brinquedos_*.
            )
        }) {
            let (area, id) = (e.ator.area, e.ator.id);
            assert!(
                chegadas.contains_key(&area),
                "Sem ligação da cidade a {}",
                e.nome
            );
            let a = ilha.area(area).unwrap();
            c.entrar(area);
            c.sorte = 1;
            for h in [5, 12] {
                if id == 168 && h != 5 {
                    continue;
                }
                let mut ns = elenco.em(area, h);
                c.povoar_hora(area, h, &mut ns);
                assert_eq!(ns.iter().filter(|n| n.id == id).count(), 1);
                let n = *ns.iter().find(|n| n.id == id).unwrap();
                for outro in ns.iter().filter(|n| n.id != id) {
                    assert!(
                        distancia(n.p, outro.p) >= separacao(n.id, outro.id),
                        "Sobreposição: {}",
                        e.nome
                    );
                }
                assert!(acessivel(a, &ns, n), "Inacessível: {} {}h", e.nome, h);
                assert!(
                    acessivel_desde(a, &ns, n, chegadas[&area]),
                    "Sem caminho da entrada a {} {}h",
                    e.nome,
                    h
                );
                if id == 152 {
                    assert!(!n.combate)
                }
            }
            if (area,id)==(134,57) {
                // Chegar ao ator não concede prosperidade. O teste percurso_curling
                // executa as partidas e volta à praça pelo controle de campo.
                assert!(c.interagir(area,id).is_none());
                assert!(!c.recrutou(id));
                continue;
            }
            if id == 152 {
                assert!(c.alimentar(area, id))
            }
            if (area, id) == (117, 168) {
                assert!(c.iniciar_kokatorimon());
                assert!(c.proxima_fala().is_some());
                assert_eq!(c.inimigo_kokatorimon().unwrap().id, id);
                assert!(c.vitoria(area, id).is_some());
                while c.proxima_fala().is_some() {}
            }
            // Os três convites raros agora têm escolha e anúncio próprios.
            if let Some(cena) = CenaRaro::do_mapa(area).filter(|c| c.id() == id) {
                assert!(c.convidar_raro(cena));
                while c.mais_falas() { assert!(c.proxima_fala().is_some()); }
                assert_eq!(c.aceitar_raro(cena).unwrap().id, id);
                assert!(c.vitoria(area, id).is_some());
                while c.mais_falas() { assert!(c.proxima_fala().is_some()); }
                assert_eq!(c.fala_raro(), Some((cena, cena.anuncio())));
                c.credito_raro(cena, false);
                assert_eq!(c.recrutou(id), cena != CenaRaro::Mamemon);
                c.credito_raro(cena, true);
                c.raro = VisitaRaro::Partiu;
                assert!(c.recrutou(id));
            }
            for i in 0..if id == 157 {8} else {6} {
                if c.recrutou(id) { break; }
                match c.responder(area, id, id == 157 && i == 7).unwrap() {
                    Batalha => {
                        assert!(c.vitoria(area, id).is_some())
                    }
                    Fala(_) => {}
                }
                if (id == 157 && i == 7) || (id == 151 && i == 2) { while c.proxima_fala().is_some() {} }
                if c.recrutou(id) {
                    break;
                }
            }
            assert!(c.recrutou(id), "Falhou: {}", e.nome);
            while c.proxima_fala().is_some() {}
            let mut ns = elenco.em(area, 5);
            c.povoar_hora(area, 5, &mut ns);
            assert!(!ns.iter().any(|n| n.id == id));
            assert!(c.vitoria(area, id).is_none());
            c = restaurar(&c);
        }
        assert_eq!(c.cidade().len(), 13);
        assert_eq!(c.prosperidade(), 21);
        for area in [204, 218] {
            let mut ns = elenco.em(area, 12);
            c.povoar_hora(area, 12, &mut ns);
            for n in &ns {
                assert!(
                    acessivel(ilha.area(area).unwrap(), &ns, *n),
                    "Sem acesso ao morador {}",
                    n.id
                );
            }
        }
    }
}
