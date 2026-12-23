// Roteiro da mansão de Overdell. Os códigos são os da grade MAP.
// Uma chegada é identificada pelo número da entrada do destino.
#[derive(Deserialize)]
struct Mansao {
    portas: Vec<(usize, u8, usize, usize, u16)>,
    baus: Vec<BauMapa>,
    bife: (f32, f32),
    atores: Vec<Posicao>,
    lutas: Vec<ChefeMansao>,
}
#[derive(Deserialize)]
struct ChefeMansao {
    #[serde(flatten)]
    pos: Posicao,
    #[serde(flatten)]
    ficha: Adversario,
}
#[derive(Default)]
pub enum EventoMansao {
    #[default]
    Fora,
    Livro,
}
fn chefe_mansao(area: usize, id: u32) -> Option<&'static ChefeMansao> {
    dados()
        .mansao
        .lutas
        .iter()
        .find(|c| c.pos.area == area && c.pos.id == id)
}
fn passagem_mansao(a: usize, k: u8) -> Option<(usize, usize, u16)> {
    match (a, k) {
        (51, 51) => Some((63, 2, 0)),
        (66, 110) => Some((62, 1, 0)),
        (68, 110) => Some((60, 1, 0)),
        (68, 111) => Some((67, 0, 0)),
        (224, 51) => Some((52, 4, 0)),
        _ => dados()
            .mansao
            .portas
            .iter()
            .find(|p| (p.0, p.1) == (a, k))
            .map(|p| (p.2, p.3, p.4)),
    }
}
impl Campanha {
    fn elenco_mansao(&self, a: usize, ns: &mut Vec<Npc>) {
        if !matches!(a, 55 | 66..=68 | 221 | 224) {
            return;
        }
        // Reavaliar as entradas do MAPHEAD sem retirar os cinco
        // Guardromon de SAIB02 nem os encontros da cópia da cripta.
        ns.retain(|n| {
            !matches!(
                (a, n.id),
                (55 | 66 | 224, 177) | (67, 177 | 157) | (68, 90) | (221, 148)
            )
        });
        for n in dados().mansao.atores.iter().filter(|n| n.area == a) {
            if match a {
                55 => {
                    self.recrutou(26) || (self.flags.contains(&128) && !self.flags.contains(&356))
                }
                66 => !self.flags.contains(&128),
                // Os dois atores despertos ainda falam na mesma visita.
                67 => !self.flag(129) || self.skull.abriu_cela,
                224 => true,
                _ => false,
            } {
                n.inserir(ns, false, None)
            }
        }
        for n in dados().mansao.lutas.iter().filter(|n| n.pos.area == a) {
            if !self.flags.contains(&(if a == 68 { 130 } else { 345 }))
                || (a == 221 && self.skull.fala == Some((CenaSkullGreymon::Laboratorio, 7)))
            {
                n.pos.inserir(ns, false, Some(n.ficha))
            }
        }
    }
    pub fn bife_mansao(&self, f: &crate::jogo::Ficha) -> Option<crate::bolsa::Queda> {
        let p = dados().mansao.bife;
        (self.local == Some(35)
            && self.flags.contains(&348)
            && !self.flags.contains(&128)
            && crate::bolsa::quantidade(f, 122) == 0
            && crate::bolsa::guardado(f, 122) == 0
            && !f.no_chao.iter().any(|q| q.item == 122))
        .then_some(crate::bolsa::Queda {
            area: 35,
            item: 122,
            pos: p,
        })
    }
    pub fn porta_mansao(&self, a: usize, k: u8, f: &crate::jogo::Ficha) -> Option<(usize, usize)> {
        if (a, k) == (224, 0) {
            return Some((52, 4));
        }
        let (d, e, trava) = passagem_mansao(a, k)?;
        if (a, k) == (52, 81) && !self.flags.contains(&360)
            || (a, k) == (53, 83) && !self.flags.contains(&117)
            || (a, k) == (68, 111) && !self.flags.contains(&130)
            || trava != 0 && !self.flags.contains(&trava) && crate::bolsa::quantidade(f, 119) == 0
        {
            return None;
        }
        Some((d, e))
    }
    pub fn dica_mansao(&self, a: usize, k: u8, f: &crate::jogo::Ficha) -> Option<&'static str> {
        match (a, k) {
            (55, 81) if !self.flags.contains(&110) => Some("X    Pegar a chave da mansão"),
            (56, 83) => Some("X    Examinar a geladeira"),
            (64, 81) if !self.flags.contains(&131) => Some("X    Examinar a estante"),
            (68, 81) => Some("X    Examinar a parede"),
            (67, 81) => Some("X    Examinar a cela"),
            (52, 81) | (53, 83) if self.porta_mansao(a, k, f).is_none() => {
                Some("X    Examinar a porta")
            }
            _ if passagem_mansao(a, k).is_some_and(|p| p.2 != 0 && !self.flags.contains(&p.2)) => {
                Some(if crate::bolsa::quantidade(f, 119) > 0 {
                    "X    Usar a chave da mansão"
                } else {
                    "X    Examinar a fechadura"
                })
            }
            _ => None,
        }
    }
}
pub fn falar_mansao(j: &mut crate::jogo::Jogo, a: usize, n: Npc) -> bool {
    use crate::bolsa::{guardado, mudar, quantidade};
    use CenaSkullGreymon::*;
    if !matches!(
        (a, n.id),
        (66, 177) | (55, 177) | (67, 157 | 177) | (68, 90) | (221, 148)
    ) || j.f.campanha.local != Some(a)
    {
        return false;
    }
    if j.f.campanha.fala_skullgreymon().is_some() {
        return true;
    }
    let c = &j.f.campanha;
    match (a, n.id) {
        (66, 177) if !c.flag(128) => {
            let bife = quantidade(&j.f, 122) > 0;
            let lembrete =
                c.flag(104) || c.flag(348) || quantidade(&j.f, 123) > 0 || guardado(&j.f, 123) > 0;
            j.f.campanha.marcar(44);
            let i = if bife && mudar(&mut j.f, 122, -1) {
                18
            } else if lembrete {
                0
            } else {
                j.f.campanha.marcar(104);
                1
            };
            iniciar_skullgreymon(j, Cripta, i)
        }
        (55, 177) => {
            let i = if c.flag(226) {
                0
            } else if c.flag(266) {
                4
            } else if c.flag(205) {
                7
            } else {
                10
            };
            iniciar_skullgreymon(j, Salao, i)
        }
        (67, 157 | 177) => {
            if !c.flag(345) {
                return iniciar_skullgreymon(j, Cela, 0);
            }
            j.f.campanha.marcar(44);
            let c = &j.f.campanha;
            if n.id == 157 {
                j.dizer("Bakemon", if c.flag(129) { "Bakke!" } else { "..." });
                return true;
            }
            if c.flag(129) {
                if c.flag(325) {
                    j.f.campanha.falas.extend([
                        (
                            177,
                            "Meus homens não obedecem. Vou levar SkullGreymon.".into(),
                        ),
                        (177, "Ele mudou. Agora escuta os outros.".into()),
                    ]);
                    return conversar_gelo(j);
                }
                j.dizer("Myotismon","Vou me juntar a vocês na arena. Alguns dos meus homens talvez sintam minha falta.");
                return true;
            }
            iniciar_skullgreymon(j, Resgate, 0)
        }
        (68, 90) if !c.flag(130) => iniciar_skullgreymon(j, Tekkamon, 0),
        (221, 148) if c.flag(130) && !c.flag(345) => iniciar_skullgreymon(j, Laboratorio, 0),
        _ => false,
    }
}

pub fn cena_mansao(j: &mut crate::jogo::Jogo, a: usize, k: u8, ok: bool) -> bool {
    use crate::bolsa::{guardado, quantidade};
    use CenaSkullGreymon::*;
    let c = &mut j.f.campanha;
    if c.skull.fala.is_some() || c.skull.duelo.is_some() || c.mais_falas() {
        return false;
    }
    // As duas buscas são eventos de entrada. A cripta testa 129 e 356,
    // não 359. Só pode repetir ao entrar de novo na sala.
    if a == 55 && c.flag(356) && !c.flag(358) && !c.flag(226) {
        return iniciar_skullgreymon(j, BuscaSalao, 0);
    }
    if a == 66 && c.flag(356) && !c.flag(129) && !c.skull.procurou {
        c.skull.procurou = true;
        return iniciar_skullgreymon(j, BuscaCripta, 0);
    }
    if (a, k) == (52, 57) {
        if c.flag(358) && c.flag(359) && c.marcar(360) {
            return iniciar_skullgreymon(j, Devimon, 0);
        }
        if c.marcar(121) {
            return iniciar_skullgreymon(j, Entrada, 0);
        }
    }
    if a == 224 && c.etapa(128) == 0 {
        c.mudar(128, 1);
        return iniciar_skullgreymon(j, Jantar, 0);
    }
    // Um evento numerado de chegada não depende do byte sob os pés.
    if a == 63 && c.etapa(132) == 1 {
        c.mudar(132, 0);
        let i = if c.flag(132) { 6 } else { 2 };
        return iniciar_skullgreymon(j, Queda, i);
    }
    let chefe = match (a, k) {
        (68, 51 | 111) if !c.flag(130) => Some(Tekkamon),
        (221, 51) if c.flag(130) && !c.flag(345) => Some(Laboratorio),
        _ => None,
    };
    if let Some(cena) = chefe {
        if !c.skull.afastar || ok {
            return iniciar_skullgreymon(j, cena, 0);
        }
        return false;
    }
    c.skull.afastar = false;
    if !ok {
        return false;
    }
    match (a, k) {
        (55, 81) if !c.flag(110) => iniciar_skullgreymon(j, Chave, 0),
        (56, 83) => {
            let i = if c.flag(348) {
                if c.flag(100) {
                    return false;
                }
                0
            } else if quantidade(&j.f, 123) > 0 {
                2
            } else {
                7
            };
            if i == 2 {
                j.f.campanha.marcar(100);
            }
            iniciar_skullgreymon(j, Geladeira, i)
        }
        (64, 81) if !c.flag(131) => {
            j.pc.mansao = EventoMansao::Livro;
            j.dizer(
                "Biblioteca",
                "Um livro com uma capa diferente.  [X] Pegar    [C] Deixar",
            );
            true
        }
        (68, 81) => {
            j.dizer("Laboratório", "É uma parede preta! Ele mentiu!");
            true
        }
        (67, 81) if !c.flag(129) => iniciar_skullgreymon(j, Cela, 0),
        (52, 81) if !c.flag(360) => iniciar_skullgreymon(j, Fechadura, 2),
        (53, 83) if !c.flag(117) => iniciar_skullgreymon(j, Fechadura, 3),
        (63, 82) if !c.flag(117) => iniciar_skullgreymon(j, Porta, 0),
        (51, 51) => {
            let i = if c.flag(132) { 5 } else { 0 };
            iniciar_skullgreymon(j, Queda, i)
        }
        _ => {
            let Some((d, n, trava)) = passagem_mansao(a, k) else {
                return false;
            };
            if trava == 0 || c.flag(trava) {
                return false;
            }
            if quantidade(&j.f, 119) > 0 {
                j.f.campanha.skull.fechadura = Some((d, n, trava));
                iniciar_skullgreymon(j, Fechadura, 0)
            } else if guardado(&j.f, 119) > 0 {
                j.dizer("Mansão", "A chave da mansão está no banco.");
                true
            } else {
                iniciar_skullgreymon(j, Fechadura, 1)
            }
        }
    }
}

pub fn avancar_mansao(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    if !matches!(j.pc.mansao, EventoMansao::Livro) || !k.nova(OK | CLICK | COMPARAR | VOLTAR) {
        return false;
    }
    j.pc.mansao = EventoMansao::Fora;
    if k.nova(OK | CLICK) {
        j.f.campanha.marcar(131);
        j.f.campanha.embarque = Some((57, 4));
        j.dizer("Biblioteca", "O chão se abriu sob meus pés!")
    } else {
        j.dizer("Biblioteca", "Pode ser uma armadilha. Melhor deixar aqui.")
    }
    true
}
