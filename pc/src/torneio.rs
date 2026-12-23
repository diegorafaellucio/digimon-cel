//! Recepção, eliminatórias e prêmios de BETL02 e da arena da Cidade Arquivo.
//! A partida em andamento pertence ao fluxo, a inscrição ao cartão.
use super::Campanha;
use crate::{
    bolsa,
    combate::Duelo,
    janela::*,
    jogo::{Jogo, Modo},
    som::Som,
    tela::*,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Inscricao {
    dia: u32,
    parceiro: u32,
    // Cartões antigos só tinham inscrições na Copa dos Besouros.
    #[serde(default)]
    cidade: Option<usize>,
}
#[derive(Deserialize, Clone)]
struct Candidato {
    id: u32,
    nivel: usize,
    base: i32,
    multi: i32,
    divisor: i32,
    golpes: Vec<usize>,
    finalizador: usize,
}
fn candidatos() -> &'static [Candidato; 8] {
    static DADOS: std::sync::OnceLock<[Candidato; 8]> = std::sync::OnceLock::new();
    DADOS.get_or_init(|| {
        serde_json::from_str(include_str!("../recursos/dados/torneio.json"))
            .expect("Torneio ausente")
    })
}
fn dados(id: u32) -> &'static Candidato {
    candidatos()
        .iter()
        .find(|a| a.id == id)
        .expect("Inscrito fora da lista")
}
fn inseto(id: u32) -> bool {
    matches!(id, 19 | 32 | 51 | 60)
}
fn dia_do_ano(j: &Jogo) -> u32 {
    j.f.dia.saturating_sub(1) % 30 + 1
}
fn aberta(j: &Jogo) -> bool {
    dia_do_ano(j) == 21 || (dia_do_ano(j) == 22 && j.f.minutos < 600.)
}
fn limpar(c: &mut Campanha) {
    c.inscricao = None;
    c.flags.retain(|f| !matches!(f, 37..=40));
}
pub fn calendario(j: &mut Jogo) {
    let Some(ins) = j.f.campanha.inscricao else {
        return;
    };
    let dia = j.f.dia;
    let hora = (j.f.minutos / 60.) as u32;
    let texto = if j.f.amigo != ins.parceiro
        || ins
            .cidade
            .map_or_else(|| !inseto(j.f.amigo), |i| i >= 22 || i == 5)
    {
        limpar(&mut j.f.campanha);
        "A espécie do parceiro mudou. Inscrição cancelada."
    } else if dia > ins.dia || (dia == ins.dia && j.f.minutos >= 1381.) {
        limpar(&mut j.f.campanha);
        if ins.cidade.is_some() {
            "Você perdeu o torneio da cidade."
        } else {
            "Você perdeu a Copa dos Besouros."
        }
    } else if dia == ins.dia && (20..23).contains(&hora) && j.f.campanha.flags.contains(&39) {
        j.f.campanha.flags.retain(|&n| n != 38 && n != 39);
        if ins.cidade.is_some() {
            "Última chamada! Entre na arena até as 23h."
        } else {
            "Última chamada para a copa! Entre antes das 23h."
        }
    } else if dia == ins.dia && (12..20).contains(&hora) && j.f.campanha.flags.contains(&38) {
        j.f.campanha.flags.retain(|&n| n != 38);
        if ins.cidade.is_some() {
            "O torneio começou. Vá à arena!"
        } else {
            "A Copa dos Besouros começou. Vá ao coliseu!"
        }
    } else {
        return;
    };
    j.aviso(texto);
}
fn sortear(c: &mut Campanha, n: usize) -> usize {
    c.sortear();
    c.sorte as usize % n
}
fn embaralhar<T>(c: &mut Campanha, v: &mut [T]) {
    for i in 0..v.len() {
        v.swap(i, sortear(c, v.len()))
    }
}
impl Candidato {
    fn duelo(&self, j: &mut Jogo, rodada: usize) -> Duelo {
        // STD_REL primeiro sorteia o ataque, só depois os recursos.
        let mut ficha = [0; 6];
        for i in [2, 3, 4, 5, 0, 1] {
            let b = self.base * if i < 2 { 10 } else { 1 };
            let delta = 30 - sortear(&mut j.f.campanha, 61) as i32;
            ficha[i] = ((b + b * delta / 100) * self.multi / self.divisor)
                .clamp(1, if i < 2 { 9999 } else { 999 });
        }
        let mut escolhas: Vec<_> = self
            .golpes
            .iter()
            .copied()
            .filter(|&g| j.regras.custo_copa(g).is_some_and(|p| p <= ficha[1] / 10))
            .collect();
        embaralhar(&mut j.f.campanha, &mut escolhas);
        if escolhas.is_empty() {
            escolhas.push(self.golpes[0]);
        }
        let mut golpes = [255; 4];
        for (i, g) in escolhas.into_iter().take(3).enumerate() {
            golpes[i] = g
        }
        golpes[3] = self.finalizador;
        Duelo::copa(j, rodada, self.id, ficha, golpes)
    }
}
// Em cada coluna sobram os vencedores das duplas da coluna anterior.
pub struct Chave {
    fases: [[u32; 8]; 4],
    rodada: usize,
    jogador: u32,
    vitorias: usize,
    cidade: Option<usize>,
    vaga: usize,
    dia: u32,
    // Duplas podem ter Digimon da mesma espécie. Guardar quem avançou pelo lugar na chave.
    vencedores: [[usize; 4]; 3],
}
impl Chave {
    fn nova(c: &mut Campanha, jogador: u32) -> Self {
        let mut grupo: Vec<_> = candidatos()
            .iter()
            .map(|p| p.id)
            .filter(|&id| id != jogador)
            .collect();
        let mut lista = Vec::with_capacity(8);
        while !grupo.is_empty() {
            lista.push(grupo.remove(sortear(c, grupo.len())));
        }
        Self::montar(c, jogador, lista, None)
    }
    fn montar(c: &mut Campanha, jogador: u32, mut lista: Vec<u32>, cidade: Option<usize>) -> Self {
        let vaga = sortear(c, 8);
        embaralhar(c, &mut lista);
        lista.insert(vaga, jogador);
        let mut fases = [[0; 8]; 4];
        fases[0].copy_from_slice(&lista);
        Self {
            fases,
            rodada: 0,
            jogador,
            vitorias: 0,
            dia: 22,
            cidade,
            vaga,
            vencedores: [[0; 4]; 3],
        }
    }
    fn rival(&self) -> u32 {
        let v = &self.fases[self.rodada];
        v[(self.vaga >> self.rodada) ^ 1]
    }
    fn avancar(&mut self, c: &mut Campanha, ganhou: bool) {
        const CHANCE: [[usize; 3]; 3] = [[50, 20, 5], [80, 50, 15], [95, 85, 50]];
        let rodada_inicial = self.rodada;
        if ganhou {
            self.vitorias += 1;
        }
        loop {
            let k = self.rodada;
            for i in 0..(4 >> k) {
                let (a, b) = (self.fases[k][i * 2], self.fases[k][i * 2 + 1]);
                let pos = self.vaga >> k;
                let vence_a = if k == rodada_inicial && pos / 2 == i {
                    ganhou == (pos % 2 == 0)
                } else {
                    let nivel = |id| ficha_copa(self.cidade, id).nivel.clamp(3, 5) - 3;
                    sortear(c, 100) < CHANCE[nivel(a)][nivel(b)]
                };
                self.vencedores[k][i] = i * 2 + usize::from(!vence_a);
                self.fases[k + 1][i] = if vence_a { a } else { b };
            }
            self.rodada += 1;
            if ganhou || self.rodada == 3 {
                break;
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Pergunta {
    Explicar,
    Regras,
    Inscrever,
    Cancelar,
}
pub enum Sessao {
    Cidade(PaginaArena),
    Balcao(Pergunta, usize),
    Chaves(Chave),
    Disputa(Chave),
    Podio(Chave, i32, u8),
    Descartar(usize),
    Confirmar(u8, usize),
}
use Sessao::*;
fn mostrar(j: &mut Jogo, tela: Sessao) {
    j.pc.copa = Some(tela);
    j.dizer(
        if local_cidade(j) {
            "Greymon"
        } else {
            "Tentomon"
        },
        titulo(j),
    );
}
pub fn atender(j: &mut Jogo, k: u8) {
    if !j.f.original || j.pc.copa.is_some() {
        return;
    }
    calendario(j);
    j.pc.resposta = None;
    if j.f.campanha.inscricao.is_some_and(|i| i.cidade.is_some()) {
        return j.dizer(
            "Tentomon",
            "Você já tem uma vaga na arena da cidade. Fale com Greymon para cancelar.",
        );
    }
    if j.f.campanha.lote_arena.is_some() {
        return j.dizer(
            "Tentomon",
            "Seu prêmio anterior está com Greymon na arena da cidade.",
        );
    }
    let inscrito = j.f.campanha.inscricao.is_some();
    let texto = if k == 51 {
        if dia_do_ano(j) != 22 {
            "O coliseu só abre no dia 22."
        } else if !inscrito {
            "Só os inscritos podem entrar. Fale com Tentomon no balcão."
        } else if j.f.minutos < 600. {
            "Os combates começam às 10h. Volte mais tarde!"
        } else if j.f.minutos >= 1380. {
            "Já são 23h. O coliseu está fechado."
        } else {
            let chave = Chave::nova(&mut j.f.campanha, j.f.amigo);
            return mostrar(j, Chaves(chave));
        }
    } else if j.f.campanha.premio_copa.is_some() {
        return entregar(j);
    } else if inscrito {
        return mostrar(j, Balcao(Pergunta::Cancelar, 0));
    } else if dia_do_ano(j) == 22 && j.f.minutos >= 600. {
        "As inscrições já encerraram. Volte no próximo ano!"
    } else if !aberta(j) {
        "A copa acontece no dia 22. Inscreva-se no dia 21 ou antes das 10h do dia 22."
    } else if !inseto(j.f.amigo) {
        "A copa é para Kunemon, Kabuterimon, Kuwagamon e HerculesKabuterimon."
    } else {
        return mostrar(j, Balcao(Pergunta::Explicar, 0));
    };
    j.dizer("Tentomon", texto);
}
fn sair(j: &mut Jogo) {
    j.pc.copa = None;
    j.pc.resposta = None;
    j.modo = Modo::Atlas;
    j.escolha = 0;
}
fn entregar(j: &mut Jogo) {
    let Some(id) = j.f.campanha.premio_copa else {
        return sair(j);
    };
    let autor = recepcionista(j);
    let n = i32::from(j.f.campanha.lote_arena.unwrap_or(1));
    if bolsa::quantidade(&j.f, id) > 99 - n {
        j.dizer(
            autor,
            "A pilha não comporta o prêmio. Vou guardá-lo até você liberar espaço.",
        );
        return;
    }
    if bolsa::mudar(&mut j.f, id, n) {
        j.f.campanha.premio_copa = None;
        j.f.campanha.lote_arena = None;
        let nome = j.itens.nome(id);
        let texto = if n == 1 {
            format!("Aqui está seu prêmio! Você recebeu {nome}.")
        } else {
            format!("Aqui está seu prêmio! Você recebeu {nome} ×{n}.")
        };
        j.dizer(autor, &texto);
    } else {
        mostrar(j, Descartar(0));
    }
}
pub fn resultado(j: &mut Jogo, venceu: bool) {
    let Some(Disputa(mut chave)) = j.pc.copa.take() else {
        return;
    };
    let f = &mut j.f;
    // STD_REL 0xDDA0. Inclui o último combate, mesmo em caso de eliminação.
    let mp = f.criacao.atributos[1];
    f.pv = (f.pv.max(0) + f.max / 5).clamp(1, f.max.max(1));
    f.pm = (f.pm.max(0) + mp / 5).min(mp);
    chave.avancar(&mut f.campanha, venceu);
    if chave.rodada < 3 {
        return mostrar(j, Chaves(chave));
    }
    let placar = &mut f.campanha.torneios;
    let idx = usize::from(chave.vitorias != 3);
    placar[idx] = placar[idx].saturating_add(1);
    placar[2] = placar[2].saturating_add(chave.vitorias as u32);
    let (bits, item) = if let Some(id) = chave.cidade {
        premio_cidade(&mut f.campanha, id, chave.vitorias)
    } else {
        match chave.vitorias {
            3 => (5000, 112),
            2 => {
                let item = 87 + sortear(&mut f.campanha, 2) as u8;
                // Original USA. O evento 82 marca 346 só no ramo do Elmo.
                if item == 87 {
                    f.campanha.marcar(346);
                }
                (2000, item)
            }
            _ => (0, 39),
        }
    };
    let antes = f.dinheiro;
    f.dinheiro = antes.saturating_add(bits).min(999999).max(antes);
    let credito = f.dinheiro - antes;
    if chave.vitorias == 3 {
        medalhas(&mut f.campanha);
    }
    limpar(&mut f.campanha);
    f.campanha.premio_copa = Some(item);
    f.tempo_copa();
    let volta = if chave.cidade.is_none() {
        106
    } else if f.campanha.finalizou() {
        223
    } else {
        208
    };
    f.campanha.embarque = Some((volta, 3));
    mostrar(j, Podio(chave, credito, item));
}
fn escolhas(j: &Jogo) -> Vec<u8> {
    j.f.ordem_itens
        .iter()
        .copied()
        .filter(|&id| bolsa::pode_descartar(j, id) && bolsa::quantidade(&j.f, id) > 0)
        .collect()
}
fn opcao(k: Teclas, escolha: usize, n: usize) -> usize {
    if k.nova(CIMA | ESQ) {
        (escolha + n - 1) % n
    } else if k.nova(BAIXO | DIR) {
        (escolha + 1) % n
    } else {
        escolha
    }
}
pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) {
    use Pergunta::*;
    let Some(tela) = j.pc.copa.take() else { return };
    let (x, y) = k.mouse;
    let voltar = k.nova(VOLTAR | COMPARAR);
    let mut ok = k.nova(OK);
    let click = k.nova(CLICK);
    if ok || click || voltar || k.nova(CIMA | BAIXO | DIR | ESQ) {
        s.efeito(1);
    }
    let nova = match tela {
        Cidade(p) => return navegar(j, k, p),
        Balcao(p, sel) => {
            let mut sel = opcao(k, sel, 2);
            if click && (94..546).contains(&x) && (458..566).contains(&y) {
                sel = ((y - 458) / 54) as usize;
                ok = true;
            }
            if voltar {
                return sair(j);
            }
            if !ok {
                Balcao(p, sel)
            } else {
                match p {
                    Explicar => Balcao(if sel == 0 { Regras } else { Inscrever }, 0),
                    Regras | Inscrever if sel == 0 && aberta(j) && inseto(j.f.amigo) => {
                        let dia = j.f.dia + (22 - dia_do_ano(j));
                        let c = &mut j.f.campanha;
                        for flag in 37..=39 {
                            c.marcar(flag);
                        }
                        c.inscricao = Some(Inscricao {
                            dia,
                            parceiro: j.f.amigo,
                            cidade: None,
                        });
                        j.dizer("Tentomon","Inscrição confirmada! Entre pela porta ao lado no dia 22, das 10h até antes das 23h.");
                        return;
                    }
                    Cancelar if sel == 1 => {
                        limpar(&mut j.f.campanha);
                        j.dizer("Tentomon", "Cancelei a sua inscrição.");
                        return;
                    }
                    _ => return sair(j),
                }
            }
        }
        Chaves(c) => {
            if ok || (click && (899..1189).contains(&x) && (588..659).contains(&y)) {
                let mut ficha = ficha_copa(c.cidade, c.rival()).clone();
                if let Some(id) = c.cidade {
                    ficha.base = agenda().copas[id].base;
                }
                let luta = ficha.duelo(j, c.rodada);
                j.luta = Some(luta);
                j.escolha = 0;
                j.dura = 0.;
                j.modo = Modo::Atlas;
                Disputa(c)
            } else {
                Chaves(c)
            }
        }
        Podio(c, b, i) => {
            if ok || click || voltar {
                return entregar(j);
            }
            Podio(c, b, i)
        }
        Descartar(sel) => {
            let v = escolhas(j);
            let mut sel = opcao(k, sel, v.len() + 1);
            let inicio = sel.saturating_sub(5);
            if click && (108..568).contains(&x) && (215..527).contains(&y) {
                let indice = inicio + ((y - 215) / 52) as usize;
                if indice <= v.len() {
                    sel = indice;
                    ok = true;
                }
            }
            if voltar || (ok && sel == v.len()) {
                j.dizer(
                    recepcionista(j),
                    "Vou guardar o prêmio. Volte ao balcão quando houver espaço.",
                );
                return;
            }
            if ok {
                Confirmar(v[sel], 0)
            } else {
                Descartar(sel)
            }
        }
        Confirmar(id, sel) => {
            let mut sel = opcao(k, sel, 2);
            if click && (94..546).contains(&x) && (458..566).contains(&y) {
                sel = ((y - 458) / 54) as usize;
                ok = true;
            }
            if voltar || (ok && sel == 0) {
                Descartar(0)
            } else if ok && bolsa::pode_descartar(j, id) {
                let n = bolsa::quantidade(&j.f, id);
                if n > 0 {
                    bolsa::mudar(&mut j.f, id, -n);
                }
                return entregar(j);
            } else {
                Confirmar(id, sel)
            }
        }
        Disputa(c) => Disputa(c),
    };
    j.pc.copa = Some(nova);
}
include!("arena_cidade.rs");
include!("painel_torneio.rs");
include!("testes_torneio.rs");
include!("testes_arena.rs");
include!("testes_agenda.rs");
