use crate::tela::{lerp, pack};
const S: usize = 4;
pub struct Surface {
    pub terreno: bool,
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u32>,
    pub altura: Vec<u8>,
}
type P = [f32; 3];
#[inline]
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
fn normal(v: [P; 3]) -> P {
    let u = sub(v[1], v[0]);
    let v = sub(v[2], v[0]);
    let [x, y, z] = [
        u[1] * v[2] - u[2] * v[1],
        (u[2] * v[0] - u[0] * v[2]) * 0.6,
        u[0] * v[1] - u[1] * v[0],
    ];
    let sign = if y * 0.8 + z * 0.6 < 0. { -1. } else { 1. };
    let t = sign / (x * x + y * y + z * z).max(1e-12).sqrt();
    [x * t, y * t, z * t]
}
#[inline]
fn rgb(c: u32) -> P {
    [
        ((c >> 16) & 255) as f32,
        ((c >> 8) & 255) as f32,
        (c & 255) as f32,
    ]
}
#[inline]
fn light(c: u32, n: P) -> u32 {
    let sun = -0.50 * n[0] + 0.35 * n[1] + 0.79 * n[2];
    let intensity: f32 = if sun > 0.90 {
        1.15
    } else if sun > 0.68 {
        1.02
    } else if sun > 0.28 {
        0.91
    } else if sun > 0.0 {
        0.80
    } else {
        0.65
    };
    let [r, g, b] = rgb(c);
    let blue = (1.0 - intensity).max(0.);
    pack(
        r * (intensity * 1.055 - blue * 0.10) + 3.,
        g * (intensity + blue * 0.04) + 3.,
        b * (intensity * 0.917 + blue * 0.54) + 9. + blue * 13.,
    )
}

#[inline]
pub(crate) fn pixels(v: [P; 3], width: usize, height: usize, mut put: impl FnMut(usize, usize, usize, f32)) {
    let [a, b, c] = v;
    let u = sub(b, a);
    let q = sub(c, a);
    let area = u[0] * q[1] - u[1] * q[0];
    if area.abs() < 1e-5 {
        return;
    }
    let x0 = a[0].min(b[0]).min(c[0]).max(0.) as usize;
    let x1 = (a[0].max(b[0]).max(c[0]).ceil() as usize).min(width);
    let y0 = a[1].min(b[1]).min(c[1]).max(0.) as usize;
    let y1 = (a[1].max(b[1]).max(c[1]).ceil() as usize).min(height);
    let (du, dv) = (q[1] / area, -u[1] / area);
    for y in y0..y1 {
        let dy = y as f32 + 0.5 - a[1];
        let su = -dy * q[0] / area;
        let sv = dy * u[0] / area;
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - a[0];
            let bu = su + du * dx;
            let bv = sv + dv * dx;
            if bu >= -0.00001 && bv >= -0.00001 && bu + bv <= 1.00001 {
                put(y * width + x, x, y, a[2] + u[2] * bu + q[2] * bv)
            }
        }
    }
}

fn vec3(s: &[u8]) -> P {
    [0, 4, 8].map(|k| f32::from_le_bytes(s[k..k + 4].try_into().unwrap()))
}

fn render(dir: &std::path::Path, name: &'static str) -> Option<Surface> {
    construir(
        &dir.join("mapas").join(format!("{name}.mesh")),
        matches!(
            name,
            "casa"
                | "clinica"
                | "tesouros"
                | "loja"
                | "loja2"
                | "loja-inicial"
                | "loja-cartas"
                | "loja-escada"
        ),
        None,
    )
}
pub fn terreno(dir: &std::path::Path, nome: &str, textura: &Surface) -> Option<Surface> {
    construir(
        &dir.join("terrenos").join(format!("{nome}.mesh")),
        false,
        Some(textura),
    )
}
fn construir(arquivo: &std::path::Path, room: bool, textura: Option<&Surface>) -> Option<Surface> {
    let data = std::fs::read(arquivo).ok()?;
    rasterizar(&data, room, textura)
}
fn cabecalho(data: &[u8]) -> Option<[usize; 4]> {
    if data.len() < 20 || data.get(0..4) != Some(b"DWC2") {
        return None;
    }
    let [mw, mh, count, contacts] =
        [4, 8, 12, 16].map(|p| u32::from_le_bytes(data[p..p + 4].try_into().unwrap()) as usize);
    if mw > 1280
        || mh > 1024
        || mw < 128
        || mh < 128
        || count > 500000
        || contacts > 30000
        || data.len() != 20 + count * 40 + contacts * 24
    {
        return None;
    }
    Some([mw, mh, count, contacts])
}

// Combinar as faces e os pontos de contato antes de calcular a luz e o Z.
// Cada ala ocupa um setor distinto da praça. Combinar antes de
// rasterizar permite projetar as sombras das fachadas sobre o piso.
fn montar_praca(dir: &std::path::Path, estado: usize) -> Option<Surface> {
    let base = ["hub", "praca-clinica", "praca-loja", "praca-loja-clinica"][estado & 3];
    let anexos = [
        (4, "arena-externa"),
        (8, "restaurante-externa"),
        (16, "feira-externa"),
    ]
    .into_iter()
    .filter_map(|(bit, nome)| (estado & bit != 0).then_some(nome));
    // Tirar apenas a vegetação e os contatos da ala ocupada. Os frisos
    // do piso junto ao restaurante estão até 1,18 acima da base.
    let remover = |x: f32, y: f32, z: f32| {
        (estado & 4 != 0 && z > 0.025 && x > 458. && y > 510. - 0.22 * (x - 605.))
            || (estado & 8 != 0 && z > 1.18 && x > 495. && y < 128. + 0.44 * (x - 495.))
            || (estado & 16 != 0
                && x > 198.
                && x < 365.
                && y > 70.
                && y < 125.
                && z > if x < 244. { 0.025 } else { 1.18 })
    };
    compor(dir, base, anexos, |_, x, y, z| remover(x, y, z))
}

fn compor(
    dir: &std::path::Path,
    base: &str,
    arquivos: impl Iterator<Item = &'static str>,
    remover: impl Fn(usize, f32, f32, f32) -> bool,
) -> Option<Surface> {
    let mapas = dir.join("mapas");
    let a = std::fs::read(mapas.join(format!("{base}.mesh"))).ok()?;
    let [w, h, n, _] = cabecalho(&a)?;
    let mut anexos = Vec::new();
    for nome in arquivos {
        let b = std::fs::read(mapas.join(format!("{nome}.mesh"))).ok()?;
        let [u, v, r, _] = cabecalho(&b)?;
        if (w, h) != (u, v) {
            return None;
        }
        anexos.push((b, 20 + 40 * r));
    }
    let mut cena = Vec::with_capacity(a.len() + anexos.iter().map(|(b, _)| b.len()).sum::<usize>());
    cena.extend_from_slice(&a[..20]);
    for (i, tri) in a[20..20 + 40 * n].chunks_exact(40).enumerate() {
        let [p, q, r] = [vec3(tri), vec3(&tri[12..]), vec3(&tri[24..])];
        let [x, y, z] = [0, 1, 2].map(|k| (p[k] + q[k] + r[k]) / 3.);
        if !remover(i, x, y, z) {
            cena.extend_from_slice(tri)
        }
    }
    for (b, fim) in &anexos {
        cena.extend_from_slice(&b[20..*fim]);
    }
    let inicio = cena.len();
    let faces = ((inicio - 20) / 40) as u32;
    for (i, ponto) in a[20 + 40 * n..].chunks_exact(24).enumerate() {
        let [x, y, _] = vec3(ponto);
        if !remover(i, x, y, f32::INFINITY) {
            cena.extend_from_slice(ponto)
        }
    }
    for (b, fim) in &anexos {
        cena.extend_from_slice(&b[*fim..]);
    }
    let contatos = ((cena.len() - inicio) / 24) as u32;
    cena[12..16].copy_from_slice(&faces.to_le_bytes());
    cena[16..20].copy_from_slice(&contatos.to_le_bytes());
    rasterizar(&cena, false, None)
}
fn rasterizar(data: &[u8], room: bool, textura: Option<&Surface>) -> Option<Surface> {
    let [mw, mh, count, _] = cabecalho(data)?;
    let (w, h) = (mw * S, mh * S);
    if textura.is_some_and(|t| (t.w, t.h) != (w, h)) {
        return None;
    }
    let mut depth = vec![-1000.0f32; w * h];
    let mut out = vec![0u32; w * h];
    let mut sun = vec![-1000.0f32; mw * mh * 4];
    let faces = &data[20..20 + count * 40];
    let points = |t: &[u8]| [vec3(t), vec3(&t[12..]), vec3(&t[24..])];
    for t in faces.chunks_exact(40) {
        pixels(
            points(t).map(|[x, y, z]| [2. * (x + z * 0.60), 2. * (y - z * 0.263), z]),
            mw * 2,
            mh * 2,
            |i, _, _, z| {
                if sun[i] < z {
                    sun[i] = z;
                }
            },
        );
    }
    for t in faces.chunks_exact(40) {
        let shape = points(t);
        let base = u32::from_le_bytes(t[36..40].try_into().unwrap());
        let n = normal(shape);
        let bias = if n[2].abs() < 0.45 { 3.15 } else { 1.25 };
        let material = if base & 0x1000000 != 0 { textura } else { None };
        let paint = light(base & 0xffffff, n);
        let shade = lerp(paint, 0x183357, 93);
        pixels(
            shape.map(|[x, y, z]| [S as f32 * x, S as f32 * (y - 0.8 * z), z]),
            w,
            h,
            |i, x, y, z| {
                if z + 0.0005 < depth[i] {
                    return;
                }
                depth[i] = z;
                let sx = ((x as f32 + 0.5) * 0.5 + z * 1.2) as usize;
                let sy = ((y as f32 + 0.5) * 0.5 + z * 1.074) as usize;
                let shaded = sx < 2 * mw && sy < 2 * mh && sun[sy * 2 * mw + sx] > z + bias;
                out[i] = if let Some(tex) = material {
                    // As coordenadas UV permanecem registradas na lente original.
                    // As faces de adereços usam a sua própria cor e recebem luz direta.
                    let c = lerp(tex.pixels[i], paint, 56);
                    if shaded {
                        lerp(c, 0x182e57, 51)
                    } else {
                        c
                    }
                } else if shaded {
                    shade
                } else {
                    paint
                };
            },
        );
    }
    for entry in data[20 + count * 40..].chunks_exact(24) {
        let [x, y, z] = vec3(entry);
        let [rx, ry, alpha] = vec3(&entry[12..]);
        let (x, y, rx, ry) = (x * 4., (y - 0.8 * z) * 4., rx * 4., ry * 4.);
        for b in (y - ry) as usize..((y + ry) as usize).min(h) {
            for a in (x - rx) as usize..((x + rx) as usize).min(w) {
                let i = b * w + a;
                let l = 1. - ((a as f32 - x) / rx).powi(2) - ((b as f32 - y) / ry).powi(2);
                if depth[i] <= z + 1. && l > 0. {
                    out[i] = lerp(out[i], 0x1a1831, (l * alpha * 255.).min(255.) as u32);
                }
            }
        }
    }
    // Draw the ink only on the high side of a depth discontinuity.
    if let Some(tex) = textura {
        // As máscaras de oclusão das cenas com textura projetada vêm do MAP.
        // Não use a altura de uma costa ou de um penhasco para ocultar o ator.
        for (i, c) in out.iter_mut().enumerate() {
            if depth[i] < -999. {
                *c = tex.pixels[i];
            } else if i > w
                && i + w < w * h
                && depth[i]
                    - depth[i - 1]
                        .min(depth[i - w])
                        .min(depth[i + w])
                        .min(depth[i + 1])
                    > 2.5
            {
                *c = lerp(*c, 0x10243b, 79);
            }
        }
        return Some(Surface {
            w,
            h,
            pixels: out,
            altura: Vec::new(),
            terreno: true,
        });
    }
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            let z = depth[i];
            if z < -999. {
                continue;
            }
            let dz = z - depth[i - 1]
                .min(depth[i + 1])
                .min(depth[i + w])
                .min(depth[i - w]);
            let mut c = crate::materiais::finish(out[i], x, y, z, room);
            if x > 16 && y > 16 && x + 16 < w && y + 16 < h {
                let mut ao = 0;
                for d in [3, 12] {
                    let radius = d as f32 * 0.42;
                    for j in [i - d, i + d, i - d * w, i + d * w] {
                        let delta = depth[j] - z;
                        if delta > radius && delta < 80. {
                            ao += if d == 3 { 14 } else { 10 };
                        }
                    }
                }
                if ao != 0 {
                    c = lerp(c, 0x181b39, ao);
                }
            }
            if dz > 1.1 {
                c = lerp(c, 0x141328, if dz > 4. { 157 } else { 83 });
            }
            if room {
                let u = (x as f32 / (w as f32) - 0.505) * 2.0;
                let v = (y as f32 / (h as f32) - 0.485) * 2.0;
                let r = (u * u + v * v * 0.76).min(1.5);
                let [rr, gg, bb] = rgb(c);
                let glow = (1. - r * 2.2).max(0.);
                let value = (1.06 - r * 0.46).max(0.57);
                c = pack(
                    rr * value + glow * 24.,
                    gg * value + glow * 17.,
                    bb * value + glow * 9. + r * 8.,
                );
            }
            out[i] = c | 0xff000000;
        }
    }
    // A narrow tent filter resolves sub-pixel foliage and shadow edges.
    for row in out.chunks_exact_mut(w) {
        let mut prev = row[0];
        for x in 1..w - 1 {
            let a = row[x];
            if a != 0 && prev != 0 && row[x + 1] != 0 {
                row[x] = lerp(a, lerp(prev, row[x + 1], 128), 62) | 0xff000000;
            }
            prev = a;
        }
    }
    Some(Surface {
        terreno: false,
        w,
        h,
        pixels: out,
        altura: depth.into_iter().map(|z| z.clamp(0., 255.) as u8).collect(),
    })
}

use crate::tela::{Tela, H, W};
use std::sync::{Arc, OnceLock};
pub const ARQS: [&str; 205] = [
    "city",
    "casa",
    "hub",
    "treino",
    "forest",
    "margem",
    "costa",
    "clareira",
    "rocha",
    "passagem",
    "neve",
    "tropical",
    "neve2",
    "tropical2",
    "tropical3",
    "tropical4",
    "tropical6",
    "clinica",
    "tropical0",
    "tropical5",
    "panorama5",
    "tunel4",
    "tunel6",
    "tunel7",
    "tunel8",
    "tunel5",
    "tunel9",
    "tesouros",
    "tunel1",
    "tunel2",
    "tunel10",
    "tunel7b",
    "tunel7c",
    "tunel8b",
    "tunel8c",
    "tunel3",
    "tunel3b",
    "loja",
    "loja2",
    "savana5",
    "savana6",
    "savana6b",
    "savana1",
    "fabrica1",
    "fabrica2",
    "fabrica3",
    "fabrica4",
    "fabrica5",
    "fabrica6",
    "fabrica7",
    "fabrica8",
    "fabrica8b",
    "fabrica9",
    "fabrica10",
    "fabrica11",
    "fabrica11b",
    "canion1",
    "canion2",
    "canion3",
    "canion4",
    "canion4b",
    "canion5",
    "canion6",
    "canion7",
    "canion8",
    "canion8b",
    "canion9",
    "canion10",
    "ogro0",
    "ogro1",
    "ogro2",
    "ogro3",
    "ogro4",
    "baleia10",
    "baleia11",
    "baleia16",
    "baleia17",
    "mata4a",
    "mata4b",
    "mata5",
    "mata6",
    "mata11",
    "mata10",
    "mata8a",
    "mata8b",
    "terra1",
    "terra2",
    "savana0",
    "savana2",
    "savana3",
    "savana4",
    "savana7",
    "savana8",
    "savana9",
    "leao1",
    "leao2",
    "antigo0",
    "antigo1",
    "antigo2",
    "antigo3",
    "antigo4",
    "antigo5",
    "antigo6",
    "antigo7",
    "antigo8",
    "panorama0",
    "panorama1",
    "panorama2",
    "panorama3",
    "panorama4a",
    "panorama4b",
    "panorama6",
    "gelo3",
    "gelo4",
    "gelo5",
    "gelo6",
    "gelo7",
    "gelo8",
    "gelo12",
    "gelo13",
    "gelo14",
    "gelo15",
    "gelo18",
    "santuario1",
    "santuario2",
    "santuario3",
    "santuario4",
    "santuario5",
    "santuario6",
    "santuario7",
    "santuario8",
    "besouro1",
    "besouro2",
    "besouro3",
    "besouro4",
    "sucata1",
    "sucata2",
    "geko1",
    "geko2",
    "brinquedo1",
    "brinquedo2",
    "brinquedo3",
    "brinquedo4",
    "brinquedo5",
    "brinquedo6",
    "brinquedo7",
    "brinquedo8",
    "canion11",
    "nevoa1",
    "nevoa2",
    "nevoa3",
    "nevoa4",
    "nevoa5",
    "nevoa6",
    "nevoa7",
    "pantano1",
    "pantano2",
    "mansao02",
    "mansao11a",
    "mansao11b",
    "mansao12",
    "mansao13",
    "mansao14",
    "mansao15",
    "mansao16",
    "mansao17",
    "mansao18",
    "mansao22",
    "mansao23",
    "mansao24",
    "mansao25",
    "mansao26",
    "subsolo1",
    "lab1",
    "lab2",
    "lab3",
    "infinito01",
    "infinito02",
    "infinito03",
    "infinito04",
    "infinito05",
    "infinito06",
    "infinito07",
    "infinito08",
    "infinito09",
    "infinito10",
    "infinito11",
    "infinito12",
    "infinito13",
    "infinito14",
    "infinito15",
    "infinito16",
    "infinito17",
    "infinito98",
    "infinito99",
    "recuperacao",
    "interior02",
    "interior10",
    "interior12",
    "interior13",
    "despedida",
    "interior19",
    "interior05a",
    "interior05b",
    "interior20",
];
// Estados de um mapa não contam como áreas adicionais no Atlas.
pub const PRACA_CLINICA: usize = ARQS.len();
pub const ROCHA_FECHADA: usize = ARQS.len() + 1;
pub const CAIXA_TERRA: usize = ARQS.len() + 2;
pub const VILA_TESOUROS: usize = ARQS.len() + 3;
pub const PRACA_LOJA: usize = ARQS.len() + 4;
pub const PRACA_AMBAS: usize = ARQS.len() + 5;
pub const LOJA_INICIAL: usize = ARQS.len() + 6;
pub const LOJA_ESCADA: usize = ARQS.len() + 7;
pub const LOJA_CARTAS: usize = ARQS.len() + 8;
struct Cache {
    dir: std::path::PathBuf,
    areas: Vec<OnceLock<Option<Surface>>>,
}
pub struct Mundo(Arc<Cache>);
pub const SUBMARINO: usize = ARQS.len() + 9;
pub const CIRCULO_2: usize = ARQS.len() + 10;
pub const CIRCULO_3: usize = ARQS.len() + 11;
pub const REFORMA_TESOUROS: usize = ARQS.len() + 12;
pub const COLISEU: usize = ARQS.len() + 13;
pub const ARENA_CIDADE: usize = COLISEU + 1;
const PRACAS: usize = ARENA_CIDADE + 1;
const VILAS: usize = PRACAS + 28;
// A tabela TWNA usa uma sequência de três cultivadores, depois
// repete com o Expresso, a reforma e ambas as melhorias.
pub fn vila(estado: usize, tesouros: bool) -> usize {
    VILAS + estado + 12 * tesouros as usize
}
pub fn variante_vila(codigo: &str) -> Option<usize> {
    let n = codigo.strip_prefix("TWNA")?.parse::<usize>().ok()?;
    if codigo.len() != 6 || !(2..=13).contains(&n) {
        return None;
    }
    Some(vila(n - 2, false))
}
fn montar_vila(dir: &std::path::Path, estado: usize) -> Option<Surface> {
    let base = ["city", "despedida", "vila-tesouros", "reforma-tesouros"][estado / 6];
    let horta = ["horta-0", "horta-1", "horta-2"][estado % 3];
    let expresso = estado % 6 >= 3;
    let anexos = std::iter::once(horta).chain(expresso.then_some("expresso-externa"));
    // Faixas do gerador city.pond/woods. O anexo repõe as árvores
    // da borda, conservando a casa, o lago e a loja de tesouros.
    compor(dir, base, anexos, |i, x, y, z| {
        let plantacao = if z.is_infinite() {
            (15..41).contains(&i) || ((61..115).contains(&i) && x < 410.)
        } else {
            (41321..56595).contains(&i) || ((67837..80525).contains(&i) && x < 410.)
        };
        plantacao
            || (expresso
                && z > 0.21
                && ((x > 613. && y > 344. && y < 544.)
                    || (x > 567. && y > 462. && y < 525.)
                    || (x > 613. && y > 318. && y <= 344. && z > 20. && z.is_finite())))
    })
}

// O exterior da loja é alternativo à banca. As outras alas são
// independentes. Os quatro estados sem anexos já têm arquivo próprio.
pub fn praca(clinica: bool, loja: bool, arena: bool, restaurante: bool, banca: bool) -> usize {
    let estado = clinica as usize
        + 2 * loja as usize
        + 4 * arena as usize
        + 8 * restaurante as usize
        + 16 * (banca && !loja) as usize;
    match estado {
        0 => 2,
        1 => PRACA_CLINICA,
        2 => PRACA_LOJA,
        3 => PRACA_AMBAS,
        _ => PRACAS + estado - 4,
    }
}
#[cfg(test)]
pub fn praca_arena(clinica: bool, loja: bool) -> usize {
    praca(clinica, loja, true, false, false)
}
// A ordem dos oito estados de cada comércio é a do índice MAP.
// Os IDs 18..24 repetem o ciclo sem o ponto de venda inicial.
pub fn variante_praca(codigo: &str) -> Option<usize> {
    let n = codigo.strip_prefix("TWNB")?.parse::<usize>().ok()?;
    if codigo.len() != 6 || !(2..=24).contains(&n) {
        return None;
    }
    let i = if n >= 18 { n - 17 } else { (n - 2) % 8 };
    Some(praca(
        matches!(i, 2 | 3 | 5 | 6),
        (10..=17).contains(&n),
        matches!(i, 3 | 4 | 6 | 7),
        matches!(i, 1..=4),
        n <= 9,
    ))
}
impl Mundo {
    pub fn novo(d: &std::path::Path) -> Self {
        let cache = Arc::new(Cache {
            dir: d.to_owned(),
            areas: (0..VILAS + 24).map(|_| OnceLock::new()).collect(),
        });
        // A vila, a casa, a praça e o treino são os únicos cenários antecipados.
        // Se o sistema recusar a thread, o primeiro acesso ainda gera o cenário.
        for j in 0..2 {
            let mundo = Self(Arc::clone(&cache));
            let _ = std::thread::Builder::new().spawn(move || {
                for i in (j..4).step_by(2) {
                    mundo.aguardar(i);
                }
            });
        }
        Self(cache)
    }

    pub fn obter(&self, i: usize) -> Option<&Surface> {
        let area = self.0.areas.get(i)?;
        // Quem chega durante a renderização aguarda o mesmo resultado. Uma
        // falha também é definitiva para não tentar de novo a cada quadro.
        area.get_or_init(|| {
            if i >= VILAS {
                return std::panic::catch_unwind(|| montar_vila(&self.0.dir, i - VILAS))
                    .ok()
                    .flatten();
            }
            if i >= PRACAS {
                return std::panic::catch_unwind(|| montar_praca(&self.0.dir, i - PRACAS + 4))
                    .ok()
                    .flatten();
            }
            let nome = match i {
                PRACA_CLINICA => "praca-clinica",
                ROCHA_FECHADA => "tunel6-fechado",
                CAIXA_TERRA => "tunel5-caixa",
                VILA_TESOUROS => "vila-tesouros",
                PRACA_LOJA => "praca-loja",
                PRACA_AMBAS => "praca-loja-clinica",
                LOJA_INICIAL => "loja-inicial",
                LOJA_ESCADA => "loja-escada",
                LOJA_CARTAS => "loja-cartas",
                SUBMARINO => "baleia10-sub",
                CIRCULO_2 => "panorama6a",
                CIRCULO_3 => "panorama6b",
                REFORMA_TESOUROS => "reforma-tesouros",
                COLISEU => "coliseu",
                ARENA_CIDADE => "arena-cidade",
                _ => ARQS[i],
            };
            std::panic::catch_unwind(|| render(&self.0.dir, nome))
                .ok()
                .flatten()
        })
        .as_ref()
    }

    pub fn falhou(&self, i: usize) -> bool {
        match self.0.areas.get(i) {
            Some(area) => matches!(area.get(), Some(None)),
            None => true,
        }
    }

    pub fn aguardar(&self, i: usize) {
        let _ = self.obter(i);
    }
}

#[cfg(test)]
mod testes_cache {
    use super::*;

    #[test]
    fn carrega_sob_demanda_e_conserva_falhas() {
        // O caminho do próprio fonte nunca é uma pasta de recursos.
        let m = Mundo::novo(std::path::Path::new(file!()));
        for i in 0..4 {
            m.aguardar(i);
            assert!(m.falhou(i));
        }
        assert!(m.0.areas[4..].iter().all(|area| area.get().is_none()));
        assert!(!m.falhou(SUBMARINO));
        m.aguardar(SUBMARINO);
        assert!(m.falhou(SUBMARINO));
        assert!(m.obter(SUBMARINO).is_none());
        assert!(m.0.areas[4].get().is_none());
        m.aguardar(usize::MAX);
        assert!(m.falhou(usize::MAX));
        assert!(m.obter(usize::MAX).is_none());
    }

    #[test]
    fn reutiliza_a_mesma_superficie_entre_acessos() {
        let m = Mundo::novo(std::path::Path::new(file!()));
        let mapa = Surface {
            terreno: false,
            w: 1,
            h: 1,
            pixels: vec![0x554433],
            altura: vec![2],
        };
        assert!(m.0.areas[4].set(Some(mapa)).is_ok());
        let primeiro = m.obter(4).unwrap();
        m.aguardar(5);
        assert!(std::ptr::eq(primeiro, m.obter(4).unwrap()));
        assert!(!m.falhou(4));
    }
}
#[derive(Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}
impl Camera {
    pub fn nova(m: &Surface, p: (f32, f32), zoom: f32) -> Self {
        let x =
            (p.0 - W as f32 * 0.5 / zoom).clamp(0., (m.w as f32 * 0.25 - W as f32 / zoom).max(0.));
        let y =
            (p.1 - H as f32 * 0.57 / zoom).clamp(0., (m.h as f32 * 0.25 - H as f32 / zoom).max(0.));
        Self {
            x: (x * zoom).round() / zoom,
            y: (y * zoom).round() / zoom,
            zoom,
        }
    }
    pub fn tela(&self, p: (f32, f32)) -> (f32, f32) {
        ((p.0 - self.x) * self.zoom, (p.1 - self.y) * self.zoom)
    }
    pub fn pintar(&self, m: &Surface, t: &mut Tela) {
        let xs: Vec<usize> = (0..W)
            .map(|x| (((self.x + (x as f32 + 0.5) / self.zoom) * 4.) as usize).min(m.w - 1))
            .collect();
        for y in 0..H {
            let row = (((self.y + (y as f32 + 0.5) / self.zoom) * 4.) as usize).min(m.h - 1) * m.w;
            let k = y * W;
            for x in 0..W {
                let i = row + xs[x];
                t.px[k + x] = m.pixels[i] & 0xffffff;
                t.z[k + x] = m.altura[i] as f32;
            }
        }
    }
}

include!("equipamento_ginasio.rs");
include!("pedra_tunel.rs");
include!("submarino.rs");
