//! SLUS USA 800FC0DC, 800FC328, 800FC494 e 800FB390. A loja de
//! usados abre em DG.SCN 131/82. O estoque é independente de banco e bolsa.
use super::*;

// Primeiro índice em 8012FE78. A tabela é crescente e repete 84.
// Guardar pelo ID evita duas linhas de estoque para o mesmo chifre.
fn aceito(id: u8) -> bool {
    matches!(id,11|12|23..=31|33|35|36|46|50|56..=61|67|70..=76|78..=124)
}
fn pequeno(id: u32) -> bool {
    matches!(id, 1 | 2 | 15 | 16 | 29 | 30 | 43 | 44)
}
fn valor(j: &Jogo, id: u8) -> i32 {
    let v = j.itens.preco_disco(id);
    if pequeno(j.f.amigo) {
        v * 9 / 10
    } else {
        v
    }
}

// Chamado uma única vez, após confirmar a derrota. Reconstituir a lista
// após cada remoção para respeitar lacunas na ordem original dos objetos.
pub(crate) fn perder(f: &mut Ficha, mut rand15: impl FnMut() -> u32) -> (usize, usize) {
    if !f.original {
        return (0, 0);
    }
    bolsa::ordenar_pilhas(f);
    let capacidade = f.campanha.espacos_mochila();
    let ocupados = |f: &Ficha| {
        f.ordem_itens
            .iter()
            .take(capacidade)
            .filter(|&&id| id != 255)
            .count()
    };
    let n = ocupados(f) * 3 / 10;
    let (mut total, mut recuperaveis) = (0, 0);
    for _ in 0..n {
        let indice = (ocupados(f) * (rand15() & 0x7fff) as usize) >> 15;
        let Some(id) = f
            .ordem_itens
            .iter()
            .take(capacidade)
            .copied()
            .filter(|&id| id != 255)
            .nth(indice)
        else {
            break;
        };
        let qtd = bolsa::quantidade(f, id);
        if qtd == 0 || !bolsa::mudar(f, id, -qtd) {
            break;
        }
        total += 1;
        if aceito(id) {
            let saldo = f.campanha.recuperaveis.entry(id).or_default();
            *saldo = (*saldo as i32 + qtd).min(99) as u8;
            recuperaveis += 1;
        }
    }
    (total, recuperaveis)
}

fn lista(f: &Ficha) -> Vec<u8> {
    f.campanha
        .recuperaveis
        .iter()
        .filter_map(|(&id, &n)| (aceito(id) && n > 0).then_some(id))
        .collect()
}
fn saldo(f: &Ficha, id: u8) -> u8 {
    f.campanha
        .recuperaveis
        .get(&id)
        .copied()
        .unwrap_or(0)
        .min(99)
}
fn comprar(j: &mut Jogo, id: u8, n: u8) -> Result<i32, &'static str> {
    let havia = saldo(&j.f, id);
    if !aceito(id) || n == 0 || n > havia {
        return Err("Essa quantidade não está disponível.");
    }
    let preco = valor(j, id);
    let total = preco * i32::from(n);
    if preco <= 0 || total > j.f.dinheiro {
        return Err("Você não tem Bits suficientes.");
    }
    // receber() permite entregar uma fração de uma pilha. Neste balcão
    // a operação deve caber por inteiro antes de retirar dinheiro ou estoque.
    if !bolsa::mudar(&mut j.f, id, n as i32) {
        return Err("Falta espaço na mochila ou na pilha. Tente uma quantidade menor.");
    }
    j.f.dinheiro -= total;
    if n == havia {
        j.f.campanha.recuperaveis.remove(&id);
    } else {
        j.f.campanha.recuperaveis.insert(id, havia - n);
    }
    Ok(total)
}

const LOJA: &str = "Loja de usados";
const AJUDA: &str = "Aqui estão os itens que encontrei depois das suas batalhas.";
fn voltar(j: &mut Jogo) {
    mostrar(j, Usados, LOJA, "O que você procura?");
    j.escolha = 1;
}
pub(super) fn abrir(j: &mut Jogo) {
    if lista(&j.f).is_empty() {
        mostrar(
            j,
            Usados,
            LOJA,
            "Não encontrei nenhum item seu para devolver.",
        );
        j.escolha = 1;
    } else {
        mostrar(j, Recompra(None, 1), LOJA, AJUDA);
    }
}

pub(super) fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som, item: Option<u8>, n: u8) {
    let itens = lista(&j.f);
    if itens.is_empty() {
        voltar(j);
        return;
    }
    j.escolha = j.escolha.min(itens.len() - 1);
    let id = itens[j.escolha];
    if k.nova(VOLTAR | COMPARAR) {
        if item.is_some() {
            j.pc.comercio = Recompra(None, 1);
            j.fala = AJUDA.into();
        } else {
            voltar(j);
        }
        s.efeito(0);
        return;
    }
    if k.nova(CIMA | BAIXO | ESQ | DIR) {
        if item.is_some() {
            let passo = if k.nova(CIMA) {
                10
            } else if k.nova(BAIXO) {
                -10
            } else if k.nova(ESQ) {
                -1
            } else {
                1
            };
            let qtd = (n as i32 + passo).clamp(1, saldo(&j.f, id) as i32) as u8;
            j.pc.comercio = Recompra(Some(id), qtd);
            j.fala = "Quantas unidades você quer recuperar?".into();
        } else {
            let passo = if k.nova(CIMA | ESQ) {
                itens.len() - 1
            } else {
                1
            };
            j.escolha = (j.escolha + passo) % itens.len();
            j.fala = AJUDA.into();
        }
        s.efeito(0);
    } else if k.nova(OK | CLICK) {
        if item != Some(id) {
            j.pc.comercio = Recompra(Some(id), 1);
            j.fala = "Quantas unidades você quer recuperar?".into();
            s.efeito(1);
            return;
        }
        match comprar(j, id, n) {
            Ok(bits) => {
                let msg = format!(
                    "Você recuperou {} × {} por {bits} Bits.",
                    j.itens.nome(id),
                    n
                );
                let restantes = lista(&j.f).len();
                if restantes == 0 {
                    voltar(j);
                } else {
                    j.escolha = j.escolha.min(restantes - 1);
                    j.pc.comercio = Recompra(None, 1);
                }
                j.fala = msg;
                s.efeito(4);
            }
            Err(aviso) => {
                j.fala = aviso.into();
                s.efeito(0);
            }
        }
    }
}

pub(super) fn desenhar(t: &mut Tela, j: &Jogo, item: Option<u8>, n: u8) {
    let ids = lista(&j.f);
    let Some(&id) = ids.get(j.escolha) else {
        return;
    };
    let ini = j.escolha.saturating_sub(2).min(ids.len().saturating_sub(6));
    let h = 84 + 55 * ids.len().min(6) as i32;
    t.painel(126, 58, 632, h);
    t.texto(156, 99, "Itens perdidos", 25, MINT);
    t.centro(
        666,
        99,
        &format!("{} / {}", j.escolha + 1, ids.len()),
        19,
        LIGHT,
    );
    for (i, &v) in ids.iter().enumerate().skip(ini).take(6) {
        let y = 154 + 55 * (i - ini) as i32;
        let ativo = i == j.escolha;
        let cor = if ativo { INK } else { WHITE };
        t.caixa(
            142,
            y - 24,
            600,
            48,
            12,
            if ativo { SUN } else { NAVY },
            256,
        );
        bolsa::icone(t, 174, y, v, 20);
        t.texto(204, y, j.itens.nome(v), 19, cor);
        t.centro(526, y, &format!("× {}", saldo(&j.f, v)), 18, cor);
        t.centro(654, y, &format!("{} Bits", valor(j, v)), 18, cor);
    }
    t.painel(779, 58, 375, 348);
    t.texto(805, 99, "Saldo", 21, MINT);
    t.centro(1026, 99, &format!("{} Bits", j.f.dinheiro), 21, WHITE);
    t.texto(805, 153, "Na mochila", 18, LIGHT);
    t.centro(
        1070,
        153,
        &format!("{} / 99", bolsa::quantidade(&j.f, id)),
        19,
        WHITE,
    );
    t.texto(
        805,
        202,
        if pequeno(j.f.amigo) {
            "Unidade com 10% de desconto"
        } else {
            "Preço por unidade"
        },
        18,
        MINT,
    );
    t.texto(805, 237, &format!("{} Bits", valor(j, id)), 23, WHITE);
    t.caixa(
        801,
        270,
        330,
        49,
        12,
        if item.is_some() { SUN } else { NAVY },
        256,
    );
    t.centro(
        966,
        295,
        &format!("Quantidade     ‹   {n}   ›"),
        21,
        if item.is_some() { INK } else { LIGHT },
    );
    let total = valor(j, id) * n as i32;
    t.texto(805, 362, "Total", 20, WHITE);
    t.centro(
        1020,
        362,
        &format!("{total} Bits"),
        24,
        if total > j.f.dinheiro { 0xff998e } else { SUN },
    );
    let dica = if item.is_some() {
        "Esq./Dir.   1 unidade      Cima/Baixo   10 unidades      X   Comprar      C   Voltar"
    } else {
        "Setas   Escolher item      X   Quantidade      C   Voltar"
    };
    t.centro(640, 653, dica, 18, SUN);
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{
        atores::Atores,
        ilha::Ilha,
        original::{Fluxo, Pagina},
        paisagem::Mundo,
        passeio::Passeio,
    };
    use std::path::Path;
    fn jogo() -> Jogo {
        let mut j = Jogo::novo(Path::new("recursos"), Default::default());
        Fluxo::iniciar(&mut j);
        j.f.original = true;
        j.f.amigo = 3;
        j.preparar(true);
        j.modo = Modo::Atlas;
        j.veio = Modo::Campo;
        j.pc.tela = Pagina::Fora;
        j.f.comida = 0;
        j.f.bolsa = bolsa::vazia();
        j.f.dinheiro = 500;
        j.f.minutos = 700.;
        j
    }
    #[test]
    fn recompra_quantidades_por_capacidade_e_banco() {
        for (pilhas, perda) in [(3, 0), (4, 1), (7, 2), (10, 3), (20, 6), (30, 9)] {
            let mut j = jogo();
            if pilhas == 20 {
                j.f.campanha.marcar(47);
            }
            if pilhas == 30 {
                j.f.campanha.marcar(48);
            }
            for id in 0..pilhas {
                assert!(bolsa::receber(&mut j.f, id, 4));
            }
            let banco = serde_json::to_string(&j.f.banco).unwrap();
            let mut sorte = 0;
            let (n, _) = perder(&mut j.f, || {
                sorte += 1;
                0
            });
            assert_eq!(sorte, perda);
            assert_eq!(n, perda);
            assert_eq!(
                j.f.ordem_itens.iter().filter(|&&i| i != 255).count(),
                pilhas as usize - perda
            );
            assert!(j.f.ordem_itens.iter().take(perda).all(|&i| i == 255));
            assert_eq!(j.f.dinheiro, 500);
            assert_eq!(serde_json::to_string(&j.f.banco).unwrap(), banco);
        }
    }
    #[test]
    fn recompra_ordem_lacunas_e_cartao() {
        let mut j = jogo();
        let antigo = serde_json::to_string(&j.f).unwrap();
        assert!(!antigo.contains("recuperaveis"));
        j.f = serde_json::from_str(&antigo).unwrap();
        for id in [38, 1, 4, 5, 7, 2, 120] {
            assert!(bolsa::receber(&mut j.f, id, 3));
        }
        j.f.ordem_itens = vec![255, 38, 255, 1, 4, 5, 7, 2, 255, 120];
        let mut numeros = [0, 32767].into_iter();
        assert_eq!(perder(&mut j.f, || numeros.next().unwrap()), (2, 1));
        assert_eq!(j.f.comida, 0);
        assert_eq!(j.f.ordem_itens, [255, 255, 255, 1, 4, 5, 7, 2, 255, 255]);
        assert_eq!(lista(&j.f), [120]);
        let cartao = std::env::temp_dir().join(format!(
            "ensaio-savana-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        j.f.salvar(&cartao).unwrap();
        j.f = Ficha::ler(&cartao).unwrap();
        std::fs::remove_file(&cartao).unwrap();
        assert_eq!(saldo(&j.f, 120), 3);
        assert_eq!(comprar(&mut j, 120, 1), Ok(100));
        assert_eq!(bolsa::quantidade(&j.f, 120), 1);
        assert_eq!(saldo(&j.f, 120), 2);
        j.f.amigo = 1;
        assert_eq!(comprar(&mut j, 120, 2), Ok(180));
        assert_eq!(bolsa::quantidade(&j.f, 120), 3);
        assert_eq!(j.f.dinheiro, 220);
        assert!(lista(&j.f).is_empty());
    }
    #[test]
    fn recompra_limite_e_recusa_sem_debito() {
        let mut j = jogo();
        assert_eq!((0..=254).filter(|&x| aceito(x)).count(), 77);
        j.f.campanha.recuperaveis.insert(84, 98);
        for id in [84, 2, 3, 4] {
            assert!(bolsa::receber(&mut j.f, id, 4));
        }
        assert_eq!(perder(&mut j.f, || 0), (1, 1));
        assert_eq!(lista(&j.f), [84]);
        assert_eq!(saldo(&j.f, 84), 99);
        assert!(comprar(&mut j, 84, 1).is_err());
        assert_eq!(j.f.dinheiro, 500);
        j.f.dinheiro = 50000;
        for id in 5..=11 {
            assert!(bolsa::receber(&mut j.f, id, 1));
        }
        assert!(comprar(&mut j, 84, 1).is_err());
        assert_eq!(saldo(&j.f, 84), 99);
        assert_eq!(j.f.dinheiro, 50000);
        assert!(bolsa::mudar(&mut j.f, 11, -1));
        assert!(bolsa::receber(&mut j.f, 84, 98));
        assert!(comprar(&mut j, 84, 2).is_err());
        assert_eq!(bolsa::quantidade(&j.f, 84), 98);
        assert_eq!(j.f.dinheiro, 50000);
        assert_eq!(comprar(&mut j, 84, 1), Ok(5000));
        assert_eq!(j.f.dinheiro, 45000);
        assert_eq!(saldo(&j.f, 84), 98);
    }
    #[test]
    fn recompra_feira_cancelar_comprar_e_sair() {
        let mut j = jogo();
        let mut som = Som::silencioso();
        let dir = Path::new("recursos");
        let m = Mundo::novo(dir);
        let ilha = Ilha::nova(dir);
        let atores = Atores::carregar(dir);
        let a = ilha.area(131).unwrap();
        let mut cena = Passeio::abrir(dir, &m, a, None).unwrap();
        let mut t = Tela::nova();
        j.explorando = Some(131);
        j.pc.posicao = Some((131, cena.p));
        assert!(!cena.quadro(
            dir,
            &m,
            &ilha,
            &mut t,
            &atores,
            &mut j,
            Teclas::default(),
            0.26
        ));
        j.f.campanha.local = Some(131);
        j.f.campanha.celula = 82;
        super::super::ponto(&mut j);
        let foto = |j: &Jogo, t: &mut Tela, nome: &str| {
            t.px.copy_from_slice(&cena.fundo);
            crate::interface::conversa(t, j);
            if let Some(d) = std::env::var_os("DW_FOTOS_CAMPANHA") {
                t.salvar(&Path::new(&d).join(format!("recompra-{nome}.png")));
            }
        };
        let mut tecla = |j: &mut Jogo, b| {
            j.atualizar(
                Teclas {
                    novas: b,
                    pressionadas: b,
                    ..Default::default()
                },
                1. / 30.,
                &mut som,
                &m,
            );
        };
        assert_eq!(j.pc.comercio, Usados);
        for b in [BAIXO, OK] {
            tecla(&mut j, b);
        }
        assert_eq!(j.pc.comercio, Usados);
        assert!(j.fala.contains("Não encontrei"));
        for (id, n) in [
            (118, 1),
            (120, 3),
            (121, 2),
            (84, 1),
            (11, 4),
            (23, 1),
            (56, 4),
        ] {
            j.f.campanha.recuperaveis.insert(id, n);
        }
        tecla(&mut j, OK);
        for _ in 0..5 {
            tecla(&mut j, BAIXO);
        }
        assert_eq!(lista(&j.f)[j.escolha], 120);
        foto(&j, &mut t, "lista");
        for b in [OK, DIR, VOLTAR] {
            tecla(&mut j, b);
        }
        assert_eq!((saldo(&j.f, 120), j.f.dinheiro), (3, 500));
        for b in [OK, DIR] {
            tecla(&mut j, b);
        }
        foto(&j, &mut t, "confirmar");
        tecla(&mut j, OK);
        assert_eq!((saldo(&j.f, 120), j.f.dinheiro), (1, 300));
        assert_eq!(bolsa::quantidade(&j.f, 120), 2);
        foto(&j, &mut t, "resultado");
        for b in [VOLTAR, VOLTAR] {
            tecla(&mut j, b);
        }
        assert_eq!(j.modo, Modo::Atlas);
    }
}
