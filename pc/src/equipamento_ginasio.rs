// Apenas os grupos móveis da Academia Verde. A malha inteira continua
// disponível no passeio. Os dois recortes guardam as normais, a sombra
// e o contorno do renderizador 3D sem recalcular o terreno a cada quadro.
struct Aparelho {
    x: f32,
    y: f32,
    fundo: Surface,
    peca: Surface,
}

impl Aparelho {
    fn carregar(mundo: &Mundo, peso: bool) -> Option<Self> {
        let dados = std::fs::read(mundo.0.dir.join("mapas/treino.mesh")).ok()?;
        if cabecalho(&dados)? != [640, 768, 145248, 345] {
            return None;
        }
        // Grupos conferidos automaticamente por efeito-ginasio.py contra academia.py.
        let (x, y, w, h, partes, sombras) = if peso {
            (425., 172., 260usize, 340usize, 135890..145248, 329..345)
        } else {
            (18., 455., 200, 190, 132993..135890, 327..329)
        };
        let render = |movel: bool| {
            let mut recorte = b"DWC2".to_vec();
            for v in [w, h, 0, 0] {
                recorte.extend_from_slice(&(v as u32).to_le_bytes());
            }
            let mut total = [0u32; 2];
            let fim = 20 + 145248 * 40;
            for (i, tri) in dados[20..fim].chunks_exact(40).enumerate() {
                if partes.contains(&i) != movel {
                    continue;
                }
                let v = [vec3(tri), vec3(&tri[12..]), vec3(&tri[24..])];
                if v.iter().all(|p| p[0] < x - 80.)
                    || v.iter().all(|p| p[0] > x + w as f32 + 10.)
                    || v.iter().all(|p| p[1] - p[2] * 0.8 > y + h as f32 + 10.)
                    || v.iter().all(|p| p[1] - p[2] * 0.8 < y - 80.)
                {
                    continue;
                }
                for [a, b, c] in v {
                    for p in [a - x, b - y, c] {
                        recorte.extend_from_slice(&p.to_le_bytes());
                    }
                }
                recorte.extend_from_slice(&tri[36..]);
                total[0] += 1;
            }
            for (i, sombra) in dados[fim..].chunks_exact(24).enumerate() {
                if movel || sombras.contains(&i) {
                    continue;
                }
                let [a, b, _] = vec3(sombra);
                recorte.extend_from_slice(&(a - x).to_le_bytes());
                recorte.extend_from_slice(&(b - y).to_le_bytes());
                recorte.extend_from_slice(&sombra[8..]);
                total[1] += 1;
            }
            recorte[12..16].copy_from_slice(&total[0].to_le_bytes());
            recorte[16..20].copy_from_slice(&total[1].to_le_bytes());
            rasterizar(&recorte, false, None)
        };
        Some(Self {
            x,
            y,
            fundo: render(false)?,
            peca: render(true)?,
        })
    }
    fn mover(&self, t: &mut Tela, c: &Camera, dx: f32, dy: f32) {
        let p = &self.peca;
        let (x, y) = c.tela((self.x, self.y));
        let (a, b) = c.tela((self.x + p.w as f32 / 4., self.y + p.h as f32 / 4.));
        let (dx, dy) = ((dx * 4.).round() as i32, (dy * 4.).round() as i32);
        let coord = |i: usize, base: f32| ((i as f32 + 0.5 - base) * 4. / c.zoom).floor() as i32;
        for v in y.max(0.) as usize..(b.ceil() as usize).min(H) {
            let j = coord(v, y);
            if !(0..p.h as i32).contains(&j) {
                continue;
            }
            for u in x.max(0.) as usize..(a.ceil() as usize).min(W) {
                let i = coord(u, x);
                if !(0..p.w as i32).contains(&i) {
                    continue;
                }
                let k = v * W + u;
                let l = j as usize * p.w + i as usize;
                let (r, s) = (i - dx, j - dy);
                if (0..p.w as i32).contains(&r) && (0..p.h as i32).contains(&s) {
                    let h = s as usize * p.w + r as usize;
                    if p.pixels[h] != 0 && p.altura[h].saturating_add(2) >= self.fundo.altura[l] {
                        t.px[k] = p.pixels[h] & 0xffffff;
                        t.z[k] = p.altura[h] as f32;
                        continue;
                    }
                }
                if p.pixels[l] != 0 && self.fundo.pixels[l] != 0 {
                    t.px[k] = self.fundo.pixels[l] & 0xffffff;
                    t.z[k] = self.fundo.altura[l] as f32;
                }
            }
        }
        let (x, y, r) = if self.x > 300. {
            (606., 415., 89.)
        } else {
            (103., 593., 30.)
        };
        let (u, v) = c.tela((x + dx as f32 / 4., y + dy as f32 / 4.));
        t.sombra(u, v, r * c.zoom, 68.);
    }
}
impl Mundo {
    pub(crate) fn mover_academia(&self, t: &mut Tela, c: &Camera, peso: bool, dx: f32, dy: f32) {
        static ROCHA: OnceLock<Option<Aparelho>> = OnceLock::new();
        static TRONCO: OnceLock<Option<Aparelho>> = OnceLock::new();
        if let Some(peca) =
            (if peso { &ROCHA } else { &TRONCO }).get_or_init(|| Aparelho::carregar(self, peso))
        {
            peca.mover(t, c, dx, dy)
        }
    }
}

// Pistão retrátil de defesa. Malha de revolução no eixo X, incluindo
// a mola e a luva lançada no sentido do parceiro.
pub(crate) fn luva_ginasio(t: &mut Tela, c: &Camera, x: f32, z: f32) {
    use std::f32::consts::TAU;
    let mut face = |p: [P; 3], cor: u32| {
        let color = light(cor, normal(p));
        pixels(
            p.map(|[u, v, h]| {
                let (a, b) = c.tela((u, v - 0.8 * h));
                [a, b, h]
            }),
            W,
            H,
            |k, _, _, h| {
                if h >= t.z[k] {
                    t.z[k] = h;
                    t.px[k] = color
                }
            },
        )
    };
    let centro = 426.;
    let mut tubo = |a: f32, b: f32, r: f32, s: f32, v: f32, h: f32, cor: u32| {
        let ponto = |u: f32, raio: f32, i: i32| {
            let ang = i as f32 * TAU / 20.;
            [u, v + 0.6 * raio * ang.cos(), h + raio * ang.sin()]
        };
        for i in 0..20 {
            let l = ponto(a, r, i);
            let m = ponto(a, r, i + 1);
            let n = ponto(b, s, i + 1);
            let o = ponto(b, s, i);
            face([l, m, n], cor);
            face([l, n, o], cor);
        }
    };
    tubo(21., x - 22., 4.3, 4.3, centro, z, 0x517e94);
    for k in 0..8 {
        let u = 20. + (x - 42.) * k as f32 / 8.;
        tubo(u, u + 1.7, 7., 7., centro, z, 0xb5d9df);
        tubo(u + 1.7, u + 3., 7., 4.3, centro, z, 0x173853)
    }
    for (a, b, r, s, cor) in [
        (-26., -24., 5., 13., 0x592234),
        (-24., -16., 13., 13., 0xed493b),
        (-16., -14., 13., 14., 0x9b2d35),
        (-14., -9., 14., 14., 0xffe5a9),
        (-9., -6., 14., 15., 0xb32d39),
        (-6., 2., 15., 19., 0xec3734),
        (2., 11., 19., 18., 0xf74139),
        (11., 16., 18., 14., 0xf34435),
        (16., 19., 14., 7., 0xda2929),
        (19., 20., 7., 0., 0xbb2734),
    ] {
        tubo(x + a, x + b, r, s, centro, z, cor)
    }
    tubo(x - 9., x, 1., 8., centro + 9., z - 4., 0xb52334);
    tubo(x, x + 7., 8., 1., centro + 9., z - 4., 0xd83c36);
}
