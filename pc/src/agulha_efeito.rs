//! Ice Needle, EFE 275. O desenho recebe centros XYZ já projetados.
//! Não determina contatos nem consome a sorte da batalha.
use super::*;

const S: f32 = 3. * 0.145;
const ANG: f32 = 2. * PI / 4096.;
// TMD 0 a partir de +948. Três seções pentagonais e as duas pontas.
// Vértices relativos ao centro, eixo de ataque local em Z negativo.
#[rustfmt::skip]
const V: [(i16,i16,i16);17] = [
    (1,-1,173), (5,30,57), (-19,8,78), (-14,-20,64), (14,-22,88),
    (27,20,74), (-2,38,-2), (-30,14,-18), (-18,-28,-1), (18,-35,6),
    (30,12,-1), (6,17,-59), (-25,4,-83), (-13,-26,-74), (16,-18,-51),
    (23,12,-67), (1,-1,-175),
];
// Quatro quadriláteros em pares de triângulos. O último valor é o
// índice médio de luminosidade no recorte U32..63 de cada face.
#[rustfmt::skip]
const F: [(usize,usize,usize,u8);30] = [
    (7,6,1,5), (1,2,7,6), (10,5,1,5), (10,1,6,2), (11,6,7,4),
    (11,7,12,5), (13,12,7,5), (7,8,13,5), (8,9,14,5), (13,8,14,5),
    (11,15,10,5), (10,6,11,4), (0,2,1,5), (0,3,2,6), (0,4,3,5),
    (0,5,4,6), (0,1,5,5), (2,3,7,5), (7,3,8,6), (3,4,8,5),
    (8,4,9,6), (4,5,9,6), (9,5,10,5), (9,10,14,6), (14,10,15,4),
    (16,11,12,5), (16,12,13,6), (16,13,14,5), (16,14,15,5), (16,15,11,6),
];

/// Mesmo gerador e faixa do disco, com uma semente privada. Refazer um
/// quadro, desenhar fora da vista ou interromper a técnica não muda a luta.
fn amostra(s: &mut u32) -> i32 {
    *s = s.wrapping_mul(1103515245).wrapping_add(12345);
    ((*s >> 16) & 32767) as i32
}

/// Deslocamentos XYZ de cada par de luzes em relação ao centro da
/// agulha DEPOIS do avanço. Passo começa em 1 na emissão (q13).
pub(super) fn desvios(passo: i32) -> [[i32; 3]; 2] {
    if !(1..=20).contains(&passo) {
        return [[0; 3]; 2];
    }
    let mut s = 0xecbf_d2ff; // 23base+ imediatamente após q12.
    for _ in 1..passo {
        for _ in 0..6 {
            amostra(&mut s);
        }
    }
    std::array::from_fn(|_| std::array::from_fn(|_| amostra(&mut s) % 120 - 60))
}

/// TIM 0, luz redonda e aditiva. Recorte U0, CLUT 0, largura 20.
/// A cópia permanece imóvel mesmo nos seis ciclos após o contato.
pub(super) fn floco(t: &mut Tela, p: P, idade: i32) {
    if !(1..=7).contains(&idade) {
        return;
    }
    let a = [0., 128., 116., 103., 91., 78., 66., 53.][idade as usize] / 128.;
    let r = 10. * S;
    brilho(t, p, r * 1.7, r * 1.7, 0x87dbff, 111. * a, false);
    brilho(t, p, r, r, 0xe3ffff, 238. * a, false);
    brilho(t, p, 1.65, 1.65, 0xffffff, 243. * a, true);
}

// Rotação XYZ conforme RotMatrix. O eixo Y cresce para baixo.
fn projetar([rx, ry, rz]: [i32; 3]) -> impl Fn(f32, f32, f32) -> (f32, f32, f32) {
    let trig = |a: i32| ((a & 4095) as f32 * ANG).sin_cos();
    let (sx, cx) = trig(rx);
    let (sy, cy) = trig(ry);
    let (sz, cz) = trig(rz);
    move |x, y, z| {
        let (x, y) = (cz * x - sz * y, sz * x + cz * y);
        let (x, z) = (cy * x + sy * z, cy * z - sy * x);
        let (y, z) = (cx * y - sx * z, sx * y + cx * z);
        (x * S, (0.8 * y + 0.6 * z) * S, (0.8 * z - 0.6 * y) * S)
    }
}

// Preenchimento de cada faceta, incluindo a cobertura fracionária nas bordas.
fn face(t: &mut Tela, a: P, b: P, c: P, cor: u32, alfa: f32) {
    let alto = a.1.min(b.1).min(c.1).floor().max(0.) as i32;
    let baixo = a.1.max(b.1).max(c.1).ceil().min(647.) as i32;
    for y in alto..baixo {
        let v = y as f32 + 0.5;
        let (mut x0, mut x1) = (1251f32, 30f32);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.1 <= v) != (q.1 <= v) {
                let x = p.0 + (q.0 - p.0) * (v - p.1) / (q.1 - p.1);
                x0 = x0.min(x);
                x1 = x1.max(x);
            }
        }
        for x in x0.floor().max(30.) as i32..x1.ceil().min(1251.) as i32 {
            let u = x as f32;
            let k = y as usize * W + x as usize;
            let peso = (x1.min(u + 1.) - x0.max(u)).clamp(0., 1.);
            t.px[k] = lerp(t.px[k], cor, (peso * alfa) as u32);
        }
    }
}

/// Centro atual já projetado. Ângulos brutos do registro em +108,
/// [pitch, rumo, roll], 4096 por volta. O desenho some ao primeiro
/// contato ou ao completar vinte passos, antes da remoção dos flocos.
pub(super) fn desenhar(t: &mut Tela, p: P, angulos: [i32; 3]) {
    if !(-55.0..=1338.).contains(&p.0) || !(-90.0..=740.).contains(&p.1) {
        return;
    }
    let girar = projetar(angulos);
    let pontos = V.map(|(x, y, z)| {
        let (u, v, w) = girar(x as f32, y as f32, z as f32);
        (u + p.0, v + p.1, w)
    });
    let xy = |i: usize| (pontos[i].0, pontos[i].1);
    let ponta = xy(16);
    let cauda = xy(0);
    for i in 0..=12 {
        let f = i as f32 / 12.;
        let r = 10. + (1. - (f * 2. - 1.).abs()) * 27.;
        brilho(t, entre(cauda, ponta, f), r, r, 0x82deff, 63., false);
    }
    // Ordenação do fundo para a frente. Preservar as dobras de
    // cada vértice evita sobreposição ao apontar a agulha para cima.
    let mut ordem = F;
    let prof = |&(i, j, k, _): &(usize, usize, usize, u8)| pontos[i].2 + pontos[j].2 + pontos[k].2;
    ordem.sort_unstable_by(|a, b| prof(b).total_cmp(&prof(a)));
    let mut linhas = [[0u8; 17]; 17];
    for (i, j, k, tom) in ordem {
        let [a, b, c] = [i, j, k].map(xy);
        let (u, v) = (b.0 - a.0, b.1 - a.1);
        let (w, h) = (c.0 - a.0, c.1 - a.1);
        let nz = u * h - v * w;
        if nz <= 0.001 {
            continue;
        }
        let dz = pontos[j].2 - pontos[i].2;
        let ez = pontos[k].2 - pontos[i].2;
        let nx = v * ez - dz * h;
        let ny = dz * w - u * ez;
        let inv = 1. / (nx * nx + ny * ny + nz * nz).sqrt();
        let luz = (0.32 * nx + 0.82 * ny + 0.45 * nz) * inv + (5. - tom as f32) * 0.18;
        // Três tons vindos da paleta 1, duas altas luzes em azul-gelo.
        let cor = if luz > 0.95 {
            0xe2fcff
        } else if luz > 0.68 {
            0xa5e7ff
        } else if luz > 0.38 {
            0x67b5e4
        } else if luz > 0.12 {
            0x5284a5
        } else if luz > -0.32 {
            0x29638c
        } else {
            0x19425a
        };
        face(t, a, b, c, cor, 245.);
        // Reflexo irregular da textura de referência dentro das faces.
        if nz > 38. {
            let f = 0.17 + 0.065 * ((i + j * 3) % 7) as f32;
            let u = entre(a, b, f);
            let v = entre(a, b, f + 0.16);
            let w = entre(a, c, (f + 0.31).min(1.));
            face(t, u, v, w, 0xe4ffff, if luz > 0.3 { 137. } else { 70. });
        }
        for (u, v) in [(i, j), (j, k), (k, i)] {
            linhas[u.min(v)][u.max(v)] += 1;
        }
    }
    for (i, linha) in linhas.iter().enumerate() {
        for (j, &n) in linha.iter().enumerate().skip(i + 1) {
            let a = xy(i);
            let b = xy(j);
            if n == 1 {
                risco(t, a, b, 0.7, 0x1a507c, 179.);
                risco(t, b, a, 0.34, 0xd5f8ff, 186.);
            } else if n == 2 {
                risco(t, a, b, 0.27, 0xeaffff, 130.);
            }
        }
    }
    let mut topo = p;
    for i in 6..=10 {
        if xy(i).1 < topo.1 {
            topo = xy(i);
        }
    }
    let ponto = entre(topo, p, 0.15);
    brilho(t, ponto, 13., 11., 0xaffbff, 182., false);
    brilho(t, ponto, 8., 1.6, 0xffffff, 224., false);
    brilho(t, ponto, 1.6, 6.5, 0xffffff, 223., false);
    brilho(t, ponta, 7.4, 7.4, 0x9cedff, 191., false);
    brilho(t, ponta, 1.8, 1.8, 0xf0ffff, 239., true);
}

// API 10 (+1A028 em BTL_REL), um ponto por passo. A idade é
// descontada ANTES de desenhar. Raio em Q4: 150*16 - (150/8)*16*idade.
fn raio(idade: i32) -> i32 {
    if (1..=8).contains(&idade) {
        (2400 - idade * 288) * 16 / 2400
    } else {
        0
    }
}

/// Chamar uma vez para cada origem da raiz ainda visível. Ponto é a
/// junta na emissão, com Y projetado. A idade começa em 1 no próprio
/// passo e todas as fagulhas terminam juntas quando a raiz é removida.
pub(super) fn fagulha(t: &mut Tela, p: P, origem: i32, idade: i32) {
    if !(1..=12).contains(&origem) || !(1..=8).contains(&idade) || origem + idade > 13 {
        return;
    }
    let mut s = 0xd466_43c3; // Reprodução visual da semente do controle 23base+.
    for _ in 1..origem {
        for _ in 0..3 {
            amostra(&mut s);
        }
    }
    let mut ang = || ((amostra(&mut s) & 127) - 64) * 64;
    let r = raio(idade);
    let (x, y, _) = projetar([ang(), ang(), ang()])(0., 0., r as f32 * 150. / 16.);
    let c = (p.0 + x, p.1 + y);
    brilho(t, c, 12., 12., 0x5a96ff, 118., false);
    brilho(t, c, 5.5, 5.5, 0x5a96ff, 242., false);
    brilho(t, c, 2.3, 2.3, 0xd7f6ff, 250., true);
}

#[cfg(test)]
mod controles {
    use super::*;
    #[test]
    fn agulha_poses_e_floco() {
        assert_eq!(V[0].2 - V[16].2, 348);
        assert_eq!(F.len(), 30);
        let (u, v, _) = projetar([0, 1024, 0])(0., 0., -175.);
        assert!((u + 76.125).abs() < 0.001 && v.abs() < 0.001);
        let (u, v, _) = projetar([0, 3072, 0])(0., 0., -175.);
        assert!((u - 76.125).abs() < 0.001 && v.abs() < 0.001);
        assert_eq!(desvios(1), [[36, 25, -42], [20, 42, 31]]);
        assert_eq!(desvios(2), [[-60, -21, 55], [12, -20, 36]]);
        assert_eq!(desvios(20), [[25, 38, 9], [54, 32, 16]]);
        assert!((1..=20)
            .flat_map(desvios)
            .flatten()
            .all(|v| (-60..60).contains(&v)));
    }
    #[test]
    fn agulha_carga_12_ciclos() {
        assert_eq!(
            [1, 2, 3, 4, 5, 6, 7, 8, 9].map(raio),
            [14, 12, 10, 8, 6, 4, 2, 0, 0]
        );
        let mut s = 0xd466_43c3;
        for _ in 0..3 {
            amostra(&mut s);
        }
        assert_eq!(s, 0x834c_44be);
        for _ in 0..33 {
            amostra(&mut s);
        }
        assert_eq!(s, 0xecbf_d2ff);
    }
}
