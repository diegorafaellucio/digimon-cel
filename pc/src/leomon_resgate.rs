// GIAS07, DG.SCN 213110..214012. Coordenadas de marcha e das raízes
// em XZ de mundo. Só a apresentação usa a perspectiva do MAP.
// 213346..213362 e 213840..213852. As marchas continuam com o texto
// aberto. Ao confirmar, tempo_fala congela e m.q assume a partir daí.
// O controle continua usando um único movimento bloqueante por página.
const RES_ESPERA: f32 = 20.;
const RES_SAIDA: f32 = 41.;
const RES_FD: Pe = (-150., -550.);
const RES_FC: Pe = (-80., -300.);
const RES_PAT: Pe = (-254., 439.);
const RES_GOB: Pe = (-254., 1039.);
const RES_LEO: Pe = (-1165., -1846.);
const RES_OESTE: Pe = (-2323., 1264.);
const RES_NORTE: Pe = (0., 4000.);
const RES_SALTO: f32 = 17.;
const RES_GOLPE: f32 = RES_SALTO + 20.;
// Barreiras FD4A, 054A e 064A. Reservar cinco ciclos para os três giros.
const RES_RECUO: f32 = RES_GOLPE + 5.;
const RES_FUGA: f32 = RES_RECUO + 20.;
const RES_SAIU: f32 = RES_FUGA + 71.;

fn tela_resgate((x, z): Pe) -> Pe {
    let k = 1511. / (6886. * 0.6314484 + (10058. + z) * 0.7754179);
    (
        320. + k * x,
        384. + k * (6886. * 0.7754179 - (10058. + z) * 0.6314484),
    )
}
fn mundo_resgate((x, y): Pe) -> Pe {
    let v = (y - 384.) / 1511.;
    let k = 6886. / (0.6314484 + v * 0.7754179);
    (
        (x - 320.) * k / 1511.,
        k * (0.7754179 - v * 0.6314484) - 10058.,
    )
}
fn raiz_resgate(id: u32, anim: u8, a: Pe, b: Pe, q: f32) -> Pe {
    let (x, z) = (b.0 - a.0, b.1 - a.1);
    let d = x.hypot(z);
    let (lado, frente) = crate::atores::raiz_leomon(id, anim, q.clamp(0., 20.));
    (
        a.0 + (frente * x - lado * z) / d,
        a.1 + (frente * z + lado * x) / d,
    )
}
fn giro_resgate(a: f32, b: f32, u: f32) -> f32 {
    let d = b - a;
    a + d.sin().atan2(d.cos()) * u.clamp(0., 1.)
}

fn passos_resgate(id: u32, a: Pe, b: Pe) -> f32 {
    let d = (a.0 - b.0).hypot(a.1 - b.1);
    if id == 0 {
        return (d / 50.).ceil();
    }
    (0..=200)
        .find(|&q| crate::atores::avanco_corrida(id, q as f32) >= d)
        .map(|q| q as f32)
        .unwrap_or_else(|| (d / 40.).ceil())
}
fn correr_resgate(id: u32, a: Pe, b: Pe, q: f32, fim: f32) -> AtorCanion {
    let ang = olhar_gc(tela_resgate(a), tela_resgate(b));
    if q >= fim {
        return AtorCanion::novo(id, tela_resgate(b), ang).pose(0, q - fim);
    }
    let d = (a.0 - b.0).hypot(a.1 - b.1).max(0.01);
    let (anim, s) = if id == 0 {
        (3, 50. * q)
    } else {
        let r = crate::atores::avanco_corrida(id, q);
        (
            4,
            if crate::atores::avanco_corrida(id, fim) > 0. {
                r
            } else {
                40. * q
            },
        )
    };
    AtorCanion::novo(id, tela_resgate(interpolar_gc(a, b, s / d)), ang).pose(anim, q)
}

fn dupla_resgate(id: u32, (t, p): (Pe, Pe)) -> [f32; 2] {
    [
        passos_resgate(0, mundo_resgate(t), RES_FD),
        passos_resgate(id, mundo_resgate(p), RES_FC),
    ]
}
fn etapas_resgate(id: u32, origem: (Pe, Pe), i: u8, entrada: bool, leitura: f32) -> f32 {
    match (entrada, i) {
        // A câmera volta em q90. Completar a marcha de EGOB quatro ciclos depois.
        (true, 0) => 94.,
        (false, 0) => 5.,
        (false, 1) => 15.,
        // Os vinte ciclos da câmera correm junto com os passos ainda
        // pendentes. Dar os dez giros finais com a dupla já em posição.
        (false, 3) => {
            let [t, p] = dupla_resgate(id, origem);
            (t.max(p) - leitura).max(20.) + 10.
        }
        (false, 4) => RES_SAIU + 10.,
        (false, 8) => RES_ESPERA,
        (false, 9) => 45. + 10.,
        _ => 0.,
    }
}
fn duracao_resgate(j: &crate::jogo::Jogo, i: u8, entrada: bool) -> f32 {
    let origem =
        j.pc.origem_leomon
            .unwrap_or((tela_resgate(RES_FD), tela_resgate(RES_FC)));
    etapas_resgate(j.f.amigo, origem, i, entrada, j.pc.tempo_fala * 20.)
}

fn efeitos_resgate(
    id: u32,
    origem: (Pe, Pe),
    i: u8,
    m: MovimentoLeomon,
    ate: f32,
    // None durante a leitura, Some(ciclos lidos) depois da confirmação.
    leitura: Option<f32>,
    tocar: &mut dyn FnMut(u8),
) {
    let fim = ate.min(m.fim);
    let decorrido = leitura.unwrap_or(0.);
    // Unir os relógios de Leomon e Patamon em ordem temporal inclusive
    // quando X ocorre entre duas amostras ou um quadro cobre muitos passos.
    let mut eventos = Vec::new();
    let mut clipe = |n: u32, c: u8, base: f32, inicio: u32, dur: f32| {
        let a = (m.q - base).max(0.).floor() as u32;
        let b = (fim - base).min(dur).floor() as u32;
        for k in a..=b {
            let instante = base + (k as f32).max(0.001);
            if (k as f32) < dur && m.q < instante && instante <= fim {
                if let Some(slot) = crate::atores::som_leomon(n, c, inicio + k) {
                    eventos.push((instante, slot));
                }
            }
        }
    };
    match (m.entrada, i) {
        (true, 0) => {
            clipe(151, 4, 20., 0, 53.);
            clipe(125, 4, 20., 0, 74.);
        }
        (false, 3) => {
            let [dt, dp] = dupla_resgate(id, origem);
            clipe(0, 3, -decorrido, 0, dt);
            clipe(id, 4, -decorrido, 0, dp);
        }
        (false, 4) => {
            clipe(166, 28, RES_SALTO, 0, 20.);
            clipe(125, 40, RES_RECUO, 0, 20.);
            clipe(125, 4, RES_FUGA, 0, 71.);
            if m.q < RES_GOLPE && RES_GOLPE <= fim {
                eventos.push((RES_GOLPE, 114));
            }
        }
        (false, 8) => clipe(166, 4, 0., 0, RES_ESPERA),
        (false, 9) => {
            clipe(
                166,
                4,
                -decorrido,
                RES_ESPERA as u32,
                RES_SAIDA - RES_ESPERA,
            );
            if leitura.is_some() {
                clipe(151, 4, 0., 0, 45.);
            }
        }
        _ => return,
    }
    eventos.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, slot) in eventos {
        tocar(slot);
    }
}
fn sons_resgate(
    j: &crate::jogo::Jogo,
    i: u8,
    m: MovimentoLeomon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    let origem =
        j.pc.origem_leomon
            .unwrap_or((tela_resgate(RES_FD), tela_resgate(RES_FC)));
    efeitos_resgate(
        j.f.amigo,
        origem,
        i,
        m,
        ate,
        Some(j.pc.tempo_fala * 20.),
        tocar,
    );
}
fn sons_leitura_resgate(
    j: &crate::jogo::Jogo,
    i: u8,
    antes: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    let Some(origem) = j.pc.origem_leomon else {
        return;
    };
    // Este intervalo de áudio não ocupa cena_leomon. A caixa de diálogo
    // segue visível e a confirmação é aceita até no primeiro quadro.
    let faixa = MovimentoLeomon {
        q: antes,
        fim: ate,
        entrada: false,
    };
    efeitos_resgate(j.f.amigo, origem, i, faixa, ate, None, tocar);
}

fn plano_resgate(j: &crate::jogo::Jogo, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    palco_resgate(
        j.f.amigo,
        j.pc.origem_leomon.unwrap_or((t, p)),
        i,
        j.pc.cena_leomon,
        j.pc.tempo_fala * 20.,
    )
}

fn palco_resgate(
    id: u32,
    (t, p): (Pe, Pe),
    i: u8,
    m: Option<MovimentoLeomon>,
    fala: f32,
) -> PlanoCanion {
    use std::f32::consts::PI;
    let entrada = m.is_some_and(|m| m.entrada);
    let saida = m.is_some_and(|m| !m.entrada);
    let q = m.map_or(0., |m| m.q.clamp(0., m.fim));
    let tempo = if matches!(i, 3 | 9) {
        fala + q
    } else if m.is_some() {
        q
    } else {
        fala
    };
    let t0 = tela_resgate(RES_FD);
    let p0 = tela_resgate(RES_FC);
    let vitima = tela_resgate(RES_PAT);
    let inimigo = tela_resgate(RES_GOB);
    let alto = (145.442, 290.901);
    let solo = tela_resgate(RES_LEO);
    let pouso = raiz_resgate(166, 28, RES_LEO, RES_GOB, 20.);
    let heroi = tela_resgate(pouso);
    let norte = (296.699, 162.936);
    // O diálogo começa em y=502 na tela. Reservar a borda inferior
    // para a dupla, inclusive quando o parceiro parou atrás do jogador.
    let dupla = ((t.0 + vitima.0) * 0.5, (t.1.max(p.1) - 45.).max(261.));
    // Camera::nova ancora o centro em 57% dos 720 px, com texto em y=502.
    // Em y=258 o painel cortava os pés do treinador na fala 3.
    let reuniao = (309., 276.);
    // Margem inferior para o painel de texto na chegada e no salto.
    let chegada = (238.438, 274.);
    let conversa = (312., 268.);
    let mut cena = PlanoCanion {
        centro: dupla,
        zoom: 2.22,
        atores: Vec::with_capacity(5),
    };

    if i == 0 && entrada {
        let subir = (q - 5.) / 15.;
        let voltar = (q - 65.) / 25.;
        cena.centro = interpolar_gc(interpolar_gc(t, norte, subir), dupla, voltar);
        cena.zoom = 2.8 - 0.58 * subir.clamp(0., 1.);
        cena.atores.push(AtorCanion::novo(0, t, PI).pose(0, q));
        cena.atores.push(AtorCanion::novo(id, p, PI).pose(0, q));
        if q >= 5. {
            for (n, inicio, fim, dur) in [
                (151, (-105., 3253.), RES_PAT, 53.),
                (125, (-105., 3803.), RES_GOB, 74.),
            ] {
                let ator = if q < 20. {
                    AtorCanion::novo(n, tela_resgate(inicio), 0.).pose(0, q - 5.)
                } else {
                    let mut a = correr_resgate(n, inicio, fim, q - 20., dur);
                    a.angulo = giro_resgate(a.angulo, 0., (q - 65.) / 5.);
                    a
                };
                cena.atores.push(ator);
            }
        }
        return cena;
    }

    // O modelo grande de FC, se sobreposto aos pés do MAP, esconde EPAT.
    // Definir a lateral pelo lado de chegada, evitando cruzar o treinador.
    // A folga extra à esquerda preserva a linha de visão até o Patamon.
    // O percurso, os sons de passos e a retomada permanecem nos XZ do disco.
    let margem = (crate::portes::raio(id) * 1.5 + 11.).clamp(24., 90.);
    let margem = if p.0 < t.0 - 16. {
        -margem - 16.
    } else {
        margem
    };
    let volta = if i == 9 {
        ((q - 45.) / 10.).clamp(0., 1.)
    } else if i >= 10 {
        1.
    } else {
        0.
    };
    let mut fd = AtorCanion::novo(0, t0, olhar_gc(t0, vitima)).pose(0, tempo);
    let mut fc = AtorCanion::novo(id, p0, PI).pose(0, tempo);
    if i < 3 {
        let (gesto, quadro) = match i {
            1 if saida => (7, q),
            2 => (7, 15. + fala),
            _ => (0, tempo),
        };
        let ang = giro_resgate(0., olhar_gc(vitima, t), if i == 0 { q / 5. } else { 1. });
        cena.atores.extend([
            AtorCanion::novo(0, t, PI).pose(gesto, quadro),
            AtorCanion::novo(id, p, PI).pose(0, tempo),
            AtorCanion::novo(151, vitima, ang).pose(0, tempo),
            AtorCanion::novo(125, inimigo, 0.).pose(0, tempo),
        ]);
        return cena;
    }

    fc.pe.0 += margem * (1. - volta);
    let mut pat = AtorCanion::novo(151, vitima, olhar_gc(vitima, t0)).pose(0, tempo);
    let mut gob = AtorCanion::novo(125, inimigo, 0.).pose(0, tempo);
    if i == 3 {
        let [dt, dp] = dupla_resgate(id, (t, p));
        fd = correr_resgate(0, mundo_resgate(t), RES_FD, tempo, dt);
        fc = correr_resgate(id, mundo_resgate(p), RES_FC, tempo, dp);
        let f = (tempo / dp.max(1.)).min(1.);
        fc.pe.0 += margem * f;
        fd.angulo = giro_resgate(fd.angulo, olhar_gc(t0, vitima), (tempo - dt + 4.) / 4.);
        fc.angulo = giro_resgate(
            olhar_gc(p, (p0.0 + margem, p0.1)),
            PI,
            (tempo - dp + 4.) / 4.,
        );
        pat.angulo = olhar_gc(vitima, fd.pe);
        // Deslocar o enquadramento com os pés e tomar a posição atual
        // como origem do panorama, mesmo com confirmação imediata.
        let u = (tempo / dt.max(dp).max(1.)).min(1.);
        cena.centro = interpolar_gc(dupla, reuniao, u);
        cena.zoom += 0.48 * u;
        if !saida {
            cena.atores.extend([fd, fc, pat, gob]);
            return cena;
        }
    }

    let ataque = olhar_gc(solo, inimigo);
    let mut leo = AtorCanion::novo(166, heroi, olhar_gc(heroi, vitima)).pose(0, tempo);
    let mut mostrar_gob = false;
    let mut mostrar_leo = true;
    let mut mostrar_pat = true;
    if i <= 4 {
        mostrar_gob = true;
        let u = if i == 3 { q / 20. } else { 1. };
        let giro = if i == 3 {
            m.map_or(0., |m| (q - m.fim + 10.) / 10.)
        } else {
            1.
        };
        let a = if i == 4 { q } else { 0. };
        let virada = (a - RES_GOLPE) / 5.;
        cena.centro = interpolar_gc(cena.centro, chegada, u);
        cena.zoom += (2.7 - cena.zoom) * u.min(1.);
        // Recuperar a altura do plano do salto quando o painel fecha.
        let salto = (238.438, 245.);
        cena.centro = interpolar_gc(cena.centro, salto, a / 15.);
        fd.angulo = giro_resgate(fd.angulo, olhar_gc(t0, alto), giro);
        fd.angulo = giro_resgate(fd.angulo, olhar_gc(t0, heroi), virada);
        pat.angulo = giro_resgate(pat.angulo, olhar_gc(vitima, alto), a / 10.);
        pat.angulo = giro_resgate(pat.angulo, olhar_gc(vitima, heroi), virada);
        gob.angulo = giro_resgate(0., olhar_gc(inimigo, alto), a / 10.);
        gob.angulo = giro_resgate(gob.angulo, olhar_gc(inimigo, heroi), virada);
        if a < 15. {
            // Passeio já desconta a elevação em pixels lógicos de y.
            leo = AtorCanion::novo(166, (alto.0, solo.1), giro_resgate(2.1879, ataque, giro))
                .altura(solo.1 - alto.1)
                .pose(0, tempo);
        } else if a < RES_GOLPE {
            // 0772 zera Y. Usar a primeira amostra suspensa nos dois ciclos
            // até 0056, sem duplicar a altura que já está na pose do #28.
            let v = (a - RES_SALTO).max(0.);
            let xz = raiz_resgate(166, 28, RES_LEO, RES_GOB, v);
            leo = AtorCanion::novo(166, tela_resgate(xz), ataque).pose(28, v);
        } else {
            leo.angulo = giro_resgate(ataque, leo.angulo, (a - RES_SAIU - 5.) / 5.);
            leo.clipe = Some((0, a - RES_GOLPE));
            let recuo = raiz_resgate(125, 40, RES_GOB, pouso, a - RES_RECUO);
            if a >= RES_SAIU {
                mostrar_gob = false;
            } else if a >= RES_FUGA {
                gob = correr_resgate(125, recuo, RES_NORTE, a - RES_FUGA, 71.);
            } else if a >= RES_RECUO {
                gob = gob.pose(40, a - RES_RECUO);
                gob.pe = tela_resgate(recuo);
            }
            let u = ((a - RES_GOLPE) / 35.).min(1.);
            cena.centro = interpolar_gc(salto, conversa, u);
            cena.zoom += 0.35 * u;
        }
    } else {
        cena.centro = interpolar_gc(conversa, t0, volta);
        cena.zoom = 3.05;
        fd.angulo = olhar_gc(t0, heroi);
        pat.angulo = olhar_gc(vitima, heroi);
        if (i == 8 && saida) || i == 9 {
            // DG.SCN 213840 espera vinte ciclos até "Ei, espere!". Leomon
            // continua no quadro em que estava. EPAT só sai ao fechar a fala.
            let corrida = if i == 8 { q } else { RES_ESPERA + tempo };
            leo = correr_resgate(166, pouso, RES_OESTE, corrida, RES_SAIDA);
            pat.angulo = olhar_gc(vitima, leo.pe);
            mostrar_leo = corrida < RES_SAIDA;
        }
        if i >= 9 {
            if i == 9 && saida {
                pat = correr_resgate(151, RES_PAT, RES_OESTE, q, 45.);
            }
            mostrar_leo &= i == 9;
            mostrar_pat = i == 9 && q < 45.;
        }
    }
    cena.atores.extend([fd, fc]);
    if mostrar_pat {
        cena.atores.push(pat);
    }
    if mostrar_gob {
        cena.atores.push(gob);
    }
    if mostrar_leo {
        cena.atores.push(leo);
    }
    cena
}

#[cfg(test)]
mod testes_resgate_gias07 {
    use super::*;

    const ORIGEM: (Pe, Pe) = ((315., 335.), (360., 352.));

    fn mov(i: u8, entrada: bool, q: f32) -> MovimentoLeomon {
        MovimentoLeomon {
            entrada,
            q,
            fim: etapas_resgate(5, ORIGEM, i, entrada, 0.),
        }
    }
    fn plano(i: u8, entrada: bool, q: f32) -> PlanoCanion {
        palco_resgate(5, ORIGEM, i, Some(mov(i, entrada, q)), 0.)
    }
    fn ator(c: &PlanoCanion, id: u32) -> &AtorCanion {
        c.atores.iter().find(|a| a.id == id).unwrap()
    }
    fn perto(a: Pe, b: Pe) {
        assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.01, "{a:?} != {b:?}");
    }

    #[test]
    fn leomon_resgate_gias07_corridas_e_camera() {
        assert_eq!(plano(0, true, 4.9).atores.len(), 2);
        let norte = plano(0, true, 20.);
        perto(norte.centro, (296.699, 162.936));
        perto(ator(&norte, 151).pe, (309.185, 68.231));
        perto(ator(&norte, 125).pe, (309.490, 42.391));
        assert_eq!(passos_resgate(151, (-105., 3253.), RES_PAT), 53.);
        assert_eq!(passos_resgate(125, (-105., 3803.), RES_GOB), 74.);
        let espera = plano(0, true, 94.);
        perto(ator(&espera, 151).pe, (289.266, 228.058));
        perto(ator(&espera, 125).pe, (290.370, 189.463));
        assert_eq!(ator(&plano(1, false, 13.), 0).clipe, Some((7, 13.)));
        let marcha = palco_resgate(5, ORIGEM, 3, None, 1.);
        assert_eq!(ator(&marcha, 0).clipe, Some((3, 1.)));
        assert_eq!(ator(&marcha, 5).clipe, Some((4, 1.)));
        let fim = palco_resgate(5, ORIGEM, 3, None, 400.);
        perto(ator(&fim, 0).pe, (300.663, 298.363));
        assert!(ator(&fim, 5).pe.0 > 358.);
        assert_eq!(fim.atores.len(), 4);
    }

    #[test]
    fn leomon_resgate_salto_reacao_e_retirada() {
        let alto = plano(3, false, 30.);
        let l = ator(&alto, 166);
        perto((l.pe.0, l.pe.1 - l.elevacao), (145.442, 290.901));
        for (q, pe) in [
            (4., (153.721, 416.134)),
            (10., (208.166, 324.461)),
            (15., (261.497, 236.661)),
            (17., (281.963, 202.967)),
        ] {
            let p = plano(4, false, RES_SALTO + q);
            let a = ator(&p, 166);
            assert_eq!(a.clipe, Some((28, q)));
            assert_eq!(a.elevacao, 0.);
            perto(a.pe, pe);
        }
        let reacao = plano(4, false, RES_RECUO + 16.);
        assert_eq!(ator(&reacao, 125).clipe, Some((40, 16.)));
        let fuga = plano(4, false, RES_FUGA);
        perto(ator(&fuga, 166).pe, (279.688, 206.621));
        perto(ator(&fuga, 125).pe, (302.295, 170.309));
        assert_eq!(ator(&fuga, 125).clipe, Some((4, 0.)));
        assert!(plano(4, false, RES_SAIU).atores.iter().all(|a| a.id != 125));
        let oeste = palco_resgate(5, ORIGEM, 9, None, RES_SAIDA - RES_ESPERA - 0.01);
        assert!((oeste.centro.0 - ator(&oeste, 166).pe.0) * oeste.zoom > 720.);
        let fim = plano(9, false, 55.);
        assert_eq!(fim.atores.len(), 2);
        perto(ator(&fim, 0).pe, (300.663, 298.363));
        perto(ator(&fim, 5).pe, (309.855, 279.737));
    }

    #[test]
    fn leomon_resgate_sons_independentes_da_taxa_de_quadros() {
        let ouvir = |i, entrada, dt: f32| {
            let mut m = mov(i, entrada, 0.);
            let mut sons = Vec::new();
            while m.q < m.fim {
                let fim = (m.q + dt).min(m.fim);
                efeitos_resgate(5, ORIGEM, i, m, fim, Some(0.), &mut |s| sons.push(s));
                m.q = fim;
            }
            sons
        };
        for (i, entrada) in [(0, true), (3, false), (4, false), (8, false), (9, false)] {
            assert_eq!(ouvir(i, entrada, 0.31), ouvir(i, entrada, 300.));
        }
        let mut marcas = Vec::new();
        for q in 1..=RES_FUGA as u32 {
            efeitos_resgate(
                5,
                ORIGEM,
                4,
                mov(4, false, (q - 1) as f32),
                q as f32,
                Some(0.),
                &mut |slot| marcas.push((q, slot)),
            );
        }
        marcas.retain(|(q, _)| *q < RES_FUGA as u32);
        assert_eq!(marcas, [(24, 10), (37, 114), (51, 35)]);
    }

    #[test]
    fn leomon_resgate_confirmacao_nao_reinicia_marcha_nem_camera() {
        let esquerda = ((320., 335.), (254., 354.));
        for origem in [ORIGEM, esquerda, ((432., 338.), (493., 372.))] {
            for i in [3, 9] {
                for lido in [0., 0.49, 2., 6.25, 18.7, 20., 35., 80.] {
                    let fim = etapas_resgate(5, origem, i, false, lido);
                    let lendo = palco_resgate(5, origem, i, None, lido);
                    let inicio = MovimentoLeomon {
                        q: 0.,
                        entrada: false,
                        fim,
                    };
                    let confirmou = palco_resgate(5, origem, i, Some(inicio), lido);
                    perto(lendo.centro, confirmou.centro);
                    assert!((lendo.zoom - confirmou.zoom).abs() < 0.001);
                    for a in &lendo.atores {
                        let b = ator(&confirmou, a.id);
                        perto(a.pe, b.pe);
                        if i == 3 || a.id == 166 {
                            assert_eq!(a.clipe, b.clipe);
                        }
                    }
                    let saida = palco_resgate(
                        5,
                        origem,
                        i,
                        Some(MovimentoLeomon { q: fim, ..inicio }),
                        lido,
                    );
                    let proxima = palco_resgate(5, origem, i + 1, None, 0.);
                    perto(saida.centro, proxima.centro);
                    for a in &saida.atores {
                        perto(a.pe, ator(&proxima, a.id).pe);
                    }
                }
            }
        }
        let oeste = plano(8, false, 20.);
        let lendo = palco_resgate(5, ORIGEM, 9, None, 0.);
        perto(ator(&oeste, 166).pe, ator(&lendo, 166).pe);
        let dois = palco_resgate(5, ORIGEM, 9, Some(mov(9, false, 5.)), 1.5);
        assert_eq!(ator(&dois, 166).clipe, Some((4, 26.5)));
        assert_eq!(ator(&dois, 151).clipe, Some((4, 5.)));
        assert!(ator(&dois, 166).pe.0 < ator(&dois, 151).pe.0);
        let reuniao = palco_resgate(5, esquerda, 3, None, 90.);
        assert!(ator(&reuniao, 5).pe.0 < ator(&reuniao, 151).pe.0 - 48.);
        for a in &reuniao.atores {
            let y = 720. * 0.57 + (a.pe.1 - reuniao.centro.1) * reuniao.zoom;
            assert!((0.0..494.).contains(&y));
        }
    }

    #[test]
    fn leomon_resgate_som_da_leitura_sem_passos_em_dobro() {
        for (i, id, ini, n) in [
            (3, 5, 0, dupla_resgate(5, ORIGEM)[1] as u32),
            (9, 166, 20, 41),
        ] {
            let mut original = (ini..n)
                .filter_map(|q| crate::atores::som_leomon(id, 4, q))
                .collect::<Vec<_>>();
            if i == 3 {
                original.extend(
                    (0..dupla_resgate(5, ORIGEM)[0] as u32)
                        .filter_map(|q| crate::atores::som_leomon(0, 3, q)),
                );
            } else {
                original.extend((0..45).filter_map(|q| crate::atores::som_leomon(151, 4, q)));
            }
            assert!(!original.is_empty());
            original.sort_unstable();
            for lido in [0., 0.001, 0.21, 2., 9.5, 20., 21., 60.] {
                let mut ouvido = Vec::new();
                for (dur, marco) in [
                    (lido, None),
                    (etapas_resgate(5, ORIGEM, i, false, lido), Some(lido)),
                ] {
                    let mut m = MovimentoLeomon {
                        q: 0.,
                        entrada: false,
                        fim: dur,
                    };
                    while m.q < dur {
                        let ate = (m.q + 0.31).min(dur);
                        efeitos_resgate(5, ORIGEM, i, m, ate, marco, &mut |s| ouvido.push(s));
                        m.q = ate;
                    }
                }
                ouvido.sort_unstable();
                assert_eq!(original, ouvido, "fala {i} confirmada em {lido}");
            }
        }
    }
}
