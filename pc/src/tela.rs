use ab_glyph::{point, Font, FontArc, PxScale, ScaleFont};
use std::collections::HashMap;
pub const W: usize = 1280;
pub const H: usize = 720;
pub const INK: u32 = 0x091b31;
pub const NAVY: u32 = 0x122c46;
pub const MINT: u32 = 0x64f4d5;
pub const WHITE: u32 = 0xfff9ea;
pub const SUN: u32 = 0xffce58;
pub const LIGHT: u32 = 0xb5d6e0;
#[inline]
pub fn lerp(a: u32, b: u32, t: u32) -> u32 {
    let rb = 0xff00ff;
    let g = 0xff00;
    ((((a & rb) * (256 - t) + (b & rb) * t) >> 8) & rb)
        | ((((a & g) * (256 - t) + (b & g) * t) >> 8) & g)
}
#[inline]
pub fn pack(r: f32, g: f32, b: f32) -> u32 {
    ((r.clamp(0., 255.) as u32) << 16)
        | ((g.clamp(0., 255.) as u32) << 8)
        | (b.clamp(0., 255.) as u32)
}
struct Glifo {
    p: Vec<(i32, i32, u32)>,
    av: f32,
}
pub struct Tela {
    pub px: Vec<u32>,
    pub z: Vec<f32>,
    font: FontArc,
    letras: HashMap<(char, i32), Glifo>,
    pub dia: Vec<u32>,
    pub noite: Vec<u32>,
    pub arte: Vec<u8>,
}
impl Tela {
    pub fn nova() -> Self {
        let bg = |d: &[u8]| {
            d.chunks_exact(4)
                .map(|p| u32::from_le_bytes(p.try_into().unwrap()) & 0xffffff)
                .collect()
        };
        Self {
            px: vec![0; W * H],
            z: vec![0.; W * H],
            font: FontArc::try_from_slice(include_bytes!("../recursos/NunitoSans-ExtraBold.ttf"))
                .unwrap(),
            letras: HashMap::new(),
            dia: bg(include_bytes!("../recursos/ilha-dia.rgba")),
            noite: bg(include_bytes!("../recursos/ilha-noite.rgba")),
            arte: include_bytes!("../recursos/menu.vet").to_vec(),
        }
    }
    pub fn salvar(&self, p: &std::path::Path) {
        self.capturar(p).expect("Falha ao gravar a imagem do teste")
    }
    pub fn capturar(&self, p: &std::path::Path) -> Result<(), png::EncodingError> {
        let f = std::fs::File::create(p)?;
        let mut png = png::Encoder::new(std::io::BufWriter::new(f), W as u32, H as u32);
        png.set_color(png::ColorType::Rgb);
        png.set_depth(png::BitDepth::Eight);
        let data: Vec<_> = self
            .px
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            .collect();
        let mut writer = png.write_header()?;
        writer.write_image_data(&data)?;
        writer.finish()
    }
    pub fn arte(&mut self, x: usize, y: usize, w: usize, h: usize, start: usize) {
        for j in 0..h {
            let idx = (j + y) * W + x;
            let p = (start + j * w) * 4;
            for (d, s) in self.px[idx..idx + w]
                .iter_mut()
                .zip(self.arte[p..p + 4 * w].chunks_exact(4))
            {
                let a = s[3] as u32;
                if a > 0 {
                    *d = lerp(*d, u32::from_be_bytes([0, s[0], s[1], s[2]]), a + (a >> 7))
                }
            }
        }
    }
    pub fn caixa(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u32) {
        let r = r.min(h / 2).min(w / 2).max(0);
        for j in y.max(0)..(y + h).min(H as i32) {
            let v = (r - (j - y).min(y + h - 1 - j)).max(0) as f32;
            let inx = if v == 0. {
                0
            } else {
                r - ((r * r) as f32 - (v - 0.5).powi(2)).sqrt().round() as i32
            };
            let l = (x + inx).max(0);
            let u = (x + w - inx).min(W as i32);
            if u <= l {
                continue;
            }
            let i = j as usize * W;
            let row = &mut self.px[i + l as usize..i + u as usize];
            if a == 256 {
                row.fill(c)
            } else {
                for v in row {
                    *v = lerp(*v, c, a)
                }
            }
        }
    }
    pub fn painel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.caixa(x, y + 7, w, h, 22, 0x051625, 90);
        self.caixa(x, y, w, h, 21, 0x070f25, 240);
        self.caixa(x + 2, y + 2, w - 4, h - 4, 20, 0x49767f, 250);
        self.caixa(x + 4, y + 4, w - 8, h - 8, 18, INK, 256);
        self.caixa(x + 30, y, 58, 4, 2, MINT, 256);
    }
    pub fn barra(&mut self, x: i32, y: i32, w: i32, h: i32, progresso: f32, c: u32) {
        self.caixa(x, y, w, h, h / 2, 0x294963, 256);
        let a = (w as f32 * progresso.clamp(0., 1.)) as i32;
        if a > 0 {
            self.caixa(x, y, a, h, h / 2, c, 256);
            self.caixa(x + 3, y + 1, a - 6, 2, 1, WHITE, 70);
        }
    }
    pub fn texto(&mut self, x: i32, y: i32, s: &str, tam: i32, c: u32) {
        self.alinhar(x, y, s, tam, c, false)
    }
    pub fn centro(&mut self, x: i32, y: i32, s: &str, tam: i32, c: u32) {
        self.alinhar(x, y, s, tam, c, true)
    }
    fn alinhar(&mut self, x: i32, y: i32, s: &str, tam: i32, c: u32, meio: bool) {
        let sc = self.font.as_scaled(PxScale::from(tam as f32 * 1.25));
        let mut width = 0.;
        for ch in s.chars() {
            let gl = self.letras.entry((ch, tam)).or_insert_with(|| {
                let id = sc.glyph_id(ch);
                let glyph = id.with_scale_and_position(sc.scale(), point(0., 0.));
                let mut p = vec![];
                if let Some(shape) = self.font.outline_glyph(glyph) {
                    let rect = shape.px_bounds();
                    shape.draw(|i, j, a| {
                        if a > 0. {
                            p.push((
                                rect.min.x as i32 + i as i32,
                                rect.min.y as i32 + j as i32,
                                (a.min(1.) * 256.) as u32,
                            ))
                        }
                    });
                }
                Glifo {
                    av: sc.h_advance(id),
                    p,
                }
            });
            width += gl.av;
        }
        let mut l = x as f32 - if meio { width * 0.5 } else { 0. };
        let base = y + (tam as f32 * 0.33).round() as i32;
        for ch in s.chars() {
            let gl = &self.letras[&(ch, tam)];
            let ix = l.round() as i32;
            for &(i, j, a) in &gl.p {
                let xx = (ix + i) as usize;
                let yy = (base + j) as usize;
                if xx < W && yy < H {
                    let p = &mut self.px[yy * W + xx];
                    *p = lerp(*p, c, a)
                }
            }
            l += gl.av;
        }
    }
    pub fn dim(&mut self, c: u32, a: u32) {
        if a >= 256 {
            self.px.fill(c)
        } else if a > 0 {
            for v in &mut self.px {
                *v = lerp(*v, c, a)
            }
        }
    }
    pub fn sombra(&mut self, x: f32, y: f32, r: f32, esc: f32) {
        let (x, y) = (x as i32, y as i32);
        let ry = r * 0.36;
        for j in (y - ry as i32).max(0)..(y + ry as i32 + 1).min(H as i32) {
            for i in (x - r as i32).max(0)..(x + r as i32 + 1).min(W as i32) {
                let t = 1. - ((i - x) as f32 / r).powi(2) - ((j - y) as f32 / ry).powi(2);
                let k = j as usize * W + i as usize;
                if t > 0. && self.z[k] < 5. {
                    self.px[k] = lerp(self.px[k], 0x130f29, (t.sqrt() * esc) as u32);
                }
            }
        }
    }
}
