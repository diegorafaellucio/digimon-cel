use crate::{atores::Atores, jogo::*, mapas::*, paisagem::*, tela::*};
fn botao(t: &mut Tela, x: i32, y: i32, w: i32, h: i32, label: &str, ativo: bool, habilitado: bool) {
    let (cor, fundo, borda) = if ativo {
        (INK, SUN, 0xffefaa)
    } else if habilitado {
        (WHITE, NAVY, 0x427287)
    } else {
        (0x7794a5, 0x142536, 0x2b4054)
    };
    t.caixa(x, y + 4, w, h, 16, INK, 124);
    t.caixa(x, y, w, h, 16, borda, 249);
    t.caixa(x + 2, y + 2, w - 4, h - 4, 14, fundo, 256);
    if ativo {
        t.caixa(x + 21, y + h / 2 - 4, 8, 8, 4, INK, 256)
    }
    t.centro(
        x + w / 2,
        y + h / 2,
        label,
        if h >= 55 { 24 } else { 20 },
        cor,
    )
}
pub fn inicio(t: &mut Tela, j: &Jogo, a: &Atores) {
    t.px.copy_from_slice(&t.noite[100 * W..(100 + H) * W]);
    t.dim(INK, 96);
    t.z.fill(0.);
    let resposta = j.pergunta == 2;
    if resposta {
        let id = if j.escolha == 0 { 3 } else { 17 };
        t.caixa(337, 38, 606, 100, 25, INK, 234);
        t.centro(640, 65, "SEU PRIMEIRO PARCEIRO", 16, MINT);
        t.centro(640, 105, j.nome(id), 37, WHITE);
        retrato(
            t,
            a,
            id,
            0,
            j.tempo,
            0.43 + 0.14 * (j.tempo * 2.).sin(),
            640.,
            344.,
            396.,
        );
        t.painel(191, 548, 898, 133);
        t.centro(
            640,
            593,
            "Jijimon espera por vocês na Cidade Arquivo.",
            23,
            WHITE,
        );
        t.centro(640, 640, "X    Começar a aventura", 21, SUN)
    } else {
        t.painel(114, 181, 1052, 384);
        t.texto(411, 252, "Jijimon", 38, MINT);
        t.texto(
            411,
            313,
            if j.pergunta == 0 {
                "Antes de partir, me conte uma coisa…"
            } else {
                "Só mais uma pergunta…"
            },
            22,
            LIGHT,
        );
        t.texto(
            411,
            373,
            if j.pergunta == 0 {
                "Você tem um Digivice?"
            } else if j.tem_aparelho {
                "Você prefere o dia ou a noite?"
            } else {
                "Você tem amigos?"
            },
            29,
            WHITE,
        );
        let op = if j.pergunta == 1 && j.tem_aparelho {
            ["Dia", "Noite"]
        } else {
            ["Sim", "Não"]
        };
        for i in 0..2 {
            botao(
                t,
                409 + 325 * i as i32,
                447,
                308,
                62,
                op[i],
                j.escolha == i,
                true,
            )
        }
        retrato(t, a, 117, 0, j.tempo, 0.45, 266., 361., 263.);
        t.caixa(366, 601, 548, 56, 15, INK, 222);
        t.centro(
            640,
            629,
            "Setas   Escolher       X   Confirmar       Esc   Voltar",
            18,
            LIGHT,
        )
    }
}
fn titulo(t: &mut Tela, j: &Jogo) {
    let pos = (60. + 20. * (j.tempo * 0.13).sin()) as usize * W;
    t.px.copy_from_slice(&t.dia[pos..pos + W * H]);
    for y in 0..H {
        let a = ((y as i32 - 550).max(0) * 214 / 170) as u32;
        for (x, c) in t.px[y * W..y * W + W].iter_mut().enumerate() {
            *c = lerp(
                *c,
                INK,
                a.max((740usize.saturating_sub(x) * 65 / 740) as u32),
            );
        }
    }
    t.arte(41, 0, 560, 288, 0);
    for (i, s) in [
        "Novo jogo",
        "Continuar",
        "Visor 3D",
        "Atlas da ilha",
        "Sair",
    ]
    .iter()
    .enumerate()
    {
        let sel = i == j.escolha;
        botao(
            t,
            96 + if sel { 10 } else { 0 },
            290 + 70 * i as i32,
            444,
            59,
            s,
            sel,
            i != 1 || j.salvo,
        )
    }
    t.texto(
        96,
        680,
        "Setas para escolher     •     Enter para confirmar",
        19,
        WHITE,
    );
    t.texto(982, 680, "F9   Som       F11   Tela cheia", 18, LIGHT);
    if j.modo == Modo::Confirma {
        t.dim(INK, 166);
        t.painel(308, 228, 664, 264);
        t.centro(640, 285, "Começar uma nova aventura?", 32, WHITE);
        t.centro(
            640,
            342,
            "Seu progresso anterior será substituído ao salvar.",
            21,
            LIGHT,
        );
        for (i, s) in ["Cancelar", "Novo jogo"].iter().enumerate() {
            botao(
                t,
                355 + 298 * i as i32,
                391,
                273,
                60,
                s,
                i == j.escolha,
                true,
            )
        }
    }
}
// Renderiza a silhueta em cobertura 2x2 por pixel. Só os quatro fragmentos
// cobertos contam como tinta. O restante preserva o cenário sob o modelo.
pub fn retrato(
    t: &mut Tela,
    a: &Atores,
    id: u32,
    pose: u8,
    tempo: f32,
    giro: f32,
    cx: f32,
    cy: f32,
    lado: f32,
) {
    let n = lado.ceil() as usize + 6;
    let w = n * 2;
    let x0 = cx as i32 - (n / 2) as i32;
    let y0 = cy as i32 - (n / 2) as i32;
    let mut px = vec![0xff000000; w * w];
    let mut z = vec![0.; w * w];
    a.retrato(
        id,
        pose,
        tempo,
        giro,
        n as f32,
        n as f32,
        2. * lado,
        w,
        w,
        &mut px,
        &mut z,
    );
    let Some(fim) = px.iter().rposition(|p| p & 0xff000000 == 0) else {
        return;
    };
    let chao = y0 + (fim / w / 2) as i32;
    t.sombra(cx, (chao - 3) as f32, lado * 0.33, 152.);
    for y in 0..=(fim / w / 2) {
        let yp = (y0 + y as i32) as usize;
        if yp >= H {
            continue;
        }
        for x in 0..n {
            let xp = (x0 + x as i32) as usize;
            if xp >= W {
                continue;
            }
            let i = 2 * (y * w + x);
            let k = yp * W + xp;
            let b = t.px[k];
            let p = [px[i], px[i + 1], px[i + w], px[i + w + 1]];
            if (p[0] & p[1] & p[2] & p[3]) & 0xff000000 != 0 {
                continue;
            }
            let c = p.map(|c| if c & 0xff000000 == 0 { c } else { b });
            t.px[k] = lerp(lerp(c[0], c[1], 128), lerp(c[2], c[3], 128), 128)
        }
    }
}
fn visor(t: &mut Tela, j: &Jogo, a: &Atores) {
    let (id, nome) = &j.lista[j.escolha];
    let equipe = j.modo == Modo::Equipe;
    t.px.copy_from_slice(&t.noite[90 * W..(90 + H) * W]);
    t.dim(INK, 167);
    t.z.fill(0.);
    if j.pagina != 0 {
        j.dados.painel(t, j, *id, j.pagina - 1)
    } else {
        t.painel(36, 42, 362, 586);
        t.texto(
            66,
            91,
            if equipe {
                "Escolher parceiro"
            } else {
                "Visor 3D"
            },
            32,
            WHITE,
        );
        t.texto(
            66,
            138,
            &format!(
                "{}  /  {}    •    Modelo {:03}",
                j.escolha + 1,
                j.lista.len(),
                id
            ),
            19,
            MINT,
        );
        for i in -4..=4 {
            let n = (j.escolha as i32 + i).rem_euclid(j.lista.len() as i32) as usize;
            let y = 385 + i * 49;
            if i == 0 {
                t.caixa(52, y - 22, 330, 44, 12, SUN, 256)
            }
            t.texto(
                72,
                y,
                &format!("{:03}", j.lista[n].0),
                17,
                if i == 0 { INK } else { MINT },
            );
            t.texto(125, y, &j.lista[n].1, 21, if i == 0 { INK } else { WHITE });
        }
    }
    if j.comparar {
        crate::escala::comparar(t, a, j, *id);
        t.caixa(36, 652, 1208, 46, 15, INK, 232);
        t.centro(640,675,"Cima / baixo   Modelo      Lados   Girar      M   Ficha      C   Voltar ao visor      Esc   Sair",18,LIGHT);
        return;
    }
    retrato(
        t,
        a.para_visor(*id),
        *id,
        j.pose,
        j.tempo,
        j.giro,
        848.,
        301.,
        556. * j.tamanho,
    );
    t.caixa(598, 579, 475, 57, 19, INK, 236);
    t.centro(
        834,
        607,
        &format!(
            "{}   •   {}",
            nome,
            ["Repouso", "Caminhada", "Ataque"][j.pose as usize]
        ),
        23,
        WHITE,
    );
    t.caixa(36, 652, 1208, 46, 15, INK, 232);
    t.centro(640,675,&format!("Cima / baixo   Modelo    Lados   Girar    + / –   Zoom    M   Ficha    C   Porte    Tab   Pose    X   {}    Esc   Voltar",if equipe{"Escolher"}else{"Pose"}),18,LIGHT)
}
fn relogio(f: &Ficha) -> String {
    let min = f.minutos as u32;
    format!("Dia {}     •     {:02}:{:02}", f.dia, min / 60, min % 60)
}
fn painel_vida(t: &mut Tela, j: &Jogo, x: i32, y: i32) {
    let f = &j.f;
    t.caixa(x, y, 329, 110, 19, INK, 235);
    t.texto(x + 19, y + 24, j.nome(f.amigo), 22, WHITE);
    t.texto(x + 251, y + 24, &format!("{} d", f.idade()), 18, SUN);
    for (i, (nome, p, c)) in [
        (
            "Vida",
            f.pv as f32 / f.max as f32,
            if f.pv * 4 < f.max { 0xff7674 } else { MINT },
        ),
        ("Saciedade", f.fome / 100., SUN),
    ]
    .iter()
    .enumerate()
    {
        let py = y + 57 + i as i32 * 27;
        t.texto(x + 19, py, nome, 16, LIGHT);
        t.barra(x + 115, py - 5, 192, 10, *p, *c)
    }
}
pub fn ponto(t: &mut Tela, x: i32, y: i32, c: u32) {
    t.caixa(x - 10, y - 10, 21, 21, 10, INK, 245);
    t.caixa(x - 7, y - 7, 15, 15, 7, c, 256);
    t.caixa(x - 3, y - 3, 7, 7, 3, INK, 256)
}
fn alvo(j: &Jogo) -> Option<String> {
    let (i, _) = j.alvo()?;
    let m = j.f.m;
    Some(if i >= 30 {
        crate::portas::VILA[i - 30].1.to_string()
    } else if i >= 20 {
        format!("Treinar {}", TREINO[i - 20].1.to_lowercase())
    } else if i >= 10 {
        format!("Ir para {}", NOMES[j.f.destino(saidas(m)[i - 10].destino)])
    } else if m == 2 {
        "Comprar ou vender itens".into()
    } else if m == 8 && j.f.missao >= 3 {
        "Abrir passagem".into()
    } else {
        let nome = j.nome(habitantes(m)[i].0);
        if (4..=7).contains(&m) {
            format!("Desafiar {nome}")
        } else {
            format!("Falar com {nome}")
        }
    })
}
// Brilho e espuma presos ao plano da água em coordenadas do ginásio.
pub fn cachoeira(t: &mut Tela, cam: Camera, tempo: f32) {
    let (x0, _) = cam.tela((324., 0.));
    let (x1, y1) = cam.tela((477., 131.));
    if y1 <= 0. || x1 <= 0. || x0 >= W as f32 {
        return;
    }
    for y in 0..(y1 as usize).min(H) {
        let v = cam.y + y as f32 / cam.zoom;
        for x in x0.max(0.) as usize..(x1 as usize).min(W) {
            let u = cam.x + x as f32 / cam.zoom;
            let p = &mut t.px[y * W + x];
            let (r, g, b) = ((*p >> 16) & 255, (*p >> 8) & 255, *p & 255);
            if b < 125 || g < 110 || b < r + 18 || g < r + 16 {
                continue;
            }
            let onda = if v < 66. {
                ((u * 1.85).sin() * 2. + v * 0.24 + u * 3. - tempo * 10.).sin()
            } else {
                let d = ((u - 398.).powi(2) * 0.2 + (v - 69.).powi(2)).sqrt();
                (d * 0.65 - tempo * 5. + (u * 0.5 + tempo * 1.8).sin()).sin()
            };
            if onda > 0.45 {
                *p = lerp(*p, 0xe1ffff, ((onda - 0.45) * 181.) as u32)
            }
        }
    }
}
// A câmera do exercício acompanha o suporte físico, sem mover o jogador
// nem alterar a trilha que o parceiro retoma quando a cena termina.
fn exercicio(t: &mut Tela, j: &Jogo, a: &Atores, s: &Surface) {
    let i = j.proximo as usize - 1;
    let (foco, apoio, angulo, pose) = match i {
        0 => ((313., 292.), (319., 299.), 1.55, 1),
        1 => ((550., 395.), (523., 450.), 2.4, 2),
        2 => ((169., 398.), (159., 412.), -1.6, 2),
        3 => ((142., 527.), (163., 555.), -1.44, 2),
        4 => ((406., 113.), (406., 95.), 0.23, 0),
        _ => ((132., 149.), (142., 193.), -2.75, 0),
    };
    let ciclo = 2.5 - j.dura;
    let cam = Camera::nova(s, foco, 2.55);
    cam.pintar(s, t);
    cachoeira(t, cam, j.tempo);
    let (mut x, y) = cam.tela(apoio);
    if i == 0 {
        x += (ciclo * 1.1 - 1.2).clamp(-1., 1.) * 322.
    }
    if i == 4 {
        t.z.fill(0.)
    } else {
        t.sombra(x, y, 41., 134.)
    }
    a.desenhar(
        j.f.amigo,
        pose,
        ciclo * 1.15,
        angulo,
        x,
        y,
        2.55,
        W,
        H,
        &mut t.px,
        &mut t.z,
    );
    if i == 4 {
        for k in 0..92 {
            let u = (k * 317 % 181) as f32 - 90.;
            let v = ((ciclo * 322. + k as f32 * 71.) % 245.) - 223.;
            t.caixa((x + u) as i32, (y + v) as i32, 2, 9, 1, 0xaffcff, 132)
        }
    }
    t.caixa(342, 580, 596, 97, 22, INK, 239);
    t.centro(
        640,
        611,
        &format!("Treino de {}   •   1 hora", TREINO[i].1),
        24,
        MINT,
    );
    t.barra(388, 646, 504, 8, ciclo / 2.32, SUN)
}
fn campo(t: &mut Tela, j: &Jogo, a: &Atores, s: &Surface) {
    let f = &j.f;
    let m = f.m;
    if m == 3 && j.proximo != 0 && j.modo == Modo::Campo {
        return exercicio(t, j, a, s);
    }
    let cam = Camera::nova(s, f.pos, j.zoom);
    cam.pintar(s, t);
    if m == 3 {
        cachoeira(t, cam, j.tempo)
    }
    let p = cam.tela(f.pos);
    let oculto = t.z[(p.1 - 18. * j.zoom).clamp(0., H as f32 - 1.) as usize * W
        + p.0.clamp(0., W as f32 - 1.) as usize]
        > 35.;
    let mut modelos = vec![
        (0, f.pos, j.ang, j.anda as u8),
        (f.amigo, j.seg, j.ang2, j.segue as u8),
    ];
    for (i, &(id, q)) in habitantes(m).iter().enumerate() {
        if f.feitos[m] & (1 << i) != 0 {
            continue;
        }
        let ang = if dist(f.pos, q) < 95. {
            (f.pos.0 - q.0).atan2(f.pos.1 - q.1)
        } else {
            0.35
        };
        modelos.push((id, q, ang, 0))
    }
    modelos.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
    for &(id, q, _, _) in &modelos {
        let (x, y) = cam.tela(q);
        t.sombra(x, y, if id == 0 { 11. } else { 14. } * j.zoom, 125.)
    }
    for &(id, q, ang, anim) in &modelos {
        let (x, y) = cam.tela(q);
        if x < -360. || x > 1640. || y < -200. || y > 1210. {
            continue;
        }
        a.desenhar(
            id,
            anim,
            if anim == 1 { j.mov } else { j.tempo },
            ang,
            x,
            y,
            j.zoom,
            W,
            H,
            &mut t.px,
            &mut t.z,
        );
    }
    let nuit = ((f.minutos - 1050.) / 165.)
        .max((420. - f.minutos) / 150.)
        .clamp(0., 1.);
    if m != 1 {
        t.dim(0x142657, (nuit * 119.) as u32)
    }
    if j.modo != Modo::Campo {
        return;
    }
    if oculto && !(m == 0 && crate::portas::perto(f.pos).is_some()) {
        ponto(t, p.0 as i32, (p.1 - j.zoom * 18.) as i32, MINT)
    }
    for e in saidas(m) {
        let (x, y) = cam.tela((e.x, e.y));
        let y = y - 7. - 3. * (j.tempo * 3.).sin();
        ponto(t, x as i32, y as i32, SUN)
    }
    if m == 3 || m == 0 {
        let locais: &[_] = if m == 3 {
            &TREINO
        } else {
            &crate::portas::VILA
        };
        for &(q, nome) in locais {
            let (x, y) = cam.tela(q);
            ponto(t, x as i32, y as i32, MINT);
            if dist(f.pos, q) < 122. {
                let w = nome.chars().count() as i32 * 9 + 26;
                t.caixa(x as i32 - w / 2, y as i32 - 47, w, 28, 10, INK, 226);
                t.centro(x as i32, y as i32 - 33, nome, 15, WHITE)
            }
        }
    }
    if let Some(msg) = f.queixa() {
        t.caixa(25, 116, 292, 40, 13, INK, 230);
        t.centro(171, 136, msg, 17, SUN)
    }
    t.caixa(24, 22, 267, 80, 17, INK, 225);
    t.texto(45, 49, NOMES[m], 24, WHITE);
    t.texto(45, 80, &relogio(f), 17, MINT);
    t.caixa(834, 22, 422, 76, 17, INK, 225);
    t.texto(855, 44, "OBJETIVO", 14, SUN);
    t.texto(855, 73, f.objetivo(), 19, WHITE);
    painel_vida(t, j, 24, 588);
    t.caixa(893, 653, 363, 44, 14, INK, 224);
    t.centro(
        1074,
        675,
        "Tab   Menu     M   Rotas     P   Explorar",
        17,
        WHITE,
    );
    if let Some(legenda) = alvo(j) {
        t.caixa(437, 625, 406, 54, 18, INK, 244);
        t.caixa(452, 635, 36, 34, 11, SUN, 256);
        t.centro(470, 652, "X", 21, INK);
        t.centro(654, 652, &legenda, 20, WHITE)
    }
}
fn menu(t: &mut Tela, j: &Jogo, a: &Atores) {
    t.dim(INK, 130);
    t.painel(204, 45, 873, 626);
    t.texto(242, 94, "Menu", 34, WHITE);
    t.texto(684, 94, &relogio(&j.f), 20, MINT);
    t.texto(902, 94, &format!("{} Bits", j.f.dinheiro), 20, SUN);
    let f = &j.f;
    for (i, s) in [
        "Continuar",
        "Alimentar",
        "Elogiar",
        if f.sono() {
            "Dormir"
        } else {
            "Descansar 1 hora"
        },
        "Trocar parceiro",
        "Evoluir",
        "Rotas",
        "Salvar",
        "Atlas da ilha",
        "Salvar e voltar ao título",
        "Mochila",
        "Repreender",
    ]
    .iter()
    .enumerate()
    {
        botao(
            t,
            240,
            125 + i as i32 * 44,
            354,
            39,
            s,
            i == j.escolha,
            true,
        )
    }
    t.caixa(622, 140, 412, 226, 19, NAVY, 256);
    t.z.fill(0.);
    retrato(t, a, f.amigo, 0, j.tempo, -0.55, 825., 249., 207.);
    t.centro(
        827,
        395,
        &format!("{}    •    {} dias", j.nome(f.amigo), f.idade()),
        24,
        WHITE,
    );
    t.centro(
        827,
        430,
        &format!(
            "{} / {} PV     •     {} carnes     •     Laço {}",
            f.pv, f.max, f.comida, f.laço
        ),
        19,
        MINT,
    );
    for i in 0..6 {
        let x = 625 + (i % 2) as i32 * 217;
        let y = 480 + 36 * (i / 2) as i32;
        t.texto(x, y, TREINO[i].1, 18, LIGHT);
        t.texto(
            x + 152,
            y,
            &format!("{:02}", f.criacao.atributos[[4, 0, 3, 2, 1, 5][i]]),
            18,
            WHITE,
        )
    }
    t.centro(
        827,
        590,
        &format!(
            "Disciplina {}     •     Felicidade {}",
            f.criacao.disciplina, f.criacao.felicidade
        ),
        18,
        MINT,
    );
    t.centro(
        827,
        621,
        &format!(
            "Peso {}     •     Cansaço {}     •     Erros {}",
            f.criacao.peso, f.criacao.cansaco, f.criacao.erros
        ),
        17,
        LIGHT,
    )
}
pub fn conversa(t: &mut Tela, j: &Jogo) {
    if crate::campanha::pausa_waru(j) {return;}
    if j.pc.balcao.as_ref().is_some_and(|turno| turno.movimento.is_some()) {return;}
    if crate::campanha::tela_filme(t,j) || j.pc.cena_desfecho.is_some() {return;}
    if j.pc.cena_monte.is_some() || j.pc.cena_skullgreymon.is_some() || j.pc.saida_mojyamon.is_some() || j.pc.cena_frigimon.is_some() { return; }
    if crate::campanha::pausa_tinmon(j) || crate::campanha::pausa_fantasia(j) || j.pc.cena_raro.is_some() || j.pc.cena_vegiemon.is_some() || j.pc.cena_garurumon.is_some() || j.pc.cena_vademon.is_some() || j.pc.cena_etemon.is_some() || j.pc.cena_kokatorimon.is_some() || j.pc.cena_leomon.is_some() || j.pc.cena_ninjamon.is_some() || j.pc.cena_canion.is_some() || j.pc.cena_fabrica.is_some() || j.pc.koda.is_some() || crate::campanha::pausa_besouro(j) || crate::campanha::pausa_greymon(j) || j.pc.obra.em_movimento() || crate::campanha::pausa_meramon(j) || j.pc.angemon.is_some() || crate::campanha::curling::transicao_penguinmon(j) {return;}
    if crate::campanha::transicao_bakemon(j) || crate::campanha::transicao_patamon(j) {return;}
    if let Some(p) = &j.pc.pesca {
        p.desenhar(t, j);
        return;
    }
    match j.pc.nanimon {
        Some(crate::campanha::VisitaNanimon::Fuga(..)) => return,
        Some(crate::campanha::VisitaNanimon::Premio) => {
            crate::icones::chaveiro(t, j.f.campanha.espacos_mochila());
            return;
        }
        _ => {}
    }
    crate::campanha::painel_lago(t, j);
    crate::campanha::painel_nevoa(t, j);
    crate::campanha::painel_pantano(t, j);
    if crate::campanha::feira_de_gelo(t, j) || crate::campanha::jornal(t, j) {
        return;
    }
    if crate::clinica::desenhar(t, j) {
        return;
    }
    // No começo da marcha o desafiante entra por baixo. A caixa ocupa
    // a lateral livre até que ele alcance a segunda posição da vila.
    if j.f.campanha.grey.is_some_and(|g|g.fala<2) {
        t.painel(696,478,546,205);
        t.texto(730,520,&j.autor,26,MINT);
        let mut linha=String::new();
        let mut y=563;
        for palavra in j.fala.split_whitespace() {
            if linha.chars().count()+palavra.chars().count()>36 {
                t.texto(730,y,&linha,22,WHITE);
                y+=31;
                linha.clear();
            }
            if !linha.is_empty(){linha.push(' ');}
            linha.push_str(palavra);
        }
        t.texto(730,y,&linha,22,WHITE);
        t.texto(1080,650,"X   Avançar",18,SUN);
        return;
    }
    t.painel(126, 502, 1028, 185);
    t.texto(168, 544, &j.autor, 26, MINT);
    if let Some((crate::campanha::CenaVegiemon::Broto, i @ (6 | 15))) = j.f.campanha.fala_vegiemon() {
        if j.pc.feira != crate::feira::Etapa::Oferta {
            crate::campanha::opcoes_vegiemon(t, i);
            return;
        }
    }
    if let Some((cena, i)) = j.f.campanha.fala_raro() {
        if i == cena.escolha() {
            crate::campanha::opcoes_raro(t, cena);
            return;
        }
    }
    if let Some(i @ (2 | 5)) = j.f.campanha.fala_garurumon() {
        crate::campanha::opcoes_garurumon(t, i);
        return;
    }
    if j.f.campanha.fala_ninjamon()==Some(4) {
        crate::campanha::opcoes_ninjamon(t);
        return;
    }
    if let Some((crate::campanha::CenaFabrica::Guarda(11),i @ (11|13|18)))=j.f.campanha.fala_fabrica(){
        for &(x,w,tecla,resposta,_) in crate::campanha::opcoes_vigia(i){
            let largura=if tecla=="Esc"{57}else{45};
            t.caixa(x,578,w,79,15,INK,180);
            t.caixa(x,574,w,79,15,0x36617c,255);
            t.caixa(x+2,576,w-4,75,13,0x18344f,255);
            t.caixa(x+16,593,largura,41,10,0x0a1c30,255);
            t.centro(x+16+largura/2,613,tecla,20,if tecla=="Esc"{LIGHT}else{SUN});
            t.texto(x+32+largura,613,resposta,21,WHITE);
        }
        return;
    }
    if matches!(j.f.campanha.fala_bakemon(), Some(2|4|6)) {
        let duvida = j.f.campanha.fala_bakemon() == Some(2);
        t.caixa(310,575,296,69,15,0x1b3855,255);
        t.caixa(674,575,296,69,15,0x1b3855,255);
        t.centro(458,608,if duvida {"X   ?... Sim"} else {"X   Sim"},24,SUN);
        t.centro(822,608,if duvida {"C   ?... Não"} else {"C   Não"},24,SUN);
        return;
    }
    let mut linha = String::new();
    let mut y = 587;
    for p in j.fala.split_whitespace() {
        if linha.chars().count() + p.chars().count() > 73 {
            t.texto(168, y, &linha, 22, WHITE);
            linha.clear();
            y += 32
        }
        if !linha.is_empty() {
            linha.push(' ')
        }
        linha.push_str(p)
    }
    t.texto(168, y, &linha, 22, WHITE);
    if matches!(j.pc.tunel,crate::campanha::EventoTunel::Travessia(_)) {
        for (x,label) in [(304,"X   Atravessar"),(680,"C   Entrar a pé")] {
            t.caixa(x,610,296,62,15,0x1b3855,255);
            t.centro(x+148,641,label,23,SUN);
        }
        return;
    }
    if !crate::campanha::balcao::desenhar(t, j)
        && !crate::campanha::comercio::desenhar(t, j)
        && !crate::campanha::tesouros::desenhar(t, j)
        && !crate::maquina::desenhar(t, j)
        && !crate::feira::desenhar(t, j)
    {
        t.texto(995, 653, "X   Avançar", 18, SUN)
    }
}
fn guia(t: &mut Tela, j: &Jogo, s: &Surface) {
    t.dim(INK, 155);
    t.painel(84, 49, 1112, 622);
    let f = &j.f;
    let z = (543. / s.w as f32).min(540. / s.h as f32);
    let (w, h) = ((s.w as f32 * z) as i32, (s.h as f32 * z) as i32);
    let (x0, y0) = (392 - w / 2, 360 - h / 2);
    for y in 0..h {
        let row = (y as f32 / z) as usize * s.w;
        for x in 0..w {
            t.px[(y + y0) as usize * W + (x + x0) as usize] =
                s.pixels[row + (x as f32 / z) as usize] & 0xffffff;
        }
    }
    let marcar = |t: &mut Tela, (x, y): (f32, f32), c: u32| {
        ponto(t, x0 + (x * 4. * z) as i32, y0 + (y * 4. * z) as i32, c)
    };
    for (i, &(_, q)) in habitantes(f.m).iter().enumerate() {
        if f.feitos[f.m] & (1 << i) == 0 {
            marcar(t, q, 0xff8196)
        }
    }
    if f.m == 0 {
        for &(q, nome) in &crate::portas::VILA {
            marcar(t, q, 0xff8196);
            let (x, y) = (x0 + (q.0 * 4. * z) as i32, y0 + (q.1 * 4. * z) as i32);
            t.caixa(x - 58, y - 33, 116, 24, 9, INK, 239);
            t.centro(x, y - 21, nome, 14, WHITE)
        }
    }
    if f.m == 3 {
        for &(q, _) in &TREINO {
            marcar(t, q, 0xff8196)
        }
    }
    t.texto(702, 120, NOMES[f.m], 32, WHITE);
    t.texto(702, 169, "Saídas", 20, SUN);
    for (i, e) in saidas(f.m).iter().enumerate() {
        let y = 217 + 45 * i as i32;
        let p = (e.x, e.y);
        marcar(t, p, SUN);
        let (dx, dy) = (e.x - f.pos.0, e.y - f.pos.1);
        let d = if dx.abs() > dy.abs() {
            if dx < 0. {
                "Oeste"
            } else {
                "Leste"
            }
        } else if dy < 0. {
            "Norte"
        } else {
            "Sul"
        };
        t.texto(702, y, d, 19, LIGHT);
        t.texto(821, y, NOMES[f.destino(e.destino)], 22, WHITE)
    }
    marcar(t, f.pos, MINT);
    for (i, (c, s)) in [
        (MINT, "Você"),
        (SUN, "Passagens"),
        (0xff8196, "Personagens e treino"),
    ]
    .iter()
    .enumerate()
    {
        let y = 427 + i as i32 * 36;
        ponto(t, 714, y, *c);
        t.texto(741, y, s, 19, WHITE)
    }
    t.texto(703, 564, f.objetivo(), 19, MINT);
    t.texto(703, 610, "M   Voltar", 18, LIGHT)
}
fn formas(t: &mut Tela, j: &Jogo, a: &Atores) {
    t.px.copy_from_slice(&t.noite[80 * W..(80 + H) * W]);
    t.dim(INK, 165);
    t.z.fill(0.);
    let id = j.formas[j.escolha];
    if j.efeito > 0. {
        let pos = 1. - j.efeito / 2.4;
        let branca = 1. - ((pos - 0.5).abs() * 5.).clamp(0., 1.);
        for i in 0..72 {
            let n = i as f32;
            let (s, c) = (pos * 3.8 + n * 2.39996).sin_cos();
            let r = (pos * 730. + n * 33.).rem_euclid(447.);
            let x = (640. + c * r * 1.4) as i32;
            let y = (353. + s * r) as i32;
            let d = 3 + i % 8;
            t.caixa(
                x - d,
                y - d,
                d * 2,
                d * 2,
                d,
                if i % 2 == 0 { MINT } else { SUN },
                210,
            )
        }
        let atual = if pos < 0.5 { j.anterior } else { id };
        retrato(
            t,
            a,
            atual,
            0,
            j.tempo,
            pos * 6.28318 + 0.45,
            640.,
            324.,
            510. + branca * 90.,
        );
        t.caixa(370, 596, 540, 69, 21, INK, 237);
        t.centro(640, 631, j.nome(atual), 34, WHITE);
        t.dim(0xbafffc, (branca * 254.) as u32);
        return;
    }
    t.painel(42, 40, 479, 636);
    t.texto(78, 89, "Digievolução", 34, WHITE);
    t.texto(
        79,
        135,
        &format!("Evoluções de {}", j.nome(j.f.amigo)),
        21,
        MINT,
    );
    let total = j.formas.len();
    let n = total.min(7);
    let start = (j.escolha.saturating_sub(3)).min(total - n);
    for (k, &e) in j.formas.iter().enumerate().skip(start).take(n) {
        botao(
            t,
            76,
            171 + (k - start) as i32 * 52,
            409,
            45,
            j.nome(e),
            k == j.escolha,
            true,
        )
    }
    let p = j.f.progresso(id);
    t.texto(
        79,
        551,
        &format!(
            "{} de 4 critérios    •    {} / {} h",
            p.pontos, p.horas, p.minimo
        ),
        19,
        WHITE,
    );
    t.barra(
        80,
        578,
        403,
        11,
        p.horas as f32 / p.minimo.max(1) as f32,
        MINT,
    );
    t.texto(
        79,
        627,
        if p.pronto {
            "X   Evoluir      •      Esc   Voltar"
        } else {
            "Treine e cuide do seu parceiro."
        },
        19,
        SUN,
    );
    retrato(t, a, id, 0, j.tempo, j.giro, 888., 211., 365.);
    t.painel(548, 401, 688, 275);
    t.texto(581, 443, j.nome(id), 26, WHITE);
    for i in 0..4 {
        let y = 491 + 44 * i as i32;
        ponto(t, 589, y, if p.ok[i] { MINT } else { SUN });
        t.texto(
            615,
            y,
            &p.criterios[i],
            if p.criterios[i].len() > 59 { 14 } else { 18 },
            if p.ok[i] { MINT } else { WHITE },
        )
    }
}
pub fn desenhar(t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) {
    if j.pc.berco.is_some() {
        return crate::berco::desenhar(t, j, a);
    }
    if j.pc.ativo && j.modo == Modo::Titulo {
        crate::original::abertura(t, j, a, m);
        if j.dura > 0. {
            t.caixa(240, 635, 800, 54, 15, INK, 250);
            t.centro(640, 662, &j.popup, 20, MINT)
        }
        return;
    }
    match j.modo {
        Modo::Titulo | Modo::Confirma => titulo(t, j),
        Modo::Inicio => inicio(t, j, a),
        Modo::Visor | Modo::Equipe => visor(t, j, a),
        Modo::Evoluir => formas(t, j, a),
        Modo::Atlas => return,
        _ => {
            if let Some(s) = m.obter(j.f.m) {
                match j.modo {
                    Modo::Batalha => crate::combate::desenhar(t, j, a, s),
                    Modo::Banco | Modo::Loja | Modo::Bolsa => {
                        campo(t, j, a, s);
                        crate::bolsa::desenhar(t, j)
                    }
                    _ => {
                        campo(t, j, a, s);
                        match j.modo {
                            Modo::Conversa => conversa(t, j),
                            Modo::Menu => menu(t, j, a),
                            Modo::Guia => guia(t, j, s),
                            _ => {}
                        }
                    }
                }
            } else {
                t.px.fill(INK)
            }
        }
    }
    if j.dura > 0. {
        let y = if j.modo == Modo::Menu { 673 } else { 117 };
        t.caixa(318, y, 644, 44, 16, INK, 235);
        t.centro(640, y + 22, &j.popup, 19, MINT)
    }
    if let Some(v) = &j.viagem {
        let a = if v.t < 0.30 {
            v.t / 0.30
        } else {
            1. - (v.t - 0.30) / 0.35
        };
        let a = a.clamp(0., 1.);
        t.dim(0x061426, (a * a * (3. - 2. * a) * 256.).round() as u32);
        if m.obter(v.d).is_none() && v.t >= 0.30 {
            t.centro(640, 360, &format!("Preparando {}…", NOMES[v.d]), 24, MINT)
        }
    }
}

#[cfg(test)]
#[test]
fn visor_comparar_poses_em_alta() {
    let dir=std::path::Path::new("recursos");
    let hd=Atores::carregar(dir);
    let mut t=Tela::nova();
    let mut j=Jogo::novo(dir,Default::default());
    j.modo=Modo::Visor;
    j.pagina=0;
    j.comparar=false;
    j.tamanho=1.;
    j.tempo=0.35;
    for id in [3,5,22,38,79,144,10,14,134,138,174] {
        j.escolha=j.lista.iter().position(|q|q.0==id).unwrap();
        for pose in 0..3 {
            j.pose=pose;
            j.giro=if pose==0 {0.57} else {1.2};
            visor(&mut t,&j,&hd);
            if let Some(p)=std::env::var_os("DW_PREVIA_VISOR"){
                t.salvar(&std::path::Path::new(&p).join(format!("visor-{id}-{pose}.png")));
            }
        }
    }
}
