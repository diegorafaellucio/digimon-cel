//! Balcão de ROOM14. O sorteio pertence à expedição e sobrevive ao cartão.
use super::{dados, Campanha, Posicao};
use crate::{
    bolsa,
    elenco::Npc,
    janela::*,
    jogo::{Ficha, Jogo, Modo},
    som::Som,
    tela::*,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct Loja {
    porta: Vec<(usize, usize)>,
    atores: [Posicao; 2],
    planos: [Plano; 2],
}
#[derive(Deserialize)]
struct Plano {
    dias: u32,
    bits: i32,
    premios: [Vec<u8>; 2],
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub(super) struct Busca {
    especial: bool,
    partida: u32,
    sorte: u8,
}
impl Busca {
    fn plano(self) -> &'static Plano {
        &dados().tesouros.planos[self.especial as usize]
    }
    fn falta(self, dia: u32) -> u32 {
        self.plano()
            .dias
            .saturating_sub(dia.saturating_sub(self.partida))
    }
    fn item(self, ajudante: bool) -> u8 {
        self.plano().premios[ajudante as usize][self.sorte as usize % 50]
    }
}

pub fn porta(grade: Option<(f32, f32)>) -> bool {
    grade.is_some_and(|(x, y)| dados().tesouros.porta.contains(&(x as usize, y as usize)))
}
impl Campanha {
    pub(super) fn cacadores(&self, npcs: &mut Vec<Npc>) {
        npcs.retain(|n| !matches!(n.id, 158 | 139));
        if self.recrutou(38) {
            let loja = &dados().tesouros;
            // A rotina 254 esconde o escavador enquanto procura.
            if !self.busca.is_some_and(|b| b.falta(self.dia) > 0) {
                loja.atores[0].inserir(npcs, false, None);
            }
            if self.recrutou(17) {
                loja.atores[1].inserir(npcs, false, None);
            }
        }
    }
}
fn encomendar(f: &mut Ficha, especial: bool) -> bool {
    let plano = &dados().tesouros.planos[especial as usize];
    if f.campanha.busca.is_some() || !f.campanha.recrutou(38) || f.dinheiro < plano.bits {
        return false;
    }
    f.dinheiro -= plano.bits;
    f.campanha.busca = Some(Busca {
        especial,
        partida: f.dia,
        sorte: f.campanha.sorteio(50) as u8,
    });
    true
}
fn retirar(f: &mut Ficha) -> Option<u8> {
    let busca = f.campanha.busca?;
    if busca.falta(f.dia) > 0 {
        return None;
    }
    let id = busca.item(f.campanha.recrutou(17));
    if !bolsa::mudar(f, id, 1) {
        return None;
    }
    f.campanha.busca = None;
    Some(id)
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Etapa {
    #[default]
    Fora,
    BoasVindas,
    Equipe,
    Convite,
    Pedido,
    Explicar,
    Precos,
    Chances,
    Repetir,
    Planos,
    Encontrou,
    Recebeu,
    Ajudante,
}
use Etapa::*;
fn falar(j: &mut Jogo, etapa: Etapa, msg: &str) {
    j.pc.tesouros = etapa;
    j.escolha = 0;
    j.dizer("Drimogemon", msg)
}
fn pedido(j: &mut Jogo) {
    falar(
        j,
        Pedido,
        "Quer que eu procure um tesouro? Posso explicar como funciona.",
    )
}
pub fn gabumon(j: &mut Jogo) {
    j.pc.resposta = None;
    j.pc.tesouros = Ajudante;
    j.dizer("Gabumon", &format!("Obrigado por vir, {}!", j.f.jogador))
}
pub fn abrir(j: &mut Jogo) {
    j.pc.resposta = None;
    if let Some(b) = j.f.campanha.busca {
        match b.falta(j.f.dia) {
            0 => falar(j, Encontrou, "Sabe de uma coisa? Encontramos um tesouro!"),
            1 => falar(j, Fora, "Ainda estou procurando. Volte amanhã!"),
            d => falar(
                j,
                Fora,
                &format!("Ainda estou procurando. Volte daqui a {d} dias!"),
            ),
        }
    } else if j.f.campanha.marcar(90) {
        falar(j, BoasVindas, &format!("Você veio, {}!", j.f.jogador))
    } else {
        pedido(j)
    }
}
fn opcoes(e: Etapa) -> Option<[&'static str; 3]> {
    match e {
        Pedido => Some(["Como funciona?", "Escolher plano", "Agora não"]),
        Repetir => Some(["Procurar tesouro", "Explicar de novo", "Agora não"]),
        Planos => Some(["Normal", "Especial", "Cancelar"]),
        _ => None,
    }
}
pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
    let e = j.pc.tesouros;
    if e == Fora {
        return false;
    }
    let menu = opcoes(e).is_some();
    if menu && k.nova(CIMA | BAIXO | ESQ | DIR) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { 2 } else { 1 }) % 3;
        s.efeito(0);
    }
    if !k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        return true;
    }
    s.efeito(1);
    let cancelar = k.nova(VOLTAR | COMPARAR);
    if cancelar || (menu && j.escolha == 2) {
        j.pc.tesouros = Fora;
        j.modo = Modo::Atlas;
        return true;
    }
    match e {
        BoasVindas=>falar(j,Equipe,"Somos caçadores de tesouros. Usamos nossas garras para encontrar o que está escondido debaixo da terra."),
        Equipe=>falar(j,Convite,"Pode confiar em mim para encontrar um tesouro!"),
        Convite=>pedido(j),
        Pedido|Repetir if (j.escolha==0)==(e==Pedido)=>falar(j,Explicar,"São dois planos. O preço depende de quantos dias vamos passar escavando."),
        Explicar=>{
            let [a,b]=&dados().tesouros.planos;
            falar(j,Precos,&format!("O normal custa {} Bits por {} dias de busca. O especial custa {} Bits por {} dias.",a.bits,a.dias,b.bits,b.dias))
        }
        Precos=>falar(j,Chances,"Com o plano especial, a chance de encontrar um tesouro raro é maior."),
        Chances=>falar(j,Repetir,"É isso. O que você quer fazer?"),
        Pedido|Repetir=>falar(j,Planos,"Escolha um plano!"),
        Planos=>{
            let especial=j.escolha==1;
            if encomendar(&mut j.f,especial) {
                let dias=dados().tesouros.planos[especial as usize].dias;
                falar(j,Fora,&format!("Volte daqui a {dias} dias para ver o que encontrei. Deseje-me sorte!"))
            } else {
                falar(j,Fora,"Você não tem Bits suficientes. Preciso de dinheiro para procurar tesouros.")
            }
        }
        Encontrou=>{
            if let Some(id)=retirar(&mut j.f) {
                j.pc.tesouros=Recebeu;
                j.dizer(&j.f.jogador.clone(),&format!("Recebi {}!",j.itens.nome(id)))
            } else {
                falar(j,Fora,"Abra espaço na mochila e volte para buscar o tesouro.")
            }
        }
        Recebeu=>falar(j,Fora,"Obrigado pela visita!"),
        Ajudante=>{
            j.pc.tesouros=Fora;
            j.dizer("Gabumon","Comecei a ajudar o Drimogemon. Sou muito bom em encontrar coisas!")
        }
        Fora=>unreachable!(),
    }
    true
}

pub fn desenhar(t: &mut Tela, j: &Jogo) -> bool {
    let Some(nomes) = opcoes(j.pc.tesouros) else {
        return false;
    };
    let planos = j.pc.tesouros == Planos;
    let x = 52;
    let w = if planos { 486 } else { 360 };
    t.painel(x, 207, w, 276);
    t.texto(
        x + 30,
        244,
        if planos {
            "Caça ao tesouro"
        } else {
            "Drimogemon"
        },
        21,
        MINT,
    );
    if planos {
        t.centro(
            x + w - 106,
            244,
            &format!("{} Bits", j.f.dinheiro),
            20,
            WHITE,
        );
    }
    for (i, nome) in nomes.iter().enumerate() {
        let y = 307 + 63 * i as i32;
        let sel = i == j.escolha;
        let cor = if sel { INK } else { WHITE };
        t.caixa(
            x + 16,
            y - 26,
            w - 32,
            52,
            14,
            if sel { SUN } else { NAVY },
            256,
        );
        t.texto(x + 34, y, nome, 20, cor);
        if planos && i < 2 {
            let p = &dados().tesouros.planos[i];
            t.centro(
                x + 211,
                y,
                &format!("{} dias", p.dias),
                19,
                if sel { INK } else { MINT },
            );
            t.centro(
                x + w - 106,
                y,
                &format!("{} Bits", p.bits),
                19,
                if sel && p.bits > j.f.dinheiro {
                    0x852813
                } else if !sel && p.bits > j.f.dinheiro {
                    0xff9986
                } else {
                    cor
                },
            );
        }
    }
    t.centro(
        640,
        653,
        "Setas    Escolher      X    Confirmar      C    Sair",
        19,
        SUN,
    );
    true
}

#[cfg(test)]
mod testes {
    use super::*;
    fn ficha() -> Ficha {
        let mut f = Ficha {
            original: true,
            dinheiro: 5000,
            bolsa: bolsa::vazia(),
            ..Default::default()
        };
        f.campanha.marcar(238);
        f
    }
    #[test]
    fn tabelas_e_ajuda_de_gabumon() {
        for (especial, raros, com_ajuda) in [(false, 3, 5), (true, 9, 18)] {
            let mut b = Busca {
                especial,
                partida: 1,
                sorte: 0,
            };
            for (ajuda, esperado) in [(false, raros), (true, com_ajuda)] {
                let mut achados = 0;
                for sorte in 0..50 {
                    b.sorte = sorte;
                    let id = b.item(ajuda);
                    assert!(matches!(id,3|6|9..=12|18..=21|23..=28|73|82|90));
                    if matches!(id, 23..=28 | 73 | 82 | 90) {
                        achados += 1
                    }
                }
                assert_eq!(achados, esperado);
            }
        }
    }

    #[test]
    fn tesouro_na_data_certa_uma_vez_mesmo_apos_salvar() {
        for (especial, dias, bits) in [(false, 3, 1000), (true, 10, 5000)] {
            let mut f = ficha();
            f.dinheiro = bits - 1;
            assert!(!encomendar(&mut f, especial));
            assert_eq!(f.dinheiro, bits - 1);
            f.dinheiro = bits + 5000;
            assert!(encomendar(&mut f, especial));
            assert!(!encomendar(&mut f, false));
            assert_eq!(f.dinheiro, 5000);
            let reserva = f.campanha.busca.unwrap();
            f.dia += dias - 1;
            assert_eq!(retirar(&mut f), None);
            f = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
            assert_eq!(f.campanha.busca, Some(reserva));
            f.campanha.marcar(217);
            let id = reserva.item(true);
            f.dia += 1;
            assert!(bolsa::mudar(&mut f, id, 99));
            assert_eq!(retirar(&mut f), None);
            assert_eq!(f.campanha.busca, Some(reserva));
            assert!(bolsa::mudar(&mut f, id, -1));
            assert_eq!(retirar(&mut f), Some(id));
            assert_eq!(retirar(&mut f), None);
            assert_eq!(bolsa::quantidade(&f, id), 99);
            assert!(encomendar(&mut f, especial));
        }
    }
    #[test]
    fn mochila_cheia_conserva_a_encomenda() {
        let mut f = ficha();
        let id = 90;
        f.comida = 0;
        for item in 0..10 {
            assert!(bolsa::mudar(&mut f, item, 1));
        }
        f.campanha.busca = Some(Busca {
            partida: 1,
            sorte: 0,
            especial: false,
        });
        f.dia = 4;
        assert_eq!(retirar(&mut f), None);
        assert!(f.campanha.busca.is_some());
        assert!(bolsa::mudar(&mut f, 0, -1));
        assert_eq!(retirar(&mut f), Some(id));
        assert_eq!(bolsa::quantidade(&f, id), 1);
        assert_eq!(retirar(&mut f), None)
    }

    #[test]
    fn escavador_retorna_e_ajudante_fica() {
        let mut f = ficha();
        let mut ns = Vec::new();
        f.campanha.campo(209, 81, 1);
        f.campanha.povoar_hora(209, 13, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), vec![158]);
        f.campanha.marcar(217);
        assert!(encomendar(&mut f, false));
        f.campanha.campo(209, 81, 3);
        f.campanha.povoar_hora(209, 13, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), vec![139]);
        f.campanha.campo(209, 81, 4);
        f.campanha.povoar_hora(209, 13, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), vec![158, 139]);
    }
}
