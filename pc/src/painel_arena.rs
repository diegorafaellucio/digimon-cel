// Emblema desenhado em escala de tela, como o broche de BETL02.
fn trofeu(t: &mut Tela, x: i32, y: i32, s: f32) {
    let mut p = crate::icones::Paint {
        tela: t,
        x: x as f32,
        y: y as f32,
        s,
    };
    p.dot(0., 0., 33., 0x315373);
    p.dot(0., 0., 30., 0x142e46);
    for d in [-1., 1.] {
        p.ellipse(14. * d, -6., 8., 10., 0xf5ac40);
        p.ellipse(14. * d, -7., 5., 6., NAVY);
    }
    p.line(0., 2., 0., 15., 7., 0xe28835);
    p.line(-11., 18., 11., 18., 6., MINT);
    p.line(-7., 14., 7., 14., 5., SUN);
    p.ellipse(0., -6., 14., 15., 0xe4832e);
    p.ellipse(-1., -8., 12.5, 14., SUN);
    p.line(-14., -17., 14., -17., 5., 0xffed9b);
    p.line(-8., -12., -7., -6., 3., WHITE);
    p.dot(1., -6., 5., 0xba642f);
    p.dot(1., -7., 3.5, MINT);
}
fn setas(t: &mut Tela, x: i32, y: i32, vertical: bool, texto: &str) {
    for i in 0..2 {
        let centro = x + 16 + i * 37;
        t.caixa(centro - 16, y - 16, 32, 32, 9, 0x254360, 256);
        let mut p = crate::icones::Paint {
            tela: t,
            x: centro as f32,
            y: y as f32,
            s: 1.,
        };
        let d = if i == 0 { -1. } else { 1. };
        for lado in [-1., 1.] {
            if vertical {
                p.line(0., d * 4., lado * 6., -d * 2., 3., MINT)
            } else {
                p.line(d * 4., 0., -d * 2., lado * 6., 3., MINT)
            }
        }
    }
    t.texto(x + 83, y, texto, 19, WHITE);
}
fn tecla_arena(t: &mut Tela, x: i32, y: i32, k: &str, desc: &str) {
    t.caixa(x, y - 16, 34, 32, 10, NAVY, 256);
    t.centro(x + 17, y, k, 19, SUN);
    t.texto(x + 46, y, desc, 19, WHITE);
}
fn nome_dia(j: &Jogo, d: usize) -> String {
    format!(
        "{}DIA {:02}",
        match d {
            0 => "HOJE   ",
            1 => "AMANHÃ   ",
            _ => "",
        },
        dia_agenda(j, d) + 1
    )
}
fn ficha_torneio(t: &mut Tela, j: &Jogo, id: usize, x: i32, y: i32) {
    let copa = &agenda().copas[id];
    let premio = &premios()[id];
    let [valor, item, qtd] = premio.campeao;
    let titulo = nomedacopa(id);
    t.texto(x, y, "MODALIDADE", 15, MINT);
    t.texto(x, y + 38, titulo, 29, WHITE);
    t.texto(x, y + 70, &copa.nome, 18, LIGHT);
    let tipo = match id {
        0 => "Indicada para novatos.",
        1 | 2 => "Indicada para campeões.",
        3 => "Indicada para supremos.",
        4 => "Exige o título do Grau A.",
        6..=10 => "Apenas parceiros desta versão.",
        11..=17 => "Seleção pelo elemento do parceiro.",
        _ => "Seleção pela família do parceiro.",
    };
    t.texto(x, y + 110, tipo, 19, WHITE);
    t.texto(x, y + 140, "8 participantes   /   3 rodadas", 19, LIGHT);
    t.caixa(x, y + 166, 410, 2, 0, 0x365573, 256);
    t.texto(x, y + 197, "PRÊMIO DO CAMPEÃO", 15, SUN);
    bolsa::icone(t, x + 27, y + 249, item as u8, 26);
    let nome = if !premio.sorteio.is_empty() {
        "Item de evolução sorteado".to_owned()
    } else if qtd > 1 {
        format!("{} ×{qtd}", j.itens.nome(item as u8))
    } else {
        j.itens.nome(item as u8).to_owned()
    };
    t.texto(x + 73, y + 235, &nome, 20, WHITE);
    t.texto(x + 73, y + 265, &format!("{valor} Bits"), 19, SUN);
}
fn agenda_painel(t: &mut Tela, j: &Jogo, d: usize, i: usize) {
    t.dim(0x061529, 106);
    t.painel(48, 40, 1184, 640);
    trofeu(t, 120, 98, 1.04);
    t.texto(177, 80, "CIDADE ARQUIVO    /    ARENA", 16, MINT);
    t.texto(177, 115, "Calendário de torneios", 32, WHITE);
    t.texto(915, 80, "PARCEIRO", 15, MINT);
    t.texto(915, 114, j.nome(j.f.amigo), 24, WHITE);
    for a in 0..5 {
        let x = 88 + a as i32 * 220;
        t.caixa(x, 151, 213, 64, 13, if d == a { SUN } else { NAVY }, 256);
        t.centro(
            x + 106,
            183,
            &nome_dia(j, a),
            18,
            if d == a { INK } else { WHITE },
        );
    }
    let lista = eventos_dia(j, d);
    for (pos, &id) in lista.iter().enumerate() {
        let copa = &agenda().copas[id];
        let ativo = pos == i;
        let y = 244 + 58 * pos as i32;
        let premiado = j.f.campanha.flags.contains(&(id as u16 + 15));
        let erro = motivo(j, d, copa);
        let cor = if !copa.aceita(j.f.amigo) {
            0xff9292
        } else if erro.is_some() {
            LIGHT
        } else {
            MINT
        };
        t.caixa(88, y, 585, 51, 12, if ativo { MINT } else { NAVY }, 256);
        t.caixa(
            90,
            y + 2,
            581,
            47,
            10,
            if ativo { 0x184c57 } else { NAVY },
            256,
        );
        t.caixa(100, y + 8, 38, 35, 9, INK, 256);
        t.centro(119, y + 25, &copa.letra, 18, cor);
        t.texto(
            156,
            y + 25,
            nomedacopa(id),
            21,
            if !copa.aceita(j.f.amigo) { cor } else { WHITE },
        );
        if premiado {
            trofeu(t, 462, y + 25, 0.52)
        }
        let rotulo = if !copa.aceita(j.f.amigo) {
            "Indisponível"
        } else if erro.is_some() {
            "Consulta"
        } else if copa.penalizados.contains(&j.f.amigo) {
            "Com risco"
        } else {
            "Inscrições"
        };
        t.centro(576, y + 25, rotulo, 17, cor);
    }
    if let Some(&id) = lista.get(i) {
        t.caixa(708, 244, 478, 347, 17, 0x133049, 256);
        ficha_torneio(t, j, id, 739, 277);
    } else {
        t.centro(640, 365, "Sem torneios disponíveis neste dia", 28, WHITE);
        t.centro(
            640,
            414,
            "Recrute moradores e vença adversários na ilha para liberar mais copas.",
            20,
            LIGHT,
        );
    }
    t.caixa(88, 610, 1098, 2, 0, 0x375773, 256);
    setas(t, 90, 643, false, "Dia");
    setas(t, 268, 643, true, "Torneio");
    tecla_arena(t, 493, 643, "X", "Ver detalhes");
    tecla_arena(t, 728, 643, "C", "Sair");
}
fn painel_cidade(t: &mut Tela, j: &Jogo, p: PaginaArena) {
    use Pag::*;
    match p {
        Agenda(d, i) => agenda_painel(t, j, d, i),
        Informacoes(sel) => {
            t.dim(0x061529, 105);
            t.painel(66, 72, 1148, 577);
            trofeu(t, 140, 146, 1.24);
            t.texto(204, 128, "CIDADE ARQUIVO", 16, MINT);
            t.texto(204, 166, "Informações da arena", 31, WHITE);
            for (i, txt) in ["Histórico", "Torneios por grau", "Copas especiais"]
                .iter()
                .enumerate()
            {
                let y = 226 + i as i32 * 70;
                t.caixa(108, y, 314, 60, 14, if sel == i { SUN } else { NAVY }, 256);
                t.texto(130, y + 30, txt, 21, if sel == i { INK } else { WHITE });
            }
            t.caixa(457, 226, 710, 350, 18, NAVY, 256);
            if sel == 0 {
                let [titulos, perdas, ganhos] = j.f.campanha.torneios;
                for (i, (label, n)) in [
                    ("Títulos", titulos),
                    ("Lutas vencidas", ganhos),
                    ("Derrotas", perdas),
                ]
                .iter()
                .enumerate()
                {
                    let x = 493 + 216 * i as i32;
                    t.texto(x, 273, label, 19, MINT);
                    t.texto(x, 327, &n.to_string(), 39, WHITE);
                }
                t.caixa(490, 376, 644, 2, 0, 0x375773, 256);
                t.texto(493, 410, "MEDALHAS DE TORNEIOS", 16, SUN);
                for (i, nome) in ["Graus", "Versões", "Elementos", "Espécies", "100 títulos"]
                    .iter()
                    .enumerate()
                {
                    let x = 553 + i as i32 * 128;
                    let ativa = j.f.campanha.flags.contains(&(364 + i as u16));
                    if ativa {
                        crate::medalha::desenhar(t, x, 474, 76, j.pc.exibicao, i)
                    } else {
                        t.caixa(x - 30, 444, 60, 60, 30, INK, 256);
                        t.centro(x, 474, "—", 18, LIGHT)
                    }
                    t.centro(x, 539, nome, 16, if ativa { SUN } else { LIGHT });
                }
            } else {
                let linhas = if sel == 1 {
                    [
                        "Os torneios por grau são frequentes.",
                        "O Grau D é voltado aos novatos, C e B aos campeões.",
                        "O Grau A é para supremos. Vença o A para liberar o S.",
                        "Um grau baixo demais pode reduzir seu nível de treinador.",
                        "Se o parceiro evoluir, a inscrição será cancelada.",
                    ]
                } else {
                    [
                        "Cada copa tem uma lista própria de espécies.",
                        "Confira se a versão, o elemento ou a família combinam",
                        "com seu parceiro. A lista depende também de quem",
                        "já mora na cidade. Algumas copas só acontecem uma",
                        "ou duas vezes por ano. Consulte o calendário no balcão.",
                    ]
                };
                for (i, s) in linhas.iter().enumerate() {
                    t.texto(496, 292 + 49 * i as i32, s, 21, WHITE)
                }
            }
            setas(t, 110, 607, true, "Escolher");
            tecla_arena(t, 339, 607, "C", "Sair");
        }
        Ficha(d, i, sel) => {
            let Some(&id) = eventos_dia(j, d).get(i) else {
                return;
            };
            let copa = &agenda().copas[id];
            t.dim(0x061529, 105);
            t.painel(62, 96, 516, 528);
            t.painel(616, 96, 544, 528);
            trofeu(t, 126, 161, 1.06);
            t.texto(182, 141, &nome_dia(j, d), 16, MINT);
            t.texto(182, 177, "Inscrição", 29, WHITE);
            t.texto(96, 247, j.nome(j.f.amigo), 23, WHITE);
            t.texto(96, 293, "Entrada das 10h às 23h", 19, LIGHT);
            t.texto(96, 327, "Lutas de 99 segundos, sem itens.", 19, LIGHT);
            if let Some(erro) = motivo(j, d, copa) {
                t.texto(96, 397, erro, 20, 0xff9c94);
                t.texto(96, 525, "X    Voltar ao calendário", 20, SUN);
            } else {
                if copa.penalizados.contains(&j.f.amigo) {
                    t.texto(
                        96,
                        383,
                        "Há risco de perder um nível de treinador.",
                        19,
                        0xff9c94,
                    );
                    t.texto(96, 416, "Quer participar mesmo assim?", 20, WHITE)
                } else {
                    t.texto(
                        96,
                        399,
                        "Quer participar? A inscrição é gratuita.",
                        20,
                        WHITE,
                    )
                }
                opcoes(t, sel, ["Inscrever parceiro", "Voltar ao calendário"]);
            }
            t.texto(96, 590, "C    Voltar", 17, LIGHT);
            ficha_torneio(t, j, id, 668, 174);
            t.texto(668, 518, "VICE-CAMPEÃO", 15, MINT);
            let [valor, item, n] = premios()[id].vice;
            t.texto(
                668,
                553,
                &format!("{} ×{n}   +   {valor} Bits", j.itens.nome(item as u8)),
                19,
                WHITE,
            );
        }
        Convite(_) | Regras | Cancelar(_) => {
            t.painel(62, 96, 516, 556);
            trofeu(t, 126, 161, 1.06);
            t.texto(182, 141, "CIDADE ARQUIVO", 16, MINT);
            t.texto(182, 177, "Arena de Greymon", 29, WHITE);
            t.caixa(94, 221, 452, 2, 0, 0x35516a, 256);
            match p {
                Convite(sel) => {
                    t.texto(96, 280, "Olá! Quer disputar um torneio?", 22, WHITE);
                    if matches!(j.f.amigo, 1 | 2 | 15 | 16 | 29 | 30 | 43 | 44) {
                        t.texto(
                            96,
                            328,
                            "Seu parceiro ainda está em treinamento.",
                            19,
                            LIGHT,
                        );
                        t.texto(96, 362, "Você pode consultar o calendário.", 19, LIGHT);
                    } else {
                        t.texto(
                            96,
                            329,
                            "A inscrição é gratuita. Dá para consultar",
                            19,
                            LIGHT,
                        );
                        t.texto(
                            96,
                            365,
                            "as competições dos próximos cinco dias.",
                            19,
                            LIGHT,
                        );
                    }
                    opcoes(t, sel, ["Ver calendário", "Agora não"]);
                    t.caixa(94, 566, 452, 48, 13, if sel == 2 { SUN } else { NAVY }, 256);
                    t.texto(
                        116,
                        590,
                        "Como funciona?",
                        21,
                        if sel == 2 { INK } else { WHITE },
                    );
                }
                Regras => {
                    for (i, s) in [
                        "A inscrição é gratuita para hoje e amanhã.",
                        "Para hoje, inscreva-se até as 10h.",
                        "Você pode consultar cinco dias de torneios.",
                        "As competições em vermelho têm restrições.",
                        "Aperte X para ver os requisitos.",
                        "Bebês e parceiros em treinamento não entram.",
                        "Se o parceiro evoluir, a vaga é cancelada.",
                        "No dia marcado, use a escada da esquerda.",
                        "Entre das 10h às 23h.",
                    ]
                    .iter()
                    .enumerate()
                    {
                        t.texto(96, 261 + 36 * i as i32, s, 18, WHITE)
                    }
                    t.texto(96, 604, "X    Voltar", 19, SUN);
                }
                Cancelar(sel) => {
                    if let Some(ins) = j.f.campanha.inscricao {
                        t.texto(
                            96,
                            274,
                            ins.cidade.map(nomedacopa).unwrap_or("Copa dos Besouros"),
                            24,
                            SUN,
                        );
                        t.texto(
                            96,
                            322,
                            &format!(
                                "Dia {}   /   {}",
                                (ins.dia - 1) % 30 + 1,
                                if ins.cidade.is_some() {
                                    "Arena da cidade"
                                } else {
                                    "Terra dos Besouros"
                                }
                            ),
                            19,
                            LIGHT,
                        );
                        t.texto(96, 394, "Quer cancelar a inscrição?", 21, WHITE);
                        opcoes(t, sel, ["Manter a vaga", "Cancelar inscrição"]);
                    }
                }
                _ => {}
            }
        }
    }
}
