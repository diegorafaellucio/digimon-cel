//! Galeria local. Os PNG de relevo guardam RGB e a altura no quarto canal.
//! A reprodução mantém em memória uma única área de relevo. Os mapas com
//! geometria própria são lidos diretamente do cache compartilhado do mundo.
use crate::janela::{Teclas, CLICK, CORRER, MAIS, MENOS, MENU, OK, VOLTAR};
use crate::paisagem::{Mundo, Surface};
use crate::tela::{lerp, pack, Tela, H, INK, LIGHT, MINT, NAVY, SUN, W, WHITE};
use std::path::{Path, PathBuf};

const MALHAS: [(&str, &str); crate::paisagem::ARQS.len()] = [
    ("TWNA01", "Cidade Arquivo"),
    ("ROOM08", "Casa de Jijimon"),
    ("TWNB01", "Praça central"),
    ("TRAI00", "Academia Verde"),
    ("MAYO00", "Floresta Nativa"),
    ("MAYO01", "Margem do lago"),
    ("MAYO02", "Costa"),
    ("MAYO03", "Clareira"),
    ("MAYO01_2", "Desfiladeiro"),
    ("MAYO02_2", "Passagem aberta"),
    ("FRZL01", "Terra congelada 01"),
    ("TROP01", "Selva Tropical 01"),
    ("FRZL02", "Terra congelada 02"),
    ("TROP02", "Selva Tropical 02"),
    ("TROP03", "Selva Tropical 03"),
    ("TROP04", "Selva Tropical 04"),
    ("TROP06", "Floresta Amida"),
    ("ROOM04", "Clínica de Centarumon"),
    ("TROP00", "Selva Tropical 00"),
    ("TROP05", "Selva Tropical 05"),
    ("MIHA05", "Monte Panorama 05"),
    ("TUNN04", "Alojamento dos escavadores"),
    ("TUNN06", "Rocha do túnel"),
    ("TUNN07", "Corredor de lava"),
    ("TUNN08", "Câmara de Meramon"),
    ("TUNN05", "Lago subterrâneo"),
    ("TUNN09", "Atalho do Monte Panorama"),
    ("ROOM14", "Loja de tesouros"),
    ("TUNN01", "Entrada dos túneis"),
    ("TUNN02", "Cruzamento da mina"),
    ("TUNN10", "Fundo do vulcão"),
    ("TUNN07_2", "Galeria superior"),
    ("TUNN07_3", "Leito de lava"),
    ("TUNN08_2", "Câmara superior"),
    ("TUNN08_3", "Câmara inferior"),
    ("TUNN03", "Escavação ao sul"),
    ("TUNN03_2", "Passagem ao sul"),
    ("ROOM06", "Loja de itens"),
    ("ROOM07", "Loja especial"),
    ("GIAS05", "Máquinas da savana"),
    ("GIAS06A", "Clareira da feira"),
    ("GIAS06B", "Feira de cartas"),
    ("GIAS01", "Caminho da feira"),
    ("FACT01", "Porto da Cidade Fatorial"),
    ("FACT02", "Rua das tubulações"),
    ("FACT03", "Centro da Cidade Fatorial"),
    ("FACT04", "Posto de Guardromon"),
    ("FACT05", "Portão da Savana"),
    ("FACT06", "Sala de Andromon"),
    ("FACT07", "Ala das máquinas"),
    ("FACT08A", "Central restaurada"),
    ("FACT08B", "Central danificada"),
    ("FACT09", "Pátio industrial"),
    ("FACT10", "Oficina de Guardromon"),
    ("FACT11A", "Esgoto superior"),
    ("FACT11B", "Esgoto inferior"),
    ("GCAN01", "Ponte invisível"),
    ("GCAN02", "Elevador da fortaleza"),
    ("GCAN03", "Elevador do cânion"),
    ("GCAN04", "Platô de Shellmon"),
    ("GCAN04_2", "Lago de Shellmon"),
    ("GCAN05", "Guarita de Agumon"),
    ("GCAN06", "Fundo do cânion"),
    ("GCAN07", "Queda do penhasco"),
    ("GCAN08_1", "Estrada dos bandidos"),
    ("GCAN08_2", "Estrada após a queda"),
    ("GCAN09", "Passagem do cânion"),
    ("GCAN10", "Ninho de Birdramon"),
    ("OGRE00", "Entrada da fortaleza"),
    ("OGRE01", "Corredor dos guardas"),
    ("OGRE02", "Salão de Agumon"),
    ("OGRE03", "Refúgio de Ogremon"),
    ("OGRE04", "Tesouro da fortaleza"),
    ("OGRE10", "Caverna da Praia"),
    ("OGRE11", "Nova fortaleza"),
    ("FRZL16", "Enseada de Whamon"),
    ("FRZL17", "Pista de curling"),
    ("MAYO04A", "Árvore de Etemon"),
    ("MAYO04B", "Base da árvore oca"),
    ("MAYO05", "Praia de Coelamon"),
    ("MAYO06", "Ponta de pesca do lago"),
    ("MAYO11", "Terraço do Túnel da Broca"),
    ("MAYO10", "Praia de pesca"),
    ("MAYO08A", "Ponte da floresta"),
    ("MAYO08B", "Ponte quebrada"),
    ("DGHA01", "Caminho de Overdell"),
    ("DGHA02", "Cemitério de Overdell"),
    ("GIAS00", "Estrada do litoral"),
    ("GIAS02", "Portão da Cidade Fatorial"),
    ("GIAS03", "Fundos da fábrica"),
    ("GIAS04", "Clareira de Biyomon"),
    ("GIAS07", "Resgate de Patamon"),
    ("GIAS08", "Encruzilhada da savana"),
    ("GIAS09", "Treino de Leomon"),
    ("LEOM01", "Santuário de Leomon"),
    ("LEOM02", "Galeria dos cristais"),
    ("KODA00", "Entrada do Bosque Antigo"),
    ("KODA01", "Pântano dos dinossauros"),
    ("KODA02", "Margem de Brachiomon"),
    ("KODA03", "Passagem de Tyrannomon"),
    ("KODA04", "Ravina das engrenagens"),
    ("KODA05", "Túnel de ossos"),
    ("KODA06", "Espinha fossilizada"),
    ("KODA07", "Refúgio do meteoro"),
    ("KODA08", "Portal do crânio"),
    ("MIHA00", "Trilha do Monte Panorama"),
    ("MIHA01", "Placa da savana"),
    ("MIHA02", "Caminho dos penhascos"),
    ("MIHA03", "Clareira de esporos"),
    ("MIHA04A", "Penhasco fechado"),
    ("MIHA04B", "Passagem de Drimogemon"),
    ("MIHA06", "Círculos misteriosos"),
    ("FRZL03", "Cruzamento da Terra Gelada"),
    ("FRZL04", "Desfiladeiro do santuário"),
    ("FRZL05", "Entrada do Santuário de Gelo"),
    ("FRZL06", "Bifurcação da costa"),
    ("FRZL07", "Iglu de Frigimon"),
    ("FRZL08", "Trilha de Garurumon"),
    ("FRZL12", "Passagem dos icebergs"),
    ("FRZL13", "Bancos de gelo"),
    ("FRZL14", "Feira de Mojyamon"),
    ("FRZL15", "Enseada de Penguinmon"),
    ("FRZL18", "Casa de Frigimon"),
    ("ICSA01", "Átrio de Angemon"),
    ("ICSA02", "Corredor dos circuitos"),
    ("ICSA03", "Pista de gelo"),
    ("ICSA04", "Ponte do abismo"),
    ("ICSA05", "Salão dos quatro portais"),
    ("ICSA06", "Câmara da bênção"),
    ("ICSA07", "Galeria dos espelhos"),
    ("ICSA08", "Arena de cristal"),
    ("BETL01", "Cais dos besouros"),
    ("BETL02", "Coliseu dos insetos"),
    ("BETL03", "Academia de Kabuterimon"),
    ("BETL04", "Academia de Kuwagamon"),
    ("GOMI01", "Passarela da Sucata"),
    ("GOMI02", "Pátio da Sucata"),
    ("GKYO01", "Palco dos Gekomon"),
    ("GKYO02", "Salão de ShogunGekomon"),
    ("OMOC01", "Praça do arco-íris"),
    ("OMOC02", "Casa dos brinquedos"),
    ("OMOC03", "Planetário dos brinquedos"),
    ("OMOC04", "Sala do relógio"),
    ("OMOC05", "Salão das três portas"),
    ("OMOC06", "Sala do biplano"),
    ("OMOC07", "Sala das estrelas"),
    ("OMOC08", "Oficina das surpresas"),
    ("GCAN11", "Loja de Monochromon"),
    ("MIST01", "Trilha dos lampiões"),
    ("MIST02", "Árvore dos sinos"),
    ("MIST03", "Clareira das estátuas"),
    ("MIST04", "Caminho da Névoa"),
    ("MIST05", "Clareira de Cherrymon"),
    ("MIST06", "Mirante de Gabumon"),
    ("MIST07", "Trilha da Terra Gelada"),
    ("STIC01", "Entrada do Pântano"),
    ("STIC02", "Bifurcação do Pântano"),
    ("YAKA02", "Central elétrica"),
    ("YAKA11A", "Saguão da mansão"),
    ("YAKA11B", "Mezanino da mansão"),
    ("YAKA12", "Despensa da mansão"),
    ("YAKA13", "Salão de banquetes"),
    ("YAKA14", "Cozinha da mansão"),
    ("YAKA15", "Antecâmara do banheiro"),
    ("YAKA16", "Oficina do porão"),
    ("YAKA17", "Sala da lareira"),
    ("YAKA18", "Depósito do elevador"),
    ("YAKA22", "Dormitório do conde"),
    ("YAKA23", "Escritório da mansão"),
    ("YAKA24", "Biblioteca do alçapão"),
    ("YAKA25", "Sala da estátua"),
    ("YAKA26", "Sala de jantar"),
    ("CHKA01", "Cripta de Myotismon"),
    ("SAIB01", "Prisão do laboratório"),
    ("SAIB02", "Corredor do laboratório"),
    ("SAIB03", "Laboratório de SkullGreymon"),
    ("MGEN01", "Portal de entrada"),
    ("MGEN02", "Anel de circuitos"),
    ("MGEN03", "Passarela inclinada"),
    ("MGEN04", "Terraço dos portais"),
    ("MGEN05", "Circuito em zigue-zague"),
    ("MGEN06", "Ponte suspensa"),
    ("MGEN07", "Passagem dos circuitos"),
    ("MGEN08", "Terraço superior"),
    ("MGEN09", "Ascensão ao cume"),
    ("MGEN10", "Encontro com Megadramon"),
    ("MGEN11", "Ponte dos circuitos"),
    ("MGEN12", "Galeria suspensa"),
    ("MGEN13", "Anel dos portais"),
    ("MGEN14", "Cruzamentos da torre"),
    ("MGEN15", "Labirinto suspenso"),
    ("MGEN16", "Câmara dos três portais"),
    ("MGEN17", "Circuito esquecido"),
    ("MGEN98", "Passarela do cume"),
    ("MGEN99", "Arena do cume"),
    ("ROOM11", "Quarto de recuperação"),
    ("ROOM02", "Banco de itens"),
    ("ROOM10", "Casa de Jijimon reformada"),
    ("ROOM12", "Expresso de Birdramon"),
    ("ROOM13", "Recepção da arena"),
    ("TEND02", "Despedida na cidade"),
    ("ROOM19", "Recepção da arena com bar"),
    ("ROOM05A", "Restaurante da cidade"),
    ("ROOM05B", "Restaurante com Giromon"),
    ("ROOM20", "Pista de gelo da arena"),
];

pub(crate) const REGIOES: [(&str, &str); 29] = [
    ("TWNA", "Entrada da cidade"),
    ("TWNB", "Praça central"),
    ("ROOM", "Interiores"),
    ("MAYO", "Floresta Nativa"),
    ("TROP", "Selva Tropical"),
    ("MIHA", "Planície"),
    ("TUNN", "Túneis"),
    ("DGHA", "Trilhas de terra"),
    ("GCAN", "Grande Cânion"),
    ("OGRE", "Fortaleza dos ogros"),
    ("YAKA", "Mansão"),
    ("CHKA", "Subsolo"),
    ("SAIB", "Laboratório"),
    ("GIAS", "Savana Gear"),
    ("KODA", "Bosque antigo"),
    ("FRZL", "Terra congelada"),
    ("ICSA", "Santuário de gelo"),
    ("BETL", "Terra dos besouros"),
    ("LEOM", "Monumentos"),
    ("MIST", "Árvores da névoa"),
    ("STIC", "Pântano de Geko"),
    ("GKYO", "Santuário do lago"),
    ("OMOC", "Cidade dos brinquedos"),
    ("FACT", "Cidade Fatorial"),
    ("GOMI", "Ferro-velho"),
    ("MGEN", "Monte Infinito"),
    ("TEND", "Acampamentos"),
    ("TRAI", "Treino"),
    ("TOPN", "Abertura"),
];

struct Lugar {
    codigo: String,
    grupo: usize,
    malha: Option<usize>,
    titulo: String,
}

pub fn indice_malha(codigo: &str) -> Option<usize> {
    MALHAS
        .iter()
        .position(|p| p.0 == codigo)
        .or_else(|| crate::paisagem::variante_praca(codigo))
        .or_else(|| crate::paisagem::variante_vila(codigo))
        .or_else(|| matches!(codigo, "TOPN01" | "TEND01").then_some(0))
}
impl Lugar {
    fn novo(codigo: &str) -> Option<Self> {
        if !codigo
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            return None;
        }
        let prefixo = codigo.get(..4)?;
        let malha = indice_malha(codigo);
        let (grupo, titulo) = if let Some(m) = malha {
            (
                // Manter os grupos navegáveis mesmo com todos os mapas em 3D.
                if crate::paisagem::variante_vila(codigo).is_some() {1}
                else if crate::paisagem::variante_praca(codigo).is_some(){2}
                else {0},
                if codigo == "TOPN01" {
                    "Abertura".into()
                } else if codigo == "TEND01" {
                    "Despedida na vila".into()
                } else {
                    match MALHAS.get(m) {
                        Some((_,nome)) => (*nome).into(),
                        None if prefixo=="TWNA"=>format!("Entrada da cidade  {}",&codigo[4..]),
                        None => format!("Praça central  {}", &codigo[4..]),
                    }
                },
            )
        } else {
            let n = REGIOES.iter().position(|p| p.0 == prefixo)?;
            (
                n + 1,
                format!("{}  {}", REGIOES[n].1, codigo[4..].replace('_', ".")),
            )
        };
        Some(Self {
            codigo: codigo.into(),
            grupo,
            malha,
            titulo,
        })
    }
    fn grupo(&self) -> &'static str {
        if self.grupo == 0 {
            "Cenários em 3D"
        } else {
            REGIOES[self.grupo - 1].1
        }
    }
}

pub struct Atlas {
    pasta: PathBuf,
    locais: Vec<Lugar>,
    atual: usize,
    relevo: Option<Surface>,
    x: f32,
    y: f32,
    zoom: f32,
    arrasto: Option<(i32, i32)>,
}

/// Nome exibido no atlas ou o código, caso não faça parte do índice local.
pub fn nome(codigo: &str) -> String {
    Lugar::novo(codigo).map_or_else(|| codigo.to_owned(), |l| l.titulo)
}

// Área de exploração e miniatura de navegação.
type Ret = (i32, i32, i32, i32);
const VISTA: Ret = (24, 83, 934, 554);
const MINI: Ret = (994, 137, 246, 194);

fn dentro((x, y): (i32, i32), (a, b, w, h): Ret) -> bool {
    x >= a && y >= b && x < a + w && y < b + h
}

fn contorno(t: &mut Tela, (x, y, w, h): Ret, n: i32, c: u32) {
    for (a, b, l, r) in [
        (x, y, w, n),
        (x, y + h - n, w, n),
        (x, y, n, h),
        (x + w - n, y, n, h),
    ] {
        t.caixa(a, b, l, r, 0, c, 256)
    }
}

fn ajustar(m: &Surface, (x, y, w, h): Ret) -> Ret {
    let k = (w as f32 / m.w as f32).min(h as f32 / m.h as f32);
    let (a, b) = (
        (m.w as f32 * k).round() as i32,
        (m.h as f32 * k).round() as i32,
    );
    (x + (w - a) / 2, y + (h - b) / 2, a, b)
}

// Reamostragem bilinear em coordenadas da imagem nativa, sem distorcer
// mapas verticais. O centro do recorte também orienta a miniatura.
fn pintar(t: &mut Tela, m: &Surface, (x, y, w, h): Ret, cx: f32, cy: f32, zoom: f32) {
    let passo = 1. / zoom;
    let u = cx - w as f32 * 0.5 * passo - 0.5;
    let v = cy - h as f32 * 0.5 * passo - 0.5;
    let colunas: Vec<_> = (0..w)
        .filter_map(|j| {
            let q = u + (j as f32 + 0.5) * passo;
            if q < -0.5 || q >= m.w as f32 - 0.5 {
                return None;
            }
            let a = (q.max(0.) as usize).min(m.w - 2);
            Some((
                (x + j) as usize,
                a,
                ((q - a as f32) * 256.).clamp(0., 256.) as u32,
            ))
        })
        .collect();
    for i in 0..h {
        let q = v + (i as f32 + 0.5) * passo;
        if q < -0.5 || q >= m.h as f32 - 0.5 {
            continue;
        }
        let b = (q.max(0.) as usize).min(m.h - 2);
        let fy = ((q - b as f32) * 256.).clamp(0., 256.) as u32;
        let a = &m.pixels[b * m.w..(b + 1) * m.w];
        let b = &m.pixels[(b + 1) * m.w..(b + 2) * m.w];
        let linha = (y + i) as usize * W;
        for &(j, p, fx) in &colunas {
            t.px[linha + j] = lerp(lerp(a[p], a[p + 1], fx), lerp(b[p], b[p + 1], fx), fy);
        }
    }
}

fn fundo(t: &mut Tela) {
    for j in 0..H {
        let c = lerp(0x112f48, 0x061426, (j * 256 / H) as u32);
        t.px[j * W..(j + 1) * W].fill(c);
    }
    t.caixa(22, 81, 938, 558, 2, 0x3a5d70, 256);
    t.caixa(24, 83, 934, 554, 0, 0x061221, 256);
    t.caixa(978, 81, 278, 558, 15, 0x2d5269, 256);
    t.caixa(979, 82, 276, 556, 14, INK, 256);
    t.caixa(994, 137, 246, 194, 7, 0x041624, 256);
    for x in (28..953).step_by(23) {
        t.caixa(x, 655, 11, 1, 0, 0x3b6374, 128)
    }
    // Sinal de bússola.
    t.caixa(24, 19, 46, 46, 23, MINT, 256);
    t.caixa(26, 21, 42, 42, 21, INK, 256);
    for i in -14i32..15 {
        let d = (14 - i.abs()) * 5 / 10;
        t.caixa(
            47 - i / 2 - d,
            42 + i,
            2 * d + 1,
            1,
            0,
            if i <= 0 { MINT } else { SUN },
            256,
        );
    }
    t.caixa(44, 39, 6, 6, 3, INK, 256);
    t.texto(84, 42, "Atlas da ilha", 29, WHITE);
    t.caixa(278, 25, 1, 34, 0, LIGHT, 85);
}

const BOTOES: [(i32, i32, &str, &str); 7] = [
    (24, 159, "Setas", "Explorar"),
    (191, 128, "−  +", "Zoom"),
    (327, 196, "X / Enter", "Próximo"),
    (532, 144, "Tab", "Grupo"),
    (684, 199, "Shift + X", "Anterior"),
    (1105, 150, "Esc", "Fechar"),
    (908, 159, "P", "Passeio"),
];

fn rodape(t: &mut Tela, mouse: (i32, i32)) {
    for (i, (x, w, key, rotulo)) in BOTOES.iter().copied().enumerate() {
        let a = [68, 62, 99, 53, 102, 50, 42][i];
        let ativo = dentro(mouse, (x, 663, w, 49));
        let cor = if ativo || i == 6 {
            MINT
        } else if i == 2 {
            SUN
        } else {
            LIGHT
        };
        t.caixa(x, 670, a, 34, 8, cor, 256);
        t.centro(x + a / 2, 687, key, 17, INK);
        t.texto(
            x + a + 11,
            687,
            rotulo,
            18,
            if ativo { MINT } else { WHITE },
        );
    }
}

impl Atlas {
    pub fn codigo(&self) -> &str {
        self.locais.get(self.atual).map_or("", |l| &l.codigo)
    }

    pub fn clique_passeio(&self, k: Teclas) -> bool {
        let (x, w, ..) = BOTOES[6];
        k.nova(CLICK) && dentro(k.mouse, (x, 663, w, 49))
    }

    pub fn novo(dir: &Path) -> Self {
        let pasta = dir.join("atlas");
        let mut locais: Vec<_> = std::fs::read_dir(&pasta)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.extension()?.to_str()? != "png" {
                    return None;
                }
                Lugar::novo(p.file_stem()?.to_str()?)
            })
            .collect();
        locais.sort_by_key(|l| (l.grupo, matches!(l.codigo.as_str(), "TOPN01" | "TEND01"), if l.grupo==0 {l.malha} else {None}, l.codigo.clone()));
        Self {
            pasta,
            locais,
            atual: 0,
            relevo: None,
            x: 0.5,
            y: 0.5,
            zoom: 0.,
            arrasto: None,
        }
    }

    fn vizinho(&self, p: isize) -> usize {
        (self.atual as isize + p).rem_euclid(self.locais.len() as isize) as usize
    }
    fn trocar(&mut self, i: usize) {
        self.atual = i;
        self.relevo = None;
        self.zoom = 0.;
        self.x = 0.5;
        self.y = 0.5;
        self.arrasto = None;
    }
    fn avancar_grupo(&mut self, sentido: isize) {
        let mut i = self.atual;
        for p in 1..self.locais.len() {
            let n = self.vizinho(p as isize * sentido);
            if self.locais[n].grupo != self.locais[self.atual].grupo {
                i = n;
                break;
            }
        }
        while i > 0 && self.locais[i - 1].grupo == self.locais[i].grupo {
            i -= 1;
        }
        self.trocar(i);
    }

    pub fn quadro(&mut self, t: &mut Tela, mundo: &Mundo, k: Teclas, dt: f32) -> bool {
        let btn = |i: usize| {
            let (x, w, ..) = BOTOES[i];
            k.nova(CLICK) && dentro(k.mouse, (x, 663, w, 49))
        };
        if k.nova(VOLTAR) || btn(5) {
            return true;
        }
        fundo(t);
        rodape(t, k.mouse);
        if self.locais.is_empty() {
            t.centro(488, 360, "Atlas indisponível", 24, LIGHT);
            return false;
        }
        let sentido = if k.seg(CORRER) { -1 } else { 1 };
        if k.nova(MENU) || btn(3) {
            self.avancar_grupo(sentido);
        } else if k.nova(OK) || btn(2) || btn(4) {
            self.trocar(self.vizinho(if btn(4) { -1 } else { sentido }));
        } else if k.nova(CLICK) {
            for n in -2..=2 {
                if dentro(k.mouse, (991, 477 + n * 48, 252, 44)) {
                    self.trocar(self.vizinho(n as isize));
                    break;
                }
            }
        }
        let local = &self.locais[self.atual];
        let modelo = local.malha.and_then(|i| mundo.obter(i));
        if modelo.is_none() && self.relevo.is_none() {
            self.relevo = render(
                &self.pasta.join(format!("{}.png", local.codigo)),
                &local.codigo,
            );
        } else if modelo.is_some() {
            self.relevo = None;
        }
        let gerado = self.relevo.as_ref().is_some_and(|m| m.terreno);
        let cor = if modelo.is_some() {
            MINT
        } else if gerado {
            0x88caff
        } else {
            SUN
        };
        t.texto(302, 43, &local.titulo, 26, WHITE);
        t.caixa(815, 24, 142, 36, 18, cor, 256);
        t.centro(
            886,
            42,
            if modelo.is_some() && (matches!(local.codigo.as_str(), "TOPN01" | "TEND01") || local.malha.is_some_and(|i| i >= MALHAS.len())) {
                "3D da cidade"
            } else if modelo.is_some() {
                "Malha 3D"
            } else if gerado {
                "Terreno 3D"
            } else {
                "Relevo HD"
            },
            17,
            INK,
        );
        t.texto(992, 40, &local.codigo, 18, LIGHT);
        t.centro(
            1190,
            41,
            &format!("{:03} / {}", self.atual + 1, self.locais.len()),
            21,
            WHITE,
        );
        t.barra(
            993,
            62,
            247,
            4,
            (self.atual + 1) as f32 / self.locais.len() as f32,
            MINT,
        );
        t.texto(996, 109, "VISTA GERAL", 15, MINT);
        t.texto(996, 358, local.grupo(), 19, WHITE);
        t.caixa(996, 380, 242, 1, 0, LIGHT, 68);
        for n in -2..=2 {
            let i = self.vizinho(n as isize);
            let l = &self.locais[i];
            let y = 477 + n * 48;
            let hover = dentro(k.mouse, (991, y, 252, 44));
            let c = if n == 0 {
                INK
            } else if hover {
                WHITE
            } else {
                LIGHT
            };
            t.caixa(
                991,
                y,
                252,
                44,
                9,
                if n == 0 {
                    MINT
                } else if hover {
                    0x22516b
                } else {
                    NAVY
                },
                if n == 0 { 256 } else { 155 },
            );
            t.texto(
                1001,
                y + 22,
                &format!("{:03}", i + 1),
                14,
                if n == 0 { 0x165653 } else { MINT },
            );
            let s = if l.titulo.chars().count() <= 21 {
                17
            } else {
                15
            };
            t.texto(1042, y + 22, &l.titulo, s, c);
        }
        let Some(m) = modelo.or(self.relevo.as_ref()) else {
            t.centro(491, 359, "Não foi possível abrir o cenário", 23, LIGHT);
            return false;
        };
        let mini = ajustar(m, MINI);
        let (_, _, w, h) = VISTA;
        let (mw, mh) = (m.w as f32, m.h as f32);
        let ajustar = (w as f32 / mw).min(h as f32 / mh);
        let cobrir = (w as f32 / mw).max(h as f32 / mh);
        if self.zoom == 0. {
            self.zoom = cobrir * 1.125;
            // Nas duas versões da encosta, enquadrar a abertura da trilha.
            match local.codigo.as_str() {
                "MAYO01_2" | "MAYO02_2" => {
                    self.x = 0.445;
                    self.y = 0.238;
                }
                "TOPN01" | "TEND01" => {
                    self.x = 0.56;
                    self.y = 0.665;
                }
                _ => {}
            }
        }
        let dt = dt.clamp(0., 0.1);
        let zoom = k.seg(MAIS) as i32 - k.seg(MENOS) as i32;
        let passo = k.nova(MAIS) as i32 - k.nova(MENOS) as i32
            + if btn(1) {
                if k.mouse.0 < 224 {
                    -1
                } else {
                    1
                }
            } else {
                0
            };
        self.zoom = (self.zoom * 2.0_f32.powf(zoom as f32 * dt * 1.3 + passo as f32 * 0.11))
            .clamp(ajustar, 2.25_f32.max(ajustar));
        if btn(0) {
            self.zoom = ajustar;
            self.x = 0.5;
            self.y = 0.5;
        }
        let (mut dx, mut dy) = (k.dx() * dt * 475., k.dy() * dt * 475.);
        if k.nova(CLICK) && dentro(k.mouse, VISTA) {
            self.arrasto = Some(k.mouse);
        }
        if !k.seg(CLICK) {
            self.arrasto = None;
        }
        if let Some((x, y)) = self.arrasto {
            dx += (x - k.mouse.0) as f32;
            dy += (y - k.mouse.1) as f32;
            self.arrasto = Some(k.mouse);
        } else if k.seg(CLICK) && dentro(k.mouse, mini) {
            self.x = (k.mouse.0 - mini.0) as f32 / mini.2 as f32;
            self.y = (k.mouse.1 - mini.1) as f32 / mini.3 as f32;
        }
        let rx = (w as f32 * 0.5 / (mw * self.zoom)).min(0.5);
        let ry = (h as f32 * 0.5 / (mh * self.zoom)).min(0.5);
        self.x = (self.x + dx / (mw * self.zoom)).clamp(rx, 1. - rx);
        self.y = (self.y + dy / (mh * self.zoom)).clamp(ry, 1. - ry);
        pintar(t, m, VISTA, self.x * mw, self.y * mh, self.zoom);
        pintar(
            t,
            m,
            mini,
            mw * 0.5,
            mh * 0.5,
            (mini.2 as f32 / mw).max(mini.3 as f32 / mh),
        );
        let ax = mini.0 + ((self.x - rx) * mini.2 as f32).round() as i32;
        let ay = mini.1 + ((self.y - ry) * mini.3 as f32).round() as i32;
        let dx = (2. * rx * mini.2 as f32).round() as i32;
        let dy = (2. * ry * mini.3 as f32).round() as i32;
        contorno(t, (ax - 1, ay - 1, dx + 2, dy + 2), 4, INK);
        contorno(t, (ax, ay, dx, dy), 2, SUN);
        t.centro(
            1208,
            109,
            &format!("{:.0}%", self.zoom / ajustar * 100.),
            17,
            LIGHT,
        );
        false
    }
}

fn lum(c: u32) -> i32 {
    ((((c >> 16) & 255) * 3 + ((c >> 8) & 255) * 4 + (c & 255)) >> 3) as i32
}
fn gap(a: u32, b: u32) -> i32 {
    (lum(a) - lum(b)).abs() + (((a & 255) as i32 - (b & 255) as i32).abs() >> 1)
}
fn hash(mut k: u32) -> u32 {
    k ^= k >> 16;
    k = k.wrapping_mul(0x7feb352d);
    k ^= k >> 15;
    k = k.wrapping_mul(0x846ca68b);
    k ^ (k >> 16)
}
pub(crate) fn render(path: &Path, name: &str) -> Option<Surface> {
    let tex = textura(path, name)?;
    Some(crate::paisagem::terreno(path.parent()?.parent()?, name, &tex).unwrap_or(tex))
}
pub(crate) fn textura(path: &Path, name: &str) -> Option<Surface> {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    let mut img = dec.read_info().ok()?;
    let info = img.info();
    let (w, h) = (info.width as usize, info.height as usize);
    if !(64..=1280).contains(&w)
        || !(64..=1024).contains(&h)
        || w * h > 600000
        || info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
    {
        return None;
    }
    let mut grid = vec![0; w * h * 4];
    img.next_frame(&mut grid).ok()?;
    let z: Vec<_> = grid.chunks_exact(4).map(|q| q[3] as i32).collect();
    let mut shades = vec![0u32; w * h];
    let snow = name.starts_with("FRZL") || name.starts_with("ICSA");
    let metal = name.starts_with("FACT") || name.starts_with("MGEN");
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let q = &grid[i * 4..];
            let mut intensity = 1.0;
            let mut ao = 0.;
            if x >= 5 && y >= 5 && x + 5 < w && y + 5 < h {
                // Normal of two adjoining tangents of the height field.
                let grad = |s| {
                    ((z[i + s] - z[i - s]) as f32 * 0.034
                        + (z[i + s * 3] - z[i - s * 3]) as f32 * 0.016)
                        .clamp(-1.2, 1.2)
                };
                let nx = grad(1usize);
                let ny = grad(w);
                let dot = (0.86 + nx * 0.38 + ny * 0.36) / (1. + nx * nx + ny * ny).sqrt();
                intensity = if dot > 0.96 {
                    1.13
                } else if dot > 0.89 {
                    1.065
                } else if dot > 0.71 {
                    1.
                } else if dot > 0.42 {
                    0.91
                } else {
                    0.81
                };
                for s in [2, w * 2, 5, w * 5] {
                    ao += (z[i - s] - z[i] - 9).clamp(0, 35) as f32 * 0.0018;
                }
            }
            let sun: f32 = intensity - ao;
            let rim = (sun - 1.0).max(0.);
            let cool = (1. - sun).max(0.);
            shades[i] = pack(
                q[0] as f32 * sun + rim * 63.,
                q[1] as f32 * sun + rim * 46. + cool * 11.,
                q[2] as f32 * sun + cool * 36. + rim * if metal || snow { 78. } else { 13. },
            );
        }
    }
    let stride = w * 4;
    let mut out = vec![0u32; stride * h * 4];
    for y in 0..h {
        let top = y.saturating_sub(1) * w;
        let bottom = y * w;
        for x in 0..w {
            let left = x.saturating_sub(1);
            let a = shades[top + left];
            let b = shades[top + x];
            let c = shades[bottom + left];
            let d = shades[bottom + x];
            let slash = gap(b, c) + (z[top + x] - z[bottom + left]).abs()
                < gap(a, d) + (z[top + left] - z[bottom + x]).abs();
            let high = lum(a).max(lum(b)).max(lum(c)).max(lum(d));
            let low = lum(a).min(lum(b)).min(lum(c)).min(lum(d));
            let hard = high - low > 40;
            let pos = if hard {
                [9, 71, 185, 247]
            } else {
                [32, 96, 160, 224]
            };
            let (a, b, c, d) = if slash { (b, a, d, c) } else { (a, b, c, d) };
            for (dy, v) in pos.into_iter().enumerate() {
                let oy = (y * 4 + dy).saturating_sub(2) * stride;
                for (dx, u) in pos.into_iter().enumerate() {
                    let ox = (x * 4 + if slash { 3 - dx } else { dx }).saturating_sub(2);
                    let mut col = if u > v {
                        mix3(a, b, d, 256 - u, u - v, v)
                    } else {
                        mix3(a, c, d, 256 - v, v - u, u)
                    };
                    if hard && high - low > 64 {
                        let l = lum(col);
                        if l < low + (high - low) / 2 && l > low + 4 {
                            col = lerp(col, 0x101929, 111);
                        } else if l >= high - 14 && dy == 0 {
                            col = lerp(col, 0xffe6af, 34);
                        }
                    }
                    out[oy + ox] = col | 0xff000000;
                }
            }
        }
    }
    for row in out.chunks_exact_mut(stride) {
        row[stride - 2] = row[stride - 3];
        row[stride - 1] = row[stride - 3];
    }
    let bottom = (h * 4 - 3) * stride;
    out.copy_within(bottom..bottom + stride, bottom + stride);
    out.copy_within(bottom..bottom + stride, bottom + 2 * stride);
    accents(&mut out, &shades, w, h, snow, metal);
    Some(Surface {
        terreno: false,
        w: stride,
        h: h * 4,
        pixels: out,
        altura: Vec::new(),
    })
}
#[inline(always)]
fn mix3(a: u32, b: u32, c: u32, r: u32, s: u32, t: u32) -> u32 {
    const RB: u32 = 0xff00ff;
    const G: u32 = 0xff00;
    (((a & RB) * r + (b & RB) * s + (c & RB) * t) >> 8 & RB)
        | (((a & G) * r + (b & G) * s + (c & G) * t) >> 8 & G)
}
fn accents(out: &mut [u32], base: &[u32], w: usize, h: usize, snow: bool, metal: bool) {
    let pitch = w * 4;
    for y in 7..h - 7 {
        for x in 7..w - 7 {
            let i = y * w + x;
            let seed = hash(i as u32);
            if seed & 7 != 0 {
                continue;
            }
            let c = base[i];
            let l = lum(c);
            let (r, g, b) = (
                ((c >> 16) & 255) as i32,
                ((c >> 8) & 255) as i32,
                (c & 255) as i32,
            );
            let at = 4 * (y * pitch + x);
            let mut touch = |dx: i32, dy: i32, col: u32, v: u32| {
                let p = (at as i32 + dx + dy * pitch as i32) as usize;
                out[p] = lerp(out[p], col, v) | 0xff000000
            };
            if !metal && !snow && g > r + 9 && g > b + 17 && l > 39 && l < 215 {
                let bush = l < 105;
                if (!bush && seed & 127 != 0) || gap(c, base[i - 2 * w]) > 65 {
                    continue;
                }
                let mut rnd = seed;
                for _ in 0..if bush { 4 } else { 2 } {
                    rnd = hash(rnd);
                    let x = (rnd & 15) as i32 - 8;
                    let y = ((rnd >> 4) & 15) as i32 - 7;
                    let s = if rnd & 256 != 0 { 1 } else { -1 };
                    let length = 6 + ((rnd >> 9) & 7) as i32;
                    let hue = if rnd & 4096 != 0 { 0xd7eb63 } else { 0x77cb51 };
                    let fill = lerp(c, hue, if bush { 54 } else { 81 });
                    for a in 0..length {
                        let d = if bush {
                            (a.min(length - a) * 2 + 2) / 4
                        } else {
                            (length - a) / 6
                        };
                        let tx = x + s * a * 3 / 5;
                        let ty = y - a;
                        touch(tx + d + 1, ty + 2, 0x122c36, 76);
                        for k in -d..=d {
                            touch(
                                tx + k,
                                ty,
                                if k < 0 {
                                    fill
                                } else {
                                    lerp(fill, 0x123e3c, 55)
                                },
                                185,
                            )
                        }
                        if a < length - 1 {
                            touch(tx, ty, 0xcce775, if bush { 56 } else { 90 })
                        }
                    }
                }
            } else if snow && l > 167 && seed & 2047 == 0 {
                for j in -7i32..=7 {
                    let alpha = 220 - j.unsigned_abs() * 29;
                    touch(0, j, 0xffffff, alpha);
                    touch(j * 2 / 3, 0, 0xefffff, alpha);
                }
            } else if !metal
                && !snow
                && b > r + 42
                && g > r + 37
                && l > 64
                && seed & 127 == 0
                && gap(base[i - 4], base[i + 4]) < 12
            {
                for j in -13i32..=13 {
                    let alpha = 88 - j.unsigned_abs() * 6;
                    touch(j, j / 9, 0xb3fffb, alpha);
                    touch(j - 4, j / 8 + 3, 0x093763, alpha / 2);
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn indice_do_atlas() {
        let dir = Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos");
        let a = Atlas::novo(&dir);
        assert_eq!(a.locais.len(), 242);
        assert_eq!(
            a.locais.iter().filter(|l| l.malha.is_some()).count(),
            MALHAS.len() + 2 + 23 + 12
        );
    }

    // O percurso completo pinta mais de um bilhão de pixels, use --release.
    #[test]
    #[cfg_attr(debug_assertions, ignore)]
    fn atlas_completo() {
        let dir = Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos");
        let mut a = Atlas::novo(&dir);
        assert_eq!(a.locais.len(), 242);
        let mundo = Mundo::novo(&dir);
        let mut t = Tela::nova();
        for i in 0..MALHAS.len() {
            mundo.aguardar(i);
            assert!(mundo.obter(i).is_some(), "malha {i}");
        }
        let mut ids = [false; MALHAS.len()];
        for i in 0..242 {
            assert_eq!(a.atual, i);
            let mut k = Teclas::default();
            assert!(!a.quadro(&mut t, &mundo, k, 1. / 60.));
            let local = &a.locais[i];
            if let Some(m) = local.malha {
                if let Some(id) = ids.get_mut(m) {
                    *id=true;
                } else {
                    assert_eq!(Some(m),crate::paisagem::variante_praca(&local.codigo)
                        .or_else(||crate::paisagem::variante_vila(&local.codigo)));
                }
                assert!(a.relevo.is_none());
            } else {
                assert!(
                    a.relevo.as_ref().is_some_and(|sup| sup.terreno),
                    "Sem terreno em {}",
                    local.codigo
                );
            }
            assert!(
                a.relevo.is_some() || local.malha.and_then(|m| mundo.obter(m)).is_some(),
                "{}",
                local.codigo
            );
            if std::env::var_os("ATLAS_TEST").is_some()
                && [0, 2, 8, 9, 11, 60, 93, 133, 162, 241].contains(&i)
            {
                t.salvar(&dir.join(format!("atlas/teste{i}.png")));
            }
            k.novas = OK;
            assert!(!a.quadro(&mut t, &mundo, k, 1. / 60.));
        }
        assert!(ids.into_iter().all(|b| b));
        assert_eq!(a.atual, 0);
        let mut k = Teclas {
            novas: MENU,
            ..Teclas::default()
        };
        a.quadro(&mut t, &mundo, k, 1. / 60.);
        assert_eq!(a.atual, MALHAS.len() + 2);
        assert_eq!(a.codigo(),"TWNA02");
        a.quadro(&mut t,&mundo,k,1./60.);
        assert_eq!(a.codigo(),"TWNB02");
        k.pressionadas=CORRER;
        a.quadro(&mut t,&mundo,k,1./60.);
        assert_eq!(a.codigo(),"TWNA02");
        a.quadro(&mut t, &mundo, k, 1. / 60.);
        assert_eq!(a.atual, 0);
        k.novas = MAIS;
        k.pressionadas = MAIS;
        for _ in 0..15 {
            a.quadro(&mut t, &mundo, k, 1. / 60.);
        }
        let (x, y) = (a.x, a.y);
        k.novas = 0;
        k.pressionadas = crate::janela::DIR | crate::janela::CIMA;
        a.quadro(&mut t, &mundo, k, 1. / 60.);
        assert!(a.x > x && a.y < y);
        k.novas = VOLTAR;
        assert!(a.quadro(&mut t, &mundo, k, 1. / 60.));
    }
}
