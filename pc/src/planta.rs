//! Eventos da horta e da Selva Tropical. Os pés do treinador ficam na
//! célula de interação, a planta nasce no canteiro ou ao lado da trilha.
use crate::{
    paisagem::Camera,
    tela::{lerp, Tela, H, W},
};
type P = (f32, f32);
type Cor = u32;
struct Jardim<'a> {
    t: &'a mut Tela,
    x: f32,
    y: f32,
    z: f32,
    h: f32,
}
fn arco(a: P, b: P, c: P, u: f32) -> P {
    let v = 1. - u;
    (
        v * v * a.0 + 2. * u * v * b.0 + u * u * c.0,
        v * v * a.1 + 2. * u * v * b.1 + u * u * c.1,
    )
}
impl Jardim<'_> {
    fn ponto(&self, p: P) -> P {
        (self.x + self.z * p.0, self.y + self.z * p.1)
    }
    fn tinta(&mut self, x: i32, y: i32, c: Cor, a: u32) {
        let i = y as usize * W + x as usize;
        let altura = self.h + (self.y - y as f32) / (0.8 * self.z);
        if self.t.z[i] <= 6. || self.t.z[i] <= altura + 0.1 {
            self.t.px[i] = lerp(self.t.px[i], c, a);
            if a > 200 {
                self.t.z[i] = altura.max(0.)
            }
        }
    }
    fn oval(&mut self, p: P, r: P, c: Cor, a: u32) {
        let (x, y) = self.ponto(p);
        let (rx, ry) = (r.0 * self.z, r.1 * self.z);
        for j in ((y - ry - 1.) as i32).max(0)..((y + ry + 2.) as i32).min(H as i32) {
            for i in ((x - rx - 1.) as i32).max(0)..((x + rx + 2.) as i32).min(W as i32) {
                let d = ((i as f32 - x) / rx).hypot((j as f32 - y) / ry);
                let k = ((1. - d) * rx.min(ry) + 0.5).clamp(0., 1.);
                if k > 0. {
                    self.tinta(i, j, c, (a as f32 * k) as u32)
                }
            }
        }
    }
    // Varredura com arestas compartilhadas para as folhas dobradas.
    fn tri(&mut self, a: P, b: P, c: P, cor: Cor) {
        let mut v = [self.ponto(a), self.ponto(b), self.ponto(c)];
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        let [a, b, c] = v;
        for y in (a.1.ceil() as i32).max(0)..(c.1.ceil() as i32).min(H as i32) {
            let sx = |p: P, q: P| p.0 + (q.0 - p.0) * (y as f32 - p.1) / (q.1 - p.1);
            let l = sx(a, c);
            let r = if (y as f32) < b.1 { sx(a, b) } else { sx(b, c) };
            for x in (l.min(r).ceil() as i32).max(0)..(l.max(r).ceil() as i32).min(W as i32) {
                self.tinta(x, y, cor, 256)
            }
        }
    }
    fn haste(&mut self, a: P, b: P, c: P, r: f32, cor: Cor) {
        let n = (((a.0 - b.0).hypot(a.1 - b.1) + (b.0 - c.0).hypot(b.1 - c.1)) * 1.3 / r).ceil()
            as usize;
        for k in 0..=n {
            self.oval(arco(a, b, c, k as f32 / n.max(1) as f32), (r, r), cor, 256)
        }
    }
    fn folha(&mut self, a: P, b: P, c: P, r: f32, cores: [Cor; 3]) {
        let lado = if c.0 > a.0 { 1. } else { -1. };
        let mut ultimo = [a; 3];
        for k in 1..=12 {
            let u = k as f32 / 12.;
            let (x, y) = arco(a, b, c, u);
            let dx = (b.0 - a.0) * (1. - u) + (c.0 - b.0) * u;
            let dy = (b.1 - a.1) * (1. - u) + (c.1 - b.1) * u;
            let w = (4. * u * (1. - u)).powf(0.83) * r * lado / dx.hypot(dy).max(0.1);
            let atual = [
                (x + dy * w, y - dx * w),
                (x, y),
                (x - dy * w, y + dx * w * 0.77),
            ];
            for i in 0..2 {
                let cor = cores[if i == 1 {
                    0
                } else if k < 5 {
                    1
                } else {
                    2
                }];
                self.tri(ultimo[i], ultimo[i + 1], atual[i], cor);
                self.tri(atual[i], ultimo[i + 1], atual[i + 1], cor);
            }
            ultimo = atual;
        }
        self.haste(a, b, c, 0.36, lerp(cores[2], 0xffffbc, 84));
    }
    fn brilho(&mut self, p: P, r: f32) {
        for s in [-1., 1.] {
            self.tri(
                (p.0 - r * 0.19, p.1),
                (p.0 + r * 0.19, p.1),
                (p.0, p.1 + r * s),
                0xfffbd0,
            );
            self.tri(
                (p.0, p.1 - r * 0.19),
                (p.0, p.1 + r * 0.19),
                (p.0 + r * s * 0.73, p.1),
                0xffffff,
            );
        }
    }
    // TWNA03. A figura 96 do objeto 72 tem quatro pingos suspensos, à esquerda
    // de um talo que se curva para o canteiro. Ele some por inteiro após colher.
    fn horta(&mut self, t: f32) {
        let v = (1.7 * t).sin();
        self.oval((0., 0.), (15., 3.8), 0x381e21, 76);
        for (r, c) in [(2.35, 0x133d2d), (1.7, 0x459622), (0.65, 0xc7ec61)] {
            self.haste((8. - r * 0.4, 0.), (5. + v, -42.), (-18. + v, -40.), r, c);
        }
        let verde = [0x186947, 0x4eac4e, 0xbfe65b];
        self.folha((7., -4.), (-4., -10.), (-12., -6.), 3.1, verde);
        self.folha((7., -3.), (12., -12.), (17., -12.), 3.2, verde);
        for (i, (u, h)) in [(0.96, 9.), (0.71, 10.), (0.48, 10.5), (0.3, 10.)]
            .into_iter()
            .enumerate()
        {
            let b = arco((8., 0.), (5. + v, -42.), (-18. + v, -40.), u);
            let y = b.1 + h;
            let x = b.0 - 5. + 0.65 * (t * 1.9 + i as f32).sin();
            self.haste(b, (x, y - 9.), (x, y - 5.), 1.15, 0x285d21);
            self.haste(b, (x, y - 9.), (x, y - 5.), 0.5, 0xc3e553);
            self.tri((x, y - 6.9), (x - 3.85, y), (x + 3.85, y), 0x17365b);
            for (dx, dy, r, c) in [
                (0., 0.3, 4.28, 0x102b56),
                (0., 0.25, 3.8, 0x235bb9),
                (-0.3, -0.5, 3.34, 0x329dee),
                (-0.8, 0.55, 2.55, 0x68eaff),
                (-1.5, -1.45, 1.35, 0xffffff),
                (1.2, 2., 0.72, 0xe0fff1),
            ] {
                self.oval((x + dx, y + dy), (r, r * 1.13), c, 256);
            }
            let a = (t * 2.4 + i as f32 * 1.8).sin();
            if a > 0.52 {
                self.brilho((x - 2., y - 2.), (a - 0.52) * 6.5);
            }
        }
    }
    // A flor rosa é o marcador da safra melhorada no canteiro de Palmon,
    // figura 92 do objeto 71. Objetos 68..70 são os quadros de Tanemon.
    fn flor(&mut self, t: f32) {
        let v = (t * 2.5).sin();
        self.oval((2., 1.), (11., 3.), 0x311b21, 64);
        self.haste((0., 0.), (-1., -10.), (v, -23.), 1.6, 0x284a20);
        let verde = [0x32421e, 0x648a24, 0xb9d642];
        self.folha((0., -3.), (-4., -11.), (-9., -8.), 3.4, verde);
        self.folha((0., -6.), (6., -15.), (10., -12.), 3.6, verde);
        self.oval((0., -17.), (6., 9.), 0x555620, 256);
        self.oval((-1., -18.), (5., 8.), 0xa0ad38, 256);
        self.oval((-1.8, -18.), (3., 6.), 0xe7e85c, 256);
        let a = (v, -26.);
        for (dx, dy) in [
            (-8., -4.),
            (9., -6.),
            (-12., 6.),
            (11., 5.),
            (-4., 8.),
            (4., 11.),
        ] {
            self.folha(
                a,
                (v + dx * 0.65, -33.),
                (v + dx, dy - 25.),
                3.,
                [0x8a1948, 0xe84874, 0xff85b1],
            );
        }
        self.oval(a, (4., 2.5), 0xffb52b, 256);
        self.haste(a, (v + 0.9, -34.), (v + 1.6, -34.), 0.9, 0xff8731);
        self.oval((v + 1.6, -34.), (1.6, 2.), 0xffdd76, 256);
    }
    fn broto(&mut self, t: f32) {
        let v = (t * 2.25).sin();
        let h = (0., -14.);
        self.oval((1., 0.), (13., 3.7), 0x2d2618, 102);
        self.haste((0., 1.), (-1., -6.), h, 1.64, 0x163825);
        self.haste((-0.5, 0.), (-1.35, -6.), h, 0.7, 0x8fcf44);
        for i in [-1., 1.] {
            let c = (i * 14., -15. + v * i * 1.6);
            let meio = (i * 8., -24. - v * i * 0.56);
            self.folha(h, meio, c, 6.4, [0x103721; 3]);
            self.folha(
                h,
                meio,
                (c.0 - i * 0.35, c.1 - 0.43),
                5.6,
                [0x1a663c, 0x4f953f, 0x86d53f],
            );
            self.oval((i * 7., -19.7), (1.9, 0.8), 0xd8ff6f, 162);
        }
    }
    fn nuvem(&mut self, q: f32) {
        // 4..15. Formação nos primeiros 32 ciclos, depois oscila.
        let u = ((q - 6.) / 24.).clamp(0.12, 1.);
        let v = 1.6 * (0.19635 * q).sin();
        for (x, y, r) in [
            (6., 2., 7.),
            (-7., 1., 6.5),
            (0., -3., 8.8),
            (-13., 3., 5.8),
            (13., 4., 5.2),
            (-4., 3.5, 6.2),
            (5., 4., 5.5),
        ] {
            let (a, b) = (3. + x * (1.32 - 0.32 * u) + v, -34. + y);
            let r = r * u;
            self.oval((a, b), (r * 1.2 + 0.4, r + 0.55), 0x3a5366, 240);
            self.oval((a, b - 0.32), (r * 1.2, r * 0.98), 0x879caf, 256);
            self.oval(
                (a - 0.14 * r, b - 0.24 * r),
                (r * 1.06, r * 0.76),
                0xc6d6dd,
                256,
            );
            self.oval(
                (a - 0.17 * r, b - 0.45 * r),
                (r * 0.77, r * 0.48),
                0xf9feee,
                256,
            );
        }
    }
    fn tempestade(&mut self, q: f32) {
        if q < 180. {
            self.broto(q * 0.05);
        }
        if q < 150. {
            self.oval(
                (2., 1.),
                (16., 6.),
                0x15364a,
                (96. * (q / 32.).min(1.)) as u32,
            );
            // Sequência de 21..24, quatro figuras, mudança a cada 4 ciclos.
            if q >= 52. {
                for i in 0..8 {
                    let j = i as f32;
                    let x = -13. + j * 4.25;
                    let a = (q * 0.25 + j * 0.38).fract();
                    for d in [0., 0.5] {
                        let v = (a + d).fract();
                        let y = -28. + (30. + j.sin()) * v;
                        self.haste((x, y - 3.2), (x, y - 1.6), (x, y), 0.84, 0x0d5cc8);
                        self.haste(
                            (x - 0.24, y - 2.6),
                            (x - 0.24, y - 1.5),
                            (x - 0.24, y),
                            0.50,
                            0xc9ffff,
                        );
                        if v > 0.8 {
                            self.oval((x, 1. + j.cos()), ((v - 0.8) * 11., 0.57), 0xe1ffff, 170);
                        }
                    }
                }
            }
            self.nuvem(q);
        }
        // Objetos 32..75. O grupo 33..76 reinicia em q150; o 76 é um recorte
        // do cenário, já representado pela malha. A fumaça permanece até q269.
        if q < 150. {
            if q < 12. {
                self.poeira((-3., -18.), q);
            }
            if q >= 120. && q < 132. {
                self.poeira((-3., -18.), q - 116.);
            }
        } else if q < 269. {
            for (i, pe) in [
                (-3., -18.),
                (13., -10.),
                (5., 6.),
                (-11., -2.),
                (-11., -10.),
                (13., -18.),
                (21., -2.),
                (-3., 6.),
            ]
            .into_iter()
            .enumerate()
            {
                let u = q - 150.;
                if i > 0 && i < 4 && u < 12. {
                    self.poeira(pe, u);
                }
                if u >= 12. {
                    self.poeira(pe, (u - 12.) % 24.);
                }
            }
        }
    }
    fn poeira(&mut self, (x, y): P, u: f32) {
        let fracao = (u / 24.).clamp(0., 1.);
        let raio = (0.8 + 7.5 * (1. - fracao).sqrt()).max(0.4);
        let alpha = ((1. - fracao.powi(2)) * 172.) as u32;
        for i in 0..6 {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 6. + 0.45).sin_cos();
            let d = fracao * 15.;
            let u = x + c * d;
            let v = y + s * d * 0.83;
            self.oval((u, v), (raio, raio * 0.91), 0x866039, alpha);
            self.oval((u - 0.4, v - 1.), (raio * 0.9, raio * 0.8), 0xe7bc71, alpha);
            self.oval(
                (u - 1., v - 2.),
                (raio * 0.62, raio * 0.48),
                0xffecaf,
                alpha,
            );
        }
    }
}
fn jardim<'a>(t: &'a mut Tela, cam: &Camera, pe: P, h: f32, op: fn(&mut Jardim<'a>, f32), q: f32) {
    let (x, y) = cam.tela(pe);
    let z = cam.zoom;
    if x >= -42. * z && x <= W as f32 + 42. * z && y >= -30. * z && y <= H as f32 + 56. * z {
        op(&mut Jardim { t, x, y, z, h }, q)
    }
}
fn pintar(
    t: &mut Tela,
    cam: &Camera,
    area: usize,
    madura: bool,
    melhorada: bool,
    apareceu: bool,
    tempo: f32,
    chuva: Option<f32>,
) {
    if area == 204 {
        if melhorada {
            jardim(t, cam, (453., 182.), 17., Jardim::flor, tempo)
        }
        if madura {
            jardim(t, cam, (538., 202.), 17., Jardim::horta, tempo)
        }
    } else if area == 14 {
        if let Some(q) = chuva {
            jardim(t, cam, (149., 324.), 0., Jardim::tempestade, q)
        } else if !apareceu {
            jardim(t, cam, (149., 324.), 0., Jardim::broto, tempo)
        }
    }
}
pub fn evento(t: &mut Tela, cam: &Camera, area: usize, j: &crate::jogo::Jogo, tempo: f32) {
    let c = &j.f.campanha;
    let madura = c.fala_vegiemon() != Some((crate::campanha::CenaVegiemon::Planta, 1))
        && j.f.dia.saturating_sub(1) % 30 == 14
        && j.f.dia_fruta != j.f.dia;
    pintar(
        t,
        cam,
        area,
        madura,
        !c.recrutou(25),
        c.regado(),
        tempo,
        crate::campanha::chuva_vegiemon(j),
    )
}

#[cfg(test)]
mod testes_vegiemon_jardim {
    use super::*;
    #[test]
    fn vegiemon_dia_quinze_nuvem_fumaca_e_broto() {
        let quadro = |area, madura, abriu, q| {
            let mut t = Tela::nova();
            let (x, y) = if area == 14 {
                (149., 324.)
            } else {
                (538., 202.)
            };
            let c = Camera {
                x: x - 80.,
                y: y - 80.,
                zoom: 3.0,
            };
            pintar(&mut t, &c, area, madura, false, abriu, 1., q);
            t.px
        };
        let vazio = quadro(204, false, false, None);
        assert!(vazio.iter().all(|&c| c == 0));
        assert!(
            quadro(204, true, false, None)
                .iter()
                .filter(|&&c| c != 0)
                .count()
                > 350
        );
        assert!(quadro(14, false, false, None) != vazio);
        assert!(quadro(14, false, true, None) == vazio);
        let nuvem = quadro(14, false, true, Some(42.));
        let chuva = quadro(14, false, true, Some(80.));
        assert!(nuvem != chuva && chuva != vazio);
        assert!(quadro(14, false, true, Some(169.)) != vazio);
        assert!(quadro(14, false, true, Some(269.)) == vazio);
    }
}
