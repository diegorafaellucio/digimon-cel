//! Navegação do passeio. A posição usada pelo jogo é o ponto de apoio dos
//! pés sobre a arte em pixels lógicos. A projeção do chão é uma homografia.
use crate::paisagem::Surface;
use std::path::Path;

type Ponto = (f32, f32);
#[derive(Clone, Copy, Debug)]
pub struct Saida {
    pub x: f32,
    pub y: f32,
    pub destino: usize,
    pub chegada: Ponto,
    pub gatilho: u8,
}

pub struct Area {
    pub id: usize,
    pub codigo: String,
    pub largura: usize,
    pub altura: usize,
    pub saidas: Vec<Saida>,
    inicio: Ponto,
    entradas: [Ponto; 10],
    matriz: [f32; 9],
    inversa: [f32; 9],
    piso: Vec<u8>,
}

fn aplicar(h: &[f32; 9], x: f32, y: f32) -> Ponto {
    let z = h[6] * x + h[7] * y + h[8];
    (
        (h[0] * x + h[1] * y + h[2]) / z,
        (h[3] * x + h[4] * y + h[5]) / z,
    )
}

impl Area {
    /// O ponto 50,50 é a origem do mundo. As células da grade são
    /// intervalos semiabertos. A linha cresce para o sul e a coluna a leste.
    pub fn projetar(&self, col: f32, lin: f32) -> Ponto {
        aplicar(&self.matriz, col, lin)
    }
    pub fn grade(&self, x: f32, y: f32) -> Option<Ponto> {
        let (c, r) = aplicar(&self.inversa, x, y);
        ((0.0..100.0).contains(&c) && (0.0..100.0).contains(&r)).then_some((c, r))
    }
    pub fn celula(&self, x: f32, y: f32) -> u8 {
        let Some((c, r)) = self.grade(x, y) else {
            return 128;
        };
        self.piso[r as usize * 100 + c as usize]
    }
    pub fn livre(&self, x: f32, y: f32) -> bool {
        x >= 4.
            && y >= 4.
            && x < self.largura as f32 - 4.
            && y < self.altura as f32 - 4.
            && self.celula(x, y) != 128
    }
    pub fn inicio(&self) -> Ponto {
        self.inicio
    }
    pub fn spawn(&self, n: usize) -> Option<Ponto> {
        // Três voos terminam na origem do MAP. O extrator de pontos
        // comuns descarta a entrada 9 por conter coordenadas nulas.
        if n==9 && matches!(self.id,79|93|119) {
            let p=self.projetar(50.,50.);
            return self.livre(p.0,p.1).then_some(p);
        }
        // Os eventos 98/51 e 101/54 apontam para as entradas 1 e 2
        // que o MAP de ICSA01 deixa vazias. Chegar diante da estátua.
        if self.id == 97 && matches!(n, 1 | 2) && self.livre(350., 184.) {
            return Some((350., 184.));
        }
        // A vila do PC compõe TWNA02–13 em TWNA01. O cais da balsa
        // usa a entrada 6 da variante com Whamon (TWNA02).
        if self.id == 204 && n == 6 && self.livre(568.262, 262.) {
            return Some((568.262, 262.));
        }
        self.entradas
            .get(n)
            .copied()
            .filter(|&(x, y)| self.livre(x, y))
    }
    /// Aceitar tanto o trecho inteiro da passagem quanto o ponto marcado.
    /// Algumas passagens originais só eram acionadas fora da área visível.
    pub fn saida(&self, x: f32, y: f32) -> Option<Saida> {
        if !self.livre(x, y) {
            return None;
        }
        let k = self.celula(x, y);
        let dist = |s: &Saida| (x - s.x).powi(2) + (y - s.y).powi(2);
        self.saidas
            .iter()
            .find(|s| s.gatilho == k)
            .or_else(|| {
                self.saidas
                    .iter()
                    .filter(|s| dist(s) <= 16. * 16.)
                    .min_by(|a, b| dist(a).total_cmp(&dist(b)))
            })
            .copied()
    }
    /// Escala local em pixels do fundo por 100 unidades originais.
    pub fn escala(&self, x: f32, y: f32) -> f32 {
        let Some((a, b)) = self.grade(x, y) else {
            return 12.;
        };
        let (p, q) = self.projetar(a + 1., b);
        let (r, s) = self.projetar(a, b + 1.);
        ((p - x).hypot(q - y).max((r - x).hypot(s - y))).clamp(2., 50.)
    }
    fn plano(&self, dir: &Path) -> Option<Vec<u8>> {
        let caminho = dir.join("ilha").join(format!("{}.png", self.codigo));
        let png = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(caminho).ok()?));
        let mut img = png.read_info().ok()?;
        let info = img.info();
        if info.width as usize != self.largura
            || info.height as usize != self.altura
            || info.bit_depth != png::BitDepth::Eight
            || info.color_type != png::ColorType::Grayscale
        {
            return None;
        }
        let mut plano = vec![0; self.largura * self.altura];
        img.next_frame(&mut plano).ok()?;
        Some(plano)
    }
    pub fn superficie(&self, dir: &Path) -> Option<Surface> {
        let mut m = crate::atlas::render(
            &dir.join("atlas").join(format!("{}.png", self.codigo)),
            &self.codigo,
        )?;
        if m.w != 4 * self.largura || m.h != 4 * self.altura {
            return None;
        }
        // As alturas usadas para iluminar o relevo não ocluem personagens.
        // Só os planos do próprio MAP com máscara verificada entram no Z.
        m.altura.resize(m.w * m.h, 0);
        if let Some(plano) = self.plano(dir) {
            for (origem, linhas) in plano
                .chunks_exact(self.largura)
                .zip(m.altura.chunks_exact_mut(m.w * 4))
            {
                let (linha, resto) = linhas.split_at_mut(m.w);
                for (pix, &z) in linha.chunks_exact_mut(4).zip(origem) {
                    pix.fill(z);
                }
                for outra in resto.chunks_exact_mut(m.w) {
                    outra.copy_from_slice(linha);
                }
            }
        }
        Some(m)
    }
}

#[derive(Default)]
pub struct Ilha {
    areas: Vec<Area>,
}
impl Ilha {
    pub fn nova(dir: &Path) -> Self {
        std::fs::read(dir.join("ilha/rotas.bin"))
            .ok()
            .and_then(|b| Self::ler(&b))
            .unwrap_or_default()
    }
    pub fn area(&self, id: usize) -> Option<&Area> {
        self.areas.iter().find(|a| a.id == id)
    }
    pub fn por_codigo(&self, codigo: &str) -> Option<&Area> {
        self.areas.iter().find(|a| a.codigo == codigo)
    }
    pub fn areas(&self) -> impl ExactSizeIterator<Item = &Area> {
        self.areas.iter()
    }
    fn ler(data: &[u8]) -> Option<Self> {
        let mut arq = Leitor(data);
        if &arq.ler::<4>()? != b"DWI1" {
            return None;
        }
        let total = arq.u16()?;
        if total > 257 {
            return None;
        }
        let mut areas = Vec::with_capacity(total);
        for _ in 0..total {
            let id = arq.u16()?;
            let largura = arq.u16()?;
            let altura = arq.u16()?;
            let nome = arq.ler::<12>()?;
            let codigo = std::str::from_utf8(&nome)
                .ok()?
                .trim_end_matches('\0')
                .to_owned();
            if codigo.is_empty()
                || !codigo
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            {
                return None;
            }
            let matriz = arq.matriz()?;
            let inversa = arq.matriz()?;
            let inicio = arq.pos()?;
            let mut entradas = [(0., 0.); 10];
            for p in &mut entradas {
                *p = arq.pos()?;
            }
            let piso = arq.ler::<10000>()?.to_vec();
            let mut saidas = Vec::new();
            for _ in 0..arq.ler::<1>()?[0] {
                let (x, y) = arq.pos()?;
                saidas.push(Saida {
                    x,
                    y,
                    destino: arq.u16()?,
                    chegada: arq.pos()?,
                    gatilho: arq.ler::<1>()?[0],
                });
            }
            areas.push(Area {
                id,
                codigo,
                largura,
                altura,
                matriz,
                inversa,
                entradas,
                piso,
                saidas,
                inicio,
            });
        }
        // A vila unificada já mostra o banco. Em TWNA01 a calçada inteira
        // está bloqueada. Só a faixa diante da porta vem de TWNA02, que
        // usa exatamente a mesma câmera e inclui o gatilho 113.
        if let Some(banco) = areas.iter().find(|a| a.id == 168) {
            let matriz = banco.matriz;
            let entrada = banco.entradas[3];
            let calcada: Vec<_> = (61..=68)
                .flat_map(|y| (36..=42).map(move |x| 100 * y + x))
                .filter_map(|i| matches!(banco.piso[i], 0 | 113).then_some((i, banco.piso[i])))
                .collect();
            if let Some(vila) = areas.iter_mut().find(|a| a.id == 204 && a.matriz == matriz) {
                for (i, c) in calcada {
                    if vila.piso[i] == 128 {
                        vila.piso[i] = c;
                    }
                }
                vila.entradas[3] = entrada;
            }
        }
        completar_frzl15(&mut areas);
        arq.0.is_empty().then_some(Self { areas })
    }
}
// O corte para uma componente em rotas.bin reteve a parte de Penguinmon.
// FRZL15.MAP também traz um piso ao sul, com entrada 1, ligado a
// FRZL13.MAP porta 113. Os dois caminhos não atravessam a água entre si.
fn completar_frzl15(areas: &mut [Area]) {
    let Some(praia) = areas.iter_mut().find(|a| a.id == 134 && a.codigo == "FRZL15") else {
        return;
    };
    // Linhas 53..=68, colunas 35 e 36 são a saída 111 e, de 37 até a
    // coluna indicada, piso 0. Em 61 e 69..=73 há mais seis faixas.
    let borda = [41,42,42,42,42,43,43,44,45,53,53,53,56,58,58,58];
    for (i, fim) in borda.into_iter().enumerate() {
        let ini = (53+i)*100;
        praia.piso[ini+35..=ini+36].fill(111);
        praia.piso[ini+37..=ini+fim].fill(0);
    }
    for (y, x0, x1) in [(61,49,52),(69,42,58),(70,45,58),(71,47,56),(72,49,53),(73,51,53)] {
        praia.piso[100*y+x0..=100*y+x1].fill(0);
    }
    let sul = praia.projetar(39.79, 64.88); // FRZL15 entrada 1 (-1021, -1488)
    praia.entradas[1] = sul;
    // A linha do gatilho 111 só projeta abaixo de y=258, além do recorte
    // de 256 px. Alcançar o marcador pela mesma faixa da margem, como
    // nas outras portas fora da imagem. Não se muda a grade da água.
    let volta = praia.projetar(38.5, 66.5);
    let Some(lago) = areas.iter_mut().find(|a| a.id == 132 && a.codigo == "FRZL13") else {
        return;
    };
    let norte = lago.entradas[3]; // FRZL13 entrada 3 (1429, -1412)
    let ida = lago.projetar(67.5, 59.5);
    if !lago.saidas.iter().any(|s| s.gatilho == 113) {
        lago.saidas.push(Saida { x:ida.0, y:ida.1, destino:134, chegada:sul, gatilho:113 });
    }
    if let Some(praia) = areas.iter_mut().find(|a| a.id == 134 && a.codigo == "FRZL15") {
        if !praia.saidas.iter().any(|s| s.gatilho == 111) {
            praia.saidas.push(Saida { x:volta.0, y:volta.1, destino:132, chegada:norte, gatilho:111 });
        }
    }
}

struct Leitor<'a>(&'a [u8]);
impl Leitor<'_> {
    fn ler<const N: usize>(&mut self) -> Option<[u8; N]> {
        let p = self.0.get(..N)?.try_into().ok()?;
        self.0 = &self.0[N..];
        Some(p)
    }
    fn u16(&mut self) -> Option<usize> {
        Some(u16::from_le_bytes(self.ler()?) as usize)
    }
    fn f32(&mut self) -> Option<f32> {
        let v = f32::from_le_bytes(self.ler()?);
        v.is_finite().then_some(v)
    }
    fn pos(&mut self) -> Option<Ponto> {
        Some((self.f32()?, self.f32()?))
    }
    fn matriz(&mut self) -> Option<[f32; 9]> {
        let mut m = [0.; 9];
        for p in &mut m {
            *p = self.f32()?
        }
        Some(m)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn dir() -> std::path::PathBuf {
        Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos")
    }
    #[test]
    fn praca_24_estados_das_fachadas() {
        let ilha=Ilha::nova(&dir());
        let mut indices=std::collections::BTreeSet::new();
        for id in 180..=203 {
            let a=ilha.area(id).unwrap();
            // TWNB20 usa o código 81 na borda SUL. Só a faixa norte de
            // 59 células representa a barraca. O número isolado é ambíguo.
            let banca=a.piso.iter().take(3000).filter(|&&v|v==81).count()==59;
            let i=crate::atlas::indice_malha(&a.codigo).unwrap();
            assert_eq!(i,crate::paisagem::praca(a.piso.contains(&56),a.piso.contains(&54),
                a.piso.contains(&57),a.piso.contains(&55),banca),"{}",a.codigo);
            assert!(indices.insert(i),"malha repetida em {}",a.codigo);
        }
        assert_eq!(indices.len(),24);
    }
    #[test]
    fn mojya_duas_entradas_distintas_em_frzl15() {
        let ilha=Ilha::nova(&dir());
        let lago=ilha.area(132).unwrap();
        let praia=ilha.area(134).unwrap();
        assert_eq!(praia.piso.iter().filter(|&&x|x==111).count(),32);
        assert_eq!((53..=73).flat_map(|y|(35..=58).map(move|x|y*100+x))
            .filter(|&k|praia.piso[k]==0).count(),250);
        for (gatilho,indice,retorno,spawn) in [(113,1,111,3),(114,0,110,4)] {
            let ida=lago.saidas.iter().find(|s|s.gatilho==gatilho).unwrap();
            let volta=praia.saidas.iter().find(|s|s.gatilho==retorno).unwrap();
            assert_eq!((ida.destino,volta.destino),(134,132));
            assert_eq!(lago.saida(ida.x,ida.y).unwrap().gatilho,gatilho);
            assert_eq!(praia.saida(volta.x,volta.y).unwrap().gatilho,retorno);
            for (a,chegada,i) in [(praia,ida.chegada,indice),(lago,volta.chegada,spawn)] {
                let (x,y)=chegada;
                assert!(a.livre(x,y) && a.saida(x,y).is_none());
                let (x0,y0)=a.spawn(i).unwrap();
                if gatilho==113 {
                    assert!((x-x0).hypot(y-y0)<0.01);
                }
            }
        }
        let (x,y)=praia.spawn(1).unwrap();
        assert!((x-622.584).hypot(y-243.263)<0.01);
        assert!(praia.livre(x,y-24.));
        assert_eq!(praia.saida(x+52.,y-4.).unwrap().gatilho,111);
    }

    #[test]
    fn transporte() {
        let ilha = Ilha::nova(&dir());
        assert_eq!(ilha.areas().len(), 242);
        let mut portais = 0;
        let mut retornos = 0;
        for m in ilha.areas() {
            let (x, y) = m.inicio();
            assert!(m.livre(x, y), "início {}", m.codigo);
            assert!(m.saida(x, y).is_none(), "início em saída {}", m.codigo);
            let (c, r) = m.grade(x, y).unwrap();
            let (u, v) = m.projetar(c, r);
            assert!((u - x).hypot(v - y) < 0.01);
            assert_eq!(ilha.por_codigo(&m.codigo).unwrap().id, m.id);
            for saida in &m.saidas {
                portais += 1;
                let s = m.saida(saida.x, saida.y).unwrap();
                assert_eq!(
                    s.destino, saida.destino,
                    "marcador {} {}",
                    m.codigo, saida.gatilho
                );
                let destino = ilha.area(s.destino).unwrap();
                let (x, y) = s.chegada;
                assert!(
                    destino.livre(x, y),
                    "chegada {} {}",
                    m.codigo,
                    destino.codigo
                );
                if destino.saida(x, y).is_some() {
                    retornos += 1;
                    println!("retorno imediato {} {}", m.codigo, destino.codigo);
                }
                assert!(destino.saidas.iter().any(|r| r.destino == m.id));
            }
        }
        assert!(portais > 300);
        assert_eq!(retornos, 0);
        assert!(ilha
            .area(204)
            .unwrap()
            .saidas
            .iter()
            .any(|s| s.destino == 180));
        println!("{portais} saídas verificadas.");
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore)]
    fn caminhos_ate_os_portais() {
        // Quatro direções. Um passo de um pixel equivale a menos de um
        // quadro de caminhada. Não permite cortar quinas na diagonal.
        let ilha = Ilha::nova(&dir());
        let mut total = 0;
        let mut falhas = 0;
        let mut menor = usize::MAX;
        for m in ilha.areas() {
            let w = m.largura;
            let mut piso = vec![false; w * m.altura];
            for (j, v) in piso.iter_mut().enumerate() {
                *v = m.livre((j % w) as f32 + 0.5, (j / w) as f32 + 0.5);
            }
            let chave = |(x, y): (f32, f32)| y as usize * w + x as usize;
            let start = chave(m.inicio());
            assert!(piso[start], "{}", m.codigo);
            let mut fila = vec![start];
            piso[start] = false;
            // As duas partes da enseada não se comunicam sobre a água.
            // A entrada sul é verificada também pelo teste de campanha.
            if m.id == 134 {
                let sul = chave(m.spawn(1).unwrap());
                assert!(piso[sul]);
                piso[sul] = false;
                fila.push(sul);
            }
            let mut atual = 0;
            while atual < fila.len() {
                let a = fila[atual];
                atual += 1;
                for k in [a - 1, a + 1, a - w, a + w] {
                    if piso[k] {
                        fila.push(k);
                        piso[k] = false;
                    }
                }
            }
            menor = menor.min(fila.len());
            let atinge = |p| {
                let k = chave(p);
                fila.contains(&k)
            };
            for s in &m.saidas {
                total += 1;
                if !atinge((s.x, s.y)) {
                    falhas += 1;
                    println!("saída {} {}", m.codigo, s.gatilho);
                }
            }
            for a in ilha.areas() {
                for s in a.saidas.iter().filter(|s| s.destino == m.id) {
                    if !atinge(s.chegada) {
                        falhas += 1;
                        println!("entrada {} {}", m.codigo, s.gatilho);
                    }
                }
            }
        }
        println!("{total} saídas; menor área com {menor} pixels acessíveis.");
        assert_eq!(falhas, 0);
    }
    #[test]
    #[cfg_attr(debug_assertions, ignore)]
    fn superficies() {
        let dir = dir();
        let ilha = Ilha::nova(&dir);
        let mut t = crate::tela::Tela::nova();
        let mut n = 0;
        for m in ilha.areas() {
            let fundo = m.superficie(&dir).unwrap();
            if crate::atlas::indice_malha(&m.codigo).is_none() {
                assert!(fundo.terreno, "{}", m.codigo);
            }
            if fundo.altura.iter().any(|&a| a > 0) {
                n += 1;
            }
            let cam = crate::paisagem::Camera::nova(&fundo, m.inicio(), 4.);
            cam.pintar(&fundo, &mut t);
            assert!(t.px.iter().any(|&p| p != 0));
        }
        println!("{n} fundos com oclusão.");
        assert!(n > 100);
    }
}
