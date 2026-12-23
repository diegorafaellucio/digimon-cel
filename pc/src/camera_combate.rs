//! Projeção lógica da luta NTSC. A IA consulta o osso 1 no início do
//! ciclo, antes de caminhar. A resolução da janela do PC não entra na conta.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct Camera {
    pub r: [i32; 9],
    pub t: [i32; 3],
    pub h: i32,
    pub centro: [i32; 2],
}

// Divisão inteira de RTPS, com recíproca aproximada e saturação em 17 bits.
// Trocar por h / z em ponto flutuante muda decisões na borda da caixa.
fn fator(h: i64, z: i64) -> i64 {
    if z <= 0 || h >= 2 * z {
        return 0x1ffff;
    }
    let shift = (z as u16).leading_zeros();
    let d = z << shift;
    let i = (d - 0x7fc0) >> 7;
    let u = ((0x40000 / (0x100 + i) + 1) >> 1).max(0x101);
    let v = (0x2000080 - d * u) >> 8;
    let rec = (0x80 + v * u) >> 8;
    ((rec * (h << shift) + 0x8000) >> 16).min(0x1ffff)
}

impl Camera {
    pub fn mapa(id: usize) -> Option<Self> {
        use std::collections::HashMap;
        static CAMERAS: std::sync::OnceLock<HashMap<usize, Camera>> = std::sync::OnceLock::new();
        CAMERAS
            .get_or_init(|| {
                serde_json::from_str(include_str!("../recursos/dados/cameras-combate.json"))
                    .expect("Câmeras das batalhas")
            })
            .get(&id)
            .copied()
    }

    pub fn projetar(&self, osso: [i32; 3], rolagem: [i32; 2]) -> [i32; 2] {
        let p = osso.map(|v| i64::from(v as i16));
        let coord = |k: usize| {
            let v = (0..3)
                .map(|j| i64::from(self.r[k * 3 + j]) * p[j])
                .sum::<i64>();
            (v >> 12) + i64::from(self.t[k])
        };
        let fator = fator(i64::from(self.h), coord(2).clamp(0, 65535));
        std::array::from_fn(|k| {
            let q = ((coord(k).clamp(-32768, 32767) * fator) >> 16).clamp(-1024, 1023);
            q as i32 + self.centro[k] - rolagem[k]
        })
    }
    // SLUS entityCheckCollision testa os dois cantos do volume contra
    // uma janela maior que a usada na escolha de carga. Um ator levado
    // para fora pode retornar ou andar tangente à borda.
    pub fn passo_valido(&self, de: [i32; 2], para: [i32; 2], raio: i32, rolagem: [i32; 2]) -> bool {
        for (dx, y) in [(-raio, 0), (raio, -200)] {
            let canto = |p: [i32; 2]| self.projetar([p[0] + dx, y, p[1] + raio], rolagem);
            let a = canto(de);
            let b = canto(para);
            for (k, max) in [(0, 300), (1, 220)] {
                if b[k] < 20 && b[k] < a[k] || b[k] > max && b[k] > a[k] {
                    return false;
                }
            }
        }
        true
    }

    // O modo é escolhido uma vez. Fora do centro o jogo não consome
    // o sorteio extra, o que preserva a ordem dos sorteios de técnica.
    pub fn modo(&self, osso: [i32; 3], rolagem: [i32; 2], sortear: impl FnOnce() -> bool) -> u8 {
        if Self::fora(self.projetar(osso, rolagem)) {
            2
        } else {
            u8::from(sortear())
        }
    }
    pub fn fora([x, y]: [i32; 2]) -> bool {
        !(60..=260).contains(&x) || !(40..=200).contains(&y)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const FLORESTA: Camera = Camera {
        r: [4098, 0, 0, 0, 2852, -2962, 0, 2960, 2853],
        t: [0, -8, 9456],
        h: 1511,
        centro: [320, 384],
    };
    #[test]
    fn ponto_no_osso_e_deslocamento_de_camera() {
        let p = FLORESTA.projetar([1588, -100, 1661], [320, 90]);
        assert_eq!(p, [227, 110]);
        assert!(!Camera::fora(p));
        let p = FLORESTA.projetar([1908, -125, 1268], [320, 90]);
        assert_eq!(p, [281, 144]);
        assert!(Camera::fora(p));
        assert_eq!(FLORESTA.projetar([1908, -125, 1268], [300, 80]), [301, 154]);
    }
    #[test]
    fn bordas_inclusivas_da_caixa_de_decisao() {
        for p in [[60, 40], [260, 200], [60, 200], [260, 40]] {
            assert!(!Camera::fora(p));
        }
        for p in [[59, 120], [261, 120], [160, 39], [160, 201]] {
            assert!(Camera::fora(p));
        }
    }
    fn conferir(tabela: &str, escolhas: bool) {
        let mut linhas = tabela.lines();
        let nomes: Vec<_> = linhas.next().unwrap().split('\t').collect();
        let mut fora = Vec::new();
        let mut n = 0;
        for linha in linhas {
            let colunas: Vec<_> = linha.split('\t').collect();
            let ler = |campo: &str| -> i32 {
                let pos = nomes.iter().position(|&nome| nome == campo).unwrap();
                colunas[pos].parse().unwrap()
            };
            let osso = [ler("osso1_x"), ler("osso1_y"), ler("osso1_z")];
            let rolagem = [ler("scroll_x"), ler("scroll_y")];
            let xy = Camera::mapa(109).unwrap().projetar(osso, rolagem);
            let ciclo = ler("ciclo");
            assert_eq!(xy, [ler("tela_x"), ler("tela_y")], "Ciclo {ciclo}");
            assert_eq!(Camera::fora(xy), ler("fora") == 1);
            if escolhas {
                assert_eq!(ciclo + 1, ler("escolha"));
                assert_eq!(Camera::fora(xy), ler("chargeMode") == 2);
                if Camera::fora(xy) {
                    fora.push(ler("escolha"));
                }
            }
            n += 1;
        }
        if escolhas {
            assert_eq!(n, 13);
            assert_eq!(fora, [55, 129]);
        } else {
            assert_eq!(n, 1233); // preparação e 1232 ciclos
        }
    }
    #[test]
    fn treze_decisoes_do_rival() {
        conferir(include_str!("../testes/projecao-escolhas.tsv"), true)
    }
    #[test]
    fn projecao_de_cada_ciclo_da_abertura() {
        conferir(include_str!("../testes/projecao-mayo00.tsv"), false)
    }
    #[test]
    fn carga_maxima_sem_sorteio_na_borda_externa() {
        let sem_sorteio = || panic!("O modo 2 não usa o sorteio de 0 ou 1");
        assert_eq!(FLORESTA.modo([1861, -100, 1678], [320, 90], sem_sorteio), 2);
        assert_eq!(FLORESTA.modo([1933, -125, 1332], [320, 90], sem_sorteio), 2);
        assert_eq!(FLORESTA.modo([1588, -98, 1661], [320, 90], || false), 0);
        assert_eq!(FLORESTA.modo([1588, -98, 1661], [320, 90], || true), 1);
    }
    #[test]
    fn limites_de_marcha_na_praca() {
        let cam = Camera::mapa(109).unwrap();
        let livre = |a, b| cam.passo_valido(a, b, 120, [320, 90]);
        assert!(livre([1934, 1497], [1922, 1423]));
        assert!(livre([1911, 1154], [1909, 1183]));
        assert!(!livre([1911, 1154], [1991, 1154]));
        assert!(livre([1991, 1154], [1911, 1154]));
        assert!(!livre([1991, 1154], [2021, 1154]));
    }
    #[test]
    fn limite_de_profundidade() {
        assert_eq!(fator(1511, 0), 0x1ffff);
        assert_eq!(fator(1511, 755), 0x1ffff);
        assert!(fator(1511, 756) < 0x1ffff);
    }
}
