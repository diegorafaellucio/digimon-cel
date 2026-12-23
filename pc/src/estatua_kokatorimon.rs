//! Obra do escultor na vila. Os vértices estão em espaço de câmera ortográfico.
//! X cresce à direita, Y para baixo e Z na direção do observador. Os seis
//! grupos de cores vêm das paletas TFS. Nenhum texel entra na geometria.
use crate::tela::{lerp, Tela, H, W};
use std::{f32::consts::TAU, sync::OnceLock};

#[derive(Clone, Copy)]
struct V(f32, f32, f32);

impl V {
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
    fn mul(self, f: f32) -> V {
        V(self.0 * f, self.1 * f, self.2 * f)
    }
    fn cruz(self, b: V) -> V {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    fn norma(self) -> f32 {
        (self.0 * self.0 + self.1 * self.1 + self.2 * self.2).sqrt()
    }
    fn unit(self) -> V {
        self.mul(1. / self.norma().max(0.00001))
    }
}

// Índices do original, inclusive as duas tabelas noturnas de TWNA.
const MARINHO: u8 = 246;
const AZUL: u8 = 119;
const TURQUESA: u8 = 130;
const MARFIM: u8 = 33;
const MARROM: u8 = 104;
const OURO: u8 = 201;
const COBRE: u8 = 16;
const BRONZE: u8 = 24;
const VINHO: u8 = 81;
const RUBI: u8 = 120;
const PRATA: u8 = 125;
const PEDRA: u8 = 46;
const SOMBRA: u8 = 135;
const LIMO: u8 = 78;

#[derive(Clone, Copy)]
struct Vertice {
    p: V,
    luz: f32,
}
#[derive(Clone, Copy)]
struct Face([Vertice; 3], u8);

#[derive(Default)]
struct Obra(Vec<Face>);
fn vertice(p: V, n: V) -> Vertice {
    // Luz quente da esquerda. A faixa especular estreita se distingue
    // dos degraus mais largos das superfícies de pedra.
    let d = -0.56 * n.0 - 0.67 * n.1 + 0.49 * n.2;
    let h = -0.324 * n.0 - 0.388 * n.1 + 0.863 * n.2;
    Vertice {
        p,
        luz: d + (h - 0.955).max(0.) * 8.6,
    }
}

impl Obra {
    fn placa(&mut self, a: V, b: V, c: V, d: V, cor: u8) {
        let mut n = b.sub(a).cruz(c.sub(a)).unit();
        if n.2 < 0. {
            n = n.mul(-1.);
        }
        let [a, b, c, d] = [a, b, c, d].map(|p| vertice(p, n));
        self.0.push(Face([a, b, c], cor));
        self.0.push(Face([a, c, d], cor));
    }

    // Contorno de revolução, com variação de raio e filetes longitudinais.
    fn torno(&mut self, eixo: &[(V, f32)], cores: &[u8]) {
        const N: usize = 24;
        let anel = |k: usize| -> [Vertice; N] {
            let (p, r) = eixo[k];
            let (a, ra) = eixo[k.saturating_sub(1)];
            let (b, rb) = eixo[(k + 1).min(eixo.len() - 1)];
            let t = b.sub(a).unit();
            let u = V(t.1, -t.0, 0.).unit();
            let v = u.cruz(t);
            let inclinacao = (ra - rb) / b.sub(a).norma().max(0.0001);
            std::array::from_fn(|i| {
                let (sn, cs) = (TAU * i as f32 / N as f32).sin_cos();
                let n = u.mul(cs).add(v.mul(sn));
                vertice(p.add(n.mul(r)), n.add(t.mul(inclinacao)).unit())
            })
        };
        let mut a = anel(0);
        for k in 1..eixo.len() {
            let b = anel(k);
            for i in 0..N {
                let j = (i + 1) % N;
                let cor = cores[i % cores.len()];
                self.0.push(Face([a[i], b[i], b[j]], cor));
                self.0.push(Face([a[i], b[j], a[j]], cor));
            }
            a = b;
        }
    }

    fn arco(&mut self, pts: &[V], r: f32, cor: u8) {
        let a = pts.iter().map(|&p| (p, r)).collect::<Vec<_>>();
        self.torno(&a, &[cor]);
    }

    fn oval(&mut self, p: V, r: V, cor: u8) {
        let (n, m) = if r.0.max(r.1) < 1.3 { (10, 7) } else { (24, 14) };
        let ponto = |i, j| {
            let (sn, cs) = (TAU * i as f32 / n as f32).sin_cos();
            let (y, s) = ((j as f32 / m as f32 - 0.5) * TAU * 0.5).sin_cos();
            let (x, z) = (cs * s, sn * s);
            vertice(
                p.add(V(x * r.0, y * r.1, z * r.2)),
                V(x / r.0, y / r.1, z / r.2).unit(),
            )
        };
        for j in 0..m {
            for i in 0..n {
                let a = ponto(i, j);
                let b = ponto(i + 1, j);
                let c = ponto(i + 1, j + 1);
                let d = ponto(i, j + 1);
                self.0.push(Face([a, b, c], cor));
                self.0.push(Face([a, c, d], cor));
            }
        }
    }

    fn joia(&mut self, p: V, x: f32, y: f32, c: u8) {
        let v = [V(-x, 0., 0.), V(0., -y, 0.), V(x, 0., 0.), V(0., y, 0.)].map(|a| p.add(a));
        let meio = p.add(V(0., 0., x * 0.8));
        for i in 0..4 {
            let a = v[i];
            let b = v[(i + 1) % 4];
            let n = b.sub(a).cruz(meio.sub(a)).unit();
            self.0.push(Face([a, b, meio].map(|p| vertice(p, n)), c));
        }
    }

    fn pedestal(&mut self) {
        // Lajes chanfradas, orientadas no solo da vila. O canto mais
        // próximo coincide com o limite inferior da arte antiga.
        let pos = |x: f32, h: f32, f: f32| {
            let d = f - 8.4 - x * 0.066;
            V(24. + x + f * 0.066, 68. + 0.6 * d - 0.8 * h, 0.8 * d + 0.6 * h)
        };
        let laje = |x: f32, h: f32| {
            let y = x * 0.813;
            let c = x * 0.18;
            [
                (-x, -y + c),
                (-x + c, -y),
                (x - c, -y),
                (x, -y + c),
                (x, y - c),
                (x - c, y),
                (-x + c, y),
                (-x, y - c),
            ]
            .map(|(u, v)| pos(u, h, v))
        };
        let mut a = laje(10.5, 0.);
        for (w, h, c) in [
            (11., 0.9, SOMBRA),
            (11., 2.2, PEDRA),
            (10., 2.8, PRATA),
            (9.25, 2.8, SOMBRA),
            (8.6, 9.25, PEDRA),
            (9.2, 9.6, BRONZE),
            (9.2, 10., COBRE),
            (9.9, 10., SOMBRA),
            (9.9, 11.2, PEDRA),
            (9.1, 12., PRATA),
            (8.18, 12., 158),
            (8.03, 12., PEDRA),
            (7.86, 12., 158),
            (0., 12., 158),
        ] {
            let b = laje(w, h);
            for i in 0..8 {
                let j = (i + 1) % 8;
                self.placa(a[i], a[j], b[j], b[i], c);
            }
            a = b;
        }
        // Marca circular talhada sob o pé. Um aro de cobre separa as
        // juntas de pedra da pequena sombra na superfície do plinto.
        let mut aro = |raio: f32, interno: f32, h: f32, c: u8| {
            let a = |i: usize, r: f32| {
                let (s, k) = (i as f32 * TAU / 36.).sin_cos();
                pos(k * r + 0.65, h, s * r + 0.62)
            };
            for i in 0..36 {
                self.placa(a(i, raio), a(i + 1, raio), a(i + 1, interno), a(i, interno), c);
            }
        };
        aro(5.75, 5.22, 12.06, COBRE);
        aro(5.23, 4.99, 12.09, BRONZE);
        aro(5., 3.7, 12.12, PEDRA);
        aro(3.72, 0., 12.18, SOMBRA);
        let frente = |x: f32, y: f32, d: f32| pos(x, y, 7.75 - y * 0.084 + d);
        let faixa = |x: f32, h: f32, d: f32| {
            [(-x, -h), (-x, h), (x, h), (x, -h)].map(|(x, y)| frente(x, 6.24 + y, d))
        };
        for (x, h, d, c) in [
            (6.26, 2.55, 0., SOMBRA),
            (6., 2.25, 0.10, COBRE),
            (5.75, 1.96, 0.19, BRONZE),
            (5.38, 1.64, 0.28, MARROM),
        ] {
            let [a, b, e, f] = faixa(x, h, d);
            self.placa(a, b, e, f, c);
        }
        self.joia(frente(0., 6.24, 0.63), 1.3, 1.14, OURO);
        for s in [-1., 1.] {
            for d in [-0.48, 0.48] {
                self.arco(
                    &[
                        frente(s * 1.3, 6.24, 0.58),
                        frente(s * 2.5, 6.24 + d, 0.58),
                        frente(s * 3.8, 6.24 + d, 0.58),
                    ],
                    0.18,
                    OURO,
                );
            }
            self.oval(frente(s * 4.7, 6.24, 0.5), V(0.38, 0.38, 0.44), OURO);
        }
        // Pequenos tufos de musgo nas juntas das lajes.
        for (x, y, s) in [
            (-9.5, 3.1, 1.4),
            (-8., 5.2, 1.),
            (-7.4, 2.8, 1.55),
            (-5.8, 3., 0.72),
            (8.8, 2.75, 1.4),
            (9.4, 1.6, 1.),
        ] {
            self.oval(pos(x, y, 7.7 - x.abs() * 0.052), V(s, s * 0.47, s * 0.8), LIMO);
        }
    }

    fn pernas(&mut self) {
        // A bota direita passa atrás da perna que sustenta a escultura.
        self.torno(
            &[
                (V(27., 39.4, 8.), 2.5),
                (V(30., 38., 7.), 2.8),
                (V(32., 37.5, 7.5), 2.),
                (V(32.5, 37.2, 7.5), 0.),
            ],
            &[VINHO],
        );
        self.torno(
            &[
                (V(30., 38.2, 7.), 2.),
                (V(31.5, 39.1, 7.6), 2.55),
                (V(32.7, 40.5, 8.), 1.72),
                (V(32.7, 41.85, 8.), 1.),
                (V(31.74, 42.7, 8.3), 0.14),
            ],
            &[RUBI],
        );
        let listas = [AZUL, MARINHO, PRATA, AZUL];
        self.torno(
            &[
                (V(21., 34., 17.), 1.9),
                (V(22., 37., 14.4), 4.8),
                (V(23.8, 39.4, 13.), 4.3),
                (V(26.5, 40.3, 10.4), 3.1),
                (V(29.5, 39.4, 9.), 2.03),
            ],
            &listas,
        );
        self.oval(V(29.7, 39.1, 9.2), V(1.05, 2.44, 2.46), COBRE);

        // Caneleira e bico virado para a direita sobre o plinto.
        self.oval(V(24.3, 53.5, 3.1), V(3.75, 1.6, 2.5), VINHO);
        self.torno(
            &[
                (V(23.3, 50.2, 5.), 2.8),
                (V(23.5, 52., 5.5), 3.1),
                (V(24.1, 53., 6.), 2.35),
                (V(26., 53.2, 6.), 1.72),
                (V(27.5, 52.75, 6.), 1.02),
                (V(28.65, 51.85, 6.), 0.1),
            ],
            &[RUBI],
        );
        self.oval(V(28.7, 51.65, 6.), V(0.72, 0.72, 0.72), OURO);
        self.torno(
            &[
                (V(19.1, 34., 17.), 1.9),
                (V(19.4, 36., 16.), 4.35),
                (V(19.8, 38.5, 15.), 4.68),
                (V(21.2, 41., 13.4), 3.94),
                (V(22.5, 43.5, 11.1), 2.83),
                (V(22.8, 47., 8.9), 2.44),
                (V(23.35, 49.85, 7.), 2.72),
                (V(23.65, 51.55, 6.2), 3.4),
                (V(23.8, 52.5, 6.), 0.),
            ],
            &listas,
        );
        self.joia(V(31.15, 39.6, 10.39), 0.87, 1.1, OURO);
        self.arco(
            &[
                V(20.78, 43.6, 12.),
                V(21.64, 44.1, 13.5),
                V(23.42, 44., 13.9),
                V(25., 43.1, 13.),
            ],
            0.37,
            COBRE,
        );
        self.arco(
            &[
                V(20.84, 51.55, 8.62),
                V(22.8, 52.51, 9.96),
                V(25., 52.4, 9.7),
                V(26.6, 51.7, 8.2),
            ],
            0.43,
            OURO,
        );
    }

    fn bracos(&mut self) {
        // Luva baixa, manga com forro de veludo e pingentes.
        self.oval(V(41.7, 23.8, 17.8), V(2.31, 1.75, 1.92), 192);
        for i in 0..4 {
            let k = i as f32;
            let x = 40.9 + k * 0.87;
            self.torno(
                &[
                    (V(x, 23.75, 17.9), 0.82),
                    (V(x + 0.35, 25.1, 18. - 0.2 * k), 0.66),
                    (V(x + 0.16, 27.55 - k * 0.38, 17.3), 0.12),
                ],
                &[192],
            );
        }
        self.arco(
            &[V(40.4, 24., 18.7), V(40.32, 25.3, 18.8), V(39.7, 26., 18.58)],
            0.64,
            192,
        );
        for (x, h) in [(34.3, 4.2), (36., 5.1), (38., 7.4), (39.3, 4.)] {
            self.torno(
                &[
                    (V(x, 24.25, 17.), 1.36),
                    (V(x - 0.65, 24. + h * 0.53, 16.), 0.86),
                    (V(x + 0.35, 24. + h, 17.), 0.1),
                ],
                &[BRONZE],
            );
            self.oval(V(x + 0.36, 24. + h, 17.), V(0.61, 0.56, 0.76), OURO);
        }
        self.torno(
            &[
                (V(25.8, 23.5, 18.), 3.75),
                (V(30., 23.84, 17.7), 2.55),
                (V(34., 24., 17.5), 1.98),
                (V(37.4, 23.74, 17.25), 2.38),
                (V(39.75, 23.4, 17.1), 2.91),
                (V(40., 23.4, 17.1), 0.),
            ],
            &[OURO],
        );
        self.oval(V(39.6, 23.43, 17.5), V(0.77, 2.73, 2.65), COBRE);
        self.arco(
            &[V(30., 25.6, 19.), V(34., 25.32, 19.03), V(39.7, 25.05, 19.62)],
            0.29,
            BRONZE,
        );
        self.joia(V(36.3, 23.77, 19.87), 1., 1.21, MARFIM);

        // Laço de correntes na outra mão e punho erguido.
        for (s, k) in [(4.4, 0.), (3.5, 1.5), (2.5, 2.7)] {
            let pts = [
                V(9.25, 13.1, 31.),
                V(5. + k, 13.7, 30.),
                V(2.3 + k, 16.9, 29.),
                V(2.5 + k, 19.6, 28.),
                V(4.2 + k, 21. + s * 0.15, 27.8),
                V(6. + k, 19.45, 27.6),
                V(7. + k, 16.3, 28.4),
                V(8.8, 14.1, 29.),
            ];
            self.arco(&pts, 0.38, COBRE);
            self.joia(pts[4], 0.69, 1.08, OURO);
        }
        self.torno(
            &[
                (V(17., 24., 19.), 3.66),
                (V(13.3, 22.83, 20.), 2.63),
                (V(10., 20.7, 23.), 2.32),
                (V(8.12, 18.1, 26.), 2.33),
                (V(8.9, 14.6, 28.3), 2.92),
                (V(9.1, 14., 29.), 0.),
            ],
            &[OURO],
        );
        self.joia(V(10.78, 20.38, 25.6), 0.99, 1.4, MARFIM);
        self.oval(V(8.7, 15., 28.75), V(2.8, 0.97, 2.48), COBRE);
        self.oval(V(9.45, 12.58, 29.83), V(2.46, 2.57, 2.22), 192);
        for i in 0..3 {
            let k = i as f32;
            self.oval(
                V(8.15 + k * 1.03, 11.68 - k * 0.28, 30.3),
                V(0.88, 1.23, 1.42),
                192,
            );
        }
        self.arco(
            &[V(11.2, 12.68, 31.17), V(10., 13.32, 31.94), V(8.61, 13.5, 31.9)],
            0.75,
            192,
        );

        for (a, b) in [
            (V(10.6, 10.27, 28.), V(17.55, 18.65, 19.)),
            (V(31.2, 12.65, 27.), V(25., 19.74, 19.)),
        ] {
            self.arco(&[a, b], 0.96, SOMBRA);
            self.oval(a, V(1.08, 1.25, 1.3), PRATA);
            for f in [0.18, 0.32, 0.46, 0.6] {
                let p = a.add(b.sub(a).mul(f));
                self.oval(p, V(1.12, 1.14, 1.11), PRATA);
            }
        }
    }

    fn casaca(&mut self) {
        self.torno(
            &[
                (V(21., 20., 23.), 3.),
                (V(21., 23., 21.), 7.72),
                (V(21., 26., 19.), 7.35),
                (V(21.55, 30., 16.), 5.62),
                (V(21.7, 33.8, 14.), 6.71),
                (V(21.7, 35.7, 13.8), 5.2),
            ],
            &[OURO],
        );
        self.oval(V(21.46, 30., 21.5), V(5.69, 4.22, 2.54), MARFIM);
        self.arco(
            &[
                V(15.44, 32.85, 19.),
                V(17., 34.15, 21.4),
                V(21.55, 35.31, 22.52),
                V(25.55, 34.14, 21.),
                V(27.8, 32.84, 18.),
            ],
            1.05,
            MARROM,
        );
        self.arco(
            &[
                V(15.44, 32.85, 20.),
                V(17., 34.15, 22.4),
                V(21.55, 35.31, 23.52),
                V(25.55, 34.14, 22.),
                V(27.8, 32.84, 19.),
            ],
            0.57,
            COBRE,
        );
        self.joia(V(21.56, 35.05, 24.4), 1.85, 1.38, OURO);
        self.joia(V(21.56, 35.05, 25.26), 0.91, 0.73, VINHO);
        for (s, x) in [(-1., 15.), (1., 28.)] {
            self.oval(V(x, 23.3, 19.5), V(2.1, 4.76, 3.55), SOMBRA);
            self.oval(V(x - s * 0.6, 23.3, 19.67), V(1.9, 4.38, 3.53), PRATA);
        }
        self.joia(V(21.1, 31.13, 24.06), 0.53, 0.81, COBRE);
        self.joia(V(21.24, 32.77, 23.58), 0.45, 0.6, COBRE);
        self.oval(V(21.4, 21., 23.97), V(6.0, 5.35, 3.8), MARINHO);
        self.arco(
            &[
                V(15.7, 20., 23.),
                V(15.9, 23.1, 25.),
                V(17.5, 26., 25.6),
                V(21., 27.5, 25.81),
                V(24.65, 26.43, 25.),
                V(26.7, 23.6, 24.),
                V(27., 20.22, 21.),
            ],
            1.86,
            OURO,
        );
        self.arco(
            &[
                V(15.88, 23.8, 26.42),
                V(17.7, 26.58, 26.82),
                V(21., 28.07, 27.66),
                V(24.8, 26.98, 26.63),
                V(26.97, 24., 25.55),
            ],
            0.32,
            COBRE,
        );
        self.joia(V(21., 27.6, 27.66), 1., 1.12, MARFIM);
    }

    fn mascara(&mut self) {
        self.oval(V(21., 18.75, 23.), V(7.7, 4.46, 4.2), VINHO);
        // Mechas escarlates sob a aba de prata.
        for s in [-1., 1.] {
            for (x, y, r) in [
                (4.3, 15.46, 2.1),
                (5.7, 17., 1.95),
                (6.15, 19.64, 1.65),
                (6.72, 21.54, 1.),
            ] {
                self.oval(V(21.27 + s * x, y, 24.), V(r, r * 1.13, r), RUBI);
            }
        }
        self.oval(V(20.96, 19.66, 26.), V(4.66, 4.82, 3.49), 192);
        // Maçãs do rosto, máscara bipartida, olhos e sorriso incrustado.
        for s in [-1., 1.] {
            self.oval(V(20.73 + s * 2.08, 19.31, 28.58), V(2.11, 2.44, 0.72), MARFIM);
            self.joia(
                V(20.73 + s * 2.09, 19.19, 29.32),
                1.02,
                2.22,
                if s > 0. { RUBI } else { TURQUESA },
            );
            self.torno(
                &[
                    (V(20.73 + s * 0.64, 19.56, 29.68), 0.06),
                    (V(20.73 + s * 1.91, 19.47, 29.8), 0.54),
                    (V(20.73 + s * 3.62, 18.72, 29.4), 0.08),
                ],
                &[MARINHO],
            );
            self.oval(V(20.65 + s * 1.97, 19.35, 30.22), V(0.27, 0.35, 0.2), OURO);
        }
        self.oval(V(20.64, 20.59, 29.54), V(0.7, 0.69, 0.85), 192);
        self.torno(
            &[
                (V(18., 21.55, 29.), 0.01),
                (V(19.3, 22.22, 29.25), 0.33),
                (V(20.7, 22.38, 29.36), 0.39),
                (V(22.12, 22.17, 29.1), 0.32),
                (V(23.78, 21.24, 28.9), 0.02),
            ],
            &[VINHO],
        );

        // Chapéu de losangos e guizo no extremo da curva.
        self.torno(
            &[
                (V(21.37, 15.33, 24.76), 4.54),
                (V(21.18, 12.45, 25.3), 4.19),
                (V(21., 9.4, 26.), 3.43),
                (V(21.3, 7., 27.), 2.52),
                (V(22.68, 5.27, 27.85), 1.83),
                (V(24.45, 4.64, 28.38), 1.14),
                (V(26.22, 5.85, 28.84), 0.2),
            ],
            &[RUBI],
        );
        for (x, y, z, r) in [
            (18.12, 11.5, 28.3, 1.31),
            (21.13, 13.13, 29.48, 1.78),
            (24.2, 11.55, 28.21, 1.23),
            (21., 8.65, 29.31, 1.35),
            (23.15, 5.5, 29.44, 0.78),
        ] {
            self.joia(V(x, y, z), r, 1.36 * r, MARINHO);
        }
        self.oval(V(26.51, 6.19, 29.), V(1.13, 1.24, 1.08), COBRE);
        self.oval(V(21.25, 15.66, 26.14), V(6.51, 1.84, 4.48), SOMBRA);
        self.oval(V(21.19, 15.02, 26.68), V(6.18, 1.65, 4.37), PRATA);
        self.arco(
            &[
                V(15.61, 15.4, 28.89),
                V(17.58, 16.22, 30.),
                V(21.08, 16.78, 30.68),
                V(24.59, 16.27, 30.68),
                V(27., 15.34, 28.23),
            ],
            0.35,
            COBRE,
        );
        self.joia(V(21., 15.9, 31.17), 1.29, 1.52, OURO);
        self.joia(V(21., 15.9, 31.85), 0.75, 0.91, TURQUESA);
    }
}

fn faces() -> &'static [Face] {
    static MALHA: OnceLock<Vec<Face>> = OnceLock::new();
    MALHA.get_or_init(|| {
        let mut obra = Obra::default();
        obra.pedestal();
        obra.pernas();
        obra.bracos();
        obra.casaca();
        obra.mascara();
        obra.0
    })
}

type Tons = [[u32; 6]; 256];

fn paleta(t: usize) -> &'static Tons {
    const ARTE: &[u8; 6532] = include_bytes!("../recursos/dados/estatua-kokatorimon.dat");
    static CORES: [OnceLock<Tons>; 6] = [const { OnceLock::new() }; 6];
    let tom = t % 3;
    let base = t - tom;
    CORES[t].get_or_init(|| {
        std::array::from_fn(|id| {
            let c = |n: usize| {
                let k = 4 + 2 * (256 * n + id);
                let b = u16::from_le_bytes([ARTE[k], ARTE[k + 1]]) as u32;
                let f = |s: u32| (((b >> s) & 31) * 255 + 15) / 31;
                (f(0) << 16) | (f(5) << 8) | f(10)
            };
            let metal = matches!(id as u8, OURO | COBRE | PRATA | BRONZE);
            // O filtro noturno do Passeio ainda será aplicado no quadro todo.
            let pigmento = if tom == 2 { lerp(c(t), c(base), 84) } else { c(t) };
            let luz = match tom {
                0 => 0xffefc9,
                1 => 0xffc796,
                _ => 0x94abd2,
            };
            let escuro = match id as u8 {
                OURO | COBRE | BRONZE => 0x621e16,
                VINHO | RUBI => 0x371329,
                _ => 0x11152e,
            };
            let realce = match id as u8 {
                RUBI | VINHO => 0xff412e,
                AZUL | TURQUESA => 0x55cae1,
                MARINHO => 0x36546d,
                MARFIM | 192 => 0xfffbec,
                _ => luz,
            };
            let cor = match id as u8 {
                RUBI | VINHO | MARFIM | 192 => lerp(pigmento, realce, if tom == 0 { 79 } else { 44 }),
                _ => pigmento,
            };
            [
                lerp(cor, escuro, 137),
                lerp(cor, escuro, 75),
                cor,
                lerp(cor, realce, if metal { 65 } else { 42 }),
                lerp(cor, realce, if metal { 120 } else { 89 }),
                lerp(cor, luz, if metal { 223 } else { 116 }),
            ]
        })
    })
}

fn camada(escala: f32, x: f32, y: f32, w: usize, h: usize, cores: &Tons) -> Vec<(f32, u32)> {
    let mut dst = vec![(f32::NEG_INFINITY, 0); w * h];
    for &Face(vertices, id) in faces() {
        let [a, b, c] = vertices;
        let [u, v, r] = vertices.map(|p| (p.p.0 * escala + x, p.p.1 * escala + y));
        let (bx, by) = (v.0 - u.0, v.1 - u.1);
        let (cx, cy) = (r.0 - u.0, r.1 - u.1);
        let det = bx * cy - by * cx;
        if det.abs() < 0.00001 {
            continue;
        }
        let cima = (u.1.min(v.1).min(r.1) as usize).min(h);
        let baixo = (u.1.max(v.1).max(r.1).ceil() as usize).min(h);
        let esq = (u.0.min(v.0).min(r.0) as usize).min(w);
        let dir = (u.0.max(v.0).max(r.0).ceil() as usize).min(w);
        let inv = 1. / det;
        for j in cima..baixo {
            let dy = j as f32 + 0.5 - u.1;
            for i in esq..dir {
                let dx = i as f32 + 0.5 - u.0;
                let b1 = (dx * cy - dy * cx) * inv;
                let c1 = (dy * bx - dx * by) * inv;
                let a1 = 1. - b1 - c1;
                if a1.min(b1).min(c1) < -0.00001 {
                    continue;
                }
                let z = a1 * a.p.2 + b1 * b.p.2 + c1 * c.p.2;
                let k = j * w + i;
                if z <= dst[k].0 {
                    continue;
                }
                let l = a1 * a.luz + b1 * b.luz + c1 * c.luz;
                let n = if l < -0.27 {
                    0
                } else if l < 0.12 {
                    1
                } else if l < 0.48 {
                    2
                } else if l < 0.81 {
                    3
                } else if l < 1.16 {
                    4
                } else {
                    5
                };
                dst[k] = (z, cores[id as usize][n]);
            }
        }
    }
    dst
}

struct Amostra {
    x: i32,
    y: i32,
    canais: [(f32, u32); 4],
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Vista {
    x: f32,
    y: f32,
    escala: f32,
    paleta: usize,
}

fn preparar(v: Vista) -> Vec<Amostra> {
    let zoom = v.escala;
    let (x, y) = (v.x, v.y);
    let largura = ((x + 48. * zoom).ceil() as usize).min(W);
    let altura = ((y + 72. * zoom).ceil() as usize).min(H);
    let (w, h) = (largura * 2 + 2, altura * 2 + 2);
    let buf = camada(zoom * 2., x * 2. + 1., y * 2. + 1., w, h, paleta(v.paleta));
    let mut amostras = Vec::with_capacity(largura * altura * 2 / 5);
    for j in 0..altura {
        for i in 0..largura {
            let a = j * 2 * w + 2 * i + w + 1;
            let mut canais = [(f32::NEG_INFINITY, 0); 4];
            let mut coberto = false;
            for (q, k) in [a, a + 1, a + w, a + w + 1].into_iter().enumerate() {
                let (prof, mut cor) = buf[k];
                if !prof.is_finite() {
                    continue;
                }
                let ylocal = (j as f32 + if q < 2 { 0.25 } else { 0.75 } - y) / zoom;
                let altura = (0.8 * (68. - ylocal) + 0.6 * prof).max(5.1);
                let viz = buf[k - 1].0.min(buf[k + 1].0).min(buf[k - w].0).min(buf[k + w].0);
                if !viz.is_finite() {
                    cor = lerp(cor, 0x100f24, 193);
                } else if prof - viz > 1.6 {
                    cor = lerp(cor, 0x180f22, 98);
                }
                canais[q] = (altura, cor);
                coberto = true;
            }
            if coberto {
                amostras.push(Amostra {
                    x: i as i32,
                    y: j as i32,
                    canais,
                });
            }
        }
    }
    amostras
}

/// A âncora é cam.tela((144.,376.)). Rasterizar a malha na resolução
/// da câmera. Reutilizar as quatro amostras por pixel só na translação
/// inteira. A profundidade do cenário é comparada em todos os quadros.
pub fn estatua_kokatorimon(t: &mut Tela, x: f32, y: f32, zoom: f32, variante: usize, hora: u32) {
    if !x.is_finite()
        || !y.is_finite()
        || !zoom.is_finite()
        || zoom <= 0.
        || x > W as f32 + 3. * zoom
        || x + 56. * zoom < 0.
        || y > H as f32
        || y + 78. * zoom < 0.
    {
        return;
    }
    let (cx, cy) = (x + 24. * zoom, y + 68. * zoom);
    let base = if (176..=179).contains(&variante) { 3 } else { 0 };
    let tom = match hora % 24 {
        6..=15 => 0,
        16..=18 => 1,
        _ => 2,
    };
    t.sombra(cx + 4. * zoom, cy, 22. * zoom, if tom == 2 { 48. } else { 81. });
    t.sombra(cx, cy, 13. * zoom, 102.);
    let inteiro = |p: f32| if zoom > 8. { p.floor().max(0.) } else { p.floor() };
    let (dx, dy) = (inteiro(x), inteiro(y));
    let atual = Vista {
        x: x - dx,
        y: y - dy,
        escala: zoom,
        paleta: base + tom,
    };
    thread_local! {
        static ULTIMA:std::cell::RefCell<(Vista,Vec<Amostra>)> = Default::default();
    }
    ULTIMA.with(|cache| {
        let mut entrada = cache.borrow_mut();
        if entrada.0 != atual {
            *entrada = (atual, preparar(atual));
        }
        for a in &entrada.1 {
            let i = (a.x + dx as i32) as usize;
            let j = (a.y + dy as i32) as usize;
            if i >= W || j >= H {
                continue;
            }
            let d = j * W + i;
            let mut n = 0;
            let mut z = 0f32;
            let mut pixels = [t.px[d]; 4];
            for (q, &(altura, cor)) in a.canais.iter().enumerate() {
                if altura >= t.z[d] && altura.is_finite() {
                    pixels[q] = cor;
                    z = z.max(altura);
                    n += 1;
                }
            }
            if n != 0 {
                let media =
                    |mask| ((pixels.iter().map(|p| p & mask).sum::<u32>() + 2 * (mask / 255)) >> 2) & mask;
                t.px[d] = media(0xff00ff) | media(0xff00);
                if n >= 2 {
                    t.z[d] = z;
                }
            }
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    const GRAMA: u32 = 0x78b15c;
    fn desenhar(t: &mut Tela, escala: f32, v: usize, h: u32, z: f32) {
        t.px.fill(GRAMA);
        t.z.fill(z);
        estatua_kokatorimon(t, 144., 376., escala, v, h);
    }

    #[test]
    fn estatua_3d_silhueta_e_relevo() {
        let mut t = Tela::nova();
        super::super::estatua_kokatorimon_referencia(&mut t, 144., 376., 1., 168, 9);
        let original = t.z.iter().map(|&z| z > 0.).collect::<Vec<_>>();
        assert_eq!(original.iter().filter(|&&a| a).count(), 1175);
        desenhar(&mut t, 1., 168, 9, 0.);
        let mut comum = 0;
        let mut uniao = 0;
        for (a, &z) in original.into_iter().zip(&t.z) {
            comum += usize::from(a && z > 0.);
            uniao += usize::from(a || z > 0.);
        }
        assert!(comum > 1050 && comum * 100 > uniao * 83, "{comum}/{uniao}");
        // Crista do chapéu, máscara, casaca e frente do pedestal.
        for (x, y, min, max) in [
            (22, 7, 60., 75.),
            (21, 19, 52., 60.),
            (21, 30, 40., 49.),
            (23, 61, 5., 10.),
        ] {
            let z = t.z[(376 + y) * W + 144 + x];
            assert!(z > min && z < max, "{x} {y} {z}");
        }
        // Largura fixa em tela não serve. A cobertura tem que aumentar
        // proporcionalmente à área projetada ao trocar a câmera.
        desenhar(&mut t, 4., 168, 9, 0.);
        let n = t.z.iter().filter(|&&z| z > 0.).count();
        assert!((17500..20000).contains(&n), "{n}");
        let mut alturas = std::collections::BTreeSet::new();
        for x in 144..144 + 48 * 4 {
            let z = t.z[(376 + 29 * 4) * W + x];
            if z > 0. {
                alturas.insert((z * 20.) as usize);
            }
        }
        assert!(alturas.len() >= 16, "falta volume na casaca");
    }

    #[test]
    fn estatua_3d_paletas_luz_e_sombra() {
        let mut t = Tela::nova();
        let mut recorte = |variante, hora| {
            desenhar(&mut t, 2.5, variante, hora, 0.);
            let n = t.z.iter().filter(|&&p| p > 0.).count();
            assert!(t.px.iter().filter(|&&p| p != GRAMA).count() > n);
            t.px[376 * W..(376 + 185) * W].to_vec()
        };
        let dia = recorte(168, 6);
        let tarde = recorte(168, 16);
        let noite = recorte(168, 19);
        assert!(dia == recorte(179, 15));
        assert!(tarde == recorte(179, 18));
        assert!(dia != tarde && dia != noite && tarde != noite);
        assert!(noite != recorte(179, 23));
        assert!(noite == recorte(175, 5));
        assert!(dia == recorte(171, 30));
    }

    #[test]
    fn estatua_3d_oclusao_e_recorte() {
        let mut t = Tela::nova();
        desenhar(&mut t, 2.5, 168, 9, 0.);
        let plena = t.z.iter().filter(|&&z| z > 0.).count();
        desenhar(&mut t, 2.5, 168, 9, 30.);
        let parcial = t.z.iter().filter(|&&z| z > 30.).count();
        assert!(parcial > 0 && parcial < plena);
        assert_eq!(t.px[(376 + 155) * W + 204], GRAMA);
        desenhar(&mut t, 2.5, 168, 9, 100.);
        assert!(t.px.iter().all(|&p| p == GRAMA));
        assert!(t.z.iter().all(|&z| z == 100.));
        t.z.fill(0.);
        for (x, y, z) in [
            (-2048., -1200., 3.),
            (0., 0., 0.),
            (0., f32::NAN, 2.),
            (0., 0., f32::INFINITY),
        ] {
            estatua_kokatorimon(&mut t, x, y, z, 179, 2);
        }
        assert!(t.px.iter().all(|&p| p == GRAMA));
        estatua_kokatorimon(&mut t, -20., -40., 2., 168, 17);
        assert!(t.z.iter().any(|&z| z > 0.));
    }
}
