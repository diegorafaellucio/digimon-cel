//! Interações da horta e da planta da Selva Tropical.
use crate::{
    bolsa,
    campanha::PontoVerde,
    janela::*,
    jogo::{Jogo, Modo},
    original,
    som::Som,
    tela::*,
};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Etapa {
    #[default]
    Fora,
    Perguntar,
    Oferta,
    Socorrer,
    Curativo,
    Legumes,
    Vender,
    Comprar,
    Continuar,
}

pub(crate) fn lista(j: &Jogo) -> Vec<u8> {
    if matches!(j.pc.feira, Etapa::Oferta | Etapa::Curativo) {
        j.f.ordem_itens
            .iter()
            .copied()
            .filter(|&id| id != 255 && bolsa::quantidade(&j.f, id) > 0)
            .collect()
    } else if j.f.campanha.recrutou(25) {
        vec![41, 42]
    } else {
        vec![39]
    }
}
pub fn colher(j: &mut Jogo, placa: bool) {
    crate::portas::colher(j, placa);
    if j.f.original
        && j.f.colheu == j.f.dia
        && (j.f.campanha.recrutou(46) || j.f.campanha.recrutou(25))
    {
        j.pc.feira = Etapa::Vender;
    }
}
pub fn iniciar(j: &mut Jogo, p: PontoVerde) {
    crate::campanha::iniciar_vegiemon(j, p);
}
fn sair(j: &mut Jogo) {
    j.pc.feira = Etapa::Fora;
    j.modo = Modo::Atlas;
    j.escolha = 0;
}
fn compra(j: &mut Jogo) {
    j.pc.feira = Etapa::Comprar;
    j.escolha = 0;
    j.dizer(
        if j.f.campanha.recrutou(25) {
            "Vegiemon"
        } else {
            "Palmon"
        },
        "O que vai levar? Cada unidade custa 500 Bits.",
    );
}
fn entregar(j: &mut Jogo, id: Option<u8>) {
    let id = id.filter(|&i| bolsa::quantidade(&j.f, i) > 0);
    if j.f.campanha.medicar(id) {
        bolsa::mudar(&mut j.f, id.unwrap(), -1);
    }
    j.pc.feira = Etapa::Fora;
    j.escolha = 0;
    if !original::continuacao(j) {
        sair(j)
    }
}
pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
    use Etapa::*;
    let fase = j.pc.feira;
    if fase == Fora || j.f.campanha.mais_falas() {
        return false;
    }
    let ok = k.nova(OK | CLICK);
    let nao = k.nova(COMPARAR | VOLTAR);
    if fase == Socorrer {
        if ok || nao {
            j.pc.feira = Curativo;
            j.escolha = 0;
            if nao || lista(j).is_empty() {
                entregar(j, None)
            } else {
                j.dizer(&j.f.jogador.clone(), "Qual item vou entregar a Unimon?")
            }
        }
        return true;
    }
    if matches!(fase, Comprar | Curativo) {
        let v = lista(j);
        if nao || v.is_empty() {
            if fase == Curativo {
                entregar(j, None)
            } else {
                sair(j)
            }
            return true;
        }
        if k.nova(ESQ | CIMA | DIR | BAIXO) {
            j.escolha = (j.escolha + if k.nova(ESQ | CIMA) { v.len() - 1 } else { 1 }) % v.len();
            s.efeito(0);
        }
        if ok {
            let id = v[j.escolha % v.len()];
            if fase == Curativo {
                entregar(j, Some(id))
            } else {
                let texto = if j.f.dinheiro < 500 {
                    "Você não tem Bits suficientes.".to_owned()
                } else if !bolsa::receber(&mut j.f, id, 1) {
                    "Não há espaço na mochila.".to_owned()
                } else {
                    j.f.dinheiro -= 500;
                    s.efeito(2);
                    format!("Você comprou {}. Quer mais alguma coisa?", j.itens.nome(id))
                };
                j.fala = texto;
                j.pc.feira = Continuar;
            }
        }
        return true;
    }
    if !ok && !nao {
        return true;
    }
    match fase {
        Vender | Continuar => {
            if nao {
                sair(j)
            } else {
                compra(j)
            }
        }
        _ => {}
    }
    s.efeito(1);
    true
}
pub fn desenhar(t: &mut Tela, j: &Jogo) -> bool {
    use Etapa::*;
    if j.pc.feira == Fora || j.f.campanha.mais_falas() {
        return false;
    }
    let msg = match j.pc.feira {
        Vender => "X    Ver produtos      C    Sair",
        Continuar => "X    Comprar mais      C    Sair",
        Perguntar => "X    Sim      C    Não",
        Legumes => "X    Gosto      C    Não gosto",
        Socorrer => "X    Abrir mochila      C    Voltar depois",
        Oferta | Comprar | Curativo => {
            let compra = j.pc.feira == Comprar;
            let v = lista(j);
            let ini = j.escolha / 6 * 6;
            let y0 = if compra {
                55
            } else {
                389 - 55 * (v.len() - ini).min(6) as i32
            };
            let fim = if compra {
                y0 + 88 + 55 * v.len() as i32
            } else {
                477
            };
            // Na trilha, Unimon ocupa o meio da tela. Abra a mochila na lateral.
            let (x, largura) = if j.pc.feira == Curativo {
                (52, 472)
            } else {
                (288, 704)
            };
            let direita = x + largura;
            t.painel(x, y0, largura, fim - y0);
            t.texto(
                x + 43,
                y0 + 39,
                if compra { "Horta" } else { "Mochila" },
                23,
                MINT,
            );
            if compra {
                t.texto(
                    direita - 186,
                    y0 + 39,
                    &format!("{} Bits", j.f.dinheiro),
                    18,
                    WHITE,
                );
            }
            if !compra && v.len() > 6 {
                t.texto(
                    direita - 109,
                    y0 + 39,
                    &format!("{} / {}", ini / 6 + 1, v.len().div_ceil(6)),
                    18,
                    WHITE,
                );
            }
            for (i, &id) in v.iter().enumerate().skip(ini).take(6) {
                let y = y0 + 90 + 55 * (i - ini) as i32;
                let sel = i == j.escolha;
                t.caixa(
                    x + 27,
                    y - 25,
                    largura - 54,
                    50,
                    10,
                    if sel { SUN } else { NAVY },
                    256,
                );
                let tinta = if sel { INK } else { WHITE };
                bolsa::icone(t, x + 67, y, id, 23);
                t.texto(
                    x + 110,
                    y,
                    j.itens.nome(id),
                    if j.pc.feira == Curativo { 18 } else { 21 },
                    tinta,
                );
                t.texto(
                    direita - if compra { 169 } else { 109 },
                    y,
                    &if compra {
                        "500 Bits".into()
                    } else {
                        format!("× {}", bolsa::quantidade(&j.f, id))
                    },
                    19,
                    tinta,
                )
            }
            "Setas    Escolher      X    Confirmar      C    Sair"
        }
        Fora => return false,
    };
    t.centro(640, 653, msg, 19, SUN);
    true
}
#[cfg(test)]
mod testes {
    use super::*;
    use std::path::Path;
    fn base() -> Jogo {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, dir.join("sem-gravar.tmp"));
        j.f.original = true;
        j.f.dia = 15;
        j.f.bolsa = bolsa::vazia();
        j.f.comida = 0;
        j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[246,86]})).unwrap();
        j.f.campanha.campo(204, 0, 15);
        j.preparar(true);
        j
    }
    fn colher_fruta(j:&mut Jogo, indice:u8) {
        use crate::campanha::{CenaVegiemon::Planta,animar_vegiemon};
        let mut s=Som::silencioso();
        let antes=j.f.dia_fruta;
        let k=Teclas{novas:OK,..Default::default()};
        iniciar(j,PontoVerde::Fruta);
        assert_eq!(j.f.campanha.fala_vegiemon(), Some((Planta,0)));
        assert!(animar_vegiemon(j,k,0.05,&mut s));
        assert_eq!(j.f.campanha.fala_vegiemon(), Some((Planta,indice)));
        assert_eq!(j.f.dia_fruta,antes);
        assert!(animar_vegiemon(j,k,0.05,&mut s));
        assert!(j.f.campanha.fala_vegiemon().is_none());
    }
    #[test]
    fn repetir_colheita_com_espaco_e_preservar_ao_salvar() {
        let mut j = base();
        for id in 0..10 {
            assert!(bolsa::receber(&mut j.f, id, 1));
        }
        colher_fruta(&mut j,2);
        assert_eq!(j.f.dia_fruta, 0);
        assert_eq!(bolsa::quantidade(&j.f, 121), 0);
        assert!(bolsa::mudar(&mut j.f, 0, -1));
        colher_fruta(&mut j,1);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        iniciar(&mut j, PontoVerde::Fruta);
        assert_eq!(j.f.dia_fruta, 15);
        assert_eq!(bolsa::quantidade(&j.f, 121), 1);
        j.f.campanha.campo(204, 0, 45);
        j.f.dia = 45;
        colher_fruta(&mut j,1);
        assert_eq!(bolsa::quantidade(&j.f, 121), 2);
    }
    #[test]
    fn planta_em_campo_recupera_pm_uma_vez() {
        let mut j = base();
        let mut s = Som::silencioso();
        colher_fruta(&mut j,1);
        assert!(bolsa::usar(&mut j, 121, &mut s).is_err());
        j.f.criacao.atributos[1] = 1800;
        j.f.pm = 40;
        assert!(bolsa::usar(&mut j, 121, &mut s).is_ok());
        assert_eq!(j.f.pm, 1040);
        assert_eq!(bolsa::quantidade(&j.f, 121), 0);
        assert!(!j.f.campanha.planta_madura(j.f.dia_fruta));
    }
    #[test]
    fn palmon_cobra_somente_se_entregar() {
        let mut j = base();
        let mut s = Som::silencioso();
        let ok = Teclas {
            novas: OK,
            ..Default::default()
        };
        j.f.dinheiro = 500;
        assert!(bolsa::receber(&mut j.f, 39, 99));
        compra(&mut j);
        atualizar(&mut j, ok, &mut s);
        assert_eq!(j.f.dinheiro, 500);
        assert!(bolsa::mudar(&mut j.f, 39, -1));
        compra(&mut j);
        atualizar(&mut j, ok, &mut s);
        assert_eq!(j.f.dinheiro, 0);
        assert_eq!(bolsa::quantidade(&j.f, 39), 99);
    }
}
