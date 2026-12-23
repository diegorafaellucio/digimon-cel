//! Pontos de venda em TROP00 e GIAS05. Valores e produtos vêm de DG.SCN.
use crate::{
    bolsa,
    janela::*,
    jogo::{Jogo, Modo},
    som::Som,
    tela::*,
};
use serde::Deserialize;

#[derive(Deserialize, Clone, Copy)]
pub struct Maquina {
    pub area: usize,
    pub celula: u8,
    precos: [i32; 2],
    pm: Option<[i32; 2]>,
    itens: Option<[u8; 2]>,
    bonus: Option<(u32, u8)>,
}

impl Maquina {
    pub fn dica(self) -> &'static str {
        if self.pm.is_some() {
            "X    Recuperar PM"
        } else {
            "X    Máquina de vendas"
        }
    }
    fn titulo(self) -> &'static str {
        if self.pm.is_some() {
            "Recuperação de PM"
        } else {
            "Máquina de vendas"
        }
    }
    pub fn abrir(self, j: &mut Jogo) {
        j.pc.maquina = Some(self);
        j.pc.resposta = None;
        j.escolha = 0;
        let texto = if self.pm.is_some() {
            format!(
                "{} tem {} de {} PM. Quanto deseja recuperar?",
                j.f.parceiro,
                j.f.pm.max(0),
                j.f.criacao.atributos[1]
            )
        } else if self.area == 8 {
            "Nossa, que caro! Quer comprar alguma coisa?".into()
        } else {
            "Esta máquina também sorteia prêmios. Quer comprar alguma coisa?".into()
        };
        j.dizer(self.titulo(), &texto)
    }
    fn comprar(self, j: &mut Jogo, i: usize) -> String {
        let preco = self.precos[i];
        if j.f.dinheiro < preco {
            return "Não tenho Bits suficientes.".into();
        }
        if let Some(pm) = self.pm {
            let antes = j.f.pm.max(0);
            let total = j.f.criacao.atributos[1];
            // No disco o débito é fixo, mesmo quando falta menos que a carga.
            j.f.pm = (antes + pm[i]).min(total);
            j.f.dinheiro -= preco;
            return format!(
                "PM +{}     {} / {} PM     •     Saldo de {} Bits",
                j.f.pm - antes,
                j.f.pm,
                total,
                j.f.dinheiro
            );
        }
        let id = self.itens.unwrap()[i];
        if !bolsa::mudar(&mut j.f, id, 1) {
            return "Não há espaço na mochila.".into();
        }
        j.f.dinheiro -= preco;
        let mut texto = format!("{}   +1", j.itens.nome(id));
        if let Some((limite, premio)) = self.bonus {
            if j.f.campanha.sorteio(100) < limite {
                if bolsa::mudar(&mut j.f, premio, 1) {
                    texto += &format!("     •     Prêmio! {}   +1", j.itens.nome(premio))
                } else {
                    texto += "     •     Sem espaço para o prêmio."
                }
            }
        }
        texto
    }
}
pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
    let Some(m) = j.pc.maquina else { return false };
    if k.nova(CIMA | BAIXO | ESQ | DIR) {
        j.escolha = (j.escolha + if k.nova(ESQ | CIMA) { 2 } else { 1 }) % 3;
        s.efeito(0)
    }
    if k.nova(VOLTAR | COMPARAR | CLICK | OK) {
        j.pc.maquina = None;
        if k.nova(VOLTAR | COMPARAR) || j.escolha >= 2 {
            j.modo = Modo::Atlas
        } else {
            let txt = m.comprar(j, j.escolha);
            j.dizer(m.titulo(), &txt)
        }
        s.efeito(1);
    }
    true
}
pub fn desenhar(t: &mut Tela, j: &Jogo) -> bool {
    let Some(m) = j.pc.maquina else { return false };
    let x = if m.pm.is_some() { 126 } else { 686 };
    t.painel(x, 207, 468, 276);
    t.texto(x + 28, 244, "Saldo", 20, MINT);
    t.centro(x + 357, 244, &format!("{} Bits", j.f.dinheiro), 20, WHITE);
    for i in 0..3 {
        let y = 307 + 63 * i as i32;
        let sel = i == j.escolha;
        let cor = if sel { INK } else { WHITE };
        t.caixa(
            x + 16,
            y - 26,
            436,
            52,
            14,
            if sel { SUN } else { NAVY },
            256,
        );
        if i == 2 {
            t.texto(x + 36, y, "Cancelar", 20, cor);
            continue;
        }
        let id = m.itens.map_or(4 + i as u8, |ids| ids[i]);
        bolsa::icone(t, x + 50, y, id, 20);
        let rotulo = if let Some(q) = m.pm {
            format!("+{} PM", q[i])
        } else {
            j.itens.nome(id).into()
        };
        t.texto(x + 88, y, &rotulo, 20, cor);
        t.centro(
            x + 363,
            y,
            &format!("{} Bits", m.precos[i]),
            18,
            if !sel && j.f.dinheiro < m.precos[i] {
                0xff9986
            } else {
                cor
            },
        );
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
    fn preparar(id: usize) -> (Jogo, Maquina) {
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&d, Default::default());
        j.f.original = true;
        j.f.bolsa = bolsa::vazia();
        j.f.campanha.campo(id, 81, 1);
        j.preparar(true);
        let m = j.f.campanha.maquina().unwrap();
        (j, m)
    }
    #[test]
    fn maquina_pm_custo_e_limite() {
        let (mut j, m) = preparar(11);
        j.f.dinheiro = 1999;
        j.f.pm = 50;
        m.comprar(&mut j, 0);
        assert_eq!((j.f.pm, j.f.dinheiro), (150, 1799));
        m.comprar(&mut j, 1);
        assert_eq!((j.f.pm, j.f.dinheiro), (150, 1799));
        j.f.dinheiro += 1;
        m.comprar(&mut j, 1);
        assert_eq!((j.f.pm, j.f.dinheiro), (j.f.criacao.atributos[1], 0));
    }
    #[test]
    fn maquina_savana_pilha_cheia_e_premio() {
        let (mut j, m) = preparar(74);
        j.f.dinheiro = 700;
        assert!(bolsa::mudar(&mut j.f, 0, 99));
        m.comprar(&mut j, 0);
        assert_eq!(j.f.dinheiro, 700);
        // Ensaio com o sorteio fixado para verificar o crédito do brinde.
        let premiada = Maquina {
            bonus: Some((100, 7)),
            ..m
        };
        premiada.comprar(&mut j, 1);
        assert_eq!(bolsa::quantidade(&j.f, 32), 1);
        assert_eq!(bolsa::quantidade(&j.f, 7), 1);
        assert_eq!(j.f.dinheiro, 200);
        assert!(bolsa::mudar(&mut j.f, 0, -1));
        m.comprar(&mut j, 0);
        assert_eq!((j.f.dinheiro, bolsa::quantidade(&j.f, 0)), (0, 99));
    }
}
