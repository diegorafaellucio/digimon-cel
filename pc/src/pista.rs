// Curling da edição americana. Unidades de mundo do FRZL17, Z para cima na tela.
// Referência de leitura dos estados do KAR_REL.BIN (SHA-1 5da260cee3fe1aff875b8f1419c6f323232deff8):
// https://github.com/jype0/dw_decomp/blob/main/src/kar/kar.c
// Código independente, sem chamadas ao jogo ou ao renderizador.
use std::f64::consts::TAU;
use std::ops::{Add, Sub};
use std::sync::OnceLock;

// KAR_REL +738c (sorteio), +7398 (obstáculos), +7c18 (preferências), +7c38 (anéis).
// Executável +a4a08 (pesos) e +a4a44 (pontos).
const SORTEIO: [usize; 10] = [3, 2, 2, 1, 1, 1, 0, 0, 0, 0];
const MASSA: [i32; 4] = [30, 25, 35, 30];
const ALVOS: [(V, i32, i32); 4] = [
    (V(0, -1718), 145, 2),
    (V(0, -1718), 375, 1),
    (V(400, -2318), 205, -2),
    (V(-400, -2318), 205, 2),
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct V(i32, i32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl V {
    // SquareRoot0 usa só os 7 ou 8 bits superiores antes de extrair a raiz.
    fn norma(self) -> i32 {
        let n = (self.0 * self.0 + self.1 * self.1) as u32;
        if n == 0 {
            return 0;
        }
        let par = n.leading_zeros() & !1;
        let u = if par >= 24 {
            n << (par - 24)
        } else {
            n >> (24 - par)
        };
        let raiz = ((u as f64).sqrt() * 512.0) as u32;
        ((raiz << ((31 - par) / 2)) >> 12) as i32
    }
    fn ang(self) -> i32 {
        static ATAN: OnceLock<[i32; 1025]> = OnceLock::new();
        // Diferença entre atan arredondado e a tabela da edição USA (+8b960).
        // Um bit por inclinação. O erro de uma unidade é visível nos rebotes.
        const MAIS: [u64; 16] = [
            0x4048490921242484,
            0x8484809090121242,
            0x1090908484848484,
            0x1094842108484212,
            0x4214210a1084214a,
            0x8102810204081021,
            0x80540280500a0502,
            0x00000aa80015000a,
            0x0000005555555500,
            0x0500280054000aa8,
            0x081028140a0100a0,
            0x0840042040850814,
            0x8404210008421001,
            0x0400809010101080,
            0x0000248000480120,
            0x0920000000000000,
        ];
        let x = self.0.abs();
        let z = self.1.abs();
        if x == 0 && z == 0 {
            return 0;
        }
        let tab = ATAN.get_or_init(|| {
            std::array::from_fn(|i| {
                let d = (i as f64 / 1024.0).atan() * 4096.0 / TAU;
                d.round() as i32
                    + if i < 1024 {
                        ((MAIS[i / 64] >> (i % 64)) & 1) as i32
                    } else {
                        0
                    }
            })
        });
        let mut a = tab[(x.min(z) * 1024 / x.max(z)) as usize];
        if z >= x {
            a = 1024 - a
        }
        if self.0 < 0 {
            a = 2048 - a
        }
        if self.1 < 0 {
            -a
        } else {
            a
        }
    }
    fn polar(raio: i32, angulo: i32) -> Self {
        static SENOS: OnceLock<[i32; 4096]> = OnceLock::new();
        let s = SENOS.get_or_init(|| {
            std::array::from_fn(|i| (4096.0 * (i as f64 * TAU / 4096.0).sin()).round() as i32)
        });
        let a = (angulo & 4095) as usize;
        Self(raio * s[(a + 1024) & 4095] / 4096, raio * s[a] / 4096)
    }
    fn zona(self) -> usize {
        if self.1 >= -1380 {
            return 0;
        }
        ALVOS
            .iter()
            .position(|&(centro, raio, _)| (self - centro).norma() <= raio)
            .map_or(0, |i| i + 1)
    }
}

/// Tipos 0 normal, 1 leve, 2 pesada e 3 com garras. Estado -1 disponível,
/// -101 removida, 1 solta, 2 presa, 3 vibrando. Zona 1..4 vale +2,+1,-2,+2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pedra {
    pub tipo: usize,
    pub x: i32,
    pub z: i32,
    pub estado: i32,
    pub velocidade: i32,
    pub angulo: i32,
    pub zona: usize,
    anterior: V,
}
impl Pedra {
    fn pos(&self) -> V {
        V(self.x, self.z)
    }
    fn mover(&mut self, p: V) {
        self.x = p.0;
        self.z = p.1
    }
    fn andar(&mut self) {
        if self.estado <= 0 {
            return;
        }
        if self.estado == 1 {
            self.anterior = self.pos()
        }
        let d = self.velocidade / MASSA[self.tipo];
        self.velocidade = if d < 2 { 0 } else { self.velocidade * 98 / 100 };
        if self.estado == 3 {
            if self.velocidade > 0 {
                self.angulo = (self.angulo + 2048) & 4095;
                self.mover(self.anterior + V::polar(d / 10, self.angulo));
                if d < 10 {
                    self.velocidade = 0
                }
            } else {
                self.estado = 2;
            }
        } else {
            self.mover(self.pos() + V::polar(d, self.angulo));
            if d == 0 && self.tipo == 3 {
                self.estado = 2
            }
        }
        if self.velocidade > 0 {
            self.parede()
        }
    }
    fn parede(&mut self) {
        if self.z >= 1125 {
            if self.anterior.1 < 1125 {
                self.z = 2250 - self.z;
                self.angulo = -self.angulo;
            }
        } else if self.z >= -2000 {
            if self.x.abs() >= 725 {
                self.angulo = if self.x < 0 { 2048 } else { 6144 } - self.angulo;
                self.x = self.x.signum() * 1450 - self.x;
            }
        } else {
            let s = if self.x < 426 { 1 } else { -1 };
            if self.z + s * 2 * self.x <= -3525 {
                let lado = |v: V| v.1 + 3525 + 2 * s * v.0;
                let fim = self.pos();
                let volta = (self.angulo + 2048) & 4095;
                // Recua até o contato. Se um choque empurrou a peça já
                // tangente ao muro, não se pode retroceder indefinidamente.
                let ponto = (1..=320)
                    .map(|d| fim + V::polar(d, volta))
                    .find(|&p| lado(p) > 0)
                    .unwrap_or_else(|| V(fim.0 + s * ((2 - lado(fim)) / 2), fim.1));
                self.angulo = 2 * V(2 * s, 1).ang() - volta;
                let resto = (fim - self.anterior).norma() - (ponto - self.anterior).norma();
                self.mover(ponto + V::polar(resto, self.angulo));
            } else if self.z <= -2525 {
                self.z = -5050 - self.z;
                self.angulo = -self.angulo
            }
        }
    }

    // Impulso depende da abertura angular, deslocamento da penetração
    // restante no décimo de quadro em que houve o contato.
    fn impacto(&self, de: V, para: V) -> (i32, V) {
        let rumo = (para - de).ang() & 4095;
        let dif = ((self.angulo & 4095) - rumo).abs();
        let parte = 1024 - dif.min(4096 - dif);
        if parte <= 0 {
            return (0, V::default());
        }
        let d = (1024 - dif % 1024) * (self.pos() - de).norma() / 1024;
        let mut v = V::polar(d.max(1), rumo);
        if v == V::default() {
            v = V::polar(2, rumo)
        }
        (self.velocidade * parte / 1024, v)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Jogada {
    pub indice: usize,
    pub angulo: i32,
    pub forca: i32,
}

#[derive(Clone, Debug)]
pub struct Pista {
    pub pedras: [[Pedra; 5]; 3],
    pub vez: usize,
    pub placar: [i32; 2],
    pub usadas: [usize; 2],
    pub movendo: bool,
    metal: bool,
    sorte: u32,
    escolhida: usize,
    ultima: Pedra,
    plano: Option<Jogada>,
}
impl Pista {
    fn dado(&mut self, n: u32) -> i32 {
        self.sorte = self.sorte.wrapping_mul(1103515245).wrapping_add(12345);
        (((self.sorte >> 16) & 32767) % n) as i32
    }

    pub fn nova(semente: u32, metal: bool) -> Self {
        let mut p = Self {
            pedras: [[Pedra::default(); 5]; 3],
            vez: 0,
            placar: [0, 0],
            usadas: [0, 0],
            movendo: false,
            metal,
            sorte: semente,
            escolhida: 0,
            ultima: Pedra::default(),
            plano: None,
        };
        let n = p.dado(3) as usize;
        for lado in 0..3 {
            p.dado(1); // Uma chamada de preparação para cada fileira.
            for i in 0..5 {
                let tipo = SORTEIO[p.dado(10) as usize];
                let (estado, anterior) = if lado < 2 {
                    (-1, V(if lado == 0 { -700 } else { 700 }, 0))
                } else if i < n {
                    (
                        if tipo == 3 { 2 } else { 1 },
                        V(705 - 235 * 2 * i as i32 - p.dado(319), -1000 - p.dado(1000)),
                    )
                } else {
                    (-101, V(0, 0))
                };
                p.pedras[lado][i] = Pedra {
                    tipo,
                    estado,
                    x: anterior.0,
                    z: anterior.1,
                    anterior,
                    ..Pedra::default()
                };
            }
        }
        p
    }

    /// A explicação usa uma única jogada do treinador. A partida valendo
    /// começa com um novo sorteio, sem herdar pedras ou pontos da amostra.
    pub fn demonstracao(semente: u32, metal: bool) -> (Self, Jogada) {
        let mut p = Self::nova(semente, metal);
        for fila in &mut p.pedras {
            for (i, pedra) in fila.iter_mut().enumerate() {
                pedra.tipo = i.min(3);
                if pedra.estado > 0 {
                    pedra.estado = if pedra.tipo == 3 { 2 } else { 1 }
                }
            }
        }
        let lance = Jogada {
            indice: p.dado(5) as usize,
            angulo: V(400, -3100).ang(),
            forca: 2000,
        };
        (p, lance)
    }

    /// Centro da pedra em coordenadas da pista. O rival 57 a segura no
    /// chão, os demais a carregam na mão. Os deslocamentos vêm das juntas
    /// 9 (treinador, clipe 37) e 4 (ATC 149, clipe 32) no quarto quadro MMD.
    /// Aproximação em unidades inteiras, sem depender da pose do renderizador.
    pub fn origem(&self, lado: usize, angulo: i32) -> (i32, i32) {
        if lado == 1 && !self.metal {
            return (320, 1400);
        }
        let (base, lateral, frente) = if lado == 0 {
            (-400, -50, 61)
        } else {
            (400, -97, 6)
        };
        let V(x, z) =
            V(base, 1400) + V::polar(lateral, (angulo & 4095) + 1024) + V::polar(frente, angulo);
        (x, z)
    }
    pub fn lancar(&mut self, indice: usize, angulo: i32, forca: i32) -> bool {
        if self.movendo
            || indice >= 5
            || self.pedras[self.vez][indice].estado != -1
            || !(100..=2900).contains(&forca)
        {
            return false;
        }
        let (x, z) = self.origem(self.vez, angulo);
        let p = &mut self.pedras[self.vez][indice];
        p.mover(V(x, z));
        p.anterior = V(x, z);
        p.velocidade = 600 + forca;
        p.angulo = angulo % 4096;
        p.estado = 1;
        self.escolhida = indice;
        self.movendo = true;
        self.plano = None;
        true
    }
    pub fn resultado(&self) -> Option<u8> {
        if self.usadas != [5, 5] || self.movendo {
            return None;
        }
        let [a, b] = self.placar;
        Some(if a <= b {
            0
        } else if a >= 10 {
            2
        } else {
            1
        })
    }
    fn contar(&mut self) {
        for lado in 0..2 {
            self.placar[lado] = 0;
            for p in &mut self.pedras[lado] {
                p.zona = if p.estado > 0 { p.pos().zona() } else { 0 };
                if p.zona != 0 {
                    self.placar[lado] += ALVOS[p.zona - 1].2;
                }
            }
        }
        if self.vez == 0 {
            self.ultima = self.pedras[0][self.escolhida]
        }
        self.usadas[self.vez] += 1;
        self.vez = if self.usadas[0] == self.usadas[1] {
            usize::from(self.usadas[0] == 5 || self.placar[0] >= self.placar[1])
        } else {
            usize::from(self.usadas[0] > self.usadas[1])
        };
    }
    /// Um quadro de física a 30 Hz. True só no quadro em que a jogada acaba.
    pub fn passo(&mut self) -> bool {
        if !self.movendo {
            return false;
        }
        for p in self.pedras.iter_mut().flatten() {
            p.andar()
        }
        self.colisoes();
        self.movendo = false;
        for p in self.pedras.iter_mut().flatten().filter(|p| p.estado > 0) {
            if p.velocidade > 0 {
                self.movendo = true
            } else if p.z >= 190 {
                p.estado = -101
            } else {
                // Salvaguarda da versão PC. Um contato simultâneo pode empurrar
                // uma pedra já sem impulso para fora. O teste de parede do
                // disco só atua em movimento. Ao parar, mantenha-a no gelo.
                p.z = p.z.max(-2525);
                let margem = 725.min((3525 + p.z) / 2);
                p.x = p.x.clamp(-margem, margem);
                if p.tipo == 3 {
                    p.estado = 2;
                    p.anterior = p.pos();
                }
            }
        }
        if !self.movendo {
            self.contar();
        }
        !self.movendo
    }

    fn colisoes(&mut self) {
        let ps = self.pedras.as_flattened_mut();
        let mut antes = [V(0, 0); 15];
        for t in 0..=10 {
            let atual: [V; 15] = std::array::from_fn(|k| {
                let p = &ps[k];
                let V(x, z) = p.anterior;
                V((x * (10 - t) + p.x * t) / 10, (z * (10 - t) + p.z * t) / 10)
            });
            if t == 0 {
                antes = atual
            }
            for a in 0..14 {
                if ps[a].estado <= 0 {
                    continue;
                }
                for b in a + 1..15 {
                    if ps[b].estado <= 0 || (atual[a] - atual[b]).norma() >= 150 {
                        continue;
                    }
                    let (esq, dir) = ps.split_at_mut(b);
                    let (x, y) = (&mut esq[a], &mut dir[0]);
                    if y.estado >= 2 {
                        fixa(y, x, antes[b], antes[a])
                    } else if x.estado >= 2 {
                        fixa(x, y, antes[a], antes[b])
                    } else if y.velocidade == 0 {
                        repouso(y, x, antes[b], antes[a])
                    } else if x.velocidade == 0 {
                        repouso(x, y, antes[a], antes[b])
                    } else {
                        duas(x, y, antes[a], antes[b])
                    }
                }
            }
            antes = atual;
        }
    }

    // A IA mede o corredor amostrando posições inteiras, em passos de
    // 30 (Penguinmon) ou 10 (MetalMamemon). A própria peça-alvo pode obstruí-lo.
    fn base(&self) -> V {
        if self.metal {
            // A IA calcula o corredor ANTES do arremesso, em repouso.
            V(321, 1414)
        } else {
            V(400, 1400)
        }
    }
    fn livre(&self, alvo: V) -> Option<i32> {
        let mut p = self.base();
        let a = (alvo - p).ang();
        let d = V::polar(if self.metal { 10 } else { 30 }, a);
        if d.1 >= 0 {
            return None;
        }
        while p.1 > alvo.1 {
            p = p + d;
            for pedra in self.pedras.iter().flatten() {
                if pedra.estado > 0 && (p - pedra.pos()).norma() < 151 {
                    if self.metal && (pedra.pos() - alvo).ang() == a {
                        return Some(a);
                    }
                    return None;
                }
            }
        }
        Some(a)
    }
    fn tiro(&self, alvo: V, angulo: i32, precisao: bool, forte: bool) -> Jogada {
        let ordem = if precisao { [3, 2, 0, 1] } else { [1, 0, 2, 3] };
        let indice = ordem
            .iter()
            .find_map(|&t| {
                self.pedras[1]
                    .iter()
                    .position(|p| p.tipo == t && p.estado == -1)
            })
            .unwrap();
        let m = MASSA[self.pedras[1][indice].tipo];
        let dist = (alvo - V(400, 1400)).norma();
        let mut total = 0;
        let mut f = m * 100;
        while total < dist {
            total += f / 100 / m;
            f = f * 100 / 98;
        }
        let potencia = f / 100 - if self.metal { 500 } else { 600 };
        let forca = if forte {
            2400
        } else {
            ((potencia + 99) / 100 * 100).clamp(100, 2900)
        };
        Jogada {
            indice,
            angulo,
            forca,
        }
    }
    fn pinguim(&mut self) -> Jogada {
        let centro = V(0, -1700);
        if let Some(a) = self.livre(centro) {
            return self.tiro(centro, a, true, false);
        }
        for (lado, zona) in [(1, 4), (0, 2)] {
            if lado == 1 && self.placar[0] <= self.placar[1] {
                continue;
            }
            if let Some(p) = self.pedras[lado]
                .iter()
                .find(|s| s.estado < 2 && s.zona == zona)
            {
                if let Some(a) = self.livre(p.pos()) {
                    return self.tiro(p.pos(), a, false, false);
                }
            }
        }
        let fundo = V(0, -2400);
        if let Some(a) = self.livre(V(-400, -2400)) {
            return self.tiro(fundo, a, true, false);
        }
        let mut candidatos = [centro; 5];
        let mut n = 0;
        if self.ultima.estado > 0 {
            for p in self.pedras[0].iter().filter(|p| p.estado == 1) {
                candidatos[n] = p.pos();
                n += 1;
            }
        }
        let alvo = if n > 0 {
            candidatos[self.dado(n as u32) as usize]
        } else {
            centro
        };
        self.tiro(fundo, (alvo - self.base()).ang(), false, true)
    }
    fn metal(&mut self) -> Jogada {
        let base = self.base();
        let centro = V(0, -1700);
        let canto = V(-400, -2300);
        let ultima = self.ultima;
        if self.usadas[1] == 0 {
            for alvo in [canto, centro] {
                if let Some(a) = self.livre(alvo) {
                    return self.tiro(alvo, a, true, false);
                }
            }
        } else {
            if self.pedras[1].iter().any(|p| p.estado == -1 && p.tipo == 3) {
                if let Some(a) = self.livre(centro) {
                    return self.tiro(centro, a, true, false);
                }
            }
            if ultima.tipo != 3 {
                if matches!(ultima.zona, 0 | 3) {
                    return self.tiro(canto, (canto - base).ang(), true, false);
                }
                if ultima.estado >= 0 {
                    if self.dado(2) != 0 {
                        if let Some(a) = self.livre(canto) {
                            return self.tiro(canto, a, true, false);
                        }
                        return self.tiro(ultima.pos(), (ultima.pos() - base).ang(), false, false);
                    }
                    let menos = V(400, -2300);
                    let V(x, z) = ultima.pos() + V::polar(150, (ultima.pos() - menos).ang());
                    return self.tiro(menos, (V(-1450 - x, z) - base).ang(), false, true);
                }
            }
        }
        let ajuste = self.dado(100) * if self.usadas[1] % 2 == 1 { 1 } else { -1 };
        self.tiro(centro, (centro - base).ang() + ajuste, false, false)
    }
    /// Consulta repetida durante a animação preserva o sorteio.
    pub fn ia(&mut self) -> Option<Jogada> {
        if self.vez != 1 || self.movendo || self.usadas[1] >= 5 {
            return None;
        }
        if self.plano.is_none() {
            self.plano = Some(if self.metal {
                self.metal()
            } else {
                self.pinguim()
            });
        }
        self.plano
    }
}

// Separação até obter folga de uma unidade. Os limites evitam travamento
// em contatos simultâneos de peças espremidas no mesmo canto.
fn separar(a: &mut Pedra, b: &mut Pedra, ang: i32, ambas: bool, inicio: i32) {
    let p = a.pos();
    let q = b.pos();
    for d in inicio..=inicio + 320 {
        let v = V::polar(d, ang);
        a.mover(p + v);
        if ambas {
            b.mover(q - v)
        }
        if (a.pos() - b.pos()).norma() >= 151 {
            break;
        }
    }
}
fn fixa(p: &mut Pedra, m: &mut Pedra, a: V, b: V) {
    let volta = (m.anterior - m.pos()).ang() & 4095;
    let normal = (b - a).ang() & 4095;
    let saida = (2 * normal - volta) & 4095;
    let proporcao = 1024 - (normal - volta).abs() % 1024;
    let d = (m.pos() - b).norma() * proporcao / 1024;
    m.mover(b);
    separar(m, p, saida, false, d);
    p.velocidade = (m.velocidade / 2) * proporcao / 1024;
    m.velocidade -= p.velocidade;
    p.angulo = (m.anterior - b).ang();
    m.angulo = saida;
    p.estado = 3;
    m.anterior = b;
}
fn repouso(p: &mut Pedra, m: &mut Pedra, a: V, b: V) {
    if m.velocidade == 0 {
        p.mover(a);
        m.mover(b);
        return;
    }
    let (f, v) = m.impacto(b, a);
    p.mover(p.pos() + v);
    m.mover(m.pos() - v);
    if (p.pos() - m.pos()).norma() < 151 {
        if v == V(0, 0) {
            separar(m, p, (m.pos() - p.pos()).ang(), false, 0)
        } else {
            separar(p, m, v.ang(), true, 0)
        }
    }
    p.anterior = a;
    m.anterior = b;
    p.velocidade = f;
    m.velocidade -= f;
    p.angulo = (p.pos() - a).ang() & 4095;
    m.angulo = (m.pos() - b).ang() & 4095;
}
fn duas(x: &mut Pedra, y: &mut Pedra, a: V, b: V) {
    let (fx, vx) = x.impacto(a, b);
    let (fy, vy) = y.impacto(b, a);
    let v = vx - vy;
    if v == V(0, 0) {
        if y.velocidade / MASSA[x.tipo] < 5 || x.velocidade / MASSA[y.tipo] < 5 {
            y.velocidade = 0;
            y.mover(y.anterior);
            x.mover(x.anterior);
        } else {
            y.mover(b);
            x.mover(a)
        }
        return;
    }
    x.mover(x.pos() - v);
    y.mover(y.pos() + v);
    x.velocidade += fy - fx;
    y.velocidade += fx - fy;
    if (x.pos() - y.pos()).norma() < 151 {
        if x.velocidade > y.velocidade {
            separar(x, y, v.ang(), false, 0)
        } else {
            separar(y, x, v.ang(), false, 0)
        }
    }
    x.anterior = a;
    y.anterior = b;
    x.angulo = (x.pos() - a).ang();
    y.angulo = (y.pos() - b).ang();
}

#[cfg(test)]
mod testes_pista {
    use super::*;

    fn terminar(p: &mut Pista) -> usize {
        for n in 1..=250 {
            if p.passo() {
                assert!(!p.movendo);
                assert!(!p.passo());
                return n;
            }
        }
        panic!("lance não parou: {p:?}")
    }

    #[test]
    fn sorteio_por_fileira_e_demo_separada() {
        let p = Pista::nova(1, false);
        assert_eq!(p.pedras[0].map(|s| s.tipo), [1, 1, 2, 0, 3]);
        assert_eq!(p.pedras[1].map(|s| s.tipo), [2, 0, 0, 0, 1]);
        assert_eq!(p.pedras[2][0].pos(), V(388, -1089));
        assert_eq!(p.pedras[2][1].pos(), V(-20, -1566));
        assert_eq!(p.pedras[2][2].estado, -101);
        let (mut d, l) = Pista::demonstracao(1, false);
        assert_eq!(l.forca, 2000);
        assert_eq!(l.angulo, V(400, -3100).ang());
        assert_eq!(d.pedras[1].map(|s| s.tipo), [0, 1, 2, 3, 3]);
        assert!(d.lancar(l.indice, l.angulo, l.forca));
        terminar(&mut d);
        assert_eq!(d.resultado(), None);
        assert_eq!(p.usadas, [0, 0]);
    }

    #[test]
    fn aneis_limites_e_eliminacao() {
        assert_eq!(V(0, -1380).zona(), 0);
        assert_eq!(V(0, -1381).zona(), 2);
        assert_eq!(V(145, -1718).zona(), 1);
        // A raiz aproximada do PS1 arredonda 146² para 145 na borda.
        assert_eq!(V(146, -1718).zona(), 1);
        assert_eq!(V(147, -1718).zona(), 2);
        assert_eq!(V(375, -1718).zona(), 2);
        assert_eq!(V(380, -1718).zona(), 0);
        assert_eq!(V(400, -2318).zona(), 3);
        assert_eq!(V(-400, -2318).zona(), 4);
        let mut p = Pista::nova(0, false);
        p.pedras[0][0] = Pedra {
            estado: 1,
            z: 190,
            ..Pedra::default()
        };
        p.pedras[0][1] = Pedra {
            estado: 1,
            z: 189,
            x: 300,
            ..Pedra::default()
        };
        p.movendo = true;
        assert!(p.passo());
        assert_eq!(p.pedras[0][0].estado, -101);
        assert_eq!(p.pedras[0][1].estado, 1);
    }

    #[test]
    fn primeiro_lance_e_recalculo_quando_peca_sai_do_alvo() {
        let mut p = Pista::nova(0, false);
        assert_eq!(p.ia(), None);
        assert!(!p.lancar(5, -925, 1500));
        assert!(!p.lancar(0, -925, 3000));
        assert!(p.lancar(0, -925, 1500));
        assert!(!p.lancar(1, -925, 1500));
        assert_eq!(terminar(&mut p), 162);
        assert_eq!(p.pedras[0][0].pos(), V(-35, -1705));
        assert_eq!(p.placar, [2, 0]);
        assert_eq!(p.vez, 1);
        p.pedras[0][0].mover(V(0, -1100));
        p.pedras[1][0] = Pedra {
            estado: 1,
            z: -2318,
            x: -400,
            ..Pedra::default()
        };
        p.pedras[2][0] = Pedra {
            estado: 1,
            z: -1718,
            ..Pedra::default()
        };
        p.contar();
        assert_eq!(p.placar, [0, 2]);
        assert_eq!(p.vez, 0);
        assert!(!p.lancar(0, -925, 1500));
    }

    #[test]
    fn massas_atrito_e_garras() {
        for (tipo, d) in [70, 84, 60, 70].into_iter().enumerate() {
            let mut p = Pedra {
                tipo,
                estado: 1,
                velocidade: 2100,
                angulo: -1024,
                ..Pedra::default()
            };
            p.andar();
            assert_eq!((p.velocidade, p.z), (2058, -d));
        }
        let mut presa = Pedra {
            tipo: 3,
            estado: 1,
            ..Pedra::default()
        };
        presa.andar();
        assert_eq!(presa.estado, 2);
        let mut m = Pedra {
            estado: 1,
            anterior: V(200, 0),
            x: 100,
            velocidade: 1800,
            angulo: 2048,
            ..Pedra::default()
        };
        fixa(&mut presa, &mut m, V(0, 0), V(150, 0));
        assert_eq!((presa.estado, m.angulo, m.velocidade), (3, 0, 900));
        for _ in 0..100 {
            presa.andar()
        }
        assert_eq!(presa.estado, 2);
        assert_eq!(presa.pos(), V(0, 0));
    }

    #[test]
    fn impacto_central_transfere_impulso_e_parede_reflete() {
        let mut p = Pedra {
            estado: 1,
            ..Pedra::default()
        };
        let mut m = Pedra {
            estado: 1,
            x: -120,
            velocidade: 900,
            ..Pedra::default()
        };
        repouso(&mut p, &mut m, V(0, 0), V(-150, 0));
        assert_eq!((p.velocidade, m.velocidade), (900, 0));
        assert!((m.pos() - p.pos()).norma() >= 150);
        p.x = 720;
        p.andar();
        assert_eq!((p.x, p.angulo & 4095), (700, 2048));
        p.angulo = -1024;
        p.x = 0;
        p.z = -2520;
        p.andar();
        assert_eq!((p.z, p.angulo), (-2501, 1024));
        p.x = -640;
        p.z = -2220;
        p.angulo = -1024;
        p.andar();
        assert!(p.z + 2 * p.x >= -3525);
    }

    #[test]
    fn ia_preferencia_e_planejamento_estavel() {
        for (metal, a, f) in [(false, -1108, 1500), (true, -1149, 2000)] {
            let mut p = Pista::nova(0, metal);
            p.vez = 1;
            let l = p.ia().unwrap();
            assert_eq!(p.ia(), Some(l));
            assert_eq!((l.indice, l.angulo, l.forca), (1, a, f));
            assert!(p.lancar(l.indice, l.angulo, l.forca));
            assert_eq!(p.ia(), None);
            terminar(&mut p);
            assert_eq!(p.placar, [0, 2]);
            assert_eq!(p.pedras[1][1].estado, 2);
        }
    }

    #[test]
    fn empate_e_placar_perfeito() {
        let mut p = Pista::nova(0, false);
        p.vez = 1;
        p.usadas = [1, 0];
        p.contar();
        assert_eq!(p.vez, 1);
        p.usadas = [5, 5];
        for (placar, resultado) in [
            ([10, 10], 0),
            ([10, 9], 2),
            ([3, 1], 1),
            ([-1, -2], 1),
            ([0, 0], 0),
        ] {
            p.placar = placar;
            assert_eq!(p.resultado(), Some(resultado));
        }
    }

    #[test]
    fn medalha_em_cinco_lances_sem_intervir_na_ia() {
        // Semente de campanha 92821 após o sorteio da primeira partida.
        // Cada par representa quadros de direção à direita e quadros de força.
        let mut p = Pista::nova(2_267_569_084, false);
        let roteiro = [(3, 19), (4, 15), (12, 12), (7, 22), (12, 15)];
        while p.resultado().is_none() {
            let lance = if p.vez == 0 {
                let i = p.usadas[0];
                let (d, f) = roteiro[i];
                Jogada {
                    indice: i,
                    angulo: -1024 + d * (d + 1) / 2,
                    forca: 100 * f,
                }
            } else {
                p.ia().unwrap()
            };
            assert!(p.lancar(lance.indice, lance.angulo, lance.forca));
            terminar(&mut p);
        }
        assert_eq!(p.placar, [10, -1]);
        assert_eq!(p.resultado(), Some(2));
    }

    #[test]
    fn partidas_completas_sem_escape_nos_cantos() {
        for metal in [false, true] {
            for seed in [0, 1, 2, 5, 13, 568, 691, 743] {
                let mut p = Pista::nova(seed, metal);
                let mut s = seed;
                for turno in 0..10 {
                    let lance = if p.vez == 0 {
                        let i = p.pedras[0].iter().position(|x| x.estado == -1).unwrap();
                        s = s.wrapping_mul(1103515245).wrapping_add(12345);
                        let (a, f) = if seed % 2 == 0 {
                            (-925, [1500, 1200, 1800, 1500][p.pedras[0][i].tipo])
                        } else {
                            (
                                -1460 + (s % 1050) as i32,
                                100 + (s / 1050 % 29) as i32 * 100,
                            )
                        };
                        Jogada {
                            indice: i,
                            angulo: a,
                            forca: f,
                        }
                    } else {
                        p.ia().unwrap()
                    };
                    assert!(p.lancar(lance.indice, lance.angulo, lance.forca));
                    terminar(&mut p);
                    for v in p.pedras.iter().flatten().filter(|r| r.estado > 0) {
                        assert!(v.x.abs() <= 725 && v.z >= -2525 && v.z - 2 * v.x.abs() >= -3525);
                    }
                    assert_eq!(p.usadas.iter().sum::<usize>(), turno + 1);
                    assert_eq!(p.resultado().is_some(), turno == 9);
                }
                assert_eq!(p.usadas, [5, 5]);
                assert_eq!(p.ia(), None);
            }
        }
    }
}
