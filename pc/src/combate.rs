//! Combate em tempo real de um parceiro contra até três adversários.
//! O relógio lógico de 30 Hz é independente da taxa de desenho da janela.
use crate::{
    atores::Atores,
    bolsa,
    janela::*,
    jogo::{Jogo, Modo},
    paisagem::{Camera, Surface},
    som::Som,
    tela::*,
};
use serde::Deserialize;
#[path = "distracao.rs"]
mod distracao;
use distracao::Distracao;
#[path = "efeitos.rs"]
mod efeitos;
use efeitos::{bonus, Estado, BOLHA};
type P = (f32, f32);
// O disco arredonda o desconto e o adicional em ordens diferentes
// ao conferir os PM e ao efetivar o gasto.
fn custo_parceiro(pm: i32, inteligencia: i32, debilitado: bool) -> (i32, i32) {
    let desconto = match inteligencia {
        999.. => 20,
        900.. => 15,
        800.. => 10,
        700.. => 5,
        _ => 0,
    };
    let ajustar = |v: i32| if debilitado { v + v / 2 } else { v };
    (
        ajustar(pm - pm * desconto / 100),
        ajustar(pm) * (100 - desconto) / 100,
    )
}
fn custo(j: &Jogo, lado: usize, golpe: &Golpe) -> (i32, i32) {
    if golpe.especial {
        (0, 0)
    } else if lado != 0 {
        (golpe.pm, golpe.pm)
    } else {
        custo_parceiro(
            golpe.pm,
            j.f.criacao.atributos[5],
            j.f.ferido() || j.f.doente(),
        )
    }
}
#[derive(Deserialize)]
pub struct Regras {
    fatores: [[i32; 7]; 7],
    golpes: Vec<Golpe>,
    especies: Vec<Especie>,
    npcs: Vec<Adversario>,
}
#[derive(Deserialize)]
struct Golpe {
    nome: String,
    poder: i32,
    pm: i32,
    tipo: usize,
    acerto: i32,
    chance: i32,
    efeito: u8,
    alcance: u8,
    especial: bool,
    distancia2: i32,
    invulnerabilidade: i32,
    aprendizado: [i32; 3],
}
#[derive(Deserialize)]
struct Especie {
    nivel: u8,
    afinidades: [usize; 3],
    golpes: [usize; 16],
}
#[derive(Deserialize)]
struct Adversario {
    area: usize,
    id: u32,
    p: [f32; 2],
    pv: i32,
    pm: i32,
    atq: i32,
    def: i32,
    vel: i32,
    int: i32,
    bits: i32,
    golpes: [usize; 4],
    pesos: [i32; 4],
}
#[derive(Clone, Copy)]
struct Combatente {
    estado: Estado,
    distracao: Distracao,
    base: [i32; 3],
    reforcos: u8,
    int: i32,
    atq: i32,
    def: i32,
    vel: i32,
    golpes: [usize; 4],
    pesos: [i32; 4],
    especial: usize,
    ritmo: i32,
    meta: i32,
    carga: i32,
    espera: i32,
    pausa_livre: bool,
}
impl Combatente {
    fn novo(
        r: &Regras,
        id: u32,
        atq: i32,
        def: i32,
        vel: i32,
        inteligencia: i32,
        sabe: impl Fn(usize) -> bool,
    ) -> Self {
        let lista = &r.especies[id as usize].golpes;
        let especial = lista
            .iter()
            .copied()
            .find(|&g| r.golpes.get(g).is_some_and(|t| t.especial && t.poder > 0))
            .unwrap_or(255);
        let mut golpes = [255; 4];
        let comum = |g: usize| g < 58 && (r.golpes[g].poder > 0 || bonus(g).is_some());
        for (i, g) in lista
            .iter()
            .copied()
            .filter(|&g| comum(g) && sabe(g))
            .take(3)
            .enumerate()
        {
            golpes[i] = g
        }
        if !golpes
            .iter()
            .any(|&g| g < 58 && g != 45 && r.golpes[g].poder > 0)
        {
            if let Some(&ataque) = lista
                .iter()
                .find(|&&g| g < 58 && g != 45 && r.golpes[g].poder > 0)
            {
                let slot = golpes[..3].iter().position(|&g| g == 255).unwrap_or(2);
                golpes[slot] = ataque;
            }
        }
        Self {
            estado: Estado::default(),
            distracao: Distracao::default(),
            base: [atq, def, vel],
            int: inteligencia,
            reforcos: match inteligencia {
                600.. => 5,
                400.. => 4,
                _ => (inteligencia.max(0) / 100 + 1) as u8,
            },
            atq,
            def,
            vel,
            golpes,
            pesos: [50, 20, 5, 0],
            especial,
            ritmo: 100,
            meta: (3000 - vel).max(1),
            carga: 0,
            espera: 0,
            pausa_livre: false,
        }
    }
    fn relogio(&mut self, par: bool) {
        if par && !self.distracao.ativa() {
            self.ritmo = (self.ritmo + 1 + self.vel / 100).min(100)
        }
        // O sorteio seguinte só é permitido no ciclo depois da saída da pausa.
        if self.espera == 0 {
            self.pausa_livre = false;
        }
        if self.espera > i32::from(self.distracao.ativa() || self.pausa_livre) {
            self.espera -= 1
        }
        self.carga = (self.carga + 1).min(self.meta)
    }
    fn pronto(&self) -> bool {
        self.carga >= self.meta && self.especial != 255
    }
}
impl Regras {
    pub fn novo(dir: &std::path::Path) -> Self {
        let v: Self = serde_json::from_slice(
            &std::fs::read(dir.join("dados/combate.json")).expect("Ausência dos golpes"),
        )
        .expect("Tabela de batalha");
        assert_eq!(v.especies.len(), 180);
        assert_eq!(v.golpes.len(), 122);
        v
    }
    fn dano(&self, move_id: usize, atq: i32, def: i32, alvo: u32, sorte: i32, carga: i32) -> i32 {
        let Some(g) = self.golpes.get(move_id) else {
            return (atq / 8).max(1);
        };
        let fator: i32 = self.especies[alvo as usize]
            .afinidades
            .iter()
            .map(|&tipo| {
                self.fatores
                    .get(g.tipo)
                    .and_then(|v| v.get(tipo))
                    .copied()
                    .unwrap_or(10)
            })
            .sum();
        let def = if move_id == 45 { 3 * def / 10 } else { def };
        let base = if g.especial {
            ((atq + g.poder) * fator / 30) * carga.max(40) / 40
        } else {
            fator * (g.poder + (atq - def).clamp(-500, 500) * g.poder / 500) / 30
        };
        (base * sorte / 100).clamp(1, 9999)
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Ordem {
    Livre,
    Atacar,
    Moderado,
    Afastar,
    Defender,
    Alvo,
    Tecnica(usize),
    Fugir,
}
impl Ordem {
    fn nome(self, l: &Duelo, r: &Regras) -> String {
        match self {
            Self::Livre => "Você decide",
            Self::Atacar => "Ataque",
            Self::Moderado => "Modere",
            Self::Afastar => "Distância",
            Self::Defender => "Defenda",
            Self::Tecnica(i) => &r.golpes[l.lados[0].golpes[i]].nome,
            Self::Alvo => "Mudar alvo",
            Self::Fugir => "Fugir",
        }
        .to_string()
    }
}
pub fn reequipar(j: &mut Jogo) {
    let mut op = aprendidos(j);
    if !op.iter().any(|(id, _, p, _)| *id != 45 && *p > 0) {
        if let Some(&g) = j.regras.especies[j.f.amigo as usize]
            .golpes
            .iter()
            .find(|&&g| g < 58 && g != 45 && j.regras.golpes[g].poder > 0)
        {
            j.f.aprender(g as u8);
            op = aprendidos(j)
        }
    }
    op.sort_by_key(|(id, _, p, _)| *id == 45 || *p <= 0);
    j.f.equipados = op.iter().take(3).map(|e| e.0).collect();
}
pub fn aprendidos(j: &Jogo) -> Vec<(usize, String, i32, i32)> {
    let mut resultado = vec![];
    for &i in &j.regras.especies[j.f.amigo as usize].golpes {
        if i < 58 && j.f.sabe(i as u8) {
            let g = &j.regras.golpes[i];
            if g.poder > 0 || bonus(i).is_some() {
                resultado.push((i, g.nome.clone(), g.poder, g.pm))
            }
        }
    }
    resultado
}
pub fn finalizador(j: &Jogo) -> Option<(&str, i32)> {
    j.regras.especies[j.f.amigo as usize]
        .golpes
        .iter()
        .filter_map(|&i| j.regras.golpes.get(i))
        .find(|g| g.especial && g.poder > 0)
        .map(|g| (g.nome.as_str(), g.poder))
}
/// Ficha individual. A posição de origem também distingue dois oponentes da mesma espécie.
pub struct Rival {
    pub id: u32,
    pos: P,
    pub pv: i32,
    pub max: i32,
    pm: i32,
    mpmax: i32,
    bits: i32,
}
impl Rival {
    fn novo(j: &Jogo, area: usize, id: u32, pos: P, ilha: Option<usize>) -> (Self, Combatente) {
        let r = &j.regras;
        let especial = ilha
            .filter(|_| j.f.original)
            .and_then(|area| j.f.campanha.adversario(area, id))
            .map(|n| Adversario {
                area,
                id,
                p: [pos.0, pos.1],
                pv: n.pv,
                pm: n.pm,
                atq: n.atq,
                def: n.def,
                vel: n.vel,
                int: n.int,
                bits: n.bits,
                golpes: n.golpes,
                pesos: n.pesos,
            });
        let dados = especial.as_ref().or_else(|| {
            r.npcs
                .iter()
                .filter(|n| n.id == id && n.area == area)
                .min_by_key(|n| crate::jogo::dist((n.p[0], n.p[1]), pos) as u32)
                .or_else(|| r.npcs.iter().find(|n| n.id == id))
        });
        // Os encontros do prólogo criado no PC incluem formas sem inimigo
        // equivalente na tabela do disco. Mantemos esses valores separados.
        let (vida, pm, bits, atq, def, vel) = dados
            .map(|n| (n.pv, n.pm, n.bits, n.atq, n.def, n.vel))
            .unwrap_or_else(|| {
                if id == 34 {
                    (485, 480, 100, 82, 56, 70)
                } else {
                    (400, 300, 100, 42, 42, 40)
                }
            });
        let mut inimigo =
            Combatente::novo(r, id, atq, def, vel, dados.map_or(0, |n| n.int), |_| true);
        if let Some(n) = dados {
            inimigo.especial = match n.golpes[3] {
                g @ 58..=112 if r.golpes[g].especial => g,
                _ => 255,
            };
            if n.golpes
                .iter()
                .any(|&g| r.golpes.get(g).is_some_and(|g| g.poder > 0))
            {
                inimigo.golpes = n.golpes;
                inimigo.pesos = n.pesos;
            }
        }
        (
            Self {
                id,
                pos,
                pv: vida.max(1),
                max: if j.f.original {
                    crate::campanha::adversario(area, id)
                        .map_or(vida.max(1), |n| n.pv.max(vida).max(1))
                } else {
                    vida.max(1)
                },
                pm,
                mpmax: pm,
                bits,
            },
            inimigo,
        )
    }
}

pub struct Duelo {
    pub solo: bool,
    copa: Option<Partida>,
    recado: Option<String>,
    socorro: u16,
    sem_alvo: bool,
    // (combatente, agressor). Não desviar uma resposta ao mudar a mira.
    contra: Option<(usize, usize)>,
    pub ilha: Option<usize>,
    pub indice: usize,
    // 0 é o parceiro, 1..=3 são posições estáveis da formação.
    rivais: Vec<Rival>,
    ativo: usize,
    foco: usize,
    anterior: Option<usize>,
    proximidade: Vec<usize>,
    pista: movimento::Pista,
    danos: [i32; 4],
    ganhos: RegistroGanhos,
    deltas: [i32; 6],
    pub acao: u8,
    pub tempo: f32,
    pub fase: u8,
    pub msg: String,
    pub pos: P,
    lados: Vec<Combatente>,
    ordens: Vec<Ordem>,
    ordem: Ordem,
    pub atual: usize,
    pub tipo: usize,
    quadro: u32,
    resto: f32,
    semente: u32,
    selecao: usize,
    nos_itens: bool,
    armado: bool,
    carga: i32,
    pub distancia: f32,
    pub alcance: f32,
    pub especial: bool,
    pub acertou: bool,
    pub defesa: bool,
    vez: usize,
    aprendido: Option<usize>,
    poderia_aprender: Option<usize>,
}
impl Duelo {
    pub fn novo(j: &Jogo, id: u32, pos: P, indice: usize, ilha: Option<usize>) -> Self {
        let r = &j.regras;
        let mut a = j.f.criacao.atributos;
        if j.f.ferido() || j.f.doente() {
            for v in &mut a[2..] {
                *v = *v * 4 / 5
            }
        }
        let mut amigo =
            Combatente::novo(r, j.f.amigo, a[2], a[3], a[4], a[5], |g| j.f.sabe(g as u8));
        if j.f.original && !j.f.equipados.is_empty() {
            let lista = aprendidos(j);
            let mut slots = [255; 4];
            for (i, &g) in
                j.f.equipados
                    .iter()
                    .filter(|&&g| lista.iter().any(|p| p.0 == g))
                    .take(3)
                    .enumerate()
            {
                slots[i] = g
            }
            if slots
                .iter()
                .any(|&g| g < 58 && g != 45 && r.golpes[g].poder > 0)
            {
                amigo.golpes = slots
            }
        }
        let area = ilha.unwrap_or([204, 218, 180, 112, 109, 0, 1, 2, 110, 111][j.f.m]);
        let (rival, inimigo) = Rival::novo(j, area, id, pos, ilha);
        let mut ordens = vec![Ordem::Livre];
        // Ordens são determinadas antes de aplicar a penalidade de doença.
        let int = j.f.criacao.atributos[5];
        if int >= 500 {
            for i in 0..3 {
                if !matches!(amigo.golpes[i], 45 | 255) {
                    ordens.push(Ordem::Tecnica(i))
                }
            }
        } else {
            if int >= 100 {
                ordens.push(Ordem::Atacar)
            }
            if int >= 200 {
                ordens.push(Ordem::Moderado)
            }
        }
        if int >= 300 {
            ordens.push(Ordem::Afastar)
        }
        if int >= 400 {
            ordens.push(Ordem::Defender)
        }
        if int >= 300 && j.f.original {
            ordens.push(Ordem::Alvo);
        }
        // DG.SCN liga a flag 1 antes de 0027 e desliga ao voltar da luta.
        if !(j.f.original && matches!((ilha,id), (Some(31),133) | (Some(72),151) | (Some(139),109) | (Some(9),175) | (Some(117),168) | (Some(3),162) | (Some(95),144)
            | (Some(12),173) | (Some(19),137) | (Some(153),149)
            | (Some(151),70) | (Some(68),90) | (Some(221),148) | (Some(254),172)
            | (Some(204),131) | (Some(247),130) | (Some(222),136) | (Some(225),115|174))) {
            ordens.push(Ordem::Fugir);
        }
        let mut l=Self {
            copa: None,
            solo: j.f.original && j.f.campanha.duelo_solo(area, id),
            recado: None,
            socorro: 0,
            sem_alvo: false,
            contra: None,
            ilha,
            indice,
            rivais: vec![rival],
            ativo: 1,
            foco: 1,
            anterior: None,
            proximidade: vec![1],
            pista: movimento::Pista::default(),
            danos: [0; 4],
            ganhos: RegistroGanhos::novo(j.f.pv),
            deltas: [0; 6],
            acao: 0,
            tempo: 0.,
            fase: 0,
            msg: "Seu parceiro age por conta própria".into(),
            pos,
            lados: vec![amigo, inimigo],
            ordens,
            ordem: Ordem::Livre,
            atual: 255,
            tipo: 255,
            quadro: 0,
            resto: 0.,
            semente: (id * 15831 + indice as u32) ^ j.f.minutos.to_bits(),
            selecao: 0,
            nos_itens: false,
            armado: false,
            carga: 0,
            distancia: 0.,
            alcance: 0.,
            especial: false,
            acertou: false,
            defesa: false,
            vez: 0,
            aprendido: None,
            poderia_aprender: None,
        };
        if j.f.original {l.abrir_pista(j)}
        l
    }
    fn aleatorio(&mut self, n: i32) -> i32 {
        self.semente = self.semente.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.semente >> 6) % (n.max(1) as u32)) as i32
    }
    pub(crate) fn quadro_distracao(&self, i: usize) -> Option<u8> {
        if i >= self.lados.len() || self.fase >= 3 || !self.vivo(i) {
            return None;
        }
        self.lados[i].distracao.quadro()
    }
    // No campo o ator escolhe a técnica ANTES de carregar. A pista
    // guarda a decisão até alcançar ritmo e distância de disparo.
    fn carga_no_campo(&self, j: &Jogo) -> bool {
        j.f.original && self.ilha.is_some() && !self.competicao()
    }
    fn tecnica(&mut self, j: &Jogo, i: usize) -> Option<usize> {
        let r = &j.regras;
        let pm = if i == 0 {
            j.f.pm
        } else {
            self.rivais[i - 1].pm
        };
        let c = self.lados[i];
        if c.estado.transformando() || self.lados[self.atacar_quem(i)].estado.transformando() {
            return None;
        }
        match self.condicao(i) {
            4 => return Some(BOLHA),
            3 => return None,
            _ => {}
        }
        let confuso = c.estado.confuso();
        if self.contra.is_some_and(|(ator, _)| ator == i) && !confuso {
            self.contra = None;
            return Some(45);
        }
        if !confuso && c.pronto() && (i != 0 || self.armado || self.solo) {
            return Some(c.especial);
        }
        if !confuso && i == 0 && matches!(self.ordem, Ordem::Afastar | Ordem::Defender) {
            return None;
        }
        let no_campo = self.carga_no_campo(j);
        // BTL_selectPartnerMove, modo 0. Inicialmente em MAYO00 pela
        // praça, onde há controle gravado do menu Você decide.
        let livre = no_campo && self.camera_da_praca() && i==0 && !confuso && self.ordem==Ordem::Livre;
        let mut possibilidades = Vec::new();
        let mut tem_tecnica = false;
        for (slot, &g) in c.golpes.iter().enumerate() {
            // BTL_selectEnemyMove conserva o peso do slot 0xff. Só
            // participa se há ao menos uma técnica utilizável.
            if livre && slot<3 && g==255 {
                possibilidades.push((255,0,5));
            } else if no_campo && i > 0 && !confuso && g == 255 && c.pesos[slot] > 0 {
                possibilidades.push((255, 0, c.pesos[slot]));
            }
            if let Some(t) = r.golpes.get(g) {
                if g != 45 && !t.especial && (t.poder > 0 || (t.alcance == 4 && c.reforcos > 0)) {
                    tem_tecnica |= t.poder > 0;
                    if custo(j, i, t).0 <= pm {
                        let vivos = self.sobreviventes() as i32;
                        let area = if i == 0 && c.int >= 200 && vivos >= 2 && t.alcance == 3 {
                            10 * vivos
                        } else {
                            0
                        };
                        possibilidades.push((g, t.poder, c.pesos[slot] + area))
                    }
                }
            }
        }
        if possibilidades.iter().all(|v| v.0 == 255) {
            // Apenas formas de cena sem técnica ofensiva têm o ataque básico de PC.
            if !tem_tecnica {
                return (c.ritmo >= 45).then_some(255);
            }
            self.lados[i].espera = 80;
            if i == 0 {
                self.msg = if c.pronto() {
                    "Sem PM para técnicas. Use E para o golpe final."
                } else {
                    if self.copa.is_some() { "Sem PM para técnicas. Aguarde o golpe final." }
                    else if self.ordens.last() == Some(&Ordem::Fugir) { "Sem PM para técnicas. Tab abre os itens. Esc seleciona Fugir." }
                    else { "Sem PM para técnicas. Tab abre os itens." }
                }
                .into();
            }
            return None;
        }
        if confuso {
            let sorte = self.aleatorio(possibilidades.len() as i32) as usize;
            let (g, poder, _) = possibilidades[sorte];
            return (c.ritmo >= poder.min(100)).then_some(g);
        }
        if i == 0 {
            match self.ordem {
                Ordem::Atacar => possibilidades.sort_by_key(|v| -v.1),
                Ordem::Moderado => possibilidades.sort_by_key(|v| r.golpes[v.0].pm),
                Ordem::Tecnica(s) => possibilidades.sort_by_key(|v| v.0 != c.golpes[s]),
                _ => {}
            }
        }
        if livre {
            // Ordenar somente para obter o nível de prioridade. A roleta
            // mantém as técnicas e os espaços vazios em ordem de slot.
            let mut potencias:Vec<_>=possibilidades.iter()
                .filter(|v| v.0!=255).map(|v| v.1).collect();
            potencias.sort_unstable_by(|a,b| b.cmp(a));
            potencias.dedup();
            let alvo=self.rivais[self.atacar_quem(0)-1].id;
            for (g,poder,peso) in &mut possibilidades {
                if *g==255 {continue;}
                let t=&r.golpes[*g];
                let id=if t.alcance==4 {j.f.amigo} else {alvo};
                let elemento=r.especies[id as usize].afinidades[0];
                let fator=r.fatores.get(t.tipo).and_then(|v|v.get(elemento));
                let adicional=match fator {
                    Some(20)=>10,Some(15)=>7,Some(10)=>5,Some(5)=>3,Some(2)=>1,_=>0,
                };
                let grupo=potencias.iter().position(|&p|p==*poder).unwrap();
                *peso=[50,20,5,0][grupo]+adicional;
            }
        }
        let mut escolha = possibilidades[0];
        if i != 0 || matches!(self.ordem, Ordem::Livre | Ordem::Alvo) {
            let mut sorte = self.aleatorio(possibilidades.iter().map(|v| v.2).sum());
            for par in possibilidades {
                if sorte < par.2 {
                    escolha = par;
                    break;
                }
                sorte -= par.2
            }
        }
        if escolha.0 == 255 {
            self.lados[i].pausa_livre = livre;
            self.lados[i].espera = 80;
            return None;
        }
        if no_campo || c.ritmo >= escolha.1.min(100) {
            Some(escolha.0)
        } else {
            None
        }
    }
    fn escolher(&mut self, j: &Jogo) {
        if self.quadro < 31 {
            return;
        }
        let total = self.lados.len();
        for k in 0..total {
            let i = (self.vez + k) % total;
            if !self.vivo(i) || self.lados[i].espera > 0 || self.lados[i].pausa_livre {
                continue;
            }
            if i == 0 {
                self.selecionar_alvo(j);
            }
            let outro = self.atacar_quem(i);
            let Some(g) = self.preparar_golpe(j, i, outro) else {
                continue;
            };
            let t = j.regras.golpes.get(g);
            self.tipo = t.map_or(255, |t| t.tipo);
            self.especial = t.is_some_and(|t| t.especial);
            self.alcance = t
                .map_or(0., |t| (t.distancia2.max(0) as f32).sqrt() / 850.)
                .clamp(0., 1.);
            if !j.f.original && i != 0
                && self.distancia > 0.5
                && self.alcance < 0.6
                && !self.especial
                && bonus(g).is_none()
                && !matches!(g, 45 | BOLHA)
                && self.quadro % 90 > 5
            {
                continue;
            }
            self.ativo = if i == 0 { outro } else { i };
            self.fase = if i == 0 { 1 } else { 2 };
            self.danos = [0; 4];
            self.tempo = 0.;
            self.atual = g;
            // O original gira e atira sem alvo em 7 de 10 sorteios da
            // confusão. Aqui se mantém o erro, sem girar a malha do atacante.
            self.sem_alvo =
                self.lados[i].estado.confuso() && bonus(g).is_none() && self.aleatorio(10) < 7;
            self.vez = (i + 1) % total;
            self.carga = 0;
            self.acertou = false;
            if self.especial {
                self.lados[i].carga = 0;
                if i == 0 {
                    self.armado = false;
                    self.carga = 40
                }
            }
            self.msg = format!(
                "{}   •   {}",
                j.nome(if i == 0 { j.f.amigo } else { self.ativo().id }),
                if g == BOLHA {
                    "Bolha"
                } else {
                    t.map_or("Corpo a corpo", |a| a.nome.as_str())
                }
            );
            return;
        }
    }
    pub(crate) fn aceita_comando_final(&self) -> bool {
        self.fase < 3 && self.socorro == 0 && self.lados[0].estado.obedece()
            && ((self.lados[0].pronto() && !self.armado)
                || (self.fase == 1 && self.especial && self.tempo < 0.4))
    }
    fn iniciar_gasto(&mut self, j: &mut Jogo) {
        if self.atual==22 && self.fisico() {self.iniciar_aurora();}
        if self.atual==50 && self.fisico() {self.iniciar_arremesso();}
        if self.atual==23 && self.fisico() {self.iniciar_lagrima();}
        if self.atual==14 && self.fisico() {self.iniciar_tempestade();}
        if self.atual==12 && self.fisico() {self.iniciar_estatica();}
        if self.atual==15 && self.fisico() {self.iniciar_furacao();}
        if self.atual==47 && self.fisico() {self.iniciar_mergulho();}
        if self.atual==1 && self.fisico() {self.iniciar_feixe();}
        if self.atual==19 && self.fisico() {self.iniciar_agulha();}
        if self.atual==9 && self.fisico() {self.iniciar_giro();}
        if self.atual==13 && self.fisico() {self.iniciar_vento();}
        if self.atual==10 && self.fisico() { self.iniciar_nuvem_eletrica(); }
        let i = self.atacante();
        let a = self.lados[i];
        let t = j.regras.golpes.get(self.atual);
        let pm = t.map_or(0, |g| custo(j, i, g).1);
        let conserva_pm = j.f.original && i != 0 && {
            let encontro=(self.ilha, self.rivais[i - 1].id);
            // Meltdown. Os três encontros de missão preservam os PM.
            // Em 249 o Vermilimon de campo efetivamente gasta 318.
            matches!(encontro, (Some(109), 3) | (Some(72), 151) | (Some(31), 133)
                | (Some(139), 109) | (Some(143), 112))
                || (self.atual==7 && matches!(encontro,
                    (Some(86),113) | (Some(222),136) | (Some(225),174)))
        };
        let saldo = if i == 0 {
            &mut j.f.pm
        } else {
            &mut self.rivais[i - 1].pm
        };
        // MAYO00, GIAS03, TUNN08, STIC02 e WaruSeadramon no grupo de Whamon
        // preservam os PM do rival. Gekomon em STIC01 gasta 42 PM.
        // Em TUNN08 o disco mantém 2800 nos quatro canais (4, 5, 44 e 61).
        if !conserva_pm {
            *saldo = (*saldo - pm).max(0);
        }
        if i == 0 {
            self.ganhos.ataques += 1;
        }
        if self.atual != BOLHA {
            self.lados[i].ritmo = (a.ritmo - t.map_or(45, |t| t.poder)).max(-155);
        }
        self.lados[i].espera = if self.atual == BOLHA {
            48
        } else if self.carga_no_campo(j) && self.duelo_simultaneo(j) {
            0 // O próprio clipe bloqueia o ator. A pausa começa no fim.
        } else {
            25
        };
        self.lados[i].carga = (self.lados[i].carga + a.meta * 2 / 50).min(a.meta);
    }
    fn acertar(&mut self, j: &mut Jogo, s: &mut Som) {
        self.iniciar_gasto(j);
        let i = self.atacante();
        let o = if i == 0 { self.ativo } else { 0 };
        let t = j.regras.golpes.get(self.atual);
        if let Some(pct) = bonus(self.atual) {
            let lado = &mut self.lados[i];
            lado.reforcos = lado.reforcos.saturating_sub(1);
            lado.reforcar(pct);
            self.acertou = true;
            self.msg = format!(
                "{}   •   Reforço ativo",
                j.nome(if i == 0 { j.f.amigo } else { self.ativo().id })
            );
            s.efeito(4);
            return;
        }
        // Um único custo por execução. Cada vítima tem defesa, afinidade,
        // esquiva e rolagem de condição próprias.
        let em_area = t.is_some_and(|g| g.alcance == 3);
        self.impacto(j, s, i, o);
        if i == 0 && self.rivais.len() > 1 && em_area && !self.sem_alvo {
            let principal = (self.msg.clone(), self.acertou);
            for alvo in 1..self.lados.len() {
                if alvo != o && self.vivo(alvo) {
                    self.impacto(j, s, i, alvo)
                }
            }
            (self.msg, self.acertou) = principal;
        }
    }
    fn impacto(&mut self, j: &mut Jogo, s: &mut Som, i: usize, o: usize) {
        let a = self.lados[i];
        let b = self.lados[o];
        // Em Charm Perfume e Rnd Spd Toss o alvo de um rival pode ser outro rival.
        // Usar a vítima para afinidade, defesa, aprendizado e desconto de PV.
        let alvo = if o != 0 {
            self.rivais[o - 1].id
        } else {
            j.f.amigo
        };
        let t = j.regras.golpes.get(self.atual);
        let acerto = t.map_or(100, |g| g.acerto);
        let evasao = acerto / 2 * (b.vel - a.vel / 10) / 999;
        let inevitavel = self.especial
            || self.em_ataque_simultaneo(o)
            || b.distracao.ativa()
            || b.ritmo <= 0
            || j.f.doente()
            || j.regras.especies[alvo as usize].nivel < 3
            || self.condicao(o) >= 3;
        let defesa = o == 0 && self.defesa && !inevitavel && b.estado.obedece();
        let chance = (acerto - evasao).clamp(0, 100);
        self.acertou = !defesa && !self.sem_alvo && (inevitavel || self.aleatorio(100) < chance);
        if !self.acertou {
            self.msg = if self.sem_alvo {
                "Confusão   •   O golpe passou longe do alvo."
            } else if defesa {
                "Você bloqueou o golpe."
            } else {
                "O golpe errou o alvo."
            }
            .into();
            if !self.sem_alvo && t.is_some_and(|g| g.alcance == 1) {
                // Counter é uma reação a um golpe corpo a corpo esquivado.
                let pm = if o == 0 {
                    j.f.pm
                } else {
                    self.rivais[o - 1].pm
                };
                let nivel = j.regras.especies[alvo as usize].nivel.max(1) as i32;
                if !defesa
                    && self.atual != 45
                    && b.golpes.contains(&45)
                    && pm >= custo(j, o, &j.regras.golpes[45]).0
                    && self.aleatorio(100) < b.vel / nivel
                {
                    self.contra = Some((o, i));
                    self.lados[o].espera = 0;
                    self.msg = "Contra-ataque!".into();
                } else {
                    let dano =
                        j.regras
                            .dano(self.atual, a.atq, b.def, alvo, 90 + self.aleatorio(21), 40);
                    let parcial = (dano * (10 + self.aleatorio(21)) / 100).max(1);
                    let vida = if o == 0 {
                        &mut j.f.pv
                    } else {
                        &mut self.rivais[o - 1].pv
                    };
                    *vida = (*vida - parcial).max(0);
                    self.danos[o] = parcial;
                    self.msg = format!("Golpe de raspão   •   {parcial} PV");
                }
            }
            if self.competicao() && !self.sem_alvo && self.contra != Some((o,i)){
                self.lados[i].carga = (self.lados[i].carga + a.meta * 4 / 50).min(a.meta);
                self.lados[o].carga = (self.lados[o].carga + b.meta * 3 / 50).min(b.meta);
            }
            if o == 0 && !self.sem_alvo && self.contra != Some((o, i)) {
                self.ganhos.bloqueios += 1;
            }
            return;
        }
        let sorte = 90 + self.aleatorio(21);
        let extra = if i == 0 {
            self.carga
        } else {
            40 + self.aleatorio(41)
        };
        let dano = j.regras.dano(self.atual, a.atq, b.def, alvo, sorte, extra);
        if !self.competicao() {
            self.lados[i].carga = (self.lados[i].carga + a.meta * 3 / 50).min(a.meta);
            self.lados[o].carga = (self.lados[o].carga + b.meta * 4 / 50).min(b.meta);
        }
        if o != 0 {
            self.rivais[o - 1].pv = (self.rivais[o - 1].pv - dano).max(0)
        } else {
            if dano * 100 >= 20 * j.f.max {
                self.ganhos.fortes += 1;
            }
            j.f.pv = (j.f.pv - dano).max(0);
            if self.atual < 58
                && !j.f.sabe(self.atual as u8)
                && j.regras.especies[j.f.amigo as usize]
                    .golpes
                    .contains(&self.atual)
            {
                self.poderia_aprender = Some(self.atual)
            }
        }
        self.danos[o] = dano;
        // O acerto cancela a distração antes do próximo ciclo. O veneno
        // não passa por esta rotina e não acorda o combatente distraído.
        self.lados[o].distracao.limpar();
        self.msg = format!("{} perdeu {dano} PV", j.nome(alvo));
        if self.vivo(o) && (j.f.pv > 0 || (o!=0 && matches!(self.atual,1|5|9|12|13|14|15|16|18|19|7|22|23|24|32|36|40|47|50|54))) {
            if let Some(estado) = t.and_then(|g| self.aplicar_estado(o, g)) {
                self.msg.push_str("   •   ");
                self.msg.push_str(estado);
            }
        }
        s.efeito(3);
    }
    // MAYO08A. O relógio é o de pose_combate, não o de acerto. Percorrer
    // (anterior, tempo] para não perder uma marca entre dois ticks de 30 Hz.
    // O som de impacto (3) continua exclusivo de impacto(), quando há dano.
    fn sons_tecnica_ninjamon(&self, j: &Jogo, anterior: f32, mut tocar: impl FnMut(u8)) {
        if self.fase != 2 || self.acao != 0 || self.ilha != Some(9)
            || !self.carga_no_campo(j) || self.ativo().id != 175
            || !self.vivo(self.ativo) || self.tempo <= anterior
        {
            return;
        }
        let (clipe, ultimo) = match self.atual {
            4 => (46, 40.),
            44 => (47, 30.),
            36 => (48, 28.),
            89 => (49, 40.),
            _ => return,
        };
        let quadro = |t: f32| (t.clamp(0., 0.799) * ultimo / 0.80) as u32;
        for q in quadro(anterior) + 1..=quadro(self.tempo) {
            if let Some(som) = crate::atores::som_ninjamon(175, clipe, q) {
                tocar(som);
            }
        }
    }
    // As marcas das vozes de ECOC acompanham as poses. O impacto
    // físico continua sob controle da resolução do golpe.
    fn sons_tecnica_kokatorimon(&self, j: &Jogo, anterior: f32, mut tocar: impl FnMut(u8)) {
        if self.fase != 2 || self.acao != 0 || self.ilha != Some(117)
            || !self.carga_no_campo(j) || self.ativo().id != 168
            || !self.vivo(self.ativo) || self.tempo <= anterior
        {
            return;
        }
        let (clipe, ultimo) = match self.atual {
            44 => (46, 30.),
            42 => (47, 48.),
            11 => (48, 26.),
            97 => (50, 70.),
            _ => return,
        };
        let quadro = |t: f32| (t.clamp(0., 0.799) * ultimo / 0.80) as u32;
        for q in quadro(anterior) + 1..=quadro(self.tempo) {
            crate::atores::sons_kokatorimon(168, clipe, q).for_each(&mut tocar);
        }
    }
    // O tempo normalizado da silhueta é o mesmo do primeiro golpe no ATC.
    // Não duplicar a colisão, sob controle do resolvedor da luta.
    fn sons_tecnica_etemon(&self, j: &Jogo, anterior: f32, mut tocar: impl FnMut(u8)) {
        if self.fase != 2 || self.acao != 0 || self.ilha != Some(3)
            || !self.carga_no_campo(j) || self.ativo().id != 162
            || !self.vivo(self.ativo) || self.tempo <= anterior
        {
            return;
        }
        let (clipe, ultimo) = match self.atual {
            44 => (46, 20.),
            47 => (47, 80.),
            42 => (48, 40.),
            92 => (50, 70.),
            _ => return,
        };
        let quadro = |t: f32| (t.clamp(0., 0.799) * ultimo / 0.80) as u32;
        for q in quadro(anterior) + 1..=quadro(self.tempo) {
            crate::atores::sons_etemon(162, clipe, q).for_each(&mut tocar);
        }
    }
    // FRZL08. Usar apenas as duas vozes do MMD do rival, tanto na
    // primeira luta como na revanche sem comandos. O impacto é separado.
    fn sons_tecnica_garurumon(&self, j: &Jogo, anterior: f32, mut tocar: impl FnMut(u8)) {
        if self.fase != 2 || self.acao != 0 || self.ilha != Some(95)
            || !self.carga_no_campo(j) || self.ativo().id != 144
            || !self.vivo(self.ativo) || self.tempo <= anterior
        {
            return;
        }
        let Some((_, ultimo, segunda)) = crate::atores::golpe_garurumon(self.atual) else {return;};
        let quadro = |t:f32| (t.clamp(0.,0.8)*ultimo as f32/0.8) as u32;
        for (q,slot) in [(2,158),(segunda,159)] {
            if quadro(anterior)<q && q<=quadro(self.tempo) {tocar(slot);}
        }
    }
    fn sons_tecnica_monte(&self, j:&Jogo, anterior:f32, mut tocar:impl FnMut(u8)){
        if self.fase!=2 || self.acao!=0 || self.tempo<=anterior || !self.carga_no_campo(j)
            || !self.vivo(self.ativo) {return;}
        let id=self.ativo().id;
        if !matches!((self.ilha,id),(Some(204),131)|(Some(247),130)|(Some(254),172)|(Some(222),136)|(Some(225),115|174)){return;}
        let Some(g)=crate::atores::golpe_monte(id,self.atual) else{return;};
        let quadro=|t:f32|(t.clamp(0.,0.8)*g.ultimo as f32/0.8)as u8;
        for &(q,slot) in g.sons {
            if (q==0 && anterior==0.) || (quadro(anterior)<q && q<=quadro(self.tempo)){tocar(slot);}
        }
    }
    fn sons_tecnica_guardiao(&self, j:&Jogo, anterior:f32, mut tocar:impl FnMut(u8)){
        if self.fase!=2 || self.acao!=0 || self.tempo<=anterior || !self.carga_no_campo(j)
            || !self.vivo(self.ativo) {return;}
        let id=self.ativo().id;
        if !matches!((self.ilha,id),(Some(221),148)|(Some(68),90)){return;}
        let Some(g)=crate::atores::golpe_guardiao(id,self.atual) else{return;};
        let quadro=|t:f32|(t.clamp(0.,0.8)*g.ultimo as f32/0.8)as u8;
        for &(q,slot) in g.sons {
            if quadro(anterior)<q && q<=quadro(self.tempo){tocar(slot);}
        }
    }
    fn sons_tecnica_raro(&self, j:&Jogo, anterior:f32, mut tocar:impl FnMut(u8)){
        if self.fase!=2 || self.acao!=0 || self.tempo<=anterior || !self.carga_no_campo(j)
            || !self.vivo(self.ativo) {return;}
        let id=self.ativo().id;
        if !matches!((self.ilha,id),(Some(12),173)|(Some(19),137)|(Some(153),149)){return;}
        let Some(g)=crate::atores::golpe_raro(id,self.atual) else{return;};
        let quadro=|t:f32|(t.clamp(0.,0.8)*g.ultimo as f32/0.8)as u8;
        for &(q,slot) in g.sons {
            if quadro(anterior)<q && q<=quadro(self.tempo){tocar(slot);}
        }
    }
    fn tick(&mut self, j: &mut Jogo, s: &mut Som) -> bool {
        let fim=self.avancar_combate(j,s);
        self.mover_fumaca();
        self.iniciar_bolhas_arremesso();
        fim
    }
    fn avancar_combate(&mut self, j: &mut Jogo, s: &mut Som) -> bool {
        self.quadro += 1;
        self.avancar_po();
        self.rastros_arremesso();
        self.rastros_lagrima();
        self.rastros_tempestade();
        if self.fase >= 3 {
            self.tempo += 1. / 30.;
            return self.tempo > 1.6;
        }
        if self.competicao() && self.quadro >= DURACAO_COPA {
            self.concluir(j,s);
            return false;
        }
        if self.socorro > 0 {
            self.socorro -= 1;
            if self.socorro == 0 {
                self.concluir(j, s);
            } else {
                self.msg = format!(
                    "{} s para restaurar seu parceiro. Confirme com X.",
                    self.socorro.div_ceil(30)
                );
            }
            return false;
        }
        if j.f.pv > 0 && self.sobreviventes() > 0 {
            self.passar_efeitos(j);
        }
        // Veneno pode nocautear um atacante durante a preparação. Não
        // transferir o golpe dele a outro combatente, nem pagar vitória cedo.
        if self.fase == 0 || self.tempo < 0.399 {
            if j.f.pv == 0 || self.sobreviventes() == 0 {
                self.concluir(j, s);
                return false;
            }
            if !self.vivo(self.ativo) {
                self.fase = 0;
                self.tempo = 0.;
                self.especial = false;
            }
            self.revisar_alvos(j);
        }
        // Dois ciclos de simulação a cada três quadros de vídeo.
        // O ritmo sobe no segundo ciclo de cada par (10 vezes/s).
        let campo = self.carga_no_campo(j);
        if (!campo && self.copa.is_none()) || self.quadro % 3 != 0 {
            for i in 0..self.lados.len() {
                if self.vivo(i) {
                    // O primeiro ciclo de decisão começa depois da entrada
                    // de 30 quadros. O intervalo é global, não por ataque.
                    if campo && !self.especial && self.quadro > 30 {
                        let ciclo = ((self.quadro - 30) * 2).div_ceil(3);
                        let disciplina = (i == 0).then_some(j.f.criacao.disciplina);
                        if let Some(chance) = Distracao::chance(ciclo, self.lados[i].int, disciplina) {
                            if self.aleatorio(100) < chance {
                                self.lados[i].distracao.iniciar();
                            }
                        }
                    }
                    self.lados[i].relogio(if campo { self.quadro % 3 == 2 } else { self.quadro % 2 == 0 });
                }
            }
        }
        self.mover_combatentes(j);
        self.distancia = (self.distancia
            + if self.ordem == Ordem::Afastar && self.lados[0].estado.obedece() {
                0.04
            } else {
                -0.03
            })
        .clamp(0., 1.);
        if self.fase == 0 {
            if self.camera_da_praca() && self.quadro % 3 == 0 { return false; }
            let primeiro=self.vez;
            self.escolher(j);
            if self.fase!=0 && self.fisico() {
                self.iniciar_gasto(j);
                if self.atual==16 {s.giga_efeito(1);}
                if matches!(self.atual,1|5|9|12|13|14|15|18|19|7|22|23|24|32|40|47|50) {self.sons_clipe_tecnica(j,s);}
                if self.camera_da_praca() && self.duelo_simultaneo(j) && self.atacante()==primeiro {
                    self.tentar_resposta(j,s);
                }
            }
            return false;
        }
        if self.duelo_simultaneo(j) {
            self.avancar_duelo(j,s);
            return false;
        }
        if self.animar_efeito(j,s){return false}
        let anterior = self.tempo;
        self.tempo += 1. / 30.;
        self.sons_tecnica_ninjamon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_kokatorimon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_etemon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_monte(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_guardiao(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_raro(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_garurumon(j, anterior, |slot| s.efeito(slot));
        if self.fase < 3 && !self.fisico() && self.tempo >= 0.399 && self.tempo < 0.425 {
            self.acertar(j, s)
        }
        if self.tempo >= 0.82 {
            self.tempo = 0.;
            self.fase = 0;
            self.especial = false;
            self.revisar_alvos(j);
            if j.f.pv <= 0 || self.sobreviventes() == 0 {
                self.concluir(j, s);
            }
        }
        false
    }

    fn concluir(&mut self, j: &mut Jogo, s: &mut Som) {
        self.encerrar_resposta();
        self.tempo = 0.;
        self.nos_itens = false;
        self.selecao = 0;
        if self.competicao() {
            self.apurar_copa(j);
            return;
        }
        if j.f.pv == 0
            && self.sobreviventes() > 0
            && !self.solo
            && self.socorro == 0
            && self.acao == 0
            && !itens(j).is_empty()
        {
            self.acao = 1;
            self.fase = 0;
            self.socorro = 150;
            self.nos_itens = true;
            self.msg = "Seu parceiro desmaiou. Use um disco de restauração!".into();
            return;
        }
        // 800ABAD4..800ABC24. No modo clássico só o retorno +1
        // incrementa as lutas e chama a rotina de cansaço de vitória.
        if j.f.pv > 0 || !j.f.original {
            j.f.lutar();
        }
        if j.f.pv <= 0 {
            self.fase = 4;
            self.msg = "Seu parceiro foi derrotado".into();
            return;
        }
        self.fase = 3;
        if !j.f.original {
            j.f.xp = (j.f.xp + 32).min(100000);
            j.f.comida += 1;
        }
        let bits = self.rivais.iter().map(|n| n.bits).sum::<i32>();
        let antes = j.f.dinheiro;
        j.f.dinheiro = antes.saturating_add(bits);
        if j.f.original {
            j.f.dinheiro = j.f.dinheiro.min(999999).max(antes);
            self.deltas = self.ganhar_atributos(j);
        }
        let bits = j.f.dinheiro - antes;
        if let Some(area) = self.ilha {
            if j.f.original {
                // O primeiro oponente iniciou o evento. Trocar a mira
                // durante a luta não deve trocar quem vai para a arena.
                let n=&self.rivais[0];
                j.f.campanha.vitoria_arena(area,n.id,n.pos,(j.f.minutos as u32/60)%24);
            }
            for n in &self.rivais {
                j.f.derrotou
                    .push((area, crate::elenco::encontro(n.id, n.pos)));
            }
            if j.f.original && self.rivais.len() == 1 {
                self.recado = if area == 151 && self.ativo().id == 70 {
                    crate::campanha::derrotar_urso(j)
                } else {
                    j.f.campanha.vitoria(area, self.ativo().id)
                };
            } else if j.f.original && self.rivais.len() == 3 {
                self.recado =
                    j.f.campanha
                        .vitoria_bando(area, std::array::from_fn(|i| self.rivais[i].id));
            }
        } else {
            j.f.feitos[j.f.m] |= 1 << self.indice;
            if j.f.m == 4 && self.ativo().id == 34 && j.f.missao == 2 {
                j.f.missao = 3
            }
        }
        if let Some(g) = self.poderia_aprender {
            let chance = j.regras.golpes[g].aprendizado[0];
            if self.aleatorio(100) < chance && j.f.aprender(g as u8) {
                self.aprendido = Some(g)
            }
        }
        self.msg = if j.f.original {
            let mut txt = format!("Vitória!   +{} Bits", bits);
            if let Some(g) = self.aprendido {
                txt.push_str(&format!("    •    Aprendeu {}", j.regras.golpes[g].nome))
            }
            txt
        } else {
            format!("Vitória!   +{} Bits   •   +1 carne", bits)
        };
        if j.f.original {
            if let Some(area) = self.ilha.filter(|&a| a != 143) {
                for k in 0..self.rivais.len() {
                    let sorte = self.aleatorio(100);
                    let n = &self.rivais[k];
                    bolsa::deixar_premio(j, area, n.id, n.pos, sorte);
                }
            }
        } else {
            bolsa::premio(j, self.ativo().id);
        }
        s.efeito(4)
    }
}
const USAVEIS: [(u8, &str); 20] = [
    (0, "Cura P"),
    (1, "Cura M"),
    (2, "Cura G"),
    (3, "Supercura"),
    (4, "PM P"),
    (5, "PM M"),
    (6, "PM G"),
    (7, "Duplo"),
    (8, "Multiuso"),
    (9, "Onipotente"),
    (10, "Proteção"),
    (11, "Restauração"),
    (12, "Super-rest."),
    (15, "Disco ATQ"),
    (16, "Disco DEF"),
    (17, "Disco VEL"),
    (18, "Universal"),
    (19, "Super ATQ"),
    (20, "Super DEF"),
    (21, "Super VEL"),
];
fn itens(j: &Jogo) -> Vec<(u8, &'static str)> {
    USAVEIS
        .into_iter()
        .filter(|&(id, _)| {
            bolsa::quantidade(&j.f, id) > 0
                && if j.f.pv == 0 {
                    matches!(id, 11 | 12)
                } else {
                    id != 11
                }
        })
        .collect()
}
pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    let mut l = j.luta.take().unwrap();
    let volta = if l.ilha.is_some() {
        Modo::Atlas
    } else {
        Modo::Campo
    };
    if l.fase <= 2 && !l.solo {
        if l.competicao() && k.nova(MENU) {
            j.aviso("O uso de itens é proibido na copa.");
        } else if l.socorro == 0 && k.nova(MENU) {
            l.nos_itens = !l.nos_itens;
            l.selecao = 0;
            if l.nos_itens && itens(j).is_empty() {
                l.nos_itens = false;
                j.aviso("Sem itens disponíveis na batalha")
            }
        }
        let total = if l.nos_itens {
            itens(j).len().max(1)
        } else {
            l.ordens.len()
        };
        if k.nova(BAIXO | DIR | CIMA | ESQ) {
            l.selecao = (l.selecao + if k.nova(ESQ | CIMA) { total - 1 } else { 1 }) % total;
            s.efeito(0)
        }
        if l.socorro == 0 && k.nova(VOLTAR) {
            if l.nos_itens {
                l.nos_itens = false;
                l.selecao = 0
            } else {
                l.selecao = l.ordens.iter().position(|o| *o == Ordem::Fugir).unwrap_or(0)
            }
        }
        if k.nova(OK) && (j.f.pv > 0 || l.socorro > 0) && l.sobreviventes() > 0 {
            if l.nos_itens {
                if let Some(&(id, _)) = itens(j).get(l.selecao) {
                    match bolsa::usar_em_batalha(j, &mut l, id, s) {
                        Ok(msg) => {
                            s.efeito(2);
                            j.aviso(msg)
                        }
                        Err(msg) => j.aviso(msg),
                    }
                }
                l.nos_itens = false;
                l.selecao = 0;
            } else if l.ordens[l.selecao] == Ordem::Alvo {
                l.mudar_alvo();
                s.efeito(1);
            } else {
                l.mudar_ordem_pista();
                l.ordem = l.ordens[l.selecao];
                l.defesa = l.ordem == Ordem::Defender && l.lados[0].estado.obedece();
                if l.ordem == Ordem::Fugir {
                    j.modo = volta;
                    if !l.competicao() {
                        j.f.fim_de_batalha(false);
                        if j.f.passar_tempo_batalha(true) && volta == Modo::Atlas {
                            crate::higiene::iniciar(&mut j.pc, &j.f, crate::higiene::Uso::Campo);
                        }
                    }
                    j.aviso("Você recuou.");
                    if j.f.original && l.ilha==Some(225) {crate::campanha::recuar_final(j,false)}
                  else if j.f.original && l.ativo().id==115 && l.ilha.is_some() {crate::campanha::recuar_copias(j,false)}
                    return;
                }
                s.efeito(1);
            }
        }
        if l.socorro == 0 && k.nova(ESPECIAL | EXTRA | MENOS | MAIS) {
            if l.fase == 1 && l.especial && l.tempo < 0.4 {
                l.carga = (l.carga + 6).min(100)
            } else if !l.lados[0].estado.obedece() {
                j.aviso(if l.competicao() {"Golpe final bloqueado pelo efeito de estado."} else {"O golpe final está bloqueado. Use Multiuso."})
            } else if l.lados[0].pronto() {
                if !l.armado {l.mudar_ordem_pista();}
                l.armado = true;
                l.lados[0].espera = 0;
                l.vez = 0;
                s.efeito(4)
            } else {
                j.aviso("O golpe final ainda está carregando")
            }
        }
    }
    if j.f.original && l.fase >= 3 {
        if !k.nova(OK | CLICK) {
            j.luta = Some(l);
            return;
        }
        l.tempo = 2.;
        l.resto = 1. / 30.;
    }
    l.resto += dt;
    while l.resto >= 1. / 30. {
        l.resto -= 1. / 30.;
        if l.tick(j, s) {
            j.modo = volta;
            if l.competicao() {
                crate::campanha::torneio::resultado(j,l.fase==3);
                return;
            }
            let dia_anterior = j.f.dia;
            // Antes de marcar uma derrota pendente. Copas já retornaram.
            if j.f.passar_tempo_batalha(l.fase != 4) && l.fase != 4 && volta == Modo::Atlas {
                crate::higiene::iniciar(&mut j.pc, &j.f, crate::higiene::Uso::Campo);
            }
            // concluir() marcou os rivais na tela de resultado, ainda
            // no dia anterior. Ao amanhecer, manter somente essa vitória.
            if l.fase == 3 && j.f.dia != dia_anterior {
                if let Some(area) = l.ilha {
                    for n in &l.rivais {
                        j.f.derrotou.push((area, crate::elenco::encontro(n.id, n.pos)));
                    }
                }
            }
            if l.fase == 4 {
                // Só depois de encerrar a janela de restauração e a tela
                // do resultado. Uma derrota de copa já retornou acima.
                let perdas = if j.f.original && l.ilha.is_some() {
                    crate::campanha::comercio::recompra::perder(&mut j.f,||{
                        movimento::aleatorio_efeito(&mut l.semente,32768) as u32
                    })
                } else { (0,0) };
                j.f.campanha.perdas=(perdas.0>0).then_some(perdas);
                j.f.fim_de_batalha(true);
                if j.f.original && l.ilha == Some(72) && l.ativo().id == 151 {
                    j.f.campanha.derrota_patamon();
                }
                j.f.pv = j.f.max;
                if volta == Modo::Campo {
                    j.viajar(1, (400., 300.), s)
                }
                match perdas {
                    (0,_) => j.aviso("Seu parceiro precisou descansar."),
                    (n,0) => j.aviso(format!("Pilhas perdidas na derrota: {n}. Nenhuma pode ser recuperada.")),
                    (n,r) => j.aviso(format!("Pilhas perdidas: {n}. Disponíveis na feira da Savana Gear: {r}.")),
                }
                if j.f.original && l.ilha==Some(225) {crate::campanha::recuar_final(j,true)}
                  else if j.f.original && l.ativo().id==115 && l.ilha.is_some() {crate::campanha::recuar_copias(j,true)}
            } else if j.f.original {
                j.dura = 0.;
                if let (Some(area), Some(txt)) =
                    (l.ilha, l.recado.take().filter(|t| t.contains("[C]") ||
                        (l.ilha == Some(72) && l.ativo().id == 151 && j.f.campanha.revanche_patamon())))
                {
                    crate::original::dialogo(
                        j,
                        area,
                        crate::elenco::Npc {
                            id: l.ativo().id,
                            p: l.pos,
                            ang: 0.,
                            combate: false,
                            pv: l.ativo().max,
                            bits: l.ativo().bits,
                        },
                        &txt,
                    );
                }
            } else if let Some(recado) = l.recado {
                if let Some(g) = l.aprendido {
                    j.aviso(format!(
                        "{recado}   •   Aprendeu {}",
                        j.regras.golpes[g].nome
                    ));
                } else {
                    j.aviso(recado)
                }
            } else if let Some(g) = l.aprendido {
                j.aviso(format!("Aprendeu {}", j.regras.golpes[g].nome))
            }
            return;
        }
    }
    j.luta = Some(l)
}
#[path = "camera_combate.rs"]
mod camera_combate;
#[path="movimento.rs"]
mod movimento;
pub(crate) use movimento::Guindaste;
include!("duelo_copa.rs");
include!("formacao.rs");
include!("ganhos.rs");
include!("arena.rs");
pub fn desenhar(t: &mut Tela, j: &Jogo, a: &Atores, s: &Surface) {
    if j.f.original {
        return arena(t, j, a, s);
    }
    let l = j.luta.as_ref().unwrap();
    let zoom = 3f32
        .max(W as f32 * 4. / s.w as f32)
        .max(H as f32 * 4. / s.h as f32);
    Camera::nova(s, l.pos, zoom).pintar(s, t);
    t.dim(INK, 92);
    t.z.fill(0.);
    crate::escala::luta(t, a, j);
    for (i, (nome, hp, max, pm, pmmax)) in [
        (
            j.nome(j.f.amigo),
            j.f.pv,
            j.f.max,
            j.f.pm,
            j.f.criacao.atributos[1],
        ),
        (
            j.nome(l.ativo().id),
            l.ativo().pv,
            l.ativo().max,
            l.ativo().pm,
            l.ativo().mpmax,
        ),
    ]
    .iter()
    .enumerate()
    {
        let b = 34 + 787 * i as i32;
        if l.fase < 3 {
            l.indicadores(t, i, b)
        }
        t.caixa(b, 19, 425, 109, 19, INK, 237);
        t.texto(b + 22, 46, nome, 22, WHITE);
        for (k, (q, m, c, n)) in [
            (*hp, *max, if i == 0 { MINT } else { 0xff8676 }, "PV"),
            (*pm, *pmmax, 0x83bcff, "PM"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 79 + k as i32 * 27;
            t.texto(b + 22, y, n, 15, c);
            t.barra(b + 60, y - 5, 204, 11, q as f32 / m.max(1) as f32, c);
            t.centro(b + 338, y, &format!("{q} / {m}"), 16, LIGHT)
        }
    }
    let a = &l.lados[0];
    if a.especial != 255 {
        t.caixa(494, 29, 292, 72, 16, INK, 232);
        t.centro(
            640,
            55,
            if l.fase == 1 && l.especial {
                "Q + E    Potencializar"
            } else if !a.estado.obedece() {
                "Final bloqueado"
            } else if a.pronto() {
                "E   Golpe final"
            } else {
                "FINAL"
            },
            18,
            if a.pronto() { SUN } else { WHITE },
        );
        t.barra(
            516,
            76,
            248,
            9,
            if l.fase == 1 && l.especial {
                l.carga as f32 / 100.
            } else {
                a.carga as f32 / a.meta as f32
            },
            SUN,
        );
    }
    t.painel(57, 512, 1166, 184);
    t.texto(97, 548, &l.msg, 22, WHITE);
    t.texto(
        826,
        548,
        &format!("Ordem     •     {}", l.ordem.nome(l, &j.regras)),
        19,
        MINT,
    );
    let lista: Vec<String> = if l.nos_itens {
        itens(j)
            .iter()
            .map(|(id, n)| format!("{n}  ×{}", bolsa::quantidade(&j.f, *id)))
            .collect()
    } else {
        l.ordens.iter().map(|o| o.nome(l, &j.regras)).collect()
    };
    let tam = lista.len().clamp(1, 5) as i32;
    let w = 1095 / tam;
    let comeco = l
        .selecao
        .saturating_sub(2)
        .min(lista.len().saturating_sub(tam as usize));
    for (i, n) in lista.iter().enumerate().skip(comeco).take(tam as usize) {
        let x = 95 + (i - comeco) as i32 * w;
        let ativo = i == l.selecao;
        t.caixa(x, 579, w - 8, 55, 15, if ativo { SUN } else { NAVY }, 256);
        t.centro(
            x + (w - 8) / 2,
            607,
            n,
            if n.chars().count() > 17 { 15 } else { 19 },
            if ativo { INK } else { WHITE },
        )
    }
    t.texto(
        97,
        661,
        "Setas   Escolher       X   Confirmar       Tab   Itens       E   Golpe final",
        17,
        LIGHT,
    );
    t.texto(
        873,
        661,
        &format!("INT {}    •    Tempo real", j.f.criacao.atributos[5]),
        17,
        MINT,
    );
}
#[cfg(test)]
mod testes {
    use super::*;

    pub(super) fn batalha(inteligencia: i32) -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        // O caminho vazio não seleciona um arquivo de partida.
        let mut j = Jogo::novo(&dir, Default::default());
        j.preparar(true);
        j.f.m = 4;
        j.f.criacao.atributos[5] = inteligencia;
        j.modo = Modo::Batalha;
        j.luta = Some(Duelo::novo(&j, 3, (288., 211.), 0, None));
        j
    }

    pub(super) fn quadro(j: &mut Jogo, s: &mut Som, tecla: u32) {
        let k = Teclas {
            novas: tecla,
            pressionadas: tecla,
            ..Default::default()
        };
        atualizar(j, k, 1. / 30., s);
    }

    // Verificação de fronteiras na confirmação. O guarda é o de ICSA04.
    fn guarda_no_prazo(minuto: f32, prazo: i32, sanitario: i32, refeicao: i32) -> Jogo {
        let mut j = batalha(400);
        j.f.original = true;
        j.pc.ativo = true;
        j.pc.posicao = Some((100, (310., 300.)));
        j.f.campanha.campo(100, 0, 1);
        j.f.minutos = minuto;
        j.f.criacao.disciplina = 50;
        j.f.bolsa = crate::bolsa::vazia();
        j.f.comida = 0;
        let mut d = serde_json::to_value(&j.f.criacao).unwrap();
        d["prazo"] = prazo.into();
        d["sanitario"] = sanitario.into();
        d["refeicao"] = refeicao.into();
        d["energia"] = 0.into();
        j.f.criacao = serde_json::from_value(d).unwrap();
        let l = Duelo::novo(&j, 72, (288., 211.), 0, Some(100));
        j.luta = Some(l);
        j
    }
    #[test]
    fn revisar_vinte_guarda_somente_apos_confirmar() {
        for prazo in [20, 21] {
            let mut s = Som::silencioso();
            let mut j = guarda_no_prazo(510.5, prazo, 0, 37);
            assert_eq!(j.f.queixa(), Some("Preciso ir ao banheiro"));
            j.luta.as_mut().unwrap().rivais[0].pv = 0;
            for _ in 0..50 {
                quadro(&mut j, &mut s, 0);
            }
            assert_eq!(j.luta.as_ref().unwrap().fase, 3);
            assert_eq!((j.f.minutos, j.f.criacao.erros), (510.5, 0));
            quadro(&mut j, &mut s, OK);
            assert!(j.luta.is_none());
            assert_eq!(
                (j.f.minutos, j.f.criacao.erros),
                (530.5, i32::from(prazo == 20))
            );
            assert_eq!(j.pc.higiene.is_some(), prazo == 20);
            assert_eq!(j.f.banheiro(), prazo == 21);
            assert!(j.f.pede_comida());
            if prazo == 21 {
                assert!(j.f.usar_banheiro());
            }
            assert_eq!(j.f.queixa(), Some("Estou com fome"));
            j.relogio(1.);
            assert_eq!(j.f.criacao.erros, i32::from(prazo == 20));
        }
    }
    #[test]
    fn revisar_vinte_derrota_aguarda_socorro_e_retorna() {
        let mut s = Som::silencioso();
        let mut j = guarda_no_prazo(520., 0, 1, 0);
        assert!(crate::bolsa::receber(&mut j.f, 11, 1));
        j.f.pv = 0;
        j.f.pm = 0;
        quadro(&mut j, &mut s, 0);
        assert_eq!(j.luta.as_ref().unwrap().socorro, 150);
        for _ in 0..149 {
            quadro(&mut j, &mut s, 0);
        }
        assert_eq!(j.luta.as_ref().unwrap().socorro, 1);
        quadro(&mut j, &mut s, 0);
        assert_eq!(j.luta.as_ref().unwrap().fase, 4);
        assert_eq!((j.f.minutos, j.f.vidas()), (520., 3));
        quadro(&mut j, &mut s, OK);
        assert_eq!(
            (j.f.minutos, j.f.vidas(), j.f.longevidade()),
            (540., 2, 359)
        );
        assert!(j.f.banheiro() && j.f.pede_comida());
        assert!(j.pc.higiene.is_none());
        assert!(crate::berco::iniciar(&mut j));
        assert_eq!(
            j.pc.berco.as_ref().unwrap().cena,
            crate::berco::Cena::Derrota
        );
        crate::berco::atualizar(&mut j, Teclas::default(), 60., &mut s);
        assert_eq!((j.f.pv, j.f.pm, j.f.vidas()), (800, 600, 2));
        assert_eq!(j.f.minutos, 540.);
        assert!(j.f.banheiro() && j.f.pede_comida());
        let criacao = serde_json::to_value(&j.f.criacao).unwrap();
        assert_eq!(criacao["prazo"], 30, "50 - 20 de disciplina");
        assert_eq!(criacao["refeicao"], 90);
    }
    #[test]
    fn revisar_vinte_guarda_na_virada_nao_reaparece() {
        let mut s = Som::silencioso();
        let mut j = guarda_no_prazo(1439.75, 0, 40, 0);
        j.f.dia = 30;
        let idade = j.f.idade();
        j.f.derrotou.push((1, 100));
        j.luta.as_mut().unwrap().rivais[0].pv = 0;
        quadro(&mut j, &mut s, 0);
        let n = *j.f.derrotou.last().unwrap();
        assert_eq!(n.0, 100);
        quadro(&mut j, &mut s, OK);
        assert_eq!(j.f.dia, 31);
        assert_eq!(j.f.derrotou, vec![n]);
        assert_eq!(j.f.idade(), idade);
        assert_eq!(j.f.minutos, 19.);
    }
    #[test]
    fn revisar_vinte_ultima_hora_nao_toma_duas_vidas() {
        for venceu in [true, false] {
            let mut j = guarda_no_prazo(520., 0, 120, 0);
            let mut s = Som::silencioso();
            j.f.somar_longevidade(-359);
            if venceu {
                j.luta.as_mut().unwrap().rivais[0].pv = 0;
            } else {
                j.f.pv = 0;
            }
            quadro(&mut j, &mut s, 0);
            quadro(&mut j, &mut s, OK);
            assert_eq!(j.f.longevidade(), 0);
            let cena = if venceu {
                crate::berco::Cena::Natural
            } else {
                crate::berco::Cena::Derrota
            };
            assert_eq!(j.f.verificar_ciclo(), Some(cena));
            assert_eq!(j.f.verificar_ciclo(), Some(cena));
            assert_eq!(j.f.vidas(), if venceu { 3 } else { 2 });
        }
    }
    #[test]
    fn revisar_vinte_janelas_abrem_uma_vez_na_fuga() {
        let mut j = guarda_no_prazo(510., 0, 20, 0);
        let mut s = Som::silencioso();
        let mut l = Duelo::novo(&j, 3, (288., 211.), 0, Some(0));
        l.selecao = l.ordens.iter().position(|o| *o == Ordem::Fugir).unwrap();
        j.luta = Some(l);
        quadro(&mut j, &mut s, OK);
        assert_eq!(j.f.minutos, 530.);
        assert_eq!(j.f.criacao.disciplina, 44);
        let d = serde_json::to_value(&j.f.criacao).unwrap();
        assert_eq!(d["prazo"], 38);
        assert_eq!(d["refeicao"], 90);
        assert_eq!(j.f.queixa(), Some("Preciso ir ao banheiro"));
        assert!(j.f.pede_comida() && j.f.usar_banheiro());
        assert_eq!(j.f.queixa(), Some("Estou com fome"));
    }
    #[test]
    fn revisar_vinte_grupo_na_virada_so_retira_os_vencidos() {
        let mut j = guarda_no_prazo(1420., 0, 40, 0);
        let mut s = Som::silencioso();
        let n = j.elenco.em(102, 8);
        let mut l = Duelo::novo(&j, 94, n[0].p, 0, Some(102));
        l.reunir(&j, &n[1..], n[0].p);
        assert_eq!(l.rivais.len(), 3);
        for r in &mut l.rivais {
            r.pv = 0;
        }
        j.luta = Some(l);
        j.f.derrotou.push((1, 1));
        quadro(&mut j, &mut s, 0);
        let marcadores = j.f.derrotou[1..].to_vec();
        assert_eq!(marcadores.len(), 3);
        quadro(&mut j, &mut s, OK);
        assert_eq!(j.f.minutos, 0.);
        assert_eq!(j.f.derrotou, marcadores);
    }
    #[test]
    fn fome_pos_combate_somente_na_confirmacao_ou_fuga() {
        for caso in ["vitoria", "derrota", "fuga", "copa"] {
            let mut j=batalha(400);
            j.f.original=true;
            j.f.minutos=490.;
            let mut s=Som::silencioso();
            let mut l=if caso=="copa" {
                Duelo::copa(&j,0,3,[500,200,100,80,70,60],[2,43,255,255])
            } else {
                Duelo::novo(&j,3,(288.,211.),0,Some(0))
            };
            let espera=|j:&Jogo| serde_json::to_value(&j.f.criacao).unwrap()["agenda_fome"]["faltam"].as_u64();
            if caso=="fuga" {
                l.selecao=l.ordens.iter().position(|o|*o==Ordem::Fugir).unwrap();
                j.luta=Some(l);
            } else {
                if caso=="vitoria"{l.fase=3;}else{j.f.pv=0;l.acao=1;l.concluir(&mut j,&mut s);}
                j.luta=Some(l);
                quadro(&mut j,&mut s,0);
                assert_eq!(espera(&j),None);
                assert_eq!(j.f.minutos,490.);
            }
            quadro(&mut j,&mut s,OK);
            assert!(j.luta.is_none());
            assert_eq!(j.f.minutos,if caso=="copa"{490.}else{510.},"{caso}");
            assert_eq!(espera(&j),matches!(caso,"vitoria"|"fuga").then_some(15),"{caso}");
        }
    }
    #[test]
    fn vidas_so_depois_do_resultado_de_campo_sem_penalidade_na_copa() {
        for copa in [true, false] {
            let mut j = batalha(400);
            j.f.original = true;
            j.f.bolsa=crate::bolsa::vazia();
            j.f.comida=0;
            for id in [70,71,72,73] {assert!(crate::bolsa::receber(&mut j.f,id,1));}
            let mut l = if copa {
                Duelo::copa(&j, 0, 3, [500, 200, 100, 80, 70, 60], [2, 43, 255, 255])
            } else {
                Duelo::novo(&j, 3, (288., 211.), 0, Some(0))
            };
            let mut s = Som::silencioso();
            j.f.pv = 0;
            j.f.pm = 0;
            l.acao = 1; // esgotou o prazo para um disco de restauração
            l.concluir(&mut j, &mut s);
            assert_eq!(l.fase, 4);
            j.luta = Some(l);
            quadro(&mut j, &mut s, 0);
            assert_eq!(j.f.vidas(), 3);
            quadro(&mut j, &mut s, OK);
            assert!(j.luta.is_none());
            assert_eq!(j.f.vidas(), if copa { 3 } else { 2 });
            assert_eq!(j.f.campanha.perdas,if copa {None}else{Some((1,1))});
            assert_eq!((70..=73).map(|id|crate::bolsa::quantidade(&j.f,id)).sum::<i32>(),if copa{4}else{3});
            assert_eq!(j.f.longevidade(), 360);
            assert_eq!(j.f.criacao.felicidade, if copa { 50 } else { 20 });
            assert_eq!(j.f.criacao.disciplina, if copa { 50 } else { 30 });
            assert_eq!((j.f.criacao.lutas, j.f.criacao.cansaco), (0, 0));
        }
    }

    #[test]
    fn ninjamon_voz_e_passo_uma_vez_por_golpe() {
        let mut j = batalha(400);
        j.f.original = true;
        let mut l = Duelo::novo(&j, 175, (187.509, 525.609), 1, Some(9));
        l.fase = 2;
        for (g, voz, passo) in [(4, 16, 23), (44, 8, 20), (36, 5, 18), (89, 17, 24)] {
            l.atual = g;
            l.tempo = 0.;
            let mut eventos = Vec::new();
            for n in 1..=25 {
                let anterior = l.tempo;
                l.tempo += 1. / 30.;
                l.sons_tecnica_ninjamon(&j, anterior, |s| eventos.push((n,s)));
                l.sons_tecnica_ninjamon(&j, l.tempo, |_| panic!("relógio parado"));
            }
            assert_eq!(eventos, [(voz,113),(passo,26)], "técnica {g}");
            let mut lote = Vec::new();
            l.sons_tecnica_ninjamon(&j, 0., |s| lote.push(s));
            assert_eq!(lote, [113,26]);
        }
    }

    #[test]
    fn ninjamon_sem_som_do_rival_em_outras_acoes() {
        let mut j = batalha(400);
        j.f.original = true;
        let mut l = Duelo::novo(&j, 175, (187.509, 525.609), 1, Some(9));
        l.atual = 44;
        l.tempo = 0.8;
        fn silencio(_: u8) { panic!("som alheio ao ataque de EIGA") }
        for fase in [0,1,3,4] {
            l.fase = fase;
            l.sons_tecnica_ninjamon(&j, 0., silencio);
        }
        l.fase = 2;
        l.sons_tecnica_ninjamon(&j, 0.82, silencio);
        l.acao = 1;
        l.sons_tecnica_ninjamon(&j, 0., silencio);
        l.acao = 0;
        l.atual = 255;
        l.sons_tecnica_ninjamon(&j, 0., silencio);
        l.atual = 44;
        l.ilha = Some(10);
        l.sons_tecnica_ninjamon(&j, 0., silencio);
        l.ilha = Some(9);
        l.rivais[0].id = 58;
        l.sons_tecnica_ninjamon(&j, 0., silencio);
        l.rivais[0].id = 175;
        j.f.original = false;
        l.sons_tecnica_ninjamon(&j, 0., silencio);
    }

    #[test]
    fn kokatorimon_voz_unica_por_amostra() {
        let mut j = batalha(400);
        j.f.original = true;
        let mut l = Duelo::novo(&j, 168, (330.794,134.801), 1, Some(117));
        l.fase = 2;
        for (g, marcas) in [(44,vec![(3,143),(8,144)]),(42,vec![(7,143)]),
                            (11,vec![(2,143),(15,144)]),(97,vec![(7,144)])] {
            l.atual = g;
            l.tempo = 0.;
            let mut eventos = Vec::new();
            for n in 1..=25 {
                let ant = l.tempo;
                l.tempo += 1. / 30.;
                l.sons_tecnica_kokatorimon(&j, ant, |s| eventos.push((n,s)));
                l.sons_tecnica_kokatorimon(&j, l.tempo, |_| panic!("relógio parado"));
            }
            assert_eq!(eventos, marcas);
            let mut lote = Vec::new();
            l.sons_tecnica_kokatorimon(&j, 0., |s| lote.push(s));
            assert_eq!(lote, marcas.into_iter().map(|(_,s)| s).collect::<Vec<_>>());
        }
        fn silencio(_: u8) { panic!("voz de ECOC fora do golpe") }
        l.fase = 1;
        l.sons_tecnica_kokatorimon(&j, 0., silencio);
        l.fase = 2;
        l.ilha = Some(9);
        l.sons_tecnica_kokatorimon(&j, 0., silencio);
        l.ilha = Some(117);
        l.rivais[0].id = 50;
        l.sons_tecnica_kokatorimon(&j, 0., silencio);
    }

    #[test]
    fn mgen99_so_os_dois_duelos_da_sala_final_bloqueiam_a_fuga() {
        let mut j=batalha(400);
        j.f.original=true;
        for id in [115,174] {
            let d=Duelo::novo(&j,id,(377.636,180.709),0,Some(225));
            assert!(!d.solo && !d.ordens.contains(&Ordem::Fugir));
            assert!(Duelo::novo(&j,id,(256.,160.),0,Some(253)).ordens.contains(&Ordem::Fugir));
        }
    }

    #[test]
    fn megadramon_vozes_sincronizadas_com_a_tecnica(){
        let mut j=batalha(400);
        j.f.original=true;
        for (ilha,id,golpes) in [(225,115,[46,8,25,106]),(225,174,[7,8,14,96]),(254,172,[46,16,29,78]),(247,130,[46,42,41,11]),(204,131,[11,14,15,69]),(222,136,[6,7,47,79])]{
            let mut l=Duelo::novo(&j,id,(180.,180.),0,Some(ilha));
            l.fase=2;
            for g in golpes {
                l.atual=g;
                l.tempo=0.;
                let mut s=vec![];
                for _ in 0..25 {
                    let antes=l.tempo;
                    l.tempo+=1./30.;
                    l.sons_tecnica_monte(&j,antes,|slot|s.push(slot));
                    l.sons_tecnica_monte(&j,l.tempo,|_|panic!("voz repetida"));
                }
                assert_eq!(s,crate::atores::golpe_monte(id,g).unwrap().sons.iter().map(|p|p.1).collect::<Vec<_>>());
            }
            l.fase=1;
            l.sons_tecnica_monte(&j,0.,|_|panic!("voz no parceiro"));
            l.fase=2;
            l.ilha=Some(95);
            l.sons_tecnica_monte(&j,0.,|_|panic!("voz fora da cena"));
        }
    }
    #[test]
    fn skullgreymon_vozes_sincronizadas_com_a_tecnica(){
        let mut j=batalha(400);
        j.f.original=true;
        for (ilha,id,golpes) in [(221,148,[48,47,42,80]),(68,90,[46,47,31,30])]{
            let mut l=Duelo::novo(&j,id,(180.,180.),0,Some(ilha));
            l.fase=2;
            for g in golpes {
                l.atual=g;
                l.tempo=0.;
                let mut s=vec![];
                for _ in 0..25 {
                    let antes=l.tempo;
                    l.tempo+=1./30.;
                    l.sons_tecnica_guardiao(&j,antes,|slot|s.push(slot));
                    l.sons_tecnica_guardiao(&j,l.tempo,|_|panic!("voz repetida"));
                }
                assert_eq!(s,crate::atores::golpe_guardiao(id,g).unwrap().sons.iter().map(|p|p.1).collect::<Vec<_>>());
            }
            l.fase=1;
            l.sons_tecnica_guardiao(&j,0.,|_|panic!("voz no parceiro"));
            l.fase=2;
            l.ilha=Some(95);
            l.sons_tecnica_guardiao(&j,0.,|_|panic!("voz fora da cena"));
        }
    }
    #[test]
    fn raros_vozes_sincronizadas_com_a_tecnica(){
        let mut j=batalha(400);
        j.f.original=true;
        for (ilha,id,golpes) in [(12,173,[38,33,14,73]),(19,137,[46,47,30,68]),(153,149,[27,26,25,77])]{
            let mut l=Duelo::novo(&j,id,(180.,180.),0,Some(ilha));
            l.fase=2;
            for g in golpes {
                l.atual=g;
                l.tempo=0.;
                let mut s=vec![];
                for _ in 0..25 {
                    let antes=l.tempo;
                    l.tempo+=1./30.;
                    l.sons_tecnica_raro(&j,antes,|slot|s.push(slot));
                    l.sons_tecnica_raro(&j,l.tempo,|_|panic!("voz repetida"));
                }
                assert_eq!(s,crate::atores::golpe_raro(id,g).unwrap().sons.iter().map(|p|p.1).collect::<Vec<_>>());
            }
            l.fase=1;
            l.sons_tecnica_raro(&j,0.,|_|panic!("voz no parceiro"));
            l.fase=2;
            l.ilha=Some(95);
            l.sons_tecnica_raro(&j,0.,|_|panic!("voz fora da cena"));
        }
    }
    #[test]
    fn garurumon_notas_sincronizadas_com_a_tecnica() {
        let mut j = batalha(400);
        j.f.original = true;
        let mut l = Duelo::novo(&j,144,(429.452,294.184),1,Some(95));
        l.fase=2;
        for solo in [false,true] {
            l.solo=solo;
            for g in [42,16,17,64] {
                l.atual=g;
                l.tempo=0.;
                let mut sons=Vec::new();
                for _ in 0..25 {
                    let antes=l.tempo;
                    l.tempo+=1./30.;
                    l.sons_tecnica_garurumon(&j,antes,|s|sons.push(s));
                    l.sons_tecnica_garurumon(&j,l.tempo,|_|panic!("voz repetida"));
                }
                assert_eq!(sons,[158,159]);
            }
        }
        l.fase=1;
        l.sons_tecnica_garurumon(&j,0.,|_|panic!("voz do rival no parceiro"));
        l.fase=2;
        l.ilha=Some(94);
        l.sons_tecnica_garurumon(&j,0.,|_|panic!("voz fora do encontro"));
    }
    #[test]
    fn etemon_batalha_marcas_por_golpe() {
        let mut j = batalha(400);
        j.f.original = true;
        let mut l = Duelo::novo(&j, 162, (398.767,146.395), 1, Some(3));
        l.fase = 2;
        for (g, esperado) in [(44,vec![152,26]),(47,vec![152,34]),(42,vec![152,152]),(92,vec![])] {
            l.atual = g;
            l.tempo = 0.;
            let mut sons = Vec::new();
            for _ in 1..=25 {
                let antes = l.tempo;
                l.tempo += 1. / 30.;
                l.sons_tecnica_etemon(&j, antes, |s| sons.push(s));
                l.sons_tecnica_etemon(&j, l.tempo, |_| panic!("som repetido"));
            }
            assert_eq!(sons, esperado);
        }
        l.atual = 44;
        l.ilha = Some(9);
        l.sons_tecnica_etemon(&j, 0., |_| panic!("voz no vendedor"));
    }

    #[test]
    fn espera_sem_pm_e_respeita_ordens() {
        let mut j = batalha(400);
        j.f.pm = 29;
        let mut l = j.luta.take().unwrap();
        assert_eq!(l.lados[1].especial, 255);
        for ordem in [Ordem::Defender, Ordem::Afastar, Ordem::Livre] {
            l.ordem = ordem;
            assert_eq!(l.tecnica(&j, 0), None);
        }
        assert_eq!(l.lados[0].espera, 80);
        l.rivais[0].pm = 0;
        assert_eq!(l.tecnica(&j, 1), None);
        assert_eq!(l.lados[1].espera, 80);
        l.lados[0].carga = l.lados[0].meta;
        l.armado = true;
        assert_eq!(l.tecnica(&j, 0), Some(59));
        l.armado = false;
        j.f.pm = 30;
        assert_eq!(l.tecnica(&j, 0), Some(2));
    }

    #[test]
    fn modere_prioriza_pm_e_inteligencia_da_desconto() {
        let mut j = batalha(200);
        let mut l = j.luta.take().unwrap();
        l.lados[0].golpes = [35, 2, 255, 255];
        l.ordem = Ordem::Moderado;
        assert_eq!(l.tecnica(&j, 0), Some(2));
        for (int, minimo, gasto) in [
            (699, 30, 30),
            (700, 29, 28),
            (800, 27, 27),
            (900, 26, 25),
            (999, 24, 24),
        ] {
            assert_eq!(custo_parceiro(30, int, false), (minimo, gasto));
        }
        assert_eq!(custo_parceiro(30, 700, true), (43, 42));
        j.f.criacao.atributos[5] = 999;
        j.f.pm = 24;
        assert_eq!(l.tecnica(&j, 0), Some(2));
        l.atual = 2;
        l.fase = 1;
        l.acertar(&mut j, &mut Som::silencioso());
        assert_eq!(j.f.pm, 0);
    }

    #[test]
    fn kokatorimon_sem_fuga_apenas_no_encontro_de_mist03() {
        let mut j = batalha(500);
        j.f.original = true;
        let l = Duelo::novo(&j, 168, (330.794, 134.801), 0, Some(117));
        assert!(!l.ordens.contains(&Ordem::Fugir));
        assert_eq!((l.ativo().pv, l.ativo().pm, l.ativo().bits), (4200, 4800, 2800));
        let outro = Duelo::novo(&j, 168, (330.794, 134.801), 0, Some(118));
        assert!(outro.ordens.contains(&Ordem::Fugir));
    }

    #[test]
    fn guardas_do_monte_sem_fuga_e_com_ordens() {
        let mut j=batalha(400);
        j.f.original=true;
        for (a,id,vida,pm,bits) in [(204,131,4400,3900,2600),(247,130,6800,6000,4800),(222,136,8600,7800,6200)]{
            let l=Duelo::novo(&j,id,(256.,160.),0,Some(a));
            assert!(!l.solo && !l.ordens.contains(&Ordem::Fugir));
            assert!(l.ordens.contains(&Ordem::Atacar));
            assert_eq!((l.ativo().pv,l.ativo().pm,l.ativo().bits),(vida,pm,bits));
            assert!(Duelo::novo(&j,id,(256.,160.),0,Some(253)).ordens.contains(&Ordem::Fugir));
        }
    }
    #[test]
    fn megadramon_sem_fuga_apenas_no_duelo_oficial() {
        let mut j = batalha(400);
        j.f.original = true;
        let l=Duelo::novo(&j,172,(399.886,145.353),0,Some(254));
        assert_eq!((l.ativo().pv,l.ativo().pm,l.ativo().bits),(7500,8000,5500));
        assert!(l.ordens.contains(&Ordem::Atacar));
        assert!(!l.solo && !l.ordens.contains(&Ordem::Fugir));
        for (a,id) in [(253,172),(254,85)] {
            assert!(Duelo::novo(&j,id,(400.,150.),0,Some(a)).ordens.contains(&Ordem::Fugir));
        }
    }
    #[test]
    fn mansao_sem_fuga_somente_nos_dois_duelos_do_roteiro() {
        let mut j = batalha(400);
        j.f.original = true;
        for (area, id, pos, pv, bits) in [
            (68, 90, (171.102, 167.903), 4800, 3000),
            (221, 148, (683.683, 173.730), 5800, 3500),
        ] {
            let l=Duelo::novo(&j,id,pos,0,Some(area));
            assert_eq!((l.ativo().pv,l.ativo().bits),(pv,bits));
            assert!(!l.solo && !l.ordens.contains(&Ordem::Fugir));
            assert!(l.ordens.contains(&Ordem::Atacar));
            for (a,n) in [(102,id),(area,101)] {
                assert!(Duelo::novo(&j,n,pos,0,Some(a)).ordens.contains(&Ordem::Fugir));
            }
        }
    }
    #[test]
    fn raros_sem_fuga_mantem_ordens_itens_e_um_adversario() {
        let mut j = batalha(400);
        j.f.original = true;
        let mut som = Som::silencioso();
        assert!(bolsa::receber(&mut j.f, 0, 1));
        j.f.pv = j.f.max / 2;
        for (area, id, pos, pv, bits) in [
            (12, 173, (368.491, 133.358), 5200, 3600),
            (19, 137, (979.807, 250.574), 4800, 2800),
            (153, 149, (548.011, 355.214), 5600, 4000),
        ] {
            let mut l = Duelo::novo(&j, id, pos, 0, Some(area));
            // Piximon divide a clareira com outros atores. A luta usa P250=1.
            let outros = j.elenco.em(12, 12);
            l.reunir(&j, &outros, pos);
            assert_eq!(l.oponentes().len(), 1);
            assert_eq!((l.ativo().id, l.ativo().pv, l.ativo().max, l.ativo().bits),
                (id, pv, pv, bits));
            assert!(!l.solo && !l.ordens.contains(&Ordem::Fugir));
            assert!(l.ordens.contains(&Ordem::Atacar));
            j.luta = Some(l);
            quadro(&mut j, &mut som, MENU);
            assert!(j.luta.as_ref().unwrap().nos_itens);
            for tecla in [VOLTAR, VOLTAR, OK] {
                quadro(&mut j, &mut som, tecla);
            }
            assert!(j.modo == Modo::Batalha && j.luta.is_some());
            let comum = Duelo::novo(&j, id, pos, 0, Some(102));
            assert!(comum.ordens.contains(&Ordem::Fugir));
        }
    }

    #[test]
    fn garurumon_revanche_ignora_ordens_itens_fuga_e_finalizador_manual() {
        let mut j = batalha(400);
        j.f.original = true;
        assert!(bolsa::receber(&mut j.f, 0, 1));
        j.f.pv = j.f.max / 2;
        let quantidade = bolsa::quantidade(&j.f, 0);
        let mut som = Som::silencioso();
        // Conferir primeiro que há item utilizável, mas não há fuga.
        j.luta = Some(Duelo::novo(&j, 144, (429.452, 294.184), 0, Some(95)));
        quadro(&mut j, &mut som, MENU);
        assert!(j.luta.as_ref().unwrap().nos_itens);
        for tecla in [VOLTAR, VOLTAR, OK] {
            quadro(&mut j, &mut som, tecla);
        }
        assert!(j.modo == Modo::Batalha && j.luta.is_some());
        assert_eq!(bolsa::quantidade(&j.f, 0), quantidade);

        j.f.campanha = serde_json::from_value(serde_json::json!({
            "flags": [195], "dia_luta": 14
        })).unwrap();
        j.f.campanha.campo(95, 0, 15);
        j.f.campanha.povoar_hora(95, 16, &mut vec![]);
        let mut l = Duelo::novo(&j, 144, (429.452, 294.184), 0, Some(95));
        assert!(l.solo);
        l.lados[0].carga = l.lados[0].meta;
        assert!(l.lados[0].pronto());
        j.luta = Some(l);
        for b in [DIR, BAIXO, MENU, OK, VOLTAR, OK, ESPECIAL, MAIS, MENOS, EXTRA] {
            // Sem avanço do relógio, para separar uma ordem do especial automático.
            atualizar(&mut j, Teclas { novas: b, pressionadas: b, ..Default::default() }, 0., &mut som);
            let l = j.luta.as_ref().unwrap();
            assert!(j.modo == Modo::Batalha && !l.nos_itens && !l.armado);
            assert!(l.selecao == 0 && l.ordem == Ordem::Livre);
            assert_eq!(bolsa::quantidade(&j.f, 0), quantidade);
        }
    }

    #[test]
    fn garurumon_dois_desafios_sem_fuga_so_em_frzl08() {
        let mut j = batalha(500);
        j.f.original = true;
        let duelo = |j: &Jogo, area| Duelo::novo(j, 144, (429.452, 294.184), 0, Some(area));
        let primeiro = duelo(&j, 95);
        assert!(!primeiro.solo && !primeiro.ordens.contains(&Ordem::Fugir));
        let n = primeiro.ativo();
        assert_eq!((n.pv, n.max, n.pm, n.bits), (4200, 4200, 4500, 3200));
        for (hora, vida) in [(15, 2100), (16, 2100), (17, 4200)] {
            j.f.campanha = serde_json::from_value(serde_json::json!({
                "flags": [195], "dia_luta": 8
            })).unwrap();
            j.f.campanha.campo(95, 0, 9);
            j.f.campanha.povoar_hora(95, hora, &mut vec![]);
            let segundo = duelo(&j, 95);
            assert!(segundo.solo && !segundo.ordens.contains(&Ordem::Fugir));
            assert_eq!((segundo.ativo().pv, segundo.ativo().max), (vida, 4200));
            let comum = duelo(&j, 97);
            assert!(!comum.solo && comum.ordens.contains(&Ordem::Fugir));
        }
    }

    #[test]
    fn etemon_sem_fuga_apenas_na_emboscada_de_mayo04a() {
        let mut j = batalha(500);
        j.f.original = true;
        let l = Duelo::novo(&j, 162, (398.767, 146.395), 0, Some(3));
        assert!(!l.ordens.contains(&Ordem::Fugir));
        assert_eq!((l.ativo().pv, l.ativo().pm, l.ativo().bits), (5600, 5600, 7777));
        let outro = Duelo::novo(&j, 162, (398.767, 146.395), 0, Some(9));
        assert!(outro.ordens.contains(&Ordem::Fugir));
    }

    #[test]
    fn aurora_custo_de_rockmon_e_resgate_de_whamon() {
        let mut j=batalha(600);
        j.f.original=true;
        for (mapa,id,pm,saldo) in [(143,112,4600,4600),(166,108,4700,4442),(248,108,4700,4442)] {
            let mut l=Duelo::novo(&j,id,(240.,350.),0,Some(mapa));
            l.rivais[0].pm=pm;
            l.atual=22;
            l.fase=2;
            l.iniciar_gasto(&mut j);
            assert_eq!(l.ativo().pm,saldo);
            l.fase=1;
            j.f.pm=600;
            l.iniciar_gasto(&mut j);
            assert_eq!(j.f.pm,342);
        }
    }
    #[test]
    fn lagrima_pantano_distingue_desafio_e_encontro_noturno() {
        let mut j=batalha(500);
        j.f.original=true;
        for (mapa,id,pv,pm,saldo) in [(139,109,1100,1000,1000),(138,110,2100,2000,1958)] {
            let mut l=Duelo::novo(&j,id,(240.,350.),0,Some(mapa));
            assert_eq!((l.ativo().pv,l.ativo().pm),(pv,pm));
            assert_eq!(l.ordens.contains(&Ordem::Fugir),id==110);
            l.atual=23;
            l.fase=2;
            l.iniciar_gasto(&mut j);
            assert_eq!(l.ativo().pm,saldo);
            l.fase=1;
            j.f.pm=100;
            l.iniciar_gasto(&mut j);
            assert_eq!(j.f.pm,58);
        }
    }

    #[test]
    fn meltdown_pm_de_encontro_e_de_campo() {
        let mut j=batalha(100);
        j.f.original=true;
        for (area,id,antes,apos) in [(86,113,2800,2800),(222,136,7800,7800),
            (225,174,9999,9999),(249,88,4800,4482)] {
            let mut l=Duelo::novo(&j,id,(390.,256.),0,Some(area));
            l.fase=2;
            l.atual=7;
            l.rivais[0].pm=antes;
            l.iniciar_gasto(&mut j);
            assert_eq!(l.ativo().pm,apos,"área {area} id {id}");
        }
    }

    #[test]
    fn patamon_sem_fuga_e_sem_gasto_de_pm_apenas_para_o_adversario() {
        let mut j = batalha(500);
        j.f.original = true;
        let mut l = Duelo::novo(&j, 151, (241., 367.), 0, Some(72));
        assert!(!l.ordens.contains(&Ordem::Fugir));
        assert_eq!((l.ativo().pv, l.ativo().pm, l.ativo().bits), (1000, 1000, 500));
        l.fase = 2;
        l.atual = 13;
        l.iniciar_gasto(&mut j);
        assert_eq!(l.ativo().pm, 1000);
        l.fase = 1;
        l.atual = 2;
        j.f.pm = 100;
        l.iniciar_gasto(&mut j);
        assert_eq!(j.f.pm, 70);
        let outro = Duelo::novo(&j, 151, (241., 367.), 0, Some(71));
        assert!(outro.ordens.contains(&Ordem::Fugir));
    }

    #[test]
    fn ordens_por_inteligencia_e_tecnicas_aprendidas() {
        use Ordem::*;
        let basicas = [Livre, Atacar, Moderado, Afastar, Defender];
        for int in [99, 100, 199, 200, 299, 300, 399, 400, 499] {
            let j = batalha(int);
            let ordens = &j.luta.as_ref().unwrap().ordens;
            let n = 1 + int as usize / 100;
            assert!(ordens[..n] == basicas[..n], "INT {int}");
            assert!(ordens[n..] == [Fugir], "INT {int}");
        }
        let mut j = batalha(500);
        assert!(j.luta.as_ref().unwrap().ordens == [Livre, Tecnica(0), Afastar, Defender, Fugir]);
        j.f.aprender(0);
        j.f.aprender(4);
        j.luta = Some(Duelo::novo(&j, 3, (288., 211.), 0, None));
        let l = j.luta.as_ref().unwrap();
        assert!(
            l.ordens
                == [
                    Livre,
                    Tecnica(0),
                    Tecnica(1),
                    Tecnica(2),
                    Afastar,
                    Defender,
                    Fugir
                ]
        );
        let mut s = Som::silencioso();
        quadro(&mut j, &mut s, DIR);
        quadro(&mut j, &mut s, DIR);
        quadro(&mut j, &mut s, OK);
        for _ in 3..31 {
            quadro(&mut j, &mut s, 0);
        }
        let l = j.luta.as_ref().unwrap();
        assert!(l.ordem == Tecnica(1));
        assert_eq!((l.fase, l.atual), (1, 0));
    }

    #[test]
    fn disco_em_batalha_cura_uma_vez_e_retorna_as_ordens() {
        let mut j = batalha(70);
        let mut s = Som::silencioso();
        // A mochila começa com duas curas pequenas e um piloto automático.
        assert_eq!(itens(&j), [(0, "Cura P")]);
        for (pv, depois, quantidade) in [(800, 800, 2), (30, 530, 1), (530, 800, 0)] {
            j.f.pv = pv;
            quadro(&mut j, &mut s, MENU);
            assert!(j.luta.as_ref().unwrap().nos_itens);
            quadro(&mut j, &mut s, OK);
            assert_eq!(j.f.pv, depois);
            assert_eq!(bolsa::quantidade(&j.f, 0), quantidade);
            let l = j.luta.as_ref().unwrap();
            assert!(!l.nos_itens && l.selecao == 0 && l.ordem == Ordem::Livre);
            assert_eq!(j.modo, Modo::Batalha);
        }
        quadro(&mut j, &mut s, MENU);
        assert!(!j.luta.as_ref().unwrap().nos_itens);
        assert_eq!(bolsa::quantidade(&j.f, 22), 1);
    }

    #[test]
    fn final_com_e_e_reforco_alternando_q_e() {
        let mut j = batalha(70);
        let mut s = Som::silencioso();
        let pm = j.f.pm;
        quadro(&mut j, &mut s, ESPECIAL);
        assert!(!j.luta.as_ref().unwrap().armado);
        // Avança só a carga até o último instante antes do primeiro ataque.
        let l = j.luta.as_mut().unwrap();
        l.quadro = 30;
        l.lados[0].carga = l.lados[0].meta;
        quadro(&mut j, &mut s, ESPECIAL); // E
        let l = j.luta.as_ref().unwrap();
        assert!(l.especial && !l.armado && !l.lados[0].pronto());
        assert_eq!((l.fase, l.atual, l.carga), (1, 59, 40));
        let vida = l.ativo().pv;
        for i in 1..=11 {
            quadro(&mut j, &mut s, if i % 2 == 1 { EXTRA } else { ESPECIAL });
            let l = j.luta.as_ref().unwrap();
            assert_eq!(l.carga, (40 + i * 6).min(100));
            assert_eq!(l.ativo().pv, vida);
        }
        quadro(&mut j, &mut s, 0);
        let l = j.luta.as_ref().unwrap();
        assert!(l.acertou);
        let minimo = j
            .regras
            .dano(59, l.lados[0].atq, l.lados[1].def, l.ativo().id, 90, 100);
        assert!(vida - l.ativo().pv >= minimo.min(vida));
        assert_eq!(j.f.pm, pm);
    }

    #[test]
    fn dano_e_afinidade() {
        let r = Regras::novo(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("recursos")
                .as_path(),
        );
        assert_eq!(r.golpes[2].poder, 66);
        assert_eq!(r.golpes[2].pm, 30);
        assert_eq!(r.dano(2, 999, 0, 3, 100, 40), r.dano(2, 500, 0, 3, 100, 40));
        assert_eq!(r.dano(2, 0, 999, 3, 100, 40), 1);
        assert_eq!(
            r.dano(59, 80, 1, 3, 100, 40),
            r.dano(59, 80, 900, 3, 100, 40)
        );
        assert!(r.dano(59, 80, 1, 3, 100, 80) >= r.dano(59, 80, 1, 3, 100, 40));
    }
}
