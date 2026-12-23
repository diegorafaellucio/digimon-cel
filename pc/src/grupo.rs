//! Formação de duelos comuns na edição USA. Os três PStats de batalhas
//! predeterminadas pertencem ao roteiro e não passam por esta seleção.
//! https://github.com/jype0/dw_decomp/blob/main/src/main/btl.c#L210-L345
//! https://github.com/jype0/dw_decomp/blob/main/src/main/map.c#L3156-L3266

use crate::{bolsa, elenco::Npc, ilha::Area, jogo::Ficha};
use serde::Deserialize;
use std::sync::OnceLock;

type Ponto = (f32, f32);

#[derive(Deserialize)]
struct Tabela {
    chance: [[i32; 3]; 3],
    concavos: Vec<usize>,
    tipos: Vec<u8>,
    registros: Vec<Registro>,
}

#[derive(Deserialize)]
struct Registro {
    area: usize,
    ordem: usize,
    id: u32,
    turno: u8,
    #[serde(default)]
    sem_arena: bool,
    p: Ponto,
    celula: (i32, i32),
    cantos: [(i32, i32); 8],
}

fn tabela() -> &'static Tabela {
    static DADOS: OnceLock<Tabela> = OnceLock::new();
    DADOS.get_or_init(|| {
        let mut dados: Tabela = serde_json::from_str(include_str!("../recursos/dados/grupos.json"))
            .expect("Dados de grupos inválidos. Execute exportar-grupos.py.");
        dados.registros.sort_by_key(|r| (r.area, r.ordem));
        dados
    })
}

// Estes encontros contêm o comando 28 após a luta no DG.SCN.
// O ponto distingue NPCs comuns das cenas com o mesmo modelo.
pub(crate) fn libera_arena(area: usize, id: u32, p: Ponto) -> bool {
    (area == 85 && id == 106)
        || (area == 227 && id == 104 && p == (411.688, 131.447))
        || tabela()
            .registros
            .iter()
            .any(|r| !r.sem_arena && r.area == area && r.id == id && r.p == p)
}

impl Registro {
    fn corresponde(&self, n: Npc) -> bool {
        n.combate && n.id == self.id && n.p == self.p
    }
    fn em_tela(&self, x: i32, y: i32) -> bool {
        // entityIsOffScreen verifica os quatro cantos do modelo tanto na
        // base como no topo. O zoom opcional do PC não muda o encontro.
        self.cantos
            .iter()
            .any(|&(u, v)| (x..=x + 320).contains(&u) && (y..=y + 240).contains(&v))
    }
}

fn caminho(a: &Area, de: Ponto, para: (i32, i32)) -> bool {
    let Some((x, y)) = a.grade(de.0, de.1) else {
        return false;
    };
    let (x, y) = (x as i32, y as i32);
    let (dx, dy) = (para.0 - x, para.1 - y);
    let passos = dx.abs().max(dy.abs());
    // Equivalente ao acumulador de isLinearPathBlocked. No eixo menor o
    // quociente trunca em direção a zero. Não arredondar para a célula vizinha.
    (1..=passos).all(|k| {
        let (u, v) = a.projetar(
            (x + k * dx / passos) as f32 + 0.5,
            (y + k * dy / passos) as f32 + 0.5,
        );
        a.celula(u, v) & 0x80 == 0
    })
}

fn sortear(seed: &mut u32) -> i32 {
    // A sessão nativa fornece sua própria semente. randomLimit(100)
    // multiplica antes de reduzir os 15 bits do gerador do PS1.
    *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
    (100 * ((*seed >> 16) & 0x7fff) >> 15) as i32
}

fn aceita(amigo: u8, inimigo: u8, ajuste: i32, seed: &mut u32) -> bool {
    let sorte = sortear(seed);
    match (amigo, inimigo) {
        (1..=3, 1..=3) => {
            sorte < tabela().chance[amigo as usize - 1][inimigo as usize - 1] + ajuste
        }
        (255, _) => sortear(seed) < 70,
        _ => false,
    }
}

/// Apenas os reforços, em ordem de registro no mapa. A lista ativa do
/// passeio já reflete os eventos e as derrotas desta visita. A tabela
/// permite apenas ocorrências com o roteiro padrão de combate no disco.
pub(crate) fn no_campo(
    inicial: Npc,
    visiveis: &[Npc],
    f: &Ficha,
    treinador: Ponto,
    parceiro: Ponto,
    a: &Area,
    mut seed: u32,
) -> Vec<Npc> {
    let t = tabela();
    let Some(&tipo) = t.tipos.get(f.amigo as usize) else {
        return vec![];
    };
    let inicio = t.registros.partition_point(|r| r.area < a.id);
    let fim = t.registros.partition_point(|r| r.area <= a.id);
    let mapa = &t.registros[inicio..fim];
    let turno = if (7..19).contains(&(f.minutos as u32 / 60 % 24)) {
        1
    } else {
        2
    };
    if !inicial.disponivel(a.id, &f.derrotou)
        || !mapa
            .iter()
            .any(|r| r.turno & turno != 0 && r.corresponde(inicial))
    {
        return vec![];
    }

    // Janela lógica original centrada no treinador, limitada pelas bordas.
    let x = (treinador.0.round() as i32 - 160).clamp(0, a.largura.saturating_sub(320) as i32);
    let y = (treinador.1.round() as i32 - 120).clamp(0, a.altura.saturating_sub(240) as i32);
    let concavo = t.concavos.contains(&a.id);
    let ajuste = if bolsa::quantidade(f, 36) > 0 {
        50
    } else if bolsa::quantidade(f, 35) > 0 {
        -20
    } else {
        0
    };
    let mut extras = Vec::with_capacity(2);
    for r in mapa {
        if r.turno & turno == 0 || r.corresponde(inicial) || !r.em_tela(x, y) {
            continue;
        }
        let Some(&n) = visiveis.iter().find(|&&n| r.corresponde(n)) else {
            continue;
        };
        if !n.disponivel(a.id, &f.derrotou) {
            continue;
        }
        if concavo && !(caminho(a, treinador, r.celula) && caminho(a, parceiro, r.celula)) {
            continue;
        }
        if aceita(tipo, t.tipos[n.id as usize], ajuste, &mut seed) {
            extras.push(n);
            if extras.len() == 2 {
                break;
            }
        }
    }
    extras
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{
        elenco::{encontro, Elenco},
        ilha::Ilha,
    };
    use std::path::Path;

    fn ambiente(area: usize, hora: u32) -> (Ilha, Vec<Npc>, Ficha) {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut f = Ficha::default();
        f.original = true;
        f.amigo = 3;
        f.minutos = (hora * 60) as f32;
        (Ilha::nova(&raiz), Elenco::novo(&raiz).em(area, hora), f)
    }

    #[test]
    fn icemon_e_dois_hyogamon_em_icsa06() {
        let (ilha, n, mut f) = ambiente(102, 8);
        let a = ilha.area(102).unwrap();
        assert_eq!(a.codigo, "ICSA06");
        assert_eq!(n.iter().map(|i| i.id).collect::<Vec<_>>(), [94, 72, 72]);
        let p = n[0].p;
        for id in [3, 17] {
            f.amigo = id;
            let extras = no_campo(n[0], &[n[2], n[2], n[1], n[0]], &f, p, p, a, 33);
            assert_eq!(extras.len(), 2);
            assert_eq!((extras[0].p, extras[1].p), (n[1].p, n[2].p));
        }
        f.derrotou.push((102, encontro(72, n[1].p)));
        let extras = no_campo(n[0], &n, &f, p, p, a, 0);
        assert_eq!(extras.len(), 1);
        assert_eq!(extras[0].p, n[2].p);
        f.derrotou.push((102, 72));
        assert!(no_campo(n[0], &n, &f, p, p, a, 0).is_empty());
    }

    #[test]
    fn repelente_e_sino_da_mochila() {
        let (ilha, n, mut f) = ambiente(102, 8);
        let a = ilha.area(102).unwrap();
        let p = n[0].p;
        // Com esta semente os dois sorteios são 95 e 83. O repelente faz
        // o limiar passar de 100 para 80, e o sino tem prioridade sobre ele.
        let mut s = 33;
        assert_eq!([sortear(&mut s), sortear(&mut s)], [95, 83]);
        assert!(bolsa::receber(&mut f, 35, 1));
        assert!(no_campo(n[0], &n, &f, p, p, a, 33).is_empty());
        assert!(bolsa::receber(&mut f, 36, 1));
        assert_eq!(no_campo(n[0], &n, &f, p, p, a, 33).len(), 2);
    }

    #[test]
    fn respeita_ordem_do_mapa_e_limite_de_tres() {
        let (ilha, n, mut f) = ambiente(116, 8);
        let a = ilha.area(116).unwrap();
        assert_eq!(n.len(), 5);
        assert!(bolsa::receber(&mut f, 36, 1));
        let mut inversa = n.clone();
        inversa.reverse();
        let extras = no_campo(n[3], &inversa, &f, (423., 257.), n[3].p, a, 3);
        assert_eq!(extras.len(), 2);
        assert_eq!((extras[0].p, extras[1].p), (n[0].p, n[1].p));
    }

    #[test]
    fn sem_roteiro_neutros_ou_atores_fora_de_tela() {
        let (ilha, n, f) = ambiente(109, 21);
        let a = ilha.area(109).unwrap();
        assert_eq!(n.len(), 2);
        let mut agumon = n[0];
        agumon.id = 3;
        agumon.p = (287.764, 210.685);
        // O Agumon inicial não pertence à lista de encontros de campo.
        assert!(no_campo(agumon, &n, &f, n[0].p, n[0].p, a, 0).is_empty());
        assert!(no_campo(n[0], &[n[1], agumon], &f, n[0].p, n[0].p, a, 0).is_empty());
        let (ilha, mut n, f) = ambiente(102, 12);
        let a = ilha.area(102).unwrap();
        n[1].combate = false;
        assert!(no_campo(n[0], &n[..2], &f, n[0].p, n[0].p, a, 0).is_empty());
        assert!(no_campo(n[1], &n, &f, n[0].p, n[0].p, a, 0).is_empty());
    }

    #[test]
    fn caminhos_concavos_e_mudanca_de_turno() {
        let (ilha, n, f) = ambiente(13, 12);
        let a = ilha.area(13).unwrap();
        let origem = n[0].p;
        assert!(caminho(a, origem, (44, 47)));
        assert!(!caminho(a, origem, (77, 39)));
        let (_, noite, _) = ambiente(13, 21);
        assert!(no_campo(n[0], &noite, &f, origem, origem, a, 0).is_empty());
    }

    #[test]
    fn pantano_gekomon_pode_reforcar_sem_ir_para_a_arena() {
        let (ilha, mut n, mut f) = ambiente(138, 21);
        f.campanha.povoar_hora(138, 21, &mut n);
        assert_eq!(n.len(), 3);
        let a = ilha.area(138).unwrap();
        let p = (271., 226.);
        let extras = no_campo(n[0], &n, &f, p, p, a, 0);
        assert!(extras.iter().any(|m| m.id == 110 && m.p == n[1].p));
        assert!(!libera_arena(138, 110, n[0].p));
        assert!(!libera_arena(139, 110, (263.311, 479.448)));
        f.minutos = 480.;
        assert!(no_campo(n[0], &n, &f, p, p, a, 0).is_empty());
    }
    #[test]
    fn registros_do_disco_conferem_com_os_dois_turnos() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let elenco = Elenco::novo(&dir);
        let ilha = Ilha::nova(&dir);
        let t = tabela();
        let mut distintos = std::collections::BTreeSet::new();
        for r in &t.registros {
            let chave = (r.area, encontro(r.id, r.p));
            assert!(distintos.insert(chave), "posição repetida {chave:?}");
            assert!(
                crate::campanha::adversario(r.area, r.id).is_none(),
                "encontro de história {chave:?}"
            );
            assert!((1..=3).contains(&t.tipos[r.id as usize]));
            assert!(ilha.area(r.area).unwrap().livre(r.p.0, r.p.1));
            for (hora, turno) in [(8, 1), (21, 2)] {
                let ativo = if matches!(r.area, 116..=118 | 121 | 138 | 139) {
                    // Somar as possibilidades de visita sem misturar os elencos
                    // durante uma partida. O evento de Otamamon já foi resolvido.
                    [vec![309], vec![309, 114]].into_iter().any(|flags| {
                        let mut c: crate::campanha::Campanha =
                            serde_json::from_value(serde_json::json!({"flags":flags})).unwrap();
                        let mut ns = elenco.em(r.area, hora);
                        c.povoar_hora(r.area, hora, &mut ns);
                        ns.iter().any(|&n| r.corresponde(n))
                    })
                } else {
                    elenco.em(r.area, hora).iter().any(|&n| r.corresponde(n))
                };
                assert_eq!(
                    ativo,
                    r.turno & turno != 0,
                    "área {}, registro {}, hora {hora}",
                    r.area,
                    r.ordem
                );
            }
        }
        for a in ilha.areas() {
            for hora in [8, 21] {
                for n in elenco.em(a.id, hora).into_iter().filter(|n| n.combate) {
                    if crate::campanha::adversario(a.id, n.id).is_some() {
                        continue;
                    }
                    assert!(distintos.contains(&(a.id, encontro(n.id, n.p))));
                }
            }
        }
    }
}
