use crate::{
    colisao::*,
    combate::{Duelo, Regras},
    janela::*,
    mapas::*,
    som::Som,
};
fn sem_pm() -> i32 {
    -1
}
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
type P = (f32, f32);
pub fn dist(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
pub const TREINO: [(P, &str); 6] = [
    ((320., 254.), "Velocidade"),
    ((464., 391.), "Vitalidade"),
    ((205., 387.), "Defesa"),
    ((240., 508.), "Força"),
    ((500., 185.), "PM"),
    ((115., 178.), "Inteligência"),
];
pub fn habitantes(m: usize) -> &'static [(u32, P)] {
    match m {
        0 => &[(46, (321., 452.))],
        1 => &[(117, (336., 192.))],
        2 => &[(17, (367., 287.))],
        4 => &[
            (3, (309., 201.)),
            (4, (162., 395.)),
            (34, (441., 478.)),
            (83, (545., 214.)),
        ],
        5 => &[(17, (548., 278.)), (4, (344., 340.))],
        6 => &[(83, (306., 262.)), (17, (609., 213.))],
        7 => &[(34, (404., 249.)), (46, (461., 458.))],
        8 | 9 => &[(38, (238., 263.))],
        _ => &[],
    }
}
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Ficha {
    #[serde(default)]
    pub original: bool,
    #[serde(default)]
    pub ordem_itens: Vec<u8>,
    #[serde(default)]
    pub equipados: Vec<usize>,
    #[serde(default)]
    pub criados: Vec<u32>,
    #[serde(default)]
    pub jogador: String,
    #[serde(default)]
    pub parceiro: String,
    #[serde(default)]
    pub campanha: crate::campanha::Campanha,
    #[serde(default = "crate::bolsa::vazia")]
    pub banco: crate::bolsa::Bolsa,
    #[serde(default)]
    pub criacao: crate::criacao::Criacao,
    #[serde(default)]
    pub(crate) ciclo: crate::criacao::Ciclo,
    #[serde(default = "sem_pm")]
    pub pm: i32,
    #[serde(default)]
    pub bolsa: crate::bolsa::Bolsa,
    #[serde(default)]
    pub visitou: Vec<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exploracao: Option<(usize, P)>,
    #[serde(default)]
    pub derrotou: Vec<(usize, u32)>,
    #[serde(skip)]
    pub no_chao: Vec<crate::bolsa::Queda>,
    #[serde(default)]
    pub coleta: crate::coleta::Coleta,
    pub m: usize,
    pub pos: P,
    pub amigo: u32,
    pub pv: i32,
    pub max: i32,
    pub comida: i32,
    pub fome: f32,
    pub dia: u32,
    pub minutos: f32,
    pub treino: [u8; 6],
    pub xp: u32,
    pub laço: i32,
    pub missao: usize,
    pub feitos: [u8; 10],
    pub colheu: u32,
    #[serde(default)]
    pub dia_fruta: u32,
    pub dinheiro: i32,
}
impl Default for Ficha {
    fn default() -> Self {
        Self {
            campanha: Default::default(),
            original: false,
            ordem_itens: Vec::new(),
            equipados: Vec::new(),
            criados: Vec::new(),
            jogador: String::new(),
            parceiro: String::new(),
            banco: crate::bolsa::vazia(),
            criacao: Default::default(),
            ciclo: Default::default(),
            pm: -1,
            bolsa: Default::default(),
            visitou: vec![],
            exploracao: None,
            derrotou: vec![],
            no_chao: vec![],
            coleta: Default::default(),
            m: 0,
            pos: INICIO,
            amigo: 3,
            pv: 100,
            max: 100,
            comida: 4,
            fome: 83.,
            dia: 1,
            minutos: 510.,
            treino: [0; 6],
            xp: 0,
            laço: 55,
            missao: 0,
            feitos: [0; 10],
            colheu: 0,
            dia_fruta: 0,
            dinheiro: 200,
        }
    }
}
impl Ficha {
    pub fn objetivo(&self) -> &'static str {
        match self.missao {
            0 => "Fale com Jijimon em casa",
            1 => "Treine na Academia Verde",
            2 => "Vença Ogremon na floresta",
            3 => "Encontre Drimogemon no desfiladeiro",
            4 => "Volte à casa de Jijimon",
            _ => "Passagem aberta • Explore a ilha",
        }
    }
    pub fn destino(&self, i: usize) -> usize {
        if i == 8 && self.missao >= 4 {
            9
        } else {
            i
        }
    }
    pub fn ler(path: &Path) -> Option<Self> {
        let s: Self = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        if s.m >= NOMES.len()
            || !livre(s.m, s.pos.0, s.pos.1)
            || s.max < 1
            || s.max > 9999
            || s.pv < 1
            || s.pv > s.max
            || s.amigo == 0
            || s.amigo >= 180
            || s.dia > 1_000_000
            || s.missao > 5
            || s.xp > 100000
            || s.treino.iter().any(|&n| n > 30)
            || !(0.0..1440.).contains(&s.minutos)
        {
            None
        } else {
            Some(s)
        }
    }
    pub fn salvar(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("novo");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        if Self::ler(path).is_some() {
            std::fs::copy(path, path.with_extension("bak"))?;
        }
        std::fs::rename(&tmp, path)
    }
    pub fn alimentar(&mut self) -> bool {
        if self.comida == 0 {
            return false;
        }
        self.ingerir(38);
        self.comida -= 1;
        self.fome = (self.fome + 36.).min(100.);
        self.pv = (self.pv + 42).min(self.max);
        self.laço = (self.laço + 4).min(100);
        true
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo {
    Titulo,
    Inicio,
    Campo,
    Menu,
    Conversa,
    Batalha,
    Guia,
    Atlas,
    Equipe,
    Confirma,
    Visor,
    Evoluir,
    Loja,
    Bolsa,
    Banco,
}
pub struct Viagem {
    pub d: usize,
    pub alvo: P,
    pub t: f32,
    pub mudou: bool,
}
pub struct Jogo {
    pub pc: crate::original::Fluxo,
    pub(crate) pasta_filmes:PathBuf,
    pub pergunta: u8,
    pub tem_aparelho: bool,
    pub comparar: bool,
    pub regras: Regras,
    pub itens: crate::bolsa::Catalogo,
    pub elenco: crate::elenco::Elenco,
    pub dados: crate::ficha::Dados,
    pub pagina: usize,
    pub formas: Vec<u32>,
    pub anterior: u32,
    pub efeito: f32,
    pub f: Ficha,
    pub modo: Modo,
    pub escolha: usize,
    pub sair: bool,
    pub arquivo: PathBuf,
    pub salvo: bool,
    pub ang: f32,
    pub seg: P,
    pub ang2: f32,
    pub anda: bool,
    pub segue: bool,
    pub hist: VecDeque<P>,
    pub mov: f32,
    pub tempo: f32,
    pub zoom: f32,
    pub popup: String,
    pub dura: f32,
    pub fala: String,
    pub autor: String,
    pub viagem: Option<Viagem>,
    pub trava: f32,
    pub luta: Option<Duelo>,
    pub explorando: Option<usize>,
    pub mudo: bool,
    pub guia_de: Modo,
    pub veio: Modo,
    pub lista: Vec<(u32, String)>,
    pub giro: f32,
    pub pose: u8,
    pub tamanho: f32,
    pub proximo: u32,
    pub mouse: (i32, i32),
    pub espera: f32,
}
impl Jogo {
    pub fn novo(dir: &Path, arquivo: PathBuf) -> Self {
        let lista = std::fs::read_to_string(dir.join("atores/lista.txt"))
            .unwrap()
            .lines()
            .filter_map(|l| {
                let (a, b) = l.trim_start_matches('\u{feff}').split_once('|')?;
                Some((a.parse().ok()?, b.to_string()))
            })
            .collect();
        let salvo =
            Ficha::ler(&arquivo).is_some() || Ficha::ler(&arquivo.with_extension("bak")).is_some();
        Self {
            pc: Default::default(),
            pasta_filmes:dir.join("desfecho"),
            pergunta: 0,
            tem_aparelho: true,
            comparar: false,
            regras: Regras::novo(dir),
            itens: crate::bolsa::Catalogo::novo(dir),
            elenco: crate::elenco::Elenco::novo(dir),
            dados: crate::ficha::Dados::novo(dir),
            pagina: 0,
            formas: Vec::new(),
            anterior: 0,
            efeito: 0.,
            f: Ficha::default(),
            modo: Modo::Titulo,
            escolha: if salvo { 1 } else { 0 },
            sair: false,
            arquivo,
            salvo,
            ang: 0.,
            seg: (385., 415.),
            ang2: 0.,
            anda: false,
            segue: false,
            hist: VecDeque::new(),
            mov: 0.,
            tempo: 0.,
            zoom: 3.,
            popup: String::new(),
            dura: 0.,
            fala: String::new(),
            autor: String::new(),
            viagem: None,
            trava: 0.,
            luta: None,
            explorando: None,
            mudo: false,
            guia_de: Modo::Campo,
            veio: Modo::Titulo,
            lista,
            giro: 0.6,
            pose: 0,
            tamanho: 1.,
            proximo: 0,
            mouse: (0, 0),
            espera: 0.,
        }
    }
    pub fn nome(&self, id: u32) -> &str {
        self.lista
            .iter()
            .find(|e| e.0 == id)
            .map(|r| r.1.as_str())
            .unwrap_or("Digimon")
    }
    pub fn aviso(&mut self, s: impl Into<String>) {
        self.proximo = 0;
        self.popup = s.into();
        self.dura = 2.5
    }
    pub fn dizer(&mut self, a: &str, msg: &str) {
        self.autor = a.into();
        self.fala = msg.into();
        self.pc.tempo_fala = 0.;
        self.modo = Modo::Conversa;
        self.anda = false;
        self.segue = false
    }
    pub fn salvar(&mut self) {
        self.tentar_salvar();
    }
    pub fn tentar_salvar(&mut self) -> bool {
        if self.f.original && !self.pc.salva() {
            self.aviso("Partida sem cartão de memória");
            return false;
        }
        if self.f.salvar(&self.arquivo).is_ok() {
            self.salvo = true;
            self.aviso("Progresso salvo no PC");
            true
        } else {
            self.aviso("Não foi possível gravar o progresso");
            false
        }
    }
    pub fn preparar(&mut self, cheio: bool) {
        self.f.preparar_criacao();
        if self.f.original && !self.f.criados.contains(&self.f.amigo) {
            self.f.criados.push(self.f.amigo);
        }
        let max = self.f.criacao.atributos[0].clamp(1, 9999);
        let maxpm = self.f.criacao.atributos[1].clamp(0, 9999);
        if cheio || self.f.pm < 0 {
            self.f.pm = maxpm
        }
        self.f.pm = self.f.pm.min(maxpm);
        self.f.pv = if cheio {
            max
        } else {
            (self.f.pv * max / self.f.max.max(1)).clamp(1, max)
        };
        self.f.max = max;
    }
    pub fn visiveis(&self) -> Vec<(u32, P)> {
        habitantes(self.f.m)
            .iter()
            .enumerate()
            .filter_map(|(i, &a)| (self.f.feitos[self.f.m] & (1 << i) == 0).then_some(a))
            .collect()
    }
    pub fn situar(&mut self, m: usize, p: P) {
        self.f.m = m;
        self.f.pos = p;
        self.seg = p;
        self.hist.clear();
        self.anda = false;
        self.segue = false;
        self.trava = 0.42;
        let atores = self.visiveis();
        self.seg = acompanhar(
            p,
            p,
            p,
            self.f.amigo,
            &mut self.hist,
            0.,
            &atores,
            |x, y| livre(m, x, y),
        );
        self.ang = 0.;
        self.ang2 = 0.35;
    }
    fn abertura(&mut self) {
        self.modo = Modo::Inicio;
        self.pergunta = 0;
        self.tem_aparelho = true;
        self.escolha = 0;
        self.dura = 0.;
    }
    fn responder(&mut self, k: Teclas, s: &mut Som) {
        if k.nova(VOLTAR) {
            self.escolha = 0;
            if self.pergunta == 0 {
                self.modo = Modo::Titulo
            } else {
                self.pergunta -= 1;
                if self.pergunta == 0 {
                    self.escolha = usize::from(!self.tem_aparelho)
                }
            }
            return;
        }
        let mut ok = k.nova(OK);
        if self.pergunta < 2 {
            if k.nova(CIMA | BAIXO | ESQ | DIR) {
                self.escolha = 1 - self.escolha;
                s.efeito(0)
            }
            let (x, y) = k.mouse;
            if (self.mouse != k.mouse || k.nova(CLICK))
                && (406..1049).contains(&x)
                && (447..516).contains(&y)
            {
                self.escolha = usize::from(x >= 726);
                ok |= k.nova(CLICK)
            }
            self.mouse = k.mouse
        } else {
            ok |= k.nova(CLICK)
        }
        if ok {
            s.efeito(1);
            match self.pergunta {
                0 => {
                    self.tem_aparelho = self.escolha == 0;
                    self.escolha = 0;
                    self.pergunta = 1
                }
                1 => {
                    self.pergunta = 2;
                    s.efeito(4)
                }
                _ => {
                    let id = if self.escolha == 0 { 3 } else { 17 };
                    self.iniciar(false);
                    if id != 3 {
                        self.f = Ficha {
                            amigo: id,
                            ..Default::default()
                        };
                        self.preparar(true);
                        self.situar(0, INICIO)
                    }
                }
            }
        }
    }
    pub fn iniciar(&mut self, continuar: bool) {
        self.f = if continuar {
            if let Some(salva) = Ficha::ler(&self.arquivo) {
                salva
            } else if let Some(copia) = Ficha::ler(&self.arquivo.with_extension("bak")) {
                self.aviso("Progresso recuperado da cópia de segurança");
                copia
            } else {
                self.aviso("Não foi possível ler seu progresso");
                return;
            }
        } else {
            Ficha::default()
        };
        if !self.lista.iter().any(|p| p.0 == self.f.amigo) {
            self.f.amigo = 3
        }
        self.preparar(!continuar);
        self.modo = Modo::Campo;
        self.luta = None;
        self.escolha = 0;
        self.situar(self.f.m, self.f.pos);
        self.viagem = Some(Viagem {
            t: 0.31,
            d: self.f.m,
            alvo: self.f.pos,
            mudou: true,
        });
        if !continuar {
            self.aviso("X para interagir   •   M para ver as rotas")
        }
    }
    pub fn viajar(&mut self, d: usize, alvo: P, s: &mut Som) {
        if self.viagem.is_none() {
            self.viagem = Some(Viagem {
                t: 0.,
                d: self.f.destino(d),
                alvo,
                mudou: false,
            });
            s.efeito(5);
            self.anda = false;
            self.segue = false
        }
    }
    pub fn faixa(&self) -> u8 {
        if let Some(filme)=&self.pc.filme{return filme.faixa();}
        if self.modo == Modo::Conversa && self.pc.tinmon.is_some_and(|v|v.musica){
            return crate::som::VITROLA;
        }
        if self.modo == Modo::Conversa && self.pc.tema_leomon && self.f.campanha.em_resgate() {
            return crate::som::VITROLA;
        }
        if self.modo==Modo::Conversa && self.pc.vitrola.as_ref().is_some_and(|v|v.ativa()){
            return crate::som::VITROLA
        }
        if self.luta.is_some() {
            return 3;
        }
        if let Some(id) = self.explorando {
            return if matches!(id, 204 | 205 | 207 | 218 | 180 | 112 | 214 | 215) {
                1
            } else {
                2
            };
        }
        match self.modo {
            Modo::Titulo | Modo::Inicio | Modo::Confirma | Modo::Visor | Modo::Atlas => 0,
            Modo::Batalha => 3,
            _ => {
                if self.f.m < 4 {
                    1
                } else {
                    2
                }
            }
        }
    }
    pub fn alvo(&self) -> Option<(usize, P)> {
        let m = self.f.m;
        let p = self.f.pos;
        if let Some((i, e)) = saidas(m)
            .iter()
            .enumerate()
            .find(|(_, s)| dist(p, (s.x, s.y)) < 30.)
        {
            return Some((10 + i, (e.x, e.y)));
        }
        if m == 0 {
            if let Some(servico) = crate::portas::perto(p) {
                return Some(servico);
            }
        }
        if let Some((i, &(_, pos))) = habitantes(m)
            .iter()
            .enumerate()
            .filter(|(i, _)| self.f.feitos[m] & (1 << i) == 0)
            .filter(|(_, (id, q))| distancia(p, *q) < (separacao(0, *id) + 17.).max(48.))
            .min_by(|(_, (_, a)), (_, (_, b))| distancia(p, *a).total_cmp(&distancia(p, *b)))
        {
            return Some((i, pos));
        }
        if m == 3 {
            if let Some((i, (pos, _))) = TREINO
                .iter()
                .enumerate()
                .filter(|(_, e)| dist(p, e.0) < 46.)
                .min_by(|(_, a), (_, b)| dist(p, a.0).total_cmp(&dist(p, b.0)))
            {
                return Some((20 + i, *pos));
            }
            for (k, q, r) in [
                (1, (538., 446.), 55.),
                (3, (134., 550.), 60.),
                (4, (406., 175.), 54.),
            ] {
                if dist(p, q) < r {
                    return Some((20 + k, q));
                }
            }
        }
        if m == 8 && dist(p, (188., 225.)) < 52. {
            return Some((0, (188., 225.)));
        }
        saidas(m)
            .iter()
            .enumerate()
            .find(|(_, s)| dist(p, (s.x, s.y)) < 35.)
            .map(|(i, s)| (10 + i, (s.x, s.y)))
    }
    fn interagir(&mut self, k: usize, s: &mut Som) {
        let m = self.f.m;
        if k >= 30 {
            crate::portas::acao(self, k);
            return;
        }
        if k >= 20 {
            let i = k - 20;
            if self.f.fome < 10. {
                self.aviso("Alimente seu parceiro antes de treinar");
                return;
            }
            if self.f.treino[i] >= 30 {
                self.aviso("Treino completo");
                return;
            }
            self.f.treino[i] += 1;
            self.f.fome -= 9.;
            self.f.xp += 8;
            let info = self.f.treinar(i);
            self.preparar(false);
            if self.f.missao == 1 {
                self.f.missao = 2;
                self.f.feitos[4] &= !(1 << 2)
            }
            self.aviso(info);
            s.efeito(4);
            self.proximo = 1 + i as u32;
            self.anda = false;
            self.segue = false;
            return;
        }
        if k >= 10 {
            let e = saidas(m)[k - 10];
            self.viajar(e.destino, e.chegada, s);
            return;
        }
        let (id, pos) = habitantes(m)[k];
        match m{
      0=>crate::portas::colher(self,false),
      1=>match self.f.missao{
        0=>{self.f.missao=1;self.dizer("Jijimon","As pedras fecharam a passagem na floresta. Treine com seu parceiro na Academia Verde, a oeste da cidade.")},
        1=>self.dizer("Jijimon","Procure as placas da academia e use X para treinar. Palmon pode ajudar com comida."),
        2=>self.dizer("Jijimon","Ogremon está na Floresta Nativa, perto do caminho sul. Vença o desafio para ajudar Drimogemon."),
        3=>self.dizer("Jijimon","Siga ao sul na floresta. Drimogemon precisa de ajuda com as pedras no desfiladeiro."),
        4=>{self.f.missao=5;self.f.dinheiro+=500;self.f.xp+=80;self.dizer("Jijimon","A passagem ficou livre! Receba 500 Bits e 80 EXP. Vocês podem continuar explorando a ilha.")},
        _=>self.dizer("Jijimon","A passagem está aberta. Cuide bem do seu parceiro e volte sempre.")},
      2=>crate::bolsa::abrir(self,true),
      8=>if self.f.missao>=3{self.f.missao=4;self.viajar(9,self.f.pos,s);self.aviso("Passagem liberada! Volte a Jijimon.")}else{self.dizer("Drimogemon","Ajude Jijimon e vença Ogremon na floresta antes de abrirmos a passagem.")},
      9=>self.dizer("Drimogemon","Conseguimos tirar as pedras! Avise Jijimon na cidade."),
      _=>{
         self.luta=Some(Duelo::novo(self,id,pos,k,None));
         self.anda=false;self.segue=false;self.modo=Modo::Batalha;self.escolha=0;
      }
    }
    }
    fn evoluir(&mut self, k: Teclas, dt: f32, s: &mut Som) {
        if self.efeito > 0. {
            self.efeito -= dt;
            if self.efeito <= 0. {
                self.f.digievoluir(self.formas[self.escolha]);
                // A evolução troca os máximos, sem recuperar os pontos
                // já gastos. EVL_REL 3DE8..3E1C limita os valores atuais.
                if self.f.original {
                    self.f.max = self.f.criacao.atributos[0];
                }
                self.preparar(!self.f.original);
                if self.f.original {
                    crate::combate::reequipar(self);
                }
                self.aviso(format!(
                    "{} evoluiu para {}!",
                    self.nome(self.anterior),
                    self.nome(self.f.amigo)
                ));
                self.modo = if self.f.original {
                    Modo::Atlas
                } else {
                    Modo::Campo
                };
                crate::campanha::depois_da_fantasia(self);
                crate::campanha::depois_do_rei(self);
            }
            return;
        }
        if k.nova(VOLTAR | MENU) {
            self.modo = Modo::Menu;
            self.escolha = 5;
            return;
        }
        self.giro += dt * 0.43;
        if k.nova(CIMA | BAIXO | ESQ | DIR) {
            let n = self.formas.len();
            self.escolha = (self.escolha + if k.nova(CIMA | ESQ) { n - 1 } else { 1 }) % n;
            s.efeito(0);
        }
        if k.nova(OK) {
            if !self.f.progresso(self.formas[self.escolha]).pronto {
                self.aviso("Ainda faltam condições para esta evolução.");
                return;
            }
            self.anterior = self.f.amigo;
            self.efeito = 2.4;
            self.dura = 0.;
            s.efeito(4)
        }
    }
    pub fn desafiar(&mut self, n: crate::elenco::Npc, area: usize) {
        let mut luta = Duelo::novo(self, n.id, n.p, 0, Some(area));
        luta.roteiro(self, area);
        self.luta = Some(luta);
        self.escolha = 0;
        self.dura = 0.;
    }
    fn batalha(&mut self, k: Teclas, dt: f32, s: &mut Som) {
        crate::combate::atualizar(self, k, dt, s)
    }
    fn campo(&mut self, k: Teclas, dt: f32, s: &mut Som) {
        if k.nova(MENU | VOLTAR) {
            self.modo = Modo::Menu;
            self.escolha = 0;
            s.efeito(1);
            return;
        }
        if k.nova(GUIA) {
            self.guia_de = Modo::Campo;
            self.modo = Modo::Guia;
            return;
        }
        if k.nova(MAIS | MENOS) {
            self.zoom = (self.zoom + if k.nova(MAIS) { 0.5 } else { -0.5 }).clamp(2.5, 4.)
        }
        let (dx, dy) = (k.dx(), k.dy());
        let vel = if k.seg(CORRER) { 110. } else { 65. };
        let passo = vel * dt / dx.hypot(dy).max(1.);
        let ant = self.f.pos;
        let m = self.f.m;
        let obst = self.visiveis();
        if dx != 0. || dy != 0. {
            self.ang = dx.atan2(dy)
        }
        let p = andar(ant, (dx * passo, dy * passo * 0.8), &obst, |x, y| {
            livre(m, x, y)
        });
        let (x, y) = p;
        self.anda = dist(p, ant) > 0.01;
        if self.anda {
            self.mov += dt * vel / 65.
        }
        self.f.pos = p;
        let inicio = self.seg;
        self.seg = acompanhar(
            p,
            ant,
            inicio,
            self.f.amigo,
            &mut self.hist,
            vel * dt * 1.28,
            &obst,
            |x, y| livre(m, x, y),
        );
        self.segue = dist(inicio, self.seg) > 0.05;
        if self.segue {
            self.ang2 = (self.seg.0 - inicio.0).atan2(self.seg.1 - inicio.1)
        }
        self.relogio(dt);
        self.trava = (self.trava - dt).max(0.);
        if self.trava == 0. {
            for e in saidas(m) {
                if dist(p, (e.x, e.y)) < 13.5 {
                    self.viajar(e.destino, e.chegada, s);
                    return;
                }
            }
            if k.nova(OK) {
                if self.proximo != 0 {
                    self.proximo = 0;
                    return;
                }
                if let Some((i, pt)) = self.alvo() {
                    self.ang = (pt.0 - x).atan2(pt.1 - y);
                    s.efeito(1);
                    self.interagir(i, s);
                } else {
                    self.aviso("Aproxime-se de alguém ou de uma passagem")
                }
            }
        }
    }
    /// DG.SCN usa os modos 2 e 1 ao entrar nas duas zonas do Bosque.
    pub fn ritmo_ilha(&self) -> f32 {
        match self.pc.posicao.map(|p| p.0).or(self.explorando) {
            Some(79..=82) if self.f.original => 0.5,
            Some(83..=87) if self.f.original => 2.,
            _ => 1.,
        }
    }
    pub fn relogio(&mut self, dt: f32) {
        let minutos = if self.f.original {
            dt * self.ritmo_ilha()
        } else {
            dt * 2.
        };
        // Usar as fronteiras do relógio da ficha. Somar os mesmos dt
        // em um segundo acumulador pode adiantar um minuto após um treino.
        let inicio = self.f.minutos.floor();
        self.f.minutos += minutos;
        let decorridos = self.f.minutos.floor() - inicio;
        let prazo = self.f.banheiro();
        if let Some(msg) = self.f.tempo_criacao(decorridos) {
            self.aviso(msg)
        }
        if prazo && !self.f.banheiro() && self.modo == Modo::Atlas && self.luta.is_none() {
            crate::higiene::iniciar(&mut self.pc, &self.f, crate::higiene::Uso::Campo);
        }
        self.f.fome = (self.f.fome - minutos * 0.11).max(0.);
        if self.f.minutos >= 1440. {
            self.amanhecer()
        }
    }
    fn amanhecer(&mut self) {
        self.f.dia += 1;
        self.f.minutos = (self.f.minutos - 1440.).max(0.);
        self.f.feitos.fill(0);
        self.f.derrotou.clear()
    }
    pub fn atualizar(
        &mut self,
        mut k: Teclas,
        dt: f32,
        s: &mut Som,
        mundo: &crate::paisagem::Mundo,
    ) {
        self.dura -= dt;
        self.tempo += dt;
        if self.dura < 0.18 || k.seg(ESQ | DIR | CIMA | BAIXO) || k.nova(MENU | VOLTAR) {
            self.proximo = 0
        }
        if k.nova(SOM) {
            self.mudo = !self.mudo;
            s.volume(if self.mudo { 0. } else { 0.78 });
            self.aviso(if self.mudo {
                "Som desativado"
            } else {
                "Som ativado"
            })
        }
        s.musica(self.faixa());
        crate::higiene::atualizar(self, dt, s);
        if crate::original::atualizar(self, k, dt, s) {
            return;
        }
        if let Some(mut t) = self.viagem.take() {
            t.t += dt;
            if t.t >= 0.30 {
                if mundo.falhou(t.d) {
                    self.aviso("Não foi possível carregar este cenário");
                    self.trava = 1.0;
                    return;
                }
                if mundo.obter(t.d).is_none() {
                    t.t = 0.30
                } else if !t.mudou {
                    let p = if livre(t.d, t.alvo.0, t.alvo.1) {
                        t.alvo
                    } else {
                        (578., 193.)
                    };
                    self.situar(t.d, p);
                    t.mudou = true;
                }
            }
            if t.t < 0.65 {
                self.viagem = Some(t)
            }
            return;
        }
        match self.modo {
            Modo::Inicio => return self.responder(k, s),
            Modo::Campo => return self.campo(k, dt, s),
            Modo::Conversa => {
                if k.nova(OK | VOLTAR | CLICK) {
                    if !self.f.original || !crate::original::continuacao(self) {
                        self.modo = if self.f.original {
                            Modo::Atlas
                        } else {
                            Modo::Campo
                        };
                    }
                    s.efeito(1)
                }
                return;
            }
            Modo::Batalha => return self.batalha(k, dt, s),
            Modo::Bolsa | Modo::Loja | Modo::Banco => return crate::bolsa::atualizar(self, k, s),
            Modo::Evoluir => return self.evoluir(k, dt, s),
            Modo::Guia => {
                if k.nova(VOLTAR | GUIA | OK | MENU) {
                    self.modo = self.guia_de
                }
                return;
            }
            Modo::Atlas if self.luta.is_some() => return self.batalha(k, dt, s),
            Modo::Atlas => return,
            _ => {}
        }
        let total = match self.modo {
            Modo::Titulo => 5,
            Modo::Menu => 12,
            Modo::Confirma => 2,
            _ => self.lista.len(),
        };
        if matches!(self.modo, Modo::Visor | Modo::Equipe) {
            if k.nova(COMPARAR) {
                self.comparar = !self.comparar;
                s.efeito(0)
            }
            self.giro += if k.dx() == 0. {
                dt * 0.34
            } else {
                k.dx() * dt * 2.8
            };
            if k.nova(GUIA) {
                self.pagina = (self.pagina + 1) % (1 + crate::ficha::PAGINAS);
                s.efeito(0)
            }
            if k.nova(MENU) {
                self.pose = (self.pose + 1) % 3
            }
            if k.nova(MAIS | MENOS) {
                self.tamanho =
                    (self.tamanho + if k.nova(MAIS) { 0.1 } else { -0.1 }).clamp(0.6, 1.45)
            }
            if k.nova(VOLTAR) {
                self.modo = self.veio;
                self.escolha = if self.veio == Modo::Menu { 4 } else { 2 };
                return;
            }
            if k.nova(OK) {
                if self.modo == Modo::Equipe {
                    let id = self.lista[self.escolha].0;
                    if id == 0 {
                        self.aviso("Escolha um Digimon");
                        return;
                    }
                    self.f.amigo = id;
                    self.preparar(false);
                    self.aviso(format!("Novo parceiro: {}", self.nome(id)));
                    self.modo = Modo::Campo;
                } else {
                    self.pose = (self.pose + 1) % 3
                }
                s.efeito(1);
                return;
            }
            self.espera -= dt;
            if k.nova(CIMA | BAIXO) || k.seg(CIMA | BAIXO) && self.espera <= 0. {
                self.escolha = (self.escolha + if k.seg(BAIXO) { 1 } else { total - 1 }) % total;
                self.espera = if k.nova(CIMA | BAIXO) { 0.36 } else { 0.10 };
                s.efeito(0)
            }
            return;
        }
        let (mx, my) = k.mouse;
        if self.modo == Modo::Titulo && (self.mouse != k.mouse || k.nova(CLICK)) {
            if (94..555).contains(&mx) && (290..640).contains(&my) {
                let i = ((my - 290) / 70) as usize;
                if i != 1 || self.salvo {
                    self.escolha = i;
                    if k.nova(CLICK) {
                        k.novas |= OK
                    }
                }
            }
        }
        self.mouse = k.mouse;
        if k.nova(ESQ | DIR | CIMA | BAIXO) {
            let passo = if k.nova(ESQ | CIMA) { total - 1 } else { 1 };
            self.escolha = (self.escolha + passo) % total;
            if self.modo == Modo::Titulo && !self.salvo && self.escolha == 1 {
                self.escolha = (self.escolha + passo) % total
            }
            s.efeito(0)
        }
        if k.nova(VOLTAR | MENU) {
            match self.modo {
                Modo::Menu => self.modo = Modo::Campo,
                Modo::Confirma => {
                    self.modo = Modo::Titulo;
                    self.escolha = 1
                }
                Modo::Titulo => self.escolha = 4,
                _ => {}
            }
            return;
        }
        if !k.nova(OK) {
            return;
        }
        s.efeito(1);
        match self.modo {
            Modo::Titulo => match self.escolha {
                0 if self.salvo => {
                    self.escolha = 0;
                    self.modo = Modo::Confirma
                }
                0 => self.abertura(),
                1 if self.salvo => self.iniciar(true),
                2 => {
                    self.pagina = 0;
                    self.pose = 0;
                    self.giro = 0.60;
                    self.veio = Modo::Titulo;
                    self.escolha = self.lista.iter().position(|q| q.0 == 3).unwrap_or(0);
                    self.modo = Modo::Visor
                }
                3 => {
                    self.f = Ficha::default();
                    self.preparar(true);
                    self.veio = Modo::Titulo;
                    self.modo = Modo::Atlas
                }
                4 => self.sair = true,
                _ => {}
            },
            Modo::Confirma => {
                if self.escolha == 1 {
                    self.abertura()
                } else {
                    self.modo = Modo::Titulo;
                    self.escolha = 1
                }
            }
            Modo::Menu => match self.escolha {
                0 => self.modo = Modo::Campo,
                1 => {
                    if self.f.alimentar() {
                        s.efeito(2);
                        self.aviso("Você alimentou seu parceiro")
                    } else {
                        self.aviso("Sem carne. Visite Palmon na cidade.")
                    }
                }
                2 => {
                    self.f.elogiar();
                    self.f.laço = (self.f.laço + 2).min(100);
                    self.aviso("Seu parceiro gostou do elogio!")
                }
                3 => {
                    let msg = self.f.repousar();
                    self.aviso(msg);
                    self.modo = Modo::Campo
                }
                4 => {
                    self.pagina = 0;
                    self.veio = Modo::Menu;
                    self.escolha = self
                        .lista
                        .iter()
                        .position(|a| a.0 == self.f.amigo)
                        .unwrap_or(1);
                    self.pose = 0;
                    self.modo = Modo::Equipe
                }
                5 => {
                    self.formas = self.f.formas_criacao(self.dados.opcoes(self.f.amigo));
                    if self.formas.is_empty() {
                        self.aviso("Sem evolução direta disponível para esta forma.")
                    } else {
                        self.modo = Modo::Evoluir;
                        self.escolha = 0;
                        self.efeito = 0.;
                        self.giro = 0.4;
                        self.dura = 0.
                    }
                }
                6 => {
                    self.guia_de = Modo::Menu;
                    self.modo = Modo::Guia
                }
                7 => self.salvar(),
                8 => {
                    self.veio = Modo::Menu;
                    self.modo = Modo::Atlas
                }
                11 => {
                    self.f.repreender();
                    self.aviso("Você repreendeu seu parceiro")
                }
                10 => crate::bolsa::abrir(self, false),
                9 => {
                    self.salvar();
                    if self.salvo && self.popup.starts_with("Progresso") {
                        self.modo = Modo::Titulo;
                        self.escolha = 1
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
}
