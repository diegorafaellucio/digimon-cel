//! O consultório é uma conversa, sem interromper a partida com o menu da loja.
use crate::{
    bolsa,
    janela::*,
    jogo::{Jogo, Modo},
    original,
    som::Som,
    tela::*,
};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Consulta {
    #[default]
    Fora,
    Atendimento,
    Farmacia,
    Repouso,
}

fn dizer(j: &mut Jogo, indices: &[usize], etapa: Consulta) {
    j.pc.consulta = etapa;
    j.escolha = 0;
    j.f.campanha.clinica_falas(indices);
    if !original::continuacao(j) {
        j.modo = Modo::Atlas
    }
}

pub fn iniciar(j: &mut Jogo) {
    if !j.f.campanha.consultar() {
        return;
    }
    j.pc.resposta = None;
    if j.f.ferido() || j.f.doente() {
        let pouco = j.f.dinheiro < 300;
        if j.f.tratar(true).is_ok() {
            j.f.dinheiro = (j.f.dinheiro - 300).max(0);
            j.f.criacao.cansaco = j.f.criacao.cansaco.min(50);
        }
        dizer(
            j,
            if pouco { &[2, 3, 4, 5] } else { &[2, 3, 5] },
            Consulta::Fora,
        );
    } else {
        dizer(j, &[6], Consulta::Atendimento)
    }
}

fn comprar(j: &mut Jogo, k: usize) {
    let (id, preco, erro) = [(13, 400, 24), (14, 1200, 26)][k];
    if j.f.dinheiro < preco {
        dizer(j, &[erro, 28], Consulta::Atendimento)
    } else if !bolsa::mudar(&mut j.f, id, 1) {
        dizer(j, &[erro + 1], Consulta::Fora)
    } else {
        j.f.dinheiro -= preco;
        let nome = j.itens.nome(id);
        j.fala = format!("{nome}   +1");
        j.autor = "Centarumon".into();
        j.f.campanha.clinica_falas(&[28]);
        j.escolha = 0;
        j.pc.consulta = Consulta::Atendimento;
    }
}

fn alta(j: &mut Jogo) {
    let dica = j.f.campanha.sorteio(10) as usize;
    if dica < 6 {
        dizer(j, &[17, 18 + dica], Consulta::Fora)
    } else {
        dizer(j, &[17], Consulta::Fora)
    }
}

pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) -> bool {
    use Consulta::*;
    let etapa = j.pc.consulta;
    if etapa == Fora || j.f.campanha.mais_falas() {
        return false;
    }
    let voltar = k.nova(VOLTAR | COMPARAR);
    if etapa != Repouso && k.nova(ESQ | DIR | CIMA | BAIXO) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { 2 } else { 1 }) % 3;
        s.efeito(0)
    }
    if !voltar && !k.nova(OK | CLICK) {
        return true;
    }
    s.efeito(1);
    let opcao = if voltar { 2 } else { j.escolha };
    match (etapa, opcao) {
        (Repouso, _) => {
            j.f.repouso_clinica();
            j.pc.leito = true;
            dizer(j, &[12, 13], Atendimento);
        }
        (Atendimento, 0) => {
            let fala = match j.f.criacao.cansaco {
                80.. => 8,
                50.. => 9,
                20.. => 10,
                _ => 11,
            };
            dizer(j, &[fala], Repouso)
        }
        (Atendimento, 1) => dizer(j, &[15], Farmacia),
        (Farmacia, 0 | 1) => comprar(j, opcao),
        _ => alta(j),
    }
    true
}
pub fn desenhar(t: &mut Tela, j: &Jogo) -> bool {
    let compra = j.pc.consulta == Consulta::Farmacia;
    if j.f.campanha.mais_falas() || (!compra && j.pc.consulta != Consulta::Atendimento) {
        return false;
    }
    // Na clínica o atendente e o jogador ficam na metade inferior da
    // imagem. A fala e as três ações cabem juntas acima dos dois.
    let x = 738;
    t.painel(80, 36, 1120, 256);
    t.caixa(714, 62, 2, 204, 1, 0x32536c, 256);
    t.texto(119, 88, &j.autor, 27, MINT);
    t.texto(119, 145, &j.fala, 22, WHITE);
    for (esq, largura, tecla, comando) in [
        (119, 67, "Setas", "Escolher"),
        (314, 36, "X", "Confirmar"),
        (510, 36, "C", "Sair"),
    ] {
        t.caixa(esq, 220, largura, 34, 8, 0x22415c, 256);
        t.centro(esq + largura / 2, 237, tecla, 17, SUN);
        t.texto(esq + largura + 10, 237, comando, 17, LIGHT);
    }
    t.texto(x + 18, 75, if compra { "Farmácia" } else { "Clínica" }, 23, MINT);
    t.centro(x + 350, 75, &format!("{} Bits", j.f.dinheiro), 18, WHITE);
    for (i, nome) in (if compra {
        ["Bandagem", "Remédio", "Não comprar"]
    } else {
        ["Descansar", "Comprar remédio", "Nada"]
    })
    .into_iter()
    .enumerate()
    {
        let y = 130 + i as i32 * 57;
        let sel = i == j.escolha;
        t.caixa(
            x + 18,
            y - 24,
            406,
            48,
            13,
            if sel { SUN } else { NAVY },
            256,
        );
        let cor = if sel { INK } else { WHITE };
        let item = compra && i < 2;
        if item {
            bolsa::icone(t, x + 50, y, 13 + i as u8, 20);
            t.centro(
                x + 355,
                y,
                if i == 0 { "400 Bits" } else { "1.200 Bits" },
                18,
                cor,
            );
        }
        t.texto(x + if item { 85 } else { 42 }, y, nome, 20, cor);
        if !compra && i == 0 {
            t.centro(x + 355, y, "1 hora", 18, cor)
        }
    }

    true
}

#[cfg(test)]
mod testes {
    use super::*;
    fn paciente(bits: i32) -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[236]})).unwrap();
        j.f.campanha.campo(213, 0, 1);
        j.f.bolsa = bolsa::vazia();
        j.f.dinheiro = bits;
        j.preparar(true);
        j
    }
    #[test]
    fn consulta_e_farmacia_deixam_os_personagens_visiveis() {
        let mut j = paciente(2100);
        let mut t = Tela::nova();
        let cor = 0x282532;
        j.modo = Modo::Conversa;
        for etapa in [Consulta::Atendimento, Consulta::Farmacia] {
            j.pc.consulta = etapa;
            j.autor = "Centarumon".into();
            j.fala = "Seu Digimon parece bem. De que precisa?".into();
            for escolha in 0..3 {
                j.escolha = escolha;
                t.px.fill(cor);
                crate::interface::conversa(&mut t, &j);
                assert!(t.px[300 * W..].iter().all(|&v| v == cor));
                for i in 0..3 {
                    let selecionada = (130 + 57 * i) * W + 764;
                    assert_eq!(t.px[selecionada], if i == escolha { SUN } else { NAVY });
                }
            }
        }
    }

    #[test]
    fn pagamento_so_apos_entrega() {
        let mut j = paciente(399);
        comprar(&mut j, 0);
        assert_eq!((j.f.dinheiro, bolsa::quantidade(&j.f, 13)), (399, 0));
        assert_eq!(j.pc.consulta, Consulta::Atendimento);
        let mut j = paciente(1200);
        assert!(bolsa::mudar(&mut j.f, 13, 99));
        comprar(&mut j, 0);
        assert_eq!((j.f.dinheiro, bolsa::quantidade(&j.f, 13)), (1200, 99));
        assert_eq!(j.pc.consulta, Consulta::Fora);
    }
    #[test]
    fn atendimento_mesmo_com_poucos_bits() {
        for (saldo, resto) in [(120, 0), (0, 0), (380, 80)] {
            let mut j = paciente(saldo);
            let mut dados = serde_json::to_value(&j.f.criacao).unwrap();
            dados["saude"]["doente"] = true.into();
            j.f.criacao = serde_json::from_value(dados).unwrap();
            assert!(j.f.doente());
            iniciar(&mut j);
            assert!(!j.f.doente());
            assert_eq!(j.f.dinheiro, resto);
        }
    }
}
