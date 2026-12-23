// Coleção pessoal e dois sorteios diferentes. A máquina usa DG.SCN 219/51.
// As faixas dos pacotes seguem rollCard, src/shop/script_menu.c de dw_decomp.
#[derive(Deserialize)]
struct Catalogo {
    preco: i32,
    precos: [i32; 5],
    grupos: [(u32, usize, u32); 5],
    nomes: Vec<String>,
    fichas: Vec<(u8, usize, u16)>,
}
fn tab() -> &'static Catalogo {
    &regras().cartas
}
fn nome(i: usize) -> &'static str {
    &tab().nomes[i]
}
fn preco(i: usize) -> i32 {
    tab().precos[tab().fichas[i].1]
}
fn raridade(i: usize) -> (&'static str, u32) {
    [
        ("Ultra rara", SUN),
        ("Muito rara", 0xfca5cd),
        ("Rara", 0x87caff),
        ("Comum", MINT),
        ("Simples", LIGHT),
        ("Especial", SUN),
    ][tab().fichas[i].1]
}

#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub(super) struct Album {
    copias: Vec<u8>,
    ofertas: Vec<u8>,
    dia: u32,
}
impl Album {
    pub(super) fn qtd(&self, i: usize) -> u8 {
        self.copias.get(i).copied().unwrap_or(0)
    }
    pub(super) fn receber(&mut self, i: usize) -> bool {
        if i >= 66 || self.qtd(i) >= 9 {
            return false;
        }
        self.copias.resize(66, 0);
        self.copias[i] += 1;
        true
    }
    fn retirar(&mut self, i: usize) -> bool {
        if !(1..=64).contains(&i) || self.qtd(i) == 0 {
            return false;
        }
        self.copias[i] -= 1;
        true
    }
    fn reunidas(&self) -> usize {
        self.copias.iter().take(66).filter(|&&q| q != 0).count()
    }
}
impl Album{
    pub(super) fn ofertas_lago(&self)->Vec<(usize,&'static str,u32,u8)>{
        (1..=64).filter(|&i|self.qtd(i)>0&&tab().fichas[i].2>0).map(|i|(i,nome(i),tab().fichas[i].2 as u32,self.qtd(i))).collect()
    }
    pub(super) fn dar_carta(&mut self,i:usize)->bool{self.retirar(i)}
}
fn grupo(s: u32, pacote: bool) -> usize {
    if pacote {
        [0, 4, 19, 49, 99].iter().position(|&v| s <= v).unwrap()
    } else {
        tab().grupos.iter().position(|&(v, _, _)| s <= v).unwrap()
    }
}
fn sortear(c: &mut Campanha, pacote: bool) -> usize {
    let g = grupo(c.sorteio(100), pacote);
    let (_, inicio, qtd) = tab().grupos[g];
    inicio + c.sorteio(qtd) as usize
}
fn maquina(f: &mut Ficha) -> Option<(u8, bool)> {
    if f.dinheiro < tab().preco {
        return None;
    }
    f.dinheiro -= tab().preco;
    let i = sortear(&mut f.campanha, false);
    let ok = f.campanha.album.receber(i);
    Some((i as u8, ok))
}
fn vender(f: &mut Ficha, i: usize, valor: i32) -> bool {
    if f.dinheiro > 999999 - valor || !f.campanha.album.retirar(i) {
        return false;
    }
    f.dinheiro += valor;
    true
}
fn abrir_feira(j: &mut Jogo) {
    let c = &mut j.f.campanha;
    if c.marcar(139) {
        c.album.receber(0);
        return mostrar(j,Fora,"Mercador","Esta é a loja de cartas. Aqui está um presente para começar sua coleção. É uma carta sua!");
    }
    if c.album.dia != j.f.dia || c.album.ofertas.len() != 6 {
        // A vitrine do PC é renovada por dia e sobrevive à gravação.
        c.album.dia = j.f.dia;
        c.album.ofertas.clear();
        while c.album.ofertas.len() < 6 {
            let id = sortear(c, true) as u8;
            if !c.album.ofertas.contains(&id) {
                c.album.ofertas.push(id)
            }
        }
    }
    mostrar(
        j,
        Mercado,
        "Mercador",
        "Temos novas cartas. O que você procura?",
    )
}
fn vitrine(j: &Jogo, venda: bool) -> Vec<usize> {
    let a = &j.f.campanha.album;
    if venda {
        (1..=64).filter(|&i| a.qtd(i) > 0).collect()
    } else {
        a.ofertas
            .iter()
            .copied()
            .filter(|i| (1..=64).contains(i))
            .map(|i| i as usize)
            .collect()
    }
}
fn opcoes(e: Etapa) -> &'static [&'static str] {
    match e {
        Manual => &["Comprar", "Agora não"],
        Maquina => &["Comprar carta", "Cancelar"],
        Resultado(..) => &["Tentar de novo", "Encerrar"],
        Venda => &["Vender carta", "Guardar"],
        Mercado => &["Comprar pacote", "Comprar carta", "Vender carta", "Sair"],
        Pacote => &["Comprar", "Cancelar"],
        Usados => &["Comprar ou vender", "Recuperar itens", "Sair"],
        _ => &[],
    }
}
fn sair(j: &mut Jogo) {
    j.pc.comercio = Fora;
    j.modo = Modo::Atlas;
    j.escolha = 0
}
fn iniciar_lista(j: &mut Jogo, venda: bool) {
    if vitrine(j, venda).is_empty() {
        mostrar(
            j,
            Fora,
            "Mercador",
            if venda {
                "Você ainda não tem cartas para vender."
            } else {
                "As cartas de hoje acabaram."
            },
        )
    } else {
        mostrar(
            j,
            Negociar(venda),
            "Mercador",
            if venda {
                "Qual carta quer vender?"
            } else {
                "Escolha uma carta."
            },
        )
    }
}
fn revelar(j: &mut Jogo, ids: [u8; 3], n: usize) {
    let id = ids[n] as usize;
    let texto = if j.f.campanha.album.receber(id) {
        format!("Você recebeu {}!", nome(id))
    } else {
        format!("Você já tem nove cópias de {}.", nome(id))
    };
    mostrar(j, Abrir(ids, n), "Pacote de cartas", &texto)
}
pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
    let e = j.pc.comercio;
    if e == Fora {
        return false;
    }
    if let Recompra(item,n) = e {
        recompra::atualizar(j,k,s,item,n);
        return true;
    }
    let qtd = match e {
        Negociar(v) => vitrine(j, v).len(),
        _ => opcoes(e).len(),
    };
    if qtd > 0 && k.nova(CIMA | BAIXO | ESQ | DIR) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { qtd - 1 } else { 1 }) % qtd;
        s.efeito(0);
    }
    if !k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        return true;
    }
    s.efeito(1);
    if let Abrir(ids, n) = e {
        if n < 2 {
            revelar(j, ids, n + 1)
        } else {
            abrir_feira(j)
        }
        return true;
    }
    if k.nova(VOLTAR | COMPARAR) || (!matches!(e, Negociar(_)) && j.escolha + 1 == qtd) {
        if matches!(e, Negociar(_) | Pacote) {
            abrir_feira(j)
        } else {
            sair(j)
        }
        return true;
    }
    match e {
        Maquina | Resultado(..) => {
            if let Some((id, entrou)) = maquina(&mut j.f) {
                let i = id as usize;
                let msg = if entrou {
                    format!("Você recebeu {}! Quer tentar de novo?", nome(i))
                } else {
                    format!("Saiu {}! Você já tem nove cópias.", nome(i))
                };
                mostrar(j, Resultado(id, entrou), "Máquina de cartas", &msg)
            } else {
                mostrar(
                    j,
                    Fora,
                    "Máquina de cartas",
                    "Você precisa de 100 Bits para comprar uma carta.",
                )
            }
        }
        Manual => {
            let msg = if j.f.dinheiro < 50000 {
                "Você não tem Bits suficientes."
            } else if !bolsa::mudar(&mut j.f, 33, 1) {
                "Você precisa liberar espaço na mochila."
            } else {
                j.f.dinheiro -= 50000;
                "Aqui está o Manual de treino!"
            };
            mostrar(j, Fora, "Piximon", msg)
        }
        Venda => {
            let msg = if vender(&mut j.f, 30, 1500) {
                "Obrigado! Aqui estão seus 1.500 Bits."
            } else {
                "Não foi possível concluir a troca."
            };
            mostrar(j, Fora, "DemiMeramon", msg)
        }
        Mercado => match j.escolha {
            0 => mostrar(
                j,
                Pacote,
                "Mercador",
                "O pacote traz três cartas surpresa por 500 Bits. Quer comprar?",
            ),
            1 => iniciar_lista(j, false),
            _ => iniciar_lista(j, true),
        },
        Pacote => {
            if j.f.dinheiro < 500 {
                mostrar(j, Fora, "Mercador", "Você precisa de 500 Bits.")
            } else {
                j.f.dinheiro -= 500;
                let ids = std::array::from_fn(|_| sortear(&mut j.f.campanha, true) as u8);
                revelar(j, ids, 0)
            }
        }
        Negociar(venda) => {
            let i = vitrine(j, venda)[j.escolha];
            let valor = preco(i);
            let msg = if venda {
                if vender(&mut j.f, i, valor / 2) {
                    format!("Você vendeu {} por {} Bits.", nome(i), valor / 2)
                } else {
                    "Não há espaço para mais Bits.".to_string()
                }
            } else if j.f.dinheiro < valor {
                "Bits insuficientes.".into()
            } else if !j.f.campanha.album.receber(i) {
                "Você já tem nove cópias.".into()
            } else {
                j.f.campanha
                    .album
                    .ofertas
                    .iter_mut()
                    .filter(|id| **id == i as u8)
                    .for_each(|id| *id = 0);
                j.f.dinheiro -= valor;
                format!("Você comprou {} por {} Bits.", nome(i), valor)
            };
            mostrar(j, Mercado, "Mercador", &msg)
        }
        Usados if j.escolha == 1 => recompra::abrir(j),
        Usados => {
            j.pc.comercio = Fora;
            bolsa::comercio(j, "Loja de usados", vec![1, 5, 15, 16, 17, 22, 39])
        }
        _ => unreachable!(),
    }
    true
}
include!("album.rs");
