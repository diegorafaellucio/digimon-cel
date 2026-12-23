// MAYO06, BETL, GOMI02 e as cartas de ShogunGekomon.
// Gravar só flags e pontos. A seleção e a conversa pertencem ao quadro atual.
#[path = "merito.rs"]
mod merito;
include!("rei_sukamon.rs");

#[derive(Deserialize)]
struct Lago {
    atores: Vec<Posicao>,
    tecnicas: [u8; 3],
    premios: Vec<(u8, u32)>,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoLago {
    #[default]
    Fora,
    Guardiao,
    Viajar,
    Flauta(usize),
    Kabuteri,
    Kuwa,
    Tecnica,
    Repouso,
    Rei,
    Reverter,
    RetornoRei,
    Merito,
    Entregar,
    Premios,
}
impl Campanha {
    pub fn tem_vara_velha(&self) -> bool {
        self.flags.contains(&45)
    }
    pub fn vara(&self) -> Option<usize> {
        if self.flags.contains(&46) {
            Some(1)
        } else if self.tem_vara_velha() {
            Some(0)
        } else {
            None
        }
    }
    fn elenco_lago(&self, a: usize, ns: &mut Vec<Npc>) {
        if a == 6 {
            ns.retain(|n| n.id != 134)
        }
        if a == 165 && !ns.iter().any(|n| n.id == 120) {
            ns.push(Npc { id:120, p:(157.202,98.751), ang:0.77474, combate:false, pv:2500, bits:250 });
        }
        if !matches!(a, 106..=108 | 141) {
            return;
        }
        let tabela = &dados().lago.atores;
        // Há três indivíduos com o mesmo modelo em cada academia.
        ns.retain(|n| !tabela.iter().any(|x| x.area == a && x.id == n.id));
        for (i, n) in tabela.iter().enumerate().filter(|(_, n)| n.area == a) {
            if (i == 0 && self.recrutou(19)) || (i == 3 && self.recrutou(51)) {
                continue;
            }
            ns.push(Npc {
                id: n.id,
                p: n.p,
                ang: n.ang,
                combate: false,
                pv: 999,
                bits: 0,
            });
        }
    }
    pub fn dica_lago(&self) -> Option<&'static str> {
        match (self.local?, self.celula) {
            (6 | 105, 81) if self.recrutou(10) => Some("X    Tocar a Flauta azul"),
            (8, 82) => Some("X    Ler a placa de pesca"),
            (165, 51) if !self.tem_vara_velha() => Some("X    Examinar a vara"),
            (165, 81) => Some("X    Falar com o rei Sukamon"),
            (165, 82) => Some("X    Treinar na sucata"),
            (107, 81) => Some("X    Empurrar a rocha"),
            (107, 83) => Some("X    Golpear o boneco"),
            (108, 84) => Some("X    Máquina de martelo"),
            (108, 85) => Some("X    Treinar na esteira"),
            (106, 81) => Some("X    Recepção da Copa dos Besouros"),
            (106, 51) => Some("X    Entrar no coliseu"),
            (141, 81) if !self.flags.contains(&122) => Some("X    Falar com ShogunGekomon"),
            (141, 81) => Some("X    Trocas de ShogunGekomon"),
            _ => None,
        }
    }
}
pub fn guardiao_lago(j: &mut crate::jogo::Jogo) {
    let c = &mut j.f.campanha;
    let f = &encontro(6, 134).unwrap().falas;
    let primeiro = c.marcar(339);
    c.trecho(if primeiro { &f[4..8] } else { &f[..2] });
    j.pc.lago = EventoLago::Guardiao;
    j.escolha = 0;
    conversar_gelo(j);
}
fn opcoes_lago(j: &crate::jogo::Jogo) -> Vec<String> {
    use EventoLago::*;
    let v: &[&str] = match j.pc.lago {
        Fora | Merito | Entregar | Premios | Reverter | RetornoRei => &[],
        Rei => &["Queremos morar aqui", "Voltar à forma anterior"],
        Guardiao => &["Vamos ser amigos", "Ensine uma técnica", "Quero um item"],
        Viajar => &["Sim, vamos!", "Agora não"],
        Flauta(_) => &["Tocar a flauta", "Agora não"],
        Kabuteri => &["Na academia", "Na arena"],
        Kuwa => &["Fique mais forte", "Tem um jeito infalível", "Boa sorte"],
        Tecnica => &["Quero aprender", "Agora não"],
        Repouso => &["Descansar", "Continuar"],
    };
    v.iter().map(|s| s.to_string()).collect()
}
pub fn painel_lago(t: &mut crate::tela::Tela, j: &crate::jogo::Jogo) {
    use crate::tela::*;
    use EventoLago::*;
    let brinquedo = j.pc.brinquedo.opcoes();
    if (j.pc.lago == Fora && brinquedo.is_none()) || j.f.campanha.mais_falas() {
        return;
    }
    if merito::aberto(j.pc.lago) {
        return merito::desenhar(t, j);
    }
    let lista = brinquedo.map_or_else(
        || opcoes_lago(j),
        |v| v.into_iter().map(String::from).collect(),
    );
    if lista.is_empty() {return;}
    let n = lista.len().min(6);
    let ini = j.escolha.saturating_sub(n - 1);
    let topo = 487 - 54 * n as i32 - 76;
    let x = if j.pc.waru.is_some() {815} else {708};
    t.painel(x, topo, 445, 487 - topo);
    t.texto(x + 28, topo + 36, "Escolha uma resposta", 21, MINT);
    t.centro(
        x + 376,
        topo + 36,
        &format!("{} / {}", j.escolha + 1, lista.len()),
        17,
        LIGHT,
    );
    for (k, s) in lista.iter().enumerate().skip(ini).take(n) {
        let sel = k == j.escolha;
        let y = topo + 60 + 54 * (k - ini) as i32;
        t.caixa(x + 18, y, 409, 48, 12, if sel { SUN } else { NAVY }, 256);
        t.centro(
            x + 222,
            y + 24,
            s,
            if s.chars().count() > 30 { 16 } else { 20 },
            if sel { INK } else { WHITE },
        );
    }
}
fn balcao_lago(j: &mut crate::jogo::Jogo) {
    j.pc.lago = EventoLago::Merito;
    j.pc.resposta = None;
    j.escolha = 0;
    j.dizer(
        "ShogunGekomon",
        "Troco cartas por pontos de mérito. A Vara incrível custa 300 pontos. O que deseja?",
    );
}
pub fn cena_lago(j: &mut crate::jogo::Jogo, a: usize, k: u8, ok: bool) -> bool {
    use EventoLago::*;
    if a == 165 && k == 51 && j.f.campanha.marcar(45) {
        j.f.campanha.marcar(320);
        j.dizer(
            &j.f.jogador.clone(),
            "Uma Vara antiga! Agora posso escolher Pescar no menu do lago.",
        );
        return true;
    }
    if !ok {
        return false;
    }
    match (a, k) {
        (6 | 105, 81) if crate::bolsa::quantidade(&j.f, 115) > 0 => {
            j.pc.lago = Flauta(a);
            j.escolha = 0;
            j.dizer(
                "Flauta azul",
                "Quer chamar Seadramon para atravessar o lago?",
            )
        }
        (6 | 105, 81) if j.f.campanha.recrutou(10) => j.dizer(
            "Flauta azul",
            "Pegue a Flauta azul no banco para chamar Seadramon.",
        ),
        (165, 81) => return atender_rei(j),
        (8, 82) => {
            let c = &mut j.f.campanha;
            for msg in ["Consiga uma vara e escolha Pescar no menu. Escolha um alimento como isca e confirme com X.",
                "Mire com esquerda e direita. Aperte X para levantar a vara e outra vez para lançar. Observe a boia.",
                "Quando a boia afundar, segure X. Solte por instantes para aliviar a tensão, sem deixar a linha frouxa.",
                "Um xis sobre a sombra indica que o peixe não aceita essa isca."]{c.falas.push_back((253,msg.into()))}
            return conversar_gelo(j);
        }
        (107, 81 | 83) | (108, 84 | 85) | (165, 82) => crate::original::treinar(
            j,
            match k {
                81 => 1,
                83 => 3,
                84 => 2,
                85 => 0,
                _ => 4,
            },
        ),
        (141, 81) => balcao_lago(j),
        (106, 51 | 81) => torneio::atender(j,k),
        _ => return false,
    }
    true
}
pub fn falar_lago(j: &mut crate::jogo::Jogo, a: usize, n: Npc) -> bool {
    use EventoLago::*;
    if (a,n.id)==(165,120) {return atender_rei(j);}
    if !matches!(a, 106..=108 | 141) {
        return false;
    }
    let Some(i) = dados()
        .lago
        .atores
        .iter()
        .position(|p| p.area == a && p.id == n.id && p.p == n.p)
    else {
        return false;
    };
    j.pc.resposta = None;
    j.escolha = 0;
    let c = &mut j.f.campanha;
    match i{
        0 if !c.recrutou(19)=>{
            c.despedida=Some((107,Some(141)));
            let f=&encontro(107,141).unwrap().falas;
            if c.recrutou(5){c.trecho(&f[..3]);j.pc.lago=Kabuteri}
            else{c.trecho(&f[..5])}
        }
        1 if c.flags.contains(&346)=>j.dizer("Kabuterimon","Já venceu a Copa dos Besouros? Parabéns!"),
        1=>j.dizer("Kabuterimon","A Copa dos Besouros acontece no dia 22. Kunemon, Kabuterimon, Kuwagamon e HerculesKabuterimon podem participar."),
        2=>{
            if j.f.sabe(33){j.dizer("Kabuterimon","Você já conhece a técnica Bug. Não tenho mais nada para ensinar.")}
            else{j.pc.lago=Tecnica;j.dizer("Kabuterimon","Estamos pesquisando técnicas difíceis. Quer tentar aprender uma?")}
        }
        3 if !c.recrutou(51)=>{
            c.despedida=Some((108,Some(169)));
            c.trecho(&encontro(108,169).unwrap().falas[..1]);
            j.pc.lago=Kuwa;
        }
        4 if c.flags.contains(&346) || !matches!(j.f.amigo,19|32|51|60)=>j.dizer("Kuwagamon","Dizem que tem um Kunemon dormindo numa árvore na Floresta Nativa."),
        4=>j.dizer("Kuwagamon","Quer participar do torneio? Inscreva-se no dia 21 ou antes das dez da manhã do dia 22."),
        5=>{j.pc.lago=Repouso;j.dizer("Kuwagamon","É importante treinar, mas também precisamos descansar. Vamos parar por uma hora?")}
        6=>balcao_lago(j),
        7=>return cena_lago(j,106,81,true),
        _=>return false,
    }
    j.modo == crate::jogo::Modo::Conversa || conversar_gelo(j)
}
pub fn avancar_lago(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::*;
    use crate::jogo::Modo;
    use EventoLago::*;
    if j.pc.lago == Fora || j.f.campanha.mais_falas() {
        return false;
    }
    if merito::aberto(j.pc.lago) {
        return merito::avancar(j, k);
    }
    if matches!(j.pc.lago, Reverter | RetornoRei) {
        if !k.nova(OK | VOLTAR | COMPARAR | CLICK) { return true; }
        return avancar_rei(j);
    }
    let n = opcoes_lago(j).len();
    if k.nova(CIMA | ESQ | BAIXO | DIR) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { n - 1 } else { 1 }) % n;
        return true;
    }
    if k.nova(CLICK) {
        let topo = 487 - 54 * n.min(6) as i32 - 16;
        let x = 708 + 18;
        if !(x..x + 409).contains(&k.mouse.0) || !(topo..471).contains(&k.mouse.1) {
            return true;
        }
        j.escolha = j.escolha.saturating_sub(n.min(6) - 1) + ((k.mouse.1 - topo) / 54) as usize;
    } else if !k.nova(OK | VOLTAR | COMPARAR) {
        return true;
    }
    let sair = k.nova(VOLTAR | COMPARAR);
    let acao = std::mem::take(&mut j.pc.lago);
    // Em 303446 o cancelamento desvia para 303874, a terceira opção.
    // BETL03 299392 volta ao primeiro ramo ao cancelar, mesmo depois
    // de mover o cursor até a segunda opção.
    let escolha = match (sair,acao) {
        (true,Kuwa)=>2,
        (true,Kabuteri)=>0,
        _=>j.escolha,
    };
    j.pc.resposta = None;
    j.escolha = 0;
    if sair && !matches!(acao,Kuwa|Kabuteri) {
        j.modo = Modo::Atlas;
        return true;
    }
    match acao {
        Rei => return resposta_rei(j, escolha),
        Guardiao => {
            let e = encontro(6, 134).unwrap();
            let f = &e.falas;
            match escolha {
                0 if j.f.campanha.recrutou(10) => {
                    j.pc.lago = Guardiao;
                    j.dizer("Seadramon", &f[3].texto);
                    return true;
                }
                0 => {
                    if !crate::bolsa::receber(&mut j.f, 115, 1) {
                        j.pc.lago = Guardiao;
                        j.dizer(
                            "Seadramon",
                            "Abra espaço na mochila para a Flauta azul ou escolha outro pedido.",
                        );
                        return true;
                    }
                    j.f.campanha.concluir(e);
                    j.f.campanha.trecho(&f[12..16]);
                    j.pc.lago = Viajar;
                }
                1 => {
                    if let Some(id) = dados().lago.tecnicas.iter().position(|&x| !j.f.sabe(x)) {
                        j.f.aprender(dados().lago.tecnicas[id]);
                        j.f.campanha.trecho(&f[17..18]);
                        j.f.campanha.trecho(&f[18 + id..19 + id]);
                    } else {
                        j.pc.lago = Guardiao;
                        j.dizer("Seadramon", &f[21].texto);
                        return true;
                    }
                }
                _ => {
                    if !crate::bolsa::receber(&mut j.f, 91, 1) {
                        j.pc.lago = Guardiao;
                        j.dizer("Seadramon", &f[24].texto);
                        return true;
                    }
                    j.f.campanha.trecho(&f[23..24]);
                    j.f.campanha.trecho(&f[25..27]);
                }
            }
        }
        Viajar | Flauta(_) if escolha == 0 => {
            j.f.campanha.embarque = Some((if acao == Flauta(105) { 6 } else { 105 }, 0));
            j.dizer(
                "Seadramon",
                "Suba nas minhas costas. Vamos até a outra margem!",
            );
            return true;
        }
        Kabuteri => {
            let e = encontro(107, 141).unwrap();
            if escolha == 1 && j.f.campanha.recrutou(5) {
                j.f.campanha.trecho(&e.falas[7..9]);
            } else {
                j.f.campanha.trecho(&e.falas[6..7])
            }
        }
        Kuwa => {
            let e = encontro(108, 169).unwrap();
            match escolha {
                1 => {
                    j.f.campanha.trecho(&e.falas[3..8]);
                }
                0 => j.f.campanha.trecho(&e.falas[2..3]),
                _ => j.f.campanha.trecho(&e.falas[8..9]),
            }
        }
        Tecnica if escolha == 0 => {
            let a = j.f.criacao.atributos;
            let texto = if a[3] < 500 {
                "Treine mais sua defesa."
            } else if a[4] < 500 {
                "Treine mais sua velocidade."
            } else if a[0] < 500 {
                "Aumente o máximo de PV."
            } else if j.f.aprender(33) {
                "Você aprendeu a técnica Bug!"
            } else {
                "Você já conhece essa técnica."
            };
            j.dizer("Kabuterimon", texto);
            return true;
        }
        Repouso if escolha == 0 => {
            j.f.repouso_besouros();
            j.dizer(
                "Kuwagamon",
                "Uma hora de descanso! Recuperamos até 300 PV e 300 PM.",
            );
            return true;
        }
        _ => {}
    }
    if !conversar_gelo(j) {
        j.modo = Modo::Atlas
    }
    true
}
