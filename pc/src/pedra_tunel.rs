// Incluir em paisagem.rs para usar o rasterizador DWC2 da cena.
//
// Em Passeio::quadro, conservar o bloqueio físico até o evento da rocha.
// Selecionar ROCHA_FECHADA apenas antes da primeira ordem 0x77. Daí em
// diante usar TUNN06 aberta, inclusive durante as falas 6–11 sem a rocha.
// Logo após cam.pintar(s, t), antes dos atores e de self.fundo:
// if self.id == 29 {
//     if let Some(q) = ciclo_da_pedra {
//         crate::paisagem::pedra_tunel(dir, &cam, t, q);
//     }
// }
// q é o tempo em ciclos desde 111200 de DG.SCN. Manter o estado de remoção
// ao chegar a 122, mesmo antes de conceder a flag 120. Evitar o recuo
// automático de self.p para spawn(0) em quadros de cena com a pedra aberta.
//
// A leitura das malhas usa só os recursos já distribuídos com o PC.
// Nenhum arquivo do disco, dependência ou recurso novo em tempo de jogo.

// 800E2354. Cada 0x77 soma (Y,Z) e gira −10/4096 de volta no eixo X.
// O terceiro número é a espera 0x67 SEGUINTE. O próprio 0x77 encerra seu
// tick com longjmp(...,2), logo a espera começa no ciclo seguinte.
const ROLAGEM_TUNEL: [(i32, i32, u32); 13] = [
    (0, 50, 20),
    (0, 100, 20),
    (0, 100, 20),
    (0, 100, 20),
    (10, 200, 5),
    (50, 300, 5),
    (60, 400, 5),
    (80, 500, 3),
    (80, 600, 3),
    (80, 600, 3),
    (120, 300, 2),
    (120, 100, 2),
    (120, 100, 1),
];

/// Passos 0..12 a partir do primeiro empurrão. 13 significa removida.
pub(crate) fn passo_pedra_tunel(ciclo: u32) -> usize {
    let mut fim = 0;
    for (i, &(_, _, pausa)) in ROLAGEM_TUNEL.iter().enumerate() {
        fim += 1 + pausa;
        if ciclo < fim {
            return i;
        }
    }
    ROLAGEM_TUNEL.len()
}

mod pedra_tunn06 {
    use super::{
        cabecalho, rasterizar, vec3, Camera, OnceLock, Surface, Tela, H, P, ROLAGEM_TUNEL, W,
    };
    use std::path::Path;

    // Recorte 128 × 128 em coordenadas de mapa. Não guardar 13 cópias de
    // uma sala completa. A imagem intermediária usa o mesmo 4× do terreno.
    const X: f32 = 196.;
    const Y: f32 = 26.;
    const N: usize = 128;
    const FACES: usize = 904;
    const CASCALHO: usize = 19 * 49;
    static FONTE: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    static QUADROS: [OnceLock<Option<Surface>>; 13] = [const { OnceLock::new() }; 13];

    // tunel6.py::camera. Linhas direita, baixo e frente de TUNN06.MAP.
    // Olho (20,−490,−2128), alvo (−1080,0,398), lente 196. A origem de
    // IWA.TMD em 800E0F80 (−300,−500,2000) já está no espaço da câmera.
    const R: [P; 3] = [
        [0.91683906, 0., 0.39925694],
        [0.06991110, 0.9845501, -0.16054131],
        [-0.39308846, 0.17510304, 0.902674],
    ];
    const ORIGEM: P = [1354.7441, -694.9316, 3850.2756];

    // Inverte tunel6.py::pedreira inclusive para as pequenas faces de
    // acabamento. A ordem de profundidade está codificada no terceiro
    // componente, então é possível recuperar XYZ antes de aplicar o giro.
    fn local([x, y, h]: P) -> P {
        let v = y - 0.8 * h;
        let d = ORIGEM[2] - (h - 23. - (93. - v) * 0.31) / 0.041;
        let p = [
            (x - 192.) * d / 196. - ORIGEM[0],
            (v - 128.) * d / 196. - ORIGEM[1],
            d - ORIGEM[2],
        ];
        std::array::from_fn(|i| p[0] * R[0][i] + p[1] * R[1][i] + p[2] * R[2][i])
    }

    struct Pose {
        centro: P,
        sen: f32,
        cos: f32,
    }
    impl Pose {
        // n é o número de movimentos já executados. A pose 0 é a malha
        // fechada de referência, a primeira ordem gera a pose 1.
        fn nova(n: usize) -> Self {
            let mut dy = 0;
            let mut dz = 0;
            for &(y, z, _) in ROLAGEM_TUNEL.iter().take(n) {
                dy += y;
                dz += z;
            }
            let centro =
                std::array::from_fn(|i| ORIGEM[i] + R[i][1] * dy as f32 + R[i][2] * dz as f32);
            let (sen, cos) = (-10. * n as f32 * std::f32::consts::TAU / 4096.).sin_cos();
            Self { centro, sen, cos }
        }
        fn projetar(&self, [x, y, z]: P) -> P {
            let (y, z) = (y * self.cos - z * self.sen, y * self.sen + z * self.cos);
            let [u, v, d]: P =
                std::array::from_fn(|i| self.centro[i] + R[i][0] * x + R[i][1] * y + R[i][2] * z);
            let px = 192. + 196. * u / d;
            let py = 128. + 196. * v / d;
            // Altura de ordenação da malha PC. A origem se afasta, então
            // corrigir a escala com a razão das profundidades da câmera.
            let [_, cy, cd] = self.centro;
            let escala = ORIGEM[2] / cd;
            let centro_y = 93. + 196. * (cy / cd - ORIGEM[1] / ORIGEM[2]);
            let h = (23. + (cd - d) * 0.041) * escala + (centro_y - py) * 0.31;
            [px, py + 0.8 * h, h]
        }
    }

    fn fonte(dir: &Path) -> Option<Vec<u8>> {
        let mapas = dir.join("mapas");
        let aberta = std::fs::read(mapas.join("tunel6.mesh")).ok()?;
        let fechada = std::fs::read(mapas.join("tunel6-fechado.mesh")).ok()?;
        let [384, 256, n, _] = cabecalho(&aberta)? else {
            return None;
        };
        let [384, 256, total, _] = cabecalho(&fechada)? else {
            return None;
        };
        let inicio = 20 + 40 * n;
        if total != n + FACES + CASCALHO || aberta[20..inicio] != fechada[20..inicio] {
            return None;
        }
        let mut recorte = Vec::with_capacity(20 + 40 * (total - n));
        recorte.extend_from_slice(b"DWC2");
        for k in [N, N, total - n, 0] {
            recorte.extend_from_slice(&(k as u32).to_le_bytes());
        }
        recorte.extend_from_slice(&fechada[inicio..20 + 40 * total]);
        Some(recorte)
    }

    fn quadro(fonte: &[u8], passo: usize) -> Option<Surface> {
        let pose = Pose::nova(passo + 1);
        let mut dados = fonte.to_vec();
        for (i, face) in dados[20..].chunks_exact_mut(40).enumerate() {
            for v in face[..36].chunks_exact_mut(12) {
                let inicial = vec3(v);
                let [x, y, h] = if i < FACES {
                    pose.projetar(local(inicial))
                } else {
                    inicial
                };
                for (bytes, num) in v.chunks_exact_mut(4).zip([x - X, y - Y, h]) {
                    bytes.copy_from_slice(&num.to_le_bytes());
                }
            }
        }
        rasterizar(&dados, false, None)
    }

    pub(super) fn pintar(dir: &Path, cam: &Camera, t: &mut Tela, passo: usize) {
        let Some(slot) = QUADROS.get(passo) else {
            return;
        };
        let Some(m) = slot
            .get_or_init(|| {
                let dados = FONTE.get_or_init(|| fonte(dir)).as_deref()?;
                quadro(dados, passo)
            })
            .as_ref()
        else {
            return;
        };
        let escala = ORIGEM[2] / Pose::nova(passo + 1).centro[2];
        let (sx, sy) = cam.tela((254. + (1. - escala) * 20., 127.));
        t.sombra(sx, sy, 43. * escala * cam.zoom, 170. * escala);
        let (x0, y0) = cam.tela((X, Y));
        let (x1, y1) = cam.tela((X + N as f32, Y + N as f32));
        for y in y0.max(0.) as usize..(y1.ceil() as usize).min(H) {
            let v = ((cam.y + (y as f32 + 0.5) / cam.zoom - Y) * 4.) as usize;
            if v >= m.h {
                continue;
            }
            for x in x0.max(0.) as usize..(x1.ceil() as usize).min(W) {
                let u = ((cam.x + (x as f32 + 0.5) / cam.zoom - X) * 4.) as usize;
                if u >= m.w {
                    continue;
                }
                let p = y * W + x;
                let k = v * m.w + u;
                let z = m.altura[k] as f32;
                if m.pixels[k] != 0 && z >= t.z[p] {
                    t.px[p] = m.pixels[k] & 0xffffff;
                    // O IWA inteiro está atrás dos três atores durante o
                    // empurrão. Sua altura só decide a oclusão pelo terreno.
                    // Não converter a altura da pedra em obstáculo sobre
                    // o dorso do parceiro que está na frente dela.
                    t.z[p] = 0.;
                }
            }
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;
        #[test]
        fn cronologia_da_rocha() {
            let marcos = [0, 21, 42, 63, 84, 90, 96, 102, 106, 110, 114, 117, 120, 122];
            for (i, &q) in marcos.iter().enumerate() {
                assert_eq!(super::super::passo_pedra_tunel(q), i);
                if i > 0 {
                    assert_eq!(super::super::passo_pedra_tunel(q - 1), i - 1);
                }
            }
            assert_eq!(super::super::passo_pedra_tunel(u32::MAX), 13);
        }
        #[test]
        fn centro_e_recorte_de_iwa() {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
            let dados = fonte(&dir).expect("recorte da pedra de TUNN06");
            for (passo, x, y) in [
                (0, 260.964, 92.624),
                (1, 261.169, 92.630),
                (13, 267.524, 113.075),
            ] {
                let [u, v, h] = Pose::nova(passo).projetar([0.; 3]);
                assert!((x - u).abs() < 0.01 && (y - v + 0.8 * h).abs() < 0.01);
            }
            for f in dados[20..].chunks_exact(40).take(FACES) {
                for v in f[..36].chunks_exact(12) {
                    let p = vec3(v);
                    let origem = local(p);
                    let refeito = Pose::nova(0).projetar(origem);
                    assert!((0..3).all(|i| (p[i] - refeito[i]).abs() < 0.01));
                    for n in 1..=13 {
                        let [x, y, h] = Pose::nova(n).projetar(origem);
                        assert!((X..X + N as f32).contains(&x));
                        assert!((Y..Y + N as f32).contains(&(y - 0.8 * h)));
                    }
                }
            }
            let p = quadro(&dados, 12).unwrap();
            assert_eq!((p.w, p.h), (N * 4, N * 4));
            assert!(p.altura.iter().any(|&z| z > 25));
        }
    }
}

pub(crate) fn pedra_tunel(dir: &std::path::Path, cam: &Camera, t: &mut Tela, ciclo: u32) {
    pedra_tunn06::pintar(dir, cam, t, passo_pedra_tunel(ciclo));
}
