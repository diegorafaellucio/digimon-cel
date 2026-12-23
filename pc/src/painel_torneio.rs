// O quadro das chaves segue a placa sobre o balcão de BETL02.
fn broche(t: &mut Tela, x: i32, y: i32, escala: f32) {
    let mut p = crate::icones::Paint {
        tela: t,
        x: x as f32,
        y: y as f32,
        s: escala,
    };
    p.dot(0., 0., 32., 0x2d5466);
    p.dot(0., 0., 29.8, 0x0c253d);
    for d in [-1., 1.] {
        for h in [-5., 5., 14.] {
            p.line(10. * d, h, 20. * d, h + 1., 3., SUN);
            p.line(20. * d, h + 1., 22. * d, h - 3., 3., SUN);
        }
        p.line(4. * d, -6., 11. * d, -16., 5., SUN);
        p.line(11. * d, -16., 8. * d, -22., 4., SUN);
        p.line(8. * d, -22., 5. * d, -19., 3., WHITE);
    }
    p.ellipse(0., -6., 10., 8., SUN);
    p.ellipse(0., 8., 16., 16., INK);
    p.ellipse(0., 7., 13., 14., 0x178f8a);
    p.ellipse(-1., 5., 11., 11., MINT);
    p.line(0., -5., 0., 20., 3., INK);
    p.dot(-6., 3., 3., WHITE);
}
fn opcoes(t: &mut Tela, sel: usize, nomes: [&str; 2]) {
    for (i, nome) in nomes.iter().enumerate() {
        let y = 458 + 54 * i as i32;
        let ativa = i == sel;
        t.caixa(94, y, 452, 48, 13, if ativa { SUN } else { NAVY }, 256);
        let cor = if ativa { INK } else { WHITE };
        t.texto(116, y + 24, nome, 21, cor);
        if ativa {
            t.caixa(492, y + 8, 35, 32, 9, INK, 256);
            t.centro(509, y + 24, "X", 18, SUN);
        }
    }
}
fn recepcao(t: &mut Tela, j: &Jogo, p: Pergunta, sel: usize) {
    use Pergunta::*;
    t.painel(62, 96, 516, 528);
    broche(t, 126, 161, 1.06);
    t.texto(182, 141, "DIA 22    /    COLISEU", 16, MINT);
    t.texto(182, 177, "Copa dos Besouros", 29, WHITE);
    t.caixa(94, 221, 452, 2, 0, 0x35516a, 256);
    if p == Regras {
        for (i, (a, b)) in [
            ("Entrada", "Das 10h às 22h59"),
            ("Eliminatórias", "8 inscritos, 3 rodadas"),
            ("Combate", "99 segundos, sem itens"),
            ("Recuperação", "20% dos PV e PM máximos"),
            ("Prêmio", "Pérola de besouro e 5.000 Bits"),
        ]
        .iter()
        .enumerate()
        {
            let y = 256 + i as i32 * 39;
            t.texto(97, y, a, 17, MINT);
            t.texto(243, y, b, 17, WHITE);
        }
    } else {
        t.caixa(94, 248, 452, 88, 16, 0x173751, 256);
        t.texto(
            116,
            275,
            if p == Cancelar {
                "INSCRIÇÃO CONFIRMADA"
            } else {
                "SEU PARCEIRO"
            },
            15,
            MINT,
        );
        t.texto(116, 309, j.nome(j.f.amigo), 24, WHITE);
        let (a, b) = match p {
            Explicar => (
                "Bem-vindos! A inscrição é gratuita.",
                "Quer conhecer as regras da copa?",
            ),
            Cancelar => ("Sua vaga já está reservada.", "Quer cancelar a inscrição?"),
            _ => (
                "Entre no dia 22, das 10h às 22h59.",
                "Quer inscrever seu parceiro?",
            ),
        };
        t.texto(96, 378, a, 20, LIGHT);
        t.texto(96, 411, b, 20, WHITE);
    }
    opcoes(
        t,
        sel,
        match p {
            Explicar => ["Ver as regras", "Já conheço as regras"],
            Cancelar => ["Manter minha vaga", "Cancelar inscrição"],
            _ => ["Inscrever parceiro", "Agora não"],
        },
    );
    t.texto(98, 591, "C    Voltar", 16, LIGHT);
}
fn tabela(t: &mut Tela, j: &Jogo, c: &Chave, fim: Option<(i32, u8)>) {
    t.dim(0x051125, 105);
    t.painel(40, 42, 1200, 636);
    if let Some(id) = c.cidade {
        trofeu(t, 113, 108, 1.21);
        let dia =
            j.f.campanha
                .inscricao
                .map(|i| (i.dia - 1) % 30 + 1)
                .unwrap_or(c.dia);
        t.texto(
            177,
            89,
            &format!("DIA {dia}    /    CIDADE ARQUIVO"),
            16,
            MINT,
        );
        t.texto(177, 125, nomedacopa(id), 32, WHITE);
    } else {
        broche(t, 113, 108, 1.21);
        t.texto(177, 89, "DIA 22    /    TERRA DOS BESOUROS", 16, MINT);
        t.texto(177, 125, "Copa dos Besouros", 32, WHITE);
    }
    t.caixa(80, 166, 1120, 2, 0, 0x32516a, 256);
    if fim.is_some() {
        t.texto(939, 89, "CAMPEÃO", 16, SUN);
        t.texto(939, 124, j.nome(c.fases[3][0]), 24, WHITE);
    } else {
        for (i, (titulo, v, max, cor)) in [
            ("PV", j.f.pv, j.f.max, 0xff7488),
            ("PM", j.f.pm, j.f.criacao.atributos[1], 0x58cdff),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 93 + 31 * i as i32;
            t.texto(858, y, titulo, 17, cor);
            t.barra(904, y - 5, 200, 11, v as f32 / max.max(1) as f32, cor);
            t.centro(1154, y, &v.to_string(), 21, WHITE);
        }
    }
    let rival = if fim.is_none() { c.rival() } else { 0 };
    let slot = |t: &mut Tela, x: i32, y: i32, w: i32, k: usize, i: usize| {
        let id = c.fases[k][i];
        let eu = id != 0 && k <= c.vitorias && i == c.vaga >> k;
        let atual = k == c.rodada;
        let fora = id != 0 && k < c.rodada && c.vencedores[k][i / 2] != i;
        let cor = if fora {
            0x162941
        } else if eu {
            0x184d56
        } else {
            NAVY
        };
        let moldura = if !fora && eu {
            MINT
        } else if atual && i == ((c.vaga >> k) ^ 1) {
            SUN
        } else {
            cor
        };
        t.caixa(x, y - 27, w, 54, 13, moldura, 256);
        t.caixa(x + 2, y - 25, w - 4, 50, 11, cor, 256);
        let texto = if id == 0 { "—" } else { j.nome(id) };
        t.centro(
            x + w / 2,
            y,
            texto,
            if texto.chars().count() > 12 { 17 } else { 20 },
            if fora || id == 0 {
                0x86a4b8
            } else if eu {
                MINT
            } else {
                WHITE
            },
        );
    };
    let linha = 0x426580;
    for lado in 0..2 {
        let inv = lado == 1;
        let x = if inv { 1004 } else { 72 };
        let meio = if inv { 790 } else { 302 };
        let chave = if inv { 991 } else { 289 };
        for (cx, nome) in [(x + 102, "QUARTAS"), (meio + 94, "SEMIFINAL")] {
            t.centro(cx, 199, nome, 15, LIGHT);
        }
        for i in 0..4 {
            let y = 256 + i * 83;
            let ramo = if inv { chave } else { x + 204 };
            t.caixa(ramo, y - 1, 13, 3, 0, linha, 256);
            if i % 2 == 0 {
                t.caixa(chave - 1, y, 3, 83, 0, linha, 256);
                t.caixa(
                    if inv { meio + 188 } else { chave },
                    y + 40,
                    13,
                    3,
                    0,
                    linha,
                    256,
                );
                slot(t, meio, y + 41, 188, 1, (lado * 2 + i / 2) as usize);
            }
            slot(t, x, y, 204, 0, (lado * 4 + i) as usize);
        }
        let cotovelo = if inv { 767 } else { 513 };
        t.caixa(cotovelo - 1, 297, 3, 166, 0, linha, 256);
        for y in [297, 463] {
            t.caixa(
                if inv { cotovelo } else { 490 },
                y - 1,
                23,
                3,
                0,
                linha,
                256,
            );
        }
        t.caixa(if inv { 744 } else { cotovelo }, 379, 23, 3, 0, linha, 256);
        t.caixa(
            if inv { 742 } else { 536 },
            if inv { 380 } else { 323 },
            3,
            59,
            0,
            linha,
            256,
        );
    }
    t.centro(640, 247, "FINAL", 18, SUN);
    slot(t, 532, 319, 216, 2, 0);
    slot(t, 532, 441, 216, 2, 1);
    t.centro(640, 380, "VS", 25, SUN);
    t.caixa(80, 554, 1120, 2, 0, 0x32516a, 256);
    let botao = if let Some((bits, item)) = fim {
        bolsa::icone(t, 116, 615, item, 28);
        t.texto(
            168,
            597,
            match c.vitorias {
                3 => "Campeão da copa",
                2 => "Vice-campeão",
                _ => "Prêmio de participação",
            },
            21,
            SUN,
        );
        let premio = if bits > 0 {
            format!("{}   +   {bits} Bits", j.itens.nome(item))
        } else {
            j.itens.nome(item).into()
        };
        let n = j.f.campanha.lote_arena.unwrap_or(1);
        let premio = if n > 1 {
            format!("{} ×{n}   +   {bits} Bits", j.itens.nome(item))
        } else {
            premio
        };
        t.texto(168, 632, &premio, 22, WHITE);
        "Receber prêmio"
    } else {
        t.texto(
            84,
            597,
            ["Quartas de final", "Semifinal", "Final"][c.rodada],
            19,
            MINT,
        );
        t.texto(
            84,
            632,
            &format!("{}     ×     {}", j.nome(c.jogador), j.nome(rival)),
            25,
            WHITE,
        );
        "Iniciar luta"
    };
    t.caixa(899, 588, 290, 58, 14, SUN, 256);
    t.caixa(918, 600, 35, 34, 10, INK, 256);
    t.centro(935, 617, "X", 19, SUN);
    t.centro(1065, 617, botao, 22, INK);
}
pub fn painel(t: &mut Tela, j: &Jogo) -> bool {
    match &j.pc.copa {
        Some(Cidade(p)) => painel_cidade(t, j, *p),
        Some(Balcao(p, sel)) => recepcao(t, j, *p, *sel),
        Some(Chaves(c)) => tabela(t, j, c, None),
        Some(Podio(c, b, i)) => tabela(t, j, c, Some((*b, *i))),
        Some(Descartar(sel)) => {
            let id = j.f.campanha.premio_copa.unwrap();
            t.painel(76, 86, 526, 533);
            t.texto(108, 131, "Mochila cheia", 27, SUN);
            t.texto(
                108,
                173,
                &format!("Libere espaço para {}.", j.itens.nome(id)),
                19,
                WHITE,
            );
            let v = escolhas(j);
            let ini = sel.saturating_sub(5);
            for i in ini..=v.len().min(ini + 5) {
                let y = 215 + (i - ini) as i32 * 52;
                let ativo = i == *sel;
                t.caixa(108, y, 460, 47, 12, if ativo { SUN } else { NAVY }, 256);
                let txt = if let Some(&item) = v.get(i) {
                    bolsa::icone(t, 137, y + 23, item, 19);
                    format!(
                        "{}   ×{}",
                        j.itens.nome(item),
                        bolsa::quantidade(&j.f, item)
                    )
                } else {
                    "Retirar depois".into()
                };
                t.texto(172, y + 23, &txt, 19, if ativo { INK } else { WHITE });
            }
            t.texto(108, 573, "X    Escolher      C    Retirar depois", 18, MINT);
        }
        Some(Confirmar(id, sel)) => {
            t.painel(62, 242, 516, 362);
            t.texto(94, 299, "Descartar a pilha inteira?", 24, SUN);
            t.texto(
                94,
                354,
                &format!("{}   ×{}", j.itens.nome(*id), bolsa::quantidade(&j.f, *id)),
                23,
                WHITE,
            );
            t.texto(94, 401, "Os itens descartados serão perdidos.", 18, LIGHT);
            opcoes(t, *sel, ["Manter itens", "Descartar e receber prêmio"]);
        }
        _ => return false,
    }
    true
}
