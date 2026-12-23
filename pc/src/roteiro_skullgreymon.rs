// Mansão de Overdell, DG.SCN USA. Página é o índice do texto no evento,
// inclusive ramos alternativos. Os movimentos vêm de palco_skullgreymon.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaSkullGreymon {
    Entrada,
    Chave,
    Cripta,
    Geladeira,
    Jantar,
    Salao,
    BuscaSalao,
    BuscaCripta,
    Devimon,
    Tekkamon,
    Laboratorio,
    Cela,
    Resgate,
    Queda,
    Porta,
    Fechadura,
}
#[derive(Clone, Copy, Debug)]
pub struct MovimentoSkullGreymon {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}

#[derive(Default, Clone)]
struct VisitaSkullGreymon {
    fala: Option<(CenaSkullGreymon, u8)>,
    duelo: Option<(usize, u32)>,
    afastar: bool,
    procurou: bool,
    abriu_cela: bool,
    fechadura: Option<(usize, usize, u16)>,
}
impl Campanha {
    pub(crate) fn fala_skullgreymon(&self) -> Option<(CenaSkullGreymon, u8)> {
        self.skull.fala
    }

    // SAIB01/254. 007C 003E 0027 0D02, SLUS 80104EA0 e 800C103C:
    // o retângulo de tamanho 2 × 13 recebe colisão 128 até a vitória.
    pub(crate) fn grade_mansao(&self, grade: Option<Pe>) -> bool {
        !self.flag(345)
            && grade.is_some_and(|(x, y)| (62.0..64.0).contains(&x) && (39.0..52.0).contains(&y))
    }
    pub(crate) fn recebendo_chave(&self) -> Option<u8> {
        match self.skull.fala {
            Some((CenaSkullGreymon::Chave, 3)) => Some(119),
            Some((CenaSkullGreymon::Cripta, 13)) => Some(123),
            _ => None,
        }
    }
    fn vitoria_mansao(&mut self, area: usize, id: u32) -> Option<String> {
        if self.local != Some(area) || self.skull.duelo != Some((area, id)) {
            return None;
        }
        match (area, id) {
            (68, 90) if self.marcar(130) => {
                self.marcar(290);
                Some("Tekkamon derrotado.".into())
            }
            (221, 148) if self.flag(130) && self.marcar(345) => {
                Some("SkullGreymon derrotado.".into())
            }
            _ => None,
        }
    }
}

// Diálogos com vários trechos consecutivos de um mesmo interlocutor
// conservam o autor até o próximo comando 1B.
fn texto_skullgreymon(cena: CenaSkullGreymon, i: u8) -> (u32, &'static str) {
    use CenaSkullGreymon::*;
    let falas:&[(u32,&str)]=match cena {
        Entrada=>&[(0,"Que mansão enorme!"),(0,"Tem alguém em casa?"),(0,"Não tem ninguém ou não conseguem me ouvir."),(0,"Vamos explorar!")],
        Chave=>&[(0,"Ah!"),(0,"Achei uma chave. Talvez abra algumas daquelas portas."),(255,"Peguei a chave da mansão!"),(0,"Preciso abrir espaço na mochila.")],
        Fechadura=>&[(255,"Usei a chave da mansão!"),(255,"Não abre. A porta está trancada."),(255,"Não abre. Uma força estranha selou a porta."),(0,"Está trancada e nem tem fechadura. Deve abrir pelo outro lado.")],
        Porta=>&[(0,"Acho que está trancada."),(0,"Será que a maçaneta gira?"),(0,"Abriu!")],
        Queda=>&[(0,"O quê?"),(0,"Uau!"),(0,"Você está bem, {parceiro}?"),(0,"Que lugar é este?"),(0,"Parece que caímos numa sala que ainda não conhecíamos."),(0,"Lá vou eu!"),(0,"Que bela aterrissagem!")],
        Cripta=>&[
            (177,"Ah... A chave da geladeira de carne?"),
            (0,"!"),(177,"Alguém veio me ajudar?"),(0,"Um Digimon? Você está bem?"),
            (177,"Quem é você? Me dê comida!"),(0,"Está com fome? O que quer comer?"),
            (177,"Carne."),(0,"Eu tenho carne!"),(177,"Carne."),(0,"O quê?"),
            (0,"Carne? Não tenho nenhuma."),(177,"Tome."),(0,"Uma chave?"),
            (0,"Preciso abrir espaço na mochila."),(255,"Peguei a chave da geladeira!"),
            (177,"Certo..."),(0,"Não tenho muito tempo!"),(0,"Logo trago alguma coisa. Aguente só mais um pouco."),
            (177,"Ufa!"),(177,"Você me salvou. Muito obrigado. Desculpe pelo transtorno."),
            (0,"O que aconteceu?"),(177,"Sou Myotismon, o dono desta mansão."),
            (0,"Sou {jogador}, um humano de outro mundo. Este é meu parceiro, {parceiro}."),
            (0,"Viemos salvar a ilha."),(177,"Parece que temos muito a conversar. Sejam bem-vindos!")
        ],
        Geladeira=>&[(0,"O que está escrito?"),(255,"Volte ao ponto em que ganhou os pontos daquele bobalhão."),
            (255,"Usei a chave da geladeira."),(0,"Não estou vendo a carne."),(0,"Há um bilhete."),
            (255,"Volte ao ponto em que ganhou os pontos daquele bobalhão."),(0,"Vou seguir a pista do bilhete."),
            (0,"Uma geladeira."),(0,"Está trancada. Nunca vi uma geladeira com chave.")],
        Jantar=>&[
            (0,"Hum, que delícia!"),(177,"Bem..."),(177,"Por favor, ouça."),(0,"Que delícia!"),
            (177,"Meus homens não me obedecem mais."),(177,"Acho que não se lembram das minhas ordens."),
            (177,"Às vezes nem as entendem."),(177,"Eles deveriam trazer minhas refeições, mas..."),
            (0,"Humm..."),(177,"Eu estava trabalhando e ninguém trouxe minha refeição. Acabei me esquecendo de comer."),
            (0,"Você se dedica demais ao trabalho."),(177,"Que vergonha."),(0,"Acho que há algum problema na mansão."),
            (177,"Há problemas na ilha? Todos se comportam como os meus homens?"),
            (0,"Sim. Todos estão perdendo a memória."),(177,"Acha que alguém está por trás disso?"),(0,"Hum..."),
            (177,"Como posso ajudar?"),(0,"Estamos construindo uma cidade para unir os corações dos Digimon."),
            (0,"Viajamos em busca de amigos."),(177,"O que posso fazer? Meus homens só sabem lutar."),
            (177,"Não posso deixá-los aqui."),(0,"Entendo..."),(177,"Vou pensar. Sinto muito, mas..."),
            (0,"Vou voltar para visitar você. Não se esqueça de comer."),
            (0,"Quer participar de uma luta?"),(177,"Uma luta? Perfeito! Vai fazer bem aos meus homens."),
            (0,"Então quer participar?"),(177,"Sim, mas ainda tenho pesquisas a fazer aqui. Logo estarei lá.")
        ],
        Salao=>&[(177,"Obrigado pela ajuda. Vou mostrar minha pesquisa."),
            (177,"Às vezes, quando MetalGreymon desaparece, ele pode evoluir para SkullGreymon."),
            (177,"Bakemon, Devimon e Phoenixmon também evoluem assim."),(177,"Não sei o que eram ao nascer. As tabelas de evolução não dizem."),
            (177,"As lutas fizeram bem aos meus homens."),(177,"Uma luta é uma boa pausa para minhas pesquisas."),(0,"Que pesquisa?"),
            (177,"Construíram uma arena na cidade!"),(177,"Será que meus homens poderiam ajudar?"),(0,"Sim, podem usar toda a força que quiserem."),
            (177,"Meus homens estão piorando. É hora de sair da mansão.")],
        BuscaSalao=>&[(0,"Myotismon sumiu do salão.")],
        BuscaCripta=>&[(0,"Myotismon não está na cripta.")],
        Devimon=>&[(0,"Estou com um mau pressentimento..."),(6,"Eu sabia que você viria!"),(0,"Quem é você?"),
            (6,"Sou Devimon, um anjo sombrio. Tenho o poder das trevas."),(0,"Você sabe de alguma coisa?"),
            (6,"Myotismon está na mansão. Talvez esteja vivo."),(0,"Foi você quem fez isso?"),
            (6,"Não sei... Só sei que você é meu inimigo."),(0,"Você não vai escapar!"),(6,"Ha, ha, ha!"),
            (0,"Ah, não!"),(6,"Mande lembranças ao Myotismon."),(0,"Ele escapou! Não gosto desse sujeito.")],
        Tekkamon=>&[(90,"Vou acabar com vocês!"),(0,"")],
        Laboratorio=>&[(0,"!"),(148,"Você é {jogador}?"),(0,"Um Digimon esqueleto?!"),(148,"Você é {parceiro}?"),
            (0,"Não sinto vida nele, só algo maligno."),(0,"Será que ele fez algo com Myotismon?!"),
            (148,"Se não responderem... vou atacar!"),(148,"Vou atacar!"),(0,"Preciso salvar Myotismon o quanto antes!")],
        Cela=>&[(0,"Myotismon! O que aconteceu?")],
        Resgate=>{
            // Em 193920 não há FD1B. Myotismon ainda está falando.
            let f=&encontro(67,177).unwrap().falas[i as usize];
            return match i {
                4=>(0,"Sim. Ele é cruel."),
                12=>(177,"Talvez alguém esteja controlando a mente dele."),
                13=>(0,"Talvez."),
                _=>(f.ator,&f.texto),
            };
        }
    };
    falas[i as usize]
}

fn movimento_skullgreymon(
    j: &crate::jogo::Jogo,
    cena: CenaSkullGreymon,
    i: u8,
    entrada: bool,
) -> Option<MovimentoSkullGreymon> {
    let fim = duracao_skullgreymon(j, cena, i, entrada);
    (fim > 0.).then_some(MovimentoSkullGreymon {
        q: 0.,
        fim,
        entrada,
    })
}
pub(crate) fn quadro_skullgreymon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa || j.f.campanha.local != Some(area) {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_skullgreymon()?;
    if cena == CenaSkullGreymon::Salao {
        return None;
    }
    Some(plano_skullgreymon(j, cena, i, t, p))
}
fn pagina_skullgreymon(j: &mut crate::jogo::Jogo, cena: CenaSkullGreymon, i: u8) {
    use CenaSkullGreymon::*;
    let anterior = j.f.campanha.skull.fala.replace((cena, i));
    let tempo = j.pc.tempo_fala;
    let (id, msg) = texto_skullgreymon(cena, i);
    let nome = match id {
        0 => &j.f.jogador,
        255 => "Mansão",
        _ => j.nome(id),
    }
    .to_owned();
    let texto = msg
        .replace("{jogador}", &j.f.jogador)
        .replace("{parceiro}", &j.f.parceiro);
    j.dizer(&nome, &texto);
    if matches!(
        (anterior, cena, i),
        (Some((Cripta, 1..=16)), Cripta, 2..=17) | (Some((Devimon, 8..=10)), Devimon, 9..=11)
    ) {
        j.pc.tempo_fala = tempo;
    }
    j.pc.cena_skullgreymon = movimento_skullgreymon(j, cena, i, true);
}

fn iniciar_skullgreymon(j: &mut crate::jogo::Jogo, cena: CenaSkullGreymon, i: u8) -> bool {
    if j.f.campanha.fala_skullgreymon().is_some() || j.f.campanha.mais_falas() {
        return false;
    }
    j.pc.origem_skullgreymon = None;
    j.pc.resposta = None;
    pagina_skullgreymon(j, cena, i);
    true
}
fn fechar_skullgreymon(j: &mut crate::jogo::Jogo) {
    j.f.campanha.skull.fala = None;
    j.pc.origem_skullgreymon = None;
    j.pc.cena_skullgreymon = None;
    j.modo = crate::jogo::Modo::Atlas;
}
fn sair_skullgreymon(j: &mut crate::jogo::Jogo, destino: usize, k: usize) {
    j.f.campanha.embarque = Some((destino, k));
    fechar_skullgreymon(j);
}

fn combate_skullgreymon(j: &mut crate::jogo::Jogo, a: usize, id: u32) {
    let d = chefe_mansao(a, id).unwrap();
    let mut elenco = Vec::new();
    d.pos.inserir(&mut elenco, false, Some(d.ficha));
    j.f.campanha.skull.fala = None;
    j.f.campanha.skull.duelo = Some((a, id));
    j.pc.cena_skullgreymon = None;
    j.modo = crate::jogo::Modo::Atlas;
    j.desafiar(elenco[0], a);
}

pub(crate) fn retorno_skullgreymon(j: &mut crate::jogo::Jogo, area: usize) {
    use CenaSkullGreymon::*;
    let Some((a, _)) = j.f.campanha.skull.duelo.take() else {
        return;
    };
    if area == a && a == 68 && j.f.campanha.flag(130) {
        pagina_skullgreymon(j, Tekkamon, 1);
    } else if area == a && a == 221 && j.f.campanha.flag(345) {
        pagina_skullgreymon(j, Laboratorio, 7);
    } else {
        j.pc.origem_skullgreymon = None;
        j.f.campanha.skull.afastar = true;
    }
}

// As chaves usam o seletor de descarte de uma pilha inteira. Nunca
// retirar o item anterior até comprovar a entrega no inventário de destino.
pub(crate) fn terminar_chave(j: &mut crate::jogo::Jogo, pilha: Option<(u8, i32)>) -> bool {
    use crate::bolsa::{mudar, pode_descartar, quantidade, receber};
    if j.modo != crate::jogo::Modo::Bolsa {
        return false;
    }
    let Some(chave) = j.f.campanha.recebendo_chave() else {
        return false;
    };
    let Some((id, n)) = pilha else {
        // Sem a chave a conversa de lembrete (104) deixaria o roteiro preso.
        if chave == 123 && quantidade(&j.f, 123) == 0 {
            j.f.campanha.flags.retain(|&f| f != 104);
        }
        j.escolha = 0;
        fechar_skullgreymon(j);
        return true;
    };
    if !(1..=99).contains(&n)
        || !pode_descartar(j, id)
        || id == chave
        || quantidade(&j.f, id) != n
        || j.f.ordem_itens.get(j.escolha) != Some(&id)
        || quantidade(&j.f, chave) != 0
    {
        return false;
    }
    let mut f = j.f.clone();
    if !mudar(&mut f, id, -n) || !receber(&mut f, chave, 1) {
        return false;
    }
    j.f = f;
    j.escolha = 0;
    if chave == 119 {
        j.f.campanha.marcar(110);
        fechar_skullgreymon(j);
    } else {
        j.f.campanha.marcar(104);
        pagina_skullgreymon(j, CenaSkullGreymon::Cripta, 14);
    }
    true
}

fn avancar_skullgreymon(j: &mut crate::jogo::Jogo, cena: CenaSkullGreymon, i: u8) {
    use crate::bolsa::{mudar, quantidade, receber};
    use CenaSkullGreymon::*;
    let proxima = match (cena, i) {
        (Entrada, 3) => {
            j.pc.retomada_canion = Some((52, (382.804, 537.195), None));
            None
        }
        (Devimon, 12) => {
            j.pc.retomada_canion = Some((52, (392.388, 445.763), Some((459.487, 445.763))));
            None
        }
        (Chave, 0) => {
            // 166066 tenta entregar o item antes de "Achei uma chave".
            Some(if receber(&mut j.f, 119, 1) { 1 } else { 3 })
        }
        (Chave, 2) => {
            j.f.campanha.marcar(110);
            None
        }
        (Chave, 3) | (Cripta, 13) => {
            crate::bolsa::abrir(j, false);
            return;
        }
        (Fechadura, 0) => {
            if let Some((d, k, _)) = j.f.campanha.skull.fechadura.take() {
                return sair_skullgreymon(j, d, k);
            }
            None
        }
        (Fechadura, _) => None,
        (Porta, 2) => return sair_skullgreymon(j, 53, 2),
        (Queda, 1 | 5) => {
            j.f.campanha.mudar(132, 1);
            return sair_skullgreymon(j, 63, 2);
        }
        (Queda, 4) => {
            j.f.campanha.marcar(132);
            j.pc.retomada_canion = Some((63, (399.26, 359.19), None));
            None
        }
        (Queda, 6) => None,
        (Cripta, 0 | 17) => {
            j.pc.retomada_canion = Some((66, (268.461, 319.827), None));
            None
        }
        (Cripta, 6) => Some(if (38..=40).any(|item| quantidade(&j.f, item) > 0) {
            7
        } else {
            10
        }),
        (Cripta, 9 | 10) => Some(11),
        (Cripta, 11) => {
            let _ = receber(&mut j.f, 123, 1);
            Some(12)
        }
        (Cripta, 12) => Some(if quantidade(&j.f, 123) > 0 { 14 } else { 13 }),
        (Cripta, 24) => return sair_skullgreymon(j, 224, 0),
        (Geladeira, 1) => {
            j.f.campanha.marcar(100);
            None
        }
        (Geladeira, 2) => {
            if mudar(&mut j.f, 123, -1) {
                Some(3)
            } else {
                None
            }
        }
        (Geladeira, 6) => {
            j.f.campanha.marcar(348);
            None
        }
        (Geladeira, 8) => None,
        (Jantar, 20) if j.f.campanha.flag(205) => Some(25),
        (Jantar, 24) => return sair_skullgreymon(j, 52, 4),
        (Jantar, 28) => {
            j.f.campanha.marcar(266);
            return sair_skullgreymon(j, 52, 4);
        }
        (Salao, 3 | 6 | 10) => None,
        (Salao, 9) => {
            j.f.campanha.marcar(266);
            None
        }
        (BuscaSalao, 0) | (BuscaCripta, 0) | (Cela, 0) => None,
        (Tekkamon, 0) => return combate_skullgreymon(j, 68, 90),
        (Tekkamon, 1) => None,
        (Laboratorio, 6) => return combate_skullgreymon(j, 221, 148),
        (Laboratorio, 8) => {
            j.pc.retomada_canion = Some((221, (628.262, 198.144), Some((581.842, 210.843))));
            None
        }
        (Resgate, 14) => {
            // 194132: 0050 0AFD C84A, depois as três flags e 001F 0301.
            let c = &mut j.f.campanha;
            c.marcar(129);
            c.marcar(266);
            c.marcar(226);
            c.skull.abriu_cela = true;
            None
        }
        _ => Some(i + 1),
    };
    if let Some(n) = proxima {
        pagina_skullgreymon(j, cena, n);
    } else {
        fechar_skullgreymon(j);
    }
}

fn ferir_queda_skullgreymon(j: &mut crate::jogo::Jogo) {
    // 63/52: 001E 1EC8 C869. SLUS 801047C4..8010484C subtrai uma
    // porcentagem truncada do limite, sempre preservando pelo menos 1 PV.
    j.f.pv = (j.f.pv - j.f.max * 30 / 100).max(1);
}

pub(crate) fn animar_skullgreymon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    use CenaSkullGreymon::*;
    let Some((cena, i)) = j.f.campanha.fala_skullgreymon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_skullgreymon {
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate > m.q {
            sons_skullgreymon(j, cena, i, m, ate, &mut |slot| s.efeito(slot));
        }
        if ate >= m.fim {
            j.pc.cena_skullgreymon = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
                match (cena, i) {
                    (Queda, 2) => ferir_queda_skullgreymon(j),
                    (Tekkamon, 1) => fechar_skullgreymon(j),
                    _ => {}
                }
            } else {
                avancar_skullgreymon(j, cena, i);
            }
        } else {
            m.q = ate;
            j.pc.cena_skullgreymon = Some(m);
        }
        return true;
    }
    let de = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_skullgreymon(j, cena, i, de, j.pc.tempo_fala * 20., &mut |slot| {
        s.efeito(slot)
    });
    if k.nova(OK | CLICK | VOLTAR) {
        s.efeito(1);
        // Estas flags precedem a espera de saída, não a abertura da fala.
        match (cena, i) {
            (BuscaSalao, 0) => {
                j.f.campanha.marcar(358);
            }
            (BuscaCripta, 0) => {
                j.f.campanha.marcar(359);
            }
            (Cripta, 24) => {
                j.f.campanha.marcar(128);
            }
            (Fechadura, 0) => {
                if let Some((_, _, f)) = j.f.campanha.skull.fechadura {
                    j.f.campanha.marcar(f);
                }
            }
            (Porta, 2) => {
                j.f.campanha.marcar(117);
            }
            _ => {}
        }
        j.pc.cena_skullgreymon = movimento_skullgreymon(j, cena, i, false);
        if j.pc.cena_skullgreymon.is_none() {
            avancar_skullgreymon(j, cena, i);
        }
    }
    true
}

#[cfg(test)]
mod testes_skullgreymon {
    use super::CenaSkullGreymon::*;
    use super::*;
    use crate::janela::{Teclas, OK};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    fn jogo() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.modo = Modo::Atlas;
        j.f.original = true;
        j.f.amigo = 11;
        j.f.bolsa = crate::bolsa::vazia();
        j.f.ordem_itens.clear();
        j.f.comida = 0;
        j.preparar(true);
        j
    }
    fn pulsar(j: &mut Jogo, s: &mut Som, dt: f32) {
        let k = Teclas {
            novas: OK,
            pressionadas: OK,
            ..Default::default()
        };
        assert!(animar_skullgreymon(j, k, dt, s));
    }
    fn esperar(j: &mut Jogo, s: &mut Som) {
        for _ in 0..4 {
            let Some(m) = j.pc.cena_skullgreymon else {
                return;
            };
            pulsar(j, s, (m.fim + 1.) / 20.);
        }
        assert!(j.pc.cena_skullgreymon.is_none());
    }
    fn fala(j: &mut Jogo, s: &mut Som, c: CenaSkullGreymon, i: u8) {
        esperar(j, s);
        assert_eq!(j.f.campanha.fala_skullgreymon(), Some((c, i)));
        pulsar(j, s, 0.05);
        esperar(j, s);
    }
    fn elenco(c: &Campanha, area: usize) -> Vec<Npc> {
        let mut ns = vec![];
        c.elenco_mansao(area, &mut ns);
        ns
    }
    #[test]
    fn armadilha_fere_uma_vez_e_abre_o_caminho_inverso() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        j.f.max = 337;
        j.f.pv = 244;
        for primeira in [true, false] {
            j.f.campanha.campo(51, 51, 1);
            assert!(cena_mansao(&mut j, 51, 51, true));
            if primeira {
                fala(&mut j, &mut s, Queda, 0);
                fala(&mut j, &mut s, Queda, 1);
            } else {
                fala(&mut j, &mut s, Queda, 5);
            }
            assert_eq!(j.f.campanha.travessia(), Some((63, 2)));
            j.f.campanha.campo(63, 52, 1);
            assert!(cena_mansao(&mut j, 63, 52, false));
            if primeira {
                pulsar(&mut j, &mut s, 0.95);
                assert_eq!(j.f.pv, 244);
                pulsar(&mut j, &mut s, 0.05);
                assert_eq!(j.f.pv, 143);
                for i in 2..=4 {
                    fala(&mut j, &mut s, Queda, i);
                }
            } else {
                fala(&mut j, &mut s, Queda, 6);
            }
            assert_eq!(j.f.pv, 143);
            assert!(j.f.campanha.flag(132));
        }
        j.f.pv = 2;
        ferir_queda_skullgreymon(&mut j);
        assert_eq!(j.f.pv, 1);
        assert!(cena_mansao(&mut j, 63, 82, true));
        for i in 0..=2 {
            fala(&mut j, &mut s, Porta, i);
        }
        assert!(j.f.campanha.flag(117));
        assert_eq!(j.f.campanha.travessia(), Some((53, 2)));
    }
    #[test]
    fn cripta_cheia_pode_recusar_e_tentar_novamente() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        for id in 0..10 {
            assert!(crate::bolsa::receber(&mut j.f, id, 1));
        }
        j.f.campanha.campo(66, 0, 1);
        let n = elenco(&j.f.campanha, 66)
            .into_iter()
            .find(|n| n.id == 177)
            .unwrap();
        for aceitar in [false, true] {
            assert!(falar_mansao(&mut j, 66, n));
            for i in (1..=6).chain(10..=13) {
                fala(&mut j, &mut s, Cripta, i);
            }
            assert_eq!(j.modo, Modo::Bolsa);
            assert_eq!(j.f.campanha.recebendo_chave(), Some(123));
            if !aceitar {
                assert!(terminar_chave(&mut j, None));
                assert!(!j.f.campanha.flag(104));
                assert_eq!(crate::bolsa::quantidade(&j.f, 0), 1);
            } else {
                j.escolha = j.f.ordem_itens.iter().position(|&id| id == 0).unwrap();
                assert!(!terminar_chave(&mut j, Some((0, 2))));
                assert!(terminar_chave(&mut j, Some((0, 1))));
                assert_eq!(crate::bolsa::quantidade(&j.f, 0), 0);
                assert_eq!(crate::bolsa::quantidade(&j.f, 123), 1);
                for i in 14..=17 {
                    fala(&mut j, &mut s, Cripta, i);
                }
                assert!(j.f.campanha.flag(104));
            }
        }
        j.f.campanha.campo(56, 83, 1);
        assert!(cena_mansao(&mut j, 56, 83, true));
        for i in 2..=5 {
            fala(&mut j, &mut s, Geladeira, i);
        }
        assert_eq!(crate::bolsa::quantidade(&j.f, 123), 0);
        assert!(!j.f.campanha.flag(348));
        fala(&mut j, &mut s, Geladeira, 6);
        assert!(j.f.campanha.flag(348));
    }
    #[test]
    fn jantar_e_buscas_na_ordem_do_evento() {
        for arena in [true, false] {
            let mut j = jogo();
            let mut s = Som::silencioso();
            j.f.campanha.campo(52, 57, 1);
            assert!(cena_mansao(&mut j, 52, 57, false));
            assert!(j.f.campanha.flag(121));
            for i in 0..=3 {
                fala(&mut j, &mut s, Entrada, i);
            }
            assert!(!cena_mansao(&mut j, 52, 57, false));
            j.f.campanha.marcar(128);
            if arena {
                j.f.campanha.marcar(205);
            }
            j.f.campanha.campo(224, 60, 1);
            assert!(cena_mansao(&mut j, 224, 60, false));
            for i in (0..=20).chain(if arena { 25..=28 } else { 21..=24 }) {
                fala(&mut j, &mut s, Jantar, i);
            }
            assert_eq!(j.f.campanha.flag(266), arena);
            assert_eq!(j.f.campanha.travessia(), Some((52, 4)));
            j.f.campanha.marcar(356);
            for (area, cena, flag) in [(66, BuscaCripta, 359), (55, BuscaSalao, 358)] {
                j.f.campanha.campo(52, 57, 1);
                assert!(!cena_mansao(&mut j, 52, 57, false));
                j.f.campanha.campo(area, 0, 1);
                assert!(cena_mansao(&mut j, area, 0, false));
                assert!(!j.f.campanha.flag(flag));
                fala(&mut j, &mut s, cena, 0);
                assert!(j.f.campanha.flag(flag));
                assert!(!cena_mansao(&mut j, area, 0, false));
            }
            j.f.campanha.campo(52, 57, 1);
            assert!(!cena_mansao(&mut j, 52, 0, false));
            assert!(cena_mansao(&mut j, 52, 57, false));
            assert!(j.f.campanha.flag(360));
            for i in 0..=12 {
                fala(&mut j, &mut s, Devimon, i);
            }
            assert!(!cena_mansao(&mut j, 52, 57, false));
        }
    }
    #[test]
    fn chefes_preparam_resgate_sem_pontuar_e_grade_abre_na_vitoria() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        let inicio = j.f.campanha.prosperidade();
        for (u, v, b) in [
            (62., 39., true),
            (63.999, 51.99, true),
            (61.99, 39., false),
            (64., 41., false),
            (63., 38.99, false),
            (62., 52., false),
        ] {
            assert_eq!(j.f.campanha.grade_mansao(Some((u, v))), b);
        }
        for (a, id, cena, fim) in [(68, 90, Tekkamon, 0), (221, 148, Laboratorio, 6)] {
            j.f.campanha.campo(a, 51, 1);
            assert!(j.f.campanha.vitoria(a, id).is_none());
            for vencer in [false, true] {
                assert!(cena_mansao(&mut j, a, 51, vencer));
                for i in 0..=fim {
                    fala(&mut j, &mut s, cena, i);
                }
                assert!(j.luta.take().is_some());
                if vencer {
                    assert!(j.f.campanha.vitoria(a, id).is_some());
                    assert!(j.f.campanha.vitoria(a, id).is_none());
                }
                retorno_skullgreymon(&mut j, a);
                if !vencer {
                    assert!(j.f.campanha.fala_skullgreymon().is_none());
                    assert!(!cena_mansao(&mut j, a, 51, false));
                } else if a == 68 {
                    esperar(&mut j, &mut s);
                    assert!(j.f.campanha.flag(130) && j.f.campanha.flag(290));
                } else {
                    assert!(elenco(&j.f.campanha, 221).iter().any(|n| n.id == 148));
                    fala(&mut j, &mut s, cena, 7);
                    assert!(!elenco(&j.f.campanha, 221).iter().any(|n| n.id == 148));
                    fala(&mut j, &mut s, cena, 8);
                }
            }
        }
        assert!(j.f.campanha.flag(345));
        assert!(!j.f.campanha.grade_mansao(Some((62., 39.))));
        assert_eq!(j.f.campanha.prosperidade(), inicio);
        j.f.campanha.campo(67, 0, 1);
        let n = elenco(&j.f.campanha, 67)
            .into_iter()
            .find(|n| n.id == 177)
            .unwrap();
        assert!(falar_mansao(&mut j, 67, n));
        for i in 0..=13 {
            fala(&mut j, &mut s, Resgate, i);
        }
        pulsar(&mut j, &mut s, 0.05);
        pulsar(&mut j, &mut s, 0.45);
        assert!(!j.f.campanha.flag(226));
        pulsar(&mut j, &mut s, 0.05);
        assert!([129, 266, 226].into_iter().all(|f| j.f.campanha.flag(f)));
        assert_eq!(j.f.campanha.prosperidade(), inicio + 3);
        assert_eq!(elenco(&j.f.campanha, 67).len(), 2);
        j.f.campanha.campo(68, 0, 1);
        assert!(elenco(&j.f.campanha, 67).is_empty());
    }
}

// Compatibilidade na retomada de uma ficha feita quando SAIB01 ainda
// não fechava a cela. Não alterar a ficha, o arquivo ou as travessias.
pub(crate) fn retorno_cela_antiga(f: &crate::jogo::Ficha, a: &crate::ilha::Area, p: Pe) -> Pe {
    if f.original
        && a.id == 67
        && !f.campanha.flag(345)
        && a.livre(p.0, p.1)
        && a.grade(p.0, p.1)
            .is_some_and(|(x, y)| (62.0..74.0).contains(&x) && (38.0..52.0).contains(&y))
    {
        // A faixa de duas colunas da porta e os pisos do compartimento
        // atrás dela são os únicos pisos livres nesse retângulo do MAP.
        return a.projetar(61.5, 44.5);
    }
    p
}

#[cfg(test)]
#[test]
fn retomar_apenas_posicoes_presas_na_cela_antiga() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let ilha = crate::ilha::Ilha::nova(&dir);
    let a = ilha.area(67).unwrap();
    let mut f = crate::jogo::Ficha::default();
    let antigo = (585., 378.);
    assert_eq!(retorno_cela_antiga(&f, a, antigo), antigo);
    f.original = true;
    let lado_de_fora = a.projetar(61.5, 44.5);
    assert_eq!(a.celula(lado_de_fora.0, lado_de_fora.1), 81);
    assert_eq!(retorno_cela_antiga(&f, a, antigo), lado_de_fora);
    for outra in ilha.areas().filter(|b| b.id != 67) {
        let p = outra.projetar(65.5, 44.5);
        assert_eq!(retorno_cela_antiga(&f, outra, p), p);
    }

    // Prova independente do retângulo pelo caminho a pé desde o spawn 0.
    let centro = |i: usize| a.projetar((i % 100) as f32 + 0.5, (i / 100) as f32 + 0.5);
    for aberto in [false, true] {
        if aberto {
            f.campanha.marcar(345);
        }
        let (x, y) = a.spawn(0).unwrap();
        let (u, v) = a.grade(x, y).unwrap();
        let inicio = u as usize + 100 * v as usize;
        let mut fila = std::collections::VecDeque::from([inicio]);
        let mut alcanca = [false; 10000];
        alcanca[inicio] = true;
        while let Some(i) = fila.pop_front() {
            let x = (i % 100) as i32;
            let y = (i / 100) as i32;
            for (u, v) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if !(0..100).contains(&u) || !(0..100).contains(&v) {
                    continue;
                }
                let k = (v * 100 + u) as usize;
                let (px, py) = centro(k);
                if alcanca[k] || !a.livre(px, py) || f.campanha.grade_mansao(a.grade(px, py)) {
                    continue;
                }
                alcanca[k] = true;
                fila.push_back(k);
            }
        }
        let mut corrigidos = 0;
        for (k, chega) in alcanca.iter().copied().enumerate() {
            let p = centro(k);
            let destino = retorno_cela_antiga(&f, a, p);
            if chega || !a.livre(p.0, p.1) {
                assert_eq!(destino, p);
            } else {
                assert_eq!(destino, lado_de_fora);
                corrigidos += 1;
            }
        }
        assert_eq!(corrigidos, if aberto { 0 } else { 142 });
        assert_eq!(
            alcanca.iter().filter(|&&x| x).count(),
            if aberto { 997 } else { 855 }
        );
    }
}
