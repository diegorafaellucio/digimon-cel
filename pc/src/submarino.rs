// OGRE10, evento 142/6. Depois de Camera::pintar sobre baleia10 (sem "-sub"),
// antes dos atores. q é o tempo em ciclos desde o efeito 8/2 de DG.SCN 396452.
pub(crate) fn submarino(dir: &std::path::Path, cam: &Camera, t: &mut Tela, q: f32) {
    sub_ogre10::pintar(dir, cam, t, q);
}

mod sub_ogre10 {
    use super::{
        cabecalho, lerp, pixels, rasterizar, vec3, Camera, OnceLock, Surface, Tela, H, S, W,
    };
    use std::path::Path;

    // A projeção do casco termina em x=225 e sua sombra solar em x=239.
    // Preservar a origem para manter a pintura e a luz da malha estática.
    const L: usize = 248;
    const A: usize = 384;
    const FACES: usize = 7048;

    struct Barco {
        casco: Surface,
        calado: Vec<i8>,
        fundo: Vec<i8>,
        sombra: [f32; 6],
    }

    static BARCO: OnceLock<Option<Barco>> = OnceLock::new();

    // O Z normal de Surface é u8 e nivela a água (-17), os cabos submersos
    // e a laje da margem (-0,28). Guardar só as alturas baixas em quartos
    // de unidade para o teste de oclusão. Não pintar a caverna novamente.
    fn baixos(faces: &[u8]) -> Vec<i8> {
        let mut z = vec![i8::MIN; L * A * S * S];
        for tri in faces.chunks_exact(40) {
            let v = [vec3(tri), vec3(&tri[12..]), vec3(&tri[24..])];
            if v.iter().all(|p| p[2] >= 1.) || v.iter().all(|p| p[0] >= L as f32) {
                continue;
            }
            pixels(
                v.map(|[x, y, h]| [x * S as f32, (y - 0.8 * h) * S as f32, h]),
                L * S,
                A * S,
                |i, _, _, h| z[i] = z[i].max((h * 4.).round() as i8),
            );
        }
        z
    }

    fn separar(base: &[u8], com_barco: &[u8]) -> Option<Barco> {
        let [640, A, n, sombras] = cabecalho(base)? else {
            return None;
        };
        let [640, A, total, contatos] = cabecalho(com_barco)? else {
            return None;
        };
        let inicio = 20 + 40 * n;
        let fim = 20 + 40 * total;
        if total != n + FACES
            || contatos != sombras + 1
            || base[20..inicio] != com_barco[20..inicio]
            || base[inicio..] != com_barco[fim..fim + 24 * sombras]
        {
            return None;
        }
        let ultimo = &com_barco[fim + 24 * sombras..];
        let [x, y, z] = vec3(ultimo);
        let [rx, ry, alpha] = vec3(&ultimo[12..]);
        if !(rx > 0. && ry > 0. && (0.0..=1.0).contains(&alpha)) {
            return None;
        }
        let mut recorte = Vec::with_capacity(20 + FACES * 40);
        recorte.extend_from_slice(b"DWC2");
        for n in [L, A, FACES, 0] {
            recorte.extend_from_slice(&(n as u32).to_le_bytes());
        }
        recorte.extend_from_slice(&com_barco[inicio..fim]);
        Some(Barco {
            casco: rasterizar(&recorte, false, None)?,
            calado: baixos(&recorte[20..]),
            fundo: baixos(&base[20..inicio]),
            sombra: [x, y - 0.8 * z, z, rx, ry, alpha],
        })
    }

    fn carregar(dir: &Path) -> Option<&'static Barco> {
        BARCO
            .get_or_init(|| {
                let mapas = dir.join("mapas");
                let base = std::fs::read(mapas.join("baleia10.mesh")).ok()?;
                let variante = std::fs::read(mapas.join("baleia10-sub.mesh")).ok()?;
                separar(&base, &variante)
            })
            .as_ref()
    }

    // 396602..397442: quatro pares de 0x71, +5 e -5 em cinco ciclos.
    // Cada ordem dista seis ciclos da próxima, salvo a espera final de dez.
    // 397450: (80,192) -> (-420,392) em cem ciclos, sem mudar a escala.
    fn deslocamento(q: f32) -> (f32, f32) {
        if q >= 117. {
            let n = (q - 117.).min(100.);
            (-5. * n, 2. * n)
        } else if (65.0..113.0).contains(&q) {
            let f = (q - 65.) % 12.;
            (0., f.min(11. - f).clamp(0., 5.))
        } else {
            (0., 0.)
        }
    }

    pub(super) fn pintar(dir: &Path, cam: &Camera, t: &mut Tela, q: f32) {
        let (dx, dy) = deslocamento(q);
        let (x1, _) = cam.tela((230. + dx, 0.));
        let (_, y0) = cam.tela((0., 103. + dy));
        if x1 <= 0. || y0 >= H as f32 || q >= 217. {
            return;
        }
        let Some(b) = carregar(dir) else {
            return;
        };
        let [cx, cy, h, rx, ry, alpha] = b.sombra;
        let m = &b.casco;
        let esc = S as f32;
        let sx = (dx * esc).round() as i32;
        let sy = (dy * esc).round() as i32;
        let limite = (x1.ceil() as usize).min(W);
        let mut xs = [0usize; W];
        for (x, u) in xs[..limite].iter_mut().enumerate() {
            *u = ((cam.x + (x as f32 + 0.5) / cam.zoom) * esc) as usize;
        }
        for y in y0.max(0.) as usize..H {
            let v = ((cam.y + (y as f32 + 0.5) / cam.zoom) * esc) as usize;
            let j = (v as i32 - sy) as usize;
            if v >= m.h || j >= m.h {
                continue;
            }
            let faixa = 1. - ((j as f32 / esc - cy) / ry).powi(2);
            for (x, &u) in xs[..limite].iter().enumerate() {
                let i = (u as i32 - sx) as usize;
                if i >= m.w || u >= m.w {
                    continue;
                }
                let p = y * W + x;
                let k = j * m.w + i;
                let z = m.altura[k] as f32;
                let piso = if t.z[p] > 0. {
                    t.z[p]
                } else {
                    b.fundo[v * m.w + u] as f32 * 0.25
                };
                let altura = if z > 0. { z } else { b.calado[k] as f32 * 0.25 };
                if m.pixels[k] != 0 && altura >= piso {
                    t.px[p] = m.pixels[k] & 0xffffff;
                    t.z[p] = z;
                } else if faixa > 0. && piso <= h + 1. {
                    let l = faixa - ((i as f32 / esc - cx) / rx).powi(2);
                    if l > 0. {
                        t.px[p] = lerp(t.px[p], 0x1a1831, (l * alpha * 255.) as u32);
                    }
                }
            }
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;

        #[test]
        fn submarino_cronologia() {
            for q in [0., 25., 65., 77., 89., 101., 113., 116., 117.] {
                assert_eq!(deslocamento(q), (0., 0.));
            }
            for q in [65., 77., 89., 101.] {
                assert_eq!(deslocamento(q + 2.5), (0., 2.5));
                assert_eq!(deslocamento(q + 5.), (0., 5.));
                assert_eq!(deslocamento(q + 6.), (0., 5.));
                assert_eq!(deslocamento(q + 10.), (0., 1.));
            }
            assert_eq!(deslocamento(127.), (-50., 20.));
            assert_eq!(deslocamento(217.), (-500., 200.));
        }

        #[test]
        fn submarino_malha_sombra_e_oclusao() {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
            let b = carregar(&dir).expect("casco de OGRE10");
            assert!(std::ptr::eq(b, carregar(&dir).unwrap()));
            assert_eq!((b.casco.w, b.casco.h), (L * S, A * S));
            assert_eq!(b.sombra, [116., 258.8, -16., 113., 63., 0.57]);
            assert!(b.casco.altura.iter().any(|&h| h >= 136));
            assert!(b.calado.iter().any(|&z| (-64..0).contains(&z)));

            let cam = Camera {
                x: 0.,
                y: 40.,
                zoom: 2.,
            };
            let mut t = Tela::nova();
            const FUNDO: u32 = 0x377293;
            let limpar = |t: &mut Tela| {
                t.z.fill(0.);
                t.px.fill(FUNDO);
            };
            limpar(&mut t);
            pintar(&dir, &cam, &mut t, 0.);
            let centro = 2 * (176 - 40) * W + 2 * 116;
            let z = t.z[centro];
            let c = t.px[centro];
            assert!(z > 80. && c != FUNDO);
            // Fora do casco, dentro da sombra de contato sobre a água.
            let agua = 2 * (260 - 40) * W + 2 * 16;
            assert_ne!(t.px[agua], FUNDO);
            assert_eq!(t.z[agua], 0.);
            limpar(&mut t);
            pintar(&dir, &cam, &mut t, 70.);
            assert_eq!((t.z[centro + W * 10], t.px[centro + W * 10]), (z, c));
            limpar(&mut t);
            pintar(&dir, &cam, &mut t, 127.);
            let saiu = centro + W * 40 - 100;
            assert_eq!((t.z[saiu], t.px[saiu]), (z, c));
            limpar(&mut t);
            t.z.fill(255.);
            pintar(&dir, &cam, &mut t, 65.);
            assert!(t.px.iter().all(|&cor| cor == FUNDO));
            limpar(&mut t);
            pintar(&dir, &cam, &mut t, 217.);
            assert!(t.px.iter().all(|&cor| cor == FUNDO));
        }
    }
}
