// ED2 e EDR do disco USA, extraídos por exportar-filmes.py.
// O relógio principal é o contador de amostras XA no mixer local.
// Só o índice, um quadro e buffers de conversão ficam na memória.
mod final_str {
    use crate::{
        som::Som,
        tela::{Tela, H, LIGHT, MINT, SUN, W, WHITE},
    };
    use std::{
        fs::File,
        io::{Read, Seek, SeekFrom},
        path::{Path, PathBuf},
        sync::{
            atomic::{AtomicU32, Ordering},
            Arc,
        },
    };
    const L: usize = 320;
    const A: usize = 176;
    const Y: usize = L * A;
    const TAM: usize = Y + Y / 2;
    const AMOSTRAS: u32 = 1260; // XA a 37.800 Hz, 30 imagens/s
    const FALTA: f32 = 8.;

    struct Video {
        arquivo: File,
        blocos: Vec<(u32, u32)>,
        ultimo: u32,
        entrada: Vec<u8>,
        yuv: Vec<u8>,
        pixels: Vec<u32>,
    }

    fn u32le(b: &[u8]) -> u32 {
        u32::from_le_bytes(b[..4].try_into().unwrap())
    }
    impl Video {
        fn abrir(p: &Path, n: usize) -> Option<Self> {
            let mut arquivo = File::open(p).ok()?;
            let tamanho = arquivo.metadata().ok()?.len();
            let mut header = [0; 8];
            arquivo.read_exact(&mut header).ok()?;
            if &header[..4] != b"DVC1" || u32le(&header[4..]) as usize != n {
                return None;
            }
            let mut idx = vec![0; n * 8];
            arquivo.read_exact(&mut idx).ok()?;
            let mut fim = 8 + idx.len() as u64;
            let mut blocos = Vec::with_capacity(n);
            for b in idx.chunks_exact(8) {
                let pos = u32le(b);
                let tam = u32le(&b[4..]);
                let bloco = (pos, tam);
                if blocos.last() != Some(&bloco) {
                    if pos as u64 != fim || tam == 0 || tam as usize > TAM + 512 {
                        return None;
                    }
                    fim += u64::from(tam);
                }
                blocos.push(bloco);
            }
            if fim != tamanho {
                return None;
            }
            let mut video = Self {
                arquivo,
                blocos,
                ultimo: 0,
                entrada: Vec::with_capacity(TAM + 512),
                yuv: vec![0; TAM],
                pixels: vec![0; Y],
            };
            video.ler(0)?;
            Some(video)
        }
        fn ler(&mut self, n: usize) -> Option<()> {
            let &(pos, tam) = self.blocos.get(n)?;
            if self.ultimo == pos {
                return Some(());
            }
            self.arquivo.seek(SeekFrom::Start(pos as u64)).ok()?;
            self.entrada.resize(tam as usize, 0);
            self.arquivo.read_exact(&mut self.entrada).ok()?;
            let mut z = flate2::read::ZlibDecoder::new(self.entrada.as_slice());
            z.read_exact(&mut self.yuv).ok()?;
            // Exigir fim do fluxo e a soma de controle do zlib, sem expandir
            // mais do que o tamanho YUV esperado.
            if z.read(&mut [0u8; 1]).ok()? != 0 {
                return None;
            }
            let yuv = &self.yuv;
            let cor = |n: i32| n.clamp(0, 255) as u32;
            for (i, out) in self.pixels.iter_mut().enumerate() {
                let c = (i / L / 2) * (L / 2) + (i % L) / 2;
                let y = yuv[i] as i32;
                let u = yuv[Y + c] as i32 - 128;
                let v = yuv[Y + Y / 4 + c] as i32 - 128;
                *out = cor(y + ((359 * v + 128) >> 8)) << 16
                    | cor(y - ((88 * u + 183 * v + 128) >> 8)) << 8
                    | cor(y + ((454 * u + 128) >> 8));
            }
            self.ultimo = pos;
            Some(())
        }
        fn pintar(&self, t: &mut Tela) {
            // 4×, um único passo por linha e repetição sem distorcer a imagem.
            let topo = (H - A * 4) / 2;
            t.px[..topo * W].fill(0);
            t.px[(topo + A * 4) * W..].fill(0);
            for (n, linha) in self.pixels.chunks_exact(L).enumerate() {
                let inicio = (topo + 4 * n) * W;
                for (out, cor) in t.px[inicio..inicio + W].chunks_exact_mut(4).zip(linha) {
                    out.fill(*cor);
                }
                t.px.copy_within(inicio..inicio + W, inicio + W);
                t.px.copy_within(inicio..inicio + 2 * W, inicio + 2 * W);
            }
        }
    }

    pub struct Filme {
        edr: bool,
        total: usize,
        video: Option<Video>,
        som: Option<PathBuf>,
        relogio: Option<Arc<AtomicU32>>,
        anterior: u32,
        inativo: f32,
        tempo: f64,
    }

    impl Filme {
        pub(super) fn novo(pasta: &Path, edr: bool) -> Self {
            let (nome, total) = if edr { ("EDR", 3452) } else { ("ED2", 2652) };
            let video = Video::abrir(&pasta.join(format!("{nome}.dvc")), total);
            let som = video.as_ref().map(|_| pasta.join(format!("{nome}.pcm")));
            Self {
                edr,
                total,
                video,
                som,
                relogio: None,
                anterior: 0,
                inativo: 0.,
                tempo: 0.,
            }
        }
        pub(crate) fn faixa(&self) -> u8 {
            if self.relogio.is_some() {
                crate::som::VITROLA
            } else {
                4
            }
        }
        fn indice(&mut self, dt: f32) -> usize {
            if let Some(relogio) = &self.relogio {
                let amostras = relogio.load(Ordering::Relaxed);
                if amostras != self.anterior {
                    self.anterior = amostras;
                    self.inativo = 0.;
                } else {
                    self.inativo += dt;
                }
                // Se o dispositivo foi removido, terminar o vídeo com o relógio do jogo.
                if self.inativo < 0.35 {
                    self.tempo = amostras as f64 / 37800.;
                    return (amostras / AMOSTRAS) as usize;
                }
                self.relogio = None;
            }
            self.tempo += f64::from(dt);
            (self.tempo * 30.) as usize
        }
        pub(super) fn avancar(&mut self, dt: f32, s: &mut Som, t: &mut f32) -> bool {
            if let Some(caminho) = self.som.take() {
                self.relogio = s.iniciar_filme(&caminho, self.total * AMOSTRAS as usize);
            }
            let indice = self.indice(dt);
            *t = self.tempo as f32;
            if let Some(v) = &mut self.video {
                if indice >= self.total {
                    return false;
                }
                if v.ler(indice).is_some() {
                    return true;
                }
                self.relogio = None;
                s.musica(4);
                self.video = None;
                self.tempo = 0.;
            }
            self.tempo < FALTA as f64
        }
        pub(super) fn tela(&self, t: &mut Tela) {
            if let Some(video) = &self.video {
                video.pintar(t);
                if self.tempo < 2.5 {
                    t.caixa(1000, 638, 234, 47, 14, 0x091b31, 210);
                    t.centro(1117, 662, "X   Avançar", 21, WHITE);
                }
                return;
            }
            // Instalação sem os STR. A conclusão e os prêmios continuam disponíveis.
            for (i, linha) in t.px.chunks_exact_mut(W).enumerate() {
                let cor = crate::tela::lerp(0x051124, 0x11395b, (i * 256 / H) as u32);
                linha.fill(cor);
            }
            for n in 0..64i32 {
                let x = (n * 193 + 61) % 1280;
                let y = (n * n * 107 + 36) % 710;
                let r = 2 + n % 4;
                if !(287..995).contains(&x) || !(165..535).contains(&y) {
                    t.caixa(x, y, r, r, r / 2, MINT, 90);
                }
            }
            t.centro(640, 210, "D I G I M O N   W O R L D", 29, SUN);
            t.centro(
                640,
                300,
                if self.edr {
                    "A paz voltou à ilha"
                } else {
                    "De volta à Cidade Arquivo"
                },
                56,
                WHITE,
            );
            t.centro(640, 385, "Produção original   •   BANDAI", 24, MINT);
            t.centro(
                640,
                479,
                if self.edr {
                    "Créditos em vídeo indisponíveis"
                } else {
                    "Vídeo de retorno indisponível"
                },
                19,
                LIGHT,
            );
            t.centro(
                640,
                615,
                if self.edr {
                    "X   Voltar ao título"
                } else {
                    "X   Continuar"
                },
                22,
                WHITE,
            );
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;
        #[test]
        fn quadro_obedece_ao_pcm_e_recupera_quando_o_dispositivo_para() {
            let mut v = Filme::novo(Path::new("ausente"), true);
            let rel = Arc::new(AtomicU32::new(0));
            v.relogio = Some(rel.clone());
            for (n, esperado) in [
                (0, 0),
                (1259, 0),
                (1260, 1),
                (1260 * 2202, 2202),
                (1260 * 3452 - 1, 3451),
                (1260 * 3452, 3452),
            ] {
                rel.store(n, Ordering::Relaxed);
                assert_eq!(v.indice(0.05), esperado);
            }
            assert!(v.indice(0.5) > 3452);
            assert!(v.relogio.is_none());
        }
        #[test]
        fn filmes_reproduzem_todos_os_quadros_sem_pular_o_retorno() {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos/desfecho");
            let mut tela = Tela::nova();
            for (nome, total) in [("EDR", 3452), ("ED2", 2652)] {
                let arquivo = dir.join(format!("{nome}.dvc"));
                if !arquivo.is_file() {
                    continue; // instalação opcional, coberta no teste sem recursos
                }
                let mut v = Video::abrir(&arquivo, total).expect("filme local");
                let inicio = std::time::Instant::now();
                let mut ultimo = 0;
                let mut distintos = 0;
                for n in 0..total {
                    v.ler(n).unwrap_or_else(|| panic!("{nome} interrompido no quadro {n}"));
                    v.pintar(&mut tela);
                    assert_eq!(tela.px[W * (H / 2) + W / 2], v.pixels[L * (A / 2) + L / 2]);
                    if v.ultimo != ultimo {
                        distintos += 1;
                        ultimo = v.ultimo;
                    }
                    if matches!(n, 210 | 800 | 1600 | 2400) {
                        if let Some(destino) = std::env::var_os("DW_FOTOS_CAMPANHA") {
                            tela.salvar(&Path::new(&destino).join(format!("fim-{nome}-{n}.png")));
                        }
                    }
                }
                assert!(distintos > 1);
                assert!(v.ler(total).is_none());
                println!("{nome}: {total} quadros exibidos sem espera, {distintos} blocos, {:.3} s.", inicio.elapsed().as_secs_f64());
            }
        }

        #[test]
        fn filmes_locais_com_e_sem_recursos() {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos/desfecho");
            let mut s = Som::silencioso();
            for (nome, n) in [("EDR", 3452usize), ("ED2", 2652)] {
                let mut f = Filme::novo(&dir.join("ausente"), nome == "EDR");
                let mut tempo = 0.;
                assert!(f.video.is_none() && f.avancar(0.05, &mut s, &mut tempo));
                assert!(!f.avancar(8., &mut s, &mut tempo));
                let p = dir.join(format!("{nome}.dvc"));
                if p.is_file() {
                    let mut v = Video::abrir(&p, n).expect("filme local inválido");
                    for i in [0, n / 2, n - 1, 1] {
                        assert_eq!(v.ler(i), Some(()));
                    }
                    assert_eq!(v.ler(n), None);
                    assert!(
                        v.entrada.capacity() + v.yuv.capacity() + 4 * v.pixels.capacity() < 500_000
                    );
                }
            }
        }
    }
}
pub use final_str::Filme;

pub(crate) fn filme_desfecho(j: &crate::jogo::Jogo) -> bool {
    matches!(
        j.f.campanha.fala_desfecho(),
        Some((CenaDesfecho::Despedida, 9) | (CenaDesfecho::Volta, 5))
    )
}
pub(crate) fn tela_filme(t: &mut crate::tela::Tela, j: &crate::jogo::Jogo) -> bool {
    if let Some(f) = &j.pc.filme {
        f.tela(t);
        true
    } else {
        false
    }
}
