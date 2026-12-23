// HUD do modo clássico, em 16:9. Mantemos a escala vertical de 240 linhas
// e ancoramos os dois painéis nas bordas opostas, sem esticar os símbolos.
fn arena(t: &mut Tela, j: &Jogo, a: &Atores, s: &Surface) {
    let Some(l) = j.luta.as_ref() else { return };
    let zoom = match (l.ilha, l.ativo().id) {
        (Some(247), 130) | (Some(222), 136) => 4.8f32,
        (Some(254), 172) | (Some(225),115|174) => 4.0,
        _ => 3.,
    }
        .max(W as f32 * 4. / s.w as f32)
        .max(H as f32 * 4. / s.h as f32);
    // O ponto de contato é junto às portas e aos tubos. Na batalha,
    // levar a câmera para a plataforma livre, mantendo a origem do encontro.
    let centro = match (l.ilha, l.ativo().id) {
        (Some(151), 70) => (192., 258.),
        (Some(68), 90) => (217., 256.),
        (Some(221), 148) => (430., 242.),
        (Some(247), 130) => (360., 87.),
        (Some(254), 172) => (370., 170.),
        (Some(222), 136) => (256., 245.),
        (Some(225), 115 | 174) => (378.,227.),
        _ => l.pos,
    };
    let cam=Camera::nova(s,centro,zoom);
    cam.pintar(s,t);
    if let Some(area @ (30|31))=l.ilha {crate::passeio::lava(t,&cam,area,j.tempo)}
    t.z.fill(0.);
    let cabeca = crate::escala::classica(t, a, j, zoom);
    if let Some(id) = l.ilha.filter(|_| !l.competicao()) {
        crate::luz::pintar(t, id, j.f.minutos);
    }
    if l.fase >= 3 {
        let (principal, tecnica) = l.msg.split_once('•').unwrap_or((&l.msg, ""));
        let melhorias = l.deltas.iter().any(|&d| d > 0);
        let h = if tecnica.is_empty() { 118 } else { 157 } + if melhorias { 60 } else { 0 };
        let topo = if l.rivais.len() > 1 {
            22
        } else {
            H as i32 - 36 - h
        };
        t.painel(342, topo, 596, h);
        t.centro(
            640,
            topo + 43,
            principal.trim(),
            29,
            if l.fase == 3 { SUN } else { WHITE },
        );
        if !tecnica.is_empty() {
            t.centro(640, topo + 84, tecnica.trim(), 21, WHITE)
        }
        if melhorias {
            for (k, nome) in ["PV", "PM", "ATQ", "DEF", "VEL", "INT"]
                .into_iter()
                .enumerate()
            {
                let x = 410 + k as i32 * 92;
                let y = topo + h - 87;
                t.caixa(x - 40, y - 26, 80, 55, 12, NAVY, 255);
                t.centro(x, y - 10, nome, 14, LIGHT);
                let v = l.deltas[k];
                let valor = if v == 0 {
                    "–".to_owned()
                } else {
                    format!("+{v}")
                };
                t.centro(x, y + 12, &valor, 20, if v > 0 { MINT } else { LIGHT });
            }
        }
        t.centro(640, topo + h - 32, "X    Continuar", 17, MINT);
        return;
    }

    let ativo=matches!(l.fase, 1 | 2) && l.acao == 0;
    let outra_acao=l.ataque_paralelo();
    let alvo = if l.reforco() {
        l.atacante()
    } else if l.fase == 1 {
        l.ativo
    } else {
        0
    };
    let instante = |i:usize| {
        // Um efeito lançado pode acertar depois do fim do clipe.
        // A placa de dano não deve reter o turno de quem atacou.
        if let Some(t)=l.placa_furacao(i) {return Some(t);}
        if let Some(t)=l.placa_estatica(i) {return Some(t);}
        if let Some(t)=l.placa_mergulho(i) {return Some(t);}
        if let Some(t)=l.placa_feixe(i) {return Some(t);}
        if let Some(t)=l.placa_agulha(i) {return Some(t);}
        if let Some(t)=l.placa_giro(i) {return Some(t);}
        if let Some(t)=l.placa_vento(i) {return Some(t);}
        if let Some(t)=l.placa_arremesso(i) {return Some(t);}
        if let Some(t)=l.placa_lagrima(i) {return Some(t);}
        if let Some(t)=l.placa_tremar(i) {return Some(t);}
        if let Some(t)=l.placa_tempestade(i) {return Some(t);}
        if let Some(t)=l.placa_veneno(i) {return Some(t);}
        if let Some(t)=l.placa_laser(i) {return Some(t);}
        if let Some(t)=l.placa_inverno(i) {return Some(t);}
        if !ativo{return None}
        if let Some((atacante,_,t))=outra_acao {
            if i!=atacante {return (t>=0.399).then_some(t)}
        }
        (l.tempo>=0.399 && (alvo==i || l.dano(i)>0)).then_some(l.tempo)
    };
    let grupo = l.rivais.len() > 1;
    for (k, n) in l.oponentes().iter().enumerate() {
        let i = k + 1;
        if n.pv <= 0 || (!grupo && l.quadro <= 31 && n.pv == n.max) {
            continue;
        }
        let x = cabeca[i].0.round() as i32;
        let y = cabeca[i].1.round() as i32 - if n.condicao == 0 { 16 } else { 48 };
        let mira = grupo && n.alvo;
        let cor = if mira { SUN } else { 0x58f292 };
        if mira {
            // Ponta da mira, contorno escuro sobre o gelo e a grama.
            for h in 0..13 {
                t.caixa(x - 12 + h, y + 8 + h, 25 - 2 * h, 2, 0, INK, 256);
                if (2..=10).contains(&h) {
                    t.caixa(x - 10 + h, y + 8 + h, 21 - 2 * h, 1, 0, SUN, 256);
                }
            }
        }
        if instante(i).is_some() {
            continue;
        }
        t.caixa(x - 50, y - 6, 100, 12, 6, INK, 241);
        t.barra(x - 47, y - 3, 94, 6, n.pv as f32 / n.max.max(1) as f32, cor);
        let v = n.pv.to_string();
        if grupo {
            t.caixa(x - 34, y - 36, 68, 32, 10, INK, 241);
        }
        t.centro(x + 1, y - 18, &v, 19, INK);
        t.centro(x, y - 20, &v, 19, if mira { SUN } else { WHITE });
    }
    if ativo || (l.fase==0 && matches!(l.atual,1|5|9|12|13|14|15|18|19|7|22|23|24|32|40|47|50)) {
        for i in 0..l.lados.len() {
            let Some(tempo) = instante(i) else {continue};
            let dano = l.dano(i);
            let valor = dano.to_string();
            let texto = if dano > 0 {
                valor.as_str()
            } else if l.reforco() {
                "Reforço"
            } else if l.sem_alvo {
                "Confusão"
            } else if l.defesa && i == 0 && !l.especial {
                "Defesa"
            } else if l.msg.starts_with("Contra-") {
                "Contra-ataque"
            } else {
                "Errou"
            };
            let w = (24 + texto.chars().count() as i32 * if dano > 0 { 15 } else { 11 }).max(54);
            let x = cabeca[i].0.round() as i32;
            let y = (cabeca[i].1
                - if l.condicao(i) == 0 { 33. } else { 68. }
                - (tempo - 0.399) * 67.)
                .max(138.)
                .round() as i32;
            t.caixa(x - w / 2, y - 17, w, 36, 10, 0x06192d, 255);
            t.centro(
                x,
                y,
                texto,
                if dano > 0 { 23 } else { 17 },
                if dano > 0 { SUN } else { MINT },
            );
        }
    }

    if l.solo {
        // A revanche é autônoma. Não oferecer atalhos nem comandos aqui.
        t.painel(36, 43, 210, 65);
        t.centro(141, 76, "Sem ordens", 22, WHITE);
    } else if l.nos_itens {
        let lista = itens(j);
        let ini = l
            .selecao
            .saturating_sub(2)
            .min(lista.len().saturating_sub(5));
        let h = 81 + 42 * lista.len().min(5) as i32;
        t.painel(36, 43, 246, h);
        crate::icones::comando(t, 7, 77, 78, 42);
        t.texto(108, 78, "Itens", 23, WHITE);
        t.centro(
            229,
            79,
            &format!("{}/{}", l.selecao + 1, lista.len()),
            15,
            LIGHT,
        );
        for (i, &(id, nome)) in lista.iter().enumerate().skip(ini).take(5) {
            let y = 125 + 42 * (i - ini) as i32;
            let sel = i == l.selecao;
            t.caixa(50, y - 18, 218, 37, 10, if sel { SUN } else { NAVY }, 256);
            t.texto(63, y, nome, 18, if sel { INK } else { WHITE });
            t.centro(
                237,
                y,
                &format!("×{}", bolsa::quantidade(&j.f, id)),
                17,
                if sel { INK } else { MINT },
            );
        }
    } else {
        let n = l.ordens.len() as i32;
        let passo = match n {
            0..=2 => 95,
            3 => 84,
            4 => 77,
            _ => 328 / n,
        };
        let tam = (passo - if n >= 5 { 6 } else { 10 }).min(78);
        let w = (n * passo + 28).max(245);
        let centro = 36 + w / 2;
        let cy = 61 + tam / 2;
        t.painel(36, 43, w, tam + 88);
        for (i, &cmd) in l.ordens.iter().enumerate() {
            let indice = match cmd {
                Ordem::Livre => 0,
                Ordem::Atacar => 1,
                Ordem::Moderado => 2,
                Ordem::Afastar => 3,
                Ordem::Defender => 4,
                Ordem::Fugir => 5,
                Ordem::Tecnica(_) => 6,
                Ordem::Alvo => 8,
            };
            let x = centro + (2 * i as i32 - n + 1) * passo / 2;
            let ativo = l.selecao == i;
            t.caixa(
                x - tam / 2,
                cy - tam / 2,
                tam,
                tam,
                tam / 3,
                if ativo { SUN } else { 0x193550 },
                256,
            );
            if ativo {
                t.caixa(
                    x - tam / 2 + 4,
                    cy - tam / 2 + 4,
                    tam - 8,
                    tam - 8,
                    tam / 3 - 4,
                    0x22445a,
                    256,
                )
            }
            crate::icones::comando(t, indice, x, cy, tam * 79 / 100);
            if let Ordem::Tecnica(k) = cmd {
                let (x, y) = (x + tam / 2 - 8, cy + tam / 2 - 9);
                t.caixa(x - 10, y - 10, 20, 20, 9, INK, 255);
                t.centro(x, y, &(k + 1).to_string(), 14, SUN);
            }
            if l.ordem == cmd && !ativo {
                t.caixa(x - 8, cy + tam / 2 + 4, 16, 4, 2, MINT, 256)
            }
        }
        if let Some(o) = l.ordens.get(l.selecao) {
            let s = o.nome(l, &j.regras);
            let pts = ((w - 32) * 15 / (s.chars().count().max(1) as i32 * 10)).clamp(16, 26);
            t.centro(centro, tam + 94, &s, pts, WHITE)
        }
    }
    l.relogio_copa(t,j);
    t.painel(928, 30, 334, 93);
    for (y, nome, v, max, cor) in [
        (58, "PV", j.f.pv, j.f.max, 0xff7584),
        (95, "PM", j.f.pm, j.f.criacao.atributos[1], 0x66cdfc),
    ] {
        t.centro(963, y, nome, 20, cor);
        t.barra(998, y - 7, 166, 15, v as f32 / max.max(1) as f32, cor);
        t.centro(1211, y, &v.to_string(), 23, WHITE);
    }
    // Os temporizadores compartilhados com a outra campanha são desenhados
    // em duas linhas, y=134..193. Apresentá-los na base evita sobrepor os
    // efeitos e os valores de dano quando os lutadores avançam.
    let aviso = !l.solo && (l.socorro > 0 || (l.fase == 0 && l.msg.starts_with("Sem PM")));
    let topo = if aviso { 532 } else { 627 };
    let trocar = |t: &mut Tela| {
        let (acima, abaixo) = t.px.split_at_mut(topo * W);
        acima[134 * W..194 * W].swap_with_slice(&mut abaixo[..60 * W]);
    };
    trocar(t);
    l.indicadores(t, 0, 36);
    l.indicadores(t, l.foco, 823);
    trocar(t);
    let c = l.lados[0];
    let finalizando = l.fase == 1 && l.especial;
    if !l.solo && c.especial != 255 && (c.carga * 5 >= c.meta || finalizando || l.armado) {
        let x = 808;
        let frac = (c.carga as f32 / c.meta.max(1) as f32).clamp(0., 1.);
        t.caixa(x - 106, 39, 212, 67, 18, INK, 242);
        if finalizando || l.armado {
            t.centro(x, 60, "Alterne Q e E", 17, WHITE);
            t.barra(x - 88, 80, 176, 8, l.carga as f32 / 100., SUN);
        } else if c.pronto() {
            let (txt, cor) = if c.estado.obedece() {
                ("E    Golpe final", SUN)
            } else {
                ("Final bloqueado", LIGHT)
            };
            t.centro(x, 72, txt, 21, cor);
        } else {
            for (k, ch) in ["F", "I", "N", "A", "L"].iter().enumerate() {
                t.centro(
                    x - 68 + 34 * k as i32,
                    64,
                    ch,
                    23,
                    if frac * 5. >= (k + 1) as f32 {
                        SUN
                    } else {
                        0x51718b
                    },
                );
            }
            t.barra(x - 88, 86, 176, 6, frac, SUN);
        }
    }
    if aviso {
        t.caixa(330, 604, 620, 58, 19, INK, 245);
        t.centro(640, 633, &l.msg, 19, SUN);
    }
}
