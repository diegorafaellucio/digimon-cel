//! Tremar, EFE 296. Os mesmos blocos são testados contra os atores e desenhados.
use super::{
    aleatorio_efeito,
    reacao::{angulo, girar},
};

// 0x80122480. A API 19 usa 512 passos com truncamento. O giro do vetor de
// movimento usa a outra tabela, de 4096 passos e arredondamento da API 07.
const QUARTO: [i32; 129] = [
    0, 50, 100, 150, 200, 251, 301, 351, 401, 451, 501, 551, 601, 650, 700, 749, 799, 848, 897,
    946, 995, 1043, 1092, 1140, 1189, 1237, 1284, 1332, 1379, 1427, 1474, 1520, 1567, 1613, 1659,
    1705, 1751, 1796, 1841, 1886, 1930, 1975, 2018, 2062, 2105, 2148, 2191, 2233, 2275, 2317, 2358,
    2399, 2439, 2480, 2519, 2559, 2598, 2637, 2675, 2713, 2750, 2787, 2824, 2860, 2896, 2931, 2966,
    3000, 3034, 3068, 3101, 3134, 3166, 3197, 3229, 3259, 3289, 3319, 3348, 3377, 3405, 3433, 3460,
    3487, 3513, 3538, 3563, 3588, 3612, 3635, 3658, 3680, 3702, 3723, 3744, 3764, 3784, 3803, 3821,
    3839, 3856, 3873, 3889, 3904, 3919, 3933, 3947, 3960, 3973, 3985, 3996, 4007, 4017, 4026, 4035,
    4043, 4051, 4058, 4065, 4071, 4076, 4080, 4084, 4088, 4091, 4093, 4094, 4095, 4096,
];
pub(super) fn seno(a: i32) -> i32 {
    let i = (a & 255) as usize;
    let v = QUARTO[i.min(256 - i)];
    if a & 256 == 0 {
        v
    } else {
        -v
    }
}
#[derive(Clone, Debug, Default)]
pub(crate) struct Pedra {
    pub(crate) indice: usize,
    pub(crate) pos: [i32; 3],
    pub(crate) rumo: i32,
    pub(crate) idade: i32,
    pub(crate) escala: i32,
    pub(crate) velocidade: [i32; 3],
    pub(crate) pulos: i32,
    altura: i32,
    forca: i32,
}
impl Pedra {
    fn vetor(&mut self) {
        let [x, z] = girar(0, self.forca, self.rumo);
        self.velocidade = [x >> 15, self.altura, z >> 15];
    }
}
#[derive(Clone, Debug, Default)]
pub(crate) struct Pedras {
    pub(crate) blocos: Vec<Pedra>,
    pub(crate) poeira: Vec<([i32; 3], i32)>,
}
impl Pedras {
    fn criar(&mut self, centro: [i32; 3], dx: i32, dz: i32, sorte: &mut u32) {
        let rumo = (1024 - angulo(dz as f32, dx as f32)) & 4095;
        let mut b = Pedra {
            indice: self.blocos.len(),
            pos: centro,
            rumo,
            forca: aleatorio_efeito(sorte, 240) - 600,
            altura: aleatorio_efeito(sorte, 15) - 100,
            escala: 4096 - aleatorio_efeito(sorte, 614),
            ..Pedra::default()
        };
        b.pos[1] = 0;
        b.vetor();
        // +12CC e +12E4. O primeiro passo propriamente dito vem depois.
        b.pos[0] += b.velocidade[0] * 2;
        b.pos[2] += b.velocidade[2] * 2;
        self.blocos.push(b);
    }

    /// Chamar uma vez em q25 antes de passo(). O centro é o do emissor
    /// de q23. API0E: pés na matriz de cada alvo ativo na ordem da API11.
    pub(crate) fn emitir(
        &mut self,
        centro: [i32; 3],
        alvos: [Option<[i32; 3]>; 4],
        sorte: &mut u32,
    ) {
        self.blocos.clear();
        self.poeira.clear();
        for alvo in alvos.into_iter().flatten() {
            self.criar(centro, alvo[0] - centro[0], alvo[2] - centro[2], sorte);
        }
        for i in 0..6 {
            let a = 85 * i + aleatorio_efeito(sorte, 42);
            let x = 1000 * seno(a) >> 12;
            let z = 1000 * seno(128 - a) >> 12;
            self.criar(centro, x, z, sorte);
        }
    }

    /// q25 em diante. Devolve pelos blocos as posições do teste de caixa
    /// deste ciclo. A poeira fica onde a pedra ricocheteou.
    pub(crate) fn passo(&mut self) {
        self.poeira.retain_mut(|(_, i)| {
            *i += 1;
            *i <= 5
        });
        self.blocos.retain_mut(|b| {
            b.idade += 1;
            for i in 0..3 {
                b.pos[i] += b.velocidade[i];
            }
            if b.pos[1] > 0 {
                b.pulos += 1;
                if b.pulos == 3 {
                    return false;
                }
                b.pos[1] = 0;
                self.poeira.push((b.pos, 1));
                b.altura += 10;
                b.forca += 160;
                b.vetor();
            }
            b.velocidade[1] += 14;
            true
        });
    }

    /// Chamar após testar todas as caixas. Bit i = posição corrente no
    /// vetor compacto, independente do número original do registro.
    pub(crate) fn encerrar(&mut self, mascara: u64) {
        let mut i = 0;
        self.blocos.retain(|_| {
            let manter = mascara & (1 << i) == 0;
            i += 1;
            manter
        });
    }
}
