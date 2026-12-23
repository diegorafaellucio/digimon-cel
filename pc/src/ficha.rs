//! Fichas extraídas do disco pelo exportador local. Os valores descrevem
//! as tabelas de origem. A progressão da partida nativa continua em Jogo.
use crate::{
    jogo::Jogo,
    tela::{Tela, INK, LIGHT, MINT, NAVY, SUN, WHITE},
};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use serde::Deserialize;
use std::{path::Path, sync::OnceLock};

pub const PAGINAS: usize = 4;
const BASE: [&str; 6] = ["PV", "PM", "ATQ", "DEF", "VEL", "INT"];
const ESTAGIO: [&str; 6] = [
    "Sem registro",
    "Bebê I",
    "Bebê II",
    "Novato",
    "Campeão",
    "Perfeito",
];
const TIPO: [&str; 4] = ["Sem registro", "Dados", "Vacina", "Vírus"];
const CLASSES: [(&str, u32); 7] = [
    ("Fogo", 0xff966f),
    ("Combate", 0xffce58),
    ("Ar", 0x88e7eb),
    ("Natureza", 0xb2eb86),
    ("Gelo", 0x93bfff),
    ("Máquina", 0xcfb5ff),
    ("Sujeira", 0xf2ac9e),
];

#[derive(Deserialize)]
struct Regras {
    atributos: [i16; 6],
    parceiro: i16,
    erros: i16,
    max_erros: bool,
    peso: i16,
    disciplina: i16,
    felicidade: i16,
    tecnicas: i16,
    lutas: i16,
    max_lutas: bool,
}

#[derive(Deserialize)]
struct Treino {
    ganhos: [i16; 6],
    cansaco: i16,
}

#[derive(Deserialize)]
struct Cuidados {
    peso: u16,
    alimento: Option<usize>,
    horas: Vec<u8>,
    dormir: Option<u8>,
    acordar: Option<u8>,
    sono: u8,
    treino: [Treino; 6],
}

#[derive(Deserialize)]
struct Especie {
    tipo: usize,
    nivel: usize,
    altura: u16,
    raio: u16,
    afinidades: Vec<usize>,
    chance: u32,
    item: usize,
    golpes: Vec<usize>,
    cuidados: Option<Cuidados>,
    requisitos: Option<Regras>,
    de: Vec<u32>,
    para: Vec<u32>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(rename = "pt")]
    nome: String,
    evolui: Option<u32>,
}

#[derive(Deserialize)]
struct Golpe {
    nome: String,
    poder: i32,
    pm: i32,
    tipo: usize,
    especial: bool,
}

#[derive(Default, Deserialize)]
pub struct Dados {
    especies: Vec<Especie>,
    itens: Vec<Item>,
    golpes: Vec<Golpe>,
    #[serde(skip)]
    disponivel: Vec<bool>,
}

// Ajusta apenas os nomes longos, medindo a mesma fonte usada por Tela::texto.
fn ajustar(s: &str, tam: i32, larg: i32) -> i32 {
    static FONTE: OnceLock<FontRef<'static>> = OnceLock::new();
    let f = FONTE.get_or_init(|| {
        FontRef::try_from_slice(include_bytes!("../recursos/NunitoSans-ExtraBold.ttf")).unwrap()
    });
    let escala = f.as_scaled(PxScale::from(tam as f32 * 1.25));
    let w = s
        .chars()
        .map(|c| escala.h_advance(escala.glyph_id(c)))
        .sum::<f32>();
    if w > larg as f32 {
        (tam as f32 * larg as f32 / w).floor() as i32
    } else {
        tam
    }
}

fn rotulo(t: &mut Tela, x: i32, y: i32, s: &str, tam: i32, larg: i32, cor: u32) {
    t.texto(x, y, s, ajustar(s, tam, larg), cor);
}

fn bloco(t: &mut Tela, x: i32, y: i32, w: i32, titulo: &str, valor: &str, cor: u32) {
    t.caixa(x, y, w, 73, 12, NAVY, 256);
    rotulo(t, x + 13, y + 19, titulo, 13, w - 24, LIGHT);
    rotulo(t, x + 13, y + 47, valor, 22, w - 24, cor);
}

fn aviso(t: &mut Tela, y: i32, titulo: &str, msg: &str) {
    t.caixa(45, y, 412, 92, 13, NAVY, 256);
    t.caixa(45, y + 18, 4, 55, 2, SUN, 256);
    rotulo(t, 64, y + 29, titulo, 19, 374, WHITE);
    rotulo(t, 64, y + 62, msg, 16, 374, LIGHT);
}

fn linha(t: &mut Tela, y: i32, nome: &str, valor: &str, cor: u32) {
    t.texto(53, y, nome, 16, LIGHT);
    rotulo(t, 227, y, valor, 17, 224, cor);
}

fn icone(t: &mut Tela, x: i32, y: i32, cor: u32) {
    // Duas folhas abertas, lombada e marcador.
    for (dx, dy, h) in [
        (0, 1, 12),
        (3, 0, 12),
        (6, 0, 13),
        (9, 1, 13),
        (13, 1, 13),
        (16, 0, 12),
        (19, 0, 12),
        (22, 1, 12),
    ] {
        t.caixa(x + dx, y + dy, 3, h, 0, cor, 256);
    }
    for j in [4, 7] {
        t.caixa(x + 3, y + j, 6, 1, 0, INK, 256);
        t.caixa(x + 16, y + j, 6, 1, 0, INK, 256);
    }
}

impl Dados {
    pub fn novo(dir: &Path) -> Self {
        let arquivo = dir.join("dados/compendio.json");
        let Some(mut d) = std::fs::read(&arquivo)
            .ok()
            .and_then(|v| serde_json::from_slice::<Self>(&v).ok())
        else {
            eprintln!("Compêndio indisponível em {}", arquivo.display());
            return Self::default();
        };
        d.disponivel = (0..d.especies.len())
            .map(|i| i > 0 && dir.join(format!("atores/{i}.atc")).is_file())
            .collect();
        d
    }

    fn presente(&self, id: u32) -> bool {
        self.disponivel.get(id as usize).copied().unwrap_or(false)
    }

    pub fn virus(&self, id: u32) -> bool {
        self.especies.get(id as usize).is_some_and(|e| e.tipo == 3)
    }
    pub fn vacina(&self, id: u32) -> bool {
        self.especies.get(id as usize).is_some_and(|e| e.tipo == 2)
    }
    pub fn opcoes(&self, id: u32) -> Vec<u32> {
        self.especies
            .get(id as usize)
            .into_iter()
            .flat_map(|e| e.para.iter().copied())
            .filter(|&n| self.presente(n))
            .collect()
    }

    fn tecnicas<'a>(&'a self, e: &'a Especie) -> impl Iterator<Item = &'a Golpe> + 'a {
        e.golpes
            .iter()
            .filter_map(|&g| self.golpes.get(g))
            .filter(|g| !g.nome.is_empty())
    }

    pub fn painel(&self, t: &mut Tela, j: &Jogo, id: u32, pagina: usize) {
        let p = pagina % PAGINAS;
        t.painel(24, 26, 454, 609);
        icone(t, 48, 48, MINT);
        t.texto(83, 55, "GUIA DE CAMPO", 14, MINT);
        t.caixa(379, 43, 76, 27, 10, NAVY, 256);
        t.centro(417, 56, &format!("Nº {id:03}"), 14, SUN);
        rotulo(t, 47, 93, j.nome(id), 32, 409, WHITE);
        for (i, nome) in ["Perfil", "Cuidados", "Golpes", "Evolução"]
            .iter()
            .enumerate()
        {
            let x = 45 + i as i32 * 104;
            t.caixa(x, 124, 100, 35, 10, if i == p { MINT } else { NAVY }, 256);
            t.centro(x + 50, 141, nome, 16, if i == p { INK } else { LIGHT });
        }
        t.caixa(45, 577, 412, 1, 0, LIGHT, 72);
        t.caixa(48, 590, 30, 25, 6, SUN, 256);
        t.centro(63, 603, "M", 15, INK);
        t.texto(
            89,
            602,
            if p + 1 == PAGINAS {
                "Voltar à lista"
            } else {
                "Próxima página"
            },
            16,
            LIGHT,
        );
        for i in 0..PAGINAS {
            t.caixa(
                351 + i as i32 * 27,
                600,
                22,
                5,
                2,
                if i == p { MINT } else { 0x32506a },
                256,
            );
        }
        let Some(e) = self.especies.get(id as usize) else {
            aviso(
                t,
                286,
                "Ficha indisponível",
                "Verifique o arquivo do compêndio.",
            );
            return;
        };
        if id == 0 {
            aviso(
                t,
                286,
                "Treinador",
                "Selecione um Digimon para consultar a ficha.",
            );
            return;
        }
        match p {
            0 => self.perfil(t, e),
            1 => self.cuidados(t, e),
            2 => self.golpes(t, e),
            _ => self.evolucao(t, j, id, e),
        }
    }

    fn perfil(&self, t: &mut Tela, e: &Especie) {
        bloco(
            t,
            45,
            175,
            202,
            "ESTÁGIO",
            ESTAGIO.get(e.nivel).unwrap_or(&"—"),
            WHITE,
        );
        bloco(
            t,
            255,
            175,
            202,
            "ATRIBUTO",
            TIPO.get(e.tipo).unwrap_or(&"—"),
            WHITE,
        );
        t.texto(50, 272, "AFINIDADES", 14, LIGHT);
        for (i, &a) in e.afinidades.iter().take(3).enumerate() {
            let x = 45 + i as i32 * 139;
            if let Some(&(nome, cor)) = CLASSES.get(a) {
                t.caixa(x, 289, 133, 35, 10, cor, 38);
                t.caixa(x + 11, 301, 10, 10, 5, cor, 256);
                t.texto(x + 29, 306, nome, 17, cor);
            }
        }
        if e.afinidades.is_empty() {
            t.texto(51, 304, "Sem afinidade registrada", 17, WHITE)
        }
        let finalizador = self.tecnicas(e).find(|g| g.especial);
        let (tipo, golpe) = match finalizador {
            Some(g) => ("GOLPE ESPECIAL", g.nome.as_str()),
            None => (
                "PRIMEIRA TÉCNICA",
                self.tecnicas(e)
                    .next()
                    .map_or("Sem registro", |g| g.nome.as_str()),
            ),
        };
        t.caixa(45, 343, 412, 80, 13, 0x243847, 256);
        t.caixa(45, 356, 4, 54, 2, SUN, 256);
        t.texto(64, 363, tipo, 14, SUN);
        rotulo(t, 64, 396, golpe, 25, 378, WHITE);
        let premio = self
            .itens
            .get(e.item)
            .filter(|_| e.chance > 0 && e.nivel > 0)
            .map_or_else(
                || "Sem registro".to_string(),
                |i| format!("{}  •  {}%", i.nome, e.chance),
            );
        linha(t, 450, "Item de batalha", &premio, WHITE);
        t.caixa(45, 476, 412, 1, 0, LIGHT, 65);
        t.texto(51, 501, "MEDIDAS EM UNIDADES DO JOGO", 14, MINT);
        if e.altura > 0 {
            t.texto(51, 539, &format!("Altura    {}", e.altura), 18, WHITE);
        } else {
            t.texto(51, 539, "Altura    —", 18, WHITE);
        }
        if e.raio > 0 {
            t.texto(257, 539, &format!("Raio    {}", e.raio), 18, WHITE);
        } else {
            t.texto(257, 539, "Raio    —", 18, WHITE);
        }
    }

    fn cuidados(&self, t: &mut Tela, e: &Especie) {
        let Some(c) = e.cuidados.as_ref() else {
            aviso(
                t,
                285,
                "Sem ficha de cuidados",
                "Esta forma não possui rotina própria no disco.",
            );
            return;
        };
        let alimento = c
            .alimento
            .and_then(|i| self.itens.get(i))
            .map_or("Sem registro", |x| x.nome.as_str());
        bloco(t, 45, 175, 151, "PESO INICIAL", &c.peso.to_string(), WHITE);
        bloco(t, 204, 175, 253, "ALIMENTO FAVORITO", alimento, SUN);
        let sono = match (c.dormir, c.acordar) {
            (Some(a), Some(b)) => format!("Das {a:02}h às {b:02}h"),
            _ => format!("{}h por ciclo", c.sono),
        };
        linha(t, 272, "Sono habitual", &sono, WHITE);
        t.texto(53, 305, "Horários de fome", 16, LIGHT);
        let horas = c
            .horas
            .iter()
            .map(|n| format!("{n:02}"))
            .collect::<Vec<_>>()
            .join("  ");
        rotulo(
            t,
            227,
            305,
            if horas.is_empty() {
                "Variáveis"
            } else {
                &horas
            },
            16,
            223,
            SUN,
        );
        for i in 0..24 {
            let marcado = c.horas.contains(&(i as u8));
            t.caixa(
                49 + i * 17,
                325,
                14,
                if marcado { 10 } else { 6 },
                2,
                if marcado { SUN } else { 0x315669 },
                256,
            );
        }
        t.texto(50, 365, "TREINO BASE", 14, MINT);
        t.texto(183, 365, "GANHOS", 14, LIGHT);
        t.centro(407, 365, "CANSAÇO", 14, LIGHT);
        for (i, &nome) in [
            "Vida",
            "Magia",
            "Ataque",
            "Defesa",
            "Velocidade",
            "Inteligência",
        ]
        .iter()
        .enumerate()
        {
            let y = 396 + i as i32 * 29;
            let r = &c.treino[i];
            if i % 2 == 0 {
                t.caixa(45, y - 13, 412, 27, 6, NAVY, 256)
            }
            t.texto(52, y, nome, 16, WHITE);
            let outro = (0..6).find(|&k| k != i && r.ganhos[k] != 0).unwrap_or(i);
            t.texto(181, y, &format!("+{} {}", r.ganhos[i], BASE[i]), 16, MINT);
            t.texto(
                267,
                y,
                &format!("+{} {}", r.ganhos[outro], BASE[outro]),
                16,
                LIGHT,
            );
            t.centro(407, y, &format!("+{}", r.cansaco), 16, SUN);
        }
    }

    fn golpes(&self, t: &mut Tela, e: &Especie) {
        if e.golpes.is_empty() {
            aviso(
                t,
                285,
                "Nenhum golpe listado",
                "A tabela de técnicas desta forma está vazia.",
            );
            return;
        }
        t.texto(52, 185, "TÉCNICA", 14, LIGHT);
        t.centro(329, 185, "PODER", 14, LIGHT);
        t.centro(416, 185, "PM", 14, LIGHT);
        let passo = (364 / e.golpes.len() as i32).min(42);
        for (i, g) in self.tecnicas(e).enumerate() {
            let y = 204 + passo / 2 + passo * i as i32;
            let h = passo - 2;
            let tam = if passo < 28 { 15 } else { 17 };
            if g.especial || i % 2 == 0 {
                t.caixa(
                    45,
                    y - h / 2,
                    412,
                    h,
                    6,
                    if g.especial { 0x423a2b } else { NAVY },
                    256,
                )
            }
            let cor = CLASSES.get(g.tipo).map_or(LIGHT, |&(_, c)| c);
            t.caixa(54, y - 4, 8, 8, 4, cor, 256);
            rotulo(
                t,
                72,
                y,
                &g.nome,
                tam,
                218,
                if g.especial { SUN } else { WHITE },
            );
            t.centro(
                329,
                y,
                &g.poder.to_string(),
                tam,
                if g.especial { SUN } else { MINT },
            );
            t.centro(416, y, &g.pm.to_string(), tam, LIGHT);
        }
        if e.golpes.len() < 7 {
            let n = e.golpes.len();
            t.texto(
                52,
                545,
                if n == 1 {
                    "1 técnica registrada"
                } else {
                    "Técnicas registradas no disco"
                },
                15,
                LIGHT,
            );
        }
    }

    fn evolucao(&self, t: &mut Tela, j: &Jogo, id: u32, e: &Especie) {
        let destinos = self.opcoes(id);
        let fontes =
            e.de.iter()
                .copied()
                .filter(|&x| self.presente(x))
                .collect::<Vec<_>>();
        let (titulo, formas) = if !destinos.is_empty() {
            ("EVOLUI PARA", &destinos)
        } else {
            ("EVOLUI DE", &fontes)
        };
        if formas.is_empty() {
            aviso(
                t,
                183,
                "Sem caminho direto",
                "Não há outra forma ligada a este registro.",
            );
        } else {
            t.texto(51, 186, titulo, 14, MINT);
            for (i, &n) in formas.iter().take(6).enumerate() {
                let x = 45 + 210 * (i % 2) as i32;
                let y = 205 + 34 * (i / 2) as i32;
                t.caixa(x, y, 202, 30, 8, NAVY, 256);
                t.texto(x + 9, y + 15, &format!("{n:03}"), 13, MINT);
                rotulo(t, x + 45, y + 15, j.nome(n), 16, 151, WHITE);
            }
        }
        if !destinos.is_empty() && !fontes.is_empty() {
            let nomes = fontes
                .iter()
                .map(|&i| j.nome(i))
                .collect::<Vec<_>>()
                .join(", ");
            rotulo(t, 52, 321, &format!("Evolui de {nomes}"), 16, 396, LIGHT);
        }
        t.caixa(45, 341, 412, 1, 0, LIGHT, 70);
        let item = self.itens.iter().find(|it| it.evolui == Some(id));
        let Some(r) = &e.requisitos else {
            if let Some(it) = item {
                bloco(t, 45, 364, 412, "ITEM DE EVOLUÇÃO", &it.nome, SUN);
            } else if (e.nivel == 1 || e.nivel == 2) && e.cuidados.is_some() {
                aviso(
                    t,
                    365,
                    "Fase inicial",
                    "Esta ficha não exige atributos de treino.",
                );
            } else {
                aviso(
                    t,
                    365,
                    "Sem critérios numéricos",
                    "Não há requisitos comuns para esta forma.",
                );
            }
            return;
        };
        rotulo(
            t,
            49,
            365,
            &format!("PARA OBTER {}", j.nome(id).to_uppercase()),
            15,
            268,
            SUN,
        );
        t.centro(396, 365, "3 de 4 critérios", 14, LIGHT);
        let iniciante = e.nivel == 3;
        let atributos = r
            .atributos
            .iter()
            .enumerate()
            .filter(|&(_, &n)| n > 0)
            .map(|(i, &n)| {
                if iniciante {
                    BASE[i].to_owned()
                } else {
                    format!("{} {}", BASE[i], n * if i < 2 { 10 } else { 1 })
                }
            })
            .collect::<Vec<_>>()
            .join(if iniciante { " ou " } else { "  " });
        t.texto(
            51,
            397,
            if iniciante {
                "Maior atributo"
            } else {
                "Atributos mínimos"
            },
            15,
            LIGHT,
        );
        rotulo(t, 51, 424, &atributos, 18, 402, WHITE);
        let cuidado = match (r.max_erros, r.erros) {
            (true, 0) => "nenhum".into(),
            (true, n) => format!("até {n}"),
            (false, 0) => "livre".into(),
            (false, n) => format!("{n} ou mais"),
        };
        t.texto(
            51,
            456,
            &format!("Erros de cuidado    {cuidado}"),
            16,
            WHITE,
        );
        t.texto(312, 456, &format!("Peso   {} ± 5", r.peso), 16, WHITE);
        let mut bonus = Vec::new();
        if r.parceiro > 0 {
            bonus.push(j.nome(r.parceiro as u32).to_string())
        }
        if r.disciplina >= 0 {
            bonus.push(format!("disciplina {}+", r.disciplina))
        }
        if r.felicidade >= 0 {
            bonus.push(format!("felicidade {}+", r.felicidade))
        }
        if r.tecnicas > 0 {
            bonus.push(format!("{}+ técnicas", r.tecnicas))
        }
        if r.lutas >= 0 {
            bonus.push(if r.max_lutas {
                format!("até {} lutas", r.lutas)
            } else {
                format!("{}+ lutas", r.lutas)
            });
        }
        if !bonus.is_empty() {
            rotulo(
                t,
                51,
                492,
                &format!("Bônus por {}", bonus.join(" ou ")),
                17,
                401,
                MINT,
            );
        }
        if let Some(it) = item {
            linha(t, 539, "Item de evolução", &it.nome, SUN);
        } else {
            t.texto(51, 540, "Critérios da criação original", 15, LIGHT);
        }
    }
}
