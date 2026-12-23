// FRZL e ICSA. As permissões e as permutas usam os identificadores de DG.SCN.
// Duas instâncias de Mojyamon compartilham o ATC, mas têm listas diferentes.
#[derive(Deserialize)]
struct FeiranteGelo {
    #[serde(flatten)]
    ator: Posicao,
    primeira: u16,
    partida: u16,
    ofertas: [u8; 3],
    premios: [u8; 3],
}
#[derive(Deserialize)]
struct RiscoFrio {
    area: usize,
    celula: u8,
    especies: Vec<u32>,
}
#[derive(Deserialize)]
struct PortalGelo {
    area: usize,
    celula: u8,
    destino: usize,
    entrada: usize,
}
#[derive(Deserialize)]
struct Inverno {
    trocas: [FeiranteGelo; 3],
    frio: Vec<RiscoFrio>,
    portais: Vec<PortalGelo>,
    estatua: Vec<FalaEvento>,
    segredo: Vec<FalaEvento>,
    luz: Vec<FalaEvento>,
    iglu: Vec<FalaEvento>,
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventoGelo {
    #[default]
    Fora,
    Estatua,
    Segredo,
    Despertar,
    Iluminacao,
    Saudacao {
        posto: usize,
    },
    Colecionador {
        posto: usize,
    },
    Trocas {
        posto: usize,
        linha: usize,
    },
    Confirmar {
        posto: usize,
        linha: usize,
        sim: bool,
    },
    Recibo {
        posto: usize,
    },
    Despedida {
        posto: usize,
        segunda: bool,
    },
    Anuncio {
        posto: usize,
    },
}
impl Campanha {
    fn elenco_gelo(&self, a: usize, ns: &mut Vec<Npc>) {
        match a {
            133 | 134 => {
                ns.retain(|n| n.id != 170);
                for m in &dados().inverno.trocas {
                    if m.ator.area == a && !self.flags.contains(&m.partida) {
                        // Posicao::inserir apagaria o primeiro irmão no mesmo mapa.
                        ns.push(Npc {
                            id: 170,
                            p: m.ator.p,
                            ang: m.ator.ang,
                            combate: false,
                            pv: 999,
                            bits: 0,
                        });
                    }
                }
            }
            205 => self.elenco_arquivista(ns),
            137 => {
                ns.retain(|n| n.id != 145);
                // Acordamos diante de Frigimon antes de 133. O comando 0548
                // em 137/5 retira o ator antes do anúncio e só depois vem 223.
                if (self.etapa(133) == 1 || self.flag(133))
                    && !self.flag(223)
                    && self.frigimon != Some((CenaFrigimon::Convite, 10))
                {
                    encontro(137, 145).unwrap().ator.inserir(ns, false, None);
                }
            }
            _ => {}
        }
    }
    fn sensivel(&self, a: usize) -> bool {
        dados()
            .inverno
            .frio
            .iter()
            .find(|r| r.area == a)
            .is_some_and(|r| r.especies.contains(&self.parceiro))
    }
    fn resgate_gelo(&self, a: usize, cel: u8) -> bool {
        !self.flags.contains(&133)
            && dados()
                .inverno
                .frio
                .iter()
                .any(|r| r.area == a && r.celula == cel && r.especies.contains(&self.parceiro))
    }
    pub fn dica_gelo(&self, estatua: bool) -> Option<&'static str> {
        match (self.local?, self.celula) {
            (88 | 93, 81) => Some("X    Ler a placa"),
            (97, _) if self.flags.contains(&324) && !self.flags.contains(&323) && estatua => {
                Some("Afaste-se um pouco da estátua")
            }
            (99, 81) => Some("X    Treinar com o bloco de gelo"),
            (99, 84) => Some("X    Treinar com estalactites"),
            (a, k)
                if dados()
                    .inverno
                    .portais
                    .iter()
                    .any(|p| p.area == a && p.celula == k) =>
            {
                Some("X    Atravessar o portal")
            }
            _ => None,
        }
    }
    pub fn portal_gelo(&self, a: usize, k: u8) -> Option<(usize, usize)> {
        dados()
            .inverno
            .portais
            .iter()
            .find(|p| p.area == a && p.celula == k)
            .map(|p| (p.destino, p.entrada))
    }
    // ICSA02/51 chama o evento 5 ao voltar. O portal de ICSA05/54
    // chega à mesma sala por outra entrada sem disparar o despertar.
    pub fn entrada_santuario(&mut self, origem: usize, porta: u8) {
        let despertar =
            (origem, porta) == (98, 51) && self.flags.contains(&322) && !self.recrutou(20);
        self.mudar(220, u8::from(despertar));
    }
    pub fn estatua_gelo(&self) -> Option<(u32, (f32, f32), f32)> {
        if self.flags.contains(&322) || self.recrutou(20) {
            return None;
        }
        let p = encontro(97, 142).unwrap().ator;
        Some((p.id, p.p, p.ang))
    }
    pub fn brilho_gelo(&self) -> bool {
        !self.flags.contains(&322)
    }
    pub fn bloqueio_gelo(&self, a: usize, d: usize, vacina: bool) -> Option<&'static str> {
        match (a,d){
            (92,97) if !vacina=>Some("Uma força branca impede a passagem. Só um parceiro do tipo Vacina consegue entrar."),
            (97,98) if !self.flags.contains(&323)=>Some("A estátua parece se mover. Volte alguns passos com seu parceiro."),
            (94,137) if !self.flags.contains(&133)=>Some("A porta do iglu está fechada."),
            _=>None
        }
    }
    pub(crate) fn trocas_feitas(&self) -> usize {
        (5..=13).filter(|n| self.flags.contains(n)).count()
    }
}
fn conversar_gelo(j: &mut crate::jogo::Jogo) -> bool {
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
pub fn falar_gelo(j: &mut crate::jogo::Jogo, a: usize, n: Npc) -> bool {
    let c = &mut j.f.campanha;
    match (a, n.id) {
        (137, 145) => return iniciar_frigimon(j, CenaFrigimon::Convite),
        (205, 30 | 142) => {
            if !c.atender_arquivista(n.id) {
                return false;
            }
        }
        (133 | 134, 170) => {
            if let Some(i) = dados()
                .inverno
                .trocas
                .iter()
                .position(|m| m.ator.area == a && m.ator.p == n.p)
            {
                return oferecer_gelo(j, i);
            }
            return false;
        }
        _ => return false,
    }
    conversar_gelo(j)
}
pub fn cena_gelo(j: &mut crate::jogo::Jogo, a: usize, k: u8, ok: bool) -> bool {
    use EventoGelo::*;
    if j.pc.inverno != Fora || j.f.campanha.fala_frigimon().is_some() {
        return false;
    }
    if j.f.doente() && j.f.campanha.resgate_gelo(a, k) {
        return iniciar_frigimon(j, CenaFrigimon::Resgate);
    }
    if a == 137 && j.f.campanha.etapa(133) == 1 {
        return iniciar_frigimon(j, CenaFrigimon::Abrigo);
    }
    let d = &dados().inverno;
    let c = &mut j.f.campanha;
    match (a, k) {
        (88, 81) if ok => c.falas.push_back((
            253,
            "Frio intenso adiante. Não entre se seu parceiro não suportar o frio.".into(),
        )),
        (93, 81) if ok => c.falas.push_back((
            253,
            "Oeste    Bosque da Névoa         Leste    Praia dos Icebergs".into(),
        )),
        (97, _) if c.etapa(220) == 1 && !c.recrutou(20) => {
            c.mudar(220, 0);
            let e = encontro(97, 142).unwrap();
            c.falas.extend(
                e.falas
                    .iter()
                    .filter(|f| f.desfecho)
                    .map(|f| (f.ator, f.texto.clone())),
            );
            j.pc.inverno = Despertar;
        }
        (97, 51) if !c.flags.contains(&323) && !c.flags.contains(&324) => {
            c.trecho(&d.estatua);
            j.pc.inverno = Estatua;
        }
        (97, 52) if c.flags.contains(&324) && !c.flags.contains(&323) => {
            c.trecho(&d.segredo);
            j.pc.inverno = Segredo;
        }
        (99, 81 | 84) if ok => {
            crate::original::treinar(j, if k == 81 { 1 } else { 2 });
            return true;
        }
        (102, 52) if !c.flags.contains(&322) => {
            c.trecho(&d.luz);
            j.pc.inverno = Iluminacao;
        }
        _ => return false,
    }
    conversar_gelo(j)
}
fn oferecer_gelo(j: &mut crate::jogo::Jogo, posto: usize) -> bool {
    let c = &j.f.campanha;
    let m = &dados().inverno.trocas[posto];
    if c.flags.contains(&m.partida) || c.local != Some(m.ator.area) {
        return false;
    }
    // DG.SCN 368922: testar os pares na ordem do roteiro. As três
    // saudações personalizadas e as duas comuns estão no evento do leste.
    let feito = |i: u16| c.flags.contains(&(m.primeira + i));
    let i = match (feito(0), feito(1), feito(2)) {
        (true, true, _) => 0,
        (true, _, true) => 1,
        (_, true, true) => 2,
        (false, false, false) => 4,
        _ => 3,
    };
    j.pc.resposta = None;
    j.pc.saida_mojyamon = None;
    j.pc.inverno = EventoGelo::Saudacao { posto };
    // FRZL15/7 usa duas saudações ligeiramente diferentes das de FRZL14.
    match (posto, i) {
        (0, 4) => j.dizer("Mojyamon", "Oi, sou Mojyamon!"),
        (0, 3) => j.dizer("Mojyamon", "Obrigado por vir de novo!"),
        _ => fala_mojyamon(j, i),
    }
    true
}
fn fala_mojyamon(j: &mut crate::jogo::Jogo, i: usize) {
    let f = &encontro(133, 170).unwrap().falas[i];
    let texto = f.texto.replace("{jogador}", &j.f.jogador);
    j.dizer(
        if f.ator == 255 {
            "Cidade Arquivo"
        } else {
            "Mojyamon"
        },
        &texto,
    );
}
fn recusar_gelo(j: &mut crate::jogo::Jogo, posto: usize) {
    j.pc.inverno = EventoGelo::Recibo { posto };
    j.dizer(
        "Mojyamon",
        "Sempre aceito trocas. Traga o que tiver quando quiser!",
    );
}
fn perguntar_gelo(j: &mut crate::jogo::Jogo, posto: usize, linha: usize) {
    let m = &dados().inverno.trocas[posto];
    let oferta = m.ofertas[linha];
    if crate::bolsa::quantidade(&j.f, oferta) == 0 {
        j.fala = format!("Você precisa de {}.", j.itens.nome(oferta));
        return;
    }
    j.pc.inverno = EventoGelo::Confirmar {
        posto,
        linha,
        sim: true,
    };
    j.fala = format!("Vai mesmo me dar {}?", j.itens.nome(oferta));
}
fn trocar_gelo(j: &mut crate::jogo::Jogo, posto: usize, i: usize) {
    use crate::bolsa::{mudar, quantidade, receber};
    let m = &dados().inverno.trocas[posto];
    let (oferta, premio) = (m.ofertas[i], m.premios[i]);
    if j.f.campanha.flags.contains(&m.partida) || j.f.campanha.local != Some(m.ator.area) {
        j.pc.inverno = EventoGelo::Fora;
        j.modo = crate::jogo::Modo::Atlas;
        return;
    }
    if quantidade(&j.f, oferta) < 1 {
        j.pc.inverno = EventoGelo::Trocas { posto, linha: i };
        j.fala = format!("Você precisa de {}.", j.itens.nome(oferta));
        return;
    }
    // SLUS 8010C648 credita antes do débito em 8010C664. O prêmio
    // precisa caber mesmo se a última oferta fosse liberar um espaço.
    j.pc.inverno = EventoGelo::Recibo { posto };
    let mut nova = j.f.clone();
    if !receber(&mut nova, premio, 1) || !mudar(&mut nova, oferta, -1) {
        j.dizer("Mojyamon", "Não há espaço na mochila para o prêmio.");
        return;
    }
    j.f = nova;
    let c = &mut j.f.campanha;
    c.marcar(m.primeira + i as u16);
    if c.trocas_feitas() == 9 {
        c.marcar(14);
    }
    let msg = format!("Obrigado! Você recebeu {}!", j.itens.nome(premio));
    j.dizer("Mojyamon", &msg);
}
// Chamar após montar o elenco do passeio. No anúncio só sai o irmão
// deste posto. Em FRZL14 o outro comerciante tem o mesmo ID de ator.
pub fn ocultar_mojyamon(j: &crate::jogo::Jogo, npcs: &mut Vec<Npc>) {
    if let EventoGelo::Anuncio { posto } = j.pc.inverno {
        let m = &dados().inverno.trocas[posto];
        if j.f.campanha.local == Some(m.ator.area) {
            npcs.retain(|n| n.id != m.ator.id || n.p != m.ator.p);
        }
    }
}
// FRZL14/5,6 e FRZL15/7. Cada par de posições indica o posto,
// não o ID do modelo compartilhado pelos dois irmãos na mesma praia.
pub(crate) fn gesto_mojyamon(c: &Campanha, p: Pe) -> Option<u8> {
    let m = dados().inverno.trocas.iter()
        .find(|m| c.local == Some(m.ator.area) && m.ator.p == p && !c.flag(m.partida))?;
    // DG.SCN 369186..369292, 370000..370106 e 373186..373292.
    // O primeiro 0056 começa em 29. Não há #28 no EMOJ.MMD.
    // No último teste, 80105324 troca o primeiro bit pelo segundo.
    // B e C bastam para o gesto 31, ainda que falte a primeira troca.
    if c.flag(m.primeira + 1) && c.flag(m.primeira + 2) {
        return Some(31);
    }
    let linhas = (0..3).filter(|i| c.flag(m.primeira + *i)).count();
    Some([0, 29, 30, 31][linhas])
}

// SLUS 801098EC, 801098FC, 80109928. Só a interação com a tabela
// usa esses sons. Um quadro sem entrada não emite o sinal de confirmação.
fn pulso_mojyamon(antes: EventoGelo, depois: EventoGelo, pediu_linha: bool) -> Option<u8> {
    use EventoGelo::*;
    match (antes, depois) {
        (Trocas { .. }, Confirmar { .. }) => Some(172),
        (Trocas { .. }, Recibo { .. }) => Some(173),
        (Trocas { .. }, Trocas { .. }) if antes == depois && pediu_linha => Some(174),
        _ if antes != depois => Some(1),
        _ => None,
    }
}

pub(crate) fn animar_mojyamon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    som: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK};
    use EventoGelo::*;
    let antes = j.pc.inverno;
    let Some(posto) = local_mojyamon(antes) else {
        return false;
    };
    let m = &dados().inverno.trocas[posto];
    if j.f.campanha.local != Some(m.ator.area) || j.f.campanha.flag(m.partida) {
        fechar_gelo(j);
        return true;
    }
    if let Some(q) = j.pc.saida_mojyamon {
        // 074A, 054A e 064A aguardam a chegada. Não consumir como
        // aceite do anúncio a tecla que coincidiu com o último ciclo.
        let fim = duracao_mojyamon(posto);
        let ate = (q + dt.max(0.) * 20.).min(fim);
        sons_mojyamon(posto, q, ate, &mut |slot| som.efeito(slot));
        if ate >= fim {
            j.pc.saida_mojyamon = None;
            j.pc.inverno = Anuncio { posto };
            fala_mojyamon(j, 7);
        } else {
            j.pc.saida_mojyamon = Some(ate);
        }
        return true;
    }
    if !matches!(antes, Anuncio { .. }) {
        let de = (j.pc.exibicao - dt).max(0.) * 20.;
        sons_posto_mojyamon(j, de, j.pc.exibicao * 20., &mut |slot| som.efeito(slot));
    }
    let (x, y) = (k.mouse.0 - PAINEL_GELO, k.mouse.1);
    let pediu_linha = k.nova(OK) || (k.nova(CLICK) && (228..1052).contains(&x)
        && (256..493).contains(&y));
    avancar_gelo(j, k);
    if let Some(slot) = pulso_mojyamon(antes, j.pc.inverno, pediu_linha) {
        som.efeito(slot);
    }
    true
}
fn fechar_gelo(j: &mut crate::jogo::Jogo) {
    j.pc.saida_mojyamon = None;
    j.pc.inverno = EventoGelo::Fora;
    j.modo = crate::jogo::Modo::Atlas;
}
// As coordenadas de desenho e clique usam o mesmo deslocamento.
const PAINEL_GELO: i32 = -168;
const RESPOSTAS_GELO: [(i32, bool); 2] = [(724, true), (898, false)];
pub fn avancar_gelo(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::{BAIXO, CIMA, CLICK, COMPARAR, DIR, ESQ, OK, VOLTAR};
    use EventoGelo::*;
    if j.pc.saida_mojyamon.is_some() {
        return true;
    }
    let avanca = k.nova(OK | CLICK | VOLTAR | COMPARAR);
    let x = k.mouse.0 - PAINEL_GELO;
    let y = k.mouse.1;
    match j.pc.inverno {
        Saudacao { posto } if avanca => {
            j.pc.inverno = Colecionador { posto };
            j.dizer(
                "Mojyamon",
                "Sou colecionador. Se tiver algo que eu quero, podemos trocar.",
            );
            return true;
        }
        Colecionador { posto } if avanca => {
            j.pc.inverno = Trocas { posto, linha: 0 };
            j.dizer("Mojyamon", "O que vai me dar?");
            return true;
        }
        Confirmar { posto, linha, sim } => {
            let resposta = if k.nova(VOLTAR | COMPARAR) {
                Some(false)
            } else if k.nova(ESQ | DIR | CIMA | BAIXO) {
                j.pc.inverno = Confirmar {
                    posto,
                    linha,
                    sim: !sim,
                };
                None
            } else if k.nova(OK) {
                Some(sim)
            } else if k.nova(CLICK) && (534..586).contains(&y) {
                RESPOSTAS_GELO
                    .iter()
                    .find(|&&(u, _)| (u..u + 154).contains(&x))
                    .map(|&(_, v)| v)
            } else {
                None
            };
            match resposta {
                Some(true) => trocar_gelo(j, posto, linha),
                Some(false) => recusar_gelo(j, posto),
                None => {}
            }
            return true;
        }
        // SLUS 80115888: sucesso, falta de espaço e recusa passam pelo
        // estado 2 (8010C580), que fecha a lista e devolve o controle ao SCN.
        Recibo { posto } if avanca => {
            let c = &j.f.campanha;
            if c.trocas_feitas() == 9 && !c.recrutou(52) {
                j.pc.inverno = Despedida {
                    posto,
                    segunda: false,
                };
                fala_mojyamon(j, 5);
            } else {
                fechar_gelo(j);
            }
            return true;
        }
        Despedida { posto, segunda } if avanca => {
            if segunda {
                j.pc.saida_mojyamon = Some(0.);
            } else {
                j.pc.inverno = Despedida {
                    posto,
                    segunda: true,
                };
                fala_mojyamon(j, 6);
            }
            return true;
        }
        Anuncio { posto } if avanca => {
            // DG.SCN 369722 e 370536: só depois do anúncio, sem reenfileirar falas.
            let c = &mut j.f.campanha;
            let m = &dados().inverno.trocas[posto];
            if c.local == Some(m.ator.area) && c.trocas_feitas() == 9 && c.marcar(252) {
                c.marcar(m.partida);
            }
            fechar_gelo(j);
            return true;
        }
        _ => {}
    }
    if let Trocas { posto, linha } = j.pc.inverno {
        if k.nova(VOLTAR | COMPARAR) {
            recusar_gelo(j, posto);
        } else if k.nova(ESQ | CIMA | DIR | BAIXO) {
            let linha = (linha + if k.nova(ESQ | CIMA) { 2 } else { 1 }) % 3;
            j.pc.inverno = Trocas { posto, linha };
            j.fala = "O que vai me dar?".into();
        } else if k.nova(OK) {
            perguntar_gelo(j, posto, linha)
        } else if k.nova(CLICK) && (228..1052).contains(&x) && (256..493).contains(&y) {
            let l = ((y - 256) / 79) as usize;
            if linha == l {
                perguntar_gelo(j, posto, l)
            } else {
                j.pc.inverno = Trocas { posto, linha: l };
                j.fala = "O que vai me dar?".into();
            }
        } else if k.nova(CLICK) && (910..1052).contains(&x) && (540..590).contains(&y) {
            recusar_gelo(j, posto);
        }
        return true;
    }
    // O atalho da interface não avança a fala na rotina de conversa.
    if matches!(j.pc.inverno, Estatua | Segredo | Despertar | Iluminacao)
        && !k.nova(OK | CLICK | VOLTAR)
    {
        return false;
    }
    if j.pc.inverno == Fora || !k.nova(OK | CLICK | VOLTAR | COMPARAR) || j.f.campanha.mais_falas()
    {
        return false;
    }
    let c = &mut j.f.campanha;
    match std::mem::take(&mut j.pc.inverno) {
        Estatua => {
            c.marcar(324);
        }
        Segredo => {
            c.marcar(323);
        }
        Iluminacao => {
            c.marcar(322);
        }
        Despertar => {
            c.marcar(220);
        }
        _ => {}
    }
    false
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum FaseSantuario {
    Fora,
    Luz,
    Escuro,
    Pedestal,
    Angemon,
    Anuncio,
}
pub fn fase_santuario(j: &crate::jogo::Jogo) -> FaseSantuario {
    use FaseSantuario::*;
    if j.pc.angemon.is_some() {
        return Angemon;
    }
    let restam = j.f.campanha.falas.len();
    match j.pc.inverno {
        // ICSA06 DG.SCN 279122–279156. A quinta fala ocorre no escuro.
        EventoGelo::Iluminacao if restam > 0 => Luz,
        EventoGelo::Iluminacao => Escuro,
        // ICSA01/5. A cena começa no pedestal vazio e o ator entra após a segunda fala.
        EventoGelo::Despertar if restam >= 12 => Pedestal,
        EventoGelo::Despertar if restam > 0 => Angemon,
        EventoGelo::Despertar => Anuncio,
        _ => Fora,
    }
}
#[derive(Debug, Clone, Copy)]
pub struct MovimentoAngemon {
    pub clipe: u8,
    pub ciclo: f32,
}
// DG.SCN ICSA01/5. Ninguém pode adiantar o anúncio durante a corrida.
// A fila de texto só avança após o último ciclo, mesmo se X for mantido.
pub fn animar_angemon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    if j.pc.inverno != EventoGelo::Despertar {
        return false;
    }
    if let Some(mut cena) = j.pc.angemon {
        let antes = cena.ciclo;
        let fim = if cena.clipe == 28 { 60. } else { 96. };
        cena.ciclo = (antes + dt.max(0.) * 20.).min(fim);
        for (q, efeito) in sons_angemon(cena.clipe) {
            if cena.ciclo + 0.0002 >= q && antes + 0.0002 < q {
                s.efeito(efeito);
            }
        }
        if cena.ciclo + 0.0002 >= fim {
            j.pc.angemon = None;
            if cena.clipe == 4 {
                s.efeito(12); // DG.SCN 269866, banco 8, efeito 11
            }
            crate::original::continuacao(j);
        } else {
            j.pc.angemon = Some(cena);
        }
        return true;
    }
    if !k.nova(OK | CLICK | VOLTAR) {
        return false;
    }
    let clipe = match j.f.campanha.falas.len() {
        12 => 28,
        1 => 4,
        _ => return false,
    };

    if clipe == 28 {
        s.efeito(11); // DG.SCN 268890, banco 8, efeito 10
    }
    j.pc.angemon = Some(MovimentoAngemon { clipe, ciclo: 0. });
    true
}
fn sons_angemon(clipe: u8) -> impl Iterator<Item = (f32, u8)> {
    // Eventos sonoros de EANG, quadros contados desde zero.
    let pouso = [(8., 9), (24., 9), (42., 9), (55., 10)];
    let corrida = [
        3., 11., 19., 23., 31., 39., 43., 51., 59., 63., 71., 79., 87., 95.,
    ];
    pouso.into_iter().filter(move |_| clipe == 28).chain(
        corrida
            .into_iter()
            .filter(move |_| clipe == 4)
            .map(|q| (q, 10)),
    )
}
// Projeção da raiz do EANG em ICSA01. A ordem de corrida é reiterada
// aos 20, 40 e 60 ciclos. Chegada estimada na célula (50,76) no ciclo 96.
pub fn trajeto_angemon(q: f32) -> (f32, f32) {
    let pontos = [
        (418.4, 140.1),
        (405.4, 148.),
        (387.1, 157.2),
        (371.1, 167.1),
        (348.6, 178.8),
        (328.1, 191.3),
        (299.5, 206.6),
        (273., 227.),
        (235., 243.7),
        (195.2, 270.9),
        (161.6, 288.4),
    ];
    let q = q.clamp(0., 96.);
    let i = (q / 10.) as usize;
    let t = (q - i as f32 * 10.) / if i == 9 { 6. } else { 10. };
    let ((x, y), (u, v)) = (pontos[i], pontos[i + 1]);
    (x + (u - x) * t, y + (v - y) * t)
}
pub fn feixe(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera, tempo: f32) {
    let (x, y) = cam.tela((205., 365.));
    if x < -135. || x > 1415. || y < 0. || y > 1150. {
        return;
    }
    let (u, v) = (x as i32, y as i32);
    let z = cam.zoom;
    for i in (1..=12).rev() {
        let r = (i as f32 * z * 1.65).round() as i32;
        t.caixa(
            u - r,
            0,
            r * 2,
            v,
            r.min(v / 2),
            0xc8ffff,
            if i < 4 { 96 } else { 23 },
        );
    }
    for i in 0..30 {
        let a = i as f32 * 2.39996;
        let k = (i as f32 * 0.37 + tempo * 0.41).fract();
        let x = u + ((a + tempo).sin() * z * (8. + (i % 15) as f32)) as i32;
        let y = v - (z * 120. * k) as i32;
        let alpha = ((1. - k) * 256.) as u32;
        t.caixa(x - 1, y - 5, 2, 10, 1, 0xffffff, alpha);
        t.caixa(x - 4, y - 1, 8, 2, 1, 0xffffff, alpha)
    }
}
pub fn feira_de_gelo(t: &mut crate::tela::Tela, j: &crate::jogo::Jogo) -> bool {
    use crate::tela::*;
    let (posto, linha, confirmar) = match j.pc.inverno {
        EventoGelo::Trocas { posto, linha } => (posto, linha, None),
        EventoGelo::Confirmar { posto, linha, sim } => (posto, linha, Some(sim)),
        _ => return false,
    };
    let dx = PAINEL_GELO;
    let m = &dados().inverno.trocas[posto];
    let c = &j.f.campanha;
    t.caixa(0, 0, 1280, 720, 0, INK, 80);
    t.painel(dx + 198, 114, 884, 492);
    t.texto(dx + 239, 165, "Trocas de Mojyamon", 31, WHITE);
    t.centro(
        dx + 932,
        165,
        &format!("{} / 9 trocas únicas", c.trocas_feitas()),
        19,
        MINT,
    );
    t.texto(dx + 297, 224, "ENTREGAR", 16, LIGHT);
    t.texto(dx + 732, 224, "RECEBER", 16, LIGHT);
    for i in 0..3 {
        let y = 290 + i as i32 * 79;
        let (a, b) = (m.ofertas[i], m.premios[i]);
        let q = crate::bolsa::quantidade(&j.f, a);
        if i == linha {
            t.caixa(dx + 228, y - 35, 824, 70, 16, SUN, 256)
        }
        t.caixa(
            dx + 231,
            y - 32,
            818,
            64,
            14,
            if i == linha { 0x1c4e5a } else { NAVY },
            256,
        );
        for (x, item) in [(266, a), (699, b)] {
            crate::bolsa::icone(t, dx + x, y, item, 22);
            t.texto(dx + x + 32, y, j.itens.nome(item), 19, WHITE);
        }
        t.centro(
            dx + 555,
            y,
            &format!("×{q}"),
            18,
            if q > 0 { MINT } else { 0xff907b },
        );
        // A fonte do jogo não contém glifos de seta.
        t.caixa(dx + 614, y - 2, 22, 4, 2, SUN, 256);
        for n in 0..=7 {
            for d in [-1, 1] {
                t.caixa(dx + 633 - n, y - 2 + d * n, 4, 4, 2, SUN, 256)
            }
        }
        if c.flags.contains(&(m.primeira + i as u16)) {
            t.centro(dx + 1006, y, "Feita", 16, MINT)
        }
    }
    if let Some(sim) = confirmar {
        t.texto(dx + 240, 532, &j.fala, 19, WHITE);
        t.texto(
            dx + 240,
            572,
            "Setas   Escolher      X   Confirmar      C   Cancelar",
            16,
            LIGHT,
        );
        for (x, valor) in RESPOSTAS_GELO {
            let ativo = valor == sim;
            t.caixa(
                dx + x,
                534,
                154,
                52,
                13,
                if ativo { SUN } else { NAVY },
                256,
            );
            t.centro(
                dx + x + 77,
                560,
                if valor { "Sim" } else { "Não" },
                21,
                if ativo { INK } else { LIGHT },
            );
        }
        return true;
    }
    t.texto(dx + 240, 522, &j.fala, 19, WHITE);
    for (x, d) in [(246, -1), (267, 1)] {
        t.caixa(dx + x - 1, 558, 3, 15, 1, LIGHT, 256);
        for n in 0..=5 {
            for a in [-1, 1] {
                t.caixa(dx + x - 1 + a * n, 564 + d * (7 - n), 3, 3, 1, LIGHT, 256);
            }
        }
    }
    t.texto(dx + 286, 565, "Escolher", 17, LIGHT);
    t.texto(dx + 724, 565, "X    Trocar", 18, SUN);
    t.texto(dx + 928, 565, "C    Sair", 18, LIGHT);
    true
}

#[cfg(test)]
mod testes_mojyamon {
    use super::EventoGelo::*;
    use super::*;
    use crate::bolsa::{mudar, quantidade, receber};
    use crate::janela::{Teclas, CLICK, DIR, OK, VOLTAR};
    use crate::jogo::{Jogo, Modo};

    fn partida() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.comida = 0;
        j.f.bolsa = crate::bolsa::vazia();
        j.f.ordem_itens.clear();
        j.f.campanha.entrar(133);
        j
    }
    fn tecla(j: &mut Jogo, novas: u32) {
        assert!(avancar_gelo(
            j,
            Teclas {
                novas,
                ..Default::default()
            }
        ));
    }
    fn clique(j: &mut Jogo, x: i32, y: i32) {
        assert!(avancar_gelo(
            j,
            Teclas {
                novas: CLICK,
                mouse: (x, y),
                ..Default::default()
            }
        ));
    }
    fn tabela(j: &mut Jogo) {
        assert!(oferecer_gelo(j, 1));
        tecla(j, OK);
        tecla(j, OK);
        assert_eq!(j.pc.inverno, Trocas { posto: 1, linha: 0 });
    }

    #[test]
    fn falta_de_oferta_e_tres_formas_de_recusar_sem_debito() {
        let mut j = partida();
        assert!(receber(&mut j.f, 38, 1));
        tabela(&mut j);
        tecla(&mut j, OK);
        assert_eq!(j.pc.inverno, Trocas { posto: 1, linha: 0 });
        assert!(j.fala.contains(j.itens.nome(39)));
        tecla(&mut j, VOLTAR);
        tecla(&mut j, OK);
        assert!(receber(&mut j.f, 39, 1));
        let antes = serde_json::to_vec(&j.f).unwrap();
        for caminho in 0..3 {
            tabela(&mut j);
            clique(&mut j, 100, 290);
            assert_eq!(
                j.pc.inverno,
                Confirmar {
                    posto: 1,
                    linha: 0,
                    sim: true
                }
            );
            clique(&mut j, 1000, 560);
            assert_eq!(
                j.pc.inverno,
                Confirmar {
                    posto: 1,
                    linha: 0,
                    sim: true
                }
            );
            match caminho {
                0 => tecla(&mut j, VOLTAR),
                1 => {
                    tecla(&mut j, DIR);
                    tecla(&mut j, OK);
                }
                _ => clique(&mut j, 805, 560),
            }
            assert_eq!(j.pc.inverno, Recibo { posto: 1 });
            tecla(&mut j, OK);
            assert_eq!(j.modo, Modo::Atlas);
            assert_eq!(antes, serde_json::to_vec(&j.f).unwrap());
        }
    }

    #[test]
    fn premio_exige_espaco_antes_da_saida_da_carne_gigante() {
        let mut j = partida();
        for id in [39, 0, 1, 2, 3, 4, 5, 6, 7, 8] {
            assert!(receber(&mut j.f, id, 1));
        }
        assert!(!crate::bolsa::cabe_uma(&j.f, 22));
        let antes = serde_json::to_vec(&j.f).unwrap();
        tabela(&mut j);
        tecla(&mut j, OK);
        tecla(&mut j, OK);
        assert!(j.fala.contains("espaço"));
        assert_eq!(antes, serde_json::to_vec(&j.f).unwrap());
        tecla(&mut j, OK);

        // A nova pilha entra no lugar de 8, sem ocupar o lugar de 39.
        assert!(mudar(&mut j.f, 8, -1));
        tabela(&mut j);
        tecla(&mut j, OK);
        clique(&mut j, 624, 560);
        assert_eq!(quantidade(&j.f, 39), 0);
        assert_eq!(quantidade(&j.f, 22), 1);
        assert_eq!(j.f.ordem_itens[9], 22);
        assert!(j.f.campanha.flags.contains(&8));
        assert_eq!(j.f.campanha.trocas_feitas(), 1);
        tecla(&mut j, OK);

        // Com dez espaços usados, uma pilha existente ainda aceita outra unidade.
        assert!(receber(&mut j.f, 39, 1));
        tabela(&mut j);
        tecla(&mut j, OK);
        tecla(&mut j, OK);
        assert_eq!(quantidade(&j.f, 22), 2);
        assert_eq!(j.f.campanha.trocas_feitas(), 1);
        assert_eq!(j.f.campanha.prosperidade(), 0);
    }

    #[test]
    fn mojyamon_gestos_por_ordem_de_entrega_nos_tres_postos() {
        // Tabelas em DG.SCN 369186, 370000 e 373186. A primeira
        // entrega é o bit alto e a terceira é o baixo.
        for m in &dados().inverno.trocas {
            for (bits, gesto) in [0, 29, 29, 31, 29, 30, 30, 31].into_iter().enumerate() {
                let mut c = Campanha::default();
                c.entrar(m.ator.area);
                for i in 0..3 {
                    if bits & (4 >> i) != 0 {
                        c.marcar(m.primeira + i);
                    }
                }
                assert_eq!(gesto_mojyamon(&c, m.ator.p), Some(gesto));
                assert_eq!(c.trocas_feitas(), bits.count_ones() as usize);
                assert!(!c.flag(14) && !c.flag(252));
            }
        }
    }

    #[test]
    fn mojya_repetir_as_35_entregas_de_etemon_preserva_o_progresso_anterior() {
        let mut j=partida();
        // O item 39 já foi dado no leste. O posto do oeste não compartilha o gesto.
        assert!(receber(&mut j.f,39,1));
        tabela(&mut j);
        for _ in 0..3 { tecla(&mut j, OK); }
        assert_eq!(quantidade(&j.f,22),1);
        assert!(receber(&mut j.f,1,35));
        let postos=&dados().inverno.trocas;
        assert_eq!(gesto_mojyamon(&j.f.campanha,postos[1].ator.p),Some(29));
        assert_eq!(gesto_mojyamon(&j.f.campanha,postos[2].ator.p),Some(0));
        for i in 1..=35 {
            assert!(oferecer_gelo(&mut j, 2));
            for t in [OK,OK,crate::janela::BAIXO,OK,OK,OK] {tecla(&mut j,t);}
            assert_eq!(j.modo,Modo::Atlas);
            assert_eq!(j.pc.saida_mojyamon,None);
            assert_eq!(quantidade(&j.f,1),35-i);
            assert_eq!(quantidade(&j.f,20),i);
            assert_eq!(j.f.campanha.trocas_feitas(),2);
            assert!(j.f.campanha.flag(8) && j.f.campanha.flag(12));
            assert!(!j.f.campanha.flag(14) && !j.f.campanha.flag(252));
        }
        let bytes=serde_json::to_vec(&j.f).unwrap();
        j.f=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(quantidade(&j.f,20),35);
        assert_eq!(quantidade(&j.f,22),1);
        assert_eq!(j.f.campanha.trocas_feitas(),2);
        assert_eq!(gesto_mojyamon(&j.f.campanha,postos[2].ator.p),Some(29));
        assert!(receber(&mut j.f,9,1));
        assert!(receber(&mut j.f,62,1));
        for (i, item, recompensa, anim) in [(0,9,19,30),(2,62,21,31)] {
            assert!(oferecer_gelo(&mut j,2));
            trocar_gelo(&mut j,2,i);
            assert_eq!(quantidade(&j.f,item),0);
            assert_eq!(quantidade(&j.f,recompensa),1);
            tecla(&mut j,OK);
            assert_eq!(gesto_mojyamon(&j.f.campanha,postos[2].ator.p),Some(anim));
            assert_eq!(gesto_mojyamon(&j.f.campanha,postos[1].ator.p),Some(29));
        }
        assert_eq!(j.f.campanha.trocas_feitas(),4);
        assert_eq!(j.f.campanha.prosperidade(),0);
    }

    #[test]
    fn mojya_entrada_sul_usa_o_comerciante_e_nao_o_resgate_por_frio() {
        let mut j=partida();
        j.f.campanha.entrar(134);
        assert!(!cena_gelo(&mut j,134,51,true));
        assert_eq!(j.pc.inverno, Fora);
        let mut ns=Vec::new();
        j.f.campanha.elenco_gelo(134, &mut ns);
        let n=ns.into_iter().find(|n| n.id==170).unwrap();
        assert!(falar_gelo(&mut j,134,n));
        assert_eq!(j.pc.inverno, Saudacao{posto:0});
        assert!(j.fala.contains("Oi, sou Mojyamon"));
        tecla(&mut j,OK);
        tecla(&mut j,OK);
        assert_eq!(j.pc.inverno,Trocas{posto:0,linha:0});
        assert_eq!(pulso_mojyamon(j.pc.inverno,j.pc.inverno,false),None);
        assert_eq!(pulso_mojyamon(j.pc.inverno,j.pc.inverno,true),Some(174));
        assert_eq!(pulso_mojyamon(j.pc.inverno,Recibo{posto:0},false),Some(173));
        assert_eq!(pulso_mojyamon(j.pc.inverno,Confirmar{posto:0,linha:0,sim:true},true),Some(172));
    }

    #[test]
    fn anuncio_no_leste_preserva_o_oeste_e_adia_os_dois_pontos() {
        let mut j = partida();
        for id in [5, 6, 7, 9, 10, 11, 12, 13] {
            j.f.campanha.marcar(id);
        }
        assert!(receber(&mut j.f, 39, 1));
        tabela(&mut j);
        tecla(&mut j, OK);
        tecla(&mut j, OK);
        assert!(j.f.campanha.flags.contains(&14));
        let mut npcs = Vec::new();
        j.f.campanha.elenco_gelo(133, &mut npcs);
        for _ in 0..3 {
            ocultar_mojyamon(&j, &mut npcs);
            assert_eq!(npcs.len(), 2);
            tecla(&mut j, OK);
        }
        assert_eq!(j.pc.saida_mojyamon, Some(0.));
        let mut som = crate::som::Som::silencioso();
        assert!(animar_mojyamon(&mut j, Teclas::default(), 3., &mut som));
        assert_eq!(j.pc.inverno, Anuncio { posto: 1 });
        ocultar_mojyamon(&j, &mut npcs);
        assert_eq!(npcs.len(), 1);
        assert_eq!(npcs[0].p, dados().inverno.trocas[2].ator.p);
        assert_eq!(j.f.campanha.prosperidade(), 0);
        assert!(!j.f.campanha.flags.contains(&108));
        tecla(&mut j, OK);
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.f.campanha.prosperidade(), 2);
        assert!(j.f.campanha.flags.contains(&108));
        assert!(j.f.campanha.flags.contains(&252));
        assert!(!oferecer_gelo(&mut j, 1));
        assert!(oferecer_gelo(&mut j, 2));
    }
}
