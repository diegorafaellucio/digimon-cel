//! Arte dos comandos da V4 no quadro nativo de 1280 × 720.
//! A mochila, o coração e a lua são os desenhos vetoriais rasterizados
//! a 300 × 300. Os retratos e o apito são os renders originais de 256 × 256.
use crate::{
    jogo::Jogo,
    tela::{Tela, H, W},
};
use std::f32::consts::TAU;
const NAVY: u32 = 0x112239;
const DEEP: u32 = 0x09162a;
const GOLD: u32 = 0xffce65;
const IVORY: u32 = 0xfff8db;
const MINT: u32 = 0x53eed8;
const NIGHT: u32 = 0x2d4064;

const INK: u32 = 0x0d1b31;
const TILE: u32 = 0x193550;
const WHITE: u32 = 0xfff9eb;
const AQUA: u32 = 0x67f0d5;
const SUN: u32 = 0xffd26a;

// Uma única transformação para os mostradores e símbolos da V4.
// Medir antes de rasterizar para conservar a espessura dos traços.
pub(crate) struct Paint<'a> {
    pub(crate) tela: &'a mut Tela,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) s: f32,
}
impl Paint<'_> {
    fn local(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.s, self.y + y * self.s)
    }
    #[inline]
    fn point(&mut self, x: i32, y: i32, c: u32, alpha: f32) {
        if !(0..W as i32).contains(&x) || !(0..H as i32).contains(&y) || alpha <= 0. {
            return;
        }
        let dst = &mut self.tela.px[y as usize * W + x as usize];
        if alpha >= 1. {
            *dst = c;
            return;
        }
        let k = (alpha * 256.) as u32;
        let rb = (((*dst & 0xff00ff) * (256 - k) + (c & 0xff00ff) * k) >> 8) & 0xff00ff;
        let g = (((*dst & 0xff00) * (256 - k) + (c & 0xff00) * k) >> 8) & 0xff00;
        *dst = rb | g;
    }
    pub(crate) fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
        let (x, y) = self.local(x, y);
        let (rx, ry) = (self.s * rx, self.s * ry);
        for v in (y - ry - 1.) as i32..=(y + ry + 1.) as i32 {
            let py = (v as f32 + 0.5 - y) / ry;
            for u in (x - rx - 1.) as i32..=(x + rx + 1.) as i32 {
                let px = (u as f32 + 0.5 - x) / rx;
                self.point(
                    u,
                    v,
                    c,
                    (1. - (px * px + py * py).sqrt()) * rx.min(ry) + 0.5,
                );
            }
        }
    }
    pub(crate) fn dot(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.ellipse(x, y, r, r, c)
    }
    pub(crate) fn line(&mut self, x: f32, y: f32, a: f32, b: f32, w: f32, c: u32) {
        let (x, y) = self.local(x, y);
        let (a, b) = self.local(a, b);
        let w = self.s * w;
        let (dx, dy) = (a - x, b - y);
        let inv = 1. / (dx * dx + dy * dy).max(0.0001);
        let r = w * 0.5 + 0.5;
        for v in (y.min(b) - r) as i32..=(y.max(b) + r) as i32 {
            let py = v as f32 + 0.5 - y;
            for u in (x.min(a) - r) as i32..=(x.max(a) + r) as i32 {
                let px = u as f32 + 0.5 - x;
                let t = ((px * dx + py * dy) * inv).clamp(0., 1.);
                let (i, j) = (px - t * dx, py - t * dy);
                self.point(u, v, c, r - (i * i + j * j).sqrt());
            }
        }
    }
    fn panel(&mut self, x: f32, y: f32, a: f32, b: f32, r: f32, c: u32) {
        let (x, y) = self.local(x, y);
        let (a, b) = self.local(a, b);
        let r = r * self.s;
        for v in y as i32..b as i32 {
            let py = (v as f32 + 0.5 - y - r).min(b - r - v as f32 - 0.5).min(0.);
            for u in x as i32..a as i32 {
                let px = (u as f32 + 0.5 - x - r).min(a - r - u as f32 - 0.5).min(0.);
                self.point(u, v, c, r + 0.5 - (px * px + py * py).sqrt());
            }
        }
    }
    pub(crate) fn star(&mut self, x: f32, y: f32, r: f32) {
        self.line(x, y - r, x, y + r, 1.9, IVORY);
        self.line(x - r * 0.74, y, x + r * 0.74, y, 1.9, IVORY);
        self.dot(x, y, r * 0.41, IVORY);
    }
}

/// O ponto dourado indica uma das 24 horas. Nos quadros da partida, ele
/// permanece no lugar enquanto o ponteiro branco percorre os 60 minutos.
pub fn relogio(t: &mut Tela, j: &Jogo) {
    let mut p = Paint {
        tela: t,
        x: 145.5,
        y: 159.,
        s: 0.75,
    };
    let (x, y) = (0., 0.);
    let minutos = j.f.minutos.rem_euclid(1440.);
    let (dx, dy) = (TAU * (minutos % 60.) / 60.).sin_cos();
    let dy = -dy;
    let ritmo = if j.f.sono() { 19. } else { 3.2 };
    let a = 6. * (j.tempo * ritmo).sin();
    p.ellipse(x, y - 67., 78., 40., DEEP);
    p.panel(x - 55., y - 121., x + 55., y - 66., 15., DEEP);
    p.panel(x - 21., y - 129., x + 30., y - 76., 15., DEEP);
    p.line(x, y - 66., a, y - 112., 11., 0x87415a);
    p.line(x - 12., y - 100., x - 43., y - 92., 4., GOLD);
    p.line(x + 14., y - 100., x + 43., y - 92., 4., GOLD);
    p.dot(a, y - 105., 20., DEEP);
    p.dot(a, y - 105., 15.5, 0xd3464c);
    p.dot(a, y - 109., 12., 0xff7a5a);
    p.ellipse(a - 4., y - 115., 5., 3., IVORY);

    for (cx, cy) in [(-70., -60.), (74., -60.)] {
        let s = if cx > x { 1. } else { -1. };
        p.dot(cx, cy, 37., DEEP);
        p.dot(cx, cy - 1., 31., 0xc48232);
        p.dot(cx - 2., cy - 5., 28., GOLD);
        p.ellipse(cx - 7., cy - 17., 12., 6., IVORY);
        p.line(cx - 29. * s, cy - 16., cx + 27. * s, cy + 23., 14., DEEP);
        p.line(
            cx - 29. * s,
            cy - 16.,
            cx + 27. * s,
            cy + 23.,
            6.5,
            0xf2a945,
        );
    }

    // Noite na metade superior e dia na inferior.
    p.ellipse(x, y + 2., 87., 75., DEEP);
    p.ellipse(x, y, 82., 70., GOLD);
    p.ellipse(x, y, 78., 66., NAVY);
    for j in -44..=44 {
        for i in -51..=51 {
            let (u, v) = (i as f32 / p.s, (j as f32 + 0.5) / p.s);
            let d = ((u / 68.).powi(2) + (v / 57.).powi(2)).sqrt();
            if d > 1.01 {
                continue;
            }
            let c = if v < -u.abs() * 0.47 {
                NIGHT
            } else if v > u.abs() * 0.47 {
                0x429fc6
            } else if u > 0. {
                0x846bd3
            } else {
                0xd57a60
            };
            p.point(
                p.x as i32 + i,
                p.y as i32 + j,
                c,
                (1. - d) * 57. * p.s + 0.5,
            );
        }
    }
    for k in 0..24 {
        let a = TAU * k as f32 / 24.;
        let (u, v) = (a.sin(), -a.cos());
        let l = if k % 6 == 0 { 6. } else { 2. };
        p.line(
            x + u * 74.,
            y + v * 62.,
            x + u * (74. - l),
            y + v * (62. - l),
            if k % 6 == 0 { 3. } else { 2. },
            IVORY,
        );
    }

    p.dot(x, y - 35., 12., GOLD);
    p.dot(x + 5., y - 40., 11., NIGHT);
    p.star(x - 24., y - 34., 3.4);
    p.star(x + 22., y - 29., 2.3);
    p.dot(x + 31., y - 38., 1.6, IVORY);
    p.dot(x - 12., y - 46., 1.3, IVORY);
    p.dot(x, y + 35., 9., IVORY);
    p.dot(x, y + 35., 7.2, GOLD);
    for k in 0..8 {
        let a = TAU * k as f32 / 8.;
        let (u, v) = (a.sin(), a.cos());
        p.line(
            x + u * 12.,
            y + 35. + v * 12.,
            x + u * 14.5,
            y + 35. + v * 14.5,
            2.5,
            GOLD,
        );
    }
    for s in [-1., 1.] {
        let (cx, cy) = (x + s * 29., y + 34.);
        p.line(cx - 6., cy + 3., cx + 5., cy + 3., 5., IVORY);
        p.dot(cx + s, cy, 4.6, IVORY);
    }

    {
        let (sin, cos) = (TAU * (minutos / 60.).floor() / 24.).sin_cos();
        let (a, b) = (62. * sin, -62. * cos);
        p.dot(a, b, 10., DEEP);
        p.dot(a, b, 7.5, 0xffda38);
        p.dot(a - 2., b - 2., 2.5, IVORY);
    }
    let (tx, ty) = (x + dx * 53., y + dy * 53.);
    p.line(x - 6. * dx, y - 6. * dy, tx, ty, 10., DEEP);
    p.line(x, y, tx, ty, 5., IVORY);
    p.dot(x, y, 11., DEEP);
    p.dot(x, y, 7., MINT);
    p.dot(x - 2., y - 2., 2.5, IVORY);
    let ritmo = j.ritmo_ilha();
    if ritmo != 1. {
        let cor = if ritmo < 1. { MINT } else { GOLD };
        let texto = if ritmo < 1. { "0,5x" } else { "2x" };
        p.tela.caixa(91, 211, 109, 31, 14, DEEP, 250);
        p.tela.caixa(94, 214, 103, 25, 11, NAVY, 256);
        // Ampulheta com as duas metades em contraste.
        for k in 0..7 {
            let w = 7 - k;
            p.tela.caixa(
                115 - w,
                219 + k,
                2 * w,
                1,
                0,
                if ritmo > 1. { cor } else { IVORY },
                256,
            );
            p.tela.caixa(
                115 - w,
                233 - k,
                2 * w,
                1,
                0,
                if ritmo < 1. { cor } else { IVORY },
                256,
            );
        }
        p.tela.centro(157, 226, texto, 18, cor);
    }
}

/// A felicidade varia de -100 a +100, a disciplina de 0 a 100.
pub fn humor(t: &mut Tela, j: &Jogo) {
    let mut p = Paint {
        tela: t,
        x: 320.,
        y: 0.,
        s: 0.75,
    };
    for (y, shades, nivel) in [
        (836., false, (j.f.criacao.felicidade + 100) / 2),
        (884., true, j.f.criacao.disciplina),
    ] {
        p.panel(935., y - 20., 1245., y + 20., 13., DEEP);
        p.panel(938., y - 17., 1242., y + 17., 10., 0x34556b);
        p.panel(940., y - 15., 1240., y + 15., 8., NAVY);
        p.panel(1009., y - 10., 1215., y + 10., 7., DEEP);
        for i in 0..50 {
            let blue = i * 2 < nivel.clamp(0, 100);
            let x = 1079 + 3 * i;
            let (hi, mid, lo) = if blue {
                (0x9dfff1, MINT, 0x23aead)
            } else {
                (0xffbaab, 0xff7290, 0xd34c74)
            };
            for j in -5..6 {
                let c = if j < -3 {
                    hi
                } else if j >= 3 {
                    lo
                } else {
                    mid
                };
                for k in x..x + 3 {
                    let d = (k - 1223).max(1084 - k).max(0) as f32;
                    let v = j as f32;
                    p.point(k, (y * 0.75) as i32 + j, c, 5.9 - (d * d + v * v).sqrt());
                }
            }
        }
        p.dot(1227., y, 2.6, if shades { GOLD } else { MINT });
        let (a, b) = (974., y - 2.);
        p.dot(a, b, 25., DEEP);
        p.dot(a, b, 21., 0xec873d);
        p.dot(a, b - 2., 19., GOLD);
        p.ellipse(a - 6., b - 13., 6., 2., IVORY);
        if shades {
            p.line(a - 16., b - 4., a + 16., b - 4., 4.4, DEEP);
            for s in [-1., 1.] {
                let c = a + 8. * s;
                p.panel(c - 7., b - 5., c + 7., b + 7., 5., DEEP);
                p.line(c - 3., b - 1., c + 1., b + 2., 2.5, MINT);
            }
        } else {
            for s in [-1., 1.] {
                p.ellipse(a + s * 7., b - 3., 2.2, 4., DEEP);
            }
            for j in -10..10 {
                let at = |i: i32| b + 10. - 0.052 * (i * i) as f32;
                p.line(a + j as f32, at(j), a + j as f32 + 1., at(j + 1), 3.3, DEEP);
            }
        }
    }
}

// As seis fontes têm RGBA reto. Integrar em alfa pré-multiplicado evita
// halos nas bordas transparentes do apito e dos retratos.
const ARTE: [(&[u8], usize); 6] = [
    (include_bytes!("../recursos/icones/mochila.rgba"), 300),
    (include_bytes!("../recursos/icones/agumon.rgba"), 256),
    (include_bytes!("../recursos/icones/player.rgba"), 256),
    (include_bytes!("../recursos/icones/elogio.rgba"), 300),
    (include_bytes!("../recursos/icones/apito.rgba"), 256),
    (include_bytes!("../recursos/icones/dormir.rgba"), 300),
];
fn reduzir(i: usize, tam: usize) -> Vec<[u8; 4]> {
    let (fonte, n) = ARTE[i];
    let k = n as f32 / tam as f32;
    let largura = k.max(1.);
    let pesos: Vec<Vec<_>> = (0..tam)
        .map(|u| {
            let centro = (u as f32 + 0.5) * k;
            let (a, b) = (centro - largura * 0.5, centro + largura * 0.5);
            (a.floor() as usize..(b.ceil() as usize).min(n))
                .map(|j| (j, (b.min(j as f32 + 1.) - a.max(j as f32)) / largura))
                .collect()
        })
        .collect();
    let mut saida = Vec::with_capacity(tam * tam);
    for linha in &pesos {
        for coluna in &pesos {
            let mut c = [0.; 4];
            for &(y, py) in linha {
                for &(x, px) in coluna {
                    let q = &fonte[4 * (y * n + x)..];
                    let w = q[3] as f32 * px * py;
                    c[3] += w;
                    for j in 0..3 {
                        c[j] += q[j] as f32 * (w / 255.)
                    }
                }
            }
            saida.push(c.map(|v| v.round() as u8));
        }
    }
    saida
}
fn sprite(t: &mut Tela, i: usize, x: i32, y: i32, tam: i32) {
    use std::sync::OnceLock;
    type Imagem = OnceLock<Vec<[u8; 4]>>;
    static ATLAS: [[Imagem; 2]; 6] = [const { [const { OnceLock::new() }; 2] }; 6];
    static BOLSA: OnceLock<(i32, Vec<[u8; 4]>)> = OnceLock::new();
    let render = || reduzir(i, tam as usize);
    let avulso;
    let imagem = if tam == 124 || tam == 135 {
        ATLAS[i][(tam == 135) as usize].get_or_init(render)
    } else if i == 0 {
        let (n, px) = BOLSA.get_or_init(|| (tam, render()));
        if *n == tam {
            px
        } else {
            avulso = render();
            &avulso
        }
    } else {
        avulso = render();
        &avulso
    };
    let (x, y) = (x - tam / 2, y - tam / 2);
    for v in 0.max(-y)..tam.min(H as i32 - y) {
        for u in 0.max(-x)..tam.min(W as i32 - x) {
            let [r, g, b, a] = imagem[(v * tam + u) as usize];
            if a == 0 {
                continue;
            }
            let dst = &mut t.px[(y + v) as usize * W + (x + u) as usize];
            let c = |j: u32, n: u8| (((*dst >> j) & 255) * (255 - a as u32) + 127) / 255 + n as u32;
            *dst = (c(16, r).min(255) << 16) | (c(8, g).min(255) << 8) | c(0, b).min(255);
        }
    }
}

// O chaveiro é uma melhoria permanente. O mostrador indica a nova
// capacidade sem criar uma pilha que precise ser guardada no banco.
pub fn chaveiro(t: &mut Tela, capacidade: usize) {
    let (base, luz, sombra) = if capacidade == 30 {
        (0xffae32, 0xffdf78, 0xc55227)
    } else {
        (0x25cec3, 0x88f7e3, 0x1a7194)
    };
    t.caixa(256, 517, 768, 156, 24, DEEP, 107);
    t.caixa(260, 508, 760, 156, 22, 0x46788c, 256);
    t.caixa(262, 510, 756, 152, 20, INK, 256);
    t.caixa(307, 508, 60, 4, 2, luz, 256);
    t.caixa(282, 524, 128, 124, 24, TILE, 256);
    {
        let mut p = Paint { tela:t, x:288., y:527., s:1.15 };
        // Argola de metal e alça presa ao canto do aparelho.
        for (raio, cor) in [(18.,DEEP),(15.,0x88a8c6),(13.,IVORY),(11.,DEEP),(9.,TILE)] {
            p.dot(25.,23.,raio,cor);
        }
        p.line(33.,35.,43.,44.,9.,DEEP);
        p.line(33.,35.,43.,44.,4.,IVORY);
        p.panel(9.,37.,94.,96.,13.,DEEP);
        p.panel(13.,40.,90.,92.,10.,sombra);
        p.panel(13.,40.,90.,86.,10.,base);
        p.panel(15.,40.,88.,57.,8.,luz);
        p.panel(14.,45.,89.,66.,8.,base);
        p.panel(20.,47.,70.,84.,5.,INK);
        p.panel(23.,50.,67.,81.,3.,0x447e6d);
        p.panel(25.,53.,67.,81.,3.,0xd6f5bc);
        // Coroa de tijolinhos e visor LCD com uma pegada.
        for x in [24.,39.,54.,69.] {
            p.line(x,43.,x+9.,43.,2.,luz);
            p.line(x,88.,x+8.,88.,1.8,sombra);
        }
        for y in [53.,65.,77.] {
            p.dot(80.,y,5.7,INK);
            p.dot(80.,y-0.6,3.6,IVORY);
        }
        for (y, linha) in [0b0010100,0b1010101,0b1000001,0b0011100,0b0111110,0b0110110].iter().enumerate() {
            for x in 0..7 {
                if linha & (1 << x) != 0 {
                    let (x,y)=(32.+4.*x as f32,55.+4.*y as f32);
                    p.panel(x,y,x+3.7,y+3.7,0.,0x1f5049);
                }
            }
        }
        p.star(74.,19.,11.);
        p.star(58.,28.,5.);
    }
    t.texto(438, 554, "Chaveiro dimensional", 32, WHITE);
    t.texto(438, 595, &format!("Sua mochila comporta {capacidade} tipos de itens."), 23, luz);
    t.texto(874, 636, "X   Avançar", 18, GOLD);
}

pub fn menu(t: &mut Tela, j: &Jogo) {
    // Conservar a escala física do menu V4 em 16:9, sem achatar os retratos.
    let (x, y, w, h) = (320, 108, 640, 504);
    t.dim(DEEP, 70);
    t.caixa(x - 4, y + 6, w + 8, h + 7, 30, 0x051228, 98);
    t.caixa(x, y, w, h, 26, 0x11223d, 256);
    t.caixa(x + 2, y + 2, w - 4, h - 4, 24, 0x498292, 256);
    t.caixa(x + 4, y + 4, w - 8, h - 8, 22, INK, 256);
    t.caixa(x + 36, y + 2, 56, 4, 2, AQUA, 256);
    t.texto(357, 160, "Menu", 46, WHITE);
    t.caixa(610, 133, 317, 52, 18, TILE, 256);
    let d = j.f.dia.saturating_sub(1);
    for (x, nome, valor) in [(639, "Ano", d / 30 + 1), (797, "Dia", d % 30 + 1)] {
        t.texto(x, 159, nome, 26, AQUA);
        t.centro(
            x + 87,
            159,
            &valor.to_string(),
            if valor < 100 {
                30
            } else if valor < 1000 {
                24
            } else {
                17
            },
            WHITE,
        )
    }
    t.caixa(770, 145, 2, 28, 1, 0x45627b, 256);
    for (i, nome) in [
        "Item",
        "Digimon",
        "Jogador",
        "Elogiar",
        "Repreender",
        "Dormir",
    ]
    .iter()
    .enumerate()
    {
        let x = 440 + 200 * (i % 3) as i32;
        let y = 208 + 194 * (i / 3) as i32;
        let ativo = j.escolha == i;
        let acesso = i != 5 || j.f.sono();
        let cor = match (acesso, ativo) {
            (false, _) => 0x172942,
            (true, true) => 0x205064,
            (true, false) => TILE,
        };
        if ativo {
            t.caixa(x - 95, y - 2, 190, 186, 22, SUN, 256);
            t.caixa(x - 90, y + 3, 180, 176, 18, cor, 256);
        } else {
            t.caixa(x - 93, y, 186, 182, 19, cor, 256);
        }
        sprite(t, i, x, y + 69, if ativo { 135 } else { 124 });
        if !acesso {
            t.caixa(x - 86, y + 4, 172, 132, 14, cor, 137)
        }
        t.centro(
            x,
            y + 148,
            nome,
            if i == 4 { 28 } else { 31 },
            if !acesso {
                0x849bb1
            } else if ativo {
                SUN
            } else {
                WHITE
            },
        );
    }
}

/// Símbolo central da opção de batalha. As coordenadas são o centro em
/// pixels de tela. A moldura e o destaque pertencem à barra de comandos.
pub fn comando(t: &mut Tela, indice: usize, x: i32, y: i32, tam: i32) {
    if !(1..=512).contains(&tam) || indice > 8 {
        return;
    }
    if indice == 7 {
        return sprite(t, 0, x, y, tam);
    }
    let mut p = Paint {
        tela: t,
        x: x as f32,
        y: y as f32,
        s: tam as f32 / 80.,
    };
    match indice {
        // Rosto e corredor reproduzem os dois comandos básicos da V4.
        0 => {
            p.dot(0., 1., 37., DEEP);
            p.dot(0., 1., 33., 0xe28738);
            p.ellipse(0., -2.5, 33., 31.5, SUN);
            p.panel(-18., -27., -2., -21., 3., WHITE);
            for x in [-16., 8.] {
                p.panel(x, -13., x + 7., 1., 3., DEEP)
            }
            p.panel(-14., 10., 14., 15., 2., DEEP);
        }
        1 => {
            p.line(-24., 25., 22., -21., 14., DEEP);
            p.line(-24., 25., 22., -21., 8., 0xab5935);
            p.line(-7., 8., 24., -23., 17., DEEP);
            p.line(-7., 8., 24., -23., 12., 0x8ac4e5);
            p.line(-11., 6., 25., -29., 5., WHITE);
            p.line(-22., -5., 6., 23., 14., DEEP);
            p.line(-22., -5., 6., 23., 9., SUN);
            p.dot(-28., 29., 9., DEEP);
            p.dot(-28., 29., 6., SUN);
            p.star(-12., -23., 9.);
        }
        2 => {
            // Palma aberta.
            for &(x, y) in &[(-21., -19.), (-8., -30.), (5., -31.), (18., -21.)] {
                p.line(x, 9., x, y, 17., DEEP)
            }
            p.line(18., 12., 31., -1., 18., DEEP);
            p.panel(-29., -9., 27., 35., 20., DEEP);
            for &(x, y) in &[(-21., -19.), (-8., -30.), (5., -31.), (18., -21.)] {
                p.line(x, 9., x, y, 11., SUN)
            }
            p.line(18., 12., 31., -1., 12., SUN);
            p.panel(-26., -5., 24., 32., 18., SUN);
            p.line(-12., 6., 4., 9., 4., 0xd7853a);
            p.line(4., 9., 11., 16., 4., 0xd7853a);
        }
        3 => {
            for s in [-1., 1.] {
                p.line(7. * s, 0., 31. * s, 0., 9., AQUA);
                for a in [-1., 1.] {
                    p.line(19. * s, a * 14., 33. * s, 0., 9., AQUA)
                }
            }
            p.line(0., -26., 0., -11., 5., WHITE);
            p.line(0., 11., 0., 26., 5., WHITE);
        }
        4 => {
            let pontos = [
                (-31., -23.),
                (0., -33.),
                (31., -23.),
                (27., 8.),
                (17., 23.),
                (0., 35.),
                (-17., 23.),
                (-27., 8.),
                (-31., -23.),
            ];
            for e in pontos.windows(2) {
                p.line(e[0].0, e[0].1, e[1].0, e[1].1, 11., DEEP)
            }
            for i in -30..=30 {
                let f = (i as f32).abs() / 30.;
                p.line(
                    i as f32,
                    -32. + 10. * f,
                    0.,
                    32.,
                    3.,
                    if i > 0 { 0x3285b2 } else { 0x73cef0 },
                );
            }
            p.line(0., -32., 0., 32., 4., IVORY);
            for e in pontos.windows(2) {
                p.line(e[0].0, e[0].1, e[1].0, e[1].1, 6., SUN)
            }
        }
        5 => {
            p.dot(16., -23., 10.5, AQUA);
            for (x, y, a, b) in [
                (282, 126, 266, 142),
                (278, 129, 294, 138),
                (294, 138, 303, 129),
                (276, 127, 261, 120),
                (261, 120, 249, 130),
                (266, 142, 280, 149),
                (280, 149, 271, 164),
                (266, 142, 253, 155),
                (253, 155, 242, 148),
            ] {
                p.line(
                    (x - 274) as f32,
                    (y - 133) as f32,
                    (a - 274) as f32,
                    (b - 133) as f32,
                    9.,
                    AQUA,
                );
            }
        }
        6 => {
            p.dot(0., 0., 31., DEEP);
            p.dot(0., 0., 27., 0x6652bd);
            p.dot(-2., -3., 22., 0x9d7bed);
            for a in [0., std::f32::consts::FRAC_PI_2] {
                let (sn, cs) = a.sin_cos();
                for i in -11..=11 {
                    let s = i as f32;
                    let r = 36. * (1. - s.abs() / 12.).powi(2);
                    p.line(
                        s * cs - r * sn,
                        s * sn + r * cs,
                        s * cs + r * sn,
                        s * sn - r * cs,
                        3.,
                        SUN,
                    );
                }
            }
            p.star(0., 0., 20.);
            p.star(24., -23., 8.);
            p.star(-25., 19., 6.);
        }
        8 => {
            // Trocar alvo. Duas setas em volta da mira dourada.
            p.dot(0., 0., 18., DEEP);
            p.dot(0., 0., 15., SUN);
            p.dot(0., 0., 10., DEEP);
            p.dot(0., 0., 5., WHITE);
            for s in [-1., 1.] {
                let cor = if s > 0. { AQUA } else { WHITE };
                for (w, c) in [(14., DEEP), (8., cor)] {
                    let (mut x, mut y) = (-29. * s, -7. * s);
                    for i in 1..=16 {
                        let a = -2.9_f32 + i as f32 * 0.15;
                        let (v, u) = a.sin_cos();
                        let (nx, ny) = (30. * s * u, 30. * s * v);
                        p.line(x, y, nx, ny, w, c);
                        (x, y) = (nx, ny);
                    }
                    p.line(x, y, 29. * s, -30. * s, w, c);
                    p.line(x, y, 16. * s, -8. * s, w, c);
                }
            }
        }
        _ => {}
    }
}
