// ROOM13 e ROOM19 compartilham a programação e as duas escadarias.
// As listas da cidade vêm de DG.SCN e o calendário de SLUS_010.32.
#[derive(Deserialize)]
struct Agenda {
    calendario: [Vec<usize>; 30],
    copas: [Copa; 22],
    fichas: Vec<Candidato>,
    ultimates: Vec<u32>,
    substituicoes: [[u32; 2]; 3],
}
#[derive(Deserialize)]
struct Copa {
    id: usize,
    nome: String,
    letra: String,
    base: i32,
    requisitos: [u8; 3],
    permitidos: Vec<u32>,
    penalizados: Vec<u32>,
    participantes: Vec<u32>,
}
#[derive(Deserialize)]
struct Premio {
    campeao: [i32; 3],
    vice: [i32; 3],
    outros: [i32; 3],
    #[serde(default)]
    sorteio: Vec<u8>,
}
fn agenda() -> &'static Agenda {
    static D: std::sync::OnceLock<Agenda> = std::sync::OnceLock::new();
    D.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/arena.json"))
            .expect("Programação da arena")
    })
}
fn premios() -> &'static [Premio; 22] {
    static P: std::sync::OnceLock<[Premio; 22]> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/premios-arena.json"))
            .expect("Prêmios da arena")
    })
}
fn ficha_copa(cidade: Option<usize>, especie: u32) -> &'static Candidato {
    if cidade.is_none() {
        return dados(especie);
    }
    agenda()
        .fichas
        .iter()
        .find(|f| f.id == especie)
        .expect("Inscrito sem ficha")
}
fn nomedacopa(id: usize) -> &'static str {
    [
        "Grau D",
        "Grau C",
        "Grau B",
        "Grau A",
        "Grau S",
        "Grau R",
        "Copa Versão 1",
        "Copa Versão 2",
        "Copa Versão 3",
        "Copa Versão 4",
        "Copa Versão 0",
        "Copa do Fogo",
        "Copa de Luta",
        "Copa do Trovão",
        "Copa do Gelo",
        "Copa da Natureza",
        "Copa do Metal",
        "Copa da Sujeira",
        "Copa dos Dinossauros",
        "Copa das Asas",
        "Copa dos Animais",
        "Copa Humanoide",
    ][id]
}
impl Copa {
    fn aberta(&self, c: &Campanha) -> bool {
        let [min, especial, regra] = self.requisitos;
        let ativo = |id: &&u32| c.flags.contains(&(200 + **id as u16));
        if min == 0 {
            return true;
        }
        if self.participantes.iter().filter(ativo).count() < min as usize {
            return false;
        }
        match regra {
            0 => true,
            1 => c.flags.contains(&18),
            2 => agenda().ultimates.iter().filter(ativo).count() >= especial as usize,
            teto => {
                self.participantes
                    .iter()
                    .take_while(|&&id| id <= teto as u32)
                    .filter(ativo)
                    .count()
                    >= especial as usize
            }
        }
    }
    fn aceita(&self, id: u32) -> bool {
        self.permitidos.contains(&id) || self.penalizados.contains(&id)
    }
    fn presentes(&self, c: &Campanha) -> Vec<u32> {
        self.participantes
            .iter()
            .copied()
            .filter(|id| c.flags.contains(&(200 + *id as u16)))
            .collect()
    }
    fn chave(&self, c: &mut Campanha, jogador: u32) -> Option<Chave> {
        if !self.aberta(c) || !self.aceita(jogador) {
            return None;
        }
        let mut grupo = self.presentes(c);
        if grupo.is_empty() {
            return None;
        }
        let mut lista = Vec::with_capacity(7);
        if grupo.len() > 7 {
            grupo.retain(|&id| id != jogador);
            for _ in 0..7 {
                lista.push(grupo.remove(sortear(c, grupo.len())))
            }
        } else {
            lista.extend_from_slice(&grupo);
            while lista.len() < 7 {
                lista.push(grupo[sortear(c, grupo.len())]);
            }
        }
        for id in &mut lista {
            if let Some([_, novo]) = agenda().substituicoes.iter().find(|v| v[0] == *id) {
                *id = *novo
            }
        }
        Some(Chave::montar(c, jogador, lista, Some(self.id)))
    }
}
impl Campanha {
    pub(crate) fn vitoria_arena(&mut self, area: usize, id: u32, p: (f32, f32), hora: u32) {
        if matches!(id,67..=69|71..=108|111) && crate::grupo::libera_arena(area, id, p) {
            // KODA01 evento 10. Na célula compartilhada, o script noturno
            // de Vermilimon marca a espécie 67 em vez de 88.
            let alvo =
                if area == 80 && id == 88 && p == (351.249, 494.467) && !(7..19).contains(&hora) {
                    67
                } else {
                    id
                };
            self.marcar(200 + alvo as u16);
        }
    }
}
fn premio_cidade(c: &mut Campanha, id: usize, vitorias: usize) -> (i32, u8) {
    let p = &premios()[id];
    let [bits, item, n] = match vitorias {
        3 => {
            c.marcar(15 + id as u16);
            if c.nivel < 10 && (2..=4).contains(&id) && sortear(c, 100) < (id - 1) * 10 {
                c.nivel += 1;
                c.falas.push_back((
                    178,
                    format!("Seu nível de treinador subiu para {}!", c.nivel),
                ));
            }
            p.campeao
        }
        2 => p.vice,
        _ => p.outros,
    };
    let item = if vitorias == 3 && !p.sorteio.is_empty() {
        p.sorteio[sortear(c, p.sorteio.len())]
    } else {
        item as u8
    };
    c.lote_arena = Some(n as u8);
    (bits, item)
}
// DG.SCN 204/51, verificado também ao vencer a Copa dos Besouros.
fn medalhas(c: &mut Campanha) {
    let todos = |a, b| (a..=b).all(|i| c.flags.contains(&i));
    for (i, (nome, ok)) in [
        ("Graus", todos(15, 19)),
        ("Versões", todos(21, 25)),
        ("Elementos", todos(26, 32)),
        ("Espécies", todos(33, 36)),
        ("100 títulos", c.torneios[0] >= 100),
    ]
    .into_iter()
    .enumerate()
    {
        if ok && c.marcar(364 + i as u16) {
            c.falas
                .push_back((255, format!("Parabéns! Você ganhou a medalha {nome}.")))
        }
    }
}
fn local_cidade(j: &Jogo) -> bool {
    matches!(j.pc.copa, Some(Cidade(_)))
        || j.f.campanha.lote_arena.is_some()
        || j.f.campanha.inscricao.is_some_and(|i| i.cidade.is_some())
}
fn recepcionista(j: &Jogo) -> &'static str {
    if local_cidade(j) {
        "Greymon"
    } else {
        "Tentomon"
    }
}
pub fn titulo(j: &Jogo) -> &'static str {
    match &j.pc.copa {
        Some(Chaves(c) | Disputa(c) | Podio(c, _, _)) => {
            c.cidade.map(nomedacopa).unwrap_or("Copa dos Besouros")
        }
        _ if local_cidade(j) => "Arena da Cidade",
        _ => "Copa dos Besouros",
    }
}
pub(super) fn povoar(area: usize, ns: &mut Vec<super::Npc>) {
    if !matches!(area, 208 | 223) {
        return;
    }
    for (id, p, ang) in [
        (178, (412.208, 150.804), -0.52041),
        (131, (478.479, 531.874), -1.86342),
        (179, (82.498, 335.493), 1.76693),
    ] {
        if id == 178 || area == 223 {
            ns.retain(|n| n.id != id);
            super::Posicao { area, id, p, ang }.inserir(ns, false, None)
        }
    }
}
pub fn dica(area: usize, k: u8) -> Option<&'static str> {
    match (area, k) {
        (208 | 223, 81) => Some("X    Torneios com Greymon"),
        (208 | 223, 82) => Some("X    Informações da arena"),
        (208 | 223, 54) => Some("X    Entrar no torneio"),
        (208 | 223, 53) => Some("X    Arquibancada"),
        (223, 83) => Some("X    Consultar Airdramon"),
        (223, 84) => Some("X    Conversar com MetalGreymon"),
        _ => None,
    }
}
fn falar(j: &mut Jogo, id: u32, textos: &[&str]) {
    for texto in textos {
        j.f.campanha.falas.push_back((id, (*texto).into()));
    }
    crate::original::continuacao(j);
}
fn bar(j: &mut Jogo, k: u8) {
    if k == 84 {
        let apelido = [
            "Invencível",
            "Lenda viva",
            "O Grande",
            "Pacificador",
            "Campeão",
            "Valente",
            "Descolado",
            "Poderoso",
            "Augustas",
            "Mestre das Estratégias",
        ][sortear(&mut j.f.campanha, 10)];
        falar(
            j,
            179,
            &[
                "{parceiro}, você salvou o mundo. Deixe eu pensar num apelido à altura...",
                "Vamos ver...",
                &format!("Que tal {apelido} {{parceiro}}?"),
            ],
        );
    } else if j.f.campanha.marcar(93) {
        falar(
            j,
            131,
            &[
                "Já me recuperei e quero trabalhar. Obrigado por cuidar de mim!",
                "Consigo prever o futuro de qualquer criatura. É isso que vou fazer.",
                "Se quiser uma previsão, volte aqui. É de graça!",
            ],
        );
    } else {
        let c = &mut j.f.campanha;
        let n = match sortear(c, 12) {
            0 => 0,
            1..=3 => 1,
            4..=8 => 2,
            9..=10 => 3,
            _ => 4,
        };
        let sortes = [
            "A sorte está do seu lado!",
            "As coisas vão muito bem.",
            "Sua sorte está na média.",
            "Hoje a sorte anda fraca.",
            "Os sinais de hoje pedem cuidado.",
        ];
        let frases = [
            "Tudo que você fizer vai dar certo.",
            "Vai surgir uma ótima oportunidade.",
            "Algo inesquecível pode acontecer.",
            "Você pode encontrar algo inesperado.",
            "Sua pergunta terá resposta.",
            "Sua carteira vai engordar.",
            "Seus amigos podem trazer boas notícias.",
            "Que tal mudar de ares?",
            "Experimente um lugar diferente.",
            "Você pode ter um sonho interessante.",
            "Evite gastar muito.",
            "Talvez seu segredo venha à tona.",
            "Convém dormir cedo.",
            "Cuide dos seus pertences.",
            "Um amigo pode descontar a frustração em você.",
            "Cuidado com uma sequência de desastres.",
            "Você pode encontrar alguém de quem não gosta.",
            "Há risco de uma grande perda.",
        ];
        let (inicio, tam) = [(0, 3), (3, 4), (7, 4), (11, 4), (15, 3)][n];
        let dica = frases[inicio + sortear(c, tam)];
        let cor = [
            "vermelho", "branco", "azul", "preto", "verde", "cinza", "marrom", "amarelo", "roxo",
            "dourado",
        ][sortear(c, 10)];
        let afinidade = [
            "Vocês formam uma dupla perfeita!",
            "Combinam muito bem.",
            "Estão se entendendo.",
            "Mais ou menos.",
            "Até que combinam.",
        ][sortear(c, 5)];
        falar(
            j,
            131,
            &[
                "Quer saber seu futuro? Deixe-me ver...",
                "Hmm... Ah! Vamos começar.",
                sortes[n],
                dica,
                &format!("Sua cor da sorte é {cor}."),
                &format!("E quanto a você e {{parceiro}}... {afinidade}"),
            ],
        );
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PaginaArena {
    Convite(usize),
    Regras,
    Informacoes(usize),
    Agenda(usize, usize),
    Ficha(usize, usize, usize),
    Cancelar(usize),
}
use PaginaArena as Pag;
fn iniciar_arena(j: &mut Jogo) {
    let Some(ins) = j.f.campanha.inscricao else {
        return j.dizer(
            "Greymon",
            "Você ainda não se inscreveu. Passe no balcão primeiro!",
        );
    };
    let Some(id) = ins.cidade else {
        return j.dizer(
            "Greymon",
            "Sua inscrição é para a Copa dos Besouros. O coliseu fica do outro lado do lago.",
        );
    };
    if j.f.dia < ins.dia {
        return j.dizer("Greymon", "Seu torneio é amanhã. Volte a partir das 10h.");
    }
    if j.f.minutos < 600. {
        return j.dizer("Greymon", "Ainda é cedo. A entrada abre às 10h.");
    }
    let c = &mut j.f.campanha;
    let Some(mut chave) = agenda().copas[id].chave(c, j.f.amigo) else {
        return j.dizer("Greymon", "Faltam participantes para esse torneio.");
    };
    if c.flags.contains(&40) && c.nivel > 0 && sortear(c, 100) < 30 {
        c.nivel -= 1;
        c.falas.push_back((
            178,
            "Seu nível de treinador caiu por disputar um grau baixo demais.".into(),
        ));
    }
    chave.dia = dia_do_ano(j);
    mostrar(j, Chaves(chave));
}
pub fn cidade(j: &mut Jogo, k: u8) {
    if !j.f.original || j.pc.copa.is_some() {
        return;
    }
    calendario(j);
    j.pc.resposta = None;
    match k {
        53 => j.dizer("Greymon", "Ei! Esses lugares são para nossos convidados."),
        54 => iniciar_arena(j),
        82 => mostrar(j, Cidade(Pag::Informacoes(0))),
        83 | 84 => bar(j, k),
        81 => {
            if j.f.campanha.lote_arena.is_some() {
                return entregar(j);
            }
            if j.f.campanha.premio_copa.is_some() {
                return j.dizer(
                    "Greymon",
                    "Retire seu prêmio com Tentomon antes de entrar em outro torneio.",
                );
            }
            if j.f.campanha.marcar(91) {
                return falar(j,178,&["{jogador}, {parceiro}, vocês vieram! Vejam só a arena da Cidade Arquivo!","Logo estará cheia de lutadores e de fãs. Quero ver vocês animando a torcida!","Os vencedores recebem dinheiro e prêmios. Vale a pena tentar.","A máquina perto da saída tem mais informações sobre os torneios."]);
            }
            if j.f.campanha.inscricao.is_some() {
                mostrar(j, Cidade(Pag::Cancelar(0)))
            } else {
                mostrar(j, Cidade(Pag::Convite(0)))
            }
        }
        _ => {}
    }
}
fn dia_agenda(j: &Jogo, d: usize) -> usize {
    (dia_do_ano(j) as usize - 1 + d) % 30
}
fn eventos_dia(j: &Jogo, d: usize) -> Vec<usize> {
    agenda().calendario[dia_agenda(j, d)]
        .iter()
        .copied()
        .filter(|&i| agenda().copas[i].aberta(&j.f.campanha))
        .collect()
}
fn motivo(j: &Jogo, d: usize, copa: &Copa) -> Option<&'static str> {
    if d > 1 {
        return Some("Inscrições a partir da véspera.");
    }
    if d == 0 && j.f.minutos >= 601. {
        return Some("Inscrições de hoje encerradas.");
    }
    if !copa.aceita(j.f.amigo) {
        return Some("Seu parceiro não pode participar.");
    }
    if copa.presentes(&j.f.campanha).is_empty() {
        return Some("Faltam adversários na cidade.");
    }
    None
}
fn navegar(j: &mut Jogo, k: Teclas, p: PaginaArena) {
    use Pag::*;
    let (x, y) = k.mouse;
    let click = k.nova(CLICK);
    let ok = k.nova(OK);
    let voltar = k.nova(VOLTAR | COMPARAR);
    let lista = |sel: usize, n: usize| {
        if click && (94..546).contains(&x) && (458..458 + 54 * n as i32).contains(&y) {
            (((y - 458) / 54) as usize, true)
        } else {
            (opcao(k, sel, n), ok)
        }
    };
    let proxima = match p {
        Convite(sel) => {
            if voltar {
                return sair(j);
            }
            let (sel, aceita) = lista(sel, 3);
            if !aceita {
                Convite(sel)
            } else {
                match sel {
                    0 => Agenda(0, 0),
                    1 => return sair(j),
                    _ => Regras,
                }
            }
        }
        Regras => {
            if ok || voltar || click {
                Convite(0)
            } else {
                p
            }
        }
        Informacoes(sel) => {
            if voltar {
                return sair(j);
            }
            if click && (108..422).contains(&x) && (226..436).contains(&y) {
                Informacoes(((y - 226) / 70) as usize)
            } else if ok {
                return sair(j);
            } else {
                Informacoes(opcao(k, sel, 3))
            }
        }
        Cancelar(sel) => {
            if voltar {
                return sair(j);
            }
            let (sel, aceita) = lista(sel, 2);
            if !aceita {
                Cancelar(sel)
            } else if sel == 1 {
                limpar(&mut j.f.campanha);
                return j.dizer("Greymon", "Tudo bem. Cancelei sua inscrição.");
            } else {
                return sair(j);
            }
        }
        Agenda(mut d, mut i) => {
            if voltar {
                return sair(j);
            }
            if k.nova(ESQ | DIR) {
                d = (d + if k.nova(ESQ) { 4 } else { 1 }) % 5;
                i = 0
            }
            if click && (88..1188).contains(&x) && (151..217).contains(&y) {
                d = ((x - 88) / 220) as usize;
                i = 0
            }
            let lista = eventos_dia(j, d);
            let n = lista.len();
            let linha = click && (88..678).contains(&x) && (244..244 + n as i32 * 58).contains(&y);
            if linha {
                i = ((y - 244) / 58) as usize;
            }
            if n != 0 {
                if k.nova(CIMA) {
                    i = (i + n - 1) % n
                }
                if k.nova(BAIXO) {
                    i = (i + 1) % n
                }
            }
            if n != 0 && (ok || linha || k.nova(MENU)) {
                Ficha(d, i, 0)
            } else {
                Agenda(d, i)
            }
        }
        Ficha(d, i, sel) => {
            let Some(&id) = eventos_dia(j, d).get(i) else {
                return mostrar(j, Cidade(Agenda(d, 0)));
            };
            let copa = &agenda().copas[id];
            if voltar || motivo(j, d, copa).is_some() && (ok || click) {
                Agenda(d, i)
            } else if motivo(j, d, copa).is_some() {
                p
            } else {
                let (sel, aceita) = lista(sel, 2);
                if !aceita {
                    Ficha(d, i, sel)
                } else if sel != 0 {
                    Agenda(d, i)
                } else {
                    let dia = j.f.dia + d as u32;
                    let c = &mut j.f.campanha;
                    limpar(c);
                    for flag in 37..=39 {
                        c.marcar(flag);
                    }
                    if copa.penalizados.contains(&j.f.amigo) {
                        c.marcar(40);
                    }
                    c.inscricao = Some(Inscricao {
                        dia,
                        parceiro: j.f.amigo,
                        cidade: Some(id),
                    });
                    return j.dizer("Greymon",&format!("Inscrição confirmada para {}! Use a escada da esquerda no dia {}, das 10h às 23h.",nomedacopa(id),(dia-1)%30+1));
                }
            }
        }
    };
    j.pc.copa = Some(Cidade(proxima));
}
include!("painel_arena.rs");
