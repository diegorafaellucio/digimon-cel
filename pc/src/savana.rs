// O tabuleiro MAP separa o resgate (GIAS07), o convite (GIAS09)
// e o santuário (LEOM01). A Pedra de Leomon é o item 118 do inventário.
const PEDRA_LEOMON: u8 = 118;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CenaLeomon {
    Resgate,
    Convite,
    Monumento,
    Pedra,
    Mineiro,
}

#[derive(Default, Clone)]
struct VisitaLeomon {
    atual: Option<(CenaLeomon, u8)>,
    proxima: Option<(CenaLeomon, u8)>,
    resgatou_aqui: bool,
}
#[derive(Deserialize)]
struct FraseSavana {
    ator: u32,
    texto: String,
}
#[derive(Deserialize)]
struct Savana {
    vendedor: Posicao,
    preco: i32,
    venda: Vec<FraseSavana>,
    minimo: u32,
    dano: i32,
    mineiro: Posicao,
    resgate: Vec<FraseSavana>,
    pedra: Vec<FraseSavana>,
    porta: Vec<FraseSavana>,
}
impl Campanha {
    fn falas_savana(&mut self, bloco: &[FraseSavana]) {
        self.falas
            .extend(bloco.iter().map(|l| (l.ator, l.texto.clone())));
    }
    fn elenco_savana(&self, area: usize, ns: &mut Vec<Npc>) {
        let s = &dados().savana;
        match area {
            3 if !self.recrutou(42) || self.etemon_partiu => {
                // MAPHEAD não ativa o segundo rival, que ocuparia a célula da emboscada.
                ns.retain(|n| !matches!(n.id, 80 | 86) || n.p.0 > 500.);
            }
            9 if self.recrutou(42) && self.recrutou(58) => {
                ns.clear();
                s.vendedor.inserir(ns, false, None);
            }
            9 if !self.recrutou(58) => ns.retain(|n| !matches!(n.id, 86 | 96)),
            // MAPHEAD não chama os dois 97 no meio do resgate.
            76 if !self.flag(196) || self.visita_leomon.resgatou_aqui => ns.clear(),
            114 => s.mineiro.inserir(ns, false, None),
            _ => {}
        }
    }
    pub fn ponte_floresta(&self) -> bool {
        self.flags.contains(&185) || self.recrutou(49)
    }
    pub fn em_resgate(&self) -> bool {
        matches!(self.fala_leomon(), Some((CenaLeomon::Resgate, _)))
    }
    pub fn tabuleta_visivel(&self) -> bool {
        !self.flag(135) && !matches!(self.fala_leomon(), Some((CenaLeomon::Pedra, 1..=5)))
    }
    pub fn dica_savana(&self) -> Option<&'static str> {
        match (self.local, self.celula) {
            (Some(3), 81) => Some("X    Ler a inscrição"),
            (Some(113), 52) if self.tabuleta_visivel() => Some("X    Examinar a tabuleta"),
            _ => None,
        }
    }
    fn entrar_leomon(&mut self, area: usize) {
        if self.visita_leomon.atual.is_some() || self.visita_leomon.proxima.is_some() {
            self.falas.clear();
        }
        self.visita_leomon = VisitaLeomon::default();
        if area == 76 {
            self.flags.retain(|&f| f != 338); // GIAS07/254 em 213104
        }
    }

    pub(crate) fn fala_leomon(&self) -> Option<(CenaLeomon, u8)> {
        self.visita_leomon.atual
    }

    // O palco chama depois dos giros, antes de avançar o texto inicial.
    pub(crate) fn creditar_resgate(&mut self) {
        if self.fala_leomon() == Some((CenaLeomon::Resgate, 0)) {
            self.marcar(196); // 213140, após cinco ciclos
        }
    }
    pub(crate) fn creditar_convite(&mut self) {
        if self.fala_leomon() == Some((CenaLeomon::Convite, 0)) {
            self.marcar(189); // 217224, antes de deslocar a câmera
        }
    }

    fn continuar_leomon(&mut self, exibindo: bool) {
        use CenaLeomon::*;
        if exibindo {
            if let Some((cena, i)) = self.visita_leomon.proxima.take() {
                self.visita_leomon.atual = Some((cena, i));
                self.visita_leomon.proxima = (!self.falas.is_empty()).then_some((cena, i + 1));
            }
            return;
        }
        match self.visita_leomon.atual.take() {
            Some((Resgate, 10)) => { self.marcar(196); } // 214006
            Some((Monumento, 0)) => { self.marcar(134); } // depois do panorama
            Some((Pedra, 5)) => {
                self.marcar(135); // 324260, após fechar o recebimento
                self.mudar(135, 0);
            }
            Some((Convite, 15)) => { self.marcar(248); } // 218814..20, depois da câmera
            _ => {}
        }
        self.visita_leomon.proxima = None;
    }

    fn trecho_leomon(&mut self, cena: CenaLeomon, primeira: u8) {
        self.visita_leomon.proxima = Some((cena, primeira));
    }
}

// LEOM01/52 tenta receber o item em 324078 e, depois do descarte, em 324184.
fn receber_tabuleta(f: &mut crate::jogo::Ficha) {
    let recebeu = crate::bolsa::receber(f, PEDRA_LEOMON, 1);
    let i = if recebeu { 5 } else { 4 };
    let c = &mut f.campanha;
    c.mudar(135, u8::from(!recebeu));
    c.trecho_leomon(CenaLeomon::Pedra, i);
    c.falas_savana(&dados().savana.pedra[i as usize..=i as usize]);
}

// DG.SCN 324180..324184. O seletor devolve o tipo de item. A operação
// seguinte remove até 99 unidades da pilha (SLUS 8010408C, 800C53EC).
// Confirme o lote que o jogador viu na tela e só publique a troca inteira.
pub(crate) fn terminar_tabuleta(j: &mut crate::jogo::Jogo, pilha: Option<(u8, i32)>) -> bool {
    use crate::bolsa::{mudar, pode_descartar, quantidade};
    use crate::jogo::Modo;
    if j.modo != Modo::Bolsa
        || j.f.campanha.fala_leomon() != Some((CenaLeomon::Pedra, 4))
    {
        return false;
    }
    if let Some((id, n)) = pilha {
        if !(1..=99).contains(&n) || !pode_descartar(j, id)
            || j.f.ordem_itens.get(j.escolha) != Some(&id)
            || quantidade(&j.f, id) != n || quantidade(&j.f, PEDRA_LEOMON) != 0
            || j.f.campanha.flag(135)
        {
            return false;
        }
        let mut tentativa = j.f.clone();
        if !mudar(&mut tentativa, id, -n) {
            return false;
        }
        receber_tabuleta(&mut tentativa);
        if quantidade(&tentativa, PEDRA_LEOMON) != 1 {
            return false; // mochila antiga acima do número de espaços
        }
        j.f = tentativa;
    }
    j.escolha = 0;
    if !crate::original::continuacao(j) {
        j.pc.origem_leomon = None;
        j.pc.cena_leomon = None;
        // Sem autorização, deixe a tabuleta no pedestal. O jogador pode
        // examinar de novo com X sem disparar a sequência a cada quadro.
        j.modo = Modo::Atlas;
    }
    true
}

// Chamar ao terminar a pausa da página atual. A decisão de entregar a
// pedra usa a mochila nesse instante, em vez de debitar ao abordar o ator.
pub(crate) fn avancar_leomon(j: &mut crate::jogo::Jogo) -> bool {
    use CenaLeomon::*;
    match j.f.campanha.fala_leomon() {
        Some((Resgate, 0)) => j.f.campanha.creditar_resgate(),
        Some((Convite, 0)) => j.f.campanha.creditar_convite(),
        Some((Convite, 4 | 16)) => {
            // O evento 5 em 218824 salta para o mesmo teste de 217826.
            let entrega = crate::bolsa::mudar(&mut j.f, PEDRA_LEOMON, -1);
            let c = &mut j.f.campanha;
            let e = encontro(78, 166).unwrap();
            if entrega {
                c.trecho_leomon(Convite, 8);
                c.enfileirar(e, &[8, 9, 10, 11, 12, 13, 14, 15]);
            } else {
                c.trecho_leomon(Convite, 5);
                c.enfileirar(e, &[5, 6, 7]);
            }
        }
        Some((Pedra, 3)) => receber_tabuleta(&mut j.f),
        Some((Pedra, 4)) => {
            crate::bolsa::abrir(j, false);
            return true;
        }
        None => return false,
        _ => {}
    }
    crate::original::continuacao(j)
}

pub fn falar_savana(j: &mut crate::jogo::Jogo, area: usize, id: u32) -> bool {
    if j.f.campanha.fala_leomon().is_some() || j.f.campanha.fala_etemon().is_some() {
        return false;
    }
    match (area, id) {
        (9, 162) if j.f.campanha.recrutou(42) && j.f.campanha.recrutou(58) => {
            j.f.campanha.venda_etemon(0, 3);
        }
        (114, 158) => {
            j.f.campanha.trecho_leomon(CenaLeomon::Mineiro, 0);
            j.f.campanha
                .falas
                .push_back((158, "Ah, não! Acertei algo que parece uma tabuleta.".into()))
        }
        (78, 166) if j.f.campanha.flags.contains(&196) && !j.f.campanha.recrutou(48) => {
            j.f.campanha.trecho_leomon(CenaLeomon::Convite, 16);
            j.f.campanha.falas.push_back((
                166, "Tenho que continuar procurando. Desculpe, preciso ir...".into(),
            ));
        }
        _ => return false,
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

// O registro de Etemon tem altura negativa antes do salto. Ao iniciar o
// duelo usamos o ponto de aterrissagem para a câmera e o item de vitória.
fn etemon() -> Npc {
    let e = encontro(3, 162).unwrap();
    let f = e.ficha.unwrap();
    Npc {
        id: 162,
        // ETE #29, q12. Avanço de 371 a partir de (296, 1865), ângulo 512.
        p: (398.767, 146.395),
        ang: e.ator.ang,
        combate: true,
        pv: f.pv,
        bits: f.bits,
    }
}

pub fn cena_savana(j: &mut crate::jogo::Jogo, a: usize, cel: u8, ok: bool) -> bool {
    use CenaLeomon::*;
    let s = &dados().savana;
    let sem_pedra = a == 113 && crate::bolsa::quantidade(&j.f, PEDRA_LEOMON) == 0;
    let c = &mut j.f.campanha;
    if c.fala_leomon().is_some() || c.fala_etemon().is_some() {
        return false;
    }
    match (a, cel) {
        (3, 51) if !c.recrutou(42) && c.prosperidade() >= s.minimo && c.etemon == VisitaEtemon::Livre => {
            c.etemon = VisitaEtemon::Pendente(CenaEtemon::Arvore, 0);
            let e = encontro(3, 162).unwrap();
            c.falas
                .extend(e.falas[..2].iter().map(|l| (254, l.texto.clone())));
        }
        (3, 81) if ok => {
            c.etemon = VisitaEtemon::Pendente(CenaEtemon::Inscricao, 0);
            c.falas.push_back((0, s.porta[0].texto.clone()));
            c.falas.push_back((253, s.porta[1].texto.clone()));
            if !c.recrutou(42) {
                c.falas.push_back((0, s.porta[2].texto.clone()));
            }
        }
        (76, 52) => {
            c.marcar(338);
            return false;
        }
        (76, 51) if !c.flag(338) && !c.flag(196) => {
            c.visita_leomon.resgatou_aqui = true;
            c.trecho_leomon(Resgate, 0);
            for (i, f) in s.resgate.iter().enumerate() {
                // 213362 FF1B. O herói só se revela depois do grito.
                c.falas.push_back((if i == 3 { 254 } else { f.ator }, f.texto.clone()));
            }
        }
        (78, 51) if c.flags.contains(&196) && !c.flags.contains(&189) && !c.recrutou(48) => {
            c.trecho_leomon(Convite, 0);
            c.enfileirar(encontro(78, 166).unwrap(), &[0, 1, 2, 3, 4]);
        }
        (113, 51) if !c.flag(134) => {
            c.trecho_leomon(Monumento, 0);
            c.falas.push_back((0, "Uau, que lugar incrível!".into()));
        }
        (113, 52) if c.tabuleta_visivel() && sem_pedra => {
            // O campo não pode consumir o evento enquanto a bolsa está cheia.
            if !ok && c.etapa(135) > 0 {
                return false;
            }
            if c.etapa(135) == 0 {
                c.trecho_leomon(Pedra, 0);
                c.falas_savana(&s.pedra[..4]);
            } else {
                receber_tabuleta(&mut j.f);
            }
        }
        _ => return false,
    }
    j.pc.resposta = None;
    crate::original::continuacao(j)
}

pub fn tabuleta(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera, tempo: f32) {
    let (x, y) = cam.tela((288., 107.));
    let r = (cam.zoom * 17.).round() as i32;
    if x < -(r as f32) || y < -(r as f32) || x > 1280. + r as f32 || y > 720. + r as f32 {
        return;
    }
    crate::bolsa::icone(t, x as i32, y as i32, PEDRA_LEOMON, r);
    let a = (135. + 120. * (tempo * 4.).cos()) as u32;
    let (u, v) = (x as i32 + r / 2, y as i32 - r * 2 / 3);
    t.caixa(u - 1, v - r / 4, 3, r / 2, 1, 0xfff9c9, a);
    t.caixa(u - r / 6, v - 1, r / 3, 3, 1, 0xfff9c9, a);
}

// GIAS04, eventos 51 a 54. São as posições de chegada no roteiro.
// A composição da conversa não move o jogador nem seus pontos de colisão.
pub fn quadro_biyomon(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    if area != 73 || !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let c = &j.f.campanha;
    let (73, presente) = c.despedida? else { return None };
    let canto = c.etapa(112) as usize;
    let local = encontro(73, 163)?.cantos.get(canto).copied()?;
    let (x, y): Pe = *[
        (211.763, 71.981),
        (339.933, 391.034),
        (734.501, 381.784),
        (617.930, 62.389),
    ].get(canto)?;
    let lado = (local.0 - x).signum();
    // Nos cantos 51 e 54, a diferença entre destinos é menor que a
    // largura das duas silhuetas. Separar os pés apenas neste plano.
    let treinador = (x, y);
    let ave = (x + lado * (local.0 - x).abs().max(51.), local.1);
    // Na beirada leste (evento 53), o parceiro vem da esquerda.
    // Atrás do treinador, ficaria fora do enquadramento.
    let parceiro = if canto == 2 { (ave.0 - 54., y + 6.) } else { (x - 44. * lado, y + 6.) };
    let olhar = |de: Pe, para: Pe| (para.0 - de.0).atan2(para.1 - de.1);
    let mut atores = vec![
        (0, treinador, olhar(treinador, ave), false, 0.),
        (j.f.amigo, parceiro, olhar(parceiro, ave), false, 0.),
    ];
    if presente == Some(163) {
        atores.push((163, ave, olhar(ave, treinador), false, 0.));
    }
    Some(((x, y.max(ave.1)), 2.65, atores))
}
