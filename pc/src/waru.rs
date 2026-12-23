// OMOC08/5. Os números seguem as 37 caixas de diálogo de DG.SCN.
// Só a espera inicial e o gesto de cada fala bloqueiam a confirmação.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CenaWaru {
    pub(crate) i: u8,
    pub(crate) q: f32,
    pub(crate) movimento: bool,
    origem: Option<(Pe, Pe)>,
    pequena: bool,
}
impl CenaWaru {
    fn nova(i: u8) -> Self {
        Self {
            i,
            q: 0.,
            movimento: duracao_waru(i) > 0.,
            origem: None,
            pequena: false,
        }
    }
}
pub(crate) fn pausa_waru(j: &crate::jogo::Jogo) -> bool {
    j.pc.waru.is_some_and(|w| w.movimento)
}

const FALAS_WARU: [(u8, &str); 37] = [
    (0, "Chega de brincadeira!"),
    (70, "Está bem. Acho que não vou fazer isso outra vez."),
    (0, "Acho que chegamos à última sala."),
    (254, "Qual delas?"),
    (0, "Essa voz... Parece a do WaruMonzaemon!"),
    (
        70,
        "Uma caixa grande e uma pequena. Sei o que você está pensando!",
    ),
    (0, "Qual caixa vou abrir?"),
    (0, "Ué? Aaaah!"),
    (70, "Ha, ha! Errou, bobão!"),
    (70, "Ah, você me encontrou! He, he! Está nervoso?"),
    (0, "Droga, o que tem de tão engraçado?"),
    (
        70,
        "Calma! O que você veio fazer aqui? Quer trabalhar para mim?",
    ),
    (0, "Devolva o amigo que você sequestrou!"),
    (
        70,
        "Amigo? Do que você está falando? Tenho cara de quem faria isso?",
    ),
    (0, "Tem!"),
    (70, "Acertou de novo! Fui eu mesmo!"),
    (
        70,
        "Mas você não vai levá-lo de volta. Eu sou WaruMonzaemon!",
    ),
    (0, "Então vou ter que obrigar você!"),
    (70, "Está brincando? Você vai me derrotar?"),
    (70, "É melhor acordar e encarar a realidade!"),
    (0, "Agora devolva o amigo que você sequestrou!"),
    (70, "Ugh... Impossível! Não acredito que perdi..."),
    (0, "Vamos!"),
    (70, "Está bem... Não tenho escolha. Pegue."),
    (0, "Hein? Uau... Ei!"),
    (0, "Ei! Pare de brincar! Já chega!"),
    (70, "Não entende uma piada? Aqui. É este."),
    (0, "O que é isso? Uma engrenagem."),
    (70, "Isso mesmo."),
    (0, "Esse é o amigo deles?!"),
    (70, "Só peguei isso. É sério."),
    (0, "Vou levar isto de volta por enquanto."),
    (0, "E você, nada de aprontar outra vez!"),
    (70, "Está bem. Acho que isso não vai se repetir."),
    (0, "É difícil acreditar, mas tenho muita coisa para fazer."),
    (
        0,
        "A mochila está cheia. Vou liberar espaço e voltar para buscar a Engrenagem.",
    ),
    (0, "Recebi uma Engrenagem! Vou levá-la de volta a Tinmon."),
];
fn pagina_waru(j: &mut crate::jogo::Jogo, mut w: CenaWaru, i: u8) {
    let (a, msg) = FALAS_WARU[i as usize];
    let nome = match a {
        0 => j.f.jogador.clone(),
        254 => "???".to_string(),
        _ => "WaruMonzaemon".to_string(),
    };
    j.dizer(&nome, msg);
    j.escolha = 0;
    j.pc.brinquedo = if i == 6 {
        EventoBrinquedo::Caixas
    } else {
        EventoBrinquedo::Fora
    };
    w.i = i;
    w.q = 0.;
    w.movimento = duracao_waru(i) > 0.;
    j.pc.waru = Some(w);
}

fn receber_waru(j: &mut crate::jogo::Jogo, w: CenaWaru) {
    // Na janela PC sem descarte forçado, o estágio 5 permite voltar
    // com espaço mesmo se o jogador tiver saído da sala ou recarregado.
    let recebeu = crate::bolsa::receber(&mut j.f, 120, 1);
    if recebeu {
        j.f.campanha.marcar(270);
        j.f.campanha.mudar(271, 0);
    }
    pagina_waru(j, w, if recebeu { 36 } else { 35 });
}
fn caixas(j: &mut crate::jogo::Jogo) -> bool {
    if j.f.campanha.flag(270) {
        pagina_waru(j, CenaWaru::nova(0), 0)
    } else if j.f.campanha.etapa(271) == 5 {
        receber_waru(j, CenaWaru::nova(35))
    } else {
        pagina_waru(j, CenaWaru::nova(2), 2)
    }
    true
}
pub fn derrotar_urso(j: &mut crate::jogo::Jogo) -> Option<String> {
    let c = &mut j.f.campanha;
    if c.flag(270) || c.etapa(271) != 6 {
        return None;
    }
    c.mudar(271, 5);
    // A primeira fala volta pela fila normal depois do painel de vitória.
    let (a, txt) = FALAS_WARU[20];
    c.falas.push_back((a.into(), txt.into()));
    let mut w = CenaWaru::nova(20);
    w.pequena = j.pc.pequena_waru;
    w.origem = Some((FD_WARU, FC_WARU));
    j.pc.waru = Some(w);
    Some("WaruMonzaemon foi derrotado!".into())
}
fn fechar_waru(j: &mut crate::jogo::Jogo, w: CenaWaru) {
    use crate::jogo::Modo;
    match w.i {
        1 | 35 | 36 => {
            if w.i != 1 && w.origem == Some((FD_WARU, FC_WARU)) {
                j.pc.retomada_canion = Some((151, FD_WARU, Some(FC_WARU)));
            }
            j.pc.waru = None;
            j.pc.brinquedo = EventoBrinquedo::Fora;
            j.modo = Modo::Atlas;
            j.pc.tempo_fala = 0.;
        }
        6 => pagina_waru(j, w, if w.pequena { 9 } else { 7 }),
        8 | 9 => pagina_waru(j, w, 10),
        19 => {
            // 001c 0001 fecha a fuga. O ponto no MAP é a caixa fechada,
            // que já ficou para trás desde a aterrissagem do 056C.
            j.pc.pequena_waru = w.pequena;
            j.pc.waru = None;
            j.pc.brinquedo = EventoBrinquedo::Fora;
            j.pc.tempo_fala = 0.;
            j.f.campanha.mudar(271, 6);
            j.modo = Modo::Atlas;
            let v = guarda_brinquedo(151, 70).expect("ficha de WaruMonzaemon");
            j.desafiar(
                Npc {
                    id: 70,
                    p: PE_WARU,
                    ang: 0.,
                    combate: true,
                    pv: v.pv,
                    bits: v.bits,
                },
                151,
            );
        }
        34 => receber_waru(j, w),
        _ => pagina_waru(j, w, w.i + 1),
    }
}

pub(crate) fn animar_waru(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{BAIXO, CIMA, CLICK, COMPARAR, DIR, ESQ, OK, VOLTAR};
    let Some(mut w) = j.pc.waru else { return false };
    let delta = dt.max(0.) * 20.;
    if w.movimento {
        let fim = duracao_waru(w.i);
        let ate = (w.q + delta).min(fim);
        sons_waru(w, w.q, ate, j.f.amigo, &mut |v| s.efeito(v));
        w.q = ate;
        w.movimento = ate < fim;
        if !w.movimento && w.i == 37 {
            w.i = 19;
            fechar_waru(j, w);
        } else {
            j.pc.waru = Some(w)
        }
        return true;
    }
    let de = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    let at = j.pc.tempo_fala * 20.;
    sons_espera_waru(w.i, de, at, &mut |v| s.efeito(v));
    if w.i == 6 {
        if k.nova(CIMA | BAIXO | ESQ | DIR) {
            j.escolha = 1 - usize::from(j.escolha == 1);
            s.efeito(0);
            return true;
        }
        if k.nova(CLICK) {
            if !(833..1242).contains(&k.mouse.0)
                || !(363..471).contains(&k.mouse.1)
                || (k.mouse.1 - 363) % 54 >= 48
            {
                return true;
            }
            j.escolha = ((k.mouse.1 - 363) / 54) as usize;
        }
        w.pequena = k.nova(VOLTAR | COMPARAR) || j.escolha == 1;
    }
    if k.nova(OK | VOLTAR | CLICK | COMPARAR) {
        s.efeito(1);
        if w.i == 19 {
            w.i = 37;
            w.movimento = true;
            w.q = 0.;
            j.pc.waru = Some(w);
        } else {
            fechar_waru(j, w)
        }
    }
    true
}
pub(crate) fn quadro_waru(
    j: &mut crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if area != 151 || !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let w = j.pc.waru.as_mut()?;
    let (a, b) = *w.origem.get_or_insert(if w.i == 20 {
        (FD_WARU, FC_WARU)
    } else {
        (t, p)
    });
    Some(plano_waru(*w, j.pc.tempo_fala * 20., a, b, j.f.amigo))
}
// OMOC08 / 5. Laudo dos movimentos de 418084, 418956, 420410 e 420536.
// O clipe 19 é um gesto do treinador, a fala 19 precede a luta.
const FD_WARU: Pe = (155.625, 249.834);
const FC_WARU: Pe = (226.600, 249.834);
const PE_WARU: Pe = (191.267, 188.777);
const HAGU_WARU: Pe = (192., 210.144);
fn duracao_waru(i: u8) -> f32 {
    match i {
        2 => 60.,
        3 => 65.,
        4 => 45.,
        7 => 56.,
        8 | 9 => 90.,
        10 | 12 | 20 | 22 => 5.,
        24 => 78.,
        25 | 26 | 29 => 20.,
        27 => 30.,
        32 => 25.,
        37 => 1.,
        _ => 0.,
    }
}
fn tela_waru((x, z): Pe, y: f32) -> Pe {
    let (a, b) = (y + 1674., z + 2636.);
    let k = 463. / (0.53608784 * a + 0.84416221 * b);
    (192. + x * k, 192. + k * (0.84416221 * a - 0.53608784 * b))
}
fn piso_waru((x, y): Pe) -> Pe {
    let (s, t) = ((x - 192.) / 463., (y - 192.) / 463.);
    let k = 1674. / (0.53608784 + 0.84416221 * t);
    (s * k, k * (0.84416221 - 0.53608784 * t) - 2636.)
}
fn passo_waru(id: u32, de: Pe, para: Pe, q: f32) -> (Pe, bool) {
    let a = piso_waru(de);
    let n = (para.0 - a.0).hypot(para.1 - a.1);
    let d = avanco_emon(id, q).0;
    if n < d + 0.02 {
        return (tela_waru(para, 0.), false);
    }
    (tela_waru(interpolar_gc(a, para, d / n), 0.), true)
}
fn caminhos_waru(t: Pe, p: Pe, id: u32, q: f32) -> [(Pe, bool); 2] {
    let fc = if q < 20. {
        (p, false)
    } else {
        passo_waru(id, p, (195., -608.), q - 20.)
    };
    let fd0 = passo_waru(0, t, (14., -754.), q.min(20.));
    let fd = if q < 20. {
        fd0
    } else {
        passo_waru(0, fd0.0, (-205., -608.), q - 20.)
    };
    if q < 60. {
        [fd, fc]
    } else {
        [(FD_WARU, false), (FC_WARU, false)]
    }
}
fn salto_waru(q: f32) -> (Pe, f32) {
    // 0572 desloca Y em dez ciclos até -2000. 056C move XZ em dois
    // ciclos no ponto alto. A queda faz o trajeto vertical inverso.
    let q = (q - 40.).clamp(0., 50.);
    let xz = interpolar_gc((-409., 459.), (-5., 41.), (q - 20.) / 2.);
    let h = (q.min(40. - q) / 10.).clamp(0., 1.);
    let pe = tela_waru(xz, 0.);
    (pe, pe.1 - tela_waru(xz, -2000. * h).1)
}

fn sons_waru(w: CenaWaru, de: f32, ate: f32, id: u32, tocar: &mut dyn FnMut(u8)) {
    if ate <= de {
        return;
    }
    for k in de.max(0.) as u32..=ate as u32 {
        let q = (k as f32).max(0.001);
        if q <= de || q > ate {
            continue;
        }
        let mut emitir = |id, c, f| crate::atores::sons_brinquedos(id, c, f).for_each(&mut *tocar);
        match w.i {
            3 if k < 60 => {
                let (a, b) = w.origem.unwrap_or(((192., 227.), (192., 268.)));
                let [(_, fd), (_, fc)] = caminhos_waru(a, b, id, q);
                if fd {
                    emitir(0, 2, if k < 20 { k } else { k - 20 })
                }
                if fc {
                    emitir(id, 2, k - 20)
                }
            }
            7 if k == 20 || k == 43 => tocar(228),
            8 | 25 if k == 0 => tocar(229),
            8 | 25 if k < 20 => emitir(0, 15, k),
            8 | 9 if k >= 40 => emitir(70, 0, k - 40),
            24 | 27 if k == 0 => tocar(224),
            24 if k == 40 || k == 65 => tocar(228),
            _ => {}
        }
    }
}
fn sons_espera_waru(i: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    if i == 29 {
        for q in [12., 20.] {
            if de < q && ate >= q {
                tocar(18)
            }
        }
    }
    if (8..=34).contains(&i) && ate > de {
        for q in de.max(0.) as u32 + 1..=ate as u32 {
            crate::atores::sons_brinquedos(70, 0, q).for_each(&mut *tocar);
        }
    }
}

fn plano_waru(w: CenaWaru, tempo: f32, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    let i = w.i;
    let q = w.q.max(0.);
    let u = q + tempo.max(0.);
    let mut centro = (192., 240.);
    let zoom = 1280. / 384.;
    let mut atores = Vec::with_capacity(4);
    if i <= 1 || (i >= 35 && i <= 36 && w.origem != Some((FD_WARU, FC_WARU))) {
        centro.1 = t.1.max(p.1).max(PE_WARU.1) - 8.;
        atores.push(
            AtorCanion::novo(0, t, olhar_gc(t, PE_WARU)).pose(if i == 0 { 20 } else { 0 }, u),
        );
        atores.push(AtorCanion::novo(id, p, olhar_gc(p, PE_WARU)).pose(0, u));
        atores.push(AtorCanion::novo(70, PE_WARU, olhar_gc(PE_WARU, t)).pose(0, u));
        return PlanoCanion {
            centro,
            zoom,
            atores,
        };
    }
    let [(fd, anda), (fc, segue)] = match i {
        2 => [(t, false), (p, false)],
        3 => caminhos_waru(t, p, id, q),
        _ => [(FD_WARU, false), (FC_WARU, false)],
    };
    let ang = if anda {
        olhar_gc(fd, if q < 20. { (194.607, 267.278) } else { FD_WARU })
    } else if i == 4 && q < 40. {
        if q < 20. {
            2.35619
        } else {
            -2.35619
        }
    } else if i <= 7 {
        std::f32::consts::PI
    } else if (27..=31).contains(&i) || i == 32 && q < 20. {
        olhar_gc(fd, HAGU_WARU)
    } else {
        olhar_gc(fd, PE_WARU)
    };
    let olhar = if segue {
        olhar_gc(fc, FC_WARU)
    } else if i <= 7 {
        std::f32::consts::PI
    } else {
        olhar_gc(fc, PE_WARU)
    };
    let (gesto, tempo_fd) = if anda {
        (2, if q < 20. { q } else { q - 20. })
    } else {
        match i {
            8 | 25 => (15, u),
            12 | 13 | 22 | 23 | 33 => (20, u),
            17..=19 | 34..=37 => (1, u),
            20 | 21 => (19, u),
            26..=28 => (7, u),
            29..=31 => (16, u),
            32 if q < 20. => (12, q),
            32 => (20, u - 20.),
            _ => (0, u),
        }
    };
    atores.push(AtorCanion::novo(0, fd, ang).pose(gesto, tempo_fd));
    atores.push(
        AtorCanion::novo(id, fc, olhar)
            .pose(if segue { 2 } else { 0 }, if segue { q - 20. } else { u }),
    );
    if i > 9 || matches!(i, 8 | 9) && q >= 40. {
        let (pe, h) = if i <= 9 { salto_waru(q) } else { (PE_WARU, 0.) };
        let a = if i == 20 { olhar_gc(pe, fd) } else { 0. };
        atores.push(
            AtorCanion::novo(70, pe, a)
                .pose(0, if i <= 9 { u - 40. } else { u })
                .altura(h),
        );
    }
    if i == 27 && q >= 20. || (28..=31).contains(&i) || i == 32 && q < 20. {
        atores.push(
            AtorCanion::novo(122, HAGU_WARU, std::f32::consts::PI)
                .pose(0, if i == 27 { u - 20. } else { u }),
        )
    }
    // Durante as animações sem texto, mostrar a tampa e a altura do salto.
    // Abaixo, o diálogo começa em y=502 e o HUD tem sua câmera própria.
    let mut cy = 240.;
    if i == 2 || i == 3 {
        let v = if i == 2 { 0. } else { (q / 20.).min(1.) };
        let base = t.1.max(p.1).max(t.1 + 8.) - 9.;
        cy = base + v * (240. - base);
    } else if matches!(i, 7..=9 | 24) {
        let dur = duracao_waru(i);
        cy -= (q.min(dur - q) / 13.).clamp(0., 1.) * 64.;
        if matches!(i, 7 | 24) {
            let a = q - if i == 7 { 20. } else { 42. };
            cy -= a.min(30. - a).clamp(0., 8.) * 5.25;
        }
    }
    centro.1 = cy;
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}
// Lâminas das caixas no piso 3D e sequência 0071 dos objetos do MAP.
const SURPRESA_WARU: &[u8; 48330] = include_bytes!("../recursos/dados/surpresa.dat");
fn pixel_waru(cx: bool, pal: usize, x: usize, y: usize) -> Option<(u32, bool)> {
    let b = SURPRESA_WARU;
    let tab = if cx { 15498 } else { 1098 };
    let n = ((b[tab + 64 + 128 * y + x / 2] >> ((x % 2) * 4)) & 15) as usize;
    let j = tab + pal * 32 + 2 * n;
    let col = u16::from_le_bytes([b[j], b[j + 1]]);
    if col == 0 {
        return None;
    }
    let c = |d: u32| u32::from(col >> d & 31) * 255 / 31;
    Some(((c(0) << 16) | (c(5) << 8) | c(10), col & 0x8000 != 0))
}

fn figura_waru(
    t: &mut crate::tela::Tela,
    cam: &crate::paisagem::Camera,
    n: usize,
    q: f32,
    xy: Option<Pe>,
) {
    use crate::tela::{lerp, H, W};
    let o = &SURPRESA_WARU[4 + n * 20..];
    let mut rel = q.max(0.) as usize;
    let mut idx = 255;
    for k in 0..8 {
        if o[4 + k] == 255 {
            break;
        }
        let n = o[12 + k] as usize;
        if rel < n {
            idx = o[4 + k];
            break;
        }
        rel -= n;
    }
    if idx >= 49 {
        return;
    }
    let pos = xy.unwrap_or((
        u16::from_le_bytes([o[0], o[1]]) as f32,
        u16::from_le_bytes([o[2], o[3]]) as f32,
    ));
    let f = &SURPRESA_WARU[804 + 6 * idx as usize..];
    let (x0, y0) = cam.tela(pos);
    let (dx, dy) = (f[2] as usize, f[3] as usize);
    for y in y0.max(0.) as usize..((y0 + dy as f32 * cam.zoom).ceil() as usize).min(H) {
        let iy = (((y as f32 + 0.5 - y0) / cam.zoom) as usize).min(dy - 1);
        for x in x0.max(0.) as usize..((x0 + dx as f32 * cam.zoom).ceil() as usize).min(W) {
            let ix = (((x as f32 + 0.5 - x0) / cam.zoom) as usize).min(dx - 1);
            let Some((c, stp)) =
                pixel_waru(false, f[4] as usize, ix + f[0] as usize, iy + f[1] as usize)
            else {
                continue;
            };
            let j = y * W + x;
            t.px[j] = if stp && f[5] != 4 {
                lerp(t.px[j], c, 192)
            } else {
                c
            };
        }
    }
}
fn tampa_waru(t: &mut crate::tela::Tela, cam: &crate::paisagem::Camera, grande: bool, q: f32) {
    use crate::tela::{lerp, H, W};
    if q <= 0. {
        return;
    }
    // Eixos dos TMD, ajustados ao bisel das caixas de brinquedo8.
    // A rotina 800E1398 consome 100 unidades Q12 por ciclo até 1024.
    let (x, y, w, d, escuro, aro) = if grande {
        (264., 183., 89., -1., 0x3d151d, 0xf74c2e)
    } else {
        (134., 176., 55., 1., 0x112343, 0x389fbd)
    };
    let (sn, cs) = ((100. * q).min(1024.) * std::f32::consts::PI / 2048.).sin_cos();
    let (mx, my) = cam.tela((x, y - 1.2 * w));
    let r = cam.zoom * w;
    let altura = 0.33 * cs - 0.85 * sn;
    let ini = (my + r * altura.min(0.)).floor().max(0.) as usize;
    let fim = ((my + 0.34 * r).ceil() as usize).min(H);
    let centro = |v: f32| mx + d * 4. * cam.zoom * (1. - v);
    for j in ini..fim {
        let linha = (j as f32 + 0.5 - my) / r;
        for i in (mx - r * 0.62).max(0.) as usize..((mx + r * 0.62).ceil() as usize).min(W) {
            let k = j * W + i;
            let a = linha / 0.337;
            if (0.0..=1.).contains(&a) {
                let b = (i as f32 + 0.5 - centro(a)).abs() / r / (0.927 + 0.16 * a);
                if b < 0.5 {
                    t.px[k] = if b > 0.463 || !(0.065..=0.925).contains(&a) {
                        aro
                    } else {
                        lerp(escuro, 0x090b1e, (180. * a) as u32)
                    };
                    t.z[k] = 6.;
                }
            }
            if altura.abs() < 0.003 {
                continue;
            }
            let v = linha / altura;
            if !(0.0..=1.).contains(&v) {
                continue;
            }
            let u = 0.5 + (i as f32 + 0.5 - centro(v * cs)) / (r * (0.91 + 0.16 * v * cs));
            if !(0.0..=1.).contains(&u) {
                continue;
            }
            let (tx, ty) = if altura > 0. {
                (u * 126., v * 126.)
            } else {
                (128. + (1. - u) * 126., (1. - v) * 107.)
            };
            let (tx, ty) = (tx as usize, ty as usize + if grande { 0 } else { 128 });
            let (cor, _) = pixel_waru(true, usize::from(!grande), tx, ty).unwrap_or((aro, false));
            let borda = u.min(1. - u).min(v).min(1. - v);
            t.px[k] = if borda < 0.013 {
                escuro
            } else if borda < 0.035 {
                aro
            } else if altura < 0. {
                lerp(cor, escuro, 122)
            } else {
                cor
            };
        }
    }
}
pub(crate) fn efeito_waru(
    t: &mut crate::tela::Tela,
    cam: &crate::paisagem::Camera,
    w: CenaWaru,
    frente: bool,
) {
    let q = w.q;
    if !frente {
        if (7..=37).contains(&w.i) {
            if !w.pequena && w.i != 9 {
                tampa_waru(t, cam, true, if w.i == 7 { q } else { 11. })
            }
            if w.i >= 8 {
                tampa_waru(
                    t,
                    cam,
                    false,
                    match w.i {
                        8 => q - 40.,
                        9 => q,
                        _ => 11.,
                    },
                )
            }
        }
        // Sobre o recorte da caixa, a tampa e o pneu do fundo ficam atrás do salto.
        if matches!(w.i, 8 | 9) && (40.0..=63.).contains(&q) {
            let topo = cam.tela((134., 127.)).1.clamp(0., crate::tela::H as f32) as usize;
            t.z[..topo * crate::tela::W].fill(0.);
        }
        return;
    }
    if matches!(w.i, 8 | 25) && q < 20. {
        for n in 2..40 {
            figura_waru(t, cam, n, q, None)
        }
    } else if matches!(w.i, 7 | 24) {
        let b = w.i == 7;
        if b && q < 10. {
            return;
        }
        let base = if b { 20. } else { 40. };
        let subida = if b { 8. } else { 10. };
        let orig = if b { (260., 117.) } else { (205., 147.) };
        let cima = (orig.0, 27.);
        let pos = if q < base + subida + 1. {
            interpolar_gc(orig, cima, (q - base) / subida)
        } else if q < base + subida + 15. {
            interpolar_gc(cima, (165., 27.), (q - base - subida - 1.) / 13.)
        } else {
            interpolar_gc((165., 27.), (165., 177.), (q - base - subida - 15.) / 12.)
        };
        let k = (q - if b { 10. } else { 0. }).rem_euclid(4.);
        figura_waru(t, cam, 0, k, Some(pos));
        figura_waru(t, cam, 1, k, Some((pos.0 - 5., pos.1 + 13.)));
    }
}

#[cfg(test)]
mod provas_waru {
    use super::*;
    use crate::janela::{Teclas, BAIXO, CLICK, OK};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    fn dir() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos")
    }
    fn iniciar() -> Jogo {
        let mut j = Jogo::novo(&dir(), Default::default());
        j.f.original = true;
        j.f.amigo = 14;
        j.f.jogador = "Diego".into();
        j.f.criacao.atributos = [2500, 1400, 400, 450, 390, 350];
        j.f.pv = 2500;
        j.f.max = 2500;
        j.f.pm = 1400;
        j.f.bolsa = crate::bolsa::vazia();
        j.f.comida = 0;
        assert!(caixas(&mut j));
        j
    }
    fn abrir(j: &mut Jogo, n: u8, s: &mut Som) {
        assert_eq!(j.pc.waru.unwrap().i, n);
        for _ in 0..=duracao_waru(n) as usize {
            if !pausa_waru(j) {
                break;
            }
            assert!(animar_waru(
                j,
                Teclas {
                    novas: OK,
                    ..Default::default()
                },
                0.05,
                s
            ));
        }
        if n != 37 {
            assert_eq!(j.pc.waru.unwrap().i, n)
        }
        assert!(!pausa_waru(j));
    }
    fn toque(j: &mut Jogo, s: &mut Som, k: u32) {
        assert!(animar_waru(
            j,
            Teclas {
                novas: k,
                mouse: (925, 433),
                ..Default::default()
            },
            0.05,
            s
        ));
    }
    #[test]
    fn waru_duas_caixas_mesmo_duelo_e_engrenagem_unica() {
        let mut s = Som::silencioso();
        for escolha in [0, BAIXO, CLICK] {
            let mut j = iniciar();
            for n in 2..=5 {
                abrir(&mut j, n, &mut s);
                toque(&mut j, &mut s, OK)
            }
            if escolha != 0 {
                toque(&mut j, &mut s, escolha)
            }
            if escolha != CLICK {
                toque(&mut j, &mut s, OK)
            }
            if escolha == 0 {
                abrir(&mut j, 7, &mut s);
                toque(&mut j, &mut s, OK);
                abrir(&mut j, 8, &mut s);
            } else {
                abrir(&mut j, 9, &mut s)
            }
            toque(&mut j, &mut s, OK);
            for n in 10..=19 {
                abrir(&mut j, n, &mut s);
                toque(&mut j, &mut s, OK)
            }
            abrir(&mut j, 37, &mut s);
            assert_eq!(j.pc.pequena_waru, escolha != 0);
            assert_eq!(j.luta.take().unwrap().ativo().id, 70);
            assert!(derrotar_urso(&mut j).is_some());
            assert!(crate::original::continuacao(&mut j));
            for n in 20..=34 {
                assert!(!j.f.campanha.flag(270));
                abrir(&mut j, n, &mut s);
                toque(&mut j, &mut s, OK)
            }
            abrir(&mut j, 36, &mut s);
            toque(&mut j, &mut s, OK);
            assert!(j.f.campanha.flag(270) && !j.f.campanha.flag(214));
            assert_eq!(j.modo, Modo::Atlas);
            assert_eq!(j.pc.retomada_canion, Some((151, FD_WARU, Some(FC_WARU))));
            assert!(caixas(&mut j));
            for n in 0..=1 {
                abrir(&mut j, n, &mut s);
                toque(&mut j, &mut s, OK)
            }
            assert_eq!(crate::bolsa::quantidade(&j.f, 120), 1);
        }
    }

    #[test]
    fn waru_som_limites_da_bomba_e_salto() {
        for (i, esperado) in [
            (7, vec![228, 228]),
            (24, vec![224, 228, 228]),
            (27, vec![224]),
        ] {
            let w = CenaWaru::nova(i);
            let mut sons = Vec::new();
            for k in 0..(duracao_waru(i) as u32 * 3) {
                sons_waru(w, k as f32 / 3., (k + 1) as f32 / 3., 14, &mut |v| {
                    sons.push(v)
                });
            }
            assert_eq!(sons, esperado)
        }
        let (pe, h) = salto_waru(80.);
        assert!((pe.0 - PE_WARU.0).hypot(pe.1 - PE_WARU.1) < 0.02 && h.abs() < 0.01);
        assert!(salto_waru(61.).1 > 250.);
        for (i, n) in [(7, 2), (8, 3), (23, 3), (27, 4), (32, 3)] {
            let mut w = CenaWaru::nova(i);
            w.q = duracao_waru(i);
            assert_eq!(plano_waru(w, 0., FD_WARU, FC_WARU, 14).quadro().2.len(), n);
        }
    }
    #[test]
    fn waru_palco_do_presente() {
        use crate::paisagem::{Camera, Mundo, ARQS};
        let caminho = std::env::var_os("DW_PREVIA_WARU").map(std::path::PathBuf::from);
        let m = Mundo::novo(&dir());
        let s = m
            .obter(ARQS.iter().position(|&s| s == "brinquedo8").unwrap())
            .unwrap();
        let a = crate::atores::Atores::carregar(&dir());
        let mut j = iniciar();
        let mut t = crate::tela::Tela::nova();
        for (i, q) in [
            (6, 0.),
            (7, 22.),
            (7, 38.),
            (7, 48.),
            (8, 12.),
            (9, 42.),
            (9, 76.),
            (24, 66.),
            (25, 13.),
            (27, 30.),
            (36, 0.),
        ] {
            pagina_waru(&mut j, CenaWaru::nova(i), i);
            let mut w = j.pc.waru.unwrap();
            w.q = q;
            w.pequena = i >= 9;
            w.movimento = q < duracao_waru(i);
            w.origem = Some((FD_WARU, FC_WARU));
            j.pc.waru = Some(w);
            let p = quadro_waru(&mut j, 151, (192., 226.), (180., 262.)).unwrap();
            let (centro, zoom, mut atores) = p.quadro();
            atores.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
            let c = Camera::nova(s, centro, zoom);
            c.pintar(s, &mut t);
            efeito_waru(&mut t, &c, w, false);
            for (id, pe, _, _, _) in &atores {
                let (x, y) = c.tela(*pe);
                if *id != 122 && !(*id == 70 && matches!(i, 8 | 9) && q < 63.) {
                    t.sombra(x, y, 12. * zoom, 130.)
                }
            }
            for (id, pe, ang, _, al) in atores {
                let (anim, u) = p.pose(id, pe).unwrap_or((0, 0.));
                let (x, y) = c.tela(pe);
                if id == 0 && anim != 0 {
                    a.treinador_canion(anim, u, ang, x, y - al * zoom, zoom, &mut t)
                } else {
                    a.canion(id, anim, u, ang, x, y - al * zoom, zoom, &mut t)
                }
            }
            efeito_waru(&mut t, &c, w, true);
            crate::interface::conversa(&mut t, &j);
            if let Some(pasta) = &caminho {
                t.salvar(&pasta.join(format!("waru-{i}-{q}.png")));
            }
        }
        fechar_waru(&mut j, CenaWaru::nova(19));
        crate::combate::desenhar(&mut t, &j, &a, s);
        if let Some(pasta) = &caminho {
            t.salvar(&pasta.join("waru-arena.png"));
        }
    }
}
