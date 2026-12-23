//! Malhas de personagens em coordenadas da ilha. Cada faixa ATC traz matrizes
//! articuladas, deformações locais de pele e a sequência de expressões.
use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};
type V = [f32; 3];
type Mat = [f32; 12];
pub(crate) const DISTRACAO: u8 = 19;
// Canal virtual dos chutes 44 e 48. O clipe MMD 44 é uma queda.
pub(crate) const CHUTE: u8 = 253;
// O parceiro Ninjamon 58 conhece ambos os golpes e usa clipes diferentes.
pub(crate) const FERRAO: u8 = 252;
// Canal de renderização distinto do clipe inicial 46 de cada espécie.
pub(crate) const MEGATON: u8 = 251;
// O canal de Ice Statue não é o gesto MMD 17.
pub(crate) const ESTATUA: u8 = 250;
// Megalo Spark. O MMD 11 continua sendo um gesto de campo.
pub(crate) const MEGALO: u8 = 249;
// Odor Spray e Water Blit. ID da espécie, clipe MMD e amostras.
pub(crate) const ODOR: u8 = 248;
pub(crate) const AGUA: u8 = 247;
pub(crate) const MAGMA: u8 = 246;
pub(crate) const PERFUME: u8 = 245;
pub(crate) const NUVEM: u8 = 243;
// Power Crane apenas em Campo. Em Encontro, 220 pertence ao berço.
pub(crate) const GUINDASTE: u8 = 220;
pub(crate) const CLIPES_GUINDASTE: [[u32; 3]; 9] = [
    [12, 52, 41], [13, 54, 61], [28, 49, 59], [40, 52, 61], [41, 51, 61],
    [54, 51, 61], [64, 51, 61], [92, 48, 61], [161, 46, 61],
];
// Só em Campo. Em Encontro o canal 221 pertence à eclosão.
// A tabela abrange o Monte, que já tem as poses de 136 e 174.
pub(crate) const MELTDOWN: u8 = 221;
pub(crate) const CLIPES_MELTDOWN: [[u32; 3]; 11] = [
    [5, 52, 57], [12, 48, 61], [21, 52, 61], [36, 52, 49], [47, 50, 61],
    [56, 53, 86], [59, 50, 74], [88, 49, 61], [113, 47, 49], [136, 47, 61],
    [174, 46, 86],
];
// Em Encontro, 222 continua reservado à eclosão do parceiro.
pub(crate) const AURORA: u8 = 222;
pub(crate) const CLIPES_AURORA: [[u32; 3]; 9] = [
    [23, 54, 63], [24, 54, 63], [35, 54, 71], [52, 52, 61], [61, 52, 65],
    [66, 50, 71], [108, 51, 63], [112, 47, 65], [115, 49, 71],
];
pub(crate) const ARREMESSO: u8 = 223;
// Poop Spd Toss (50) e Rnd Spd Toss (54) têm clipes distintos.
pub(crate) const CLIPES_ARREMESSO: [[u32; 3]; 4] = [
    [11, 48, 30], [39, 48, 31], [53, 51, 31], [87, 48, 30],
];
pub(crate) const LAGRIMA: u8 = 224;
// Tear Drop. O código da missão do Digitamamon (174) não é o da espécie (56).
pub(crate) const CLIPES_LAGRIMA: [[u32; 3]; 13] = [
    [10, 51, 23], [23, 48, 21], [24, 48, 21], [35, 48, 29], [46, 50, 17],
    [49, 46, 23], [56, 59, 30], [61, 46, 23], [81, 48, 21], [86, 49, 17],
    [91, 48, 29], [109, 46, 25], [110, 46, 33],
];
pub(crate) const TREMAR: u8 = 225;
// Tremar. A numeração de cada canal segue a ficha do disco.
pub(crate) const CLIPES_TREMAR: [[u32; 3]; 25] = [
    [8, 53, 47], [12, 51, 35], [13, 51, 51], [14, 51, 41], [17, 51, 49],
    [26, 51, 35], [27, 51, 51], [34, 53, 31], [38, 51, 33], [40, 49, 51],
    [42, 51, 25], [47, 53, 41], [48, 51, 31], [50, 47, 35], [63, 51, 31],
    [65, 51, 25], [68, 48, 35], [79, 50, 33], [82, 49, 49], [88, 52, 41],
    [113, 49, 35], [132, 48, 47], [139, 48, 49], [154, 48, 31], [158, 49, 33],
];
pub(crate) const TEMPESTADE: u8 = 226;
// Confused Storm. A ficha conserva o número de clipe mesmo quando a animação é compartilhada.
pub(crate) const CLIPES_TEMPESTADE: [[u32; 3]; 18] = [
    [7, 54, 33], [14, 58, 71], [20, 54, 71], [31, 52, 71], [33, 54, 60],
    [45, 51, 69], [50, 54, 85], [55, 56, 71], [56, 57, 81], [59, 57, 70],
    [61, 55, 39], [85, 50, 71], [95, 51, 85], [112, 49, 81], [131, 47, 33],
    [168, 49, 85], [173, 48, 71], [174, 48, 81],
];
pub(crate) const VENENO: u8 = 227;
// Poison Powder. EKUW segue KUWA e EPAL compartilha o bloco de PALM.
pub(crate) const CLIPES_VENENO: [[u32; 3]; 18] = [
    [10, 50, 43], [19, 55, 43], [24, 47, 47], [25, 50, 41], [32, 51, 41],
    [35, 47, 51], [46, 48, 41], [51, 54, 43], [55, 52, 37], [58, 54, 45],
    [60, 58, 43], [74, 48, 41], [77, 50, 41], [86, 48, 41], [91, 47, 51],
    [99, 50, 41], [164, 47, 41], [169, 50, 43],
];
pub(crate) const ESTATICA: u8 = 228;
// Static Elect. Oito atores usam o clipe 46 do ATC. SIMA e UNIM compartilham o 49.
pub(crate) const CLIPES_ESTATICA: [[u32; 3]; 21] = [
    [4, 46, 31], [7, 49, 31], [14, 54, 21], [18, 49, 39], [20, 49, 17],
    [32, 46, 27], [33, 49, 38], [37, 46, 30], [40, 50, 23], [48, 54, 21],
    [50, 49, 21], [59, 51, 25], [63, 54, 21], [75, 49, 38], [83, 46, 31],
    [89, 49, 19], [95, 47, 21], [107, 46, 30], [128, 46, 31], [140, 46, 39],
    [152, 46, 27],
];
pub(crate) const LASER: u8 = 229;
// Heat Laser. MTGR usa o clipe 46 do ATC, EMER compartilha MERA e CLEA compartilha TOYA.
pub(crate) const CLIPES_LASER: [[u32; 3]; 17] = [
    [3, 49, 31], [5, 50, 41], [7, 48, 41], [9, 50, 41], [12, 46, 41],
    [17, 47, 31], [21, 50, 41], [36, 50, 47], [45, 47, 21], [47, 48, 41],
    [56, 50, 40], [69, 49, 45], [84, 49, 31], [88, 47, 41], [98, 49, 31],
    [101, 47, 45], [133, 47, 41],
];
pub(crate) const FURACAO: u8 = 233;
// Hurricane. EAIR reutiliza o clipe de missão 48, BIRD e EBIR partilham matrizes e pele.
pub(crate) const CLIPES_FURACAO: [[u32; 3]; 19] = [
    [7, 55, 65], [19, 50, 79], [20, 55, 81], [21, 55, 74], [33, 55, 81],
    [37, 52, 80], [45, 52, 81], [50, 55, 101], [55, 57, 101], [56, 58, 73],
    [59, 58, 74], [61, 56, 81], [66, 48, 100], [85, 51, 81], [89, 51, 41],
    [102, 48, 91], [106, 51, 74], [131, 48, 65], [143, 48, 74],
];
pub(crate) const FEIXE: u8 = 234;
// Prominence Beam. HKAB, VARM, GARD, EKAB e EBIR usam o primeiro ataque do ATC.
pub(crate) const CLIPES_FEIXE: [[u32; 3]; 17] = [
    [5, 49, 41], [7, 47, 41], [8, 47, 45], [9, 49, 41], [19, 47, 45],
    [21, 49, 42], [36, 49, 43], [47, 47, 43], [56, 49, 52], [59, 47, 55],
    [60, 46, 45], [88, 46, 43], [92, 46, 41], [104, 47, 41], [106, 47, 42],
    [141, 46, 45], [143, 46, 42],
];
pub(crate) const MERGULHO: u8 = 235;
// Buster Dive. Inclui os seis clipes de missão e os dois primeiros ataques do ATC.
pub(crate) const CLIPES_MERGULHO: [[u32; 3]; 33] = [
    [8, 52, 47], [12, 50, 47], [13, 50, 51], [14, 50, 41], [22, 50, 47],
    [26, 50, 45], [27, 50, 51], [31, 48, 45], [34, 52, 45], [38, 50, 51],
    [40, 48, 49], [41, 47, 69], [42, 50, 81], [48, 50, 41], [60, 50, 47],
    [63, 50, 41], [65, 50, 81], [68, 47, 51], [70, 47, 35], [72, 50, 45],
    [76, 49, 61], [79, 49, 51], [90, 47, 69], [96, 48, 45], [105, 47, 47],
    [132, 47, 47], [136, 49, 47], [137, 47, 51], [144, 46, 47], [148, 48, 45],
    [149, 46, 51], [151, 47, 45], [162, 47, 81],
];
pub(crate) const AGULHA: u8 = 236;
// Ice Needle. Espécie, canal de ataque lógico e amostras.
// A ficha 71 já contém o canal 46 no próprio ATC.
pub(crate) const CLIPES_AGULHA: [[u32; 3]; 17] = [
    [4, 49, 21], [10, 53, 23], [22, 53, 19], [23, 50, 21], [24, 50, 23],
    [35, 50, 31], [49, 48, 22], [52, 49, 25], [57, 49, 29], [61, 48, 23],
    [71, 46, 25], [72, 47, 21], [93, 48, 29], [94, 48, 19], [101, 50, 27],
    [104, 52, 17], [108, 48, 21],
];
pub(crate) const GIRO: u8 = 237;
// Spinning Shot. Espécie, canal de ataque lógico e amostras.
// O instrutor 169 usa os quadros do 51/49 no seu canal lógico 48.
pub(crate) const CLIPES_GIRO: [[u32; 3]; 25] = [
    [5, 57, 37], [6, 54, 41], [7, 53, 41], [20, 53, 41], [21, 54, 41],
    [31, 51, 41], [33, 53, 59], [37, 50, 42], [42, 55, 41], [45, 50, 49],
    [50, 53, 49], [51, 49, 41], [55, 55, 35], [56, 55, 48], [59, 55, 41],
    [65, 55, 41], [67, 48, 61], [85, 49, 41], [95, 50, 49], [96, 51, 41],
    [102, 47, 61], [106, 50, 41], [151, 49, 41], [162, 49, 41], [169, 48, 41],
];
pub(crate) const VENTO: u8 = 238;
// Wind Cutter. Espécie, clipe MMD e número de amostras.
pub(crate) const CLIPES_VENTO: [[u32; 3]; 20] = [
    [7, 52, 27], [18, 52, 27], [19, 49, 31], [20, 52, 31], [21, 53, 21],
    [31, 50, 31], [33, 52, 35], [37, 49, 35], [45, 49, 21], [50, 52, 25],
    [51, 48, 31], [55, 54, 21], [59, 54, 21], [61, 54, 29], [67, 47, 35],
    [89, 50, 21], [95, 49, 25], [96, 50, 31], [106, 49, 21], [151, 48, 31],
];
pub(crate) const INVERNO: u8 = 239;
// Winter Blast. Espécie, clipe MMD e número de amostras.
pub(crate) const CLIPES_INVERNO: [[u32; 3]; 22] = [
    [4, 51, 51], [10, 55, 53], [22, 55, 59], [23, 53, 41], [24, 53, 51],
    [26, 56, 51], [35, 53, 51], [37, 54, 55], [49, 51, 52], [52, 51, 51],
    [54, 49, 51], [57, 51, 51], [61, 51, 53], [64, 49, 51], [71, 48, 31],
    [80, 52, 41], [101, 51, 45], [103, 50, 41], [105, 51, 59], [108, 50, 41],
    [110, 49, 45], [112, 48, 53],
];
pub(crate) const GIGA: u8 = 242;
// Giga Freeze. Número da espécie, clipe MMD e número de amostras.
pub(crate) const CLIPES_GIGA: [[u32; 3]; 31] = [
    [4, 48, 41], [6, 56, 41], [10, 52, 41], [22, 52, 45], [23, 49, 41],
    [24, 49, 41], [26, 54, 41], [35, 49, 51], [37, 53, 45], [49, 47, 41],
    [52, 48, 41], [54, 48, 45], [57, 48, 41], [61, 47, 41], [64, 48, 45],
    [66, 49, 41], [72, 46, 41], [80, 51, 41], [93, 47, 41], [94, 47, 41],
    [100, 49, 41], [101, 49, 41], [103, 49, 41], [104, 51, 41], [105, 49, 45],
    [107, 50, 45], [110, 47, 41], [112, 46, 41], [130, 51, 41], [144, 48, 45],
    [172, 47, 45],
];
// Electric Cloud. Yanmamon (67) usa o terceiro canal original do ATC.
pub(crate) const CLIPES_NUVEM: [[u32; 3]; 21] = [
    [4, 47, 37], [6, 53, 31], [7, 51, 33], [14, 56, 19], [18, 51, 36],
    [20, 51, 31], [32, 48, 33], [33, 51, 40], [37, 48, 45], [41, 49, 37],
    [45, 48, 21], [50, 51, 35], [59, 53, 31], [67, 46, 39], [75, 51, 40],
    [83, 47, 37], [95, 48, 35], [107, 48, 45], [128, 47, 37], [140, 48, 36],
    [152, 47, 33],
];
// Rnd Spd Toss. O clipe de Nanimon neste canal é o 54, o do 11 é o 51.
pub(crate) const TOSS: u8 = 244;
pub(crate) const CLIPES_TOSS: [[u32; 3]; 5] = [
    [11, 51, 47], [39, 51, 45], [53, 54, 47], [73, 48, 45], [87, 50, 47],
];
pub(crate) const CLIPES_PERFUME: [[u32; 3]; 20] = [
    [10, 49, 33], [19, 54, 33], [24, 46, 29], [25, 49, 27], [28, 48, 31],
    [35, 46, 31], [38, 55, 31], [46, 47, 27], [51, 53, 33], [55, 51, 29],
    [57, 47, 29], [58, 53, 29], [60, 57, 33], [77, 49, 27], [86, 47, 27],
    [91, 46, 31], [99, 49, 27], [111, 49, 26], [141, 48, 29], [175, 48, 29],
];
pub(crate) const CLIPES_MAGMA: [[u32; 3]; 23] = [
    [3, 48, 41], [5, 48, 41], [9, 48, 45], [10, 47, 49], [21, 48, 44],
    [22, 48, 41], [34, 47, 41], [36, 48, 41], [56, 48, 43], [58, 47, 41],
    [59, 46, 48], [69, 48, 43], [80, 47, 43], [84, 48, 41], [89, 47, 41],
    [97, 47, 43], [98, 48, 41], [101, 46, 43], [113, 46, 35], [129, 46, 41],
    [133, 46, 45], [154, 46, 41], [175, 46, 41],
];
pub(crate) const CLIPES_AGUA: [[u32; 3]; 20] = [
    [4, 50, 31], [10, 54, 31], [23, 51, 31], [24, 51, 31], [25, 52, 31],
    [35, 51, 37], [46, 51, 31], [49, 49, 33], [52, 50, 35], [57, 50, 33],
    [61, 49, 31], [78, 48, 35], [81, 49, 31], [83, 48, 31], [86, 50, 31],
    [91, 49, 37], [109, 47, 35], [110, 48, 33], [128, 48, 31], [164, 48, 31],
];
pub(crate) const CLIPES_ODOR: [[u32; 3]; 6] = [
    [11, 47, 46], [39, 47, 41], [53, 50, 49],
    [73, 46, 41], [87, 47, 46], [135, 46, 46],
];

pub struct Atores {
    dir: PathBuf,
    cache: Mutex<VecDeque<Arc<Modelo>>>,
    // O catálogo tem cache próprio. Lutar e explorar não carregam a malha de alta.
    visor: Option<Box<Atores>>,
    alta: bool,
}
struct Modelo {
    id: u32,
    centro: V,
    diametro: f32,
    porte: (f32, f32),
    luta: [OnceLock<[f32; 4]>; 2],
    y_visor: [OnceLock<f32>; 3],
    encontro: OnceLock<Option<FaixasExtras>>,
    brinquedos: OnceLock<Option<FaixasExtras>>,
    cuidados: OnceLock<Option<FaixasExtras>>,
    berco: OnceLock<Option<FaixasExtras>>,
    comemoracao: OnceLock<Option<FaixasExtras>>,
    monte: OnceLock<Option<FaixasExtras>>,
    ginasio: OnceLock<Option<FaixasExtras>>,
    chute: OnceLock<Option<FaixasExtras>>,
    ferrao: OnceLock<Option<FaixasExtras>>,
    megaton: OnceLock<Option<FaixasExtras>>,
    estatua: OnceLock<Option<FaixasExtras>>,
    megalo: OnceLock<Option<FaixasExtras>>,
    odor: OnceLock<Option<FaixasExtras>>,
    agua: OnceLock<Option<FaixasExtras>>,
    magma: OnceLock<Option<FaixasExtras>>,
    perfume: OnceLock<Option<FaixasExtras>>,
    toss: OnceLock<Option<FaixasExtras>>,
    nuvem: OnceLock<Option<FaixasExtras>>,
    giga: OnceLock<Option<FaixasExtras>>,
    inverno: OnceLock<Option<FaixasExtras>>,
    vento: OnceLock<Option<FaixasExtras>>,
    giro: OnceLock<Option<FaixasExtras>>,
    agulha: OnceLock<Option<FaixasExtras>>,
    guindaste: OnceLock<Option<FaixasExtras>>,
    lagrima: OnceLock<Option<FaixasExtras>>,
    meltdown: OnceLock<Option<FaixasExtras>>,
    aurora: OnceLock<Option<FaixasExtras>>,
    arremesso: OnceLock<Option<FaixasExtras>>,
    tremar: OnceLock<Option<FaixasExtras>>,
    tempestade: OnceLock<Option<FaixasExtras>>,
    veneno: OnceLock<Option<FaixasExtras>>,
    estatica: OnceLock<Option<FaixasExtras>>,
    laser: OnceLock<Option<FaixasExtras>>,
    furacao: OnceLock<Option<FaixasExtras>>,
    feixe: OnceLock<Option<FaixasExtras>>,
    mergulho: OnceLock<Option<FaixasExtras>>,
    mansao: OnceLock<Option<FaixasExtras>>,
    resposta_besouro: OnceLock<Option<FaixasExtras>>,
    resposta_koda: OnceLock<Option<FaixasExtras>>,
    resposta_canion: OnceLock<Option<FaixasExtras>>,
    queda: OnceLock<Option<FaixasExtras>>,
    corrida: OnceLock<Option<FaixasExtras>>,
    whamon: OnceLock<Option<FaixasExtras>>,
    ogremon: OnceLock<Option<FaixasExtras>>,
    fatorial: OnceLock<Option<FaixasExtras>>,
    kokatorimon: OnceLock<Option<FaixasExtras>>,
    rostos: OnceLock<Option<RostosPatamon>>,
    curling: OnceLock<Option<FaixasExtras>>,
    distracao: OnceLock<Option<FaixasExtras>>,
    reacao: OnceLock<Option<FaixasExtras>>,
    largura: usize,
    tintas: Vec<[u8; 4]>,
    atlas: Vec<Vec<u8>>,
    quadros: [usize; 3],
    expressoes: Vec<u8>,
    partes: Vec<Parte>,
}

#[derive(Clone, Copy, PartialEq)]
enum Projecao {
    Campo(f32),
    Pista,
    Encontro,
    Estatua,
    Retrato,
    Comparacao,
    Batalha,
}

const ANGULO_LUTA: f32 = 1.12;
const INCLINACAO: (f32, f32) = (0.989, 0.148);

// A pele de algumas peças muda em cada quadro, inclusive no primeiro.
// A régua deve medir a mesma posição que o rasterizador recebe.
fn posicao(v: &Vertice, pose: &Pose) -> V {
    let p = v.flex.map_or(v.p, |i| {
        std::array::from_fn(|j| pose.pele[i][j] as f32 / 32.)
    });
    let m = pose.matriz;
    std::array::from_fn(|j| {
        let k = j * 4;
        m[k] * p[0] + m[k + 1] * p[1] + m[k + 2] * p[2] + m[k + 3]
    })
}
struct Parte {
    base: Vec<Vertice>,
    indices: Vec<u16>,
    poses: Vec<Pose>,
}
struct Pose {
    matriz: Mat,
    pele: Vec<[i16; 6]>,
}
impl Pose {
    fn ler(d: &mut Dados<'_>, nf: usize) -> Option<Self> {
        let mat = d.ler(48)?;
        let matriz = std::array::from_fn(|i| real(mat, i * 4));
        let pele = d
            .ler(nf * 12)?
            .chunks_exact(12)
            .map(|p| std::array::from_fn(|k| i16::from_le_bytes([p[2 * k], p[2 * k + 1]])))
            .collect();
        Some(Self { matriz, pele })
    }
}
struct FaixasExtras {
    quadros: [usize; 3],
    expressoes: Vec<u8>,
    atlas: Vec<Vec<u8>>,
    poses: Vec<Pose>,
    ciclo: Option<(usize, usize)>,
}

// As expressões de EPAT são geométricas. Só a região dos olhos e da
// boca muda, sem alterar o ATC compartilhado com a batalha e o visor.
struct RostosPatamon {
    inicio: usize,
    rostos: [Vec<(V, V)>; 2],
}
impl RostosPatamon {
    fn carregar(m: &Modelo) -> Option<Self> {
        let mut d = Dados(include_bytes!("../recursos/dados/faces-patamon.dat"));
        if m.id != 151
            || d.ler(4)? != b"PFE1"
            || d.tamanho(65535)? != 151
            || d.tamanho(128)? != 1
        {
            return None;
        }
        let vertices = m.partes.get(1)?.base.len();
        if d.tamanho(65535)? != vertices {
            return None;
        }
        let inicio = d.tamanho(vertices)?;
        let n = d.tamanho(vertices - inicio)?;
        if n == 0 || d.0.len() != n * 24 {
            return None;
        }
        let rostos = std::array::from_fn(|i| {
            d.0[i * n * 12..(i + 1) * n * 12]
                .chunks_exact(12)
                .map(|b| {
                    let v = |k: usize| i16::from_le_bytes([b[2 * k], b[2 * k + 1]]) as f32;
                    (
                        std::array::from_fn(|k| v(k) / 32.),
                        std::array::from_fn(|k| v(k + 3) / 32767.),
                    )
                })
                .collect()
        });
        Some(Self { inicio, rostos })
    }

    fn rosto(&self, quadro: f32) -> &[(V, V)] {
        &self.rostos[(12.0..54.0).contains(&quadro) as usize]
    }
}

// EDOR tem pivôs próprios e pele contínua no dorso. Cada quadro novo
// contém as 19 peças e os 5 ossos que deformam a malha da primeira peça.
// Pálpebras e pesos são comuns a todos os quadros.
struct QuadroEdor {
    matrizes: Option<[Mat; 24]>,
    pesos: &'static [u8],
    olhos: &'static [u8],
    fechar: f32,
    atc: (usize, f32),
}
impl QuadroEdor {
    fn ler(m: &Modelo, clipe: u8, q: f32) -> Option<Self> {
        let mut d = Dados(include_bytes!("../recursos/dados/poses-drimogemon.dat"));
        if m.id != 158 || m.partes.len() != 19 || m.quadros != [21, 29, 21]
            || m.partes[0].base.len() != 24486 || m.partes[0].poses[0].pele.len() != 15052
            || d.ler(4)? != b"DRI2"
        {
            return None;
        }
        for campo in [158, 19, 25, 55, 65, 20362, 2958, 15052] {
            if d.tamanho(65535)? != campo {
                return None;
            }
        }
        let olhos = d.ler(2958 * 6)?;
        let pesos = d.ler(15052 * 20)?;
        let formas = d.ler(145 * 24 * 48)?;
        if !d.0.is_empty() || !q.is_finite() {
            return None;
        }
        // O laço de sono do disco retorna em 40, antes da cauda da faixa.
        // Reaproveitar o repouso e a marcha do ATC no relógio de 20 Hz.
        let (inicio, periodo, atc) = match clipe {
            4 => (Some(0), 24., 0),
            28 => (Some(25), 40., 0),
            29 => (Some(80), 64., 0),
            2 => (None, 28., 1),
            _ => (None, 20., 0),
        };
        let q = q.max(0.).rem_euclid(periodo);
        let fechar = match (clipe, q as usize) {
            (28, 0..=9 | 20..=29) | (0, 9..=11) => 0.945,
            (28, _) | (0, 7..=8 | 12..=13) => 0.42,
            _ => 0.,
        };
        let matrizes = inicio.map(|inicio: usize| {
            let frame = (inicio + q as usize) * 24 * 48;
            std::array::from_fn(|j| std::array::from_fn(|i| {
                let off = frame + j * 48 + 4 * i;
                let a = real(formas, off);
                a + (real(formas, off + 24 * 48) - a) * q.fract()
            }))
        });
        Some(Self {
            matrizes,
            pesos,
            olhos,
            fechar,
            atc: (atc, if inicio.is_none() { q } else { 0. }),
        })
    }

    fn deformar(&self, ossos: &[Mat; 24], i: usize, v: &Vertice) -> (V, V) {
        let mut m = [0.; 12];
        for j in 0..5 {
            let w = real(self.pesos, i * 20 + j * 4);
            if w != 0. {
                for (x, t) in m.iter_mut().zip(ossos[19 + j]) {
                    *x += w * t;
                }
            }
        }
        let produto = |k: usize, a: V| m[k] * a[0] + m[k+1] * a[1] + m[k+2] * a[2];
        let p = std::array::from_fn(|j| produto(4*j, v.p) + m[4*j+3]);
        let n: V = std::array::from_fn(|j| produto(4*j, v.n));
        let r = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(0.000001);
        (p, n.map(|x| x/r))
    }

    fn piscar(&self, i: usize, p: V) -> V {
        if self.fechar == 0. || !(20362..23320).contains(&i) {
            return p;
        }
        std::array::from_fn(|j| {
            let k = (i - 20362) * 6 + 2 * j;
            let x = i16::from_le_bytes([self.olhos[k], self.olhos[k+1]]) as f32 / 32.;
            p[j] + self.fechar * (x - p[j])
        })
    }
}

impl FaixasExtras {
    fn fatorial(m: &Modelo, dir: &Path) -> Option<Self> {
        let f = Self::suplemento(m, dir, "dados/poses-fatorial.dat", b"FAT1")?;
        match (m.id, f.quadros) {
            (1..=61 | 63..=65, [a, b, 0]) if a > 1 && b > 1 => Some(f),
            (135, [0, 0, 70]) | (161, [0, 0, 37]) => Some(f),
            _ => None,
        }
    }

    // MIST03. Um gesto de FC ou os três ataques não presentes no 168.atc.
    fn kokatorimon(m: &Modelo, dir: &Path) -> Option<Self> {
        let f = Self::suplemento(m, dir, "dados/poses-kokatorimon.dat", b"KOK1")?;
        match (m.id, f.quadros) {
            (1..=61 | 63..=65, [25..=67, 0, 0]) => Some(f),
            (168, [49, 27, 71]) if f.atlas.len() == 3 && m.partes.len() == 19 => Some(f),
            _ => None,
        }
    }

    // GCAN11. EMNO da filial que o treinador já abriu, com o
    // segundo mapa de expressão ativado no quadro 37.
    fn monochromon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 165 || m.partes.len() != 20 || m.quadros != [48,25,20] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-monochromon.dat", b"MNO1")?;
        (f.quadros == [41,0,0] && f.atlas.len() == 2).then_some(f)
    }

    // EVEG 147. O salto #28 não faz parte da marcha ATC nem da corrida SHL1.
    fn vegiemon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 147 || m.partes.len() != 14 || m.quadros != [17,17,17] {
            return None;
        }
        let f = Self::suplemento(m,dir,"dados/poses-vegiemon.dat",b"VEG1")?;
        (f.quadros==[25,0,0] && f.atlas.len()==1).then_some(f)
    }

    fn monte(m: &Modelo, dir: &Path) -> Option<Self> {
        let (partes, atc, extra, atlas) = match m.id {
            130 => (19, [21,17,23], [41,23,123], 4),
            131 => (16, [21,31,27], [21,25,162], 4),
            136 => (22, [19,21,39], [39,61,98], 4),
            138 => (6, [25,21,22], [2,0,0], 1),
            0 => (14, [21,21,21], [49,0,0], 8),
            115 => (30, [19,21,31], [82,82,238], 2),
            116 => (15, [23,25,81], [51,0,0], 1),
            117 => (15, [31,21,51], [68,0,0], 1),
            174 => (10, [25,15,86], [51,165,137], 11),
            172 => (23, [27,25,33], [33,45,152], 3),
            _ => return None,
        };
        if m.partes.len()!=partes || m.quadros!=atc {return None;}
        let f=if matches!(m.id,115..=117 | 174) {
            Self::suplemento(m,dir,"dados/poses-desfecho.dat",b"DFE1")?
        }else if m.id==172 {
            Self::suplemento(m,dir,"dados/poses-megadramon.dat",b"MGD1")?
        }else{
            Self::suplemento(m,dir,"dados/poses-guardioes.dat",b"MNT1")?
        };
        (f.quadros==extra && f.atlas.len()==atlas).then_some(f)
    }

    // A cela utiliza o mesmo EBAK da floresta e a chave usa o treinador.
    // Manter o suplemento independente para não contaminar o cache de outros eventos.
    fn mansao(m:&Modelo,dir:&Path)->Option<Self>{
        let (partes,atc,extra,atlas)=match m.id {
            148=>(20,[17,25,35],[2,71,178],4),
            90=>(7,[17,17,25],[25,69,102],4),
            177=>(23,[46,25,29],[2,45,75],6),
            157=>(8,[61,22,30],[2,0,0],1),
            6=>(19,[21,17,21],[41,0,0],1),
            0=>(14,[21,21,21],[15,0,0],2),
            _=>return None,
        };
        if m.partes.len()!=partes || m.quadros!=atc {return None;}
        let f=Self::suplemento(m,dir,"dados/poses-skullgreymon.dat",b"SKU1")?;
        (f.quadros==extra && f.atlas.len()==atlas).then_some(f)
    }

    // EYUK em FRZL18. Sua reação ao convite é o clipe 11 do encontro.
    fn frigimon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 145 || m.partes.len() != 12 || m.quadros != [17, 21, 17] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-frigimon.dat", b"FRI1")?;
        (f.quadros == [41, 0, 0] && f.atlas.len() == 4).then_some(f)
    }

    // EMOJ não usa o mesmo conjunto de animações da espécie jogável, MOJA.
    fn mojyamon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 170 || m.partes.len() != 15 || m.quadros != [17,17,27] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-mojyamon.dat", b"MOJ1")?;
        (f.quadros == [43,45,61] && f.atlas.len() == 2).then_some(f)
    }

    fn raro(m: &Modelo, dir: &Path) -> Option<Self> {
        let (n,base,quadros,cores)=match m.id {
            173 => (16,[17,17,17],[17,41,122],10),
            137 => (13,[17,15,21],[15,51,168],8),
            149 => (12,[17,15,51],[41,37,108],6),
            _ => return None,
        };
        if m.partes.len()!=n || m.quadros!=base {return None;}
        let f=Self::suplemento(m,dir,"dados/poses-raros.dat",b"RAR1")?;
        (f.quadros==quadros && f.atlas.len()==cores).then_some(f)
    }

    // EGAR em FRZL08. #0 e #2 estão em 144.atc e #4 no banco SHL1.
    fn garurumon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 144 || m.partes.len() != 20 || m.quadros != [19,17,47] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-garurumon.dat", b"GAR1")?;
        (f.quadros == [55,45,78] && f.atlas.len() == 3).then_some(f)
    }

    // EVED 150. VEDA empresta #22 no mesmo TMD, esqueleto e atlas de repouso.
    fn vademon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 150 || m.partes.len() != 10 || m.quadros != [33,23,37] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-vademon.dat", b"VAD1")?;
        (f.quadros == [33,21,0] && f.atlas.len() == 1).then_some(f)
    }

    // EETE é o NPC do encontro. O parceiro 42 conserva a própria malha.
    fn etemon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 162 || m.partes.len() != 19 || m.quadros != [17,17,21] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-etemon.dat", b"ETE1")?;
        (f.quadros == [29,41,193] && f.atlas.len() == 1).then_some(f)
    }

    // ELEO 166. Repouso e marcha já estão no ATC, corrida em SHL1.
    fn leomon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 166 || m.partes.len() != 21 || m.quadros != [17, 17, 15] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-leomon.dat", b"LEO1")?;
        (f.quadros == [45, 17, 34] && f.atlas.len() == 1).then_some(f)
    }

    // EIGA #28, #47 e #48+#49. O repouso, a marcha e #46 já estão em
    // 175.atc, e #4 usa o banco de corrida. O parceiro 58 conserva seu ATC.
    fn ninjamon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 175 || m.partes.len() != 13 || m.quadros != [17, 15, 41] {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-ninjamon.dat", b"NIN1")?;
        (f.quadros == [35, 31, 70] && f.atlas.len() == 7).then_some(f)
    }

    // EOGR em TUNN02. Apenas os quatro gestos no túnel. Marcha, corrida
    // e os dois AGUM caídos vêm do ATC e dos bancos do cânion.
    fn ogremon(m: &Modelo, dir: &Path) -> Option<Self> {
        if m.id != 154 || m.partes.len() != 16 {
            return None;
        }
        let f = Self::suplemento(m, dir, "dados/poses-ogremon.dat", b"OGR1")?;
        (f.quadros == [17, 27, 94] && f.atlas.len() == 4).then_some(f)
    }

    // Apenas os dois gestos ausentes nos bancos anteriores. O canal 1
    // contém o clipe completo. A raiz é posicionada pela cena.
    fn whamon(m: &Modelo) -> Option<Self> {
        let (partes, atlas) = match m.id {
            0 => (14, 3),
            146 => (8, 1),
            _ => return None,
        };
        let mut d = Dados(WHA.get(4 + (41 + 39) * 4..)?);
        if !WHA.starts_with(b"WHA1") || partes != m.partes.len() {
            return None;
        }
        for _ in 0..2 {
            let n = d.tamanho(200_000)?;
            let mut b = Dados(d.ler(n)?);
            if b.tamanho(180)? == m.id as usize {
                let f = Self::bloco(m, b, false, true)?;
                return (f.quadros == [0, 41, 0] && f.atlas.len() == atlas).then_some(f);
            }
        }
        None
    }

    // GCAN. Os dados CAN1 sem mudanças de expressão só contêm matrizes.
    fn canion(m: &Modelo) -> Option<Self> {
        let mut banco = Dados(include_bytes!("../recursos/dados/poses-canion.dat"));
        if banco.ler(4)? != b"CAN1" {
            return None;
        }
        let mut d = loop {
            let n = banco.tamanho(1_000_000)?;
            let mut bloco = Dados(banco.ler(n)?);
            if bloco.tamanho(65535)? == m.id as usize {
                break bloco;
            }
        };
        if m.id == 0 {
            let c = Self::bloco(m, d, false, true)?;
            return (c.quadros == [13, 17, 42] && c.atlas.len() == 8).then_some(c);
        }
        if d.tamanho(128)? != m.partes.len() {
            return None;
        }
        let quadros = [d.tamanho(512)?, d.tamanho(512)?, d.tamanho(512)?];
        match (m.id, quadros) {
            (3, [13, 0, 0]) | (154, [21, 31, 0]) | (143, [29, 24, 86]) => {}
            _ => return None,
        }
        let total = quadros.iter().sum::<usize>();
        let mut poses = Vec::with_capacity(total * m.partes.len());
        for _ in 0..total {
            for p in &m.partes {
                let mut pose = Pose::ler(&mut d, 0)?;
                // As pálpebras de EOGR não mudam nestes dois clipes.
                pose.pele = p.poses.first()?.pele.clone();
                poses.push(pose);
            }
        }
        if !d.0.is_empty() {
            return None;
        }
        Some(Self {
            quadros,
            expressoes: vec![0; total],
            atlas: vec![m.atlas.first()?.clone()],
            poses,
            ciclo: None,
        })
    }

    // QDA2. Cada bloco pode atender várias variantes com animações idênticas.
    // A queda só precisa do bloco do parceiro em cena, uma vez por modelo.
    fn queda(m: &Modelo, dir: &Path) -> Option<Self> {
        let c = Self::suplemento(m, dir, "dados/poses-queda.dat", b"QDA2")?;
        (c.quadros[0] > 0 && c.quadros[1] > 0 && c.quadros[2] == 0).then_some(c)
    }

    fn corrida(m: &Modelo, dir: &Path) -> Option<Self> {
        let n = dados_corrida(m.id)?.periodo;
        let c = Self::suplemento(m, dir, "dados/poses-shellmon.dat", b"SHL1")?;
        (c.quadros == [n + 1, 0, 0]).then_some(c)
    }

    fn suplemento(m: &Modelo, dir: &Path, arquivo: &str, assinatura: &[u8; 4]) -> Option<Self> {
        use std::io::{Read, Seek, SeekFrom};
        // O Drimogemon refinado tem pele flexível de alta densidade.
        let limite=if assinatura==b"CUI1" && m.id==38 { 24_000_000 }else{ 20_000_000 };
        let mut banco = fs::File::open(dir.parent()?.join(arquivo)).ok()?;
        let mut magic = [0; 4];
        banco.read_exact(&mut magic).ok()?;
        if &magic != assinatura {
            return None;
        }
        let mut ids = [0u8; 4 * 180];
        for _ in 0..180 {
            let mut header = [0; 8];
            banco.read_exact(&mut header).ok()?;
            let mut h = Dados(&header);
            let n = h.tamanho(if assinatura==b"CUI1" {24_000_000}else{limite})?;
            let qtd = h.tamanho(180)?;
            let grupo = &mut ids[..4 * qtd];
            banco.read_exact(grupo).ok()?;
            if !grupo.chunks_exact(4).any(|b| b == m.id.to_le_bytes()) {
                banco.seek(SeekFrom::Current(n as i64)).ok()?;
                continue;
            }
            let mut dados = Vec::new();
            flate2::read::ZlibDecoder::new(banco.take(n as u64))
                .take(limite as u64+1)
                .read_to_end(&mut dados)
                .ok()?;
            if dados.len()>limite {
                return None;
            }
            return Self::bloco(m, Dados(&dados), false, true);
        }
        None
    }

    // KODA00/03/04/07. Os comandos de deslocamento já movem os pés no mapa.
    fn tyrannomon(m: &Modelo) -> Option<Self> {
        let mut banco = Dados(include_bytes!("../recursos/dados/poses-tyrannomon.dat"));
        if banco.ler(4)? != b"TYR1" {
            return None;
        }
        let mut d = loop {
            let n = banco.tamanho(1_000_000)?;
            let mut bloco = Dados(banco.ler(n)?);
            if bloco.tamanho(65535)? == m.id as usize {
                break bloco;
            }
        };
        if m.id == 124 {
            // TIRS já tem a marcha no segundo canal de seu ATC.
            if d.tamanho(128)? != 25 || d.tamanho(512)? != 31 || m.partes.len() != 25
                || m.quadros != [25, 31, 45] || m.atlas.is_empty()
                || m.partes.iter().any(|p| !p.poses[0].pele.is_empty())
            {
                return None;
            }
            let lateral = d.ler(31 * 4)?;
            let mut poses = Vec::with_capacity(31 * 25);
            for q in 0..31 {
                let dx = real(lateral, q * 4);
                for p in &m.partes {
                    let mut matriz = p.poses[25 + q].matriz;
                    matriz[3] += dx;
                    poses.push(Pose { matriz, pele: Vec::new() });
                }
            }
            return d.0.is_empty().then_some(Self {
                quadros: [31, 0, 0],
                expressoes: vec![0; 31],
                atlas: m.atlas[..1].to_vec(),
                poses,
                ciclo: None,
            });
        }
        let (tempos, mapas) = match m.id {
            132 => ([21, 0, 0], 1),
            113 => ([3, 31, 59], 2),
            0 => ([17, 15, 46], 10),
            _ => return None,
        };
        let c = Self::bloco(m, d, false, true)?;
        (c.quadros == tempos && c.atlas.len() == mapas).then_some(c)
    }

    // O clipe 4 é específico de EKAB e EKUW. Reutiliza os canais
    // de marcha e repouso do ATC e repõe só o balanço lateral da marcha.
    fn besouro(m: &Modelo) -> Option<Self> {
        let mut d = Dados(include_bytes!("../recursos/dados/poses-kabuterimon.dat"));
        if d.ler(4)? != b"KAB1" {
            return None;
        }
        for (id, np) in [(141, 26usize), (169, 28)] {
            if d.tamanho(65535)? != id || d.tamanho(128)? != np || d.tamanho(512)? != 21 {
                return None;
            }
            let lateral = d.ler(21 * 4)?;
            let mut corrida = Dados(d.ler(21 * np * 48)?);
            if m.id as usize != id {
                continue;
            }
            if m.partes.len() != np || m.quadros[..2] != [21, 21] || m.atlas.len() != 1
                || m.partes.iter().any(|p| !p.poses[0].pele.is_empty())
            {
                return None;
            }
            let mut poses = Vec::with_capacity(63 * np);
            for _ in 0..21 * np {
                poses.push(Pose::ler(&mut corrida, 0)?);
            }
            for acao in [1usize, 0] {
                for q in 0..21 {
                    let dx = if acao == 1 { real(lateral, q * 4) } else { 0. };
                    for p in &m.partes {
                        let mut matriz = p.poses[acao * 21 + q].matriz;
                        matriz[3] += dx;
                        poses.push(Pose { matriz, pele: Vec::new() });
                    }
                }
            }
            return Some(Self {
                quadros: [21; 3],
                expressoes: vec![0; 63],
                atlas: m.atlas.clone(),
                poses,
                ciclo: None,
            });
        }
        if m.id != 0 || d.tamanho(65535)? != 0 {
            return None;
        }
        let c = Self::bloco(m, d, false, true)?;
        (c.quadros == [0, 61, 0] && c.atlas.len() == 3).then_some(c)
    }

    // 162/57 nas doze variantes da Vila. A corrida vem de EGRE, o
    // repouso e a marcha são os dois primeiros canais do próprio 129.atc.
    fn greymon(m: &Modelo) -> Option<Self> {
        let mut d = Dados(include_bytes!("../recursos/dados/poses-greymon.dat"));
        if d.ler(4)? != b"GRE1" || d.tamanho(65535)? != 129
            || d.tamanho(128)? != 20 || d.tamanho(512)? != 19
        {
            return None;
        }
        let lateral = d.ler(21 * 4)?;
        let mut corrida = Dados(d.ler(19 * 20 * 48)?);
        if m.id == 0 {
            if d.tamanho(65535)? != 0 {
                return None;
            }
            let c = Self::bloco(m, d, false, false)?;
            return (c.quadros == [21, 27, 51] && c.atlas.len() == 7).then_some(c);
        }
        if m.id != 129 || m.partes.len() != 20 || m.quadros != [21, 21, 41]
            || m.atlas.len() != 3 || m.partes[2].base.len() != 6906
            || m.partes.iter().any(|p| !p.poses[0].pele.is_empty())
        {
            return None;
        }
        let mut poses = Vec::with_capacity(61 * 20);
        for _ in 0..19 * 20 {
            poses.push(Pose::ler(&mut corrida, 0)?);
        }
        for acao in [1usize, 0] {
            for q in 0..21 {
                let dx = if acao == 1 { real(lateral, q * 4) } else { 0. };
                for p in &m.partes {
                    let mut matriz = p.poses[acao * 21 + q].matriz;
                    matriz[3] += dx;
                    poses.push(Pose { matriz, pele: Vec::new() });
                }
            }
        }
        let mut expressoes = vec![1; 61];
        expressoes[40..].fill(0);
        Some(Self {
            quadros: [19, 21, 21],
            expressoes,
            atlas: m.atlas[..2].to_vec(),
            poses,
            ciclo: None,
        })
    }

    fn meramon(m: &Modelo) -> Option<Self> {
        // Seção 31, evento 51 de TUNN08. EMER usa o ator de encontro 133.
        let mut d = Dados(include_bytes!("../recursos/dados/poses-meramon.dat"));
        if m.id != 133 || d.ler(4)? != b"MER1" || d.tamanho(65535)? != m.id as usize {
            return None;
        }
        let c = Self::bloco(m, d, false, false)?;
        (c.quadros == [13, 41, 17] && c.atlas.len() == 3).then_some(c)
    }

    fn angemon(m: &Modelo) -> Option<Self> {
        // Seção 93, evento 5 de ICSA01. EANG usa o ator de encontro 142.
        let mut d = Dados(include_bytes!("../recursos/dados/poses-angemon.dat"));
        if m.id != 142 || d.ler(4)? != b"ANG1" || d.tamanho(65535)? != m.id as usize {
            return None;
        }
        let c = Self::bloco(m, d, false, false)?;
        (c.quadros == [17, 61, 17] && c.atlas.len() == 1).then_some(c)
    }

    fn penguinmon(m: &Modelo) -> Option<Self> {
        // FRZL15 usa o PENM 57. O porteiro EPEN 176 e os lançamentos
        // da pista têm seus próprios recursos.
        let mut d = Dados(include_bytes!("../recursos/dados/poses-penguinmon.dat"));
        if m.id != 57 || d.ler(4)? != b"PEN1" || d.tamanho(65535)? != m.id as usize {
            return None;
        }
        let c = Self::bloco(m, d, false, false)?;
        (c.quadros == [21, 21, 17] && c.atlas.len() == 1).then_some(c)
    }

    fn patamon(m: &Modelo) -> Option<Self> {
        let mut dados = Dados(include_bytes!("../recursos/dados/poses-patamon.dat"));
        if m.id != 151 || dados.ler(4)? != b"PAT1" || dados.tamanho(65535)? != m.id as usize {
            return None;
        }
        let c = Self::bloco(m, dados, false, false)?;
        (c.quadros == [15, 59, 17]).then_some(c)
    }

    fn bakemon(m: &Modelo) -> Option<Self> {
        // DGHA02 usa EBAK, com o material e os oito pivôs do NPC 157.
        let mut dados = Dados(include_bytes!("../recursos/dados/poses-bakemon.dat"));
        if m.id != 157 || dados.ler(4)? != b"BAK1" || dados.tamanho(65535)? != m.id as usize {
            return None;
        }
        let c = Self::bloco(m, dados, false, false)?;
        (c.quadros == [22, 46, 58]).then_some(c)
    }

    // pc/exportar-curling.mjs e pc/exportar-distracao.mjs usam as mesmas
    // partes, índices de pele, paleta e expressão inicial do ATC carregado.
    fn carregar(m: &Modelo, distracao: bool) -> Option<Self> {
        let mut arquivo = if distracao {
            Dados(include_bytes!("../recursos/dados/poses-distracao.dat"))
        } else {
            Dados(include_bytes!("../recursos/dados/poses-curling.dat"))
        };
        let magic = if distracao { b"DST1" } else { b"CUR1" };
        if arquivo.ler(4)? != magic {
            return None;
        }
        let d = loop {
            let tamanho = arquivo.tamanho(8_000_000)?;
            let mut dados = Dados(arquivo.ler(tamanho)?);
            if dados.tamanho(65535)? == m.id as usize {
                break dados;
            }
        };
        Self::bloco(m, d, distracao, false)
    }

    fn reacao(m: &Modelo, dir: &Path) -> Option<Self> {
        use std::io::{Read, Seek, SeekFrom};
        let mut banco = fs::File::open(dir.parent()?.join("dados/poses-reacao.dat")).ok()?;
        let mut magic = [0; 4];
        banco.read_exact(&mut magic).ok()?;
        if &magic != b"REA1" {
            return None;
        }
        // Saltar os demais blocos e carregar só o Digimon em cena.
        for _ in 0..175 {
            let mut header = [0; 8];
            banco.read_exact(&mut header).ok()?;
            let mut h = Dados(&header);
            let n = h.tamanho(20_000_000)?;
            let id = h.tamanho(65535)?;
            if id != m.id as usize {
                banco.seek(SeekFrom::Current(n as i64)).ok()?;
                continue;
            }
            let mut dados = Vec::new();
            flate2::read::ZlibDecoder::new(banco.take(n as u64))
                .take(20_000_001)
                .read_to_end(&mut dados)
                .ok()?;
            if dados.len() > 20_000_000 {
                return None;
            }
            let mut d = Dados(&dados);
            if d.tamanho(65535)? != id {
                return None;
            }
            return Self::bloco(m, d, false, true);
        }
        None
    }

    fn bloco(m: &Modelo, mut d: Dados<'_>, distracao: bool, reacao: bool) -> Option<Self> {
        let partes = d.tamanho(128)?;
        if partes != m.partes.len() {
            return None;
        }
        let (quadros, ciclo) = if distracao {
            let n = d.tamanho(512)?;
            let (volta, fim) = (d.tamanho(n)?, d.tamanho(n)?);
            if volta == 0 || volta >= fim {
                return None;
            }
            ([n, 0, 0], Some((volta, fim)))
        } else {
            let n = [d.tamanho(512)?, d.tamanho(512)?, d.tamanho(512)?];
            if !reacao && (n.contains(&0) || m.partes.iter().any(|p| !p.poses[0].pele.is_empty())) {
                return None;
            }
            (n, None)
        };
        let mut atlas = Vec::new();
        for _ in 0..d.tamanho(16)? {
            let base = m.atlas.first()?;
            let mut expressao = base.clone();
            for _ in 0..d.tamanho(base.len())? {
                let pos = d.tamanho(base.len())?;
                let n = d.tamanho(base.len())?;
                let trecho = d.ler(n)?;
                if trecho.iter().any(|&cor| cor as usize >= m.tintas.len()) {
                    return None;
                }
                expressao.get_mut(pos..pos + n)?.copy_from_slice(trecho);
            }
            atlas.push(expressao);
        }
        let total = quadros.iter().sum::<usize>();
        let expressoes = d.ler(total)?.to_vec();
        if atlas.is_empty() != m.atlas.is_empty()
            || expressoes.iter().any(|&e| e as usize >= atlas.len().max(1))
        {
            return None;
        }
        let mut poses = Vec::with_capacity(total * partes);
        for _ in 0..total {
            for p in &m.partes {
                poses.push(Pose::ler(&mut d, p.poses[0].pele.len())?);
            }
        }
        if !d.0.is_empty() {
            return None;
        }
        Some(Self {
            quadros,
            expressoes,
            atlas,
            poses,
            ciclo,
        })
    }

    // SLUS tickAnimation incrementa o contador depois de executar o quadro.
    // No primeiro ciclo da distração o contador já vale 2. O canal 19 de
    // Agumon volta de 11 para 10 antes do incremento, ficando parado em 11.
    fn quadro(&self, anim: usize, tempo: f32) -> f32 {
        if let Some((volta, fim)) = self.ciclo {
            let q = tempo as usize;
            let q = if q > fim {
                volta + 1 + (q - fim - 1) % (fim - volta)
            } else {
                q
            };
            q.saturating_sub(2) as f32
        } else {
            tempo.clamp(0., 1.) * (self.quadros[anim] - 1) as f32
        }
    }
}
struct Vertice {
    p: V,
    n: V,
    uv: [f32; 2],
    cor: V,
    brilho: f32,
    material: u8,
    flex: Option<usize>,
}
#[derive(Clone, Copy)]
struct Ponto {
    x: f32,
    y: f32,
    z: f32,
    n: V,
    u: f32,
    v: f32,
    cor: V,
    brilho: f32,
    material: u8,
}

struct Dados<'a>(&'a [u8]);
impl<'a> Dados<'a> {
    fn ler(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn tamanho(&mut self, max: usize) -> Option<usize> {
        let n = u32::from_le_bytes(self.ler(4)?.try_into().ok()?) as usize;
        (n <= max).then_some(n)
    }
}
fn real(d: &[u8], i: usize) -> f32 {
    f32::from_le_bytes(d[i..i + 4].try_into().unwrap())
}
impl Modelo {
    fn carregar(data: &[u8]) -> Option<Self> {
        let mut d = Dados(data);
        if d.ler(4)? != b"ATC1" {
            return None;
        }
        let id = d.tamanho(65535)? as u32;
        let largura = d.tamanho(2048)?;
        let altura = d.tamanho(4096)?;
        let nt = d.tamanho(256)?;
        let na = d.tamanho(256)?;
        let np = d.tamanho(128)?;
        let quadros = [d.tamanho(512)?, d.tamanho(512)?, d.tamanho(512)?];
        if quadros.contains(&0) || largura == 0 || altura == 0 {
            return None;
        }
        let total = quadros.iter().sum::<usize>();
        let tintas = d
            .ler(nt * 4)?
            .chunks_exact(4)
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect();
        let mut atlas = Vec::new();
        for _ in 0..na {
            let indices = d.ler(largura * altura)?;
            if indices.iter().any(|&x| x as usize >= nt) {
                return None;
            }
            atlas.push(indices.to_vec());
        }
        let expressoes = d.ler(total)?.to_vec();
        if expressoes.iter().any(|&x| x as usize >= na.max(1)) {
            return None;
        }
        let mut partes = Vec::new();
        for _ in 0..np {
            let nv = d.tamanho(65535)?;
            let ni = d.tamanho(1_200_000)?;
            let nf = d.tamanho(nv)?;
            let mut base = Vec::with_capacity(nv);
            for a in d.ler(40 * nv)?.chunks_exact(40) {
                let vec = |k| [real(a, k), real(a, k + 4), real(a, k + 8)];
                base.push(Vertice {
                    p: vec(0),
                    n: vec(12),
                    uv: [real(a, 24), real(a, 28)],
                    cor: [a[32] as f32, a[33] as f32, a[34] as f32],
                    brilho: a[35] as f32 / 255.,
                    material: a[36],
                    flex: None,
                })
            }
            let indices: Vec<u16> = d
                .ler(2 * ni)?
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect();
            if ni % 3 != 0 || indices.iter().any(|v| *v as usize >= nv) {
                return None;
            }
            for (i, k) in d.ler(2 * nf)?.chunks_exact(2).enumerate() {
                base.get_mut(u16::from_le_bytes([k[0], k[1]]) as usize)?
                    .flex = Some(i)
            }
            let mut poses = Vec::with_capacity(total);
            for _ in 0..total {
                poses.push(Pose::ler(&mut d, nf)?)
            }
            partes.push(Parte {
                base,
                indices,
                poses,
            })
        }
        if !d.0.is_empty() {
            return None;
        }
        // O catálogo gira ao redor do volume inicial da malha. Fixar a
        // distância evita que o zoom oscile ao respirar, andar ou girar.
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for parte in &partes {
            for v in &parte.base {
                let p = posicao(v, &parte.poses[0]);
                for j in 0..3 {
                    min[j] = min[j].min(p[j]);
                    max[j] = max[j].max(p[j]);
                }
            }
        }
        let centro = mix(min, max, 0.5);
        let diametro = (max[0] - min[0]).max(max[2] - min[2]).max(max[1] - min[1]);
        let mut raio2 = 0f32;
        for parte in &partes {
            for v in &parte.base {
                let [x, _, z] = posicao(v, &parte.poses[0]);
                raio2 = raio2.max((x - centro[0]).powi(2) + (z - centro[2]).powi(2));
            }
        }
        let porte = (2. * raio2.sqrt(), max[1] - min[1]);
        if !diametro.is_finite() || !porte.0.is_finite() || porte.0 <= 0. || porte.1 <= 0. {
            return None;
        }
        Some(Self {
            id,
            centro,
            diametro,
            porte,
            luta: Default::default(),
            y_visor: Default::default(),
            encontro: OnceLock::new(),
            brinquedos: OnceLock::new(),
            cuidados: OnceLock::new(),
            berco: OnceLock::new(),
            comemoracao: OnceLock::new(),
            monte: OnceLock::new(),
            ginasio: OnceLock::new(),
            chute: OnceLock::new(),
            ferrao: OnceLock::new(),
            megaton: OnceLock::new(),
            estatua: OnceLock::new(),
            megalo: OnceLock::new(),
            odor: OnceLock::new(),
            agua: OnceLock::new(),
            magma: OnceLock::new(),
            perfume: OnceLock::new(),
            toss: OnceLock::new(),
            nuvem: OnceLock::new(),
            giga: OnceLock::new(),
            inverno: OnceLock::new(),
            vento: OnceLock::new(),
            giro: OnceLock::new(),
            agulha: OnceLock::new(),
            guindaste: OnceLock::new(),
            lagrima: OnceLock::new(),
            meltdown: OnceLock::new(),
            aurora: OnceLock::new(),
            arremesso: OnceLock::new(),
            tremar: OnceLock::new(),
            tempestade: OnceLock::new(),
            veneno: OnceLock::new(),
            estatica: OnceLock::new(),
            laser: OnceLock::new(),
            furacao: OnceLock::new(),
            feixe: OnceLock::new(),
            mergulho: OnceLock::new(),
            mansao: OnceLock::new(),
            resposta_besouro: OnceLock::new(),
            resposta_koda: OnceLock::new(),
            resposta_canion: OnceLock::new(),
            queda: OnceLock::new(),
            corrida: OnceLock::new(),
            whamon: OnceLock::new(),
            ogremon: OnceLock::new(),
            fatorial: OnceLock::new(),
            kokatorimon: OnceLock::new(),
            rostos: OnceLock::new(),
            curling: OnceLock::new(),
            distracao: OnceLock::new(),
            reacao: OnceLock::new(),
            largura,
            tintas,
            atlas,
            quadros,
            expressoes,
            partes,
        })
    }

    // O HD novo conserva os quadros da entrada de cena (0 = 28)
    // e anexa um ciclo fechado. O ATC anterior continua legível.
    fn inicio_repouso(&self) -> usize {
        match (self.id, self.quadros) {
            (134, [52, 21, 23]) => 31, // ESEA #30
            (138, [42, 21, 22]) => 25, // MONZ #0 no esqueleto de EMON
            _ => 0,
        }
    }

    fn quadro_catalogo(&self, alta: bool, projecao: Projecao, anim: usize, tempo: f32) -> f32 {
        let fase = (tempo / [1.6, 0.60, 0.80][anim]).rem_euclid(1.);
        if alta && anim == 0 {
            let inicio = self.inicio_repouso();
            if inicio != 0 {
                if projecao == Projecao::Retrato {
                    return inicio as f32 + fase * (self.quadros[0] - inicio - 1) as f32;
                }
                return fase * (inicio - 1) as f32;
            }
        }
        fase * (self.quadros[anim] - 1) as f32
    }

    // Em 134 e 138 a raiz do primeiro quadro de repouso está deslocada
    // em relação às outras poses. Medir o clipe completo uma vez evita
    // que o pivô siga o movimento do personagem ou a rotação da câmera.
    fn centro_retrato(&self, alta: bool, anim: usize) -> V {
        let salto = if anim == 0 { self.inicio_repouso() } else { 0 };
        if !alta || (anim == 0 && salto == 0) || !matches!(self.id, 134 | 138) {
            return self.centro;
        }
        let y = self.y_visor[anim].get_or_init(|| {
            let inicio = self.quadros[..anim].iter().sum::<usize>() + salto;
            let fim = self.quadros[..=anim].iter().sum::<usize>();
            let (mut baixo, mut alto) = (f32::INFINITY, f32::NEG_INFINITY);
            for parte in &self.partes {
                for quadro in &parte.poses[inicio..fim] {
                    for v in &parte.base {
                        let y = posicao(v, quadro)[1];
                        baixo = baixo.min(y);
                        alto = alto.max(y);
                    }
                }
            }
            (baixo + alto) * 0.5
        });
        [self.centro[0], *y, self.centro[2]]
    }

    // A câmera da luta permanece estável até durante os saltos. Calcular o
    // envelope de repouso e de ataque uma vez por modelo e por lado da arena.
    fn arena(&self, esquerda: bool) -> [f32; 4] {
        *self.luta[esquerda as usize].get_or_init(|| {
            let (sn, cs) = (if esquerda { ANGULO_LUTA } else { -ANGULO_LUTA }).sin_cos();
            let (cos, sin) = INCLINACAO;
            let mut limites = [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ];
            for parte in &self.partes {
                for q in parte.poses[..self.quadros[0]]
                    .iter()
                    .chain(&parte.poses[self.quadros[0] + self.quadros[1]..])
                {
                    for v in &parte.base {
                        let [x, y, z] = posicao(v, q);
                        let u = x * cs + z * sn;
                        let v = cos * y - sin * (z * cs - x * sn);
                        limites[0] = limites[0].min(u);
                        limites[1] = limites[1].min(v);
                        limites[2] = limites[2].max(u);
                        limites[3] = limites[3].max(v);
                    }
                }
            }
            limites
        })
    }

    fn textura(&self, atlas: &[u8], u: f32, v: f32) -> Option<V> {
        let h = atlas.len() / self.largura;
        if h == 0 {
            return None;
        }
        let x = u.clamp(0., (self.largura - 1) as f32);
        let y = v.clamp(0., (h - 1) as f32);
        let (i, j) = (x as usize, y as usize);
        let pixel = |x: usize, y: usize| self.tintas[atlas[x + y * self.largura] as usize];
        let centro = pixel(x.round() as usize, y.round() as usize);
        if centro[3] == 0 {
            return None;
        }
        let ler = |i: usize, j: usize| {
            let c = pixel(i.min(self.largura - 1), j.min(h - 1));
            let c = if c[3] == 0 { centro } else { c };
            [c[0] as f32, c[1] as f32, c[2] as f32]
        };
        let t = x - i as f32;
        let cor = mix(
            mix(ler(i, j), ler(i + 1, j), t),
            mix(ler(i, j + 1), ler(i + 1, j + 1), t),
            y - j as f32,
        );
        Some(cor)
    }
}

#[inline]
fn mix(a: V, b: V, t: f32) -> V {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}
#[inline]
fn faixa(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn rgb([r, g, b]: V) -> u32 {
    let c = |v: f32| v.clamp(0., 255.) as u32;
    (c(r) << 16) | (c(g) << 8) | c(b)
}
fn tinta(mut cor: V, n: V, brilho: f32, material: u8, u: f32, v: f32) -> u32 {
    if material == 20 {
        // A região dourada e as pequenas manchas verdes precisam de tratamentos
        // separados para preservar pupila, dentes e narinas do Agumon.
        let [r, g, b] = cor;
        let ouro = faixa(93., 140., r) * faixa(66., 108., r - b) * faixa(0., 22., g - b);
        let l = faixa(95., 254., r);
        cor = mix(cor, [238. + 17. * l, 133. + 72. * l, 26. + 33. * l], ouro);
        let x = (u - 15.) / 7.35;
        let y = (v - 43.7) / 8.65;
        if x * x + y * y < 1.15 {
            let olho = x * x * 1.32 + y * y;
            let mut c = mix([24., 18., 37.], [255., 250., 226.], faixa(0.56, 0.67, olho));
            c = mix(c, [32., 19., 31.], faixa(0.73, 0.97, x * x + y * y));
            let iris = mix([12., 65., 64.], [45., 236., 122.], faixa(-0.4, 0.71, y));
            c = mix(c, iris, 1. - faixa(0.4, 0.51, olho));
            c = mix(
                c,
                [7., 12., 30.],
                1. - faixa(0.16, 0.23, 1.94 * x * x + y * y),
            );
            let reflexo = (x + 0.26).powi(2) + (y + 0.4).powi(2);
            return rgb(mix(c, [255.; 3], 1. - faixa(0.027, 0.057, reflexo)));
        }
    }
    let inv = 1.
        / (n[0] * n[0] + n[1] * n[1] + n[2] * n[2])
            .max(0.00001)
            .sqrt();
    let [x, y, z] = n.map(|t| t * inv);
    let l = -0.53 * x + 0.72 * y + 0.54 * z;
    let nivel = 0.64 * faixa(-0.18, 0.31, l) + 0.36 * faixa(0.00, 0.11, l);
    let fio = (1. - z.clamp(0., 1.)).powi(2);
    let sol = (-0.305 * x + 0.4 * y + 0.864 * z).max(0.);
    let reflexo = brilho * (0.14 * sol.powi(12) + 0.47 * faixa(0.968, 0.997, sol));
    let recorte =
        fio * (0.32 * faixa(0.02, 0.43, y - 0.67 * x) + 0.16 * faixa(0.1, 0.84, x - 0.3 * y));
    let media = 0.28 * cor[0] + 0.58 * cor[1] + 0.14 * cor[2];
    let relevo = if matches!(material, 3 | 9 | 18) {
        0.1 * (1. - faixa(0.04, 0.15, (y + 0.3 * x).abs()))
    } else {
        0.
    };
    let final_rgb = std::array::from_fn(|i| {
        let base = (cor[i] + (cor[i] - media) * 0.09).max(0.);
        let penumbra = base * ([0.69, 0.644, 0.788][i] + 0.09 * y + 0.05 * l) + [13., 10., 26.][i];
        let quente = base * ([1.013, 0.992, 0.941][i] + 0.084 * l) + [5., 4., 6.][i];
        let lit = penumbra
            + (quente - penumbra) * nivel
            + [250., 242., 220.][i] * (reflexo + recorte + relevo)
            + 7. * faixa(0.6, 0.72, l);
        let ink = 0.54 * faixa(0.79, 0.999, fio);
        lit + (base * 0.18 + [24., 18., 43.][i] - lit) * ink
    });
    rgb(final_rgb)
}

/// Eventos MMD de queda em GCAN07, pares (quadro contado de zero, efeito).
/// Os dados das marcações já estão na memória mesmo sem o modelo carregado.
pub fn sons_queda(id: u32, anim: u8) -> Vec<(u8, u8)> {
    const TABELA: &[u8] = include_bytes!("../recursos/som/sons-queda.dat");
    TABELA[4..]
        .chunks_exact(4)
        .filter(|b| b[0] as u32 == id && b[1] == anim)
        .map(|b| (b[2], b[3]))
        .collect()
}

// Identificador só da chamada interna de render. Não confundir o #4 do
// parceiro com o #4 já tratado pelos métodos dos encontros individuais.
const CORRIDA_FC: u8 = 254;

struct DadosCorrida {
    periodo: usize,
    distancias: &'static [u8],
    efeitos: &'static [u8],
}

fn dados_corrida(id: u32) -> Option<DadosCorrida> {
    const RUN: &[u8] = include_bytes!("../recursos/dados/passos-shellmon.dat");
    if id >= 180 || !RUN.starts_with(b"RUN1") {
        return None;
    }
    let pos = Dados(RUN.get(4 + 4 * id as usize..)?).tamanho(RUN.len())?;
    if pos < 4 + 4 * 180 {
        return None;
    }
    let mut d = Dados(RUN.get(pos..)?);
    let periodo = u16::from_le_bytes(d.ler(2)?.try_into().ok()?) as usize;
    let eventos = u16::from_le_bytes(d.ler(2)?.try_into().ok()?) as usize;
    if !(1..512).contains(&periodo) {
        return None;
    }
    Some(DadosCorrida {
        periodo,
        distancias: d.ler(4 * (periodo + 1))?,
        efeitos: d.ler(2 * eventos)?,
    })
}

/// Avanço frontal de #4 em unidades do disco desde o início do comando.
/// Se o roteiro reemitir o comando, acumule o trecho e reinicie q em zero.
pub fn avanco_corrida(id: u32, q: f32) -> f32 {
    if q <= 0. || !q.is_finite() {
        return 0.;
    }
    let Some(d) = dados_corrida(id) else { return 0. };
    let ciclo = d.periodo as f32;
    let u = q.rem_euclid(ciclo);
    let i = u as usize;
    let a = real(d.distancias, 4 * i);
    let b = real(d.distancias, 4 * (i + 1));
    (q / ciclo).floor() * real(d.distancias, 4 * d.periodo) + a + (b - a) * u.fract()
}

/// Marcações (quadro, slot) no intervalo [0, ate) desde a emissão de #4.
pub fn sons_corrida(id: u32, ate: u16) -> Vec<(u16, u8)> {
    let Some(d) = dados_corrida(id) else { return Vec::new() };
    let mut eventos = Vec::new();
    if !d.efeitos.is_empty() {
        for base in (0..ate as usize).step_by(d.periodo) {
            for som in d.efeitos.chunks_exact(2) {
                let q = base + som[0] as usize;
                if q < ate as usize {
                    eventos.push((q as u16, som[1]));
                }
            }
        }
    }
    eventos
}

// O parceiro usa #22 no portão e #23 no esgoto. As duplas de bytes são
// o primeiro quadro da volta e a fronteira do laço, contados de zero.
fn quadro_fatorial(id: u32, anim: u8, q: f32) -> f32 {
    const CICLOS: &[u8; 264] = include_bytes!("../recursos/dados/ciclos-fatorial.dat");
    let q = if q.is_finite() { q.max(0.) } else { 0. };
    if !matches!(id, 1..=61 | 63..=65) || !matches!(anim, 22 | 23) {
        return q;
    }
    let i = 4 * id as usize + 2 * (anim - 22) as usize;
    let (a, b) = (CICLOS[i] as f32, CICLOS[i + 1] as f32);
    if b <= a || q < b {
        q
    } else if id == 37 && anim == 22 && q >= b + 2. * (b - a) {
        // Bakemon repete três vezes. No portão o script recomeça o
        // gesto após cinco ciclos e volta ao repouso cinco ciclos depois.
        q - 2. * (b - a)
    } else {
        a + (q - a).rem_euclid(b - a)
    }
}

const SONS_FATORIAL: &[u8] = include_bytes!("../recursos/som/sons-fatorial.dat");

/// Chamar uma vez para cada ciclo inteiro atravessado desde o início do
/// clipe. #2, #3 e #4 repetem os passos da marcha. Para ENUM #28, ver abaixo.
pub fn som_fatorial(id: u32, anim: u8, q: u32) -> Option<u8> {
    if anim == 4 && matches!(id, 1..=61 | 63..=65) {
        let corrida = dados_corrida(id)?;
        let ciclo = q as usize % corrida.periodo;
        return corrida.efeitos.chunks_exact(2).find_map(|par| {
            (par[0] as usize == ciclo).then_some(par[1])
        });
    }
    let id = u8::try_from(id).ok()?;
    let q = match anim {
        22 | 23 => quadro_fatorial(id as u32, anim, q as f32) as u32,
        _ => q,
    };
    SONS_FATORIAL[132..].chunks_exact(5).find_map(|r| {
        if (r[0], r[1]) != (id, anim) {
            return None;
        }
        let ciclo = if r[3] != 0 { q % r[3] as u32 } else { q };
        (ciclo == r[2] as u32).then_some(r[4])
    })
}

/// ENUM #28 chama o banco 3 diretamente. A criação do parceiro, e não
/// o NPC 135, determina o bloco de VLALL em 800A44E8 e 800C64E0.
pub fn voz_numemon(parceiro: u32, q: u32) -> Option<u8> {
    if !matches!(parceiro, 1..=61 | 63..=65) {
        return None;
    }
    let nota = match q {
        4 => 1,
        27 | 37 | 45 => 0,
        _ => return None,
    };
    let slot = SONS_FATORIAL[2 * parceiro as usize + nota];
    (slot != 0).then_some(slot)
}

/// Avanço no eixo dianteiro de AGUM #43, em unidades do MAP. A pose de
/// poses-queda.dat não desloca os pés. Só aplicar ao 9 e ao 10 de TUNN02.
pub fn avanco_queda_agumon(q: f32) -> f32 {
    const Z: [f32; 21] = [
        0., -1.5, -3., 3.5, 10., 18.5, 27., 33.5, 40., 42.5, 45., 61.,
        77., 274. / 3., 317. / 3., 120., 121., 122., 123., 124., 125.,
    ];
    if !q.is_finite() {
        return 0.;
    }
    let q = q.clamp(0., 20.);
    let i = q as usize;
    Z[i] + (Z[(i + 1).min(20)] - Z[i]) * q.fract()
}

const WHA: &[u8] = include_bytes!("../recursos/dados/poses-whamon.dat");

/// Avanço acumulado no eixo frontal em unidades de mundo do disco.
/// EHOE #31 avança e EOGR #40 recua. A posição da cena aplica a raiz uma vez.
pub fn avanco_investida(id: u32, q: f32) -> f32 {
    let (pos, fim) = match id {
        146 => (4, 40),
        154 => (4 + 41 * 4, 38),
        _ => return 0.,
    };
    if !q.is_finite() || !WHA.starts_with(b"WHA1") || WHA.len() < pos + 4 * (fim + 1) {
        return 0.;
    }
    let q = q.clamp(0., fim as f32);
    let i = q as usize;
    let a = real(WHA, pos + 4 * i);
    let b = real(WHA, pos + 4 * (i + 1).min(fim));
    a + (b - a) * q.fract()
}

/// Marcas em amostras MMD, começando em zero. Para o ataque usar o
/// relógio visual da técnica correspondente, não o tempo de espera da fala.
pub fn som_ninjamon(id: u32, clipe: u8, q: u32) -> Option<u8> {
    match (id, clipe, q) {
        (0, 15, 9 | 14 | 19) => Some(18),
        (175, 2 | 4, q) if matches!(q % 14, 3 | 10) => Some(26),
        (175, 28, 26 | 30) => Some(26),
        (175, 46, 26) | (175, 47, 10) | (175, 48, 5) | (175, 49, 27) => Some(113),
        (175, 46, 37) | (175, 47, 24) | (175, 48, 21) | (175, 49, 39) => Some(26),
        (0, 3 | 16, _) | (1..=61 | 63..=65, 4, _) => som_fatorial(id, clipe, q),
        _ => None,
    }
}

// EIGA, canais do NIN1. O último termina com os 41 quadros do golpe especial.
fn gesto_ninjamon(anim: u8, q: f32) -> (u8, f32) {
    match anim {
        28 => (0, q.clamp(0., 34.)),
        47 => (1, q.clamp(0., 30.)),
        48 => (2, q.clamp(0., 28.)),
        _ => (2, 29. + q.clamp(0., 40.)),
    }
}

/// Deslocamento local acumulado (direita, frente) em unidades do MAP.
/// É a posição dos pés, sem aplicar escala ou projetar novamente a pose.
/// O roteiro GIAS07 corta os dois clipes em q20.
pub fn raiz_leomon(id: u32, anim: u8, q: f32) -> (f32, f32) {
    const DADOS: &[u8; 688] = include_bytes!("../recursos/dados/raizes-leomon.dat");
    let (base, fim) = match (id, anim) {
        (166, 28) => (0, 44),
        (125, 40) => (45, 40),
        _ => return (0., 0.),
    };
    let q = if q.is_finite() { q.clamp(0., fim as f32) } else { 0. };
    let i = q as usize;
    let ler = |k: usize| {
        let a = real(DADOS, (base + i) * 8 + k);
        let b = real(DADOS, (base + (i + 1).min(fim)) * 8 + k);
        a + (b - a) * q.fract()
    };
    (ler(0), ler(4))
}

/// Uma chamada por ciclo inteiro de clipe, inclusive o inicial q0.
/// O impacto em q20, a tabuleta e o anúncio são sons de roteiro separados.
pub fn som_leomon(id: u32, anim: u8, q: u32) -> Option<u8> {
    match (id, anim, q) {
        (166, 28, 7) => Some(10),
        (166, 28, 31) => Some(7),
        (125, 40, 9) => Some(35),
        (125 | 151 | 166 | 1..=61 | 63..=65, 4, _) => {
            let corrida = dados_corrida(id)?;
            let ciclo = q as usize % corrida.periodo;
            corrida.efeitos.chunks_exact(2).find_map(|par| {
                (par[0] as usize == ciclo).then_some(par[1])
            })
        }
        (0, 2, q) if matches!(q % 20, 3 | 13) => Some(18),
        (0, 3, q) if matches!(q % 12, 2 | 8) => Some(18),
        (0, 16, 32 | 40) => Some(18),
        _ => None,
    }
}

// #24 e #25 mantêm o par de amostras idênticas 8 e 9 em ciclo
// indefinido. Só uma nova instrução do script encerra o gesto.
fn gesto_leomon(anim: u8, q: f32) -> (u8, f32) {
    match anim {
        28 => (0, q.clamp(0., 44.)),
        22 => (1, q.clamp(0., 16.)),
        24 => (2, q.clamp(0., 8.)),
        _ => (2, 17. + q.clamp(0., 8.)),
    }
}

/// Somente marcas do MMD. Uma vez por amostra inteira, a partir de q0.
/// Dois tons podem começar juntos no mesmo clipe, como em PICC no q25.
pub fn sons_kokatorimon(id: u32, anim: u8, q: u32) -> impl Iterator<Item = u8> {
    const MARCAS: &[u8; 760] = include_bytes!("../recursos/som/sons-kokatorimon.dat");
    MARCAS.chunks_exact(5).filter_map(move |r| {
        if id != r[0] as u32 || r[1] != anim {
            return None;
        }
        let t = if r[3] == 0 { q } else { q % r[3] as u32 };
        (t == r[2] as u32).then_some(r[4])
    })
}

// As técnicas de cada encontro são um subconjunto da ficha da espécie.
// Canal, deslocamento no canal e último quadro vêm do RAR1.
pub(crate) struct GolpeRaro {
    pub clipe: u8,
    pub ultimo: u8,
    pub sons: &'static [(u8,u8)],
    canal: u8,
    inicio: u8,
}

const RAROS: [(u32,usize,GolpeRaro);12]=[
    (173,38,GolpeRaro{clipe:46,canal:0,inicio:0,ultimo:16,sons:&[(10,171)]}),
    (173,33,GolpeRaro{clipe:47,canal:1,inicio:0,ultimo:40,sons:&[(20,171),(24,9)]}),
    (173,14,GolpeRaro{clipe:48,canal:2,inicio:0,ultimo:70,sons:&[(16,41),(16,170),(30,41),(44,41),(55,171)]}),
    (173,73,GolpeRaro{clipe:49,canal:2,inicio:71,ultimo:50,sons:&[(6,9),(18,9),(30,9),(30,171),(42,8),(45,9)]}),
    (137,46,GolpeRaro{clipe:46,canal:2,inicio:0,ultimo:20,sons:&[(10,164)]}),
    (137,47,GolpeRaro{clipe:47,canal:2,inicio:21,ultimo:50,sons:&[(26,166),(40,26)]}),
    (137,30,GolpeRaro{clipe:49,canal:2,inicio:72,ultimo:44,sons:&[(8,165)]}),
    (137,68,GolpeRaro{clipe:50,canal:2,inicio:117,ultimo:50,sons:&[(2,165),(20,166)]}),
    (149,27,GolpeRaro{clipe:47,canal:0,inicio:0,ultimo:40,sons:&[(6,169),(34,26)]}),
    (149,26,GolpeRaro{clipe:48,canal:1,inicio:0,ultimo:36,sons:&[(4,168),(18,169),(32,26)]}),
    (149,25,GolpeRaro{clipe:49,canal:2,inicio:0,ultimo:66,sons:&[(2,168),(32,169),(40,169)]}),
    (149,77,GolpeRaro{clipe:50,canal:2,inicio:67,ultimo:40,sons:&[(2,167),(12,26),(26,169)]}),
];
// Índices e marcas sonoras dos clipes reais no disco. A partir de
// cada base, limitar o tempo ao respectivo golpe antes de interpolar.
const TECNICAS_MONTE:&[(u32,usize,GolpeRaro)]=&[
    (130,46,GolpeRaro{clipe:46,canal:1,inicio:0,ultimo:22,sons:&[(10,193),(21,10)]}),
    (130,42,GolpeRaro{clipe:47,canal:2,inicio:0,ultimo:40,sons:&[(5,193)]}),
    (130,41,GolpeRaro{clipe:48,canal:2,inicio:41,ultimo:40,sons:&[(7,192)]}),
    (130,11,GolpeRaro{clipe:49,canal:2,inicio:82,ultimo:40,sons:&[(16,193)]}),
    (131,11,GolpeRaro{clipe:46,canal:2,inicio:0,ultimo:26,sons:&[(9,195),(10,9)]}),
    (131,14,GolpeRaro{clipe:47,canal:2,inicio:27,ultimo:32,sons:&[(6,194)]}),
    (131,15,GolpeRaro{clipe:48,canal:2,inicio:60,ultimo:64,sons:&[(9,9),(26,9),(30,194),(35,9),(40,9),(44,9),(48,9),(56,9)]}),
    (131,69,GolpeRaro{clipe:49,canal:2,inicio:125,ultimo:36,sons:&[(4,194),(19,195),(20,9)]}),
    (136,6,GolpeRaro{clipe:46,canal:0,inicio:0,ultimo:38,sons:&[(20,197)]}),
    (136,7,GolpeRaro{clipe:47,canal:1,inicio:0,ultimo:60,sons:&[(9,196),(40,197),(57,16)]}),
    (136,47,GolpeRaro{clipe:49,canal:2,inicio:0,ultimo:46,sons:&[(2,196),(24,197),(42,16)]}),
    (136,79,GolpeRaro{clipe:53,canal:2,inicio:47,ultimo:50,sons:&[(0,196),(26,197),(31,197),(36,197)]}),
    (115,46,GolpeRaro{clipe:46,canal:1,inicio:0,ultimo:30,sons:&[(10,191)]}),
    (115,8,GolpeRaro{clipe:48,canal:1,inicio:31,ultimo:50,sons:&[(7,37),(34,191)]}),
    (115,25,GolpeRaro{clipe:50,canal:2,inicio:0,ultimo:96,sons:&[(35,190)]}),
    (115,106,GolpeRaro{clipe:52,canal:2,inicio:97,ultimo:140,sons:&[(5,37),(13,37),(40,190),(132,37)]}),
    (174,7,GolpeRaro{clipe:46,canal:1,inicio:0,ultimo:85,sons:&[(12,206),(41,26),(44,26),(46,26),(77,10)]}),
    (174,8,GolpeRaro{clipe:47,canal:1,inicio:86,ultimo:78,sons:&[(34,207)]}),
    (174,14,GolpeRaro{clipe:48,canal:2,inicio:0,ultimo:80,sons:&[(60,207),(71,10)]}),
    (174,96,GolpeRaro{clipe:49,canal:2,inicio:81,ultimo:55,sons:&[(17,206),(31,207)]}),
    (172,46,GolpeRaro{clipe:46,canal:0,inicio:0,ultimo:32,sons:&[(10,191)]}),
    (172,16,GolpeRaro{clipe:47,canal:1,inicio:0,ultimo:44,sons:&[(20,191)]}),
    (172,29,GolpeRaro{clipe:48,canal:2,inicio:0,ultimo:90,sons:&[(20,191)]}),
    (172,78,GolpeRaro{clipe:49,canal:2,inicio:91,ultimo:60,sons:&[(2,190),(32,191)]}),
];
pub(crate) fn golpe_monte(id:u32,tecnica:usize)->Option<&'static GolpeRaro>{
    TECNICAS_MONTE.iter().find(|(i,g,_)|id==*i && tecnica==*g).map(|(_,_,s)|s)
}
const GUARDIOES:&[(u32,usize,GolpeRaro)]=&[
    (148,48,GolpeRaro{clipe:46,canal:2,inicio:0,ultimo:34,sons:&[(20,187)]}),
    (148,47,GolpeRaro{clipe:48,canal:2,inicio:35,ultimo:44,sons:&[(2,186),(30,187),(40,35)]}),
    (148,42,GolpeRaro{clipe:49,canal:2,inicio:80,ultimo:56,sons:&[(6,186)]}),
    (148,80,GolpeRaro{clipe:51,canal:2,inicio:137,ultimo:40,sons:&[(2,186),(16,35),(26,187)]}),
    (90,46,GolpeRaro{clipe:46,canal:0,inicio:0,ultimo:24,sons:&[(10,141)]}),
    (90,47,GolpeRaro{clipe:47,canal:1,inicio:0,ultimo:68,sons:&[(1,188),(30,141),(39,7),(46,7),(52,140)]}),
    (90,31,GolpeRaro{clipe:48,canal:2,inicio:0,ultimo:54,sons:&[(1,188),(34,140)]}),
    (90,30,GolpeRaro{clipe:49,canal:2,inicio:55,ultimo:46,sons:&[(2,188)]}),
];
pub(crate) fn golpe_guardiao(id:u32,tecnica:usize)->Option<&'static GolpeRaro>{
    GUARDIOES.iter().find(|(i,g,_)|id==*i && tecnica==*g).map(|(_,_,s)|s)
}
pub(crate) fn golpe_raro(id:u32,tecnica:usize)->Option<&'static GolpeRaro>{
    RAROS.iter().find(|(i,g,_)|id==*i && tecnica==*g).map(|(_,_,s)|s)
}
fn raro_animacao(id:u32,clipe:u8)->Option<&'static GolpeRaro>{
    RAROS.iter().find(|(i,_,a)|id==*i && a.clipe==clipe).map(|(_,_,s)|s)
}
impl GolpeRaro {
    fn quadro(&self,q:f32)->f32 { self.inicio as f32+q.clamp(0.,self.ultimo as f32) }
}

// EGAR. O segundo som de cada técnica é uma nota diferente do mesmo
// programa de VBALL. O primeiro está sempre no quadro 2 (base zero).
pub(crate) fn golpe_garurumon(tecnica: usize) -> Option<(u8,u32,u32)> {
    match tecnica {
        42 => Some((47,54,16)),
        16 => Some((48,44,20)),
        17 => Some((49,28,16)),
        64 => Some((50,48,20)),
        _ => None,
    }
}
fn gesto_garurumon(clipe: u8, q: f32) -> (u8,f32) {
    match clipe {
        47 => (0, q.clamp(0.,54.)),
        48 => (1, q.clamp(0.,44.)),
        49 => (2, q.clamp(0.,28.)),
        // No último canal, o #50 vem depois das 29 amostras do #49.
        _ => (2, 29. + q.clamp(0.,48.)),
    }
}

// EETE. No terceiro canal ficam #47, #48 e #50 nessa ordem.
// As poses não carregam a translação da raiz, aplicada apenas pelo palco.
fn gesto_etemon(anim: u8, q: f32) -> (u8, f32) {
    match anim {
        29 => (0, q.clamp(0.,28.)),
        7 => (1, q.clamp(0.,40.)),
        47 => (2, q.clamp(0.,80.)),
        48 => (2, 81. + q.clamp(0.,40.)),
        _ => (2, 122. + q.clamp(0.,70.)),
    }
}

/// Movimento local acumulado em X,Z, sem rotação. Y é controlado por DG.SCN.
pub fn raiz_etemon(id: u32, q: f32) -> (f32, f32) {
    const DADOS: &[u8; 8184] = include_bytes!("../recursos/dados/raizes-etemon.dat");
    let (base, limite, passo) = match id {
        162 => (0,12,0.5),
        1..=61 | 63..=65 => (id as usize * 31,30,1.),
        _ => return (0.,0.),
    };
    let q = if q.is_finite() { q.clamp(0., limite as f32) } else { 0. };
    let i = q as usize;
    let canal = |k: usize| {
        let ler = |j: usize| {
            let offset = (base + j) * 4 + k;
            i16::from_le_bytes([DADOS[offset], DADOS[offset+1]]) as f32 * passo
        };
        let a = ler(i);
        a + (ler((i+1).min(limite)) - a) * q.fract()
    };
    (canal(0), canal(2))
}

/// Marcas dos MMD no quadro original (20 Hz). Os comandos 005A são separados.
pub fn sons_etemon(id: u32, anim: u8, q: u32) -> impl Iterator<Item = u8> {
    const MARCAS: &[u8; 585] = include_bytes!("../recursos/som/sons-etemon.dat");
    MARCAS.chunks_exact(5).filter_map(move |m| {
        if id != m[0] as u32 || anim != m[1] { return None; }
        let t = if m[3] == 0 { q } else { q % m[3] as u32 };
        (t == m[2] as u32).then_some(m[4])
    })
}

impl Atores {
    pub(crate) fn eclosao(&self,id:u32,anim:u8,q:f32,escala:f32,t:&mut crate::tela::Tela) {
        let (slot,tempo)=if anim==28 {quadro_berco(id,anim,q)} else {(anim,q)};
        self.render_apoio(id,slot,tempo,0.22,640.,475.,escala,crate::tela::W,crate::tela::H,
            &mut t.px,&mut t.z,Projecao::Encontro,0.,true);
    }

    /// GCAN. Os clipes e as posições são os do roteiro, q começa em zero.
    #[allow(clippy::too_many_arguments)]
    pub fn canion(
        &self, id: u32, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        self.a_bordo(id, anim, q, ang, x, y, escala, 0., t)
    }

    /// x e y são os pés já projetados em tela, inclusive a elevação visual.
    /// altura, em unidades do mapa, afeta apenas a profundidade sobre o dorso.
    #[allow(clippy::too_many_arguments)]
    pub fn a_bordo(
        &self, id: u32, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        altura: f32, t: &mut crate::tela::Tela,
    ) {
        if !altura.is_finite() { return; }
        // EHOE #28 tem as mesmas poses, duração e atlas de #0.
        let anim = if (id, anim) == (146, 28) { 0 } else { anim };
        let (slot, tempo, projecao) = match (id, anim) {
            (1..=10 | 12 | 13 | 15..=61 | 63..=65, 25 | 13)
            | (122, 29 | 30) | (123, 29) | (138, 28 | 31) => {
                let (slot, u) = quadro_brinquedos(id, anim, q);
                (slot, u, Projecao::Encontro)
            }
            (1..=61 | 63..=65, 1 | 12 | 33) | (1 | 15 | 29 | 43, 28) => {
                let (slot, u) = quadro_berco(id, anim, q);
                (slot, u, Projecao::Encontro)
            }
            (1..=61 | 63..=65, 11) | (168, 47 | 48 | 50) => (anim, q, Projecao::Encontro),
            (168, 46) => (2, q.clamp(0., 29.999) * (0.8 / 30.), Projecao::Campo(0.)),
            // EMOJ. A introdução de cada gesto toca uma vez. Os limites
            // vêm das marcas 1xxx e 2xxx dos respectivos clipes MMD.
            (170, 29..=31) => {
                let canal = anim - 29;
                let (de, ate) = [(0., 42.), (5., 39.), (4., 54.)][canal as usize];
                let u = if q < ate { q.max(0.) } else { de + (q - de).rem_euclid(ate - de) };
                (canal, u, Projecao::Encontro)
            }
            (0, 204) | (1..=61 | 63..=65, 204..=206) => (anim, q, Projecao::Encontro),
            (1..=61 | 63..=65, 37) => (37, q, Projecao::Campo(0.)),
            (115,28) => (230,q.clamp(0.,32.),Projecao::Encontro),
            (115,43) => (230,33.+q.clamp(0.,48.),Projecao::Encontro),
            // A introdução no notebook vai de 0 a 23, seguida do laço [24,64).
            (116,28) => {
                let u=if q<64. {q.max(0.)} else {24.+(q-24.).rem_euclid(40.)};
                (2,u*0.01,Projecao::Campo(0.))
            }
            (116,29) => (230,q.clamp(0.,50.),Projecao::Encontro),
            (117,32) => (230,q.clamp(0.,67.),Projecao::Encontro),
            (174,28) => (230,q.max(0.).rem_euclid(50.),Projecao::Encontro),
            (130,28) => (230,q.max(0.).rem_euclid(40.),Projecao::Encontro),
            (131,29) => (230,q.clamp(0.,20.),Projecao::Encontro),
            (131,30) => (231,q.max(0.).rem_euclid(24.),Projecao::Encontro),
            (138,30) => (230,q.clamp(0.,1.),Projecao::Encontro),
            (0,17) => (230,q.clamp(0.,48.),Projecao::Encontro),
            (148 | 157 | 177,28) => (240,q.clamp(0.,1.),Projecao::Encontro),
            (148,29) => (241,q.clamp(0.,70.),Projecao::Encontro),
            (177,29) => (241,if q<34. {q.max(0.)} else {19.+(q-19.).rem_euclid(15.)},Projecao::Encontro),
            (177,30) => (242,q.clamp(0.,74.),Projecao::Encontro),
            (6,28) => (240,q.max(0.).rem_euclid(40.),Projecao::Encontro),
            (0,12) => (240,q.clamp(0.,14.),Projecao::Encontro),
            (145, 11) => (0, q.clamp(0., 40.), Projecao::Encontro),
            (137, 28) => (0,q.clamp(0.,14.),Projecao::Encontro),
            (137, 29) => (1,q.clamp(0.,50.),Projecao::Encontro),
            (137|149|173,46..=50) => {
                let Some(g)=raro_animacao(id,anim) else{return;};
                (g.canal,g.quadro(q),Projecao::Encontro)
            }
            (144, 47..=50) => {
                let (canal, u) = gesto_garurumon(anim, q);
                (canal, u, Projecao::Encontro)
            }
            (147, 28) => (0, q, Projecao::Encontro),
            (165, 28) => (0, q, Projecao::Encontro),
            (150, 28) => {
                // No MMD o 0x10ff manda repetir [8,24) até o próximo 0056.
                let u = if q < 24. { q } else { 8. + (q - 8.).rem_euclid(16.) };
                (0, u, Projecao::Encontro)
            }
            (150, 22) => (1, q, Projecao::Encontro),
            (162, 7 | 29 | 47 | 48 | 50) => {
                let (canal, u) = gesto_etemon(anim, q);
                (canal, u, Projecao::Encontro)
            }
            (162, 46) => (2, q.clamp(0.,19.999) * 0.04, Projecao::Campo(0.)),
            (166, 22 | 24 | 25 | 28) => {
                let (canal, u) = gesto_leomon(anim, q);
                (canal, u, Projecao::Encontro)
            }
            (175, 28 | 47..=49) => {
                let (canal, u) = gesto_ninjamon(anim, q);
                (canal, u, Projecao::Encontro)
            }
            (175, 46) => (2, q.clamp(0., 39.999) * 0.02, Projecao::Campo(0.)),
            (0, 3 | 25) | (146, 31) => (anim, q, Projecao::Encontro),
            (1..=61 | 63..=65, 22 | 23) | (135 | 161, 28) => {
                (anim, quadro_fatorial(id, anim, q), Projecao::Encontro)
            }
            // #29 fica em ciclo. #32 segue imediatamente as 37 amostras
            // de #30 na mesma faixa. A raiz dos gestos está nas matrizes.
            (154, 28 | 29) => (anim, q, Projecao::Encontro),
            (154, 30) => (30, q.min(36.), Projecao::Encontro),
            (154, 32) => (32, 37. + q.max(0.), Projecao::Encontro),
            (1..=61 | 63..=65 | 125 | 154, 40) => (40, q, Projecao::Campo(0.)),
            (_, 43 | 44) => (anim, q, Projecao::Encontro),
            // EOGR #46 é a terceira faixa exata de 154.atc (40 passos).
            (154, 46) => (2, q.clamp(0., 40.) / 40. * 0.80, Projecao::Campo(0.)),
            (3 | 129 | 154 | 143, 4) => (0, q, Projecao::Encontro),
            (154, 31) | (143, 28) => (1, q, Projecao::Encontro),
            (143, 29) => (2, q, Projecao::Encontro),
            (_, 4) if dados_corrida(id).is_some() => (CORRIDA_FC, q, Projecao::Encontro),
            // Para NPCs sem #4 na mídia, manter a marcha de campo.
            (_, 0 | 2 | 4) => {
                let Some(m) = self.obter(id) else { return };
                let canal = (anim != 0) as usize;
                let n = m.quadros[canal].saturating_sub(1).max(1) as f32;
                let tempo = q.max(0.).rem_euclid(n) * ([1.6, 0.60][canal] / n);
                (canal as u8, tempo, Projecao::Campo(0.))
            }
            _ => return,
        };
        self.render_apoio(
            id, slot, tempo, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, projecao, altura, false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn treinador_canion(
        &self, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let (clipe, tempo) = match anim {
            11 => (11,q.clamp(0.,24.)),
            17 => return self.canion(0,17,q,ang,x,y,escala,t),
            12 => return self.canion(0,12,q,ang,x,y,escala,t),
            2 => return self.canion(0, 2, q, ang, x, y, escala, t),
            3 | 25 => (anim, q),
            20 => (20, q.min(6.)),
            26 => (26, q.min(14.)),
            // BOYS #18 segue as 15 amostras do #26 no canal 2.
            18 => (26, 15. + q.max(0.)),
            1 | 15 | 16 => return self.treinador_greymon(anim, q, ang, x, y, escala, t),
            _ => return self.treinador_tyrannomon(anim, q, ang, x, y, escala, t),
        };
        self.render(
            0, clipe, tempo, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, Projecao::Encontro,
        )
    }

    pub fn carregar(dir: &Path) -> Self {
        let hd = dir.join("visor");
        Self {
            dir: dir.join("atores"),
            alta: false,
            cache: Mutex::new(VecDeque::new()),
            visor: hd.is_dir().then(|| Box::new(Atores {
                dir: hd,
                alta: true,
                cache: Mutex::new(VecDeque::new()),
                visor: None,
            })),
        }
    }

    /// Sem o pacote, ou se faltar uma variante, manter a malha do campo.
    pub(crate) fn para_visor(&self, id: u32) -> &Self {
        self.visor.as_deref().filter(|v| v.obter(id).is_some()).unwrap_or(self)
    }

    // Um passeio pelo catálogo carrega só as últimas oito malhas consultadas.
    fn obter(&self, id: u32) -> Option<Arc<Modelo>> {
        let mut cache = self.cache.lock().ok()?;
        if let Some(pos) = cache.iter().position(|a| a.id == id) {
            let m = cache.remove(pos)?;
            cache.push_front(m.clone());
            return Some(m);
        }
        let file = self.dir.join(format!("{id}.atc"));
        let m = Arc::new(Modelo::carregar(&fs::read(file).ok()?)?);
        if m.id != id {
            return None;
        }
        cache.truncate(7);
        cache.push_front(m.clone());
        Some(m)
    }
    /// Diâmetro horizontal para giro completo e altura da primeira pose
    /// de repouso, nas unidades da malha ATC. Não são metros nem colisores.
    pub fn medidas(&self, id: u32) -> (f32, f32) {
        self.obter(id).map_or((0., 0.), |m| m.porte)
    }

    pub(crate) fn espaco_luta(&self, id: u32, esquerda: bool) -> (f32, f32) {
        self.obter(id).map_or((0., 0.), |m| {
            let [x0, y0, x1, y1] = m.arena(esquerda);
            (x1 - x0, y1 - y0)
        })
    }

    /// "passo" é o mesmo número de pixels por unidade ATC para o par.
    /// A posição y marca a base visível, não o pivô da animação.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn na_escala(
        &self,
        id: u32,
        anim: u8,
        tempo: f32,
        angulo: f32,
        x: f32,
        y: f32,
        passo: f32,
        w: usize,
        h: usize,
        pixels: &mut [u32],
        z: &mut [f32],
        luta: Option<bool>,
    ) {
        let (angulo, projecao) = match luta {
            Some(esquerda) => (
                if esquerda { ANGULO_LUTA } else { -ANGULO_LUTA },
                Projecao::Batalha,
            ),
            None => (angulo, Projecao::Comparacao),
        };
        self.render(
            id, anim, tempo, angulo, x, y, passo, w, h, pixels, z, projecao,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn desenhar(
        &self,
        id: u32,
        anim: u8,
        tempo: f32,
        angulo: f32,
        x: f32,
        y: f32,
        escala: f32,
        w: usize,
        h: usize,
        pixels: &mut [u32],
        z: &mut [f32],
    ) {
        // EIGA já tem o chute no banco de Ninjamon. Nos demais casos
        // em que o golpe é o primeiro do repertório, usar o próprio ATC.
        let anim = match (id, anim) {
            (49 | 61 | 109 | 110, LAGRIMA) => 2, // Clipe 46 no próprio ATC.
            (4 | 32 | 37 | 83 | 107 | 128 | 140 | 152, ESTATICA) => 2,
            (12, LASER) => 2,
            (60 | 88 | 92 | 141 | 143, FEIXE) => 2,
            (144 | 149, MERGULHO) => 2,
            (70 | 90 | 137 | 162, MERGULHO) => 47,
            (161, GUINDASTE) => 2, // EGIR, clipe 46 completo no ATC.
            (136, MELTDOWN) => 47,
            (174, MELTDOWN) => 46,
            (136, MERGULHO) => 49,
            (148, MERGULHO) => 48,
            (175, CHUTE) => 47,
            (175, PERFUME) => 48, // EIGA usa o início do último canal de NIN1.
            (72 | 112, GIGA) => 2, // HYOG e WRSE já trazem o clipe 46.
            (144, GIGA) => 48, // Segundo canal de GAR1.
            (172, GIGA) => 47, // Segundo canal de MGD1.
            (67, NUVEM) => 2, // Yanmamon usa o clipe 46 no proprio ATC.
            (24 | 35 | 91, PERFUME) => 2, // Primeiro ataque no próprio ATC.
            (173, FERRAO) => 46, // EPIC já tem a faixa completa em RAR1.
            (144, ESTATUA) => 49, // EGAR, as primeiras 29 poses do canal 2 de GAR1.
            // As vozes e os trechos de missão estão em MNT1 e KOK1.
            (130, MEGALO) => 49,
            (131, FURACAO) => 48,
            (131, MEGALO) => 46,
            (168, MEGALO) => 48,
            (59 | 101 | 113 | 129 | 133 | 154 | 175, MAGMA) => 2,
            (73 | 135, ODOR) => 2, // PCSC e ENUM já trazem o ataque 46 no ATC.
            // Reutilizar as faixas dos encontros e o ataque inicial dos demais ATCs.
            (70 | 90 | 115 | 130 | 137 | 172, MEGATON) => 46,
            (40 | 41 | 66 | 68 | 94 | 105 | 132, MEGATON) => 2,
            // O guardião usa a faixa de combate da Mansão, inclusive para o 48.
            (148, CHUTE) => 46,
            (18 | 20 | 33 | 50 | 52 | 53 | 54 | 64 | 75 | 78 | 85 | 95 | 139 | 151 | 162 | 168, CHUTE) => 2,
            _ => anim,
        };
        // A silhueta do combate recebe segundos. Preservar a mesma janela
        // de 0,80 s do canal padrão, mudando apenas os quadros exibidos.
        if id==70 && matches!(anim,46..=49) {
            // WARU 48 e 49 compartilham o terceiro canal de poses-brinquedos.
            let (canal,inicio,ultimo)=match anim {
                46=>(210,0.,20.),47=>(211,0.,34.),48=>(212,0.,50.),_=>(212,51.,44.),
            };
            let q=inicio+ultimo*(tempo/0.8).clamp(0.,1.);
            return self.render(id,canal,q,angulo,x,y,escala,w,h,pixels,z,Projecao::Encontro);
        }
        if id == 168 && matches!(anim, 47 | 48 | 50) {
            let ultimo = match anim { 47 => 48., 48 => 26., _ => 70. };
            return self.render(
                id, anim, tempo * ultimo / 0.8, angulo, x, y, escala, w, h, pixels, z,
                Projecao::Encontro,
            );
        }
        if matches!(anim,46..=61) {
            if let Some((_,_,g))=TECNICAS_MONTE.iter().find(|(i,_,g)|*i==id && g.clipe==anim) {
                let q=g.quadro(tempo*g.ultimo as f32/0.8);
                return self.render(id,230+g.canal,q,angulo,x,y,escala,w,h,pixels,z,Projecao::Encontro);
            }
        }
        if matches!(id,90|148) && matches!(anim,46..=51) {
            if let Some((_,_,g))=GUARDIOES.iter().find(|(i,_,g)|*i==id && g.clipe==anim) {
                let q=g.quadro(tempo*g.ultimo as f32/0.8);
                return self.render(id,240+g.canal,q,angulo,x,y,escala,w,h,pixels,z,Projecao::Encontro);
            }
        }
        if matches!(id,137|149|173) && matches!(anim,46..=50) {
            if let Some(g)=raro_animacao(id,anim) {
                let q=g.quadro(tempo*g.ultimo as f32/0.8);
                return self.render(id,g.canal,q,angulo,x,y,escala,w,h,pixels,z,Projecao::Encontro);
            }
        }
        if id == 144 && matches!(anim, 47..=50) {
            let ultimo = [54.,44.,28.,48.][(anim-47) as usize];
            let (canal, q) = gesto_garurumon(anim, tempo * ultimo / 0.8);
            return self.render(
                id, canal, q, angulo, x, y, escala, w, h, pixels, z, Projecao::Encontro,
            );
        }
        if id == 162 && matches!(anim, 47 | 48 | 50) {
            let ultimo = match anim { 47 => 80., 48 => 40., _ => 70. };
            let (canal, q) = gesto_etemon(anim, tempo * ultimo / 0.8);
            return self.render(
                id, canal, q, angulo, x, y, escala, w, h, pixels, z, Projecao::Encontro,
            );
        }
        if id == 175 && matches!(anim, 47..=49) {
            let ultimo = match anim { 47 => 30., 48 => 28., _ => 40. };
            let (canal, q) = gesto_ninjamon(anim, tempo * ultimo / 0.8);
            return self.render(
                id, canal, q, angulo, x, y, escala, w, h, pixels, z, Projecao::Encontro,
            );
        }
        self.render(
            id,
            anim,
            tempo,
            angulo,
            x,
            y,
            escala,
            w,
            h,
            pixels,
            z,
            Projecao::Campo(0.),
        )
    }
    /// Etapas de preparação, mira e lançamento. A fase é uma fração de
    /// 0 a 1 do clipe. Em 1, mantém a última pose sem voltar ao início.
    #[allow(clippy::too_many_arguments)]
    pub fn curling(
        &self,
        id: u32,
        etapa: u8,
        fase: f32,
        angulo: f32,
        x: f32,
        y: f32,
        escala: f32,
        w: usize,
        h: usize,
        pixels: &mut [u32],
        z: &mut [f32],
    ) {
        self.render(
            id,
            etapa,
            fase,
            angulo,
            x,
            y,
            escala,
            w,
            h,
            pixels,
            z,
            Projecao::Pista,
        )
    }
    /// Encontros do antigo continente. q em ciclos, com o primeiro na origem.
    #[allow(clippy::too_many_arguments)]
    pub fn tyrannomon(
        &self, id: u32, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let (slot, tempo, projecao) = match (id, anim) {
            (132, 4) | (124, 2) => (0, q, Projecao::Encontro),
            (113, 28..=30) => (anim - 28, q, Projecao::Encontro),
            (132 | 124 | 113, _) => {
                let periodo = match id { 132 => 20., 124 => 24., _ => 16. };
                (0, q.max(0.).rem_euclid(periodo) * (1.6 / periodo), Projecao::Campo(0.))
            }
            _ => return,
        };
        self.render(
            id, slot, tempo, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, projecao,
        )
    }

    /// BOYS. Os gestos 5, 22 e 23 congelam no início do laço de uma amostra.
    #[allow(clippy::too_many_arguments)]
    pub fn treinador_tyrannomon(
        &self, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let (clipe, tempo, projecao) = match anim {
            5 => (2, q.clamp(0., 9.) * (0.8 / 20.), Projecao::Campo(0.)),
            7 => (7, q, Projecao::Encontro),
            22 | 23 => (anim, q.min(6.), Projecao::Encontro),
            // Depois dos 15 quadros de BOYS #23, a mesma faixa contém os 31 de #24.
            24 => (23, 15. + q.max(0.), Projecao::Encontro),
            19 => return self.treinador_besouro(19, q, ang, x, y, escala, t),
            _ => return self.treinador_greymon(if anim == 16 { 16 } else { 0 }, q, ang, x, y, escala, t),
        };
        self.render(
            0, clipe, tempo, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, projecao,
        )
    }

    /// O NPC 5 de BETL03 e BETL04 responde aos comandos do evento 5.
    #[allow(clippy::too_many_arguments)]
    pub fn besouro(
        &self, id: u32, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        if !matches!(id, 141 | 169) {
            return;
        }
        let slot = match anim {
            4 => 0,
            2 => 1,
            _ => 2,
        };
        self.render(
            id, slot, q, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, Projecao::Encontro,
        )
    }

    /// BOYS em BETL04. Mantém a última amostra do gesto até a fala terminar.
    #[allow(clippy::too_many_arguments)]
    pub fn treinador_besouro(
        &self, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        if anim != 19 {
            self.treinador_greymon(0, q, ang, x, y, escala, t);
            return;
        }
        self.render(
            0, 19, q, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, Projecao::Encontro,
        )
    }

    /// Desafiante EGRE, com o deslocamento frontal definido pelo roteiro.
    #[allow(clippy::too_many_arguments)]
    pub fn greymon(
        &self, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let slot = match anim {
            4 => 0,
            2 => 1,
            _ => 2,
        };
        self.render(
            129, slot, q, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, Projecao::Encontro,
        )
    }

    /// BOYS usa o ciclo de 16 quadros do clipe 1 e os gestos únicos 15 e 16.
    #[allow(clippy::too_many_arguments)]
    pub fn treinador_greymon(
        &self, anim: u8, q: f32, ang: f32, x: f32, y: f32, escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let (slot, quadro, projecao) = match anim {
            1 => (0, q.max(0.).rem_euclid(16.), Projecao::Encontro),
            15 => (1, q, Projecao::Encontro),
            16 => (2, q, Projecao::Encontro),
            _ => (0, q.max(0.) * 0.08, Projecao::Campo(0.)),
        };
        self.render(
            0, slot, quadro, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, projecao,
        )
    }

    /// EDOR (158) nos túneis. Recebe clipes do disco 0, 2, 4, 28 ou 29
    /// e tempo em ciclos. A cena desloca os pés ao caminhar e ao correr.
    #[allow(clippy::too_many_arguments)]
    pub fn drimogemon(
        &self,
        anim: u8,
        q: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        self.render(
            158, anim, q, ang, x, y, escala, crate::tela::W, crate::tela::H,
            &mut t.px, &mut t.z, Projecao::Encontro,
        )
    }

    /// EMER na câmara de lava. O gesto (28) conserva a última pose em q=40.
    /// A corrida (4) e a espera (0) repetem em 12 e 16 ciclos, respectivamente.
    #[allow(clippy::too_many_arguments)]
    pub fn meramon(
        &self,
        anim: u8,
        q: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let slot = match anim {
            4 => 0,
            28 => 1,
            _ => 2,
        };
        self.render(
            133,
            slot,
            q,
            ang,
            x,
            y,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Encontro,
        )
    }

    /// EANG no santuário. A descida (28) conserva a última pose em q=60.
    /// A corrida (4) e a espera (0) repetem a cada 16 ciclos do roteiro.
    #[allow(clippy::too_many_arguments)]
    pub fn angemon(
        &self,
        anim: u8,
        q: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let slot = match anim {
            4 => 0,
            28 => 1,
            _ => 2,
        };
        self.render(
            142,
            slot,
            q,
            ang,
            x,
            y,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Encontro,
        )
    }

    /// PENM na enseada. Quadros a partir de zero. Os três clipes repetem.
    /// A pose inclui o balanço lateral e o roteiro fornece o avanço.
    #[allow(clippy::too_many_arguments)]
    pub fn penguinmon(
        &self,
        anim: u8,
        q: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let slot = match anim {
            4 => 0,
            2 => 1,
            _ => 2,
        };
        self.render(
            57,
            slot,
            q,
            ang,
            x,
            y,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Encontro,
        )
    }

    /// EPAT na savana. Quadros fracionários a partir de zero. A corrida
    /// e a espera repetem, o gesto mantém a última pose. A posição de
    /// corrida é definida pelo roteiro, sem somar o avanço duas vezes.
    #[allow(clippy::too_many_arguments)]
    pub fn patamon(
        &self,
        anim: u8,
        quadro: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let slot = match anim {
            4 => 0,
            28 => 1,
            _ => 2,
        };
        self.render(
            151,
            slot,
            quadro,
            ang,
            x,
            y,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Encontro,
        )
    }

    /// NPC do cemitério. O quadro fracionário começa em zero. O clipe
    /// 4 repete a corrida, 29 e 13 conservam a pose final. O roteiro
    /// fornece a posição do ator já projetada, como em desenhar().
    #[allow(clippy::too_many_arguments)]
    pub fn bakemon(
        &self,
        anim: u8,
        quadro: f32,
        ang: f32,
        x: f32,
        y: f32,
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        let (slot, tempo, camera) = match anim {
            4 => (0, quadro, Projecao::Encontro),
            29 => (1, quadro, Projecao::Encontro),
            13 => (2, quadro, Projecao::Encontro),
            _ => (0, quadro / 20., Projecao::Campo(0.)),
        };
        self.render(
            157,
            slot,
            tempo,
            ang,
            x,
            y,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            camera,
        )
    }

    pub fn estatua(
        &self,
        id: u32,
        angulo: f32,
        p: (f32, f32),
        escala: f32,
        t: &mut crate::tela::Tela,
    ) {
        self.render(
            id,
            0,
            0.,
            angulo,
            p.0,
            p.1,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Estatua,
        )
    }
    // A posição recebida já está projetada na superfície onde o ator pisa.
    // A elevação também precisa entrar no teste de profundidade contra o piso.
    pub fn sobre_plataforma(
        &self,
        id: u32,
        tempo: f32,
        angulo: f32,
        p: (f32, f32),
        escala: f32,
        elevacao: f32,
        t: &mut crate::tela::Tela,
    ) {
        self.render(
            id,
            0,
            tempo,
            angulo,
            p.0,
            p.1,
            escala,
            crate::tela::W,
            crate::tela::H,
            &mut t.px,
            &mut t.z,
            Projecao::Campo(elevacao),
        )
    }
    /// Retrato para a coleção. x e y marcam o centro, tamanho é o lado em pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn retrato(
        &self,
        id: u32,
        anim: u8,
        tempo: f32,
        angulo: f32,
        x: f32,
        y: f32,
        tamanho: f32,
        w: usize,
        h: usize,
        pixels: &mut [u32],
        z: &mut [f32],
    ) {
        self.render(
            id,
            anim,
            tempo,
            angulo,
            x,
            y,
            tamanho,
            w,
            h,
            pixels,
            z,
            Projecao::Retrato,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn render(
        &self,
        id: u32,
        anim: u8,
        tempo: f32,
        angulo: f32,
        x: f32,
        y: f32,
        escala: f32,
        w: usize,
        h: usize,
        pixels: &mut [u32],
        z: &mut [f32],
        projecao: Projecao,
    ) {
        self.render_apoio(id, anim, tempo, angulo, x, y, escala, w, h, pixels, z, projecao, 0., false)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_apoio(
        &self,
        id: u32,
        anim: u8,
        tempo: f32,
        angulo: f32,
        x: f32,
        y: f32,
        escala: f32,
        w: usize,
        h: usize,
        pixels: &mut [u32],
        z: &mut [f32],
        projecao: Projecao,
        apoio: f32,
        eclosao: bool,
    ) {
        if escala <= 0.
            || !tempo.is_finite()
            || w < 2
            || h < 2
            || w.saturating_mul(h) > pixels.len().min(z.len())
        {
            return;
        }
        let Some(m) = self.obter(id) else { return };
        let ataque_campo = matches!(projecao, Projecao::Campo(_)) && !self.alta;
        let chute = anim == CHUTE && ataque_campo;
        let ferrao = anim == FERRAO && ataque_campo;
        let megaton = anim == MEGATON && ataque_campo;
        let estatua = anim == ESTATUA && ataque_campo;
        let megalo = anim == MEGALO && ataque_campo;
        let odor = anim == ODOR && ataque_campo;
        let agua = anim == AGUA && ataque_campo;
        let magma = anim == MAGMA && ataque_campo;
        let perfume = anim == PERFUME && ataque_campo;
        let toss = anim == TOSS && ataque_campo;
        let nuvem = anim == NUVEM && ataque_campo;
        let guindaste = anim == GUINDASTE && ataque_campo;
        let lagrima = anim == LAGRIMA && ataque_campo;
        let meltdown = anim == MELTDOWN && ataque_campo;
        let aurora = anim == AURORA && ataque_campo;
        let arremesso = anim == ARREMESSO && ataque_campo;
        let tremar = anim == TREMAR && ataque_campo;
        let tempestade = anim == TEMPESTADE && ataque_campo;
        let veneno = anim == VENENO && ataque_campo;
        let estatica = anim == ESTATICA && ataque_campo;
        let laser = anim == LASER && ataque_campo;
        let furacao = anim == FURACAO && ataque_campo;
        let feixe = anim == FEIXE && ataque_campo;
        let mergulho = anim == MERGULHO && ataque_campo;
        let agulha = anim == AGULHA && ataque_campo;
        let giro = anim == GIRO && ataque_campo;
        let vento = anim == VENTO && ataque_campo;
        let inverno = anim == INVERNO && ataque_campo;
        let giga = anim == GIGA && ataque_campo; // 242 em Encontro continua reservado à Mansão.
        let distracao = anim == DISTRACAO && matches!(projecao, Projecao::Campo(_));
        let reacao = matches!(projecao, Projecao::Campo(_)) && matches!(anim, 37 | 40 | 41);
        let queda = projecao == Projecao::Encontro && matches!(anim, 43 | 44);
        let corrida = projecao == Projecao::Encontro && anim == CORRIDA_FC;
        let edor = if id == 158 && !queda && !corrida && projecao == Projecao::Encontro {
            QuadroEdor::ler(&m, anim, tempo)
        } else {
            None
        };
        let convite = projecao == Projecao::Encontro && id == 0 && anim == 19;
        let brinquedos = projecao == Projecao::Encontro && (210..=212).contains(&anim);
        let cuidado=projecao==Projecao::Encontro&&(201..=203).contains(&anim);
        let berco = projecao == Projecao::Encontro && (220..=222).contains(&anim);
        let comemoracao = projecao == Projecao::Encontro && id == 0 && anim == 11;
        let koda = projecao == Projecao::Encontro && id == 0 && matches!(anim, 7 | 22 | 23);
        let gcan = projecao == Projecao::Encontro && id == 0 && matches!(anim, 3 | 20 | 26);
        let whamon = projecao == Projecao::Encontro && matches!((id, anim), (0, 25) | (146, 31));
        let ogremon = projecao == Projecao::Encontro && id == 154 && matches!(anim, 28..=30 | 32);
        let kokatorimon = projecao == Projecao::Encontro
            && matches!((id, anim), (1..=61 | 63..=65, 11) | (168, 47 | 48 | 50));
        let fatorial = projecao == Projecao::Encontro
            && matches!((id, anim), (1..=61 | 63..=65, 22 | 23) | (135 | 161, 28));
        let mansao = projecao == Projecao::Encontro && (240..=242).contains(&anim);
        let ginasio = projecao == Projecao::Encontro && (204..=206).contains(&anim);
        let monte = projecao == Projecao::Encontro && (230..=232).contains(&anim);
        let anim = if brinquedos {
            usize::from(anim - 210)
        } else if cuidado {
            usize::from(anim-201)
        } else if berco {
            usize::from(anim - 220)
        } else if comemoracao {
            0
        } else if monte {
            usize::from(anim-230)
        } else if ginasio {
            usize::from(anim-204)
        } else if mansao {
            usize::from(anim-240)
        } else if kokatorimon {
            match anim { 48 => 1, 50 => 2, _ => 0 }
        } else if fatorial {
            match anim { 22 => 0, 23 => 1, _ => 2 }
        } else if ogremon {
            match anim { 29 => 0, 28 => 1, _ => 2 }
        } else if whamon {
            1
        } else if corrida {
            0
        } else if queda {
            (anim - 43) as usize
        } else if gcan {
            match anim { 3 => 0, 20 => 1, _ => 2 }
        } else if koda {
            match anim { 7 => 0, 22 => 1, _ => 2 }
        } else if convite {
            1
        } else if reacao {
            match anim {
                37 => 0,
                40 => 1,
                _ => 2,
            }
        } else if distracao {
            0
        } else {
            anim.min(2) as usize
        };
        let encontro = projecao == Projecao::Encontro;
        let extra = if guindaste {
            m.guindaste.get_or_init(|| {
                let n = CLIPES_GUINDASTE.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-guindaste.dat", b"PCR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if lagrima {
            m.lagrima.get_or_init(|| {
                let n = CLIPES_LAGRIMA.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-lagrima.dat", b"LAG1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if meltdown {
            m.meltdown.get_or_init(|| {
                let n = CLIPES_MELTDOWN.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-meltdown.dat", b"MEL1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if aurora {
            m.aurora.get_or_init(|| {
                let n = CLIPES_AURORA.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-aurora.dat", b"AUR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if arremesso {
            m.arremesso.get_or_init(|| {
                let n = CLIPES_ARREMESSO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-arremesso.dat", b"ARR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if tremar {
            m.tremar.get_or_init(|| {
                let n = CLIPES_TREMAR.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-tremar.dat", b"TRM1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if tempestade {
            m.tempestade.get_or_init(|| {
                let n = CLIPES_TEMPESTADE.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-tempestade.dat", b"TMP1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if veneno {
            m.veneno.get_or_init(|| {
                let n = CLIPES_VENENO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-veneno.dat", b"VEN1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if estatica {
            m.estatica.get_or_init(|| {
                let n = CLIPES_ESTATICA.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-estatica.dat", b"STC1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if laser {
            m.laser.get_or_init(|| {
                let n = CLIPES_LASER.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-laser.dat", b"LAS1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if furacao {
            m.furacao.get_or_init(|| {
                let n = CLIPES_FURACAO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-furacao.dat", b"FUR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if feixe {
            m.feixe.get_or_init(|| {
                let n = CLIPES_FEIXE.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-feixe.dat", b"FEI1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if mergulho {
            m.mergulho.get_or_init(|| {
                let n = CLIPES_MERGULHO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-mergulho.dat", b"MRG1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if agulha && id != 71 {
            m.agulha.get_or_init(|| {
                let n = CLIPES_AGULHA.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-agulha.dat", b"AGL1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if giro {
            m.giro.get_or_init(|| {
                let n = CLIPES_GIRO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-giro.dat", b"GIR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if vento {
            m.vento.get_or_init(|| {
                let n = CLIPES_VENTO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-vento.dat", b"VNT1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if inverno {
            m.inverno.get_or_init(|| {
                let n = CLIPES_INVERNO.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-inverno.dat", b"INV1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if giga {
            m.giga.get_or_init(|| {
                let n = CLIPES_GIGA.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-giga.dat", b"GIG1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if nuvem {
            m.nuvem.get_or_init(|| {
                let n = CLIPES_NUVEM.iter().find(|r| r[0] == id && r[1] != 46)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-nuvem.dat", b"NUV1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if toss {
            m.toss.get_or_init(|| {
                let n = CLIPES_TOSS.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-toss.dat", b"TOS1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if perfume {
            m.perfume.get_or_init(|| {
                let n = CLIPES_PERFUME.iter().find(|r| r[0] == id && r[1] != 46 && id != 175)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-perfume.dat", b"PRF1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if magma {
            m.magma.get_or_init(|| {
                let n = CLIPES_MAGMA.iter().find(|r| r[0] == id && r[1] != 46)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-magma.dat", b"MGM1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if agua {
            m.agua.get_or_init(|| {
                let n = CLIPES_AGUA.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-agua.dat", b"WTR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if odor {
            m.odor.get_or_init(|| {
                let n = CLIPES_ODOR.iter().find(|r| r[0] == id && r[1] != 46)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-odor.dat", b"ODR1")?;
                (f.quadros == [0, 0, n]).then_some(f)
            }).as_ref()
        } else if ferrao || megaton || estatua || megalo {
            // Um canal 2 por suplemento. Os atores com mais de uma destas
            // técnicas precisam de um cache por golpe.
            static FER: OnceLock<Vec<[u32; 3]>> = OnceLock::new();
            static MEG: OnceLock<Vec<[u32; 3]>> = OnceLock::new();
            static EST: OnceLock<Vec<[u32; 3]>> = OnceLock::new();
            static SPK: OnceLock<Vec<[u32; 3]>> = OnceLock::new();
            let (cache, clipes, dados, arquivo, assinatura, minimo) = if megalo {
                (&m.megalo, &SPK, include_str!("../recursos/dados/clipes-megalo.json"),
                 "dados/poses-megalo.dat", b"SPK1", 27)
            } else if estatua {
                (&m.estatua, &EST, include_str!("../recursos/dados/clipes-estatua.json"),
                 "dados/poses-estatua.dat", b"EST1", 29)
            } else if megaton {
                (&m.megaton, &MEG, include_str!("../recursos/dados/clipes-megaton.json"),
                 "dados/poses-megaton.dat", b"MEG1", 14)
            } else {
                (&m.ferrao, &FER, include_str!("../recursos/dados/clipes-ferrao.json"),
                 "dados/poses-ferrao.dat", b"FER1", 13)
            };
            cache.get_or_init(|| {
                let tabela = clipes.get_or_init(|| serde_json::from_str(dados).unwrap());
                let n = tabela.iter().find(|r| r[0] == id)?[2] as usize;
                let f = FaixasExtras::suplemento(&m, &self.dir, arquivo, assinatura)?;
                (f.quadros == [0, 0, n] && n >= minimo).then_some(f)
            }).as_ref()
        } else if chute {
            // O suplemento tem apenas o terceiro canal, igual ao ataque
            // de campo. Com dados ausentes ou inválidos o ATC segue disponível.
            m.chute.get_or_init(|| {
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-chute.dat", b"KCK1")?;
                let valido = match id {
                    26 => f.quadros == [0, 0, 35],
                    36 => f.quadros == [0, 0, 45],
                    _ => matches!(f.quadros, [0, 0, 21..=35]),
                };
                valido.then_some(f)
            }).as_ref()
        } else if brinquedos {
            m.brinquedos.get_or_init(|| {
                FaixasExtras::suplemento(&m, &self.dir, "dados/poses-brinquedos.dat", b"BRQ1")
            }).as_ref().filter(|f| f.quadros[anim] > 0)
        } else if cuidado {
            m.cuidados.get_or_init(|| {
                FaixasExtras::suplemento(&m,&self.dir,"dados/poses-cuidados.dat",b"CUI1")
            }).as_ref().filter(|f| f.quadros[anim]>0)
        } else if berco {
            m.berco.get_or_init(|| {
                let f = FaixasExtras::suplemento(&m, &self.dir, "dados/poses-berco.dat", b"BRC1")?;
                f.quadros.iter().all(|&n| n > 0).then_some(f)
            }).as_ref()
        } else if comemoracao {
            m.comemoracao.get_or_init(||{
                let f=FaixasExtras::suplemento(&m,&self.dir,"dados/poses-desfecho.dat",b"DFE1")?;
                (m.partes.len()==14 && f.quadros==[25,0,0] && f.atlas.len()==4).then_some(f)
            }).as_ref()
        } else if monte {
            m.monte.get_or_init(||FaixasExtras::monte(&m,&self.dir)).as_ref()
        } else if ginasio {
            m.ginasio.get_or_init(|| FaixasExtras::suplemento(&m, &self.dir, "dados/poses-ginasio.dat", b"GIN1"))
                .as_ref().filter(|b| b.quadros[anim] > 1)
        } else if mansao {
            m.mansao.get_or_init(|| FaixasExtras::mansao(&m,&self.dir)).as_ref()
        } else if kokatorimon {
            m.kokatorimon.get_or_init(|| FaixasExtras::kokatorimon(&m, &self.dir)).as_ref()
        } else if fatorial {
            m.fatorial.get_or_init(|| FaixasExtras::fatorial(&m, &self.dir)).as_ref()
        } else if ogremon {
            m.ogremon.get_or_init(|| FaixasExtras::ogremon(&m, &self.dir)).as_ref()
        } else if whamon {
            m.whamon.get_or_init(|| FaixasExtras::whamon(&m)).as_ref()
        } else if corrida {
            m.corrida.get_or_init(|| FaixasExtras::corrida(&m, &self.dir)).as_ref()
        } else if queda {
            m.queda.get_or_init(|| FaixasExtras::queda(&m, &self.dir)).as_ref()
        } else if gcan {
            m.resposta_canion.get_or_init(|| FaixasExtras::canion(&m)).as_ref()
        } else if koda {
            m.resposta_koda
                .get_or_init(|| FaixasExtras::tyrannomon(&m))
                .as_ref()
        } else if convite {
            m.resposta_besouro
                .get_or_init(|| FaixasExtras::besouro(&m))
                .as_ref()
        } else if encontro {
            m.encontro
                .get_or_init(|| match id {
                    0 | 129 => FaixasExtras::greymon(&m),
                    3 | 143 | 154 => FaixasExtras::canion(&m),
                    141 | 169 => FaixasExtras::besouro(&m),
                    113 | 124 | 132 => FaixasExtras::tyrannomon(&m),
                    57 => FaixasExtras::penguinmon(&m),
                    133 => FaixasExtras::meramon(&m),
                    142 => FaixasExtras::angemon(&m),
                    144 => FaixasExtras::garurumon(&m, &self.dir),
                    147 => FaixasExtras::vegiemon(&m, &self.dir),
                    145 => FaixasExtras::frigimon(&m, &self.dir),
                    170 => FaixasExtras::mojyamon(&m, &self.dir),
                    137 | 149 | 173 => FaixasExtras::raro(&m, &self.dir),
                    165 => FaixasExtras::monochromon(&m, &self.dir),
                    150 => FaixasExtras::vademon(&m, &self.dir),
                    151 => FaixasExtras::patamon(&m),
                    157 => FaixasExtras::bakemon(&m),
                    162 => FaixasExtras::etemon(&m, &self.dir),
                    166 => FaixasExtras::leomon(&m, &self.dir),
                    175 => FaixasExtras::ninjamon(&m, &self.dir),
                    _ => None,
                })
                .as_ref()
        } else if reacao {
            m.reacao
                .get_or_init(|| FaixasExtras::reacao(&m, &self.dir))
                .as_ref()
                .filter(|c| c.quadros[anim] > 0)
        } else if distracao {
            m.distracao
                .get_or_init(|| FaixasExtras::carregar(&m, true))
                .as_ref()
        } else if projecao == Projecao::Pista {
            m.curling
                .get_or_init(|| FaixasExtras::carregar(&m, false))
                .as_ref()
        } else {
            None
        };
        let (anim, quadro, quadros, mapas, expressoes) = if let Some(d) = &edor {
            (d.atc.0, d.atc.1, m.quadros, &m.atlas, &m.expressoes)
        } else if let Some(c) = extra {
            (
                anim,
                if chute || ferrao || megaton || estatua || megalo || odor || agua || magma || perfume || toss || nuvem || giga || inverno || vento || giro || agulha || mergulho || feixe || furacao || laser || estatica || veneno || tempestade || tremar || lagrima || arremesso || aurora || meltdown || guindaste {
                    c.quadro(anim, tempo / 0.80)
                } else if cuidado || brinquedos || berco || comemoracao || monte || mansao || kokatorimon || fatorial {
                    tempo.clamp(0., (c.quadros[anim] - 1) as f32)
                } else if encontro && matches!(id, 137 | 144 | 145 | 147 | 149 | 150 | 162 | 166 | 173 | 175) && !queda && !corrida {
                    tempo.clamp(0., (c.quadros[anim] - 1) as f32)
                } else if corrida || (encontro && !queda && !koda && id != 113
                    && (matches!(id, 57 | 129 | 141 | 169) || anim == 0
                        || (id == 143 && anim == 1)
                        || (matches!(id, 133 | 142 | 151) && anim == 2)))
                {
                    tempo.max(0.).rem_euclid((c.quadros[anim] - 1) as f32)
                } else if reacao || encontro {
                    tempo.clamp(0., (c.quadros[anim] - 1) as f32)
                } else {
                    c.quadro(anim, tempo)
                },
                c.quadros,
                &c.atlas,
                &c.expressoes,
            )
        } else {
            let a = if projecao == Projecao::Pista || reacao || encontro {
                0
            } else {
                anim
            };
            // Quem não possui o clipe 19 mantém a respiração de repouso.
            let segundos = if distracao || reacao || encontro {
                tempo / 20.
            } else {
                tempo
            };
            (
                a,
                m.quadro_catalogo(self.alta, projecao, a, segundos),
                m.quadros,
                &m.atlas,
                &m.expressoes,
            )
        };
        let i = quadros[..anim].iter().sum::<usize>() + quadro.floor() as usize;
        let j = (i + 1).min(quadros[..=anim].iter().sum::<usize>() - 1);
        // A casca fechada substitui a aberta em dois instantes do ataque.
        // O disco anula a matriz da peça que some. Interpolar entre as
        // duas escalas exibiria as duas cascas pela metade ao mesmo tempo.
        let mut peso = quadro.fract();
        if self.alta && id == 174 && anim == 2 && projecao == Projecao::Retrato {
            if let Some(casca) = m.partes.first() {
                let oculta = |k: usize| {
                    let tr = casca.poses[k].matriz;
                    tr[0] == 0. && tr[1] == 0. && tr[2] == 0.
                };
                if oculta(i) != oculta(j) {
                    peso = peso.round();
                }
            }
        }
        let atlas = mapas
            .get(expressoes[i] as usize)
            .map_or(&[][..], Vec::as_slice);
        let (sn, cs) = angulo.sin_cos();
        let retrato = !matches!(
            projecao,
            Projecao::Campo(_) | Projecao::Estatua | Projecao::Pista | Projecao::Encontro
        );
        let elevacao = apoio + if let Projecao::Campo(z) = projecao {
            z
        } else {
            0.
        };
        let (cos, sin) = match projecao {
            Projecao::Campo(_) | Projecao::Estatua | Projecao::Pista | Projecao::Encontro => (0.8, 0.6),
            Projecao::Comparacao => (1., 0.),
            _ => INCLINACAO,
        };
        let (centro, unidade, x, y) = match projecao {
            Projecao::Campo(_) | Projecao::Estatua | Projecao::Pista | Projecao::Encontro => {
                ([0.; 3], 0.145 * crate::portes::fator(id), x, y)
            }
            Projecao::Retrato => (m.centro_retrato(self.alta, anim), 0.906 / m.diametro.max(0.1), x, y),
            Projecao::Comparacao => (m.centro, 1., x, y - m.porte.1 * escala * 0.5),
            Projecao::Batalha => {
                let [x0, y0, x1, _] = m.arena(angulo > 0.);
                ([0.; 3], 1., x - escala * (x0 + x1) * 0.5, y + escala * y0)
            }
        };
        let mut raio: f32 = 0.;
        let mut vertices = Vec::with_capacity(m.partes.iter().map(|a| a.base.len()).sum());
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
        let rosto = if encontro && !queda && id == 151 && anim == 1 {
            m.rostos
                .get_or_init(|| RostosPatamon::carregar(&m))
                .as_ref()
                .map(|r| (r.inicio, r.rosto(quadro)))
        } else {
            None
        };
        // EMER usa os olhos da textura durante o gesto. Repetir o recuo
        // de src/modelos/olhos.mjs apenas na peça do 133.atc conferido.
        let grito = encontro && !queda && id == 133 && anim == 1 && extra.is_some();
        // A marcha e a corrida de EGRE usam a expressão do atlas sob
        // os olhos em relevo. O exportador confere o intervalo da peça 2.
        let egre = encontro && !queda && id == 129 && anim < 2 && extra.is_some();
        let meteoro = encontro && !queda && id == 113 && anim == 2 && extra.is_some() && expressoes[i] == 1;
        for (indice, parte) in m.partes.iter().enumerate() {
            let pose = |q: usize| match extra {
                Some(c) => &c.poses[q * m.partes.len() + indice],
                None => &parte.poses[q],
            };
            let (primeira, segunda) = (pose(i), pose(j));
            let (a, b) = (primeira.matriz, segunda.matriz);
            let pose_edor = edor.as_ref().and_then(|d| d.matrizes.as_ref());
            let tr: Mat = if let Some(pecas) = pose_edor {
                pecas[indice]
            } else {
                std::array::from_fn(|k| a[k] + (b[k] - a[k]) * peso)
            };
            let cabeca_edor = edor.as_ref().filter(|_| indice == 0);
            let pele_edor = cabeca_edor.zip(pose_edor);
            let girar = |p: V, trans: f32| {
                let f = |k: usize| {
                    p[0] * tr[k] + p[1] * tr[k + 1] + p[2] * tr[k + 2] + trans * tr[k + 3]
                };
                let (u, v, d) = (f(0), f(4), f(8));
                [u * cs + d * sn, v, d * cs - u * sn]
            };
            let face = rosto.filter(|_| indice == 1);
            let recolher = if grito && indice == 1 && parte.base.len() == 6147 {
                1535..4685
            } else if meteoro && indice == 1 && parte.base.len() == 5820 {
                // INSE #30 substitui os olhos em relevo pela expressão fechada.
                1928..5078
            } else if egre && indice == 2 {
                1080..4230
            } else {
                0..0
            };
            for (k, v) in parte.base.iter().enumerate() {
                let (p, n) = if let Some(((d, ossos), ind)) = pele_edor.zip(v.flex) {
                    d.deformar(ossos, ind, v)
                } else if let Some(ind) = v.flex {
                    let (u, d) = (primeira.pele[ind], segunda.pele[ind]);
                    let ajuste = |k: usize| u[k] as f32 + (d[k] as f32 - u[k] as f32) * peso;
                    (
                        std::array::from_fn(|l| ajuste(l) / 32.),
                        std::array::from_fn(|l| ajuste(l + 3) / 32767.),
                    )
                } else if recolher.contains(&k) {
                    ([0.; 3], v.n)
                } else if let Some((inicio, dados)) = face {
                    dados
                        .get(k.wrapping_sub(inicio))
                        .copied()
                        .unwrap_or((v.p, v.n))
                } else {
                    (v.p, v.n)
                };
                let p = cabeca_edor.map_or(p, |d| d.piscar(k, p));
                let [lado, alto, fundo] = girar(p, 1.);
                let lado = lado - centro[0] * cs - centro[2] * sn;
                let alto = alto - centro[1];
                let fundo = fundo - centro[2] * cs + centro[0] * sn;
                let [nx, ny, nz] = girar(n, 0.);
                // A profundidade ortográfica em cada amostra é a altura sobre
                // o chão. Equivale a (pé_y-tela_y)/(escala*0.8)+0.75*fundo.
                let px = x + lado * escala * unidade;
                let py = y + (sin * fundo - cos * alto) * escala * unidade;
                if projecao == Projecao::Retrato {
                    raio = raio.max((px - x).abs()).max((py - y).abs())
                }
                x0 = x0.min(px as usize);
                y0 = y0.min(py as usize);
                x1 = x1.max(px.ceil() as usize);
                y1 = y1.max(py.ceil() as usize);
                let altura = if retrato {
                    512. + (cos * fundo + sin * alto) * 0.145
                } else {
                    alto * unidade + elevacao
                };
                vertices.push(Ponto {
                    x: px,
                    y: py,
                    z: altura,
                    n: [nx, cos * ny - sin * nz, sin * ny + cos * nz],
                    u: v.uv[0],
                    v: v.uv[1],
                    cor: v.cor,
                    brilho: v.brilho,
                    material: v.material,
                })
            }
        }
        // A câmera da eclosão acompanha os saltos mais altos. Usar a
        // silhueta já articulada e transladar o conjunto inteiro, sem
        // alterar o tamanho do bebê, a animação ou o chão nos pousos.
        if eclosao {
            let topo=vertices.iter().map(|v|v.y).fold(f32::INFINITY,f32::min);
            if topo<136. {
                let margem=32.;
                let faixa=136.-margem;
                let previsto=margem+faixa*((topo-136.)/faixa).exp();
                let dy=previsto-topo;
                for v in &mut vertices { v.y+=dy; }
                y0=previsto.floor() as usize;
                y1+=dy.ceil() as usize;
            }
        }
        // Digitamamon recolhe as pernas no ápice. Medir o centro antes de
        // limitar o raio evita que a câmera reduza o ovo e o amplie de novo.
        // As escalas de cada movimento acomodam a extensão das pernas.
        let salto_visor = self.alta && id == 174 && anim != 0 && projecao == Projecao::Retrato;
        if salto_visor && !vertices.is_empty() {
            let (mut l, mut t) = (f32::INFINITY, f32::INFINITY);
            let (mut r, mut b) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            for v in &vertices {
                l = l.min(v.x);
                t = t.min(v.y);
                r = r.max(v.x);
                b = b.max(v.y);
            }
            // Seguir quatro quintos do salto conserva a subida e a queda.
            let dx = ((l + r) * 0.5 - x) * 0.8;
            let dy = ((t + b) * 0.5 - y) * 0.8;
            let k = (if anim == 1 { 0.65 } else { 0.53 }) / 0.906;
            raio = 0.;
            (x0, y0, x1, y1) = (w, h, 0, 0);
            for v in &mut vertices {
                v.x = x + (v.x - x - dx) * k;
                v.y = y + (v.y - y - dy) * k;
                raio = raio.max((v.x - x).abs()).max((v.y - y).abs());
                x0 = x0.min(v.x as usize);
                y0 = y0.min(v.y as usize);
                x1 = x1.max(v.x.ceil() as usize);
                y1 = y1.max(v.y.ceil() as usize);
            }
            #[cfg(test)]
            assert!(raio <= escala * 0.49, "zoom automático em {anim}/{quadro} a {angulo} rad");
        }
        if projecao == Projecao::Retrato && raio > escala * 0.49 {
            let k = escala * 0.49 / raio;
            for v in &mut vertices {
                v.x = x + (v.x - x) * k;
                v.y = y + (v.y - y) * k;
                x0 = x0.min(v.x as usize);
                y0 = y0.min(v.y as usize);
                x1 = x1.max(v.x.ceil() as usize);
                y1 = y1.max(v.y.ceil() as usize);
            }
        }
        x1 = x1.min(w);
        y1 = y1.min(h);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let stride = x1 - x0 + 2;
        let mut camada = vec![(f32::NEG_INFINITY, 0u32); stride * (y1 - y0 + 2)];
        let mut inicio = 0;
        for parte in &m.partes {
            let vs = &vertices[inicio..];
            inicio += parte.base.len();
            for tri in parte.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| vs[tri[k] as usize]);
                let (bx, by, cx, cy) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
                let area = bx * cy - by * cx;
                if area >= -0.00001 || !area.is_finite() {
                    continue;
                }
                let left = a.x.min(b.x).min(c.x) as usize;
                let right = (a.x.max(b.x).max(c.x).ceil() as usize).min(x1);
                let top = a.y.min(b.y).min(c.y) as usize;
                let bottom = (a.y.max(b.y).max(c.y).ceil() as usize).min(y1);
                let inv = 1. / area;
                for py in top..bottom {
                    let dy = py as f32 + 0.5 - a.y;
                    for px in left..right {
                        let dx = px as f32 + 0.5 - a.x;
                        let wb = (dx * cy - dy * cx) * inv;
                        let wc = (dy * bx - dx * by) * inv;
                        let wa = 1. - wb - wc;
                        if wa < -0.00001 || wb < -0.00001 || wc < -0.00001 {
                            continue;
                        }
                        let mix = |a: f32, b: f32, c: f32| a * wa + b * wb + c * wc;
                        let altura = mix(a.z, b.z, c.z);
                        let dst = &mut camada[(py - y0 + 1) * stride + px - x0 + 1];
                        if altura < dst.0 {
                            continue;
                        }
                        let u = mix(a.u, b.u, c.u);
                        let v = mix(a.v, b.v, c.v);
                        let cor = if a.material == 255 {
                            std::array::from_fn(|k| mix(a.cor[k], b.cor[k], c.cor[k]))
                        } else {
                            let Some(cor) = m.textura(atlas, u, v) else {
                                continue;
                            };
                            cor
                        };
                        let n = std::array::from_fn(|k| mix(a.n[k], b.n[k], c.n[k]));
                        *dst = (
                            altura,
                            tinta(cor, n, mix(a.brilho, b.brilho, c.brilho), a.material, u, v),
                        );
                    }
                }
            }
        }
        // Desenhar o contorno uma única vez em torno da silhueta. Um pixel
        // encoberto por uma parede não ganha linha por cima da fachada.
        for py in y0..y1 {
            let mut k = (py - y0 + 1) * stride + 1;
            for px in x0..x1 {
                let (altura, mut c) = camada[k];
                let i = py * w + px;
                if altura.is_finite() && (retrato || z[i] <= 5. || altura >= z[i]) {
                    let borda = camada[k - 1]
                        .0
                        .min(camada[k + 1].0)
                        .min(camada[k - stride].0)
                        .min(camada[k + stride].0);
                    if !borda.is_finite() {
                        c = ((c >> 2) & 0x3f3f3f) + 0x130f23
                    } else if altura - borda > 6. {
                        c = ((c >> 1) & 0x7f7f7f) + ((c >> 2) & 0x3f3f3f) + 0x060409
                    }
                    if projecao == Projecao::Estatua {
                        // Conservar os sulcos da malha sob uma camada de gelo azul.
                        let luz = (((c >> 16) & 255) + 2 * ((c >> 8) & 255) + (c & 255)) / 4;
                        c = crate::tela::lerp(0x1b4e84, 0xe1fbff, luz);
                        if !borda.is_finite() {
                            c = 0xcafbff
                        }
                    }
                    pixels[i] = c;
                    z[i] = altura;
                }
                k += 1;
            }
        }
    }
}

#[cfg(test)]
mod testes_distracao {
    use super::*;

    #[test]
    fn agumon_muda_de_expressao_e_espera_no_quadro_11() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let render = |q| {
            let mut px = vec![0; 320 * 320];
            let mut z = vec![0.; px.len()];
            a.desenhar(
                3, DISTRACAO, q, 0.8, 160., 215., 3., 320, 320, &mut px, &mut z,
            );
            px
        };
        let inicio = render(2.);
        let espera = render(11.);
        assert!(espera.iter().any(|&cor| cor != 0));
        assert!(inicio != espera);
        assert!(espera == render(12.) && espera == render(101.));
        let m = a.obter(3).unwrap();
        let c = m.distracao.get().unwrap().as_ref().unwrap();
        assert_eq!((c.quadros[0], c.ciclo), (21, Some((10, 11))));
        assert_ne!(c.expressoes[0], c.expressoes[4]);
        assert_eq!(c.expressoes[0], c.expressoes[16]);
    }

    #[test]
    fn distracao_disponivel_para_cada_rival_de_campo() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let fichas: serde_json::Value =
            serde_json::from_slice(include_bytes!("../recursos/dados/combate.json")).unwrap();
        let mut ativos = std::collections::BTreeSet::new();
        let mut dados = Dados(include_bytes!("../recursos/dados/poses-distracao.dat"));
        assert_eq!(dados.ler(4).unwrap(), b"DST1");
        while !dados.0.is_empty() {
            let tam = dados.tamanho(dados.0.len()).unwrap();
            let bloco = dados.ler(tam).unwrap();
            let id = u32::from_le_bytes(bloco[..4].try_into().unwrap());
            assert!(ativos.insert(id));
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::carregar(&m, true).unwrap_or_else(|| panic!("Ator {id}"));
            for quadro in 2..=101 {
                let t = c.quadro(0, quadro as f32);
                assert!(t >= 0. && t < c.quadros[0] as f32);
            }
        }
        assert_eq!(ativos.len(), 144);
        for r in fichas["npcs"].as_array().unwrap() {
            assert!(ativos.contains(&(r["id"].as_u64().unwrap() as u32)));
        }
    }

    #[test]
    fn defesa_e_reacoes_do_campo() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut n = [0; 3];
        // Os IDs do disco têm lacunas e chegam a 175. Conferir os
        // mesmos atores validados pela extração da raiz de reação.
        let grupos: std::collections::BTreeMap<u32, serde_json::Value> =
            serde_json::from_str(include_str!("../recursos/dados/reacao-combate.json")).unwrap();
        assert_eq!(grupos.len(), 141);
        for (id, dados) in grupos {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::reacao(&m, &a.dir).unwrap_or_else(|| panic!("Ator {id}"));
            for (k, can) in [(1, "40"), (2, "41")] {
                assert_eq!(c.quadros[k], dados[can].as_array().map_or(0, Vec::len));
            }
            {
                for k in 0..3 {
                    n[k] += usize::from(c.quadros[k] > 0);
                }
                if id == 3 {
                    assert_eq!(c.quadros, [9, 41, 41]);
                }
                if id == 125 {
                    assert_eq!(c.quadros, [0, 41, 0]);
                }
            }
        }
        assert_eq!(n, [140, 141, 140]);
        let render = |anim, q| {
            let mut px = vec![0; 320 * 320];
            let mut z = vec![0.; px.len()];
            a.desenhar(3, anim, q, 0.8, 160., 215., 3., 320, 320, &mut px, &mut z);
            px
        };
        let inicio = render(40, 0.);
        let alto = render(40, 7.);
        assert!(inicio != alto && alto.iter().any(|&c| c != 0));
        assert!(alto != render(41, 7.));
        assert!(render(37, 8.) == render(37, 9.));
        assert!(render(40, 40.) == render(40, 41.));
    }

    #[test]
    fn poses_rigidas_flexiveis_e_curling() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for (id, ciclo) in [(5, (9, 13)), (17, (10, 11)), (38, (9, 11))] {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::carregar(&m, true).unwrap();
            assert_eq!(c.ciclo, Some(ciclo));
            for (p, parte) in c.poses.iter().zip(m.partes.iter().cycle()) {
                assert_eq!(p.pele.len(), parte.poses[0].pele.len());
            }
        }
        for id in [0, 57, 149] {
            let m = a.obter(id).unwrap();
            assert!(FaixasExtras::carregar(&m, false).is_some());
        }
        assert!(FaixasExtras::carregar(&a.obter(117).unwrap(), true).is_none());
    }
}

#[cfg(test)]
mod testes_fatorial {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn fatorial_banco_e_rostos() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let n = FaixasExtras::fatorial(&a.obter(135).unwrap(), &a.dir).unwrap();
        assert_eq!(n.quadros, [0, 0, 70]);
        assert_eq!(n.poses.len(), 70 * 20);
        assert_eq!(&n.expressoes[..45], &[0; 45]);
        assert_eq!(&n.expressoes[45..], &[1; 25]);
        let g = FaixasExtras::fatorial(&a.obter(161).unwrap(), &a.dir).unwrap();
        assert_eq!(g.quadros, [0, 0, 37]);
        for (q, &e) in g.expressoes.iter().enumerate() {
            assert_eq!(e as usize, (q.min(35) / 2) % 2);
        }
        for (id, n) in [(3, [25, 31, 0]), (5, [25, 53, 0])] {
            let c = FaixasExtras::fatorial(&a.obter(id).unwrap(), &a.dir).unwrap();
            assert_eq!(c.quadros, n);
        }
        assert_eq!(quadro_fatorial(3, 23, 34.5), 14.5);
        assert_eq!(quadro_fatorial(5, 23, 45.), 13.);
    }

    #[test]
    fn fatorial_poses_marcha_e_queda() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(id, anim, q, 0.32, 640., 420., 2., &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for (id, anim, fim) in [(135, 28, 69.), (161, 28, 36.), (161, 43, 17.), (3, 22, 24.)] {
            assert!(render(id, anim, 0.) != render(id, anim, 12.));
            assert!(render(id, anim, fim) == render(id, anim, fim + 5.));
        }
        assert!(render(5, 23, 13.) == render(5, 23, 45.));
        assert_eq!(avanco_corrida(135, 10.), 590.);
        assert_eq!(avanco_corrida(161, 16.), 750.);
    }

    #[test]
    fn fatorial_marcas_de_som() {
        assert_eq!(som_fatorial(135, 4, 24), Some(40));
        assert_eq!(som_fatorial(3, 4, 15), Some(26));
        assert_eq!(som_fatorial(161, 43, 8), Some(7));
        assert_eq!(som_fatorial(161, 43, 26), None);
        assert_eq!(som_fatorial(5, 2, 21), Some(16));
        assert_eq!(som_fatorial(13, 23, 38), Some(26));
        let cortes = (0..90).filter(|&q| som_fatorial(161, 28, q) == Some(34));
        assert_eq!(cortes.collect::<Vec<_>>(), [9, 17, 27, 35]);
        assert_eq!(voz_numemon(5, 4), Some(81));
        assert_eq!(voz_numemon(5, 27), Some(90));
        assert_eq!(voz_numemon(3, 45), Some(88));
        assert_eq!(voz_numemon(14, 4), None);
        assert_eq!(voz_numemon(135, 4), None);
    }
}

#[cfg(test)]
mod testes_ogremon {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn ogremon_tunel_quatro_gestos_e_palpebras() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let m = a.obter(154).unwrap();
        let g = FaixasExtras::ogremon(&m, &a.dir).unwrap();
        assert_eq!(g.quadros, [17, 27, 94]);
        assert_eq!(g.poses.len(), 138 * 16);
        assert_eq!(g.atlas.len(), 4);
        assert_eq!(&g.expressoes[..17], &[0; 17]);
        assert_eq!(&g.expressoes[17..31], &[1; 14]);
        assert_eq!(&g.expressoes[31..35], &[2; 4]);
        assert_eq!(&g.expressoes[35..44], &[3; 9]);
        assert_eq!(&g.expressoes[44..81], &[0; 37]);
        for (q, &e) in g.expressoes[81..].iter().enumerate() {
            assert_eq!(e, if q < 48 && q % 8 >= 5 { 2 } else { 0 });
        }
        assert_eq!(g.poses[1].pele.len(), 1400);
        assert!(g.poses[1].pele != g.poses[17 * 16 + 1].pele);
        assert!(FaixasExtras::ogremon(&a.obter(34).unwrap(), &a.dir).is_none());
        let q = FaixasExtras::queda(&a.obter(3).unwrap(), &a.dir).unwrap();
        assert_eq!(q.quadros, [21, 21, 0]);
        assert_eq!(&q.expressoes[..12], &[0; 12]);
        assert_eq!(&q.expressoes[12..21], &[1; 9]);
        assert_eq!(sons_queda(3, 43), vec![(15, 34)]);
        assert_eq!(avanco_queda_agumon(-1.), 0.);
        assert_eq!(avanco_queda_agumon(2.), -3.);
        assert_eq!(avanco_queda_agumon(11.5), 69.);
        assert_eq!(avanco_queda_agumon(15.), 120.);
        assert_eq!(avanco_queda_agumon(99.), 125.);
        assert_eq!(avanco_queda_agumon(f32::NAN), 0.);
    }

    #[test]
    fn ogremon_tunel_espera_caidos_e_transicoes() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(id, anim, q, 0.48, 640., 386., 2.3, &mut t);
            assert!(t.px.iter().any(|&c| c != 0));
            t.px.clone()
        };
        let corrida = render(154, 4, 3.);
        for (id, anim, fim) in [(154, 28, 26.), (154, 30, 36.), (154, 32, 56.), (3, 43, 20.)] {
            assert!(render(id, anim, 0.) != render(id, anim, 14.));
            assert!(render(id, anim, fim) == render(id, anim, fim + 42.));
        }
        assert!(render(154, 29, 2.) == render(154, 29, 18.));
        assert!(render(154, 29, 2.) != render(154, 29, 8.));
        assert!(render(154, 4, 23.) == corrida);
    }
}

#[cfg(test)]
mod testes_whamon {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn whamon_faixas_expressoes_e_raiz() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let c = FaixasExtras::whamon(&a.obter(146).unwrap()).unwrap();
        assert_eq!(c.quadros, [0, 41, 0]);
        assert_eq!(c.poses.len(), 328);
        assert!(c.expressoes.iter().all(|&e| e == 0));
        assert!(c.poses[0].matriz != c.poses[8 * 20].matriz);
        let f = FaixasExtras::whamon(&a.obter(0).unwrap()).unwrap();
        assert_eq!(f.poses.len(), 574);
        assert_eq!(f.atlas.len(), 3);
        for (q, &e) in f.expressoes.iter().enumerate() {
            let esperado = match q {
                0..=3 | 36..=40 => 0,
                11..=12 | 15..=16 | 24..=25 | 34..=35 => 2,
                _ => 1,
            };
            assert_eq!(e, esperado);
        }
        let ogro = a.obter(154).unwrap();
        assert!(FaixasExtras::whamon(&ogro).is_none());
        let r = FaixasExtras::reacao(&ogro, &a.dir).unwrap();
        assert_eq!(r.quadros, [7, 39, 41]);
        assert_eq!(&r.expressoes[7..16], &[2; 9]);
        assert_eq!(&r.expressoes[16..20], &[3; 4]);
        assert_eq!(&r.expressoes[25..46], &[1; 21]);
        assert_eq!(avanco_investida(146, 1.5), 22.5);
        assert_eq!(avanco_investida(146, 20.), 120.);
        assert_eq!(avanco_investida(146, 100.), 180.);
        assert_eq!(avanco_investida(154, 8.), -590.);
        assert_eq!(avanco_investida(154, 12.), -665.);
        assert_eq!(avanco_investida(154, 20.), -655.);
        assert_eq!(avanco_investida(154, 90.), -540.);
        assert_eq!(avanco_investida(0, 15.), 0.);
        assert_eq!(avanco_investida(146, f32::NAN), 0.);
        assert_eq!(sons_corrida(139, 12), vec![(3, 26), (9, 26)]);
        assert_eq!(sons_corrida(112, 20), vec![(7, 62)]);
    }

    #[test]
    fn whamon_balsa_investida_e_reacao() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            if id == 0 {
                a.treinador_canion(anim, q, 0.65, 640., 410., 1.9, &mut t);
            } else {
                a.canion(id, anim, q, 0.65, 640., 410., 1.9, &mut t);
            }
            assert!(t.px.iter().any(|&px| px != 0));
            t.px.clone()
        };
        assert!(render(146, 28, 3.) == render(146, 0, 3.));
        assert!(render(146, 28, 0.) == render(146, 28, 20.));
        for (id, anim, fim) in [(0, 25, 40.), (146, 31, 40.), (154, 40, 38.)] {
            assert!(render(id, anim, 0.) != render(id, anim, 12.));
            assert!(render(id, anim, fim) == render(id, anim, fim + 9.));
        }
        for (id, anim, periodo) in [(139, 4, 12.), (112, 2, 20.), (112, 4, 20.)] {
            assert!(render(id, anim, 3.) == render(id, anim, 3. + periodo));
        }
    }

    #[test]
    fn whamon_dupla_a_bordo_tem_profundidade_propria() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        for id in [0, 3, 5] {
            for anim in [0, 2, if id == 0 { 3 } else { 4 }] {
                t.px.fill(0);
                t.z.fill(0.);
                a.canion(id, anim, 3., 0.5, 640., 385., 2.3, &mut t);
                let base = t.px.clone();
                assert!(base.iter().any(|&c| c != 0));
                t.px.fill(0);
                t.z.fill(112.);
                a.a_bordo(id, anim, 3., 0.5, 640., 385., 2.3, 0., &mut t);
                assert!(t.px.iter().all(|&c| c == 0));
                a.a_bordo(id, anim, 3., 0.5, 640., 385., 2.3, 160., &mut t);
                assert_eq!(base.iter().filter(|&&c| c != 0).count(),
                           t.px.iter().filter(|&&c| c != 0).count());
                assert!(t.z.iter().any(|&h| h >= 160.));
            }
        }
    }
}

#[cfg(test)]
mod testes_shellmon {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn shellmon_passos_de_todos_os_clipes_quatro() {
        let (mut atores, mut sons) = (0, 0);
        for id in 1..180 {
            if let Some(d) = dados_corrida(id) {
                atores += 1;
                let n = d.periodo as u16;
                let ciclo = sons_corrida(id, n);
                sons += ciclo.len();
                assert!(ciclo.iter().all(|&(q, s)| q < n && s <= 65));
                let dobro = sons_corrida(id, 2 * n);
                assert_eq!(dobro.len(), 2 * ciclo.len());
                for (i, &(q, s)) in ciclo.iter().enumerate() {
                    assert_eq!(dobro[i + ciclo.len()], (q + n, s));
                }
                let comprimento = avanco_corrida(id, n as f32);
                assert!(comprimento.is_finite() && comprimento > 0.);
                assert_eq!(avanco_corrida(id, 2. * n as f32), 2. * comprimento);
            }
        }
        assert_eq!((atores, sons), (161, 281));
        assert_eq!(avanco_corrida(155, 6.5), 82.5);
        assert_eq!(avanco_corrida(155, 20.), 725.);
        assert_eq!(avanco_corrida(155, 22.), 800.);
        assert_eq!(avanco_corrida(155, 42.), 1525.);
        assert_eq!(avanco_corrida(3, 12.), 540.);
        assert_eq!(avanco_corrida(154, 20.), 1000.);
        assert_eq!(sons_corrida(3, 10), vec![(3, 26), (9, 26)]);
        assert_eq!(sons_corrida(155, 20), vec![(6, 16), (17, 16)]);
        assert_eq!(sons_corrida(76, 10), vec![(0, 65), (5, 65)]);
        assert!(sons_corrida(155, 6).is_empty() && sons_corrida(124, 100).is_empty());
        assert_eq!(avanco_corrida(u32::MAX, 10.), 0.);
        assert_eq!(avanco_corrida(155, f32::NAN), 0.);
    }

    #[test]
    fn shellmon_faixa_exata_com_variantes_e_pele() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for (id, n) in [(155, 23), (35, 23), (91, 23), (17, 13), (38, 21), (158, 25), (5, 19)] {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::corrida(&m, &a.dir).unwrap();
            assert_eq!(c.quadros, [n, 0, 0]);
            assert_eq!(c.poses.len(), n * m.partes.len());
            for (p, parte) in c.poses.iter().zip(m.partes.iter().cycle()) {
                assert_eq!(p.pele.len(), parte.poses[0].pele.len());
            }
            if id == 155 {
                assert_eq!(m.partes.len(), 11);
                assert_eq!(c.atlas[0], m.atlas[0]);
                assert!(c.expressoes.iter().all(|&e| e == 0));
                assert!(c.poses[0].matriz != c.poses[7 * 11].matriz);
            }
        }
        let ogro = a.obter(154).unwrap();
        assert_eq!(ogro.quadros, [17, 23, 41]);
        assert!(ogro.expressoes[40..].iter().enumerate().all(|(q, &e)| {
            (e == 1) == (10..35).contains(&q)
        }));
        assert!(FaixasExtras::corrida(&ogro, &a.dir).is_none());
        assert!(FaixasExtras::canion(&ogro).is_some());
    }

    #[test]
    fn shellmon_corrida_da_ponte_e_fumaca_de_ogremon() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            if id == 0 {
                a.treinador_canion(anim, q, 0.43, 640., 415., 2.7, &mut t);
            } else {
                a.canion(id, anim, q, 0.43, 640., 415., 2.7, &mut t);
            }
            assert!(t.px.iter().any(|&p| p != 0));
            t.px.clone()
        };
        for (id, periodo) in [(155, 22.), (3, 12.), (5, 18.), (17, 12.), (38, 20.), (158, 24.)] {
            assert!(render(id, 4, 6.5) == render(id, 4, 6.5 + periodo));
            assert!(render(id, 4, 0.) != render(id, 4, 6.5));
        }
        assert!(render(154, 46, 0.) != render(154, 46, 26.));
        assert!(render(154, 46, 0.) == render(154, 46, 40.));
        assert!(render(154, 46, 26.) != render(154, 31, 26.));
        for (clipe, fim) in [(7, 16.), (23, 6.)] {
            assert!(render(0, clipe, fim) == render(0, clipe, 30.));
            assert!(render(0, clipe, 5.) != render(0, 0, 5.));
        }
    }
}

#[cfg(test)]
mod testes_canion {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn canion_canais_e_expressao_dos_atores() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for (id, n, atlas) in [
            (0, [13, 17, 42], 8), (3, [13, 0, 0], 1),
            (154, [21, 31, 0], 1), (143, [29, 24, 86], 1),
        ] {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::canion(&m).unwrap();
            assert_eq!(c.quadros, n);
            assert_eq!(c.poses.len(), n.iter().sum::<usize>() * m.partes.len());
            assert_eq!(c.atlas.len(), atlas);
            for (p, pose) in m.partes.iter().zip(c.poses.iter()) {
                assert_eq!(pose.pele, p.poses[0].pele);
            }
        }
        assert!(FaixasExtras::canion(&a.obter(17).unwrap()).is_none());
    }

    #[test]
    fn canion_queda_da_especie_e_marcacoes_mmd() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for (id, n) in [
            (3, [21, 21, 0]), (17, [21, 21, 0]), (154, [33, 35, 0]),
            (38, [23, 43, 0]), (79, [23, 43, 0]), (158, [23, 43, 0]),
        ] {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::queda(&m, &a.dir).unwrap();
            assert_eq!(c.quadros, n);
            assert_eq!(c.poses.len(), n.iter().sum::<usize>() * m.partes.len());
            for (canal, &fim) in n[..2].iter().enumerate() {
                for (q, slot) in sons_queda(id, 43 + canal as u8) {
                    assert!((q as usize) < fim && slot <= 56);
                }
            }
        }
        assert!(FaixasExtras::queda(&a.obter(124).unwrap(), &a.dir).is_none());
        assert_eq!(sons_queda(29, 43), vec![(6, 43)]);
        assert_eq!(sons_queda(43, 43), vec![(2, 44)]);
        assert_eq!(sons_queda(43, 44), vec![(17, 45)]);
        assert_eq!(sons_queda(21, 43), vec![(5, 48)]);
        assert_eq!(sons_queda(21, 44), vec![(59, 47)]);
        assert_eq!(sons_queda(3, 43), vec![(15, 34)]);
        assert_eq!(sons_queda(20, 44), vec![(5, 26), (19, 9), (35, 10)]);
        assert!(sons_queda(3, 44).is_empty() && sons_queda(124, 43).is_empty());
    }

    #[test]
    fn canion_marcha_queda_salto_e_decolagem() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            if id == 0 {
                a.treinador_canion(anim, q, 0.37, 640., 450., 2., &mut t);
            } else {
                a.canion(id, anim, q, 0.37, 640., 450., 2., &mut t);
            }
            assert!(t.px.iter().any(|&p| p != 0));
            t.px.clone()
        };
        for (id, anim, n) in [(0, 3, 12.), (3, 4, 12.), (154, 4, 20.), (143, 4, 28.), (143, 28, 23.)] {
            assert!(render(id, anim, 2.) == render(id, anim, n + 2.));
        }
        for (id, anim, fim) in [
            (0, 20, 6.), (0, 26, 14.), (0, 18, 26.), (154, 31, 30.),
            (143, 29, 85.), (3, 43, 20.), (3, 44, 20.), (158, 43, 22.),
        ] {
            assert!(render(id, anim, fim) == render(id, anim, fim + 13.));
        }
        assert!(render(3, 43, 5.) != render(3, 44, 5.));
        assert!(render(154, 31, 10.) != render(154, 4, 10.));
        for c in [15, 16, 19, 24] {
            assert!(render(0, c, 4.) != render(0, 0, 4.) || render(0, c, 13.) != render(0, 0, 13.));
        }
    }
}

#[cfg(test)]
mod testes_tyrannomon {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn tyrannomon_etyr_tirs_inse_e_gestos_de_boys() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for (id, n, mapas) in [
            (0, [17, 15, 46], 10), (113, [3, 31, 59], 2),
            (124, [31, 0, 0], 1), (132, [21, 0, 0], 1),
        ] {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::tyrannomon(&m).unwrap();
            assert_eq!(c.quadros, n);
            assert_eq!(c.poses.len(), n.iter().sum::<usize>() * m.partes.len());
            assert_eq!(c.atlas.len(), mapas);
            if id == 113 {
                assert_eq!(c.atlas[1], m.atlas[2]);
                for (q, &e) in c.expressoes[34..].iter().enumerate() {
                    assert_eq!(e == 1, matches!(q, 10..=21 | 32..=35 | 44..=47));
                }
            }
            if id == 124 {
                for (i, p) in m.partes.iter().enumerate() {
                    assert_eq!(c.poses[i].matriz, p.poses[25].matriz);
                    assert_eq!(c.poses[5 * 25 + i].matriz[3], p.poses[30].matriz[3] - 15.);
                }
            }
        }
        assert!(FaixasExtras::tyrannomon(&a.obter(141).unwrap()).is_none());
    }

    #[test]
    fn tyrannomon_periodos_reacoes_e_gestos_compartilhados() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            if id == 0 {
                a.treinador_tyrannomon(anim, q, 0.37, 640., 400., 3., &mut t);
            } else {
                a.tyrannomon(id, anim, q, 0.37, 640., 400., 3., &mut t);
            }
            assert!(t.px.iter().any(|&p| p != 0));
            t.px.clone()
        };
        for (id, c, n) in [(132, 4, 20.), (124, 2, 30.)] {
            assert!(render(id, c, 2.) == render(id, c, n + 2.));
            assert!(render(id, c, 2.) != render(id, 0, 2.));
        }
        for (c, ultimo) in [(28, 2.), (29, 30.), (30, 58.)] {
            assert!(render(113, c, ultimo) == render(113, c, 100.));
        }
        assert!(render(113, 28, 2.) != render(113, 29, 12.));
        assert!(render(113, 30, 9.) != render(113, 30, 10.));
        for (c, ultimo) in [(19, 60.), (7, 16.), (5, 9.), (22, 6.), (16, 50.), (23, 6.), (24, 30.)] {
            assert!(render(0, c, ultimo) == render(0, c, 100.));
            assert!(render(0, c, 4.) != render(0, c, 0.) || render(0, c, ultimo) != render(0, c, 0.));
        }
    }
}

#[cfg(test)]
mod testes_besouros {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn besouros_usam_ekab_e_ekuw_e_conservam_a_marcha() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for id in [19, 51] {
            assert!(FaixasExtras::besouro(&a.obter(id).unwrap()).is_none());
        }
        for (id, np) in [(141, 26), (169, 28)] {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::besouro(&m).unwrap();
            assert_eq!(c.quadros, [21; 3]);
            assert_eq!(c.poses.len(), 63*np);
            assert!(c.atlas == m.atlas);
            for i in 0..21 {
                for (j, p) in m.partes.iter().enumerate() {
                    assert_eq!(c.poses[(42+i)*np+j].matriz, p.poses[i].matriz);
                    let mut andar = c.poses[(21+i)*np+j].matriz;
                    andar[3] = p.poses[21+i].matriz[3];
                    assert_eq!(andar, p.poses[21+i].matriz);
                }
            }
        }
        let c = FaixasExtras::besouro(&a.obter(0).unwrap()).unwrap();
        assert_eq!(c.quadros, [0, 61, 0]);
        assert_eq!(c.poses.len(), 61*14);
        assert_eq!(&c.expressoes[..8], &[0,0,0,0,1,1,2,2]);
    }

    #[test]
    fn besouros_ciclos_e_gesto_19_independente_da_vila() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |id, anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            if id == 0 {
                a.treinador_besouro(anim, q, 0.37, 640., 400., 3., &mut t);
            } else if id == 129 {
                a.treinador_greymon(anim, q, 0.37, 640., 400., 3., &mut t);
            } else if anim == 99 {
                a.desenhar(id, 0, 0., 0.37, 640., 400., 3., W, H, &mut t.px, &mut t.z);
            } else {
                a.besouro(id, anim, q, 0.37, 640., 400., 3., &mut t);
            }
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for id in [141, 169] {
            for c in [0, 2, 4] {
                assert!(render(id, c, 3.5) == render(id, c, 23.5));
            }
            assert!(render(id, 0, 0.) == render(id, 99, 0.));
            assert!(render(id, 2, 5.) != render(id, 4, 5.));
        }
        let vila = render(129, 15, 11.);
        assert!(render(0, 19, 0.) != render(0, 19, 15.));
        assert!(render(0, 19, 60.) == render(0, 19, 100.));
        assert!(render(0, 19, 11.) != vila);
        assert!(render(129, 15, 11.) == vila);
    }
}

#[cfg(test)]
mod testes_greymon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn greymon_egre_reusa_129_e_confere_as_expressoes_de_boys() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        assert!(FaixasExtras::greymon(&a.obter(5).unwrap()).is_none());
        let m = a.obter(129).unwrap();
        let c = FaixasExtras::greymon(&m).unwrap();
        assert_eq!(c.quadros, [19, 21, 21]);
        assert_eq!(c.poses.len(), 61 * 20);
        assert!(c.atlas == m.atlas[..2]);
        assert_eq!(&c.expressoes[..40], &[1; 40]);
        assert_eq!(&c.expressoes[40..], &[0; 21]);
        assert_eq!(c.poses[2*20].matriz[3], 5.);
        assert_eq!(c.poses[11*20].matriz[3], -5.);
        for i in 0..21 {
            for (j, p) in m.partes.iter().enumerate() {
                assert_eq!(c.poses[(40+i)*20+j].matriz, p.poses[i].matriz);
                let mut andar = c.poses[(19+i)*20+j].matriz;
                andar[3] = p.poses[21+i].matriz[3];
                assert_eq!(andar, p.poses[21+i].matriz);
            }
        }
        let r = FaixasExtras::greymon(&a.obter(0).unwrap()).unwrap();
        assert_eq!(r.quadros, [21, 27, 51]);
        assert_eq!(r.poses.len(), 99*14);
        assert_eq!(r.atlas.len(), 7);
        assert_ne!(r.expressoes[21], r.expressoes[23]);
        assert_ne!(r.expressoes[48], r.expressoes[55]);
    }

    #[test]
    fn greymon_ciclos_gestos_e_oclusao_na_vila() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, q, treinador| {
            t.px.fill(0);
            t.z.fill(0.);
            if treinador {
                a.treinador_greymon(anim, q, 0.37, 640., 400., 3., &mut t);
            } else {
                a.greymon(anim, q, 0.37, 640., 400., 3., &mut t);
            }
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for (c, n) in [(0,20.),(2,20.),(4,18.)] {
            assert!(render(c, 3.5, false) == render(c, 3.5+n, false));
        }
        assert!(render(2, 0., false) != render(4, 0., false));
        assert!(render(1, 0., true) == render(1, 16., true));
        for (c, fim) in [(15,26.),(16,50.)] {
            assert!(render(c, 0., true) != render(c, 11., true));
            assert!(render(c, fim, true) == render(c, 100., true));
        }
        let repouso = render(0, 0., false);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(129, 0, 0., 0.37, 640., 400., 3., W, H, &mut t.px, &mut t.z);
        assert!(repouso == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.greymon(4, 1., 0.37, 640., 400., 3., &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_drimogemon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn drimogemon_edor_confere_pele_olhos_e_poses_com_o_gerador() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        assert!(QuadroEdor::ler(&a.obter(38).unwrap(), 29, 0.).is_none());
        let m = a.obter(158).unwrap();
        let pose = |c, q| QuadroEdor::ler(&m, c, q).unwrap();
        assert_eq!(pose(2, 49.).atc, (1, 21.));
        assert!(pose(2, 0.).matrizes.is_none());
        assert_eq!(pose(0, 29.).fechar, 0.945);
        assert_eq!(pose(0, 14.).fechar, 0.);
        assert_eq!(pose(28, 10.).fechar, 0.42);
        let olho = m.partes[0].base[20362].p;
        assert!(pose(28, 20.).piscar(20362, olho) != olho);
        assert_eq!(pose(29, 0.).piscar(20362, olho), olho);
        let v = &m.partes[0].base[8796];
        assert_eq!(v.flex, Some(7500));
        for (clipe, q, pos) in [
            (4, 6., [39.48564, 22.92641, -126.02917]),
            (28, 20., [54.70699, 10.43830, -121.70966]),
            (29, 34., [28.25299, 22.92641, -128.72040]),
        ] {
            let d = pose(clipe, q);
            let (p, n) = d.deformar(d.matrizes.as_ref().unwrap(), 7500, v);
            for k in 0..3 {
                assert!((p[k] - pos[k]).abs() < 0.001);
            }
            assert!((n.iter().map(|x| x*x).sum::<f32>() - 1.).abs() < 0.0001);
        }
        assert!(QuadroEdor::ler(&m, 4, f32::NAN).is_none());
    }

    #[test]
    fn drimogemon_edor_repete_as_cinco_faixas_e_respeita_oclusao() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.drimogemon(anim, q, -0.9741, 640., 400., 2.85, &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for (clipe, periodo) in [(0,20.), (2,28.), (4,24.), (28,40.), (29,64.)] {
            assert!(render(clipe, 3.5) == render(clipe, 3.5 + periodo));
        }
        assert!(render(28, 0.) != render(28, 20.));
        assert!(render(29, 4.) != render(29, 34.));
        let repouso = render(0, 0.);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(158, 0, 0., -0.9741, 640., 400., 2.85, W, H, &mut t.px, &mut t.z);
        assert!(repouso == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.drimogemon(29, 7., -0.9741, 640., 400., 2.85, &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_meramon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn meramon_emer_confere_quarenta_ciclos_e_expressoes() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        assert!(FaixasExtras::meramon(&a.obter(9).unwrap()).is_none());
        let m = a.obter(133).unwrap();
        let c = FaixasExtras::meramon(&m).unwrap();
        assert_eq!(c.quadros, [13, 41, 17]);
        assert_eq!(c.poses.len(), 71 * 15);
        assert!(c.atlas[0] == m.atlas[0]);
        assert_eq!(m.partes[1].base.len(), 6147);
        assert!(c.atlas[0] != c.atlas[1]);
        assert!(c.atlas[1] != c.atlas[2]);
        for (i, &e) in c.expressoes.iter().enumerate() {
            assert_eq!(e, match i {
                18..=24 => 2,
                13..=53 => 1,
                _ => 0,
            });
        }
        for (q, y) in [(0usize, 165.), (12, 98.), (20, 180.), (40, 165.)] {
            assert_eq!(c.poses[(13 + q) * 15].matriz[7], y);
        }
        for i in 0..17 {
            for (j, parte) in m.partes.iter().enumerate() {
                assert_eq!(c.poses[(54 + i) * 15 + j].matriz, parte.poses[i].matriz);
            }
        }
    }

    #[test]
    fn meramon_grito_nao_repete_e_corrida_respeita_oclusao() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.meramon(anim, q, -1.04, 640., 400., 2.85, &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        assert!(render(4, 3.5) == render(4, 15.5));
        assert!(render(0, 3.5) == render(0, 19.5));
        assert!(render(28, 12.) != render(28, 20.));
        assert!(render(28, 40.) == render(28, 100.));
        let repouso = render(0, 0.);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(133, 0, 0., -1.04, 640., 400., 2.85, W, H, &mut t.px, &mut t.z);
        assert!(repouso == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.meramon(4, 7., -1.04, 640., 400., 2.85, &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_angemon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn angemon_eang_desce_em_sessenta_ciclos_e_conserva_o_atlas() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        assert!(FaixasExtras::angemon(&a.obter(20).unwrap()).is_none());
        let m = a.obter(142).unwrap();
        let c = FaixasExtras::angemon(&m).unwrap();
        assert_eq!(c.quadros, [17, 61, 17]);
        assert_eq!(c.poses.len(), 95 * 24);
        assert!(c.atlas[0] == m.atlas[0]);
        assert!(c.expressoes.iter().all(|&e| e == 0));
        for (q, y) in [(0usize, 800.), (8, 840.), (24, 740.), (42, 340.), (60, 176.)] {
            assert_eq!(c.poses[(17 + q) * 24].matriz[7], y);
        }
        for i in 0..17 {
            for (j, parte) in m.partes.iter().enumerate() {
                assert_eq!(c.poses[(78 + i) * 24 + j].matriz, parte.poses[i].matriz);
            }
        }
    }

    #[test]
    fn angemon_pouso_nao_repete_e_corrida_respeita_oclusao() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.angemon(anim, q, -1.04, 640., 400., 2.85, &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for anim in [4, 0] {
            assert!(render(anim, 3.5) == render(anim, 19.5));
        }
        let ar = render(28, 0.);
        let chao = render(28, 60.);
        assert!(chao == render(28, 100.));
        let topo = |p: &[u32]| p.iter().position(|&v| v != 0).unwrap() / W;
        assert!(topo(&ar) + 150 < topo(&chao));
        let repouso = render(0, 0.);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(142, 0, 0., -1.04, 640., 400., 2.85, W, H, &mut t.px, &mut t.z);
        assert!(repouso == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.angemon(4, 7., -1.04, 640., 400., 2.85, &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_penguinmon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn penguinmon_usa_penm_da_enseada_e_preserva_pista() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        assert!(FaixasExtras::penguinmon(&a.obter(176).unwrap()).is_none());
        let m = a.obter(57).unwrap();
        let c = FaixasExtras::penguinmon(&m).unwrap();
        assert_eq!(c.quadros, [21, 21, 17]);
        assert_eq!(c.poses.len(), 59 * 18);
        assert!(c.atlas[0] == m.atlas[0]);
        assert!(c.expressoes.iter().all(|&x| x == 0));
        for i in 0..17 {
            for (j, parte) in m.partes.iter().enumerate() {
                assert_eq!(c.poses[(42 + i) * 18 + j].matriz, parte.poses[i].matriz);
            }
        }
        let pista = FaixasExtras::carregar(&m, false).unwrap();
        assert_eq!(pista.quadros, [17, 41, 11]);
    }

    #[test]
    fn penguinmon_ciclos_distintos_e_oclusao() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.penguinmon(anim, q, 0.65, 640., 440., 3., &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for (anim, ciclo) in [(4, 20.), (2, 20.), (0, 16.)] {
            assert!(render(anim, 2.5) == render(anim, 2.5 + ciclo));
        }
        assert!(render(4, 8.) != render(2, 8.));
        let repouso = render(0, 0.);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(57, 0, 0., 0.65, 640., 440., 3., W, H, &mut t.px, &mut t.z);
        assert!(repouso == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.penguinmon(4, 10., 0.65, 640., 440., 3., &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_patamon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn patamon_epat_confere_clipes_e_trocas_de_rosto() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let parceiro = a.obter(31).unwrap();
        assert!(FaixasExtras::patamon(&parceiro).is_none());
        assert!(RostosPatamon::carregar(&parceiro).is_none());
        let m = a.obter(151).unwrap();
        let c = FaixasExtras::patamon(&m).unwrap();
        assert_eq!(c.quadros, [15, 59, 17]);
        assert_eq!(c.poses.len(), 91 * 21);
        assert!(c.atlas.is_empty());
        assert!(c.poses.iter().all(|p| p.matriz.iter().all(|x| x.is_finite())));
        for i in 0..17 {
            for (j, parte) in m.partes.iter().enumerate() {
                assert_eq!(c.poses[(74 + i) * 21 + j].matriz, parte.poses[i].matriz);
            }
        }
        let r = RostosPatamon::carregar(&m).unwrap();
        assert_eq!((r.inicio, r.rosto(0.).len()), (7456, 4864));
        assert!(r.rosto(11.99) != r.rosto(12.));
        assert!(r.rosto(12.) == r.rosto(53.99));
        assert!(r.rosto(54.) == r.rosto(0.));
        assert!(r.rostos.iter().flatten().all(|(_, n)| {
            (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.001
        }));
    }

    #[test]
    fn patamon_corre_espera_termina_gesto_e_respeita_oclusao() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, quadro| {
            t.px.fill(0);
            t.z.fill(0.);
            a.patamon(anim, quadro, 0.25, 640., 450., 4., &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        assert!(render(4, 2.) != render(4, 7.));
        assert!(render(4, 1.5) == render(4, 15.5));
        assert!(render(0, 2.5) == render(0, 18.5));
        assert!(render(28, 0.) != render(28, 24.));
        assert!(render(28, 58.) == render(28, 80.));
        let parado = render(0, 0.);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(151, 0, 0., 0.25, 640., 450., 4., W, H, &mut t.px, &mut t.z);
        assert!(parado == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.patamon(28, 25., 0.25, 640., 450., 4., &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_bakemon {
    use super::*;
    use crate::tela::{Tela, H, W};

    #[test]
    fn ebak_tem_tres_faixas_e_quatro_expressoes() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        assert!(FaixasExtras::bakemon(&a.obter(37).unwrap()).is_none());
        let m = a.obter(157).unwrap();
        let c = FaixasExtras::bakemon(&m).unwrap();
        assert_eq!(c.quadros, [22, 46, 58]);
        assert_eq!(c.atlas.len(), 4);
        assert_eq!(c.expressoes.len(), 126);
        assert_eq!(c.poses.len(), 126 * 8);
        assert!(c.poses.iter().all(|p| p.matriz.iter().all(|x| x.is_finite())));
        let gesto = &c.expressoes[22 + 46..];
        assert_ne!(gesto[16], gesto[17]);
        assert_eq!(gesto[16], gesto[37]);
    }

    #[test]
    fn corrida_repete_gestos_terminam_e_parede_oculta() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut render = |anim, quadro| {
            t.px.fill(0);
            t.z.fill(0.);
            a.bakemon(anim, quadro, -0.88, 640., 450., 3.2, &mut t);
            assert!(t.px.iter().any(|&v| v != 0));
            t.px.clone()
        };
        for (anim, meio) in [(4, 5.), (29, 14.), (13, 23.)] {
            assert!(render(anim, 0.) != render(anim, meio));
        }
        assert!(render(4, 1.5) == render(4, 22.5));
        assert!(render(29, 45.) == render(29, 80.));
        assert!(render(13, 57.) == render(13, 80.));
        let parado = render(0, 0.);
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(157, 0, 0., -0.88, 640., 450., 3.2, W, H, &mut t.px, &mut t.z);
        assert!(parado == t.px);
        t.px.fill(0);
        t.z.fill(10_000.);
        a.bakemon(13, 23., -0.88, 640., 450., 3.2, &mut t);
        assert!(t.px.iter().all(|&v| v == 0));
    }
}

#[cfg(test)]
mod testes_eiga {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn ninjamon_gestos_do_encontro() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let c = FaixasExtras::ninjamon(&a.obter(175).unwrap(), &a.dir).unwrap();
        assert_eq!(c.quadros, [35,31,70]);
        assert_eq!(c.poses.len(), 136*13);
        assert_eq!([0,25,30,32].map(|i| c.expressoes[i]), [0,1,0,2]);
        assert!(FaixasExtras::ninjamon(&a.obter(58).unwrap(), &a.dir).is_none());
        let mut t = Tela::nova();
        let mut ver = |clipe, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(175, clipe, q, 0.23, 640., 410., 2.5, &mut t);
            assert!(t.px.iter().any(|&p| p != 0));
            t.px.clone()
        };
        for (c, fim) in [(28,34.),(47,30.),(48,28.),(49,40.)] {
            assert!(ver(c,0.) != ver(c,13.));
            assert!(ver(c,fim) == ver(c,fim + 4.));
        }
        assert!(ver(4,2.) == ver(4,16.));
        assert!(ver(47,12.) != ver(48,12.));
    }

    #[test]
    fn ninjamon_marcas_do_disco() {
        assert_eq!(avanco_corrida(175,14.), 500.);
        assert_eq!(avanco_corrida(175,1.), 36.);
        assert_eq!(som_ninjamon(0,15,19), Some(18));
        assert_eq!(som_ninjamon(175,4,17), Some(26));
        let marcas: Vec<_> = (0..70).filter(|&q| som_ninjamon(175,28,q).is_some()).collect();
        assert_eq!(marcas, [26,30]);
        assert_eq!(som_ninjamon(175,49,27), Some(113));
        assert_eq!(som_ninjamon(175,49,39), Some(26));
        assert_eq!(som_ninjamon(58,49,27), None);
    }
}

#[cfg(test)]
mod testes_eleo {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn leomon_salto_reacao_e_gestos_da_entrega() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let c = FaixasExtras::leomon(&a.obter(166).unwrap(), &a.dir).unwrap();
        assert_eq!(c.quadros, [45, 17, 34]);
        assert_eq!(c.poses.len(), 96 * 21);
        assert!(c.expressoes.iter().all(|&r| r == 0));
        assert!(FaixasExtras::leomon(&a.obter(48).unwrap(), &a.dir).is_none());
        let c = FaixasExtras::reacao(&a.obter(125).unwrap(), &a.dir).unwrap();
        assert_eq!(c.quadros, [0, 41, 0]);
        assert_eq!(c.atlas.len(), 3);
        let mut t = Tela::nova();
        let mut ver = |id, clipe, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(id, clipe, q, 0.45, 640., 410., 2.5, &mut t);
            assert!(t.px.iter().any(|&p| p != 0));
            t.px.clone()
        };
        for (c, fim) in [(28, 44.), (22, 16.), (24, 8.), (25, 8.)] {
            assert!(ver(166, c, 0.) != ver(166, c, 7.));
            assert!(ver(166, c, fim) == ver(166, c, fim + 40.));
        }
        assert!(ver(166, 24, 8.) != ver(166, 25, 8.));
        assert!(ver(125, 40, 0.) != ver(125, 40, 17.));
        for (id, periodo) in [(151, 14.), (125, 16.), (166, 16.)] {
            assert!(ver(id, 4, 2.) == ver(id, 4, periodo + 2.));
        }
    }

    #[test]
    fn leomon_posicoes_e_sons_na_savana() {
        assert_eq!(raiz_leomon(166, 28, 4.), (-30., -110.));
        assert_eq!(raiz_leomon(166, 28, 19.5), (0., 2770.));
        assert_eq!(raiz_leomon(166, 28, 20.), (0., 2740.));
        assert_eq!(raiz_leomon(125, 40, 20.), (0., -330.));
        assert_eq!(raiz_leomon(125, 40, 108.), (0., -300.));
        assert_eq!(raiz_leomon(48, 28, 20.), (0., 0.));
        assert_eq!(raiz_leomon(166, 28, f32::NAN), (0., 0.));
        assert_eq!(avanco_corrida(166, 20.), 970.);
        for (id, clipe, q, slot) in [
            (0, 2, 23, 18), (0, 3, 8, 18), (0, 16, 32, 18),
            (166, 28, 7, 10), (125, 40, 9, 35), (151, 4, 26, 8),
            (125, 4, 19, 10), (166, 4, 26, 10),
        ] {
            assert_eq!(som_leomon(id, clipe, q), Some(slot));
        }
        let toque: Vec<_> = (0..=20).filter(|&q| som_leomon(166, 28, q).is_some()).collect();
        assert_eq!(toque, [7]);
    }
}

// Faixas reservadas 210 e 211. EMON tem o zíper para trás em #31.
// Ao girar (#28), a cena já projeta os deslocamentos da raiz no mapa.
fn quadro_brinquedos(id: u32, anim: u8, q: f32) -> (u8, f32) {
    const C: &[u8;834] = include_bytes!("../recursos/dados/ciclos-brinquedos.dat");
    let i=usize::from(matches!(anim, 13 | 30 | 31));
    let d=&C[6 * id.min(138) as usize+3*i..];
    let q=q.max(0.);
    let (a,b)=(d[0] as f32,d[1] as f32);
    let u=if b>a && q>=b {a+(q-a).rem_euclid(b-a)} else {q};
    (210 + i as u8, u.min(d[2].saturating_sub(1) as f32))
}

pub(crate) fn sons_brinquedos(id: u32, anim: u8, q: u32) -> impl Iterator<Item=u8> {
    const E: &[u8;936] = include_bytes!("../recursos/som/sons-brinquedos.dat");
    let quadro=match anim {
        2 => {
            const PASSOS:&[u8;36140]=include_bytes!("../recursos/dados/passos-brinquedos.dat");
            q % u32::from(PASSOS[id.min(138) as usize*260+1]).max(1)
        }
        0 if id==70 => q%16,
        29 if id==123 => q%40,
        _=>q,
    };
    E.chunks_exact(4).filter_map(move |e| {
        (id == e[0] as u32 && anim == e[1] && quadro == e[2] as u32).then_some(e[3])
    })
}

#[cfg(test)]
mod testes_brinquedos {
    use super::*;
    #[test]
    fn brinquedos_fantasia_recusa_e_coral() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        let mut t=crate::tela::Tela::nova();
        for (id,anim) in [(138,28),(138,31),(3,25),(3,13),(42,25),(42,13),(122,29),(122,30),(123,29)] {
            let m=a.obter(id).unwrap();
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(id,anim,7.,0.45,640.,450.,4.,&mut t);
            let f=m.brinquedos.get().unwrap().as_ref().unwrap();
            let (s,q)=quadro_brinquedos(id,anim,7.);
            assert!(f.quadros[(s-210) as usize]>q as usize);
            assert!(t.px.iter().filter(|&&c| c!=0).count()>90, "{id}/{anim}");
        }
        assert_eq!(quadro_brinquedos(138,28,45.),(210,24.));
        assert_eq!(quadro_brinquedos(123,29,40.),(210,0.));
        assert_eq!(sons_brinquedos(138,28,12).next(),Some(7));
        assert_eq!(sons_brinquedos(123,29,48).next(),Some(230));
        assert_eq!(sons_brinquedos(11,2,26).next(),Some(40));
    }
}

include!("atores_cuidados.rs");

#[test]
fn ginasio_banco_de_clipes_e_impactos() {
    let pasta=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let a=Atores::carregar(&pasta);
    let tempos=include_bytes!("../recursos/dados/ciclos-ginasio.dat");
    for id in (0..=65).filter(|&i| i!=62) {
        let m=a.obter(id).unwrap();
        let extra=FaixasExtras::suplemento(&m,&a.dir,"dados/poses-ginasio.dat",b"GIN1").unwrap();
        let f=&tempos[11*id as usize..];
        assert_eq!(extra.quadros,[f[4] as usize,f[7] as usize,f[10] as usize]);
        if id!=0 {assert!(f[1]<f[10])}
    }
}

// DOOA_REL. No canal final, os quatro recém-nascidos têm #28 depois de #33.
pub(crate) const CICLOS_BERCO: &[u8; 396] = include_bytes!("../recursos/dados/ciclos-berco.dat");
pub(crate) fn quadro_berco(id: u32, anim: u8, q: f32) -> (u8, f32) {
    let d = &CICLOS_BERCO[6 * id.min(65) as usize..];
    let q = q.max(0.);
    if anim == 12 {
        return (221, q.min(d[4].saturating_sub(1) as f32));
    }
    if anim == 28 {
        return (222, f32::from(d[5]) + q);
    }
    let i = if anim == 33 { 2 } else { 0 };
    let ini = f32::from(d[i]);
    let fim = f32::from(d[i+1]);
    let u = if q < fim || fim <= ini { q } else { ini + (q-ini).rem_euclid(fim-ini) };
    (220 + i as u8, u)
}

pub(crate) fn eventos_berco(id: u32, anim: u8, q: u32) -> impl Iterator<Item=u8> {
    const E: &[u8; 640] = include_bytes!("../recursos/som/sons-berco.dat");
    E.chunks_exact(4).filter_map(move |e| {
        (id == e[0] as u32 && anim == e[1] && q == e[2] as u32).then_some(e[3])
    })
}

#[cfg(test)]
mod testes_berco {
    use super::*;
    #[test]
    fn berco_poses_de_saida_e_dos_quatro_nascimentos() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        let mut t=crate::tela::Tela::nova();
        for id in [1, 5, 15, 29, 42, 43] {
            let m=a.obter(id).unwrap();
            let k=6*id as usize;
            let d=&CICLOS_BERCO[k..];
            for (slot,anim) in [(0,1), (1,12), (2,33), (2,28)] {
                if anim==28 && d[5]==0 { continue; }
                t.px.fill(0);
                t.z.fill(0.);
                a.canion(id,anim,11.,0.45,640.,450.,4.,&mut t);
                let f=m.berco.get().unwrap().as_ref().unwrap();
                assert!(f.quadros[slot]>quadro_berco(id,anim,11.).1 as usize);
                assert!(t.px.iter().filter(|&&c| c!=0).count()>90, "{id}/{anim}");
            }
        }
        assert_eq!(quadro_berco(1,33,29.),(222,0.));
        assert_eq!(quadro_berco(1,28,0.),(222,30.));
        assert_eq!(eventos_berco(15,28,44).collect::<Vec<_>>(),vec![36]);
        assert_eq!(eventos_berco(5,12,30).collect::<Vec<_>>(),vec![219]);
    }
}

#[cfg(test)]
mod testes_emgd {
    use super::*;

    #[test]
    fn megadramon_auxiliares_da_subida(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        let ver=|id,anim,q| {
            let mut t=crate::tela::Tela::nova();
            a.canion(id,anim,q,-1.,640.,440.,3.,&mut t);
            assert!(t.px.iter().filter(|&&p|p!=0).count()>160);
            t.px
        };
        assert!(ver(0,17,0.)!=ver(0,17,14.));
        assert!(ver(130,28,5.)==ver(130,28,45.));
        assert!(ver(131,30,3.)==ver(131,30,27.));
        assert!(ver(131,29,2.)!=ver(131,29,20.));
        assert!(ver(138,30,1.)==ver(138,30,14.));
    }

    #[test]
    fn desfecho_conserva_as_faixas_da_subida_e_os_gestos_do_roteiro(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        let ver=|id,anim,q| {
            let mut t=crate::tela::Tela::nova();
            if id==0 {a.treinador_canion(anim,q,-1.,640.,440.,3.,&mut t);}
            else {a.canion(id,anim,q,-1.,640.,440.,3.,&mut t);}
            assert!(t.px.iter().filter(|&&p|p!=0).count()>160);
            t.px
        };
        let antes=ver(0,17,10.);
        for (id,anim,fim) in [(115,28,32.),(115,43,48.),(116,29,50.),(117,32,67.),(0,11,24.)]{
            assert!(ver(id,anim,1.)!=ver(id,anim,fim*0.5),"{id} #{anim} imóvel");
            assert!(ver(id,anim,fim)==ver(id,anim,fim+14.));
        }
        assert!(ver(116,28,29.)==ver(116,28,69.));
        assert!(ver(174,28,23.)==ver(174,28,73.));
        assert!(ver(0,17,10.)==antes);
        assert_eq!(sons_corrida(174,40),[(5,10),(15,10),(25,10),(35,10)]);
        assert_eq!(avanco_corrida(174,60.),2316.);
    }

    #[test]
    fn megadramon_assinaturas_e_pose_por_tecnica(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        for &(id,golpe,ref g) in TECNICAS_MONTE {
            assert_eq!(golpe_monte(id,golpe).unwrap().clipe,g.clipe);
            let m=a.obter(id).unwrap();
            let f=FaixasExtras::monte(&m,&a.dir).unwrap();
            assert!(g.quadro(999.)<f.quadros[g.canal as usize] as f32);
            assert!(g.sons.iter().all(|(q,_)|*q<=g.ultimo));
            let ver=|q| {
                let mut t=crate::tela::Tela::nova();
                a.desenhar(id,g.clipe,q,-1.05,640.,440.,2.8,1280,720,&mut t.px,&mut t.z);
                assert!(t.px.iter().filter(|&&p|p!=0).count()>250);
                t.px
            };
            assert!(ver(0.)!=ver(0.44));
            assert!(ver(0.8)==ver(1.5));
        }
    }

    #[test]
    fn megadramon_reutiliza_corrida_do_campo(){
        assert_eq!(sons_corrida(172,65),[(2,62),(22,62),(42,62),(62,62)]);
        assert_eq!(avanco_corrida(172,60.),3000.);
        assert!(avanco_corrida(172,64.)<3217. && avanco_corrida(172,65.)>3217.);
    }
}

#[cfg(test)]
mod testes_mansao {
    use super::*;
    #[test]
    fn skullgreymon_quatro_tecnicas_por_guardiao_sem_fundir_faixas(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        for &(id,golpe,ref g) in GUARDIOES {
            assert_eq!(golpe_guardiao(id,golpe).unwrap().clipe,g.clipe);
            let m=a.obter(id).unwrap();
            let f=FaixasExtras::mansao(&m,&a.dir).unwrap();
            assert!(g.quadro(99.) < f.quadros[g.canal as usize] as f32);
            assert!(g.sons.iter().all(|(q,_)|*q<=g.ultimo));
            let mut t=crate::tela::Tela::nova();
            a.desenhar(id,g.clipe,0.4,0.9,640.,440.,3.,1280,720,&mut t.px,&mut t.z);
            assert!(t.px.iter().any(|&p|p!=0));
        }
    }
    #[test]
    fn skullgreymon_ergue_se_da_pilha_de_ossos_e_liberta_a_cela(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        for id in [148,90,177,157,6,0] {
            let m=a.obter(id).unwrap();
            assert!(FaixasExtras::mansao(&m,&a.dir).is_some());
        }
        let ver=|id,anim,q| {
            let mut t=crate::tela::Tela::nova();
            a.canion(id,anim,q,-1.1,640.,430.,3.2,&mut t);
            assert!(t.px.iter().filter(|&&p|p!=0).count()>250);
            t.px
        };
        assert!(ver(148,28,1.)!=ver(148,29,43.));
        assert!(ver(148,29,70.)==ver(148,29,120.));
        assert!(ver(177,29,21.)==ver(177,29,51.));
        assert!(ver(177,28,1.)!=ver(177,30,32.));
        assert!(ver(157,28,1.)!=ver(157,0,10.));
        assert!(ver(0,12,4.)!=ver(0,12,14.));
        assert!(ver(6,28,5.)==ver(6,28,45.));
    }
}

#[cfg(test)]
mod testes_eyuk {
    use super::*;

    #[test]
    fn frigimon_reage_ao_convite_e_sai() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let m = a.obter(145).unwrap();
        let f = FaixasExtras::frigimon(&m, &a.dir).unwrap();
        assert_eq!(f.quadros, [41, 0, 0]);
        assert_eq!(f.atlas.len(), 4);
        let ver = |id, anim, q| {
            let mut t = crate::tela::Tela::nova();
            a.canion(id, anim, q, 0.6, 640., 460., 3.9, &mut t);
            assert!(t.px.iter().filter(|&&v| v != 0).count() > 250);
            t.px
        };
        assert!(ver(145, 11, 4.) != ver(145, 11, 20.));
        assert!(ver(145, 11, 40.) == ver(145, 11, 110.));
        assert!(ver(145, 0, 1.) != ver(145, 4, 6.));
        assert_eq!(avanco_corrida(145, 20.), 900.);
        assert_eq!(sons_corrida(145, 20), [(3, 16), (13, 16)]);
        // O parceiro usa o gesto de fraqueza da Fatorial e a queda do Cânion.
        for id in [1, 2, 3, 5, 8, 9, 15, 16, 19, 21, 29, 30, 32, 43, 44, 47, 51] {
            assert!(ver(id, 23, 13.) != ver(id, 43, 20.));
        }
    }
}

#[cfg(test)]
mod testes_emoj {
    use super::*;

    #[test]
    fn mojyamon_gestos_de_cada_etapa_e_corrida() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let m = a.obter(170).unwrap();
        let f = FaixasExtras::mojyamon(&m, &a.dir).unwrap();
        assert_eq!(f.quadros, [43, 45, 61]);
        assert_eq!(f.atlas.len(), 2);
        assert!(FaixasExtras::mojyamon(&a.obter(52).unwrap(), &a.dir).is_none());
        let ver = |anim, q| {
            let mut t = crate::tela::Tela::nova();
            a.canion(170, anim, q, -0.6, 640., 460., 3.9, &mut t);
            assert!(t.px.iter().filter(|&&v| v != 0).count() > 500);
            t.px
        };
        for (c, de, ate) in [(29, 0., 42.), (30, 5., 39.), (31, 4., 54.)] {
            assert!(ver(c, de) == ver(c, ate));
            assert!(ver(c, de + 2.25) == ver(c, ate + 2.25));
            assert!(ver(c, de + 3.) != ver(c, de + 11.));
        }
        assert!(ver(29, 15.) != ver(30, 15.));
        assert!(ver(30, 15.) != ver(31, 15.));
        assert!(ver(4, 9.) != ver(0, 9.));
        assert_eq!(avanco_corrida(170, 10.), 380.);
        assert_eq!(avanco_corrida(170, 20.), 860.);
    }
}

#[cfg(test)]
mod testes_raros {
    use super::*;
    #[test]
    fn raros_gestos_ataques_e_corridas(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a=Atores::carregar(&dir);
        let ver=|id,c,q|{
            let mut t=crate::tela::Tela::nova();
            a.canion(id,c,q,-1.2,640.,460.,3.9,&mut t);
            assert!(t.px.iter().filter(|&&v|v!=0).count()>250);
            t.px
        };
        for id in [173,137,149] {
            let m=a.obter(id).unwrap();
            let d=FaixasExtras::raro(&m,&a.dir).unwrap();
            for (_,tecnica,g) in RAROS.iter().filter(|x|x.0==id) {
                assert_eq!(golpe_raro(id,*tecnica).unwrap().clipe,g.clipe);
                let meio=g.ultimo as f32/2.;
                assert!((g.inicio as usize+g.ultimo as usize)<d.quadros[g.canal as usize]);
                let mut t=crate::tela::Tela::nova();
                a.desenhar(id,g.clipe,0.4,-1.2,640.,460.,3.9,crate::tela::W,crate::tela::H,&mut t.px,&mut t.z);
                assert!(t.px==ver(id,g.clipe,meio));
                assert!(ver(id,g.clipe,g.ultimo as f32)==ver(id,g.clipe,140.));
            }
            assert!(ver(id,0,3.)!=ver(id,4,8.));
        }
        assert!(ver(137,28,5.)!=ver(137,29,23.));
        assert_eq!(avanco_corrida(173,10.),440.);
        assert_eq!(avanco_corrida(137,10.),323.);
        assert_eq!(avanco_corrida(149,20.),696.);
    }
}

#[cfg(test)]
mod testes_eveg {
    use super::*;

    #[test]
    fn vegiemon_salto_e_corrida() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let m = a.obter(147).unwrap();
        let f = FaixasExtras::vegiemon(&m, &a.dir).unwrap();
        assert_eq!(f.quadros,[25,0,0]);
        assert!(FaixasExtras::vegiemon(&a.obter(25).unwrap(), &a.dir).is_none());
        let ver = |c, q| {
            let mut t = crate::tela::Tela::nova();
            a.canion(147,c,q,1.34,640.,410.,3.0,&mut t);
            assert!(t.px.iter().filter(|&&v|v!=0).count()>500);
            t.px
        };
        assert!(ver(28,3.)!=ver(28,12.));
        assert!(ver(28,24.)==ver(28,84.));
        assert_eq!(avanco_corrida(147,10.),550.);
        assert_eq!(sons_corrida(147,10),vec![(3,8)]);
        assert!(ver(4,5.)==ver(4,21.));
        assert!(ver(4,3.)!=ver(4,9.));
    }
}

#[cfg(test)]
mod testes_egar {
    use super::*;

    #[test]
    fn garurumon_frzl08_quatro_tecnicas_e_corrida() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let m = a.obter(144).unwrap();
        let f = FaixasExtras::garurumon(&m, &a.dir).unwrap();
        assert_eq!(f.quadros,[55,45,78]);
        assert_eq!([0,14,16,41,44].map(|q|f.expressoes[q]),[0,1,2,1,0]);
        assert_eq!([0,17,20,41,44].map(|q|f.expressoes[129+q]),[0,1,2,1,0]);
        assert!(FaixasExtras::garurumon(&a.obter(3).unwrap(), &a.dir).is_none());
        let ver = |c, q| {
            let mut t = crate::tela::Tela::nova();
            a.canion(144,c,q,-1.33,640.,410.,2.55,&mut t);
            assert!(t.px.iter().filter(|&&v|v!=0).count()>500);
            t.px
        };
        let mut anterior = ver(0,2.);
        for id in [42,16,17,64] {
            let (c,fim,_) = golpe_garurumon(id).unwrap();
            let mut t = crate::tela::Tela::nova();
            a.desenhar(144,c,0.4,-1.33,640.,410.,2.55,crate::tela::W,crate::tela::H,&mut t.px,&mut t.z);
            assert!(t.px==ver(c,fim as f32/2.));
            assert!(t.px!=anterior);
            assert!(ver(c,fim as f32)==ver(c,90.));
            anterior=t.px;
        }
        assert_eq!(avanco_corrida(144,10.),388.);
        assert_eq!(sons_corrida(144,10),vec![(5,26),(6,26)]);
        assert!(ver(4,5.)==ver(4,19.));
        assert!(ver(4,3.)!=ver(4,9.));
    }
}

#[cfg(test)]
mod testes_emno {
    use super::*;

    #[test]
    fn monochromon_loja_depois_do_turno() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let m = a.obter(165).unwrap();
        let f = FaixasExtras::monochromon(&m, &a.dir).unwrap();
        assert_eq!(f.quadros,[41,0,0]);
        assert_eq!(&f.expressoes[36..], &[0,1,1,1,1]);
        assert!(FaixasExtras::monochromon(&a.obter(3).unwrap(), &a.dir).is_none());
        let ver = |c, q| {
            let mut t = crate::tela::Tela::nova();
            a.canion(165,c,q,0.66,640.,410.,2.5,&mut t);
            assert!(t.px.iter().filter(|&&v|v!=0).count()>500);
            t.px
        };
        assert!(ver(28,5.) == ver(28,45.));
        assert!(ver(28,7.) != ver(28,26.));
        assert!(ver(28,38.) != ver(28,34.));
        assert!(ver(2,3.) == ver(2,27.));
    }
}

#[cfg(test)]
mod testes_eved {
    use super::*;

    #[test]
    fn vademon_banco_do_monte_e_gestos() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let a = Atores::carregar(&dir);
        let m = a.obter(150).unwrap();
        assert_eq!(FaixasExtras::vademon(&m, &a.dir).unwrap().quadros, [33,21,0]);
        assert!(FaixasExtras::vademon(&a.obter(3).unwrap(), &a.dir).is_none());
        let ver = |c, q| {
            let mut t = crate::tela::Tela::nova();
            a.canion(150,c,q,0.44,640.,410.,2.5,&mut t);
            assert!(t.px.iter().filter(|&&v|v!=0).count()>500);
            t.px
        };
        assert!(ver(28,8.) == ver(28,24.));
        assert!(ver(28,9.5) == ver(28,41.5));
        assert!(ver(28,3.) != ver(28,9.));
        assert!(ver(22,7.) != ver(22,1.));
        assert!(ver(22,20.) == ver(22,42.));
        assert!(ver(22,7.) != ver(28,7.));
        assert!(ver(4,3.) == ver(4,21.));
        assert_eq!(avanco_corrida(150,20.),944.);
    }
}

#[cfg(test)]
mod testes_eete {
    use super::*;

    #[test]
    fn etemon_raizes_e_sons() {
        assert_eq!(raiz_etemon(162, 5.), (0.,-305.5));
        assert_eq!(raiz_etemon(162, 8.), (0.,-550.));
        assert_eq!(raiz_etemon(162, 12.), (0.,-371.));
        assert_eq!(raiz_etemon(5, 30.), (0.,380.));
        assert_eq!(avanco_corrida(162, 20.), 960.);
        let sons = |id,a,q| sons_etemon(id,a,q).collect::<Vec<_>>();
        assert_eq!(sons(162,29,8),[152]);
        assert_eq!(sons(162,4,17),[26]);
        assert_eq!(sons(0,15,14),[18]);
        assert_eq!(sons(5,40,14),[35]);
        assert_eq!(sons(3,40,10),[7]);
        assert!(sons(42,29,8).is_empty());
    }

    #[test]
    fn etemon_poses_do_encontro_e_da_batalha() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let m = a.obter(162).unwrap();
        let n = FaixasExtras::etemon(&m, &a.dir).unwrap();
        assert_eq!(n.poses.len(), 263*19);
        assert!(FaixasExtras::etemon(&a.obter(42).unwrap(), &a.dir).is_none());
        let mut t = crate::tela::Tela::nova();
        let mut ver = |id,c,q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(id,c,q,0.6,640.,410.,2.7,&mut t);
            assert!(t.px.iter().any(|&x|x!=0));
            t.px.clone()
        };
        for (c,fim) in [(29,28.),(7,40.),(47,80.),(48,40.),(50,70.)] {
            assert!(ver(162,c,0.) != ver(162,c,8.));
            assert!(ver(162,c,fim) == ver(162,c,fim+7.));
        }
        assert!(ver(162,4,1.) == ver(162,4,13.));
        assert!(ver(3,40,10.) != ver(3,0,10.));
        assert!(ver(5,40,12.) != ver(5,0,12.));
    }
}
#[cfg(test)]
mod testes_ecoc {
    use super::*;
    use crate::tela::Tela;

    #[test]
    fn kokatorimon_reacao_de_cada_parceiro() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        for id in (1..=61).chain(63..=65) {
            let m = a.obter(id).unwrap();
            let c = FaixasExtras::kokatorimon(&m, &a.dir).unwrap();
            assert_eq!(c.poses.len(), c.quadros[0] * m.partes.len());
            assert_eq!(&c.quadros[1..], &[0, 0]);
            if id == 3 {
                assert_eq!(c.quadros[0], 51);
                assert_eq!([0,6,8,20].map(|i| c.expressoes[i]), [0,1,0,1]);
            }
        }
        let m = a.obter(168).unwrap();
        let c = FaixasExtras::kokatorimon(&m, &a.dir).unwrap();
        assert_eq!(c.quadros, [49,27,71]);
        assert_eq!(c.poses.len(), 147 * 19);
        assert_eq!(c.atlas.len(), 3);
        assert!(FaixasExtras::kokatorimon(&a.obter(175).unwrap(), &a.dir).is_none());
    }

    #[test]
    fn kokatorimon_campo_e_batalha() {
        let a = Atores::carregar(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos"));
        let mut t = Tela::nova();
        let mut ver = |id, clipe, q| {
            t.px.fill(0);
            t.z.fill(0.);
            a.canion(id, clipe, q, 0.34, 640., 410., 2.5, &mut t);
            assert!(t.px.iter().any(|&p| p != 0));
            t.px.clone()
        };
        for (id,c,fim) in [(3,11,50.),(5,11,42.),(168,47,48.),(168,48,26.),(168,50,70.)] {
            assert!(ver(id,c,0.) != ver(id,c,9.));
            assert!(ver(id,c,fim) == ver(id,c,fim + 50.));
        }
        assert!(ver(168,4,1.) == ver(168,4,17.));
        assert!(ver(168,46,8.) != ver(168,47,8.));
        assert!(ver(3,4,3.) != ver(3,11,3.));
    }

    #[test]
    fn kokatorimon_passada_e_marcas() {
        assert_eq!(avanco_corrida(168, 10.), 480.);
        let sons = |id, a, q| sons_kokatorimon(id,a,q).collect::<Vec<_>>();
        assert_eq!(sons(168,4,0), [10]);
        assert_eq!(sons(168,4,24), [10]);
        assert_eq!(sons(3,11,23), [129]);
        assert_eq!(sons(5,11,16), [119]);
        assert_eq!(sons(55,11,25), [9,42]);
        assert!(sons(20,11,15).is_empty());
        assert_eq!(sons(168,50,20), [144]);
        assert!(sons(50,50,20).is_empty());
        assert!(sons(168,50,91).is_empty());
    }
}

#[path = "estatua_kokatorimon.rs"]
mod monumento;
pub use monumento::estatua_kokatorimon;

// A composição de 48 × 72 serve de régua para os testes da escultura.
// O jogo usa só as seis paletas, sem consultar os pixels da TFS.
#[cfg(test)]
fn estatua_kokatorimon_referencia(
    t: &mut crate::tela::Tela, x: f32, y: f32, zoom: f32, variante: usize, hora: u32,
) {
    use crate::tela::{lerp, H, W};
    const ARTE: &[u8; 6532] = include_bytes!("../recursos/dados/estatua-kokatorimon.dat");
    if !x.is_finite() || !y.is_finite() || !zoom.is_finite() || zoom <= 0.
        || x > W as f32 + 3. * zoom || x + 56. * zoom < 0.
        || y > H as f32 || y + 78. * zoom < 0.
    {
        return;
    }
    let hora = hora % 24;
    let tom = match hora {
        6..=15 => 0,
        16..=18 => 1,
        _ => 2,
    };
    let base = if (176..=179).contains(&variante) { 3 } else { 0 };
    let paleta = |n: usize, i: usize| {
        let k = 4 + (n * 256 + i) * 2;
        let b = u16::from_le_bytes([ARTE[k], ARTE[k+1]]) as u32;
        let canal = |s: u32| (((b >> s) & 31) * 255 + 15) / 31;
        (canal(0) << 16) | (canal(5) << 8) | canal(10)
    };
    let cores: [u32; 256] = std::array::from_fn(|i| {
        let c = paleta(base + tom, i);
        // O passeio também aplica um filtro azul global depois dos atores.
        if tom == 2 { lerp(c, paleta(base, i), 85) } else { c }
    });
    let (cx,cy) = (x + 24. * zoom, y + 68. * zoom);
    t.sombra(cx + 4. * zoom, cy, 22. * zoom, if tom == 2 { 48. } else { 81. });
    t.sombra(cx, cy, 13. * zoom, 102.);
    let pixel = |u: i32, v: i32| {
        if !(0..48).contains(&u) || !(0..72).contains(&v) {
            return 255;
        }
        ARTE[3076 + (v * 48 + u) as usize]
    };
    let fracao = |u: f32| {
        let a = u - u.floor();
        ((3. - 2. * a) * a * a * 256.).round() as u32
    };
    for j in (y - zoom).max(0.) as usize..((y + 73. * zoom).ceil() as usize).min(H) {
        let v = (j as f32 + 0.5 - y) / zoom - 0.5;
        let b = v.floor() as i32;
        let fy = fracao(v);
        // O chão projeta altura h em 0,8 h. O relevo do pedestal evita
        // falhas no limite de 5 unidades usado na rasterização dos atores.
        let z = ((68. - v) / 0.8).max(5.1);
        for i in (x - zoom).max(0.) as usize..((x + 49. * zoom).ceil() as usize).min(W) {
            let k = j * W + i;
            if t.z[k] > z { continue; }
            let u = (i as f32 + 0.5 - x) / zoom - 0.5;
            let a = u.floor() as i32;
            let fx = fracao(u);
            let mut alpha = 0;
            let mut cor = [0u32; 3];
            // Mistura pré-multiplicada para conservar os recortes da crista.
            for (du,dv,peso) in [(0,0,(256-fx)*(256-fy)),(1,0,fx*(256-fy)),
                                 (0,1,(256-fx)*fy),(1,1,fx*fy)] {
                let indice = pixel(a + du,b + dv);
                if indice == 255 { continue; }
                let c = cores[indice as usize];
                alpha += peso;
                for (canal,s) in cor.iter_mut().zip([16u32,8,0]) {
                    *canal += ((c >> s) & 255) * peso;
                }
            }
            if alpha == 0 { continue; }
            let fundo = t.px[k];
            let canal = |c: u32, s: u32| (c + ((fundo >> s) & 255) * (65536-alpha) + 32768) >> 16;
            t.px[k] = (canal(cor[0],16) << 16) | (canal(cor[1],8) << 8) | canal(cor[2],0);
            if alpha >= 32768 { t.z[k] = z; }
        }
    }
}

#[test]
fn kokatorimon_estatua_paletas_sombra_e_oclusao() {
    let mut t = crate::tela::Tela::nova();
    let mut ver = |x, y, zoom, variante, hora, h| {
        t.px.fill(0x78b15c);
        t.z.fill(h);
        estatua_kokatorimon_referencia(&mut t, x, y, zoom, variante, hora);
        (t.px.clone(), t.z.iter().filter(|&&p| p > h).count())
    };
    let (dia,n) = ver(144.,376.,1.,168,9,0.);
    assert_eq!(n,1175);
    assert!(dia.iter().filter(|&&p| p != 0x78b15c).count() > n);
    assert!(dia == ver(144.,376.,1.,179,12,0.).0);
    assert!(dia != ver(144.,376.,1.,168,20,0.).0);
    assert!(ver(144.,376.,1.,168,20,0.).0 != ver(144.,376.,1.,179,20,0.).0);
    assert!(ver(144.,376.,1.,168,9,100.).0.iter().all(|&p| p == 0x78b15c));
    assert_eq!(ver(-2048.,-1200.,3.,168,2,0.).1,0);
    assert!(ver(-20.,-40.,2.,168,17,0.).1 > 0);
}

#[cfg(test)]
#[test]
fn waru_quatro_ataques(){
    let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let a=Atores::carregar(&dir);
    let m=a.obter(70).unwrap();
    let mut t=crate::tela::Tela::nova();
    let mut marcas=std::collections::HashSet::new();
    for clipe in 46..=49 {
        t.px.fill(0);
        t.z.fill(0.);
        a.desenhar(70,clipe,0.39,1.,640.,450.,4.,1280,720,&mut t.px,&mut t.z);
        assert!(t.px.iter().filter(|&&n|n!=0).count()>500);
        marcas.insert(t.px.iter().map(|&n|u64::from(n)).sum::<u64>());
    }
    let f=m.brinquedos.get().unwrap().as_ref().unwrap();
    assert_eq!(f.quadros,[21,35,96]);
    assert_eq!(marcas.len(),4);
}

#[test]
fn berco_quatro_bebes_nao_cortam_o_topo_do_salto(){
    use crate::tela::{Tela,W};
    let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let a=Atores::carregar(&dir);
    let mut t=Tela::nova();
    for id in [1,15,29,43] {
        let (w,h)=a.medidas(id);
        let unidade=h.max(w*0.49).max(1.)*0.145*crate::portes::fator(id);
        for (anim,frame) in [(28,34.),(28,40.),(28,44.),(28,56.),(11,0.),(11,6.),(11,10.),(11,12.),(11,15.),(11,18.),(11,22.),(11,32.),(11,42.)] {
            t.px.fill(0);
            t.z.fill(0.);
            a.eclosao(id,anim,frame,227./unidade,&mut t);
            let topo=t.px.iter().position(|&c|c!=0).expect("bebê fora do quadro")/W;
            assert!((28..540).contains(&topo),"{id} clipe {anim} quadro {frame} topo {topo}");
        }
    }
}

#[cfg(test)]
mod testes_visor_alto {
    use super::*;
    #[test]
    fn visor_alto_independente_da_partida() {
        let dir=Path::new("recursos");
        let a=Atores::carregar(dir);
        assert!(std::ptr::eq(a.para_visor(0),&a));
        assert!(std::ptr::eq(a.para_visor(65530),&a));
        let ids=fs::read_to_string(dir.join("atores/lista.txt")).unwrap();
        let mut n=0;
        let mut total=[0usize;2];
        for id in ids.lines().map(|s|s.split('|').next().unwrap().parse::<u32>().unwrap()).filter(|&id|id!=0) {
            let campo=a.obter(id).unwrap();
            let visor=a.para_visor(id);
            assert!(!std::ptr::eq(&a,visor),"sem malha de alta {id}");
            let hd=visor.obter(id).unwrap();
            let mut comum = hd.quadros;
            let mut expressoes = hd.expressoes.clone();
            let inicio = hd.inicio_repouso();
            if inicio != 0 {
                expressoes.drain(inicio..comum[0]);
                comum[0] = inicio;
            }
            assert_eq!(campo.quadros,comum,"poses {id}");
            assert_eq!(campo.expressoes,expressoes,"expressões {id}");
            assert_eq!(campo.atlas,hd.atlas,"texturas {id}");
            assert!(Arc::ptr_eq(&campo,&a.obter(id).unwrap()));
            for (i,m) in [&campo,&hd].iter().enumerate(){
                total[i]+=m.partes.iter().map(|p|p.indices.len()/3).sum::<usize>();
            }
            n+=1;
        }
        assert_eq!(n,175);
        assert!(total[1]>total[0]);
        assert!(a.visor.as_ref().unwrap().cache.lock().unwrap().len()<=8);
        println!("Catálogo {n} modelos, triângulos no campo {} e visor {}",total[0],total[1]);
    }

    #[test]
    fn visor_sem_pacote_e_arquivo_invalido() {
        let p=std::env::temp_dir().join(format!("visor-fallback-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let a=Atores::carregar(&p);
        assert!(std::ptr::eq(a.para_visor(3),&a));
        let pasta=p.join("visor");
        fs::create_dir_all(&pasta).unwrap();
        let f=pasta.join("3.atc");
        fs::write(&f,b"ATC1").unwrap();
        let a=Atores::carregar(&p);
        assert!(std::ptr::eq(a.para_visor(3),&a));
        fs::remove_file(f).unwrap();
        fs::remove_dir(pasta).unwrap();
        fs::remove_dir(p).unwrap();
    }
}

#[cfg(test)]
mod testes_foco_visor {
    use super::*;

    #[test]
    fn retrato_hd_pivo_fixo_por_clipe_e_giro() {
        let a = Atores::carregar(Path::new("recursos"));
        const W: usize = 304;
        let mut px = vec![0; W * W];
        let mut z = vec![0.; W * W];
        for (id, esperado) in [
            (134, [57.644, 146.968, 238.624]),
            (138, [169.725, 171.421, 166.006]),
        ] {
            let visor = a.para_visor(id);
            assert!(visor.alta);
            let m = visor.obter(id).unwrap();
            let base = (m.centro, m.diametro, m.porte);
            for (anim, periodo) in [1.6, 0.60, 0.80].into_iter().enumerate() {
                assert!(m.y_visor[anim].get().is_none());
                let centro = m.centro_retrato(true, anim);
                assert_eq!((centro[0], centro[2]), (m.centro[0], m.centro[2]));
                assert!((centro[1] - esperado[anim]).abs() < 0.01);
                let mut desvio = 0f32;
                for ang in [0., 1.2, std::f32::consts::PI, 4.71] {
                    for instante in [0., 0.35, periodo * 0.82] {
                        z.fill(0.);
                        px.fill(0xff000000);
                        visor.retrato(id, anim as u8, instante, ang, 152., 152., 292., W, W,
                            &mut px, &mut z);
                        let (mut x0, mut y0, mut x1, mut y1) = (W, W, 0, 0);
                        for (k, &v) in z.iter().enumerate() {
                            if v > 0. {
                                x0 = x0.min(k % W);
                                y0 = y0.min(k / W);
                                x1 = x1.max(k % W);
                                y1 = y1.max(k / W);
                            }
                        }
                        assert!(x0 < x1 && y0 < y1 && x0 > 0 && y0 > 0 && x1 < W-1 && y1 < W-1,
                            "{id}/{anim} a {ang} rad, t={instante}");
                        desvio = desvio.max((y1 + y0).abs_diff(W - 1) as f32 / 2.);
                        assert_eq!(m.y_visor[anim].get(), Some(&centro[1]));
                    }
                }
                assert!(desvio < W as f32 * 0.16, "{id}/{anim} desvio={desvio}");
            }
            assert_eq!(base, (m.centro, m.diametro, m.porte));
        }
    }

    #[test]
    fn ciclos_do_retrato_nao_substituem_a_entrada_de_cena() {
        let a = Atores::carregar(Path::new("recursos"));
        for (id, n, ciclo) in [(134, 31, 21), (138, 25, 17)] {
            let campo = a.obter(id).unwrap();
            let hd = a.para_visor(id).obter(id).unwrap();
            assert_eq!(campo.quadros[0], n);
            assert_eq!(campo.inicio_repouso(), 0);
            assert_eq!(campo.centro_retrato(true, 0), campo.centro);
            assert_eq!(hd.inicio_repouso(), n);
            assert_eq!(hd.quadros[0], n + ciclo);
            let q = |t| hd.quadro_catalogo(true, Projecao::Retrato, 0, t);
            assert_eq!(q(0.), n as f32);
            assert_eq!(q(1.6), q(0.));
            assert_eq!(q(0.8), (n + ciclo / 2) as f32);
            assert_eq!(hd.quadro_catalogo(true, Projecao::Comparacao, 0, 0.8), (n/2) as f32);
            assert_eq!(hd.expressoes[n], hd.expressoes[n + ciclo - 1]);
            for parte in &hd.partes {
                let a = &parte.poses[n];
                let b = &parte.poses[n + ciclo - 1];
                assert_eq!(a.pele, b.pele);
                assert!(a.matriz.iter().zip(&b.matriz).all(|(x,y)| (x-y).abs() < 1e-5));
            }
        }
    }

    #[test]
    fn digitamamon_salta_no_visor_sem_encolher_nas_bordas() {
        const W: usize = 304;
        let a = Atores::carregar(Path::new("recursos"));
        let visor = a.para_visor(174);
        assert!(visor.alta);
        let m = visor.obter(174).unwrap();
        let mut px = vec![0; W * W];
        let mut z = vec![0.; W * W];
        for (anim, periodo) in [(1usize, 0.60), (2, 0.80)] {
            for ang in (0..8).map(|k| k as f32 * std::f32::consts::FRAC_PI_4) {
                let mut baixo = 0;
                let mut alto = 2 * W;
                for f in 0..=(m.quadros[anim] - 1) * 2 {
                    let instante = periodo * f as f32 / (2 * (m.quadros[anim] - 1)) as f32;
                    z.fill(0.);
                    px.fill(0xff000000);
                    visor.retrato(
                        174, anim as u8, instante, ang, 152., 152., 292., W, W, &mut px, &mut z,
                    );
                    let t = z.iter().position(|&d| d > 0.).unwrap() / W;
                    let b = z.iter().rposition(|&d| d > 0.).unwrap() / W;
                    assert!(
                        t > 0 && b < W - 1 && b - t > W * 2 / 5,
                        "clipe {anim} quadro {f} giro {ang} faixa {t}..{b}"
                    );
                    assert!(
                        (t + b).abs_diff(W - 1) < W / 3,
                        "clipe {anim} quadro {f} giro {ang} faixa {t}..{b}"
                    );
                    alto = alto.min(t + b);
                    baixo = baixo.max(t + b);
                }
                assert!(baixo - alto > W / 10, "salto perdido");
            }
        }
    }

    #[test]
    fn retrato_hd_preserva_campo_e_outras_formas() {
        let a = Atores::carregar(Path::new("recursos"));
        assert!(!a.alta);
        for id in [3, 10, 14, 134, 138, 174] {
            for banco in [&a, a.para_visor(id)] {
                let m = banco.obter(id).unwrap();
                if banco.alta && matches!(id, 134 | 138) {
                    // Mesmo com o pacote de alta, medir para comparação
                    // de porte e batalha não deve solicitar o pivô do visor.
                    assert_eq!(banco.medidas(id), m.porte);
                    let _ = banco.espaco_luta(id, false);
                } else {
                    for anim in 0..3 {
                        assert_eq!(m.centro_retrato(banco.alta, anim), m.centro);
                    }
                }
                assert!(m.y_visor.iter().all(|y| y.get().is_none()));
            }
        }
    }
}

#[cfg(test)]
mod testes_chute {
    use super::*;

    fn tela(a: &Atores, id: u32, canal: u8, tempo: f32) -> Vec<u32> {
        let mut px = vec![0; 320 * 320];
        let mut z = vec![0.; px.len()];
        a.desenhar(id, canal, tempo, 1.12, 160., 216., 1.42, 320, 320, &mut px, &mut z);
        assert!(px.iter().filter(|&&cor| cor != 0).count() > 20, "sem pixels em {id}");
        px
    }

    #[test]
    fn preservar_os_canais_existentes_e_usar_as_poses_do_44() {
        let a = Atores::carregar(Path::new("recursos"));
        let tabela: Vec<(u32, u8, usize)> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-chute.json")
        ).unwrap();
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        let mut contagem = [[0; 3]; 2];
        let mut versao_48 = Vec::new();
        assert_eq!(tabela.len(), 45);
        assert!(tabela.windows(2).all(|p| p[0].0 < p[1].0));
        for (id, clipe, n) in tabela {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            let golpe = golpes[usize::from(clipe - 46)].as_u64().unwrap();
            assert!(matches!(golpe, 44 | 48));
            assert_eq!(golpes.iter().filter(|g| matches!(g.as_u64(), Some(44 | 48))).count(), 1);
            if golpe == 48 {
                versao_48.push((id, clipe, n));
            }
            let contagem = &mut contagem[usize::from(golpe == 48)];
            let m = a.obter(id).unwrap();
            // Idades 11 e 23 do EFE, amostras em base zero.
            let contato = if golpe == 48 { 22. } else { 10. };
            let tempo = 0.8 * contato / (n - 1) as f32;
            let antes = tela(&a, id, 2, tempo);
            let impacto = tela(&a, id, CHUTE, tempo);
            assert!(impacto != tela(&a, id, CHUTE, 0.), "pose imóvel em {id}");
            if id == 148 {
                let g = golpe_guardiao(id, 48).unwrap();
                assert_eq!((clipe, g.clipe, g.canal, g.inicio, g.ultimo), (46, 46, 2, 0, 34));
                assert_eq!(g.sons, &[(20, 187)]);
                assert!(golpe_guardiao(id, 44).is_none());
                assert!(impacto == tela(&a, id, g.clipe, tempo));
                assert!(m.chute.get().is_none());
                assert!(m.mansao.get().unwrap().is_some());
                contagem[1] += 1;
            } else if clipe == 46 {
                assert!(impacto == antes, "desvio da faixa ATC de {id}");
                assert!(m.chute.get().is_none());
                assert_eq!(m.quadros[2], n);
                contagem[0] += 1;
            } else if id == 175 {
                assert_eq!((clipe, n), (47, 31));
                assert!(impacto == tela(&a, id, 47, tempo));
                assert!(m.chute.get().is_none());
                assert!(m.encontro.get().unwrap().is_some());
                contagem[1] += 1;
            } else {
                let c = m.chute.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("suplemento ausente para {id}"));
                assert_eq!(c.quadros, [0, 0, n]);
                assert_eq!(c.poses.len(), n * m.partes.len());
                assert!((c.quadro(2, tempo / 0.8) - contato).abs() < 0.0001);
                assert!(impacto != antes, "repetiu a técnica inicial de {id}");
                for (p, parte) in c.poses.iter().zip(m.partes.iter().cycle()) {
                    assert_eq!(p.pele.len(), parte.poses[0].pele.len());
                    assert!(p.matriz.iter().all(|v| v.is_finite()));
                }
                contagem[2] += 1;
            }
            assert!(antes == tela(&a, id, 2, tempo), "alterou o canal 2 de {id}");
        }
        // ATC, banco já existente, suplemento de chute.
        assert_eq!(contagem, [[14, 1, 25], [2, 1, 2]]);
        assert_eq!(versao_48, [(26, 47, 35), (33, 46, 59), (36, 53, 45),
                               (75, 46, 59), (148, 46, 35)]);
    }

    #[test]
    fn ferrao_usa_o_clipe_de_cada_ficha_sem_substituir_o_chute() {
        let a = Atores::carregar(Path::new("recursos"));
        let tabela: Vec<(u32, u8, usize)> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-ferrao.json")
        ).unwrap();
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert_eq!(tabela.len(), 16);
        assert!(tabela.windows(2).all(|t| t[0].0 < t[1].0));
        assert_eq!(tabela.iter().map(|t| t.2).sum::<usize>(), 429);
        assert_ne!(FERRAO, CHUTE);
        let mut extras = 0;
        for (id, clipe, n) in tabela {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[usize::from(clipe - 46)], 38);
            assert_eq!(golpes.iter().any(|g| *g == 44), id == 58);
            let m = a.obter(id).unwrap();
            // EFE 10 a 13, índices de pose 9 a 12.
            let tempo = 0.8 * 9. / (n - 1) as f32;
            let antes = tela(&a, id, 2, tempo);
            let impacto = tela(&a, id, FERRAO, tempo);
            assert!(impacto != tela(&a, id, FERRAO, 0.), "pose imóvel em {id}");
            assert!(m.chute.get().is_none());
            if id == 173 {
                let g = golpe_raro(id, 38).unwrap();
                assert_eq!((clipe, n, g.clipe, g.canal, g.ultimo), (46, 17, 46, 0, 16));
                assert!(impacto == tela(&a, id, g.clipe, tempo));
                assert!(m.ferrao.get().is_none());
                assert!(m.encontro.get().unwrap().is_some());
            } else {
                let f = m.ferrao.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("ferrão ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 9..=12 {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            if id == 58 {
                assert_eq!((clipe, n), (52, 51));
                assert_eq!(golpes[49 - 46], 44);
                let chute = tela(&a, id, CHUTE, tempo);
                assert_eq!(m.chute.get().unwrap().as_ref().unwrap().quadros, [0, 0, 31]);
                assert!(chute != impacto, "Ninjamon repetiu o chute");
                assert!(impacto == tela(&a, id, FERRAO, tempo));
                assert!(chute == tela(&a, id, CHUTE, tempo));
            }
            assert!(antes == tela(&a, id, 2, tempo), "alterou o canal 2 de {id}");
        }
        assert_eq!(extras, 15);
    }

    #[test]
    fn megaton_respeita_a_ficha_os_encontros_e_as_outras_tecnicas() {
        let a = Atores::carregar(Path::new("recursos"));
        let tabela: Vec<(u32, u8, usize)> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-megaton.json")
        ).unwrap();
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert_eq!(tabela.len(), 49);
        assert!(tabela.windows(2).all(|t| t[0].0 < t[1].0));
        assert_eq!(tabela.iter().map(|t| t.2).sum::<usize>(), 1151);
        assert!(!matches!(MEGATON, CHUTE | FERRAO));
        let mut contagem = [0; 3];
        let mut amostras_extras = 0;
        for (id, clipe, n) in tabela {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[usize::from(clipe - 46)], 46);
            let m = a.obter(id).unwrap();
            // EFE 11 a 14, índices de pose 10 a 13.
            let tempo = 0.8 * 10. / (n - 1) as f32;
            let antes = tela(&a, id, 2, tempo);
            let impacto = tela(&a, id, MEGATON, tempo);
            assert!(impacto != tela(&a, id, MEGATON, 0.), "pose imóvel em {id}");
            assert!(m.chute.get().is_none() && m.ferrao.get().is_none());
            if clipe == 46 {
                assert_eq!(m.quadros[2], n);
                assert!(m.megaton.get().is_none());
                if matches!(id, 70 | 90 | 115 | 130 | 137 | 172) {
                    assert!(impacto == tela(&a, id, 46, tempo));
                    let banco = match id {
                        70 => &m.brinquedos,
                        90 => &m.mansao,
                        137 => &m.encontro,
                        _ => &m.monte,
                    };
                    assert!(banco.get().and_then(Option::as_ref).is_some());
                    contagem[1] += 1;
                } else {
                    assert!(impacto == antes, "desvio da faixa ATC de {id}");
                    contagem[0] += 1;
                }
            } else {
                let f = m.megaton.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("Megaton Punch ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 10..=13 {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                contagem[2] += 1;
                amostras_extras += n;
            }
            // Estes dois chefes têm a animação em outro slot do MMD.
            if id == 136 {
                assert_eq!(clipe, 48);
                assert!(golpe_monte(id, 46).is_none());
            }
            if id == 148 {
                assert_eq!(clipe, 47);
                assert!(golpe_guardiao(id, 46).is_none());
            }
            if matches!(id, 26 | 54 | 60 | 148) {
                let outro = if id == 60 { FERRAO } else { CHUTE };
                let alternado = tela(&a, id, outro, tempo);
                assert!(impacto != alternado, "repetiu o outro ataque em {id}");
                assert!(impacto == tela(&a, id, MEGATON, tempo));
                assert!(alternado == tela(&a, id, outro, tempo));
            }
            assert!(antes == tela(&a, id, 2, tempo), "alterou o canal 2 de {id}");
        }
        assert_eq!(contagem, [7, 6, 36]);
        assert_eq!(amostras_extras, 824);
    }

    #[test]
    fn estatua_usa_a_faixa_de_gelo_e_preserva_garurumon() {
        let a = Atores::carregar(Path::new("recursos"));
        let tabela: Vec<(u32, u8, usize)> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-estatua.json")
        ).unwrap();
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert_eq!(tabela.len(), 18);
        assert!(tabela.windows(2).all(|p| p[0].0 < p[1].0));
        assert_eq!(tabela.iter().map(|p| p.2).sum::<usize>(), 621);
        assert!(!matches!(ESTATUA, CHUTE | FERRAO | MEGATON));
        let mut extras = 0;
        for (id, clipe, n) in tabela {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[usize::from(clipe - 46)], 17);
            let m = a.obter(id).unwrap();
            let tempo = 0.8 * 16. / (n - 1) as f32;
            let antes = tela(&a, id, 2, tempo);
            let gelo = tela(&a, id, ESTATUA, tempo);
            assert!(gelo != tela(&a, id, ESTATUA, 0.), "gelo imóvel em {id}");
            assert!(m.chute.get().is_none() && m.ferrao.get().is_none() && m.megaton.get().is_none());
            if id == 144 {
                assert_eq!((clipe, n), (49, 29));
                assert_eq!(golpe_garurumon(17), Some((49, 28, 16)));
                assert_eq!(gesto_garurumon(49, 29.), (2, 28.));
                assert_eq!(gesto_garurumon(50, 0.), (2, 29.));
                assert!(m.estatua.get().is_none());
                let gar = m.encontro.get().and_then(Option::as_ref).unwrap();
                assert_eq!(gar.quadros, [55, 45, 78]);
                assert!(gelo == tela(&a, id, 49, tempo));
                for clipe in [47, 48, 50] {
                    assert!(gelo != tela(&a, id, clipe, tempo));
                }
            } else {
                let f = m.estatua.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("Ice Statue ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            // O #52 de EDEV pertence ao repertório, fora dos quatro do Monte.
            if id == 130 {
                assert_eq!(clipe, 52);
                assert!(golpe_monte(130, 17).is_none());
            }
            let outro = match id {
                22 | 130 => Some(MEGATON),
                26 | 104 => Some(CHUTE),
                49 => Some(FERRAO),
                _ => None,
            };
            if let Some(canal) = outro {
                let alternado = tela(&a, id, canal, tempo);
                assert!(alternado != gelo, "confundiu o gelo e o canal {canal} em {id}");
                assert!(tela(&a, id, ESTATUA, tempo) == gelo);
                assert!(tela(&a, id, canal, tempo) == alternado);
            }
            assert!(tela(&a, id, 2, tempo) == antes);
        }
        assert_eq!(extras, 17);
    }

    #[test]
    fn megalo_preserva_os_tres_encontros_e_os_canais_do_parceiro() {
        let a = Atores::carregar(Path::new("recursos"));
        let tabela: Vec<(u32, u8, usize)> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-megalo.json")
        ).unwrap();
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert_eq!(tabela.len(), 26);
        assert!(tabela.windows(2).all(|p| p[0].0 < p[1].0));
        assert_eq!(tabela.iter().map(|p| p.2).sum::<usize>(), 858);
        assert!(!matches!(MEGALO, CHUTE | FERRAO | MEGATON | ESTATUA));
        let (mut extras, mut amostras) = (0, 0);
        for (id, clipe, n) in tabela {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[usize::from(clipe - 46)], 11);
            let m = a.obter(id).unwrap();
            let tempo = 0.8 * 16. / (n - 1) as f32;
            let anterior = tela(&a, id, 2, tempo);
            let ataque = tela(&a, id, MEGALO, tempo);
            assert!(ataque != tela(&a, id, MEGALO, 0.), "Megalo imóvel em {id}");
            assert!(m.chute.get().is_none() && m.megaton.get().is_none());
            assert!(m.ferrao.get().is_none() && m.estatua.get().is_none());
            if matches!(id, 130 | 131 | 168) {
                assert!(m.megalo.get().is_none());
                assert!(ataque == tela(&a, id, clipe, tempo));
                if id == 168 {
                    assert_eq!((clipe, n), (48, 27));
                    let f = m.kokatorimon.get().and_then(Option::as_ref).unwrap();
                    assert_eq!(f.quadros, [49, 27, 71]);
                } else {
                    let g = golpe_monte(id, 11).unwrap();
                    assert_eq!((g.clipe, g.ultimo as usize + 1), (clipe, n));
                    assert_eq!((g.canal, g.inicio), (2, if id == 130 { 82 } else { 0 }));
                    assert!(m.monte.get().and_then(Option::as_ref).is_some());
                }
            } else {
                let f = m.megalo.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("SPK1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
                amostras += n;
            }
            if id == 115 {
                assert_eq!(clipe, 47);
                assert!(golpe_monte(id, 11).is_none());
                assert!(m.monte.get().is_none());
            }
            let outro = match id {
                5 | 168 => Some(CHUTE),
                32 => Some(FERRAO),
                115 => Some(MEGATON),
                6 | 130 => Some(ESTATUA),
                _ => None,
            };
            if let Some(canal) = outro {
                let alternado = tela(&a, id, canal, tempo);
                // O verificador compara as 41 poses idênticas dos dois Devimon.
                // A ficha 6 também compartilha a projeção de campo nos dois
                // golpes. A 130 usa a projeção de encontro para o Monte.
                if id == 130 {
                    assert!(ataque == tela(&a, id, 49, tempo));
                    assert!(m.estatua.get().and_then(Option::as_ref).is_some());
                } else {
                    assert_eq!(ataque == alternado, id == 6, "Alternância com canal {canal} em {id}");
                }
                assert!(ataque == tela(&a, id, MEGALO, tempo));
                assert!(alternado == tela(&a, id, canal, tempo));
            }
            assert!(anterior == tela(&a, id, 2, tempo));
        }
        assert_eq!((extras, amostras), (23, 763));
    }

    #[test]
    fn odor_usa_os_dois_atc_e_preserva_os_ataques_de_nanimon() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(ODOR, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO));
        let mut extras = 0;
        let mut amostras = 0;
        for [id, clipe, n] in CLIPES_ODOR {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[(clipe - 46) as usize], 49);
            let m = a.obter(id).unwrap();
            let n = n as usize;
            amostras += n;
            let tempo = 0.8 * 17. / (n - 1) as f32;
            let anterior = tela(&a, id, 2, tempo);
            let ataque = tela(&a, id, ODOR, tempo);
            assert!(ataque != tela(&a, id, ODOR, 0.), "Odor Spray imóvel em {id}");
            if matches!(id, 73 | 135) {
                assert_eq!(clipe, 46);
                assert_eq!(m.quadros[2], n);
                assert!(m.odor.get().is_none());
                assert!(ataque == anterior);
                assert!(tela(&a, id, ODOR, 0.799) == tela(&a, id, 2, 0.799));
            } else {
                let f = m.odor.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("ODR1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            if id == 53 {
                assert_eq!((clipe, n), (50, 49));
                assert_eq!(golpes[0], 44);
                assert_eq!(golpes[1], 46);
                let chute = tela(&a, id, CHUTE, tempo);
                let soco = tela(&a, id, MEGATON, tempo);
                assert!(chute == anterior && ataque != chute && ataque != soco);
                assert!(tela(&a, id, ODOR, tempo) == ataque);
                assert!(tela(&a, id, MEGATON, tempo) == soco);
            }
            assert!(anterior == tela(&a, id, 2, tempo));
        }
        assert_eq!((extras, amostras), (4, 269));
    }

    #[test]
    fn agua_valida_as_faixas_e_a_palmon_da_missao() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(AGUA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR));
        assert!(CLIPES_AGUA.windows(2).all(|d| d[0][0] < d[1][0]));
        let mut amostras = 0;
        for [id, clipe, n] in CLIPES_AGUA {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[(clipe - 46) as usize], 20);
            assert!(clipe > 46);
            let n = n as usize;
            amostras += n;
            let m = a.obter(id).unwrap();
            let tempo = 0.8 * 19. / (n - 1) as f32;
            let anterior = tela(&a, id, 2, tempo);
            let ataque = tela(&a, id, AGUA, tempo);
            assert!(ataque != tela(&a, id, AGUA, 0.), "Water Blit imóvel em {id}");
            let f = m.agua.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("WTR1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            match id {
                46 => assert_eq!((clipe, n), (51, 31)),
                164 => assert_eq!((clipe, n), (48, 31)),
                _ => {}
            }
            let canais: &[u8] = match id {
                52 | 78 => &[CHUTE, MEGATON],
                10 | 25 => &[FERRAO],
                49 => &[ESTATUA, FERRAO],
                23 | 24 | 35 | 61 | 91 => &[ESTATUA],
                _ => &[],
            };
            for &canal in canais {
                let alternado = tela(&a, id, canal, tempo);
                assert!(ataque == tela(&a, id, AGUA, tempo));
                assert!(alternado == tela(&a, id, canal, tempo));
            }
            assert!(anterior == tela(&a, id, 2, tempo));
        }
        assert_eq!(amostras, 650);
    }

    #[test]
    fn magma_confere_os_sete_atc_e_distingue_os_golpes_de_missao() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(MAGMA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA));
        assert!(CLIPES_MAGMA.windows(2).all(|d| d[0][0] < d[1][0]));
        let mut extras = 0;
        let mut amostras = 0;
        for [id, clipe, n] in CLIPES_MAGMA {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[(clipe - 46) as usize], 4);
            let m = a.obter(id).unwrap();
            let n = n as usize;
            amostras += n;
            let tempo = 0.8 * 26. / (n - 1) as f32;
            let anterior = tela(&a, id, 2, tempo);
            let ataque = tela(&a, id, MAGMA, tempo);
            assert!(ataque != tela(&a, id, MAGMA, 0.), "Magma Bomb imóvel em {id}");
            if matches!(id, 59 | 101 | 113 | 129 | 133 | 154 | 175) {
                assert_eq!(clipe, 46);
                assert_eq!(m.quadros[2], n);
                assert!(m.magma.get().is_none());
                assert!(ataque == anterior);
                assert!(tela(&a, id, MAGMA, 0.799) == tela(&a, id, 2, 0.799));
            } else {
                assert!(matches!(clipe, 47 | 48));
                let f = m.magma.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("MGM1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            let canais: &[u8] = match id {
                5 => &[CHUTE, MEGALO],
                10 => &[FERRAO, AGUA],
                22 => &[MEGATON, ESTATUA],
                34 => &[CHUTE, MEGATON],
                58 => &[CHUTE, FERRAO],
                59 => &[MEGALO],
                129 | 133 | 154 | 175 => &[CHUTE],
                _ => &[],
            };
            for &canal in canais {
                let alternado = tela(&a, id, canal, tempo);
                assert!(ataque == tela(&a, id, MAGMA, tempo));
                assert!(alternado == tela(&a, id, canal, tempo));
            }
            assert!(anterior == tela(&a, id, 2, tempo));
        }
        assert_eq!((extras, amostras), (16, 973));
    }

    #[test]
    fn perfume_confere_as_faixas_de_campo_e_missao() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(PERFUME, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA));
        assert!(CLIPES_PERFUME.windows(2).all(|d| d[0][0] < d[1][0]));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_PERFUME {
            let golpes = dados["especies"][id as usize]["golpes"].as_array().unwrap();
            assert_eq!(golpes[(clipe - 46) as usize], 36);
            let m = a.obter(id).unwrap();
            let n = n as usize;
            amostras += n;
            let tempo = 0.8 * 15. / (n - 1) as f32;
            let anterior = tela(&a, id, 2, tempo);
            let ataque = tela(&a, id, PERFUME, tempo);
            assert!(ataque != tela(&a, id, PERFUME, 0.), "Charm Perfume imóvel em {id}");
            match id {
                24 | 35 | 91 => {
                    assert_eq!(clipe, 46);
                    assert_eq!(m.quadros[2], n);
                    assert!(m.perfume.get().is_none());
                    assert!(ataque == anterior);
                    assert!(tela(&a, id, PERFUME, 0.799) == tela(&a, id, 2, 0.799));
                }
                175 => {
                    assert_eq!((clipe, n), (48, 29));
                    assert!(m.perfume.get().is_none());
                    assert!(m.encontro.get().and_then(Option::as_ref).is_some());
                    assert!(ataque == tela(&a, id, 48, tempo));
                    assert!(tela(&a, id, PERFUME, 0.799) == tela(&a, id, 48, 0.799));
                }
                _ => {
                    let f = m.perfume.get().and_then(Option::as_ref)
                        .unwrap_or_else(|| panic!("PRF1 ausente para {id}"));
                    assert_eq!(f.quadros, [0, 0, n]);
                    assert_eq!(f.poses.len(), n * m.partes.len());
                    for q in 0..n {
                        let t = q as f32 / (n - 1) as f32;
                        assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                    }
                    for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                        assert!(pose.matriz.iter().all(|v| v.is_finite()));
                        assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                    }
                    if id == 38 {
                        assert_eq!(f.poses[0].pele.len(), 15052);
                        assert!(f.atlas.is_empty());
                    }
                    extras += 1;
                }
            }
            let canais: &[u8] = match id {
                10 => &[FERRAO, AGUA, MAGMA],
                19 | 51 | 55 | 77 | 99 | 141 => &[FERRAO],
                24 | 35 | 91 => &[ESTATUA, AGUA],
                25 => &[FERRAO, AGUA],
                38 => &[CHUTE, MEGATON],
                46 | 57 | 86 => &[AGUA],
                58 => &[CHUTE, FERRAO, MAGMA],
                60 => &[FERRAO, MEGATON],
                175 => &[CHUTE, MAGMA],
                _ => &[],
            };
            for &canal in canais {
                let alternado = tela(&a, id, canal, tempo);
                assert!(ataque == tela(&a, id, PERFUME, tempo));
                assert!(alternado == tela(&a, id, canal, tempo));
            }
            assert!(anterior == tela(&a, id, 2, tempo));
        }
        assert_eq!((extras, amostras), (16, 591));
    }

    #[test]
    fn toss_usa_cinco_fichas_e_nao_reutiliza_a_pose_do_spray() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(TOSS, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(54))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_TOSS.map(|[id, clipe, _]| (id, clipe)));
        let mut amostras = 0;
        for [id, _, n] in CLIPES_TOSS {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            let tempo = 0.8 * 35. / (n - 1) as f32;
            let spray = tela(&a, id, ODOR, tempo);
            let comum = tela(&a, id, 2, tempo);
            assert!(m.toss.get().is_none());
            let arremesso = tela(&a, id, TOSS, tempo);
            let f = m.toss.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("TOS1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            assert!(arremesso != tela(&a, id, TOSS, 0.), "Arremesso imóvel em {id}");
            assert!(arremesso != spray, "Spray no lugar de Rnd Spd Toss em {id}");
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(spray == tela(&a, id, ODOR, tempo));
            assert!(arremesso == tela(&a, id, TOSS, tempo));
            if id == 53 {
                for canal in [CHUTE, MEGATON] {
                    let outro = tela(&a, id, canal, tempo);
                    assert!(arremesso == tela(&a, id, TOSS, tempo));
                    assert!(outro == tela(&a, id, canal, tempo));
                }
            }
            amostras += n;
        }
        assert_eq!(amostras, 231);
    }

    #[test]
    fn nuvem_confere_as_vinte_e_uma_fichas_e_o_atc_de_yanmamon() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(NUVEM, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(10))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_NUVEM.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_NUVEM {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            // Monzaemon (14) dura só 19 amostras. Ver uma pose interior.
            let tempo = 0.8 * ((n - 1) / 2) as f32 / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.nuvem.get().is_none());
            let ataque = tela(&a, id, NUVEM, tempo);
            if id == 67 {
                assert_eq!((clipe, n), (46, 39));
                assert_eq!(m.quadros[2], n);
                assert!(m.nuvem.get().is_none());
                assert!(ataque == comum);
                assert!(tela(&a, id, NUVEM, 0.799) == tela(&a, id, 2, 0.799));
            } else {
                let f = m.nuvem.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("NUV1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            assert!(ataque != tela(&a, id, NUVEM, 0.)
                || tela(&a,id,NUVEM,0.2) != ataque, "Electric Cloud imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(11)) {
                let raio = tela(&a, id, MEGALO, tempo);
                assert!(ataque == tela(&a, id, NUVEM, tempo));
                assert!(raio == tela(&a, id, MEGALO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, NUVEM, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (20, 731));
    }

    #[test]
    fn giga_todas_as_fichas_e_quatro_faixas_anteriores() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(GIGA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(16))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_GIGA.map(|[id, clipe, _]| (id, clipe)));
        assert_eq!(golpe_garurumon(16), Some((48, 44, 20)));
        assert_eq!(golpe_monte(172, 16).unwrap().clipe, 47);
        assert!(golpe_monte(130, 16).is_none());
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_GIGA {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!([41, 45, 51].contains(&n));
            let tempo = 0.8 * 26. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.giga.get().is_none());
            let ataque = tela(&a, id, GIGA, tempo);
            let antigo = match id {
                72 | 112 => { assert_eq!((clipe,n,m.quadros[2]),(46,41,41)); Some(2) }
                144 => { assert_eq!((clipe,n),(48,45)); Some(48) }
                172 => { assert_eq!((clipe,n),(47,45)); Some(47) }
                _ => None,
            };
            if let Some(canal) = antigo {
                assert!(m.giga.get().is_none());
                assert!(ataque == tela(&a, id, canal, tempo));
                assert!(tela(&a, id, GIGA, 0.799) == tela(&a, id, canal, 0.799));
            } else {
                let f = m.giga.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("GIG1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            assert!(ataque != tela(&a, id, GIGA, 0.)
                || tela(&a, id, GIGA, 0.2) != ataque, "Giga Freeze imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(17)) {
                let outro = tela(&a, id, ESTATUA, tempo);
                assert!(ataque == tela(&a, id, GIGA, tempo));
                assert!(outro == tela(&a, id, ESTATUA, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, GIGA, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (27, 1313));
    }

    #[test]
    fn inverno_todas_as_fichas_e_convivencia_com_giga() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(INVERNO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(18))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_INVERNO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_INVERNO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((31..=59).contains(&n) && (48..=56).contains(&clipe));
            let tempo = 0.8 * 26. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.inverno.get().is_none());
            let ataque = tela(&a, id, INVERNO, tempo);
            let f = m.inverno.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("INV1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, INVERNO, 0.)
                || tela(&a, id, INVERNO, 0.2) != ataque, "Winter Blast imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(16)) {
                let outro = tela(&a, id, GIGA, tempo);
                assert!(ataque == tela(&a, id, INVERNO, tempo));
                assert!(outro == tela(&a, id, GIGA, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, INVERNO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (22, 1077));
    }

    #[test]
    fn vento_todas_as_fichas_e_convivencia_com_inverno() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(VENTO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(13))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_VENTO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_VENTO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((21..=35).contains(&n) && (47..=54).contains(&clipe));
            let tempo = 0.8 * 13. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.vento.get().is_none());
            let ataque = tela(&a, id, VENTO, tempo);
            let f = m.vento.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("VNT1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, VENTO, 0.)
                || tela(&a, id, VENTO, 0.2) != ataque, "Wind Cutter imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(18)) {
                let outro = tela(&a, id, INVERNO, tempo);
                assert!(ataque == tela(&a, id, VENTO, tempo));
                assert!(outro == tela(&a, id, INVERNO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, VENTO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (20, 550));
    }

    #[test]
    fn giro_todas_as_fichas_e_convivencia_com_vento() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(GIRO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(9))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_GIRO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_GIRO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((35..=61).contains(&n) && (47..=57).contains(&clipe));
            let tempo = 0.8 * 23. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.giro.get().is_none());
            let ataque = tela(&a, id, GIRO, tempo);
            let f = m.giro.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("GIR1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, GIRO, 0.)
                || tela(&a, id, GIRO, 0.2) != ataque, "Spinning Shot imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(13)) {
                let outro = tela(&a, id, VENTO, tempo);
                assert!(ataque == tela(&a, id, GIRO, tempo));
                assert!(outro == tela(&a, id, VENTO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, GIRO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (25, 1105));
    }

    #[test]
    fn agulha_todas_as_fichas_e_convivencia_com_giga() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(AGULHA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(19))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_AGULHA.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_AGULHA {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((17..=31).contains(&n) && (46..=53).contains(&clipe));
            let tempo = 0.8 * 11. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.agulha.get().is_none());
            let ataque = tela(&a, id, AGULHA, tempo);
            if clipe == 46 {
                assert_eq!(id, 71);
                assert_eq!(m.quadros[2], n);
                assert!(comum == ataque && m.agulha.get().is_none());
                amostras += n;
                continue;
            }
            let f = m.agulha.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("AGL1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, AGULHA, 0.)
                || tela(&a, id, AGULHA, 0.2) != ataque, "Ice Needle imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(16)) {
                let outro = tela(&a, id, GIGA, tempo);
                assert!(ataque == tela(&a, id, AGULHA, tempo));
                assert!(outro == tela(&a, id, GIGA, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, AGULHA, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (16, 396));
    }

    #[test]
    fn mergulho_todas_as_fichas_e_convivencia_com_megaton() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(MERGULHO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(47))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_MERGULHO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_MERGULHO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((35..=81).contains(&n) && (46..=52).contains(&clipe));
            let tempo = 0.8 * 23. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.mergulho.get().is_none());
            let ataque = tela(&a, id, MERGULHO, tempo);
            if clipe == 46 {
                assert!(matches!(id, 144 | 149));
                assert_eq!(m.quadros[2], n);
                assert!(comum == ataque && m.mergulho.get().is_none());
                amostras += n;
                continue;
            }
            if matches!(id, 70 | 90 | 136 | 137 | 148 | 162) {
                assert!(m.mergulho.get().is_none());
                for q in [0., tempo, 0.799] {
                    assert!(tela(&a, id, MERGULHO, q) == tela(&a, id, clipe as u8, q));
                }
                assert!(ataque != tela(&a, id, MERGULHO, 0.));
                amostras += n;
                continue;
            }
            let f = m.mergulho.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("MRG1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, MERGULHO, 0.)
                || tela(&a, id, MERGULHO, 0.2) != ataque, "Buster Dive imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(46)) {
                let outro = tela(&a, id, MEGATON, tempo);
                assert!(ataque == tela(&a, id, MERGULHO, tempo));
                assert!(outro == tela(&a, id, MEGATON, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, MERGULHO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (25, 1697));
    }

    #[test]
    fn feixe_todas_as_fichas_e_convivencia_com_mergulho() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(FEIXE, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(1))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_FEIXE.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_FEIXE {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((41..=55).contains(&n) && (46..=49).contains(&clipe));
            let tempo = 0.8 * 27. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.feixe.get().is_none());
            let ataque = tela(&a, id, FEIXE, tempo);
            if clipe == 46 {
                assert!(matches!(id, 60 | 88 | 92 | 141 | 143));
                assert_eq!(m.quadros[2], n);
                assert!(comum == ataque && m.feixe.get().is_none());
                amostras += n;
                continue;
            }
            let f = m.feixe.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("FEI1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, FEIXE, 0.)
                || tela(&a, id, FEIXE, 0.2) != ataque, "Prominence Beam imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(47)) {
                let outro = tela(&a, id, MERGULHO, tempo);
                assert!(ataque == tela(&a, id, FEIXE, tempo));
                assert!(outro == tela(&a, id, MERGULHO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, FEIXE, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (12, 747));
    }

    #[test]
    fn furacao_todas_as_fichas_e_convivencia_com_feixe() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(FURACAO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(15))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_FURACAO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_FURACAO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((41..=101).contains(&n) && (48..=58).contains(&clipe));
            let tempo = 0.8 * 24. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.furacao.get().is_none());
            let ataque = tela(&a, id, FURACAO, tempo);
            if id == 131 {
                assert_eq!((clipe, n), (48, 65));
                assert!(ataque == tela(&a, id, 48, tempo) && m.furacao.get().is_none());
                amostras += n;
                continue;
            }
            let f = m.furacao.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("FUR1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, FURACAO, 0.)
                || tela(&a, id, FURACAO, 0.2) != ataque, "Hurricane imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(1)) {
                let outro = tela(&a, id, FEIXE, tempo);
                assert!(ataque == tela(&a, id, FURACAO, tempo));
                assert!(outro == tela(&a, id, FEIXE, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, FURACAO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (18, 1497));
    }

    #[test]
    fn laser_todas_as_fichas_e_convivencia_com_furacao() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(LASER, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(5))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_LASER.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_LASER {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((21..=47).contains(&n) && (46..=50).contains(&clipe));
            let tempo = 0.8 * 20. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.laser.get().is_none());
            let ataque = tela(&a, id, LASER, tempo);
            if clipe == 46 {
                assert_eq!((id, n, m.quadros[2]), (12, 41, 41));
                assert!(comum == ataque && m.laser.get().is_none());
                amostras += n;
                continue;
            }
            let f = m.laser.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("LAS1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, LASER, 0.)
                || tela(&a, id, LASER, 0.2) != ataque, "Heat Laser imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(15)) {
                let outro = tela(&a, id, FURACAO, tempo);
                assert!(ataque == tela(&a, id, LASER, tempo));
                assert!(outro == tela(&a, id, FURACAO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, LASER, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (16, 650));
    }

    #[test]
    fn estatica_todas_as_fichas_e_convivencia_com_megalo() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(ESTATICA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(12))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_ESTATICA.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_ESTATICA {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((17..=39).contains(&n) && (46..=54).contains(&clipe));
            let tempo = 0.8 * 11. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.estatica.get().is_none());
            let ataque = tela(&a, id, ESTATICA, tempo);
            if clipe == 46 {
                assert!(matches!(id, 4 | 32 | 37 | 83 | 107 | 128 | 140 | 152));
                assert_eq!(m.quadros[2], n);
                assert!(comum == ataque && m.estatica.get().is_none());
                amostras += n;
                continue;
            }
            let f = m.estatica.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("STC1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, ESTATICA, 0.)
                || tela(&a, id, ESTATICA, 0.2) != ataque, "Static Elect imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(11)) {
                let outro = tela(&a, id, MEGALO, tempo);
                assert!(ataque == tela(&a, id, ESTATICA, tempo));
                assert!(outro == tela(&a, id, MEGALO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, ESTATICA, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (13, 581));
    }

    #[test]
    fn veneno_todas_as_fichas_e_convivencia_com_giro() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(VENENO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(32))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_VENENO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_VENENO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((37..=51).contains(&n) && (47..=58).contains(&clipe));
            let tempo = 0.8 * 10. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.veneno.get().is_none());
            let ataque = tela(&a, id, VENENO, tempo);
            let f = m.veneno.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("VEN1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, VENENO, 0.)
                || tela(&a, id, VENENO, 0.4) != ataque, "Poison Powder imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(9)) {
                let outro = tela(&a, id, GIRO, tempo);
                assert!(ataque == tela(&a, id, VENENO, tempo));
                assert!(outro == tela(&a, id, GIRO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, VENENO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (18, 774));
    }

    #[test]
    fn tempestade_todas_as_fichas_e_convivencia_com_giro() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(TEMPESTADE, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(14))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_TEMPESTADE.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_TEMPESTADE {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((33..=85).contains(&n) && (47..=58).contains(&clipe));
            let tempo = 0.8 * 10. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.tempestade.get().is_none());
            let ataque = tela(&a, id, TEMPESTADE, tempo);
            let f = m.tempestade.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("TMP1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, TEMPESTADE, 0.)
                || tela(&a, id, TEMPESTADE, 0.4) != ataque, "Confused Storm imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(9)) {
                let outro = tela(&a, id, GIRO, tempo);
                assert!(ataque == tela(&a, id, TEMPESTADE, tempo));
                assert!(outro == tela(&a, id, GIRO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, TEMPESTADE, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (18, 1228));
    }

    #[test]
    fn tremar_todas_as_fichas_e_convivencia_com_giro() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(TREMAR, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO | TEMPESTADE));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(40))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_TREMAR.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_TREMAR {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((25..=51).contains(&n) && (47..=53).contains(&clipe));
            let tempo = 0.8 * 10. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.tremar.get().is_none());
            let ataque = tela(&a, id, TREMAR, tempo);
            let f = m.tremar.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("TRM1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, TREMAR, 0.)
                || tela(&a, id, TREMAR, 0.4) != ataque, "Tremar imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(9)) {
                let outro = tela(&a, id, GIRO, tempo);
                assert!(ataque == tela(&a, id, TREMAR, tempo));
                assert!(outro == tela(&a, id, GIRO, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, TREMAR, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (25, 965));
    }

    #[test]
    fn lagrima_todas_as_fichas_e_convivencia_com_agulha() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(LAGRIMA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO | TEMPESTADE | TREMAR));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(23))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_LAGRIMA.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_LAGRIMA {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((17..=33).contains(&n) && (46..=59).contains(&clipe));
            let tempo = 0.8 * 10. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.lagrima.get().is_none());
            let ataque = tela(&a, id, LAGRIMA, tempo);
            if clipe == 46 {
                assert!(matches!(id, 49 | 61 | 109 | 110));
                assert!(m.lagrima.get().is_none());
                assert_eq!(m.quadros[2], n);
                assert!(comum == ataque);
            } else {
                let f = m.lagrima.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("LAG1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            assert!(ataque != tela(&a, id, LAGRIMA, 0.)
                || tela(&a, id, LAGRIMA, 0.4) != ataque, "Tear Drop imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(19)) {
                let outro = tela(&a, id, AGULHA, tempo);
                assert!(ataque == tela(&a, id, LAGRIMA, tempo));
                assert!(outro == tela(&a, id, AGULHA, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, LAGRIMA, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (9, 312));
    }

    #[test]
    fn arremesso_todas_as_fichas_e_convivencia_com_toss() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(ARREMESSO, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO | TEMPESTADE | TREMAR | LAGRIMA));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(50))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_ARREMESSO.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_ARREMESSO {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((30..=31).contains(&n) && (48..=51).contains(&clipe));
            let tempo = 0.8 * 10. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.arremesso.get().is_none());
            let ataque = tela(&a, id, ARREMESSO, tempo);
            let f = m.arremesso.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("ARR1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, ARREMESSO, 0.)
                || tela(&a, id, ARREMESSO, 0.4) != ataque, "Poop Spd Toss imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(54)) {
                let outro = tela(&a, id, TOSS, tempo);
                assert!(ataque == tela(&a, id, ARREMESSO, tempo));
                assert!(outro == tela(&a, id, TOSS, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, ARREMESSO, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (4, 122));
    }

    #[test]
    fn aurora_todas_as_fichas_e_convivencia_com_agulha() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(AURORA, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO | TEMPESTADE | TREMAR | LAGRIMA | ARREMESSO));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(22))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_AURORA.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_AURORA {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((61..=71).contains(&n) && (47..=54).contains(&clipe));
            let tempo = 0.8 * 29. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.aurora.get().is_none());
            let ataque = tela(&a, id, AURORA, tempo);
            let f = m.aurora.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("AUR1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, AURORA, 0.)
                || tela(&a, id, AURORA, 0.4) != ataque, "Aurora Freeze imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(19)) {
                let outro = tela(&a, id, AGULHA, tempo);
                assert!(ataque == tela(&a, id, AURORA, tempo));
                assert!(outro == tela(&a, id, AGULHA, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, AURORA, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (9, 593));
    }

    #[test]
    fn meltdown_todas_as_fichas_e_convivencia_com_monte() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(MELTDOWN, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO | TEMPESTADE | TREMAR | LAGRIMA | ARREMESSO | AURORA));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(7))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_MELTDOWN.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_MELTDOWN {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((49..=86).contains(&n) && (46..=53).contains(&clipe));
            let tempo = 0.8 * 29. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.meltdown.get().is_none());
            let ataque = tela(&a, id, MELTDOWN, tempo);
            amostras += n;
            if matches!(id, 136 | 174) {
                let g = golpe_monte(id, 7).unwrap();
                assert_eq!((g.clipe as u32, g.canal, g.inicio, g.ultimo as usize + 1),
                           (clipe, 1, 0, n));
                assert!(m.meltdown.get().is_none());
                let monte = m.monte.get().and_then(Option::as_ref).unwrap();
                assert!(monte.quadros[1] >= n);
                for t in [0., tempo, 0.4, 0.8] {
                    assert!(tela(&a, id, MELTDOWN, t) == tela(&a, id, g.clipe, t));
                }
                assert!(ataque != tela(&a, id, MELTDOWN, 0.));
                assert!(comum == tela(&a, id, 2, tempo));
                continue;
            }
            let f = m.meltdown.get().and_then(Option::as_ref)
                .unwrap_or_else(|| panic!("MEL1 ausente para {id}"));
            assert_eq!(f.quadros, [0, 0, n]);
            assert_eq!(f.poses.len(), n * m.partes.len());
            for q in 0..n {
                let t = q as f32 / (n - 1) as f32;
                assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
            }
            for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                assert!(pose.matriz.iter().all(|v| v.is_finite()));
                assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
            }
            extras += 1;
            assert!(ataque != tela(&a, id, MELTDOWN, 0.)
                || tela(&a, id, MELTDOWN, 0.4) != ataque, "Meltdown imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(4)) {
                let outro = tela(&a, id, MAGMA, tempo);
                assert!(ataque == tela(&a, id, MELTDOWN, tempo));
                assert!(outro == tela(&a, id, MAGMA, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, MELTDOWN, tempo));
        }
        assert_eq!((extras, amostras), (9, 706));
    }

    #[test]
    fn guindaste_todas_as_fichas_e_convivencia_com_meltdown() {
        let a = Atores::carregar(Path::new("recursos"));
        let dados: serde_json::Value = serde_json::from_str(
            include_str!("../recursos/dados/combate.json")
        ).unwrap();
        assert!(!matches!(GUINDASTE, CHUTE | FERRAO | MEGATON | ESTATUA | MEGALO | ODOR | AGUA | MAGMA | PERFUME | TOSS | NUVEM | GIGA | INVERNO | VENTO | GIRO | AGULHA | MERGULHO | FEIXE | FURACAO | LASER | ESTATICA | VENENO | TEMPESTADE | TREMAR | LAGRIMA | ARREMESSO | AURORA | MELTDOWN));
        let usuarios: Vec<_> = dados["especies"].as_array().unwrap().iter().enumerate()
            .filter_map(|(id, ficha)| {
                let slot = ficha["golpes"].as_array()?.iter().position(|v| v.as_u64() == Some(24))?;
                Some((id as u32, 46 + slot as u32))
            }).collect();
        assert_eq!(usuarios, CLIPES_GUINDASTE.map(|[id, clipe, _]| (id, clipe)));
        let (mut extras, mut amostras) = (0, 0);
        for [id, clipe, n] in CLIPES_GUINDASTE {
            let n = n as usize;
            let m = a.obter(id).unwrap();
            assert!((41..=61).contains(&n) && (46..=54).contains(&clipe));
            let tempo = 0.8 * 20. / (n - 1) as f32;
            let comum = tela(&a, id, 2, tempo);
            assert!(m.guindaste.get().is_none());
            let ataque = tela(&a, id, GUINDASTE, tempo);
            if clipe == 46 {
                assert!(matches!(id, 161));
                assert!(m.guindaste.get().is_none());
                assert_eq!(m.quadros[2], n);
                assert!(comum == ataque);
                for q in 0..n {
                    let t = 0.8 * q as f32 / (n - 1) as f32;
                    assert!(tela(&a, id, GUINDASTE, t) == tela(&a, id, 2, t));
                }
            } else {
                let f = m.guindaste.get().and_then(Option::as_ref)
                    .unwrap_or_else(|| panic!("PCR1 ausente para {id}"));
                assert_eq!(f.quadros, [0, 0, n]);
                assert_eq!(f.poses.len(), n * m.partes.len());
                for q in 0..n {
                    let t = q as f32 / (n - 1) as f32;
                    assert!((f.quadro(2, t) - q as f32).abs() < 0.0001);
                }
                for (pose, parte) in f.poses.iter().zip(m.partes.iter().cycle()) {
                    assert!(pose.matriz.iter().all(|v| v.is_finite()));
                    assert_eq!(pose.pele.len(), parte.poses[0].pele.len());
                }
                extras += 1;
            }
            assert!(ataque != tela(&a, id, GUINDASTE, 0.)
                || tela(&a, id, GUINDASTE, 0.4) != ataque, "Power Crane imóvel em {id}");
            if dados["especies"][id as usize]["golpes"].as_array().unwrap().iter().any(|v| v.as_u64() == Some(7)) {
                let outro = tela(&a, id, MELTDOWN, tempo);
                assert!(ataque == tela(&a, id, GUINDASTE, tempo));
                assert!(outro == tela(&a, id, MELTDOWN, tempo));
            }
            assert!(comum == tela(&a, id, 2, tempo));
            assert!(ataque == tela(&a, id, GUINDASTE, tempo));
            amostras += n;
        }
        assert_eq!((extras, amostras), (8, 527));
    }
}
