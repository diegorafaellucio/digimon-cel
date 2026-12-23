// PStat16 seleciona a passagem. Só o evento imediato de chegada 60
// em MGEN11 e nas três arenas inicia a cena, sem substituir as visitas
// normais a CHKA01 e OGRE02. O fim em MGEN99 continua independente.
#[derive(Deserialize)]
struct DadosCopias {
    pedido: [PedidoCopia; 2],
    passo: Pe,
    corredores: [PortalCopia; 4],
    rotas: [RotaCopia; 3],
    limite: u32,
    flags_limpas: Vec<u16>,
}
#[derive(Deserialize)]
struct PedidoCopia {
    area: usize,
    item: u8,
    quantidade: i32,
}
#[derive(Deserialize)]
struct PortalCopia {
    area: usize,
    evento: u8,
    destino: usize,
    entrada: usize,
    chegada: u8,
    p: Pe,
}
#[derive(Deserialize)]
struct RotaCopia {
    valor: u8,
    ida: PortalCopia,
    volta: PortalCopia,
    fim: PortalCopia,
    luta: ChefeMonte,
    analogman: Posicao,
    hospede: Posicao,
}

#[derive(Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum CenaCopia {
    #[default]
    Livre,
    Galeria,
    Explorar,
    Aparicao,
    Desafio,
    Duelo,
    Resgate,
    Premio,
    Retirada,
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct EstadoCopias {
    rota: u8,
    avisado: bool,
    dia_premio: Option<u32>,
    cena: CenaCopia,
}
fn roteiro_copias() -> &'static DadosCopias {
    &dados().desfecho.copias
}
fn ficha_copia(area: usize, id: u32) -> Option<Adversario> {
    if id != 115 {
        return None;
    }
    roteiro_copias()
        .rotas
        .iter()
        .find(|r| r.luta.pos.area == area)
        .map(|r| r.luta.ficha)
}

impl Campanha {
    fn sortear_copia(&mut self) {
        if self.flags.contains(&50) && !self.flags.contains(&202) && self.copias.rota == 0 {
            let n = self.sorteio(3) as u8;
            self.copias.rota = if n == 0 { 3 } else { n };
            self.copias.avisado = false;
            self.copias.dia_premio = None;
        }
    }
    fn ciclo_copias(&mut self, dia: u32) {
        // TWNA02/254. A contagem de 20 dias recomeça ao aceitar o melão.
        if !self.flags.contains(&50) {
            return;
        }
        if self.flags.contains(&202) && self.flags.contains(&215) {
            let desde = *self.copias.dia_premio.get_or_insert(dia);
            if dia.saturating_sub(desde) < roteiro_copias().limite {
                return;
            }
            self.flags.retain(|f| !matches!(*f, 202 | 215));
            self.sortear_copia();
            if self.copias.rota == 3 {
                self.flags
                    .retain(|f| !roteiro_copias().flags_limpas.contains(f));
            }
        } else {
            self.sortear_copia();
        }
    }
    fn rota_copia(&self) -> Option<&'static RotaCopia> {
        if !self.flags.contains(&50) || self.flags.contains(&202) {
            return None;
        }
        roteiro_copias()
            .rotas
            .iter()
            .find(|r| r.valor == self.copias.rota)
    }
    pub fn porta_copias(&self, a: usize, cel: u8) -> Option<(usize, usize)> {
        let r = self.rota_copia()?;
        [&r.ida, &r.volta, &r.fim]
            .into_iter()
            .chain(&roteiro_copias().corredores)
            .find(|p| p.area == a && p.evento == cel)
            .map(|p| (p.destino, p.entrada))
    }
    fn chegada_copias(&mut self, a: usize) {
        self.copias.cena = CenaCopia::Livre;
        self.sortear_copia(); // cartões que já tinham a flag 50
        let Some(r) = self.rota_copia() else { return };
        if self.local == Some(r.ida.area) && a == r.ida.destino && r.ida.chegada == 60 {
            self.copias.cena = CenaCopia::Galeria;
        } else if self.local == Some(r.fim.area) && a == r.fim.destino && r.fim.chegada == 60 {
            self.copias.cena = CenaCopia::Aparicao;
        }
    }
    fn elenco_copias(&self, a: usize, ns: &mut Vec<Npc>) {
        if !matches!(a, 104 | 66 | 47) {
            return;
        }
        if matches!(
            self.copias.cena,
            CenaCopia::Aparicao
                | CenaCopia::Desafio
                | CenaCopia::Duelo
                | CenaCopia::Resgate
                | CenaCopia::Retirada
        ) {
            ns.clear();
            if let Some(r) = self.rota_copia().filter(|r| r.fim.destino == a) {
                if self.copias.cena != CenaCopia::Retirada {
                    r.luta.pos.inserir(ns, false, Some(r.luta.ficha));
                }
            }
        }
    }
    fn vitoria_copia(&mut self, a: usize, id: u32) -> Option<String> {
        let r = self.rota_copia()?;
        if self.local != Some(a)
            || self.copias.cena != CenaCopia::Duelo
            || (a, id) != (r.luta.pos.area, r.luta.pos.id)
            || !self.marcar(202)
        {
            return None;
        }
        self.marcar(243);
        self.copias.rota = 0;
        self.copias.cena = CenaCopia::Resgate;
        self.embarque = Some((204, 0));
        let (frase, susto, adeus) = match r.valor {
            1 => (
                "Nem sei como consegui.",
                "O que está acontecendo?",
                "O que foi isso? A maldição de Analogman?",
            ),
            2 => (
                "Acho que resolvemos isso.",
                "Hein? O quê?",
                "A maldição de Analogman! Não se preocupe, vai ficar tudo bem.",
            ),
            _ => (
                "Acabou mesmo?",
                "O quê?",
                "Será a maldição de Analogman? Tanto faz.",
            ),
        };
        self.falas.extend(
            [
                (0, frase),
                (0, "Hein?"),
                (r.hospede.id, susto),
                (r.hospede.id, "De repente, apaguei... Desculpe!"),
                (0, adeus),
            ]
            .map(|(i, t)| (i, t.to_owned())),
        );
        Some("A cópia de Machinedramon desapareceu.".into())
    }
}

pub fn cena_copias(j: &mut crate::jogo::Jogo, a: usize) -> bool {
    let c = &mut j.f.campanha;
    if a == 204 {
        c.ciclo_copias(j.f.dia);
    }
    let Some(r) = c.rota_copia() else {
        return false;
    };
    if c.local != Some(a) {
        return false;
    }
    match c.copias.cena {
        CenaCopia::Galeria if a == r.ida.destino => {
            c.copias.cena = CenaCopia::Explorar;
            c.falas.extend([
                (0, "Que lugar é este?".into()),
                (0, "Entendi. Lá no fundo deste lugar...".into()),
            ]);
        }
        CenaCopia::Aparicao if a == r.fim.destino => {
            c.copias.cena = CenaCopia::Desafio;
            let (espanto, ilusao) = match r.valor {
                1 => ("Ah!", "Sumiu! Era um truque?"),
                2 => ("Uau!", "Sumiu. Estou sonhando?"),
                _ => ("Argh!", "Ele sumiu. Foi impressão minha?"),
            };
            c.falas.extend(
                [(0, espanto), (116, "..."), (0, "É sério?!"), (0, ilusao)]
                    .map(|(i, t)| (i, t.to_owned())),
            );
        }
        _ => return false,
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

pub fn jijimon_copias(j: &mut crate::jogo::Jogo, a: usize) -> bool {
    if !matches!(a, 205 | 218) || !j.f.original {
        return false;
    }
    let c = &mut j.f.campanha;
    if !c.flags.contains(&50) || c.local != Some(a) || c.flags.contains(&215) {
        return false;
    }
    if c.flags.contains(&202) {
        c.copias.cena = CenaCopia::Premio;
        c.falas.extend(
            [
                (117, "Soube que você derrotou Machinedramon!"),
                (
                    0,
                    "Sim, mas ainda não entendo. Parecia uma maldição de Analogman.",
                ),
                (117, "O rancor dele era enorme. Talvez agora tenhamos paz."),
                (0, "Se Machinedramon voltar, vamos derrotá-lo de novo."),
                (
                    117,
                    "Sei que posso contar com você. Isto cresceu na nossa horta. É para você.",
                ),
                (0, "Uau! Um Melão corrente?"),
            ]
            .map(|(i, t)| (i, t.into())),
        );
    } else if c.marcar(201) {
        c.copias.avisado = true;
        c.falas.extend(
            [
                (117, "Você voltou! Só posso pedir isso a você."),
                (0, "Pode contar comigo. Analogman voltou?"),
                (
                    117,
                    "Senti a presença maligna dele, mas não sei de onde vem.",
                ),
                (0, "Deixe comigo! Vou encontrá-lo e cuidar disso."),
                (117, "Obrigado. A propósito..."),
            ]
            .map(|(i, t)| (i, t.into())),
        );
    } else if !c.copias.avisado && c.flags.contains(&243) && c.rota_copia().is_some() {
        c.copias.avisado = true;
        c.falas.extend(
            [
                (
                    117,
                    "Você chegou na hora certa. Só você pode me fazer esse favor.",
                ),
                (0, "O que foi?"),
                (
                    117,
                    "Senti a mesma energia maligna de Analogman e Machinedramon.",
                ),
                (117, "Ainda não sei de onde ela vem."),
                (0, "De novo? Tudo bem, deixe comigo!"),
                (117, "Obrigado. A propósito..."),
            ]
            .map(|(i, t)| (i, t.into())),
        );
    } else {
        return false;
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

fn premio_copia(f: &mut crate::jogo::Ficha) -> bool {
    let c = &f.campanha;
    let Some(p) = roteiro_copias()
        .pedido
        .iter()
        .find(|p| Some(p.area) == c.local)
    else {
        return false;
    };
    if !c.flags.contains(&50)
        || !c.flags.contains(&202)
        || c.flags.contains(&215)
        || c.copias.cena != CenaCopia::Premio
        || !crate::bolsa::receber(f, p.item, p.quantidade)
    {
        return false;
    }
    f.campanha.copias.dia_premio = Some(f.dia);
    f.campanha.marcar(215)
}
pub fn avancar_copias(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    if !k.nova(OK | VOLTAR | CLICK | COMPARAR) || j.f.campanha.mais_falas() {
        return false;
    }
    let c = &mut j.f.campanha;
    match c.copias.cena {
        CenaCopia::Explorar => {
            c.copias.cena = CenaCopia::Livre;
            return false;
        }
        CenaCopia::Desafio => {
            let Some(r) = c.rota_copia().filter(|r| Some(r.fim.destino) == c.local) else {
                return false;
            };
            c.copias.cena = CenaCopia::Duelo;
            let (n, f) = (r.luta.pos, r.luta.ficha);
            j.modo = crate::jogo::Modo::Atlas;
            j.desafiar(
                Npc {
                    id: n.id,
                    p: n.p,
                    ang: n.ang,
                    combate: false,
                    pv: f.pv,
                    bits: f.bits,
                },
                n.area,
            )
        }
        CenaCopia::Premio => {
            let msg = if premio_copia(&mut j.f) {
                "Muito obrigado! Recebi um Melão corrente."
            } else {
                "Estou com itens demais. Vou abrir espaço na mochila."
            };
            j.f.campanha.copias.cena = CenaCopia::Livre;
            j.dizer(&j.f.jogador.clone(), msg);
        }
        _ => return false,
    }
    true
}
pub fn recuar_copias(j: &mut crate::jogo::Jogo, perdeu: bool) {
    let c = &mut j.f.campanha;
    let Some(r) = c.rota_copia().filter(|r| Some(r.fim.destino) == c.local) else {
        return;
    };
    if c.copias.cena != CenaCopia::Duelo {
        return;
    }
    c.copias.cena = CenaCopia::Retirada;
    c.embarque = Some(if perdeu { (204, 2) } else { (r.fim.area, 1) });
    j.dizer(
        &j.f.jogador.clone(),
        if perdeu {
            "Vamos voltar à cidade para descansar."
        } else {
            "Vamos recuar para a última plataforma."
        },
    );
}

pub fn quadro_copias(
    j: &crate::jogo::Jogo,
    a: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    let c = &j.f.campanha;
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa || c.local != Some(a) {
        return None;
    }
    let ator = |i, p, ang| (i, p, ang, false, 0.);
    let rt = roteiro_copias();
    if c.copias.cena == CenaCopia::Explorar {
        let inicio = c.rota_copia()?.ida.p;
        let t = if c.falas.is_empty() {
            (j.pc.tempo_fala / 0.85).min(1.)
        } else {
            0.
        };
        let x = inicio.0 + (rt.passo.0 - inicio.0) * t;
        let y = inicio.1 + (rt.passo.1 - inicio.1) * t;
        return Some((
            (x - 45., y + 42.),
            2.7,
            vec![
                (0, (x, y), -1.7, t > 0. && t < 1., 0.),
                (
                    j.f.amigo,
                    (x + 42., y + 9.),
                    -1.7,
                    t > 0. && t < 1.,
                    0.,
                ),
            ],
        ));
    }
    let depois = c.copias.cena == CenaCopia::Resgate;
    if !depois && c.copias.cena != CenaCopia::Desafio {
        return None;
    }
    let r = rt.rotas.iter().find(|r| r.fim.destino == a)?;
    let (x, y) = r.luta.pos.p;
    let inicio = r.fim.p;
    let lado = if inicio.0 < x - 55. { -1. } else { 1. };
    let mut ns = vec![
        ator(0, (x + 20. * lado, y + 92.), -3.0 * lado),
        ator(j.f.amigo, (x - 42. * lado, y + 78.), 2.75 * lado),
    ];
    let n = if depois && c.falas.len() <= 2 {
        r.hospede
    } else {
        r.luta.pos
    };
    if !depois || c.falas.len() != 3 {
        ns.push(ator(n.id, n.p, n.ang))
    }
    if !depois && c.falas.len() > 0 {
        ns.push(ator(116, r.analogman.p, r.analogman.ang));
    }
    Some(((x, y + 58.), 2.55, ns))
}

#[cfg(test)]
mod testes_copias {
    use super::*;
    use crate::{bolsa, jogo::Ficha};
    fn retomar(c: &Campanha) -> Campanha {
        serde_json::from_slice(&serde_json::to_vec(c).unwrap()).unwrap()
    }

    #[test]
    fn tres_caminhos_do_disco_sem_invadir_outros_episodios() {
        let mut c: Campanha = serde_json::from_str(r#"{"sorte":982}"#).unwrap();
        for origem in [92, 35, 40] {
            c.entrar(origem);
            assert_eq!(c.porta_copias(origem, 51), None);
        }
        c.marcar(50);
        c.entrar(204);
        assert!((1..=3).contains(&c.copias.rota));
        for (n, area, arena, k, anterior) in
            [(1, 92, 104, 0, 97), (2, 35, 66, 1, 62), (3, 40, 47, 0, 46)]
        {
            c.copias.rota = n;
            c.entrar(anterior);
            c.entrar(arena);
            assert_eq!(c.copias.cena, CenaCopia::Livre);
            assert!(c.vitoria(arena, 115).is_none());
            for origem in [92, 35, 40] {
                assert_eq!(
                    c.porta_copias(origem, 51),
                    (origem == area).then_some((226, 0))
                );
            }
            c.entrar(area);
            c.entrar(226);
            assert_eq!(c.copias.cena, CenaCopia::Galeria);
            assert_eq!(c.porta_copias(226, 51), Some((area, 1)));
            assert_eq!(c.porta_copias(226, 52), Some((227, 1)));
            c.entrar(227);
            assert_eq!(c.porta_copias(227, 51), Some((226, 1)));
            assert_eq!(c.porta_copias(227, 52), Some((228, 0)));
            c.entrar(228);
            assert_eq!(c.porta_copias(228, 51), Some((227, 0)));
            c = retomar(&c);
            assert_eq!(c.porta_copias(228, 52), Some((arena, k)));
            c.entrar(arena);
            assert_eq!(c.copias.cena, CenaCopia::Aparicao);
            let ficha = c.adversario(arena, 115).unwrap();
            assert_eq!(
                (ficha.pv, ficha.pm, ficha.golpes),
                (9999, 9999, [8, 25, 30, 106])
            );
            assert!(c.vitoria(arena, 115).is_none());
        }
    }

    #[test]
    fn nao_repete_carta_pontos_ou_melao_e_espera_vinte_dias() {
        let mut f = Ficha::default();
        f.original = true;
        f.dia = 10;
        f.comida = 0;
        f.bolsa = bolsa::vazia();
        let c = &mut f.campanha;
        c.sorte = 784;
        c.marcar(50);
        assert!(c.volta_final());
        assert_eq!(c.album.qtd(65), 1);
        c.falas.clear();
        let pontos = c.prosperidade();
        c.copias.rota = 2;
        c.entrar(228);
        c.entrar(66);
        c.copias.cena = CenaCopia::Duelo;
        assert!(c.vitoria(104, 115).is_none());
        assert!(c.vitoria(66, 115).is_some());
        assert!(c.vitoria(66, 115).is_none());
        assert!(c.flags.contains(&202) && c.flags.contains(&243));
        assert_eq!(c.prosperidade(), pontos);
        assert!(c.travessia().is_none());
        while c.proxima_fala().is_some() {}
        assert_eq!(c.travessia(), Some((204, 0)));
        assert!(!c.volta_final());
        assert_eq!(c.album.qtd(65), 1);
        c.entrar(218);
        c.copias.cena = CenaCopia::Premio;
        for id in 0..f.campanha.espacos_mochila() {
            assert!(bolsa::receber(&mut f, id as u8, 1));
        }
        assert!(!premio_copia(&mut f));
        assert!(!f.campanha.flags.contains(&215));
        assert_eq!(bolsa::quantidade(&f, 70), 0);
        f.campanha = retomar(&f.campanha);
        assert!(bolsa::mudar(&mut f, 0, -1));
        assert!(premio_copia(&mut f));
        assert!(!premio_copia(&mut f));
        assert_eq!(bolsa::quantidade(&f, 70), 1);
        let mut c = retomar(&f.campanha);
        c.ciclo_copias(29);
        assert!(c.rota_copia().is_none());
        c.ciclo_copias(30);
        assert!(c.rota_copia().is_some());
        assert!(c.flags.contains(&243) && !c.flags.contains(&215) && !c.flags.contains(&202));
        assert_eq!(c.album.qtd(65), 1);
        assert_eq!(c.prosperidade(), pontos);
        let rota = c.copias.rota;
        c.ciclo_copias(51);
        assert_eq!(c.copias.rota, rota);
    }
}
