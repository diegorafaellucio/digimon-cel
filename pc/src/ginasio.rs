//! Academia Verde. A sessão é só apresentação. O lançamento de atributos e
//! o avanço da hora pertencem ao resultado normal ou à roleta, uma única vez.
use super::*;
use crate::atores::{avanco_corrida, sons_corrida};
#[path="ginasio_gelo.rs"]
mod gelo;
type Pe = (f32, f32);

const MMD: &[u8; 726] = include_bytes!("../recursos/dados/ciclos-ginasio.dat");
const INICIO: f32 = 19.;
const TREINO: f32 = 1200.;
const POS: [Pe; 6] = [
    (326.21, 298.71),
    (532.96, 447.56),
    (196.84, 434.53),
    (164.41, 552.91),
    (402.13, 75.47),
    (160.73, 168.13),
];
const FD: [Pe; 6] = [
    (293., 246.),
    (456., 436.),
    (288., 414.),
    (225., 532.),
    (439., 147.),
    (140.23, 121.91),
];
const FOCO: [Pe; 6] = [
    (321., 290.),
    (532., 418.),
    (162., 419.),
    (158., 564.),
    (406., 93.),
    (156., 148.),
];
const ANGULO: [f32; 6] = [1.571, 2.356, -1.571, -0.785, 0., -2.894];
const ZOOM: [f32; 6] = [2.72, 3.32, 3.65, 3.54, 3.60, 3.86];

#[derive(Clone, Copy)]
pub(super) struct Sessao {
    area: usize,
    posto: usize,
    id: u32,
    bonus: bool,
    ganhos: [i32; 6],
    q: f32,
}
fn ficha(id: u32) -> &'static [u8] {
    &MMD[11 * id as usize..11 * (id + 1) as usize]
}
fn ciclo(id: u32, canal: usize, q: f32) -> f32 {
    let f = &ficha(id)[2 + canal * 3..];
    let (a, b, n) = (f[0] as f32, f[1] as f32, f[2] as f32);
    if b > a && q >= b {
        a + (q - a).rem_euclid(b - a)
    } else {
        q.clamp(0., (n - 1.).max(0.))
    }
}
fn direcao(a: Pe, b: Pe) -> f32 {
    (b.0 - a.0).atan2((b.1 - a.1) / 0.6)
}
fn passo(a: Pe, b: Pe, k: f32) -> Pe {
    let f = k.clamp(0., 1.);
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
}
fn aproximacao(i: usize, q: f32) -> Pe {
    let dst = POS[i];
    if i == 4 {
        if q < 7. {
            passo((394., 161.), (404.86, 190.96), q / 7.)
        } else {
            passo((404.86, 190.96), dst, (q - 7.) / (INICIO - 7.))
        }
    } else {
        passo(
            [
                (246., 296.),
                (474., 476.),
                (248., 426.),
                (205., 520.),
                (0., 0.),
                (195., 192.),
            ][i],
            dst,
            q / INICIO,
        )
    }
}
impl Sessao {
    fn valida(self, j: &Jogo) -> bool {
        area_treino(j) == Some(self.area)
            && self.posto == j.pc.posto
            && j.f.amigo == self.id
            && if self.bonus {
                j.modo == Modo::Menu && j.pc.tela == Pagina::Bonus
            } else {
                j.modo == Modo::Conversa && j.pc.tela == Pagina::Fora
            }
    }
    fn duracao(self) -> f32 {
        if self.bonus {
            120.
        } else {
            TREINO
        }
    }
    fn impacto(self) -> f32 {
        ficha(self.id)[1] as f32
    }
    fn golpe(self, q: f32) -> f32 {
        q.rem_euclid(self.impacto() + 41.)
    }
    fn efeito(self, de: f32, ate: f32, s: &mut Som) {
        let a = (de - INICIO).floor() as i32 + 1;
        let b = (ate - INICIO).floor() as i32;
        let fim = self.duracao() as i32;
        for q in a.max(0)..=b.min(fim) {
            if q == fim {
                s.efeito_ginasio(10);
                break;
            }
            match self.posto {
                0 => {
                    let i = (q % 60) as u16;
                    for (k, slot) in sons_corrida(self.id, i + 1) {
                        if k == i {
                            s.efeito(slot)
                        }
                    }
                }
                1 if q % 10 == 0 => s.efeito_ginasio(0),
                2 if self.area == 99 => {
                    if gelo::quebra(q) { s.efeito_ginasio(16) }
                }
                2 if q % 48 == 12 => s.efeito_ginasio(4),
                3 if self.golpe(q as f32) == self.impacto() => s.efeito_ginasio(5),
                4 if q % 9 == 0 => s.efeito_ginasio(2),
                5 if q % 30 == 0 => s.efeito_ginasio(3),
                _ => {}
            }
        }
    }
}
pub(crate) fn iniciar(j: &mut Jogo, bonus: bool, s: &mut Som) -> bool {
    j.pc.ginasio = None;
    let Some(area) = area_treino(j) else { return false };
    if !j.f.original
        || !(area == 112 || (area == 99 && matches!(j.pc.posto, 1 | 2)))
        || j.pc.posto >= 6
        || !matches!(j.f.amigo,1..=61|63..=65)
    {
        return false;
    }
    j.pc.ginasio = Some(Sessao {
        area,
        posto: j.pc.posto,
        id: j.f.amigo,
        bonus,
        ganhos: [0; 6],
        q: 0.,
    });
    if area != 99 || j.pc.posto == 2 {
        s.efeito_ginasio(9);
    }
    true
}
// O cuidado é prioritário para a campanha. Mostrar o delta medido sem mudar
// j.fala quando a passagem da hora devolve um pedido em vez dos aumentos.
pub(super) fn normal(j: &mut Jogo, antes: [i32; 6], s: &mut Som) -> bool {
    if !iniciar(j, false, s) {
        return false;
    }
    if let Some(b) = &mut j.pc.ginasio {
        b.ganhos = std::array::from_fn(|i| j.f.criacao.atributos[i] - antes[i]);
    }
    true
}

fn resumo_normal(b: Sessao, fala: &str) -> String {
    if fala.contains(" +") {
        return fala.to_owned();
    }
    let mut partes = Vec::new();
    for (sigla, ganho) in ["PV", "PM", "ATQ", "DEF", "VEL", "INT"].into_iter().zip(b.ganhos) {
        if ganho > 0 {
            partes.push(format!("{sigla} +{ganho}"));
        }
    }
    if !fala.is_empty() {
        partes.push(fala.to_owned());
    }
    partes.join("   •   ")
}

pub(super) fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    let Some(mut sessao) = j.pc.ginasio else {
        return;
    };
    if !sessao.valida(j) || k.nova(OK | VOLTAR | CLICK) || sessao.bonus && k.nova(MENU) {
        j.pc.ginasio = None;
        return;
    }
    let de = sessao.q;
    sessao.q += dt.max(0.) * 20.;
    sessao.efeito(de, sessao.q, s);
    j.pc.ginasio = (sessao.q < INICIO + sessao.duracao() + 32.).then_some(sessao)
}

fn luva(q: f32) -> (f32, f32) {
    let q = q.rem_euclid(48.);
    // Compressão e retorno do pistão. A pancada precede a recuperação.
    let forma = [
        (0., 52.),
        (9., 52.),
        (10., 102.),
        (11., 152.),
        (12., 164.),
        (13., 114.),
        (14., 164.),
        (15., 134.),
        (16., 154.),
        (17., 144.),
        (18., 149.),
        (19., 145.),
        (27., 52.),
        (48., 52.),
    ];
    for par in forma.windows(2) {
        let [(q0, x0), (q1, x1)] = [par[0], par[1]];
        if q <= q1 {
            let x = x0 + (x1 - x0) * (q - q0) / (q1 - q0);
            let d = if q < 12. {
                0.
            } else if q < 20. {
                ((q - 12.) / 8.).sqrt() * 44.
            } else if q < 35. {
                44.
            } else {
                44. * (48. - q) / 13.
            };
            return (x, d);
        }
    }
    (52., 0.)
}
fn pontinhos(t: &mut Tela, p: Pe, q: f32, cor: u32, agua: bool) {
    for k in 0..21 {
        let u = (q - k as f32 * 0.22) / 13.;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let a = k as f32 * 2.399;
        let r = (k % 5 + 3) as f32 * (1. - u * 0.7);
        let x = p.0 + u * (50. + k as f32 * 6.) * a.cos();
        let y = p.1 + u * (28. + k as f32 * 4.) * a.sin() - 220. * u * (1. - u);
        let c = if k % 3 == 0 { WHITE } else { cor };
        let (w, h) = if agua { (r, r * 1.7) } else { (r * 1.8, r) };
        t.caixa(
            (x - w) as i32,
            (y - h) as i32,
            (w * 2.) as i32,
            (h * 2.) as i32,
            r as i32,
            c,
            (252. * (1. - u * u)) as u32,
        )
    }
}
fn impacto(t: &mut Tela, p: Pe, q: f32) {
    pontinhos(t, p, q, 0xffd966, false);
    if !(0.0..6.).contains(&q) {
        return;
    }
    for n in 0..15 {
        let a = n as f32 * 2.399;
        let d = 22. + (n % 4) as f32 * 12.;
        let u = 0.75 + 0.24 * q;
        for k in 0..27 {
            let f = k as f32 / 27.;
            let r = (1. + 9. * (1. - f)) * (1. - q * 0.12);
            let x = p.0 + a.cos() * (d * f + q * 5.) * u;
            let y = p.1 + a.sin() * (d * f + q * 5.) * u;
            t.caixa(
                (x - r) as i32,
                (y - r) as i32,
                (2. * r) as i32,
                (2. * r) as i32,
                r as i32,
                if n % 2 == 0 { WHITE } else { SUN },
                235,
            );
        }
    }
}
fn parceiro(b: Sessao, q: f32) -> (Pe, u8, f32, f32) {
    let i = b.posto;
    let mut p = POS[i];
    let mut ang = ANGULO[i];
    if b.q < INICIO {
        let p = aproximacao(i, b.q);
        return (
            p,
            if i == 5 { 2 } else { 4 },
            b.q,
            direcao(p, aproximacao(i, b.q + 0.7)),
        );
    }
    let (anim, u) = match i {
        0 => {
            let u = q % 60.;
            // Projeção X da pista. Na nova passada, -3000 começa à esquerda
            // do recorte. O retorno de câmera comprime a parte fora do mapa.
            let av = avanco_corrida(b.id, u);
            let fim = avanco_corrida(b.id, 60.);
            let f = if fim > 1. { av / fim } else { u / 60. };
            let inicio = if q < 60. { p.0 } else { 10. };
            p.0 = inicio + (469. - inicio) * f;
            if b.q >= INICIO + b.duracao() {
                p.0 = 395.;
            }
            p.1 += ((p.0 - 320.) * 0.008).sin() * 1.6;
            (4, u)
        }
        1 => {
            let d = (q / 120.).floor();
            p.0 += d;
            p.1 -= 2. * d;
            // O #27 de Greymon não possui marcador de laço.
            let relogio = if b.id == 5 { q % 20. } else { q };
            (204, ciclo(b.id, 0, relogio))
        }
        2 => {
            let (_, dx) = luva(q);
            p.0 += dx;
            let k = q % 48.;
            if k >= 35. {
                (4, k - 35.)
            } else {
                (37, (k - 8.).max(0.))
            }
        }
        3 => {
            let k = b.golpe(q);
            if k < ficha(b.id)[10] as f32 {
                (206, ciclo(b.id, 2, k))
            } else {
                (0, k - ficha(b.id)[10] as f32)
            }
        }
        4 => (0, q),
        _ => (22, q % 35.),
    };
    if b.q >= INICIO + b.duracao() {
        ang = 0.24;
        (p, 205, ciclo(b.id, 1, b.q - INICIO - b.duracao()), ang)
    } else {
        (p, anim, u, ang)
    }
}
fn ator(t: &mut Tela, a: &Atores, cam: Camera, id: u32, p: Pe, anim: u8, q: f32, ang: f32) {
    let (x, y) = cam.tela(p);
    t.sombra(x, y, cam.zoom * if id == 0 { 11. } else { 15. }, 145.);
    a.canion(id, anim, q, ang, x, y, cam.zoom, t)
}

fn verde(t: &mut Tela, b: Sessao, a: &Atores, m: &Mundo) -> bool {
    let Some(terreno) = m.obter(3) else {
        return false;
    };
    let i = b.posto;
    let q = (b.q - INICIO).clamp(0., b.duracao() - 0.001);
    let ativo = b.q >= INICIO && b.q < INICIO + b.duracao();
    let (p, anim, u, ang) = parceiro(b, q);
    let mut centro = FOCO[i];
    if i == 0 {
        centro.0 = 240.;
    }
    if b.q < INICIO {
        let delta = p.1;
        centro.1 = centro.1.max(delta - 28.);
    }
    let aul = i == 5;
    let zoom = ZOOM[i];
    let cam = Camera::nova(terreno, centro, zoom);
    cam.pintar(terreno, t);
    if i == 4 || aul {
        crate::interface::cachoeira(t, cam, b.q / 20.);
    }
    if i == 1 {
        let k = (q / 120.).floor();
        let vib = if ativo { (q * 0.63).sin() * 1.4 } else { 0. };
        m.mover_academia(t, &cam, true, k + vib, -2. * k + vib * 0.45)
    }
    let impacto_q = b.golpe(q) - b.impacto();
    if i == 3 && ativo && (0.0..6.0).contains(&impacto_q) {
        let f = 3. - (impacto_q - 3.).abs();
        m.mover_academia(t, &cam, false, -4. * f, 2. * f)
    }
    // As oclusões dos elementos do piso já foram resolvidas. Os pés do
    // parceiro repousam sobre a pedra e a lâmina de água, como na TRAI00.
    t.z.fill(0.);
    if i == 2 {
        let (x, _) = luva(q);
        crate::paisagem::luva_ginasio(t, &cam, x, 27.);
        t.z.fill(0.);
    }
    let (mut fd, mut clipe, mut tempo) = (FD[i], 0, b.q);
    if aul {
        if b.q < INICIO {
            fd = passo((109., 169.), fd, b.q / INICIO);
            clipe = 2
        } else if ativo {
            clipe = 204;
            tempo = ciclo(0, 0, q % 30.)
        }
    }
    let olhar = if aul && b.q < INICIO {
        direcao(fd, FD[i])
    } else {
        direcao(fd, p)
    };
    if fd.1 < p.1 {
        ator(t, a, cam, 0, fd, clipe, tempo, olhar)
    }
    ator(t, a, cam, b.id, p, anim, u, ang);
    if fd.1 >= p.1 {
        ator(t, a, cam, 0, fd, clipe, tempo, olhar)
    }
    if ativo {
        match i {
            0 => {
                let (x, y) = cam.tela(p);
                for k in 0..14 {
                    let d = (q * 17. + k as f32 * 81.) % 205.;
                    t.caixa(
                        (x - 65. - d) as i32,
                        (y - 11. - (k * 61 % 109) as f32) as i32,
                        24 + k % 6 * 6,
                        2,
                        1,
                        WHITE,
                        ((205. - d) * 0.87) as u32,
                    )
                }
                pontinhos(t, (x - 69., y + 13.), q % 14., 0xffd6a8, false)
            }
            1 => pontinhos(t, cam.tela((554., 443.)), q % 14., 0xf8cf92, false),
            2 => impacto(t, cam.tela((181., 406.)), q % 48. - 12.),
            3 => impacto(t, cam.tela((142., 557.)), impacto_q),
            4 => {
                let (x, y) = cam.tela(p);
                for k in 0..75 {
                    let dx = (k * 37 % 203) as f32 - 101.;
                    let dy = (q * 27. + (k * 65) as f32) % 275. - 267.;
                    t.caixa(
                        (x + dx) as i32,
                        (y + dy) as i32,
                        2 + k % 4,
                        8 + k % 21,
                        2,
                        0xbfffff,
                        if dx.abs() > 47. { 178 } else { 76 },
                    );
                }
                pontinhos(t, (x, y + 8.), q % 13., 0x98fbff, true);
            }
            _ => {
                let (x, y) = cam.tela((160.73, 168.13));
                let q = q % 35.;
                if q < 23. {
                    t.centro(
                        (x + 76.) as i32,
                        (y - 162. - q * 1.5) as i32,
                        if q < 5. { "·" } else { "!" },
                        34,
                        SUN,
                    )
                }
            }
        }
    }
    true
}

pub(crate) fn desenhar(t: &mut Tela, j: &Jogo, a: &Atores, m: &Mundo) -> bool {
    let Some(b) = j.pc.ginasio.filter(|b| b.valida(j)) else {
        return false;
    };
    let cena = if b.area == 99 { gelo::desenhar } else { verde };
    if !cena(t, b, a, m) { return false }
    crate::luz::pintar(t, b.area, j.f.minutos);
    let resumo = if b.bonus {
        crate::bonus::resumo_ginasio(j)
    } else {
        resumo_normal(b, &j.fala)
    };
    let nome = posto_treino(j);
    t.painel(32, 590, 1216, 102);
    t.texto(61, 619, nome, 23, MINT);
    let tam = (948. / (resumo.chars().count().max(1) as f32 * 0.62)).clamp(14., 24.) as i32;
    t.texto(61, 656, &resumo, tam, WHITE);
    t.caixa(1019, 615, 202, 53, 14, 0x21495c, 256);
    t.centro(1120, 641, "X   Continuar", 21, SUN);
    true
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn ginasio_clipes_dos_64_parceiros_e_do_treinador() {
        let dir = std::path::Path::new("recursos");
        let a = Atores::carregar(dir);
        let mut t = Tela::nova();
        for id in (0..=65).filter(|id| *id != 62) {
            let canais: &[u8] = if id == 0 {
                &[204]
            } else {
                &[204, 205, 206, 22, 37, 4]
            };
            for &canal in canais {
                t.px.fill(0);
                t.z.fill(0.);
                a.canion(id, canal, 7., 0.36, 640., 380., 2.8, &mut t);
                assert!(t.px.iter().any(|&c| c != 0), "ator {id}, canal {canal}");
            }
        }
    }
    #[test]
    fn ginasio_bonus_e_hora_aplicados_uma_vez() {
        let mut j = abrir();
        let mut s = Som::silencioso();
        j.pc.posto = 1;
        crate::bonus::iniciar(&mut j);
        let k = Teclas {
            novas: OK,
            pressionadas: OK,
            ..Default::default()
        };
        for _ in 0..4 {
            crate::bonus::atualizar(&mut j, k, 0.05, &mut s)
        }
        for _ in 0..8 {
            if j.pc.ginasio.is_none() {
                crate::bonus::atualizar(&mut j, Default::default(), 1., &mut s)
            }
        }
        assert!(j.pc.ginasio.unwrap().bonus);
        assert_eq!(j.f.minutos, 540.);
        let atributos = j.f.criacao.atributos;
        atualizar(&mut j, Default::default(), 9., &mut s);
        assert!(j.pc.ginasio.is_none());
        assert_eq!(j.pc.tela, Pagina::Bonus);
        crate::bonus::atualizar(&mut j, k, 0.05, &mut s);
        assert_eq!(j.f.minutos, 540.);
        assert_eq!(j.f.criacao.atributos, atributos);
        assert_eq!(j.pc.tela, Pagina::Fora);
    }
    fn abrir() -> Jogo {
        let mut j = Jogo::novo(std::path::Path::new("recursos"), Default::default());
        j.f.original = true;
        j.f.amigo = 3;
        j.f.minutos = 480.;
        j.f.criacao.atributos = [800, 600, 80, 60, 70, 70];
        j.preparar(true);
        j.pc.ativo = true;
        j.pc.posicao = Some((112, (464., 391.)));
        j.explorando = Some(112);
        j
    }
    #[test]
    fn ginasio_um_resultado_por_treino() {
        let mut som = Som::silencioso();
        for i in 0..6 {
            let mut j = abrir();
            super::super::treinar(&mut j, i);
            let k = Teclas {
                novas: OK,
                pressionadas: OK,
                ..Default::default()
            };
            for _ in 0..2 {
                super::super::comandos(&mut j, k, &mut som)
            }
            assert!(j.modo == Modo::Conversa);
            assert_eq!(j.pc.ginasio.unwrap().posto, i);
            let mut b = j.pc.ginasio.unwrap();
            let aviso = "Hora de alimentar seu parceiro.";
            let resultado = resumo_normal(b, aviso);
            assert!(resultado.contains(" +") && resultado.ends_with(aviso));
            assert_eq!(resumo_normal(b, "PV +80"), "PV +80");
            b.ganhos.fill(0);
            assert_eq!(resumo_normal(b, aviso), aviso);
            let copia = j.f.criacao.atributos;
            let fala = j.fala.clone();
            atualizar(&mut j, Default::default(), 1., &mut som);
            assert_eq!(j.pc.ginasio.unwrap().q, 20.);
            atualizar(&mut j, k, 0.05, &mut som);
            assert!(j.pc.ginasio.is_none());
            assert_eq!(j.f.minutos, 540.);
            assert_eq!(j.f.criacao.atributos, copia);
            assert_eq!(j.fala, fala);
            j.pc.posicao = Some((98, (36., 16.)));
            assert!(!iniciar(&mut j, false, &mut som));
        }
    }
    #[test]
    fn ginasio_ciclos_e_impactos_do_disco() {
        assert_eq!(&ficha(3)[..2], &[51, 12]);
        assert_eq!(&ficha(5)[..2], &[53, 20]);
        assert_eq!(ficha(0)[4], 61);
        for id in (1..=65).filter(|id| *id != 62) {
            let f = ficha(id);
            for canal in 0..3 {
                assert!(f[4 + 3 * canal] > 1);
                for q in [0., 10., 1200.] {
                    assert!(ciclo(id, canal, q) < f[4 + 3 * canal] as f32)
                }
            }
        }
        assert_eq!(luva(12.), (164., 0.));
        assert_eq!(luva(60.), luva(12.));
        for (i, pe) in POS.into_iter().enumerate() {
            let p = aproximacao(i, INICIO);
            assert!((p.0 - pe.0).abs() + (p.1 - pe.1).abs() < 0.001)
        }
    }
    #[test]
    fn ginasio_seis_aparelhos_animados() {
        let mut j = abrir();
        let mut t = Tela::nova();
        let dir = std::path::Path::new("recursos");
        let a = Atores::carregar(dir);
        let m = Mundo::novo(dir);
        let mut som = Som::silencioso();
        let fotos = std::env::var_os("DW_FOTOS_GINASIO").map(std::path::PathBuf::from);
        let filmes = std::env::var_os("DW_FILMES_GINASIO").map(std::path::PathBuf::from);
        let inicial = j.f.clone();
        for id in [3, 5] {
            for i in 0..6 {
                j.f = inicial.clone();
                j.f.amigo = id;
                j.preparar(true);
                super::super::treinar(&mut j, i);
                let k = Teclas {
                    novas: OK,
                    pressionadas: OK,
                    ..Default::default()
                };
                for _ in 0..2 {
                    super::super::comandos(&mut j, k, &mut som)
                }
                if let Some(p) = &filmes {
                    for quadro in 0..80 {
                        assert!(desenhar(&mut t, &j, &a, &m));
                        t.salvar(&p.join(format!("ginasio-{id}-{:03}.png", i * 80 + quadro)));
                        atualizar(&mut j, Default::default(), 0.05, &mut som);
                    }
                }
                let mut anterior = None;
                for (n, q) in [
                    7.,
                    INICIO + [18., 8., 12., ficha(id)[1] as f32 + 1., 18., 15.][i],
                    INICIO + 49.,
                    INICIO + TREINO + 8.,
                ]
                .into_iter()
                .enumerate()
                {
                    j.pc.ginasio.as_mut().unwrap().q = q;
                    assert!(desenhar(&mut t, &j, &a, &m));
                    let marca: u64 = t.px.iter().step_by(13).map(|x| *x as u64).sum();
                    assert_ne!(anterior, Some(marca));
                    anterior = Some(marca);
                    if let Some(p) = &fotos {
                        t.salvar(&p.join(format!("ginasio-{id}-{i}-{n}.png")))
                    }
                }
                atualizar(&mut j, Default::default(), 2., &mut som);
                assert!(j.pc.ginasio.is_none());
                assert!(!desenhar(&mut t, &j, &a, &m))
            }
        }
    }
}
