//! Mixer nativo. PCM estéreo de 16 bits, pré-renderizado por exportar-som.py.
//! O callback não abre arquivos nem espera pela thread de jogo.
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicU32, AtomicU8, Ordering::Relaxed},
        mpsc::{sync_channel, Receiver, SyncSender},
        Arc,
    },
};

const MUSICAS: [&str; 4] = ["menu", "cidade", "floresta", "batalha"];
const EFEITOS: [&str; 250] = ["cursor", "confirmar", "comer", "golpe", "vitoria", "viagem", "bakemon", "patamon-258", "patamon-267",
    "angemon-271", "angemon-272", "angemon-8-10", "angemon-8-11", "meramon-8-3", "meramon-8-4",
    "drimogemon-259", "drimogemon-269", "drimogemon-8-10", "greymon-283", "kabuterimon-8-17",
    "tyrannomon-8-5", "tyrannomon-8-6", "tyrannomon-8-7", "tyrannomon-8-8", "tyrannomon-8-9", "tyrannomon-8-10",
    "canion-268", "canion-8-0", "canion-8-1", "canion-8-4", "canion-8-5", "canion-8-8", "canion-8-11", "canion-8-13",
    "canion-260", "canion-261", "canion-266", "canion-270", "canion-276", "canion-277", "canion-280", "canion-281",
    "canion-voz-3-0-49", "canion-voz-3-0-52", "canion-voz-4-1-53",
    "canion-voz-4-1-54", "canion-voz-4-16-53", "canion-voz-4-19-53",
    "canion-voz-4-19-55", "canion-voz-4-27-54", "canion-voz-4-33-54",
    "canion-voz-4-36-54", "canion-voz-4-38-54", "canion-voz-4-43-54",
    "canion-voz-4-59-54", "canion-voz-4-61-54", "canion-voz-4-68-55",
    "shellmon-8-2", "shellmon-8-3", "shellmon-8-9", "shellmon-8-12", "shellmon-voz-4-30-55",
    "shellmon-273", "shellmon-274", "shellmon-275", "shellmon-282",
    "whamon-8-2", "whamon-8-3", "whamon-8-4", "whamon-8-5", "whamon-8-6",
    "whamon-voz-4-22-54", "whamon-voz-4-22-55",
    "fatorial-8-2", "fatorial-8-3", "fatorial-8-4",
    "fatorial-8-5", "fatorial-8-6", "fatorial-8-9",
    "fatorial-8-11", "fatorial-8-13", "fatorial-voz-3-2-52",
    "fatorial-voz-3-3-50", "fatorial-voz-3-3-51", "fatorial-voz-3-4-49",
    "fatorial-voz-3-9-48", "fatorial-voz-3-9-52", "fatorial-voz-3-0-50",
    "fatorial-voz-3-1-50", "fatorial-voz-3-1-52", "fatorial-voz-3-2-50",
    "fatorial-voz-3-3-52", "fatorial-voz-3-4-50", "fatorial-voz-3-4-52",
    "fatorial-voz-3-5-50", "fatorial-voz-3-5-52", "fatorial-voz-3-6-50",
    "fatorial-voz-3-6-52", "fatorial-voz-3-7-50", "fatorial-voz-3-7-52",
    "fatorial-voz-3-8-50", "fatorial-voz-3-8-52", "fatorial-voz-3-9-50",
    "fatorial-voz-3-10-50", "fatorial-voz-3-10-52", "fatorial-voz-3-11-50",
    "fatorial-voz-3-11-52", "fatorial-voz-3-12-50", "fatorial-voz-3-12-52",
    "fatorial-voz-3-14-50", "fatorial-voz-3-14-52",
    "ninjamon-8-0", "ninjamon-8-1", "ninjamon-voz-4-52-55",
    "leomon-8-1", "leomon-8-7", "leomon-0-7",
    "kokatorimon-8-11", "kokatorimon-voz-3-1-49", "kokatorimon-voz-3-2-49",
    "kokatorimon-voz-3-3-49", "kokatorimon-voz-3-5-49", "kokatorimon-voz-3-6-49",
    "kokatorimon-voz-3-7-49", "kokatorimon-voz-3-8-49", "kokatorimon-voz-3-9-49",
    "kokatorimon-voz-3-10-49", "kokatorimon-voz-3-11-49", "kokatorimon-voz-3-12-49",
    "kokatorimon-voz-4-3-53", "kokatorimon-voz-4-4-53", "kokatorimon-voz-4-6-53",
    "kokatorimon-voz-4-7-53", "kokatorimon-voz-4-12-53", "kokatorimon-voz-4-20-53",
    "kokatorimon-voz-4-26-53", "kokatorimon-voz-4-27-53", "kokatorimon-voz-4-28-53",
    "kokatorimon-voz-4-30-53", "kokatorimon-voz-4-32-53", "kokatorimon-voz-4-37-53",
    "kokatorimon-voz-4-37-55", "kokatorimon-voz-4-39-53", "kokatorimon-voz-4-44-54",
    "kokatorimon-voz-4-44-55", "kokatorimon-voz-4-46-53", "kokatorimon-voz-4-48-53",
    "kokatorimon-voz-4-53-53",
    "etemon-8-5", "etemon-8-6", "etemon-8-13", "etemon-voz-4-1-55", "etemon-voz-4-38-55",
    "vademon-8-5", "vademon-8-6",
    "monochromon-8-6", "monochromon-8-7", "monochromon-0-23",
    "garurumon-voz-4-20-54", "garurumon-voz-4-20-55",
    "vegiemon-8-1", "vegiemon-8-2",
    "raros-1-8-6", "raros-2-8-11",
    "raros-voz-4-13-53", "raros-voz-4-13-54", "raros-voz-4-13-55",
    "raros-voz-4-25-53", "raros-voz-4-25-54", "raros-voz-4-25-55",
    "raros-voz-4-49-53", "raros-voz-4-49-55",
    "mojyamon-0-3", "mojyamon-0-4", "mojyamon-0-11",
    "frigimon-8-1",
    "skullgreymon-4-8-1",
    "skullgreymon-4-8-2",
    "skullgreymon-4-8-3",
    "skullgreymon-4-8-4",
    "skullgreymon-4-8-5",
    "skullgreymon-4-8-8",
    "skullgreymon-4-8-9",
    "skullgreymon-4-8-13",
    "skullgreymon-voz-1-0-60",
    "skullgreymon-voz-1-0-61",
    "skullgreymon-voz-4-24-54",
    "skullgreymon-voz-4-24-55",
    "skullgreymon-voz-4-37-54",
    "skullgreymon-voz-3-14-49",
    "megadramon-voz-4-48-54",
    "megadramon-voz-4-48-55",
    "megadramon-voz-4-6-54",
    "megadramon-voz-4-6-55",
    "megadramon-voz-4-7-54",
    "megadramon-voz-4-7-55",
    "megadramon-voz-4-12-54",
    "megadramon-voz-4-12-55",
    "desfecho-17-8-1",
    "desfecho-17-8-3",
    "desfecho-17-8-6",
    "desfecho-17-8-7",
    "desfecho-17-8-8",
    "desfecho-17-8-12",
    "desfecho-17-8-13",
    "desfecho-17-8-14",
    "desfecho-voz-4-50-54",
    "desfecho-voz-4-50-55",
    "berco-19-8-0",
    "berco-19-8-1",
    "berco-19-8-2",
    "berco-19-8-3",
    "berco-19-8-5",
    "berco-19-8-6",
    "berco-19-8-7",
    "berco-voz-1-1-66",
    "berco-voz-3-0-51",
    "berco-voz-3-1-48",
    "berco-voz-3-3-48",
    "berco-voz-4-5-55",
    "berco-voz-4-8-55",
    "berco-voz-4-27-55",
    "berco-voz-0-0-62",
    "brinquedos-9-8-4",
    "brinquedos-9-8-6",
    "brinquedos-9-8-8",
    "brinquedos-9-8-9",
    "brinquedos-9-8-13",
    "brinquedos-9-8-14",
    "brinquedos-9-8-15",
    "brinquedos-voz-1-1-72",
    "brinquedos-voz-3-1-51",
    "brinquedos-voz-3-2-48",
    "brinquedos-voz-3-2-51",
    "brinquedos-voz-3-4-51",
    "brinquedos-voz-3-5-51",
    "brinquedos-voz-3-6-51",
    "brinquedos-voz-3-7-51",
    "brinquedos-voz-3-8-51",
    "brinquedos-voz-3-9-51",
    "brinquedos-voz-3-10-51",
    "brinquedos-voz-3-12-51",
    "brinquedos-voz-3-14-51",
    "cuidados-voz-0-0-72", "cuidados-voz-1-0-66", "cuidados-voz-1-0-67",
    "cuidados-voz-1-0-68", "cuidados-voz-3-4-48", "cuidados-voz-3-14-48",
    "cuidados-voz-4-47-54",
];
const MUDO: u8 = MUSICAS.len() as u8;
pub const VITROLA: u8 = MUDO + 1;

struct Controle {
    // Palavra por combatente. Os 24 bits superiores distinguem usos sucessivos.
    // O byte inferior contém a idade liberada para o mixer ou zero para cortar.
    aurora: [AtomicU32; 4],
    pausar_filme: std::sync::atomic::AtomicBool,
    faixa: AtomicU8,
    volume: AtomicU32,
}

pub struct Som {
    #[cfg(test)]
    pub(crate) eventos_teste: Option<Vec<u8>>,
    _saida: Option<Stream>,
    controle: Arc<Controle>,
    efeitos: SyncSender<usize>,
    discos: SyncSender<(Pcm, bool)>,
    pasta: Option<std::path::PathBuf>,
}

impl Som {
    pub fn novo(dir: &Path) -> Self {
        Self::montar(Some(dir))
    }

    /// Para capturas e testes, sem inicializar o backend nem ler os recursos.
    pub fn silencioso() -> Self {
        Self::montar(None)
    }

    fn montar(dir: Option<&Path>) -> Self {
        let controle = Arc::new(Controle {
            aurora: std::array::from_fn(|_| AtomicU32::new(0)),
            pausar_filme: std::sync::atomic::AtomicBool::new(false),
            faixa: AtomicU8::new(MUDO),
            volume: AtomicU32::new(0.78f32.to_bits()),
        });
        let (efeitos, fila) = sync_channel(16);
        let (discos, entrada) = sync_channel(1);
        let ctrl = Arc::clone(&controle);
        // Falta de dispositivo, formato incompatível ou falha do backend:
        // o jogo pode prosseguir inclusive numa sessão sem áudio.
        let saida = dir.and_then(|p| {
            std::panic::catch_unwind(move || abrir(p, ctrl, fila, entrada))
                .ok()
                .flatten()
        });
        Self {
            #[cfg(test)]
            eventos_teste: None,
            _saida: saida,
            discos,
            pasta: dir.map(|d| d.join("som/vitrola")),
            controle,
            efeitos,
        }
    }

    // Carregar somente o pedido confirmado. O controlador envia a faixa
    // pronta para o mixer, que continua sem acessar o disco no callback.
    pub fn disco(&mut self, indice: usize, repetir: bool) -> bool {
        let Some(pasta) = self.pasta.as_ref() else {
            return true;
        };
        if self._saida.is_none() {
            return false;
        }
        let Some(audio) = Pcm::ler(&pasta.join(format!("{indice:02}.pcm")), 32000) else {
            return false;
        };
        self.discos.try_send((audio, repetir)).is_ok()
    }

    /// 0 menu, 1 cidade, 2 floresta, 3 batalha, 4 silêncio, 5 vitrola.
    pub fn musica(&mut self, faixa: u8) {
        self.controle.faixa.store(
            if faixa == VITROLA {
                faixa
            } else {
                faixa.min(MUDO)
            },
            Relaxed,
        );
    }

    /// 0 cursor, 1 confirmar, 2 comer, 3 golpe, 4 vitória, 5 viagem, 6 Bakemon (279), 7 e 8 Patamon (258 e 267).
    /// 9–12 Angemon, 13–14 Meramon, 15–17 Drimogemon, 18 Greymon, 19 besouros.
    /// 20–25 KODA, banco 8 do ambiente 5, índices 5–10 do disco em ordem.
    /// 26 passos de Agumon, 27–33 GCAN, ambiente 6 (0, 1, 4, 5, 8, 11, 13).
    /// 34–41 quedas dos parceiros nos clipes 43 e 44.
    /// 42–56 vozes das quedas, bancos 3 (VLALL) e 4 (VBALL).
    /// O anúncio 8/10 de GCAN10 reutiliza a amostra 12.
    /// 57–60 guarda, fumaça e resgate, 61 voz de EOGR, 62–65 passos de #4.
    /// 66–70 água e submarino, grupo 11 (8/2 a 8/6). 71–72 vozes do 146.
    /// O anúncio 8/11 da caverna coincide com o slot 12.
    /// 73–80 são 8/2,3,4,5,6,9,11,13 da Fatorial. 8/10 é 12.
    /// 81–110 complementam o banco de vozes do parceiro.
    /// 111 e 112 de MAYO08A. 113 é a voz de EIGA, banco 4. O anúncio usa 12.
    /// 114 é o impacto em GIAS07, 115 e 116 a retirada e a coleta em LEOM01.
    /// 117 é o grito de MIST03. 118..147 completam as vozes de ECOC e dos parceiros.
    pub fn efeito(&mut self, id: u8) {
        if (id as usize) < EFEITOS.len() {
            #[cfg(test)]
            if let Some(log) = &mut self.eventos_teste { log.push(id); }
            let _ = self.efeitos.try_send(id as usize);
        }
    }
    /// ESALL da academia. Os índices de roteiro continuam em um byte.
    pub(crate) fn efeito_ginasio(&mut self, nota: u8) {
        if let Some(i) = GINASIO.iter().position(|&(n, _)| n == nota) {
            let _ = self.efeitos.try_send(EFEITOS.len() + i);
        }
    }

    /// Ice Statue. Idade 1 corresponde à primeira amostra MMD.
    /// O rival 144 de FRZL08 mantém seu relógio próprio nos dois duelos.
    pub(crate) fn estatua(&mut self, id: u32, idade: i32) {
        let novo = match (id, idade) {
            (6 | 100 | 130, 17) => return self.efeito(193),
            (22 | 105, 3) => return self.efeito(158),
            (22 | 105, 17) => return self.efeito(159),
            (24, 17) => return self.efeito(72),
            (26, 5) => return self.efeito(186),
            (26, 17) => return self.efeito(187),
            (35 | 91, 21) => return self.efeito(10),
            (54 | 64, 17) => return self.efeito(191),
            (71, 4) => 0,
            (71, 21) => 1,
            (104, 21) => 2,
            (23 | 108, 16) => 3,
            (35 | 91, 2) => 4,
            (35 | 91, 17) => 5,
            (49, 16) => 6,
            (61, 19) => 7,
            _ => return,
        };
        let _ = self.efeitos.try_send(EFEITOS.len() + GINASIO.len() + novo);
    }

    /// Megalo Spark, relógio do clipe a 20 Hz, idade iniciando em 1.
    /// Os encontros de 130/131/168 já usam as marcas do Monte e de MIST03.
    pub(crate) fn megalo(&mut self, id: u32, idade: i32) {
        let novo = match (id, idade) {
            (6, 17) => return self.efeito(193),
            (7, 14) => return self.efeito(195),
            (7, 15) => return self.efeito(9),
            (37 | 107, 2) => return self.efeito(50),
            (40, 5) => return self.efeito(51),
            (41, 19) => return self.efeito(141),
            (42 | 65, 17) => return self.efeito(152),
            (42 | 65, 21) => return self.efeito(26),
            (50, 3) => return self.efeito(143),
            (50, 17) => return self.efeito(144),
            (56, 17) => return self.efeito(207),
            (59, 3) => return self.efeito(147),
            (115, 17) => return self.efeito(191),
            (18 | 140, 13) => 0,
            (20 | 85, 17) => 1,
            (32, 15) => 2,
            (33 | 75, 17) => 3,
            (40, 19) => 4,
            (48 | 63, 17) => 5,
            (59, 16) => 6,
            _ => return,
        };
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        let _ = self.efeitos.try_send(inicio + novo);
    }

    /// Odor Spray (49). A idade do MMD começa em 1. O ataque de ENUM na
    /// área 220 usa VBALL do próprio ator, separado da fala de recrutamento.
    pub(crate) fn odor(&mut self, id: u32, idade: i32) {
        let novo = match (id, idade) {
            (11 | 87 | 135, 28) => 0,
            (39 | 73, 14) => 1,
            (53, 3 | 6 | 9 | 42 | 45) => return self.efeito(10),
            (53, 18) => return self.efeito(245),
            _ => return,
        };
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len();
        let _ = self.efeitos.try_send(inicio + novo);
    }

    /// Water Blit (20). Marcas MMD de 1 a n. Os slots de Ice Statue são
    /// compartilhados e precisam do canal usize mesmo para oponentes comuns.
    pub(crate) fn agua(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let inicio = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len();
        let slot = match (id, idade) {
            (4 | 83 | 128, 7) => inicio,
            (4 | 83 | 128, 21) => inicio + 1,
            (10, 21) => inicio + 2,
            (23, 21) => gelo + 3,
            (24, 21) => return self.efeito(72),
            (25, 15) => return self.efeito(9),
            (25, 21) => inicio + 3,
            (35 | 91, 4) => gelo + 4,
            (35 | 91, 21) => gelo + 5,
            (46 | 86 | 164, 21) => inicio + 4,
            (49, 2) => return self.efeito(53),
            (49, 20) => gelo + 6,
            (52, 21) => inicio + 5,
            (57, 21) => inicio + 6,
            (61, 21) => gelo + 7,
            (78, 21) => inicio + 7,
            (81, 21) => inicio + 8,
            (109, 21) => return self.efeito(151),
            (110, 2) => inicio + 9,
            (110, 21) => inicio + 10,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Magma Bomb (4). Cada marca é de um único ator, com idade a partir de 1.
    /// O 175 é coberto aqui inclusive em 9/51, sem repetir o som de Ninjamon.
    pub(crate) fn magma(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let novo = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len() + AGUA.len();
        let slot = match (id, idade) {
            (3 | 84 | 98, 6) => gelo,
            (3 | 84 | 98, 27) => gelo + 1,
            (5 | 129, 3) => novo,
            (5 | 129, 27) => return self.efeito(219),
            (9 | 133, 27) => gelo + 2,
            (9 | 56 | 133, 38) => return self.efeito(10),
            (10, 20) => novo + 1,
            (21, 28) => novo + 2,
            (22, 6) => return self.efeito(158),
            (22, 27) => return self.efeito(159),
            (34 | 89 | 154, 27) => return self.efeito(61),
            (36, 26) => novo + 3,
            (56, 26) => return self.efeito(207),
            (58 | 175, 27) => return self.efeito(113),
            (58 | 175, 38) | (69 | 101, 27) => return self.efeito(26),
            (59, 2) => novo + 4,
            (59, 25) => gelo + ESTATUA.len() + 6,
            (69 | 101, 11) => return self.efeito(54),
            (80 | 97, 5) => novo + 6,
            (80 | 97, 27) => novo + 7,
            (113, 27) => novo + 5,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Charm Perfume (36). Cada marca ocorre uma vez na idade indicada
    /// do MMD. Ninjamon 175 compartilha os instantes e timbres do 58.
    pub(crate) fn perfume(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let raio = gelo + ESTATUA.len();
        let agua = raio + MEGALO.len() + ODOR.len();
        let magma = agua + AGUA.len();
        let novo = magma + MAGMA.len();
        let slot = match (id, idade) {
            (10, 8) => magma + 1,
            (19 | 51, 7) | (141, 11) => novo,
            (24, 9) => return self.efeito(72),
            (25 | 77 | 99, 6) => novo + 1,
            (28, 7) => novo + 2,
            (35 | 91, 6) => gelo + 5,
            (38, 3) => novo + 3,
            (46 | 86, 6) => agua + 4,
            (55, 5) => return self.efeito(41),
            (55, 6) => return self.efeito(171),
            (57, 6) => agua + 6,
            (58 | 175, 6) => return self.efeito(113),
            (58 | 175, 22) => return self.efeito(26),
            (60, 7) => novo + 4,
            (111, 6) => raio + 2,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Marcas 267, 1078 e 1079 nos cinco MMD de Rnd Spd Toss.
    pub(crate) fn toss(&mut self, id: u32, idade: i32) {
        let novo = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len() + MAGMA.len() + PERFUME.len();
        let slot = match (id, idade) {
            (11 | 87, 11 | 16 | 21 | 26) => return self.efeito(8),
            (53, 6) => return self.efeito(249),
            (11 | 87, 36) => novo,
            (39 | 73, 36) => novo + 1,
            (53, 36) => novo + 2,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_veneno() -> usize {
        Self::inicio_estatica() + ESTATICA.len()
    }

    // Power Crane. A idade do clipe MMD começa em 1. Giromon 41 e 161
    // têm os mesmos eventos em clipes distintos.
    pub(crate) fn guindaste(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (12, 11) => 197,
            (13, 3) => 165,
            (13, 21) => 166,
            (28, 21) => SLOT_GUINDASTE,
            (40, 3) | (92, 6) => 51,
            (40 | 92, 21) => 270,
            (41 | 161, 2) => 188,
            (41 | 161, 21) => 141,
            (54 | 64, 21) => 191,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 280. Uma chamada por evento, inclusive se o primeiro contato
    // coincide com a emissão ou com a repetição de SB 43 na idade 6.
    pub(crate) fn guindaste_efeito(&mut self, codigo: i32) {
        if let 42..=44 = codigo {
            let slot = SLOT_GUINDASTE + 1 + (codigo - 42) as usize;
            let _ = self.efeitos.try_send(slot);
        }
    }

    // Meltdown. A idade do clipe parte de 1. A via de combate que chama
    // este método também atende 136/174, dispensando o segundo envio do Monte.
    pub(crate) fn meltdown(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (5, 21) => 286,
            (12 | 136, 10) => 196,
            (12 | 136, 41) => 197,
            (12 | 136, 58) => 16,
            (21, 37) => 288,
            (21, 42) => 9,
            (36, 17) => 328,
            (36, 43) => 38,
            (47 | 88, 41) => 329,
            (47 | 88, 51 | 57) => 16,
            (56 | 174, 13) => 206,
            (56 | 174, 42 | 45 | 47) => 26,
            (56 | 174, 78) => 10,
            (59, 8 | 50) => 9,
            (59, 10) => 290,
            (59, 39) => 272,
            _ => return, // 113 não contém marcas de som.
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 263, comandos 1C do filho em q7, q23, q27 e q31. As duas
    // ocorrências de SB 22 se sobrepõem em canais normais do mixer.
    pub(crate) fn meltdown_efeito(&mut self, codigo: i32) {
        let slot = match codigo {
            22 => SLOT_MELTDOWN,
            2 => 318, // Spinning Shot
            6 => 326, // Buster Dive
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 278. O comando 1C de SB 33 registra uma voz vinculada à raiz.
    // Publicar cada q de 1 a 55 e zero ao interromper. q56 também encerra.
    // A fila curta de efeitos pode lotar, por isso o corte não passa por ela.
    pub(crate) fn aurora_efeito(&mut self, autor: usize, q: i32) {
        let Some(canal) = self.controle.aurora.get(autor) else { return };
        let anterior = canal.load(Relaxed);
        let idade = anterior & 255;
        let serie = anterior & !255;
        let novo = match q {
            1 => serie.wrapping_add(256) | 1,
            2..=55 if idade > 0 && q as u32 > idade => serie | q as u32,
            2..=55 => return,
            _ => serie,
        };
        canal.store(novo, Relaxed);
        if q == 30 {
            let _ = self.efeitos.try_send(342); // SB 30
        }
    }

    // O filho pode sobreviver à raiz. Uma chamada ao tocar em q64.
    pub(crate) fn aurora_contato(&mut self) {
        let _ = self.efeitos.try_send(339); // SB 7
    }

    pub(crate) fn aurora(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (23 | 108, 30) => 304,
            (24, 5 | 31) => 71,
            (35, 11) => 263,
            (35, 31) => 262,
            (52, 1) => 305,
            (52, 40 | 48 | 57) => 9,
            (61, 11) => 265,
            (61, 31) => 307,
            (66, 7) => {
                let _ = self.efeitos.try_send(26);
                9
            }
            (66, 35) => 9,
            (112, 11) => 313,
            (112, 31) => 309,
            (115, 9 | 31) => 191,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 306. Índices da API 1C. O argumento negativo -55 é silencioso.
    pub(crate) fn arremesso_efeito(&mut self, codigo: i32) {
        let slot = match codigo {
            53 => 348, // abertura
            51 => 349, // lançamento
            54 => 350, // contato
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    pub(crate) fn arremesso(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (11 | 87, 20) => 299,
            (39, 21) => 300,
            (53, 5) => 249,
            (53, 21) => 301,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 279. Índice do comando 1C, não o número do ciclo.
    pub(crate) fn lagrima_efeito(&mut self, indice: i32) {
        let slot = match indice {
            59 => 345, // abertura
            36 => 346, // início da queda
            37 => 347, // impacto, mesmo se não gerar dano
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    pub(crate) fn lagrima(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (10, 10) => 312,
            (23, 12) => 304,
            (24, 11) => 71,
            (35 | 91, 14) => 263,
            (46 | 86, 11) => 279,
            (49, 3) => 264,
            (56, 12) => 207,
            (61, 10) => 265,
            (81, 12) => 344,
            (109, 9 | 14) => 151,
            (110, 11) => 285,
            (110, 25) => 26,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 296. Um som na abertura e outro somente se atingir a emissão.
    pub(crate) fn tremar_efeito(&mut self, q: i32) {
        let slot = match q {
            1 => 310,
            23 => 343,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    pub(crate) fn tremar(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (8 | 132, 3) => 321,
            (8 | 132, 21) => 220,
            (12, 19) => 197,
            (13, 4) => 165,
            (13, 21) => 166,
            (17 | 82 | 139, 11) => 259,
            (26, 5) => 186,
            (26, 21) => 187,
            (27, 4) => 168,
            (27, 21) => 169,
            (34 | 154, 21) => 61,
            (34 | 154, 29) => 15,
            (38 | 79 | 158, 11) => 297,
            (38 | 79 | 158, 21) => 322,
            (40, 21) => 35,
            (42 | 65, 16) => {
                let _ = self.efeitos.try_send(152);
                7
            }
            (47 | 88, 5 | 24 | 33) => 16,
            (47 | 88, 23) => 329,
            (50, 9) => 143,
            (68 | 113, 8) => 16,
            (68 | 113, 21) => 291,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    // EFE 270. Relógio desde o início do gesto, inclusive para a subrotina
    // lançada em q25. A marca de q48 antecede a varredura e soa uma vez.
    pub(crate) fn tempestade_efeito(&mut self, q: i32) {
        let slot = match q {
            1 => 310,
            25 => 342,
            48 => 339,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    pub(crate) fn tempestade(&mut self, id: u32, idade: i32) {
        let slot = match (id, idade) {
            (7 | 131, 7) => 194,
            (20 | 85, 61) => 267,
            (31, 17 | 31 | 42 | 53 | 69) => 8,
            (33, 6) => 340,
            (33, 35) => 269,
            (45, 12) => 302,
            (45, 14..=50) if (idade - 14) % 4 == 0 => 64,
            (45, 52) => 7,
            (45, 65) => 8,
            (50 | 95 | 168, 25) => 143,
            (50 | 95 | 168, 28 | 32 | 41 | 46 | 53) => 10,
            (50 | 95 | 168, 61) => 144,
            (55 | 173, 17) => {
                let _ = self.efeitos.try_send(41);
                170
            }
            (55 | 173, 31 | 45) => 41,
            (55 | 173, 56) => 171,
            (56 | 174, 61) => 207,
            (56 | 174, 72) => 10,
            (59, 16) => 147,
            (59, 54) => 9,
            (61, 27) => 265,
            (112, 38) => 341,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// EFE 288. Abertura SB 19 e uma chamada SB 31 por emissão de pó.
    pub(crate) fn veneno_efeito(&mut self, q: i32) {
        let slot = match q {
            1 => Self::inicio_veneno(),
            11 | 21 | 31 => Self::inicio_veneno() + 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// SB 7, uma vez por alvo aceito em +0A32 na idade 50 do filho.
    pub(crate) fn veneno_contato(&mut self) {
        let _ = self.efeitos.try_send(Self::inicio_veneno() + 2);
    }

    pub(crate) fn veneno(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let agua = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len();
        let slot = match (id, idade) {
            (10, 10 | 20 | 30) => Self::inicio_efe_vento() - INVERNO.len(),
            (24, 11 | 21 | 31) => return self.efeito(71),
            (25 | 77 | 99, 10 | 20 | 30) => agua + 3,
            (32 | 74, 10 | 20 | 30) => return self.efeito(56),
            (35 | 91, 11 | 21 | 31) => gelo + 5,
            (46 | 86 | 164, 11 | 21 | 31) => agua + 4,
            (55, 10) => return self.efeito(41),
            (55, 11 | 21 | 31) => return self.efeito(171),
            (58, 11 | 21 | 31) => return self.efeito(113),
            (58, 42) => return self.efeito(26),
            (60, 11 | 21 | 31) => Self::inicio_mergulho() + 2,
            // Os bancos de 19, 51 e 169 não têm a nota 55 do MMD.
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_estatica() -> usize {
        Self::inicio_laser() + LASER.len()
    }

    /// EFE 268, +075A. SB 24 em q12, mesmo se a primeira tentativa falhar.
    pub(crate) fn estatica_efeito(&mut self, q: i32) {
        if q == 12 {
            let _ = self.efeitos.try_send(Self::inicio_estatica());
        }
    }

    pub(crate) fn estatica(&mut self, id: u32, idade: i32) {
        let raio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        let slot = match (id, idade) {
            (4 | 83 | 128, 17) => return self.efeito(34),
            (7, 11) => return self.efeito(195),
            (14, 12) => return self.efeito(8),
            (18 | 140, 3) => raio,
            (20, 11) => raio + 1,
            (32 | 152, 11) => return self.efeito(56),
            (33 | 75, 12) => raio + 3,
            (33 | 75, 23 | 31) => return self.efeito(38),
            (37 | 107, 1) => return self.efeito(6),
            (40, 11) => raio + 4,
            (50 | 95, 11) => return self.efeito(144),
            (59, 10) => return self.efeito(9),
            (89, 7) => return self.efeito(61),
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_laser() -> usize {
        Self::inicio_furacao() + FURACAO.len()
    }

    /// EFE 261. Em q21 o argumento negativo após SB 17 é descartado.
    pub(crate) fn laser_efeito(&mut self, q: i32) {
        let slot = match q {
            1 => Self::inicio_efe_vento(), // SB 0
            21 => Self::inicio_laser(), // SB 17
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// SB 16 uma vez por alvo aceito na varredura da idade 15 do filho.
    pub(crate) fn laser_contato(&mut self) {
        let _ = self.efeitos.try_send(Self::inicio_laser() + 1);
    }

    pub(crate) fn laser(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let magma = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len() + AGUA.len();
        let giga = Self::inicio_efe_gelo() - GIGA.len();
        let slot = match (id, idade) {
            (3 | 17 | 84 | 98, 6) => gelo,
            (5, 10) => magma,
            (7, 9) => return self.efeito(9),
            (9 | 133, 15) => gelo + 2,
            (12, 16) => return self.efeito(196),
            (21, 14) => magma + 2,
            (36, 15) => Self::inicio_feixe() + 1,
            (45, 2) => giga - NUVEM.len(),
            (47 | 88, 20) => Self::inicio_feixe() + 2,
            (47 | 88, 21) => return self.efeito(16),
            (69 | 101, 2) => return self.efeito(54),
            (69 | 101, 15) => giga + 4,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_furacao() -> usize {
        Self::inicio_feixe() + FEIXE.len()
    }

    /// EFE 271. Abertura em q1 e idade 4 do redemoinho criado em q24.
    pub(crate) fn furacao_efeito(&mut self, q: i32) {
        let slot = match q {
            1 => Self::inicio_efe_giro(), // SB 2
            27 => Self::inicio_furacao() + 2, // SB 41
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Uma só chamada de SB 29 por retorno positivo da API 5A, mesmo em grupo.
    pub(crate) fn furacao_contato(&mut self) {
        let _ = self.efeitos.try_send(Self::inicio_efe_giro() + 1);
    }

    pub(crate) fn furacao(&mut self, id: u32, idade: i32) {
        let raio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        let perfume = raio + MEGALO.len() + ODOR.len() + AGUA.len() + MAGMA.len();
        let slot = match (id, idade) {
            (7 | 131, 10 | 27 | 36 | 41 | 45 | 49 | 57) => return self.efeito(9),
            (7 | 131, 31) => return self.efeito(194),
            (19, 32 | 43 | 54) => perfume,
            (20 | 85, 13 | 33 | 49 | 65) => return self.efeito(9),
            (20 | 85, 32 | 48 | 64) => raio + 1,
            (20 | 85, 76) => return self.efeito(10),
            (21 | 106 | 143, 16 | 28 | 36 | 42 | 48 | 56) => return self.efeito(9),
            (33, 70) => return self.efeito(38),
            (45, 15..=65) if idade % 5 == 0 => return self.efeito(64),
            (45, 67) => return self.efeito(7),
            (45, 76) => return self.efeito(8),
            (50, 17 | 25 | 29 | 33 | 41 | 49 | 53 | 57 | 61 | 65 | 72) => return self.efeito(9),
            (50, 79) => return self.efeito(15),
            (50, 96) => return self.efeito(10),
            (55, 1 | 15 | 29 | 44 | 57) => return self.efeito(41),
            (59, 16 | 29 | 37 | 45 | 55 | 67) => return self.efeito(9),
            (61, 38) => Self::inicio_furacao(),
            (66, 40) => Self::inicio_furacao() + 1,
            (66, 65) => return self.efeito(9),
            (66, 87) => return self.efeito(26),
            (89, 21) => return self.efeito(61),
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_feixe() -> usize {
        Self::inicio_mergulho() + MERGULHO.len()
    }

    /// EFE 257. A segunda chamada em q28 leva -55 e o interpretador a ignora.
    pub(crate) fn feixe_efeito(&mut self, q: i32) {
        let slot = match q {
            1 => Self::inicio_efe_gelo(), // SB 1
            28 => Self::inicio_feixe() + 3, // SB 3
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Mesmo SB 6 de Buster Dive, apenas no retorno positivo da API 06.
    pub(crate) fn feixe_contato(&mut self) {
        self.mergulho_contato();
    }

    pub(crate) fn feixe(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let raio = gelo + ESTATUA.len();
        let magma = raio + MEGALO.len() + ODOR.len() + AGUA.len();
        let perfume = magma + MAGMA.len();
        let novo = Self::inicio_feixe();
        let slot = match (id, idade) {
            (5, 11) => magma,
            (5, 27) => return self.efeito(219),
            (7, 6) => return self.efeito(194),
            (7, 21) | (59, 8) => return self.efeito(9),
            (7, 27) => return self.efeito(195),
            (8, 27) => return self.efeito(220),
            (9 | 104, 11) => novo,
            (9 | 104, 27) => gelo + 2,
            (19 | 141, 27) => perfume,
            (21 | 106 | 143, 27) => magma + 2,
            (36, 28) => novo + 1,
            (47 | 88, 28) => novo + 2,
            (56, 8) => return self.efeito(206),
            (56, 28) => return self.efeito(207),
            (59, 25) => raio + 6,
            (60, 27) => perfume + 4,
            (92, 18) => return self.efeito(51),
            (92, 27) => raio + 4,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_mergulho() -> usize {
        Self::inicio_efe_agulha() + AGULHA.len()
    }

    /// A abertura e o início da investida reutilizam SB 2 e 29 de Spinning Shot.
    pub(crate) fn mergulho_efeito(&mut self, q: i32) {
        let k = match q {
            1 => 0,
            23 => 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(Self::inicio_efe_giro() + k);
    }

    /// SB 6 no ramo positivo do único teste 59 de cada atualização.
    pub(crate) fn mergulho_contato(&mut self) {
        let _ = self.efeitos.try_send(Self::inicio_mergulho() + 5);
    }

    /// Cobre também as marcações das seis faixas de missão reutilizadas.
    /// A marca 1050 de Tankmon não tem nota 26 no bloco 61 de VBALL.
    pub(crate) fn mergulho(&mut self, id: u32, idade: i32) {
        let novo = Self::inicio_mergulho();
        let raio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        let slot = match (id, idade) {
            (8 | 132, 9) => novo,
            (8 | 132, 25) => return self.efeito(220),
            (8 | 132, 37) => return self.efeito(15),
            (12 | 136, 3) => return self.efeito(196),
            (12 | 136, 25) => return self.efeito(197),
            (12 | 136, 43) | (22 | 105 | 144, 41) | (38 | 79, 46) => return self.efeito(16),
            (13 | 137, 27) => return self.efeito(166),
            (13 | 27 | 137 | 149, 41) | (22 | 105 | 144, 44) => return self.efeito(26),
            (22 | 105 | 144, 3) => return self.efeito(158),
            (22 | 105 | 144, 25) => return self.efeito(159),
            (26 | 148, 3) => return self.efeito(186),
            (26 | 148, 31) => return self.efeito(187),
            (26 | 148, 41) => return self.efeito(35),
            (27 | 149, 27) => return self.efeito(169),
            (31 | 96 | 151, 11) => return self.efeito(49),
            (31 | 96 | 151, 24) => return self.efeito(221),
            (34 | 72, 23) => return self.efeito(61),
            (38 | 79, 21) => novo + 1,
            (40, 23) => raio + 4,
            (41 | 90, 2) => return self.efeito(188),
            (41 | 90, 31) => return self.efeito(141),
            (41 | 90, 40 | 47) | (48 | 63, 36) => return self.efeito(7),
            (41 | 90, 53) => return self.efeito(140),
            (42 | 65 | 162, 25) => return self.efeito(152),
            (42 | 65 | 162, 39) => return self.efeito(34),
            (48 | 63, 24) => raio + 5,
            (60, 21) => novo + 2,
            (68, 19) => novo + 3, // 0x080E em GOTU é o banco SB, índice 14.
            (76, 5 | 15) => return self.efeito(55),
            (76, 29) => novo + 4,
            (76, 44 | 48) => return self.efeito(65),
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_efe_agulha() -> usize {
        Self::inicio_efe_giro() + GIRO.len()
    }

    /// EFE 275. Carga na abertura e som de lançamento no primeiro passo.
    pub(crate) fn agulha_efeito(&mut self, q: i32) {
        let k = match q {
            1 => Self::inicio_efe_vento(), // SB 0
            13 => Self::inicio_efe_agulha(), // SB 12
            _ => return,
        };
        let _ = self.efeitos.try_send(k);
    }

    /// SB 40, uma vez no primeiro contato positivo de 06.
    pub(crate) fn agulha_contato(&mut self) {
        self.inverno_contato();
    }

    pub(crate) fn agulha(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let agua = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len();
        let slot = match (id, idade) {
            (4, 11) => agua + 1,
            (10, 11) => Self::inicio_efe_gelo() + GIGA_EFE.len(),
            (22, 4) => return self.efeito(158),
            (22, 11) => return self.efeito(159),
            (23 | 108, 11) => gelo + 3,
            (24, 11) => return self.efeito(71),
            (35, 11) => gelo + 5,
            (49, 9) => gelo + 6,
            (52, 11) => agua + 5,
            (57 | 93, 11) => agua + 6,
            (61, 11) => gelo + 7,
            (71, 11) => gelo + 1,
            (72, 11) => return self.efeito(61),
            (101, 24) => return self.efeito(26),
            (104, 11) => gelo + 2,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_efe_giro() -> usize {
        Self::inicio_efe_vento() + VENTO.len()
    }

    /// EFE 265. O segundo som é único para as duas emissões laterais.
    pub(crate) fn giro_efeito(&mut self, q: i32) {
        let k = match q {
            1 => 0,
            24 => 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(Self::inicio_efe_giro() + k);
    }

    /// O som 20 é o mesmo da técnica 13, uma vez por projétil com acerto.
    pub(crate) fn giro_contato(&mut self) {
        self.vento_contato();
    }

    pub(crate) fn giro(&mut self, id: u32, idade: i32) {
        let raio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        let nuvem = Self::inicio_efe_gelo() - GIGA.len() - NUVEM.len();
        let slot = match (id, idade) {
            (6, 9) => return self.efeito(192),
            (6, 11 | 19 | 24 | 27 | 31 | 38) => return self.efeito(9),
            (7, 11 | 27) => return self.efeito(9),
            (7, 23) => return self.efeito(195),
            (20 | 85, 26) => raio + 1,
            (20 | 85, 27) => return self.efeito(9),
            (20 | 85, 36) | (56, 38) => return self.efeito(10),
            (21 | 106, 4) => return self.efeito(48),
            (21 | 106, 8 | 25) => return self.efeito(9),
            (31 | 96 | 151, 9) => return self.efeito(9),
            (31 | 96 | 151, 27) => return self.efeito(221),
            (31 | 96 | 151, 37) | (45, 12 | 17 | 22 | 26) => return self.efeito(8),
            (33, 21 | 33 | 46) => return self.efeito(38),
            (33, 36) => raio + 3,
            (42 | 65 | 162, 14 | 20) => return self.efeito(9),
            (42 | 65 | 162, 27) => return self.efeito(152),
            (55, 27) => return self.efeito(171),
            (56, 11) => return self.efeito(206),
            (56, 28) => return self.efeito(207),
            (59, 8 | 26) => return self.efeito(9),
            (67 | 102, 27) => nuvem + 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    fn inicio_efe_vento() -> usize {
        Self::inicio_efe_gelo() + GIGA_EFE.len() + INVERNO.len()
    }

    /// EFE 269. O ciclo absoluto 14 abre a seção do projétil.
    pub(crate) fn vento_efeito(&mut self, q: i32) {
        let k = match q {
            1 => 0,
            14 => 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(Self::inicio_efe_vento() + k);
    }

    /// Apenas se a API 06 sinalizou acerto, uma vez por projétil.
    pub(crate) fn vento_contato(&mut self) {
        let _ = self.efeitos.try_send(Self::inicio_efe_vento() + 2);
    }

    /// O ataque 13 de Kabuterimon e Kuwagamon pede a nota 55 em q15,
    /// mas os programas de voz deles só contêm as notas 53, 54 e 56.
    pub(crate) fn vento(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let raio = gelo + ESTATUA.len();
        let nuvem = Self::inicio_efe_gelo() - GIGA.len() - NUVEM.len();
        let slot = match (id, idade) {
            (7, 8 | 13) => return self.efeito(9),
            (18, 9) => raio,
            (20, 14) => raio + 1,
            (20, 15) => return self.efeito(9),
            (20, 26) => return self.efeito(10),
            (21 | 59 | 106, 14) => return self.efeito(9),
            (31 | 96 | 151, 7) => return self.efeito(9),
            (31 | 96 | 151, 15) => return self.efeito(221),
            (33, 14) => raio + 3,
            (33, 21) => return self.efeito(38),
            (37, 13) => return self.efeito(50),
            (45, 13) => nuvem,
            (50 | 95, 4) => return self.efeito(143),
            (50 | 95, 13) => return self.efeito(144),
            (55, 8) => return self.efeito(9),
            (55, 13) => return self.efeito(171),
            (61, 15) => gelo + 7,
            (67, 14) => nuvem + 1,
            (89, 11) => return self.efeito(61),
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// EFE 274. O primeiro argumento de tempo usa o ciclo absoluto do ataque.
    pub(crate) fn inverno_efeito(&mut self, q: i32) {
        let k = match q {
            1 => 0,
            10 | 20 | 30 => 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(Self::inicio_efe_gelo() + k);
    }

    /// Executar para cada alvo que passa pelo filtro 60 em q56.
    pub(crate) fn inverno_contato(&mut self) {
        let _ = self.efeitos.try_send(Self::inicio_efe_gelo() + GIGA_EFE.len() + 2);
    }

    fn inicio_efe_gelo() -> usize {
        EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len() + ODOR.len()
            + AGUA.len() + MAGMA.len() + PERFUME.len() + TOSS.len() + NUVEM.len() + GIGA.len()
    }

    /// Marcas MMD de Winter Blast, contadas a partir de 1.
    /// Betamon e Shellmon têm clipes silenciosos.
    pub(crate) fn inverno(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let agua = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len();
        let magma = agua + AGUA.len();
        let giga = magma + MAGMA.len() + PERFUME.len() + TOSS.len() + NUVEM.len();
        let novo = giga + GIGA.len() + GIGA_EFE.len();
        let slot = match (id, idade) {
            (10, 16 | 28 | 43) => novo,
            (22 | 105, 1) => return self.efeito(158),
            (22 | 105, 8) => return self.efeito(159),
            (22 | 105, 52) => return self.efeito(15),
            (23 | 108, 17 | 25 | 33) => gelo + 3,
            (24, 11 | 36) => return self.efeito(71),
            (26, 7) => return self.efeito(187),
            (37, 2) => return self.efeito(50),
            (49, 15) => gelo + 6,
            (52, 10 | 17 | 22 | 29 | 34 | 41 | 46) => return self.efeito(10),
            (54 | 64, 3) => return self.efeito(190),
            (57, 18 | 30 | 41) => agua + 6,
            (61, 16 | 28 | 43) => gelo + 7,
            (71, 6) => gelo,
            (80 | 103, 16) => magma + 7,
            (101, 2) => return self.efeito(54),
            (101, 15) => giga + 4,
            (110, 3 | 19 | 33) => agua + 10,
            (110, 13 | 27 | 41) => return self.efeito(8),
            (112, 16 | 28 | 43) => novo + 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Marcas MMD de Giga Freeze, contadas a partir de 1.
    /// Inclui 144 e 172 para uso em lugar das vozes genéricas do encontro.
    pub(crate) fn giga(&mut self, id: u32, idade: i32) {
        let gelo = EFEITOS.len() + GINASIO.len();
        let agua = gelo + ESTATUA.len() + MEGALO.len() + ODOR.len();
        let magma = agua + AGUA.len();
        let novo = magma + MAGMA.len() + PERFUME.len() + TOSS.len() + NUVEM.len();
        let slot = match (id, idade) {
            (4, 7) => agua,
            (4, 27) => agua + 1,
            (6 | 100 | 130, 10) => return self.efeito(192),
            (6 | 100 | 130, 27) => return self.efeito(193),
            (10, 21) => magma + 1,
            (22 | 105 | 144, 3) => return self.efeito(158),
            (22 | 105 | 144, 21) => return self.efeito(159),
            (23, 21) => novo,
            (24, 21) => return self.efeito(72),
            (26, 3) => return self.efeito(186),
            (26, 21) => return self.efeito(187),
            (35, 21) => gelo + 5,
            (37 | 107, 2) => return self.efeito(50),
            (49, 2) => return self.efeito(53),
            (49, 20) => gelo + 6,
            (52, 1) => novo + 1,
            (54 | 64 | 172, 21) => return self.efeito(191),
            (57 | 93, 3) => novo + 2,
            (61, 21) => novo + 3,
            (66, 37) => return self.efeito(26),
            (72, 21) => return self.efeito(61),
            (80 | 103, 7) => magma + 6,
            (94, 21) => magma + 5,
            (101, 2) => return self.efeito(54),
            (101, 21) => novo + 4,
            (101, 35) => return self.efeito(26),
            (104, 21) => gelo + 2,
            (110, 21) => agua + 10,
            (112, 21) => novo + 5,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    /// Giga Freeze solicita o banco geral além das vozes da animação.
    pub(crate) fn giga_efeito(&mut self, idade:i32) {
        let k=match idade {1=>0,27=>1,_=>return};
        let _ = self.efeitos.try_send(Self::inicio_efe_gelo() + k);
    }
    /// Electric Cloud. Só disparar nos ciclos marcados dos MMD.
    /// 14, 37 e 107 não têm voz nem ruído dentro do próprio clipe.
    pub(crate) fn nuvem(&mut self, id: u32, idade: i32) {
        let raio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        let agua = raio + MEGALO.len() + ODOR.len();
        let novo = agua + AGUA.len() + MAGMA.len() + PERFUME.len() + TOSS.len();
        let slot = match (id, idade) {
            (4 | 83 | 128, 7) => agua,
            (4 | 83 | 128, 19) => agua + 1,
            (4 | 83 | 128, 22) => return self.efeito(26),
            (6, 21) => return self.efeito(193),
            (7, 18) => return self.efeito(195),
            (7, 19) => return self.efeito(9),
            (18 | 140, 16) => raio,
            (20, 21) => raio + 1,
            (32 | 152, 19) => return self.efeito(56),
            (33 | 75, 24) => raio + 3,
            (33 | 75, 26) => return self.efeito(38),
            (41, 19) => return self.efeito(141),
            (45, 7) => novo,
            (50 | 95, 5) => return self.efeito(143),
            (50 | 95, 21) => return self.efeito(144),
            (59, 21) => raio + 6,
            (67, 7) => return self.efeito(41),
            (67, 20) => novo + 1,
            _ => return,
        };
        let _ = self.efeitos.try_send(slot);
    }

    pub(crate) fn iniciar_filme(&mut self,p:&Path,esperadas:usize)->Option<Arc<AtomicU32>>{
        self._saida.as_ref()?;
        if std::fs::metadata(p).ok()?.len()!=12+esperadas as u64*4{return None;}
        let mut pcm=Pcm::ler(p,32000)?;
        if pcm.quadros!=esperadas || pcm.passo!=37800./32000. {return None;}
        let contador=Arc::new(AtomicU32::new(0));
        pcm.relogio=Some(contador.clone());
        self.discos.try_send((pcm,false)).ok()?;
        self.musica(VITROLA);
        Some(contador)
    }
    pub(crate) fn pausar_filme(&self,pausa:bool){self.controle.pausar_filme.store(pausa,Relaxed);}
    pub fn volume(&mut self, valor: f32) {
        if valor.is_finite() {
            self.controle
                .volume
                .store(valor.clamp(0., 1.).to_bits(), Relaxed);
        }
    }
}

#[derive(Default)]
struct Pcm {
    relogio: Option<Arc<AtomicU32>>,
    dados: Vec<u8>,
    passo: f64,
    quadros: usize,
    retorno: usize,
}

impl Pcm {
    fn ler(caminho: &Path, hz: u32) -> Option<Self> {
        let dados = std::fs::read(caminho).ok()?;
        if dados.len() < 16 || dados.len() % 4 != 0 || &dados[..4] != b"PCM1" {
            return None;
        }
        let taxa = u32::from_le_bytes(dados[4..8].try_into().ok()?);
        let retorno = u32::from_le_bytes(dados[8..12].try_into().ok()?) as usize;
        let quadros = dados.len() / 4 - 3;
        if retorno >= quadros || !(8000..=192000).contains(&taxa) || hz == 0 {
            return None;
        }
        Some(Self {
            relogio:None,
            dados,
            passo: taxa as f64 / hz as f64,
            quadros,
            retorno,
        })
    }

    fn ler_quadro(&self, pos: usize) -> [f32; 2] {
        let i = 12 + 4 * pos;
        let amostra =
            |j: usize| i16::from_le_bytes([self.dados[j], self.dados[j + 1]]) as f32 / 32768.;
        [amostra(i), amostra(i + 2)]
    }

    fn proximo(&self, pos: &mut f64, repetir: bool) -> [f32; 2] {
        let i = *pos as usize;
        if i >= self.quadros {
            return [0.; 2];
        }
        let a = self.ler_quadro(i);
        let b = if i + 1 < self.quadros {
            self.ler_quadro(i + 1)
        } else if repetir {
            self.ler_quadro(self.retorno)
        } else {
            [0.; 2]
        };
        let t = (*pos - i as f64) as f32;
        *pos += self.passo;
        if let Some(t)=&self.relogio {
            // Uma escrita a cada 64 amostras de origem (~1,7 ms).
            if i / 64 != (*pos as usize)/64 || *pos >= self.quadros as f64 {
                t.store((*pos as usize).min(self.quadros) as u32,Relaxed);
            }
        }
        if repetir && *pos >= self.quadros as f64 {
            let excesso = *pos - self.quadros as f64;
            *pos = self.retorno as f64 + excesso % (self.quadros - self.retorno) as f64;
        }
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }
}

#[derive(Default)]
struct Faixa {
    arquivo: Pcm,
    pos: f64,
    ganho: f32,
}

const GINASIO: [(u8, &str); 8] = [
    (0,"ginasio-8-0"), (2,"ginasio-8-2"), (3,"ginasio-8-3"), (4,"ginasio-8-4"),
    (5,"ginasio-8-5"), (9,"ginasio-8-9"), (10,"ginasio-8-10"), (16,"ginasio-8-16"),
];
// Somente os oito timbres de VBALL ainda ausentes. Os índices do mixer
// são usize e vêm depois dos da academia, sem truncar a fila em 255.
const ESTATUA: [&str; 8] = [
    "estatua-voz-4-3-54", "estatua-voz-4-3-55", "estatua-voz-4-9-55",
    "estatua-voz-4-21-55", "estatua-voz-4-31-54", "estatua-voz-4-31-55",
    "estatua-voz-4-43-55", "estatua-voz-4-55-55",
];

const MEGALO: [&str; 7] = [
    "megalo-voz-4-16-55", "megalo-voz-4-18-55", "megalo-voz-4-28-54",
    "megalo-voz-4-29-55", "megalo-voz-4-36-55", "megalo-voz-4-42-55",
    "megalo-voz-4-53-55",
];

const ODOR: [&str; 2] = ["odor-voz-4-11-54", "odor-voz-4-35-54"];

const AGUA: [&str; 11] = [
    "agua-voz-4-4-54", "agua-voz-4-4-55", "agua-voz-4-10-53",
    "agua-voz-4-23-55", "agua-voz-4-40-55", "agua-voz-4-46-55",
    "agua-voz-4-51-55", "agua-voz-4-63-55", "agua-voz-4-65-55",
    "agua-voz-4-67-54", "agua-voz-4-67-55",
];

const MAGMA: [&str; 8] = [
    "magma-voz-4-5-54", "magma-voz-4-10-54", "magma-voz-4-19-54", "magma-voz-4-32-55",
    "magma-voz-4-53-54", "magma-voz-4-58-55", "magma-voz-4-64-54", "magma-voz-4-64-55",
];

const GUINDASTE: [&str; 4] = [
    "guindaste-voz-4-26-55", "guindaste-efe-42", "guindaste-efe-43", "guindaste-efe-44",
];
const SLOT_GUINDASTE: usize = SLOT_MELTDOWN + MELTDOWN.len();
const MELTDOWN: [&str; 1] = ["meltdown-efe-22"];
const SLOT_MELTDOWN: usize = SLOT_AURORA + AURORA.len();
const AURORA: [&str; 1] = ["aurora-efe-33"];
const SLOT_AURORA: usize = 351;
const ARREMESSO: [&str; 3] = ["arremesso-efe-53", "arremesso-efe-51", "arremesso-efe-54"];
const LAGRIMA: [&str; 4] = [
    "lagrima-voz-81", "lagrima-efe-59", "lagrima-efe-36", "lagrima-efe-37",
];
const TREMAR: [&str; 1] = ["tremar-efe-21"];
const TEMPESTADE: [&str; 3] = [
    "tempestade-voz-4-29-54",
    "tempestade-voz-4-69-53",
    "tempestade-efe-30",
];
const VENENO: [&str; 3] = ["veneno-efe-19", "veneno-efe-31", "veneno-efe-7"];

const ESTATICA: [&str; 1] = ["estatica-efe-24"];

const LASER: [&str; 2] = ["laser-efe-17", "laser-efe-16"];

const FURACAO: [&str; 3] = [
    "furacao-voz-4-55-53", "furacao-voz-4-56-53", "furacao-efe-41",
];

const FEIXE: [&str; 4] = [
    "feixe-voz-4-9-54", "feixe-voz-4-32-54", "feixe-voz-4-41-55", "feixe-efe-3",
];

const MERGULHO: [&str; 6] = [
    "mergulho-voz-4-8-54", "mergulho-voz-4-34-55", "mergulho-voz-4-54-55",
    "mergulho-efe-14", "mergulho-voz-4-61-55", "mergulho-efe-6",
];

const AGULHA: [&str; 1] = ["agulha-efe-12"];
const GIRO: [&str; 2] = ["giro-efe-2", "giro-efe-29"];
const VENTO: [&str; 3] = ["vento-efe-0", "vento-efe-28", "vento-efe-20"];
const GIGA_EFE: [&str; 2] = ["giga-efe-1", "giga-efe-38"];
const INVERNO: [&str; 3] = ["inverno-voz-4-10-55", "inverno-voz-4-69-55", "inverno-efe-40"];

const GIGA: [&str; 6] = [
    "giga-voz-4-21-54", "giga-voz-4-46-54", "giga-voz-4-51-54",
    "giga-voz-4-55-54", "giga-voz-4-59-55", "giga-voz-4-69-54",
];

const NUVEM: [&str; 2] = ["nuvem-voz-4-39-55", "nuvem-voz-4-57-55"];

const TOSS: [&str; 3] = ["toss-voz-4-11-55", "toss-voz-4-35-55", "toss-voz-4-47-55"];

const PERFUME: [&str; 5] = [
    "perfume-voz-4-17-54", "perfume-voz-4-23-54", "perfume-voz-4-26-54",
    "perfume-voz-4-34-54", "perfume-voz-4-54-54",
];

// SB 33 tem fase própria para cada participante. O PCM inclui as repetições
// ADPCM de toda a raiz. Não repetir pelo início nem avançar durante uma pausa.
#[derive(Clone, Copy, Default)]
struct VozAurora {
    serie: u32,
    pos: f64,
    limite: f64,
}

struct Mixer {
    aurora: [VozAurora; 4],
    trilhas: [Faixa; 4],
    vitrola: Option<(Faixa, bool)>,
    hz: u32,
    efeitos: Vec<Pcm>,
    vozes: [Option<(usize, f64)>; 12],
    proxima: usize,
    passo_fade: f32,
    volume: f32,
}

impl Mixer {
    fn novo(dir: &Path, hz: u32) -> Self {
        let ler =
            |nome| Pcm::ler(&dir.join("som").join(format!("{nome}.pcm")), hz).unwrap_or_default();
        Self {
            hz,
            vitrola: None,
            trilhas: MUSICAS.map(|n| Faixa {
                arquivo: ler(n),
                ..Faixa::default()
            }),
            efeitos: EFEITOS.into_iter().chain(GINASIO.map(|(_,nome)| nome)).chain(ESTATUA).chain(MEGALO).chain(ODOR).chain(AGUA).chain(MAGMA).chain(PERFUME).chain(TOSS).chain(NUVEM).chain(GIGA).chain(GIGA_EFE).chain(INVERNO).chain(VENTO).chain(GIRO).chain(AGULHA).chain(MERGULHO).chain(FEIXE).chain(FURACAO).chain(LASER).chain(ESTATICA).chain(VENENO).chain(TEMPESTADE).chain(TREMAR).chain(LAGRIMA).chain(ARREMESSO).chain(AURORA).chain(MELTDOWN).chain(GUINDASTE).map(ler).collect(),
            vozes: [None; 12],
            aurora: [VozAurora::default(); 4],
            proxima: 0,
            passo_fade: 1. / (0.45 * hz as f32),
            volume: 0.,
        }
    }

    fn trocar_disco(&mut self, mut arquivo: Pcm, repetir: bool) {
        arquivo.passo *= 32000. / self.hz as f64;
        self.vitrola = Some((
            Faixa {
                arquivo,
                ..Faixa::default()
            },
            repetir,
        ));
    }

    // Uma leitura por bloco de áudio, sem alocações. A cada ciclo do
    // combate liberam-se 1600 quadros estéreo do PCM de 32 kHz.
    fn sincronizar_aurora(&mut self, controle: &Controle) {
        for (voz, canal) in self.aurora.iter_mut().zip(&controle.aurora) {
            let estado = canal.load(Relaxed);
            let idade = estado & 255;
            let serie = estado & !255;
            if serie != voz.serie || idade == 0 {
                voz.serie = serie;
                voz.pos = 0.;
            }
            voz.limite = f64::from(idade * 1600);
            // Se a simulação avançou vários ciclos entre dois blocos, manter
            // no máximo um ciclo já decorrido mais o ciclo em andamento.
            voz.pos = voz.pos.max(voz.limite - 3200.);
        }
    }

    fn tocar(&mut self, id: usize) {
        let i = self
            .vozes
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.proxima);
        self.vozes[i] = Some((id, 0.));
        self.proxima = (i + 1) % self.vozes.len();
    }

    fn quadro(&mut self, faixa: u8, volume: f32) -> [f32; 2] {
        let mut mix = [0.; 2];
        for (i, t) in self.trilhas.iter_mut().enumerate() {
            if faixa == i as u8 {
                t.ganho = (t.ganho + self.passo_fade).min(1.);
            } else if t.ganho > 0. {
                t.ganho = (t.ganho - self.passo_fade).max(0.);
                if t.ganho == 0. {
                    t.pos = 0.;
                    continue;
                }
            } else {
                continue;
            }
            let [l, r] = t.arquivo.proximo(&mut t.pos, true);
            mix[0] += l * t.ganho * 0.74;
            mix[1] += r * t.ganho * 0.74;
        }
        if let Some((t, repetir)) = &mut self.vitrola {
            if faixa == VITROLA {
                t.ganho = (t.ganho + self.passo_fade).min(1.);
            } else {
                t.ganho = (t.ganho - self.passo_fade).max(0.);
            }
            if t.ganho > 0. {
                let [l, r] = t.arquivo.proximo(&mut t.pos, *repetir);
                mix[0] += l * t.ganho * 0.74;
                mix[1] += r * t.ganho * 0.74;
            }
        }
        for voz in &mut self.vozes {
            if let Some((id, pos)) = voz {
                let pcm = &self.efeitos[*id];
                let [l, r] = pcm.proximo(pos, false);
                mix[0] += l;
                mix[1] += r;
                if *pos >= pcm.quadros as f64 {
                    *voz = None;
                }
            }
        }
        for voz in &mut self.aurora {
            if voz.pos < voz.limite {
                let [l, r] = self.efeitos[SLOT_AURORA].proximo(&mut voz.pos, false);
                mix[0] += l;
                mix[1] += r;
            }
        }
        let passo = 30. * self.passo_fade;
        self.volume += (volume - self.volume).clamp(-passo, passo);
        mix.map(|v| {
            let x = v * self.volume;
            if x.abs() <= 0.8 {
                x
            } else {
                x.signum() * (0.8 + 0.19 * ((x.abs() - 0.8) / 0.19).tanh())
            }
        })
    }
}

fn abrir(
    dir: &Path,
    controle: Arc<Controle>,
    fila: Receiver<usize>,
    entrada: Receiver<(Pcm, bool)>,
) -> Option<Stream> {
    let dispositivo = cpal::default_host().default_output_device()?;
    let padrao = dispositivo.default_output_config().ok()?;
    let config: StreamConfig = padrao.clone().into();
    if config.channels == 0 || config.sample_rate.0 == 0 {
        return None;
    }
    let mix = Mixer::novo(dir, config.sample_rate.0);
    let stream = match padrao.sample_format() {
        SampleFormat::F32 => saida::<f32>(&dispositivo, &config, mix, controle, fila, entrada),
        SampleFormat::I16 => saida::<i16>(&dispositivo, &config, mix, controle, fila, entrada),
        SampleFormat::U16 => saida::<u16>(&dispositivo, &config, mix, controle, fila, entrada),
        SampleFormat::I32 => saida::<i32>(&dispositivo, &config, mix, controle, fila, entrada),
        SampleFormat::F64 => saida::<f64>(&dispositivo, &config, mix, controle, fila, entrada),
        _ => None,
    }?;
    stream.play().ok()?;
    Some(stream)
}

fn saida<T: SizedSample + FromSample<f32>>(
    dispositivo: &cpal::Device,
    config: &StreamConfig,
    mut mix: Mixer,
    controle: Arc<Controle>,
    fila: Receiver<usize>,
    entrada: Receiver<(Pcm, bool)>,
) -> Option<Stream> {
    let canais = config.channels as usize;
    dispositivo
        .build_output_stream(
            config,
            move |dados: &mut [T], _| {
                if let Ok((pcm, repetir)) = entrada.try_recv() {
                    mix.trocar_disco(pcm, repetir);
                }
                for id in fila.try_iter().take(16) {
                    mix.tocar(id);
                }
                mix.sincronizar_aurora(&controle);
                if controle.pausar_filme.load(Relaxed) {
                    dados.fill(T::from_sample(0.));
                    return;
                }
                let faixa = controle.faixa.load(Relaxed);
                let volume = f32::from_bits(controle.volume.load(Relaxed));
                for amostra in dados.chunks_exact_mut(canais) {
                    let [l, r] = mix.quadro(faixa, volume);
                    if canais == 1 {
                        amostra[0] = T::from_sample((l + r) * 0.5);
                    } else {
                        amostra[0] = T::from_sample(l);
                        amostra[1] = T::from_sample(r);
                        amostra[2..].fill(T::from_sample(0.));
                    }
                }
            },
            |_| {},
            None,
        )
        .ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vitrola_offline() {
        let dir = Path::new("recursos");
        let mut mixer = Mixer::novo(dir, 48000);
        for id in 0..63 {
            let arquivo = Pcm::ler(&dir.join(format!("som/vitrola/{id:02}.pcm")), 32000)
                .expect("faixa ausente");
            let repetir = arquivo.retorno > 0;
            mixer.trocar_disco(arquivo, repetir);
            let mut pico = 0f32;
            for _ in 0..144000 {
                let [l, r] = mixer.quadro(VITROLA, 0.8);
                assert!(l.abs() <= 1. && r.abs() <= 1.);
                pico = pico.max(l.abs()).max(r.abs());
            }
            assert!(pico > 0.001, "faixa {id} sem sinal");
            let (t, _) = mixer.vitrola.as_mut().unwrap();
            t.pos = t.arquivo.quadros as f64 - 0.1;
            t.arquivo.proximo(&mut t.pos, repetir);
            if repetir {
                assert!((t.pos - t.arquivo.retorno as f64).abs() < 1.)
            } else {
                assert_eq!(t.arquivo.proximo(&mut t.pos, false), [0.; 2])
            }
        }
    }

    #[test]
    fn mixer_offline() {
        let pasta = Path::new(file!())
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("recursos");
        let mut mix = Mixer::novo(&pasta, 48_000);
        for (i, t) in mix.trilhas.iter_mut().enumerate() {
            let a = &t.arquivo;
            assert!(a.quadros > 25 * 32000);
            assert!(a.retorno > 0 && a.retorno < a.quadros);
            let mut pos = a.quadros as f64 - 0.5;
            let antes = a.proximo(&mut pos, true);
            assert!((pos - a.retorno as f64).abs() < 1.);
            let depois = a.proximo(&mut pos, true);
            for c in 0..2 {
                assert!((antes[c] - depois[c]).abs() < 0.035, "emenda da faixa {i}");
            }
        }
        for faixa in 0..4 {
            let mut pico: f32 = 0.;
            for _ in 0..96_000 {
                let [l, r] = mix.quadro(faixa, 0.86);
                pico = pico.max(l.abs()).max(r.abs());
                assert!(l.abs() <= 1. && r.abs() <= 1.);
            }
            assert!(pico > 0.01);
        }
        for _ in 0..48000 {
            mix.quadro(MUDO, 1.);
        }
        assert_eq!(mix.quadro(MUDO, 1.), [0.; 2]);
        // O roteiro de KODA refere os efeitos por índice. A ordem importa
        // mesmo quando dois tons compartilham o mesmo número de quadros.
        let koda = [218_820usize, 50_266, 88_826, 35_494, 108_089, 41_611];
        for (i, quadros) in koda.into_iter().enumerate() {
            let slot = 20 + i;
            assert_eq!(EFEITOS[slot], format!("tyrannomon-8-{}", 5 + i));
            let pcm = &mix.efeitos[slot];
            assert_eq!(pcm.quadros, quadros, "PCM no slot {slot}");
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let canion = [
            ("268", 4_829usize), ("8-0", 148_684), ("8-1", 18_530), ("8-4", 43_155),
            ("8-5", 35_515), ("8-8", 106_833), ("8-11", 32_834), ("8-13", 59_490),
            ("260", 13_654), ("261", 25_844), ("266", 5_364), ("270", 32_183),
            ("276", 11_378), ("277", 16_142), ("280", 43_456), ("281", 26_982),
            ("voz-3-0-49", 17_392), ("voz-3-0-52", 21_456), ("voz-4-1-53", 17_658),
            ("voz-4-1-54", 32_042), ("voz-4-16-53", 19_830), ("voz-4-19-53", 36_409),
            ("voz-4-19-55", 15_767), ("voz-4-27-54", 17_392), ("voz-4-33-54", 31_194),
            ("voz-4-36-54", 29_427), ("voz-4-38-54", 19_018), ("voz-4-43-54", 72_646),
            ("voz-4-59-54", 34_459), ("voz-4-61-54", 54_289), ("voz-4-68-55", 9_828),
        ];
        for (i, (som, quadros)) in canion.into_iter().enumerate() {
            let slot = 26 + i;
            assert_eq!(EFEITOS[slot], format!("canion-{som}"));
            let pcm = &mix.efeitos[slot];
            assert_eq!(pcm.quadros, quadros, "PCM no slot {slot}");
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        for id in 0..mix.efeitos.len() {
            mix.tocar(id);
            let mut pico: f32 = 0.;
            // A saída de Meteormon dura quase sete segundos.
            let pcm=&mix.efeitos[id as usize];
            assert!(pcm.quadros>0 && pcm.passo>0.);
            let duracao=(pcm.quadros as f64/pcm.passo).ceil() as usize;
            for _ in 0..duracao+1 {
                let [l, r] = mix.quadro(MUDO, 1.);
                pico = pico.max(l.abs()).max(r.abs());
            }
            assert!(pico > 0.01 && pico <= 1.);
            assert!(mix.vozes.iter().all(Option::is_none));
        }
        for i in 0..40 {
            mix.tocar(i % mix.efeitos.len());
        }
        for _ in 0..48_000 {
            let [l, r] = mix.quadro(3, 1.);
            assert!(l.abs() <= 1. && r.abs() <= 1.);
        }
        for _ in 0..4800 {
            mix.quadro(3, 0.);
        }
        assert_eq!(mix.quadro(3, 0.), [0.; 2]);
    }

    #[test]
    fn shellmon_ambiente_voz_e_passos_da_fortaleza() {
        let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&pasta, 48_000);
        for (k, (chave, n)) in [
            ("8-2", 120_930usize), ("8-3", 4_308), ("8-9", 20_860), ("8-12", 40_148),
            ("voz-4-30-55", 9_367), ("273", 73_207), ("274", 18_042),
            ("275", 8_410), ("282", 20_806),
        ].into_iter().enumerate() {
            let slot = 57 + k;
            assert_eq!(EFEITOS[slot], format!("shellmon-{chave}"));
            let pcm = &mix.efeitos[slot];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
            assert_eq!(pcm.retorno, 0);
        }
        assert_eq!(EFEITOS[16], "drimogemon-269");
        assert_eq!(EFEITOS[26], "canion-268");
    }

    #[test]
    fn whamon_agua_submarino_e_vozes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (k, (chave, n)) in [
            ("8-2", 62_578), ("8-3", 86_878), ("8-4", 95_411),
            ("8-5", 66_548), ("8-6", 149_528),
            ("voz-4-22-54", 53_314), ("voz-4-22-55", 48_112),
        ].into_iter().enumerate() {
            let slot = 66 + k;
            assert_eq!(EFEITOS[slot], format!("whamon-{chave}"));
            let pcm = &mix.efeitos[slot];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
            assert_eq!(pcm.retorno, 0);
        }
        assert_eq!(EFEITOS[12], "angemon-8-11");
        assert_eq!(mix.efeitos[12].quadros, 108_089);
        assert_eq!(EFEITOS[15], "drimogemon-259");
        assert_eq!(EFEITOS[62], "shellmon-273");
    }

    #[test]
    fn fatorial_ambiente_e_vozes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let tamanhos = [
            160427, 56320, 107439, 26251, 28851, 71816, 37872, 54965,
            40148, 26007, 8615, 44901, 42761, 33321, 24381, 31072,
            51526, 57540, 42098, 40960, 53065, 40960, 47462, 61115,
            46812, 38522, 44211, 14467, 40798, 31858, 41448, 45837,
            23573, 33637, 10135, 23220, 43074, 87447,
        ];
        for (k, n) in tamanhos.into_iter().enumerate() {
            let p = &mix.efeitos[k + 73];
            assert_eq!(p.quadros, n);
            assert_eq!(p.passo, 32_000. / 48_000.);
            assert_eq!(p.retorno, 0);
        }
        for (k, n) in [2, 3, 4, 5, 6, 9, 11, 13].into_iter().enumerate() {
            assert_eq!(EFEITOS[73 + k], format!("fatorial-8-{n}"));
        }
        assert_eq!(EFEITOS[12], "angemon-8-11");
        assert_eq!(EFEITOS[81], "fatorial-voz-3-2-52");
        assert_eq!(EFEITOS[90], "fatorial-voz-3-2-50");
    }

    #[test]
    fn ninjamon_rajada_aparicao_e_voz() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (id, n) in [(111, 86_336), (112, 7_234), (113, 42_841)] {
            assert_eq!(mix.efeitos[id].quadros, n);
            assert_eq!(mix.efeitos[id].passo, 32_000. / 48_000.);
            assert_eq!(mix.efeitos[id].retorno, 0);
        }
        assert_eq!(EFEITOS[12], "angemon-8-11");
    }

    #[test]
    fn leomon_impacto_tabuleta_e_credito() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (id, n) in [(114, 40_351), (115, 15_132), (116, 2_713)] {
            assert_eq!(mix.efeitos[id].quadros, n);
            assert_eq!(mix.efeitos[id].passo, 32_000. / 48_000.);
            assert_eq!(mix.efeitos[id].retorno, 0);
        }
        assert_eq!(EFEITOS[19], "kabuterimon-8-17");
        assert_eq!(EFEITOS[35], "canion-261");
    }

    #[test]
    fn kokatorimon_grito_e_vozes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (i,n) in [
            (117, 41976), (118, 40148), (119, 46162), (120, 39660), (121, 62578),
            (122, 25194), (123, 32834), (124, 21324), (125, 20318), (126, 37872),
            (127, 25682), (128, 28927), (129, 35759), (130, 19668), (131, 38035),
            (132, 36247), (133, 32346), (134, 41448), (135, 21901), (136, 25032),
            (137, 19993), (138, 23894), (139, 49575), (140, 18849), (141, 27632),
            (142, 14467), (143, 36192), (144, 21353), (145, 25844), (146, 52826),
            (147, 36409),
        ] {
            assert_eq!(mix.efeitos[i].quadros,n);
            assert_eq!(mix.efeitos[i].passo,32_000. / 48_000.);
            assert_eq!(mix.efeitos[i].retorno,0);
        }
        assert_eq!(EFEITOS[12], "angemon-8-11");
        assert_eq!(EFEITOS[143], "kokatorimon-voz-4-44-54");
        assert_eq!(EFEITOS[144], "kokatorimon-voz-4-44-55");
    }

    #[test]
    fn etemon_impacto_e_vozes_originais() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(EFEITOS[12], "angemon-8-11");
        for (i,n) in [70994,4636,10728,13324,10728].into_iter().enumerate() {
            assert_eq!(mix.efeitos[148+i].quadros,n);
            assert_eq!(mix.efeitos[148+i].retorno,0);
        }
    }

    #[test]
    fn vademon_aproximacao_e_aviso() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(mix.efeitos[12].quadros, 108_089);
        for (i,n) in [68308,8453].into_iter().enumerate() {
            assert_eq!(mix.efeitos[153+i].quadros,n);
            assert_eq!(mix.efeitos[153+i].retorno,0);
        }
    }

    #[test]
    fn monochromon_sons_de_balcao() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(mix.efeitos[12].quadros, 108_089);
        for (i,n) in [44374,62619,28451].into_iter().enumerate() {
            assert_eq!(mix.efeitos[155+i].quadros,n);
            assert_eq!(mix.efeitos[155+i].retorno,0);
        }
    }

    #[test]
    fn garurumon_notas_dos_dois_duelos() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(mix.efeitos[12].quadros,108_089);
        for (i,n) in [45187,22453].into_iter().enumerate() {
            assert_eq!(mix.efeitos[158+i].quadros,n);
            assert_eq!(mix.efeitos[158+i].retorno,0);
        }
    }

    #[test]
    fn estatua_marcas_mmd_preservam_a_academia_e_a_voz_de_egar() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len();
        assert!(inicio > usize::from(u8::MAX));
        for (i, n) in [41976,17067,25682,17505,64366,62416,35759,18205].into_iter().enumerate() {
            let pcm = &mix.efeitos[inicio + i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        // A fila real recebe tanto os slots do roteiro como os novos.
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        for (i, (nota, _)) in GINASIO.into_iter().enumerate() {
            s.efeito_ginasio(nota);
            assert_eq!(rx.try_recv(), Ok(EFEITOS.len() + i));
        }
        let fichas: Vec<[u32; 3]> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-estatua.json")
        ).unwrap();
        let mut total = 0;
        for [id, _, n] in fichas {
            let mut sons = vec![];
            for q in 0..=n as i32 + 2 {
                s.estatua(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperados = match id {
                6 | 100 | 130 => vec![(17, 193)],
                22 | 105 => vec![(3, 158), (17, 159)],
                23 | 108 => vec![(16, inicio + 3)],
                24 => vec![(17, 72)],
                26 => vec![(5, 186), (17, 187)],
                35 | 91 => vec![(2, inicio + 4), (17, inicio + 5), (21, 10)],
                49 => vec![(16, inicio + 6)],
                54 | 64 => vec![(17, 191)],
                61 => vec![(19, inicio + 7)],
                71 => vec![(4, inicio), (21, inicio + 1)],
                104 => vec![(21, inicio + 2)],
                144 => vec![],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperados, "ator {id}");
            total += sons.len();
        }
        assert_eq!(total, 25);
    }

    #[test]
    fn megalo_marcas_dos_clipes_sem_repetir_as_missoes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len();
        assert_eq!(inicio, 266);
        for (i, n) in [11703, 47999, 34296, 13491, 13795, 50225, 14954].into_iter().enumerate() {
            let nota = &mix.efeitos[inicio + i];
            assert_eq!(nota.quadros, n);
            assert_eq!(nota.retorno, 0);
            assert_eq!(nota.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let fichas: Vec<[u32; 3]> = serde_json::from_str(
            include_str!("../recursos/dados/clipes-megalo.json")
        ).unwrap();
        assert_eq!(fichas.len(), 26);
        let mut total = 0;
        for [id, _, n] in fichas {
            let mut sons = vec![];
            for q in 0..=n as i32 + 2 {
                s.megalo(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                5 | 14 | 130 | 131 | 168 => vec![],
                6 => vec![(17, 193)],
                7 => vec![(14, 195), (15, 9)],
                18 | 140 => vec![(13, 266)],
                20 | 85 => vec![(17, 267)],
                32 => vec![(15, 268)],
                33 | 75 => vec![(17, 269)],
                37 | 107 => vec![(2, 50)],
                40 => vec![(5, 51), (19, 270)],
                41 => vec![(19, 141)],
                42 | 65 => vec![(17, 152), (21, 26)],
                48 | 63 => vec![(17, 271)],
                50 => vec![(3, 143), (17, 144)],
                56 => vec![(17, 207)],
                59 => vec![(3, 147), (16, 272)],
                115 => vec![(17, 191)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "ator {id}");
            total += sons.len();
        }
        assert_eq!(total, 27);
        // 130 também usa o canal de gelo fora do repertório do guardião.
        s.estatua(130, 17);
        s.megalo(130, 17);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![193]);
    }

    #[test]
    fn odor_toca_as_onze_marcas_sem_confundir_a_voz_do_numemon() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len();
        assert_eq!(inicio, 273);
        for (i, n) in [38360, 44901].into_iter().enumerate() {
            let pcm = &mix.efeitos[inicio + i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_ODOR {
            let mut sons = vec![];
            for idade in 0..=n as i32 + 2 {
                s.odor(id, idade);
                sons.extend(rx.try_iter().map(|v| (idade, v)));
            }
            let esperado = match id {
                11 | 87 | 135 => vec![(28, 273)],
                39 | 73 => vec![(14, 274)],
                53 => vec![(3, 10), (6, 10), (9, 10), (18, 245), (42, 10), (45, 10)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "ator {id}");
            total += sons.len();
        }
        assert_eq!(total, 11);
        for idade in 0..=50 {
            s.odor(3, idade);
        }
        assert!(rx.try_recv().is_err());
        s.megalo(59, 16);
        s.odor(135, 28);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![272, 273]);
    }

    #[test]
    fn agua_usa_os_slots_de_gelo_e_as_vozes_da_palmon() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len() + ODOR.len();
        assert_eq!(inicio, 275);
        for (i, n) in [26332, 19643, 37934, 6434, 10728, 12841,
                       10540, 9627, 14954, 47137, 16542].into_iter().enumerate() {
            let pcm = &mix.efeitos[inicio + i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_AGUA {
            let mut sons = vec![];
            for idade in 0..=n as i32 + 2 {
                s.agua(id, idade);
                sons.extend(rx.try_iter().map(|v| (idade, v)));
            }
            let esperado = match id {
                4 | 83 | 128 => vec![(7, 275), (21, 276)],
                10 => vec![(21, 277)],
                23 => vec![(21, 261)],
                24 => vec![(21, 72)],
                25 => vec![(15, 9), (21, 278)],
                35 | 91 => vec![(4, 262), (21, 263)],
                46 | 86 | 164 => vec![(21, 279)],
                49 => vec![(2, 53), (20, 264)],
                52 => vec![(21, 280)],
                57 => vec![(21, 281)],
                61 => vec![(21, 265)],
                78 => vec![(21, 282)],
                81 => vec![(21, 283)],
                109 => vec![(21, 151)],
                110 => vec![(2, 284), (21, 285)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "ator {id}");
            total += sons.len();
        }
        assert_eq!(total, 28);
        for idade in 0..=50 {
            s.agua(3, idade);
        }
        assert!(rx.try_recv().is_err());
        s.odor(39, 14);
        s.agua(4, 7);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![274, 275]);
    }

    #[test]
    fn magma_usa_as_trinta_e_nove_marcas_inclusive_as_de_ninjamon() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len();
        assert_eq!(inicio, 286);
        for (i, n) in [34134, 33450, 23488, 15117, 43886, 23903, 47625, 7012]
            .into_iter().enumerate()
        {
            let pcm = &mix.efeitos[inicio + i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_MAGMA {
            let mut sons = vec![];
            for idade in 0..=n as i32 + 2 {
                s.magma(id, idade);
                sons.extend(rx.try_iter().map(|v| (idade, v)));
            }
            let esperado = match id {
                3 | 84 | 98 => vec![(6, 258), (27, 259)],
                5 | 129 => vec![(3, 286), (27, 219)],
                9 | 133 => vec![(27, 260), (38, 10)],
                10 => vec![(20, 287)],
                21 => vec![(28, 288)],
                22 => vec![(6, 158), (27, 159)],
                34 | 89 | 154 => vec![(27, 61)],
                36 => vec![(26, 289)],
                56 => vec![(26, 207), (38, 10)],
                58 | 175 => vec![(27, 113), (38, 26)],
                59 => vec![(2, 290), (25, 272)],
                69 | 101 => vec![(11, 54), (27, 26)],
                80 | 97 => vec![(5, 292), (27, 293)],
                113 => vec![(27, 291)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "ator {id}");
            if id == 175 {
                for &(idade, slot) in &sons {
                    assert_eq!(crate::atores::som_ninjamon(id, 46, (idade - 1) as u32),
                               Some(slot as u8));
                }
            }
            total += sons.len();
        }
        assert_eq!(total, 39);
        for idade in 0..=50 {
            s.magma(144, idade);
        }
        assert!(rx.try_recv().is_err());
        s.agua(110, 21);
        s.magma(5, 3);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![285, 286]);
    }

    #[test]
    fn perfume_confere_vinte_tres_marcas_sem_repetir_ninjamon() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len() + MAGMA.len();
        assert_eq!(inicio, 294);
        for (i, n) in [25682, 18119, 34072, 9764, 35922].into_iter().enumerate() {
            let pcm = &mix.efeitos[inicio + i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_PERFUME {
            let mut sons = vec![];
            for idade in 0..=n as i32 + 2 {
                s.perfume(id, idade);
                sons.extend(rx.try_iter().map(|v| (idade, v)));
            }
            let esperado = match id {
                10 => vec![(8, 287)],
                19 | 51 => vec![(7, 294)],
                24 => vec![(9, 72)],
                25 | 77 | 99 => vec![(6, 295)],
                28 => vec![(7, 296)],
                35 | 91 => vec![(6, 263)],
                38 => vec![(3, 297)],
                46 | 86 => vec![(6, 279)],
                55 => vec![(5, 41), (6, 171)],
                57 => vec![(6, 281)],
                58 | 175 => vec![(6, 113), (22, 26)],
                60 => vec![(7, 298)],
                111 => vec![(6, 268)],
                141 => vec![(11, 294)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "ator {id}");
            if id == 175 {
                for &(idade, slot) in &sons {
                    assert_eq!(crate::atores::som_ninjamon(id, 48, (idade - 1) as u32),
                               Some(slot as u8));
                }
            }
            total += sons.len();
        }
        assert_eq!(total, 23);
        // Vale a ficha da luta. Binários derivados da mesma espécie podem
        // possuir âncora no EFE, sem ter a técnica na lista do MMD.
        for id in [79, 93, 134, 146, 147, 150, 155, 158, 164, 169, 173, 176] {
            for idade in 0..=35 {
                s.perfume(id, idade);
            }
        }
        assert!(rx.try_recv().is_err());
        s.magma(80, 27);
        s.perfume(19, 7);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![293, 294]);
    }

    #[test]
    fn toss_confere_quatorze_marcas_e_preserva_o_perfume() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len() + MAGMA.len() + PERFUME.len();
        assert_eq!(inicio, 299);
        for (i, n) in [(8usize, 2764), (249, 37231), (299, 21781), (300, 20293), (301, 15442)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_TOSS {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.toss(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                11 | 87 => vec![(11, 8), (16, 8), (21, 8), (26, 8), (36, 299)],
                39 | 73 => vec![(36, 300)],
                53 => vec![(6, 249), (36, 301)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado);
            total += sons.len();
        }
        assert_eq!(total, 14);
        for id in [135, 159, 171] {
            for q in 1..=47 { s.toss(id, q); }
        }
        assert!(rx.try_recv().is_err());
        s.perfume(60, 7);
        s.toss(11, 36);
        s.toss(53, 36);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![298, 299, 301]);
    }

    #[test]
    fn nuvem_confere_trinta_marcas_e_tres_clipes_silenciosos() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len() + MAGMA.len() + PERFUME.len() + TOSS.len();
        assert_eq!(inicio, 302);
        for (i, n) in [(302usize, 24381), (303, 9779)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_NUVEM {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.nuvem(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                4 | 83 | 128 => vec![(7,275), (19,276), (22,26)],
                6 => vec![(21,193)],
                7 => vec![(18,195), (19,9)],
                14 | 37 | 107 => vec![],
                18 | 140 => vec![(16,266)],
                20 => vec![(21,267)],
                32 | 152 => vec![(19,56)],
                33 | 75 => vec![(24,269), (26,38)],
                41 => vec![(19,141)],
                45 => vec![(7,302)],
                50 | 95 => vec![(5,143), (21,144)],
                59 => vec![(21,272)],
                67 => vec![(7,41), (20,303)],
                _ => panic!("ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado);
            total += sons.len();
        }
        assert_eq!(total, 30);
        for id in [74, 85, 90, 100, 130, 131, 138, 142, 153, 157, 161, 163, 168] {
            for q in 1..=45 { s.nuvem(id, q); }
        }
        assert!(rx.try_recv().is_err());
        s.toss(53, 36);
        s.nuvem(45, 7);
        s.nuvem(67, 20);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![301,302,303]);
    }

    #[test]
    fn giga_todas_as_quarenta_e_duas_marcas_incluindo_os_dois_chefes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len() + MAGMA.len() + PERFUME.len() + TOSS.len() + NUVEM.len();
        assert_eq!(inicio, 304);
        for (i, n) in [(304usize, 26982), (305, 51715), (306, 52176),
                       (307, 46812), (308, 24056), (309, 61115)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_GIGA {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.giga(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                4 => vec![(7, 275), (27, 276)],
                6 | 100 | 130 => vec![(10, 192), (27, 193)],
                10 => vec![(21, 287)],
                22 | 105 | 144 => vec![(3, 158), (21, 159)],
                23 => vec![(21, 304)],
                24 => vec![(21, 72)],
                26 => vec![(3, 186), (21, 187)],
                35 => vec![(21, 263)],
                37 | 107 => vec![(2, 50)],
                49 => vec![(2, 53), (20, 264)],
                52 => vec![(1, 305)],
                54 | 64 | 172 => vec![(21, 191)],
                57 | 93 => vec![(3, 306)],
                61 => vec![(21, 307)],
                66 => vec![(37, 26)],
                72 => vec![(21, 61)],
                80 | 103 => vec![(7, 292)],
                94 => vec![(21, 291)],
                101 => vec![(2, 54), (21, 308), (35, 26)],
                104 => vec![(21, 260)],
                110 => vec![(21, 285)],
                112 => vec![(21, 309)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 42);
        for id in [9, 34, 69, 78, 81, 83, 89, 91, 97, 108, 128, 133, 134, 145,
                   146, 148, 154, 155, 157, 167, 170, 176] {
            for q in 1..=51 { s.giga(id, q); }
        }
        assert!(rx.try_recv().is_err());
        s.nuvem(67, 20);
        s.giga(23, 21);
        s.giga(112, 21);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![303, 304, 309]);
    }

    #[test]
    fn inverno_confere_49_marcas_e_dois_clipes_silenciosos() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        let inicio = EFEITOS.len() + GINASIO.len() + ESTATUA.len() + MEGALO.len()
            + ODOR.len() + AGUA.len() + MAGMA.len() + PERFUME.len() + TOSS.len() + NUVEM.len() + GIGA.len() + GIGA_EFE.len();
        assert_eq!(inicio, 312);
        for (i, n) in [(312usize, 23089), (313, 33002), (314, 37108)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_INVERNO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.inverno(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                4 | 35 => vec![],
                10 => vec![(16, 312), (28, 312), (43, 312)],
                22 | 105 => vec![(1, 158), (8, 159), (52, 15)],
                23 | 108 => vec![(17, 261), (25, 261), (33, 261)],
                24 => vec![(11, 71), (36, 71)],
                26 => vec![(7, 187)],
                37 => vec![(2, 50)],
                49 => vec![(15, 264)],
                52 => vec![(10, 10), (17, 10), (22, 10), (29, 10), (34, 10), (41, 10), (46, 10)],
                54 | 64 => vec![(3, 190)],
                57 => vec![(18, 281), (30, 281), (41, 281)],
                61 => vec![(16, 265), (28, 265), (43, 265)],
                71 => vec![(6, 258)],
                80 | 103 => vec![(16, 293)],
                101 => vec![(2, 54), (15, 308)],
                110 => vec![(3, 285), (13, 8), (19, 285), (27, 8), (33, 285), (41, 8)],
                112 => vec![(16, 313), (28, 313), (43, 313)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 49);
        for id in [6, 66, 72, 93, 94, 100, 104, 107, 130, 144, 172] {
            for q in 1..=59 { s.inverno(id, q); }
        }
        assert!(rx.try_recv().is_err());
        s.giga(112, 21);
        s.inverno(101, 15);
        s.inverno(112, 16);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![309, 308, 313]);
        let mut chamadas = Vec::new();
        for q in 0..=75 {
            s.inverno_efeito(q);
            if q == 56 {
                // Dois alvos livres e um marcado no grupo.
                s.inverno_contato();
                s.inverno_contato();
            }
            chamadas.extend(rx.try_iter().map(|i| (q, i)));
        }
        assert_eq!(chamadas, [(1,310), (10,311), (20,311), (30,311), (56,314), (56,314)]);
    }

    #[test]
    fn guindaste_nove_fichas_e_quatorze_marcas() {
        let mut s = Som::silencioso();
        let (tx, rx) = sync_channel(8);
        s.efeitos = tx;
        let mut marcas = vec![];
        for id in 0..=179 {
            for q in 0..=64 {
                s.guindaste(id, q);
                marcas.extend(rx.try_iter().map(|v| (id, q, v)));
            }
        }
        assert_eq!(marcas, [
            (12, 11, 197), (13, 3, 165), (13, 21, 166), (28, 21, 353),
            (40, 3, 51), (40, 21, 270), (41, 2, 188), (41, 21, 141),
            (54, 21, 191), (64, 21, 191), (92, 6, 51), (92, 21, 270),
            (161, 2, 188), (161, 21, 141),
        ]);
    }

    #[test]
    fn guindaste_voz_disparo_e_contato_no_mesmo_ciclo() {
        let mut s = Som::silencioso();
        let (tx, rx) = sync_channel(8);
        s.efeitos = tx;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut mix = Mixer::novo(&dir, 32000);
        for (slot, n) in [(353, 9983), (354, 59815), (355, 20806), (356, 20399)] {
            assert_eq!(mix.efeitos[slot].quadros, n);
            assert_eq!(mix.efeitos[slot].retorno, 0);
        }
        let mut chamadas = vec![];
        for q in 1..=55 {
            s.guindaste(28, q);
            if q == 1 { s.guindaste_efeito(42); }
            if q == 21 || q == 26 { s.guindaste_efeito(43); }
            if q == 21 { s.guindaste_efeito(44); }
            for slot in rx.try_iter() {
                chamadas.push((q, slot));
                mix.tocar(slot);
            }
            if q == 26 {
                let pos = mix.vozes.iter().flatten().filter(|v| v.0 == 355).map(|v| v.1);
                assert!(pos.eq([8000., 0.]));
            }
            for _ in 0..1600 { mix.quadro(MUDO, 1.); }
        }
        assert_eq!(chamadas, [(1, 354), (21, 353), (21, 355), (21, 356), (26, 355)]);
        assert!(mix.vozes.iter().all(Option::is_none));
        for codigo in [-1, 0, 41, 45, 256] { s.guindaste_efeito(codigo); }
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn meltdown_onze_fichas_e_trinta_e_uma_marcas_sem_duplicar_o_monte() {
        let mut s = Som::silencioso();
        let (tx, rx) = sync_channel(8);
        s.efeitos = tx;
        let mut marcas = vec![];
        for id in 0..=179 {
            for q in 0..=88 {
                s.meltdown(id, q);
                marcas.extend(rx.try_iter().map(|v| (id, q, v)));
            }
        }
        assert_eq!(marcas, [
            (5, 21, 286), (12, 10, 196), (12, 41, 197), (12, 58, 16),
            (21, 37, 288), (21, 42, 9), (36, 17, 328), (36, 43, 38),
            (47, 41, 329), (47, 51, 16), (47, 57, 16), (56, 13, 206),
            (56, 42, 26), (56, 45, 26), (56, 47, 26), (56, 78, 10),
            (59, 8, 9), (59, 10, 290), (59, 39, 272), (59, 50, 9),
            (88, 41, 329), (88, 51, 16), (88, 57, 16), (136, 10, 196),
            (136, 41, 197), (136, 58, 16), (174, 13, 206), (174, 42, 26),
            (174, 45, 26), (174, 47, 26), (174, 78, 10),
        ]);
        for id in [136, 174] {
            let monte = crate::atores::golpe_monte(id, 7).unwrap();
            let sons = monte.sons.iter().map(|&(q, slot)| (id, i32::from(q) + 1, usize::from(slot)));
            assert!(sons.eq(marcas.iter().copied().filter(|m| m.0 == id)));
        }
    }

    #[test]
    fn meltdown_quatro_chamadas_e_duas_vozes_simultaneas_de_sb22() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut mix = Mixer::novo(&dir, 32000);
        for (slot, n) in [(318, 58027), (326, 57377), (352, 61763)] {
            assert_eq!(mix.efeitos[slot].quadros, n);
            assert_eq!(mix.efeitos[slot].retorno, 0);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = sync_channel(8);
        s.efeitos = tx;
        let mut chamadas = vec![];
        for q in 1..=67 {
            s.meltdown_efeito(match q {
                7 | 27 => 22,
                23 => 2,
                31 => 6,
                _ => 0,
            });
            for slot in rx.try_iter() {
                chamadas.push((q, slot));
                mix.tocar(slot);
            }
            if q == 27 {
                let pos = mix.vozes.iter().flatten().filter(|v| v.0 == 352).map(|v| v.1);
                assert!(pos.eq([32000., 0.]));
            }
            for _ in 0..1600 { mix.quadro(MUDO, 1.); }
        }
        assert_eq!(chamadas, [(7, 352), (23, 318), (27, 352), (31, 326)]);
        assert!(mix.vozes.iter().all(Option::is_none));
    }

    #[test]
    fn aurora_nove_fichas_dezenove_marcas_e_tres_efeitos() {
        let mut s = Som::silencioso();
        let (tx, rx) = sync_channel(8);
        s.efeitos = tx;
        let mut marcas = vec![];
        for id in 0..=179 {
            for q in 0..=72 {
                s.aurora(id, q);
                marcas.extend(rx.try_iter().map(|v| (id, q, v)));
            }
        }
        assert_eq!(marcas, [
            (23, 30, 304), (24, 5, 71), (24, 31, 71), (35, 11, 263),
            (35, 31, 262), (52, 1, 305), (52, 40, 9), (52, 48, 9),
            (52, 57, 9), (61, 11, 265), (61, 31, 307), (66, 7, 26),
            (66, 7, 9), (66, 35, 9), (108, 30, 304), (112, 11, 313),
            (112, 31, 309), (115, 9, 191), (115, 31, 191),
        ]);
        let mut efeitos = vec![];
        for q in 1..=93 {
            if q <= 56 { s.aurora_efeito(2, q); }
            if q == 64 { s.aurora_contato(); }
            assert_eq!(s.controle.aurora[2].load(Relaxed) & 255,
                if q < 56 { q as u32 } else { 0 });
            efeitos.extend(rx.try_iter().map(|v| (q, v)));
        }
        assert_eq!(efeitos, [(30, 342), (64, 339)]);
        // Corte antes da liberação. Mesmo pulsos tardios não reabrem a voz.
        s.aurora_efeito(3, 1);
        s.aurora_efeito(3, 0);
        s.aurora_efeito(3, 30);
        assert!(rx.try_recv().is_err());
        assert_eq!(s.controle.aurora[3].load(Relaxed) & 255, 0);
    }

    #[test]
    fn aurora_reproduz_os_55_ciclos_do_laco_e_aguarda_a_simulacao() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut mix = Mixer::novo(&dir, 32000);
        let mut s = Som::silencioso();
        assert_eq!(mix.efeitos[SLOT_AURORA].quadros, 88000);
        assert_eq!(mix.efeitos[SLOT_AURORA].retorno, 0);
        mix.volume = 1.;
        for q in 1..=55 {
            s.aurora_efeito(0, q);
            mix.sincronizar_aurora(&s.controle);
            let mut pico = 0.0_f32;
            for _ in 0..1600 {
                let [l, r] = mix.quadro(MUDO, 1.);
                assert_eq!(l, r);
                pico = pico.max(l.abs());
            }
            assert!(pico > 0.003);
            if q == 10 {
                // Um bloco sem liberação de tempo não consome a amostra.
                mix.sincronizar_aurora(&s.controle);
                for _ in 0..4096 { assert_eq!(mix.quadro(MUDO, 1.), [0.; 2]); }
            }
            assert_eq!(mix.aurora[0].pos, f64::from(q * 1600));
        }
        assert_eq!(mix.quadro(MUDO, 1.), [0.; 2]);
        s.aurora_efeito(0, 56);
        mix.sincronizar_aurora(&s.controle);
        assert_eq!(mix.aurora[0].limite, 0.);
    }

    #[test]
    fn aurora_reacao_corta_so_um_autor_mesmo_com_fila_lotada() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut mix = Mixer::novo(&dir, 48000);
        let mut s = Som::silencioso();
        let (tx, rx) = sync_channel(1);
        s.efeitos = tx;
        s.efeito(2);
        s.aurora_efeito(0, 1);
        s.aurora_efeito(3, 1);
        mix.sincronizar_aurora(&s.controle);
        for _ in 0..1000 { mix.quadro(MUDO, 1.); }
        let pos = mix.aurora[0].pos;
        assert!(pos > 666. && pos < 667.);
        s.aurora_efeito(0, 0);
        mix.sincronizar_aurora(&s.controle);
        assert_eq!(mix.aurora[0].limite, 0.);
        assert_eq!(mix.aurora[3].pos, pos);
        assert!((0..256).any(|_| mix.quadro(MUDO, 1.)[0].abs() > 0.01));
        // Corte e novo uso antes de o callback ler o corte.
        s.aurora_efeito(3, 0);
        s.aurora_efeito(3, 1);
        mix.sincronizar_aurora(&s.controle);
        assert_eq!(mix.aurora[3].pos, 0.);
        for _ in 0..256 { mix.quadro(MUDO, 1.); }
        s.aurora_efeito(3, 0);
        mix.sincronizar_aurora(&s.controle);
        for _ in 0..4096 { assert_eq!(mix.quadro(MUDO, 1.), [0.; 2]); }
        assert_eq!(rx.try_recv(), Ok(2));
    }

    #[test]
    fn arremesso_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_veneno(), 337);
        for (i, n) in [(348usize, 30395), (349, 7802), (350, 11703)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_ARREMESSO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.arremesso(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                11 | 87 => vec![(20, 299)],
                39 => vec![(21, 300)],
                53 => vec![(5, 249), (21, 301)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 5);
        let mut efeitos = vec![];
        for q in -55..=100 {
            s.arremesso_efeito(q);
            efeitos.extend(rx.try_iter().map(|v| (q, v)));
        }
        assert_eq!(efeitos, [(51, 349), (53, 348), (54, 350)]);
    }

    #[test]
    fn lagrima_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_veneno(), 337);
        for (i, n) in [(344usize, 43074), (345, 32021), (346, 4599), (347, 11378)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_LAGRIMA {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.lagrima(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                10 => vec![(10, 312)],
                23 => vec![(12, 304)],
                24 => vec![(11, 71)],
                35 | 91 => vec![(14, 263)],
                46 | 86 => vec![(11, 279)],
                49 => vec![(3, 264)],
                56 => vec![(12, 207)],
                61 => vec![(10, 265)],
                81 => vec![(12, 344)],
                109 => vec![(9, 151), (14, 151)],
                110 => vec![(11, 285), (25, 26)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 15);
        let mut efeitos = vec![];
        for q in 0..=100 {
            s.lagrima_efeito(q);
            efeitos.extend(rx.try_iter().map(|v| (q, v)));
        }
        assert_eq!(efeitos, [(36, 346), (37, 347), (59, 345)]);
    }

    #[test]
    fn tremar_confere_as_vozes_e_os_dois_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_veneno(), 337);
        for (i, n) in [(310usize, 42098), (343, 31533)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_TREMAR {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.tremar(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                8 | 132 => vec![(3, 321), (21, 220)],
                12 => vec![(19, 197)],
                13 => vec![(4, 165), (21, 166)],
                14 | 48 | 63 => vec![],
                17 | 82 | 139 => vec![(11, 259)],
                26 => vec![(5, 186), (21, 187)],
                27 => vec![(4, 168), (21, 169)],
                34 | 154 => vec![(21, 61), (29, 15)],
                38 | 79 | 158 => vec![(11, 297), (21, 322)],
                40 => vec![(21, 35)],
                42 | 65 => vec![(16, 152), (16, 7)],
                47 | 88 => vec![(5, 16), (23, 329), (24, 16), (33, 16)],
                50 => vec![(9, 143)],
                68 | 113 => vec![(8, 16), (21, 291)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 42);
        let mut efeitos = vec![];
        for q in 0..=100 {
            s.tremar_efeito(q);
            efeitos.extend(rx.try_iter().map(|v| (q, v)));
        }
        assert_eq!(efeitos, [(1, 310), (23, 343)]);
    }

    #[test]
    fn tempestade_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_veneno(), 337);
        for (i, n) in [(340usize, 43236), (341, 56564), (342, 102563)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_TEMPESTADE {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.tempestade(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                7 | 131 => vec![(7, 194)],
                14 => vec![],
                20 | 85 => vec![(61, 267)],
                31 => vec![(17, 8), (31, 8), (42, 8), (53, 8), (69, 8)],
                33 => vec![(6, 340), (35, 269)],
                45 => vec![(12, 302), (14, 64), (18, 64), (22, 64), (26, 64), (30, 64), (34, 64), (38, 64), (42, 64), (46, 64), (50, 64), (52, 7), (65, 8)],
                50 | 95 | 168 => vec![(25, 143), (28, 10), (32, 10), (41, 10), (46, 10), (53, 10), (61, 144)],
                55 | 173 => vec![(17, 41), (17, 170), (31, 41), (45, 41), (56, 171)],
                56 | 174 => vec![(61, 207), (72, 10)],
                59 => vec![(16, 147), (54, 9)],
                61 => vec![(27, 265)],
                112 => vec![(38, 341)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 63);
        let mut efeitos = vec![];
        for q in 0..=100 {
            s.tempestade_efeito(q);
            efeitos.extend(rx.try_iter().map(|v| (q, v)));
        }
        assert_eq!(efeitos, [(1, 310), (25, 342), (48, 339)]);
    }

    #[test]
    fn veneno_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_veneno(), 337);
        for (i, n) in [(337usize, 9226), (338, 54729), (339, 16742)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_VENENO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.veneno(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                10 => vec![(10, 312), (20, 312), (30, 312)],
                19 | 51 | 169 => vec![],
                24 => vec![(11, 71), (21, 71), (31, 71)],
                25 | 77 | 99 => vec![(10, 278), (20, 278), (30, 278)],
                32 | 74 => vec![(10, 56), (20, 56), (30, 56)],
                35 | 91 => vec![(11, 263), (21, 263), (31, 263)],
                46 | 86 | 164 => vec![(11, 279), (21, 279), (31, 279)],
                55 => vec![(10, 41), (11, 171), (21, 171), (31, 171)],
                58 => vec![(11, 113), (21, 113), (31, 113), (42, 26)],
                60 => vec![(11, 323), (21, 323), (31, 323)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 47);
        s.estatica_efeito(12);
        for q in 0..=60 {
            s.veneno(51, q);
            s.veneno_efeito(q);
            if q == 60 {
                // Dois alvos não marcados.
                s.veneno_contato();
                s.veneno_contato();
            }
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![336, 337, 338, 338, 338, 339, 339]);
    }

    #[test]
    fn estatica_confere_as_vozes_e_o_som_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_estatica(), 336);
        for (i, n) in [(336usize, 10078), (334, 44374), (335, 22139)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_ESTATICA {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.estatica(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                4 | 83 | 128 => vec![(17, 34)],
                7 => vec![(11, 195)],
                14 => vec![(12, 8)],
                18 | 140 => vec![(3, 266)],
                20 => vec![(11, 267)],
                32 | 152 => vec![(11, 56)],
                33 | 75 => vec![(12, 269), (23, 38), (31, 38)],
                37 | 107 => vec![(1, 6)],
                40 => vec![(11, 270)],
                48 | 63 => vec![],
                50 | 95 => vec![(11, 144)],
                59 => vec![(10, 9)],
                89 => vec![(7, 61)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 23);
        s.laser_efeito(21);
        for q in 0..=39 {
            s.estatica(33, q);
            s.estatica_efeito(q);
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![334, 269, 336, 38, 38]);
    }

    #[test]
    fn laser_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_laser(), 334);
        for (i, n) in [(315usize, 36409), (334, 44374), (335, 22139)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_LASER {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.laser(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                3 | 17 | 84 | 98 => vec![(6, 258)],
                5 => vec![(10, 286)],
                7 => vec![(9, 9)],
                9 | 133 => vec![(15, 260)],
                12 => vec![(16, 196)],
                21 => vec![(14, 288)],
                36 => vec![(15, 328)],
                45 => vec![(2, 302)],
                47 | 88 => vec![(20, 329), (21, 16)],
                56 => vec![],
                69 | 101 => vec![(2, 54), (15, 308)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 20);
        s.furacao_efeito(27);
        for q in 0..=42 {
            s.laser(47, q);
            s.laser_efeito(q);
            if q == 35 {
                // Três alvos, apenas dois sem a marca de contato.
                s.laser_contato();
                s.laser_contato();
            }
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![333, 315, 329, 16, 334, 335, 335]);
    }

    #[test]
    fn furacao_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_furacao(), 331);
        for (i, n) in [(318usize, 58027), (319, 52301), (331, 31046),
                       (332, 40319), (333, 79320)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_FURACAO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.furacao(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                7 | 131 => vec![(10, 9), (27, 9), (31, 194), (36, 9), (41, 9), (45, 9), (49, 9), (57, 9)],
                19 => vec![(32, 294), (43, 294), (54, 294)],
                20 | 85 => vec![(13, 9), (32, 267), (33, 9), (48, 267), (49, 9), (64, 267), (65, 9), (76, 10)],
                21 | 106 | 143 => vec![(16, 9), (28, 9), (36, 9), (42, 9), (48, 9), (56, 9)],
                33 => vec![(70, 38)],
                37 | 56 | 102 => vec![],
                45 => vec![(15, 64), (20, 64), (25, 64), (30, 64), (35, 64), (40, 64), (45, 64), (50, 64), (55, 64), (60, 64), (65, 64), (67, 7), (76, 8)],
                50 => vec![(17, 9), (25, 9), (29, 9), (33, 9), (41, 9), (49, 9), (53, 9), (57, 9), (61, 9), (65, 9), (72, 9), (79, 15), (96, 10)],
                55 => vec![(1, 41), (15, 41), (29, 41), (44, 41), (57, 41)],
                59 => vec![(16, 9), (29, 9), (37, 9), (45, 9), (55, 9), (67, 9)],
                61 => vec![(38, 331)],
                66 => vec![(40, 332), (65, 9), (87, 26)],
                89 => vec![(21, 61)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 96);
        s.feixe_efeito(28);
        for q in 0..=67 {
            s.furacao(66, q);
            s.furacao_efeito(q);
            if q == 54 || q == 58 {
                s.furacao_contato();
            }
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![330, 318, 333, 332, 319, 319, 9]);
    }

    #[test]
    fn feixe_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_feixe(), 327);
        for (i, n) in [(310usize, 42098), (326, 57377), (327, 37710),
                       (328, 26007), (329, 12751), (330, 25682)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_FEIXE {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.feixe(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                5 => vec![(11, 286), (27, 219)],
                7 => vec![(6, 194), (21, 9), (27, 195)],
                8 => vec![(27, 220)],
                9 | 104 => vec![(11, 327), (27, 260)],
                19 | 141 => vec![(27, 294)],
                21 | 106 | 143 => vec![(27, 288)],
                36 => vec![(28, 328)],
                47 | 88 => vec![(28, 329)],
                56 => vec![(8, 206), (28, 207)],
                59 => vec![(8, 9), (25, 272)],
                60 => vec![(27, 298)],
                92 => vec![(18, 51), (27, 270)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 25);
        s.mergulho_efeito(23);
        for q in 0..=70 {
            s.feixe(5, q);
            s.feixe_efeito(q);
            if q == 33 {
                s.feixe_contato();
            }
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![319, 310, 286, 219, 330, 326]);
    }

    #[test]
    fn mergulho_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_mergulho(), 321);
        for (i, n) in [(318usize, 58027), (319, 52301), (321, 23343),
                       (322, 14944), (323, 19018), (324, 32346), (325, 54191), (326, 57377)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_MERGULHO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.mergulho(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                8 | 132 => vec![(9, 321), (25, 220), (37, 15)],
                12 | 136 => vec![(3, 196), (25, 197), (43, 16)],
                13 | 137 => vec![(27, 166), (41, 26)],
                14 | 70 => vec![],
                22 | 105 | 144 => vec![(3, 158), (25, 159), (41, 16), (44, 26)],
                26 | 148 => vec![(3, 186), (31, 187), (41, 35)],
                27 | 149 => vec![(27, 169), (41, 26)],
                31 | 96 | 151 => vec![(11, 49), (24, 221)],
                34 | 72 => vec![(23, 61)],
                38 | 79 => vec![(21, 322), (46, 16)],
                40 => vec![(23, 270)],
                41 | 90 => vec![(2, 188), (31, 141), (40, 7), (47, 7), (53, 140)],
                42 | 65 | 162 => vec![(25, 152), (39, 34)],
                48 | 63 => vec![(24, 271), (36, 7)],
                60 => vec![(21, 323)],
                68 => vec![(19, 324)],
                76 => vec![(5, 55), (15, 55), (29, 325), (44, 65), (48, 65)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 78);
        s.agulha_efeito(13);
        for q in 0..=34 {
            s.mergulho_efeito(q);
            s.mergulho(68, q);
            if q == 23 {
                s.mergulho_contato();
            }
        }
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![320, 318, 324, 319, 326]);
    }

    #[test]
    fn agulha_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_efe_agulha(), 320);
        for (i, n) in [(315usize, 36409), (320, 24056), (314, 37108)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_AGULHA {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.agulha(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                4 => vec![(11, 276)],
                10 => vec![(11, 312)],
                22 => vec![(4, 158), (11, 159)],
                23 | 108 => vec![(11, 261)],
                24 => vec![(11, 71)],
                35 => vec![(11, 263)],
                49 => vec![(9, 264)],
                52 => vec![(11, 280)],
                57 | 93 => vec![(11, 281)],
                61 => vec![(11, 265)],
                71 => vec![(11, 259)],
                72 => vec![(11, 61)],
                94 => vec![],
                101 => vec![(24, 26)],
                104 => vec![(11, 260)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 17);
        s.giro_efeito(24);
        for q in 0..=33 {
            s.agulha_efeito(q);
            s.agulha(22, q);
        }
        s.agulha_contato();
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![319, 315, 158, 159, 320, 314]);
    }

    #[test]
    fn giro_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_efe_giro(), 318);
        for (i, n) in [(318usize, 58027), (319, 52301), (317, 14648)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_GIRO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.giro(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                5 | 37 | 50 | 51 | 95 | 169 => vec![],
                6 => vec![(9, 192), (11, 9), (19, 9), (24, 9), (27, 9), (31, 9), (38, 9)],
                7 => vec![(11, 9), (23, 195), (27, 9)],
                20 | 85 => vec![(26, 267), (27, 9), (36, 10)],
                21 | 106 => vec![(4, 48), (8, 9), (25, 9)],
                31 | 96 | 151 => vec![(9, 9), (27, 221), (37, 8)],
                33 => vec![(21, 38), (33, 38), (36, 269), (46, 38)],
                42 | 65 | 162 => vec![(14, 9), (20, 9), (27, 152)],
                45 => vec![(12, 8), (17, 8), (22, 8), (26, 8)],
                55 => vec![(27, 171)],
                56 => vec![(11, 206), (28, 207), (38, 10)],
                59 => vec![(8, 9), (26, 9)],
                67 | 102 => vec![(27, 303)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 56);
        s.vento_efeito(14);
        for q in 0..=47 {
            s.giro_efeito(q);
            s.giro(151, q);
        }
        s.giro_contato();
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![316, 318, 9, 319, 221, 8, 317]);
    }

    #[test]
    fn vento_confere_as_vozes_e_os_tres_sons_do_efe() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        assert_eq!(Som::inicio_efe_vento(), 315);
        for (i, n) in [(315usize, 36409), (316, 46568), (317, 14648)] {
            let pcm = &mix.efeitos[i];
            assert_eq!(pcm.quadros, n);
            assert_eq!(pcm.retorno, 0);
            assert_eq!(pcm.passo, 32_000. / 48_000.);
        }
        let mut s = Som::silencioso();
        let (tx, rx) = std::sync::mpsc::sync_channel(8);
        s.efeitos = tx;
        let mut total = 0;
        for [id, _, n] in crate::atores::CLIPES_VENTO {
            let mut sons = vec![];
            for q in 0..=n as i32 + 1 {
                s.vento(id, q);
                sons.extend(rx.try_iter().map(|v| (q, v)));
            }
            let esperado = match id {
                7 => vec![(8, 9), (13, 9)],
                18 => vec![(9, 266)],
                19 | 51 => vec![],
                20 => vec![(14, 267), (15, 9), (26, 10)],
                21 | 59 | 106 => vec![(14, 9)],
                31 | 96 | 151 => vec![(7, 9), (15, 221)],
                33 => vec![(14, 269), (21, 38)],
                37 => vec![(13, 50)],
                45 => vec![(13, 302)],
                50 | 95 => vec![(4, 143), (13, 144)],
                55 => vec![(8, 9), (13, 171)],
                61 => vec![(15, 265)],
                67 => vec![(14, 303)],
                89 => vec![(11, 61)],
                _ => panic!("Ficha inesperada {id}"),
            };
            assert_eq!(sons, esperado, "MMD de {id}");
            total += sons.len();
        }
        assert_eq!(total, 28);
        for id in [34,72,75,85,112,131,140,141,142,143,153,154,157,163,168,169,173] {
            for q in 1..=35 { s.vento(id, q); }
        }
        assert!(rx.try_recv().is_err());
        s.inverno_contato();
        for q in 0..=75 {
            s.vento_efeito(q);
            s.vento(21, q);
        }
        s.vento_contato();
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![314, 315, 316, 9, 317]);
    }

    #[test]
    fn vegiemon_chuva_e_salto() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (i,n) in [151708,9887].into_iter().enumerate() {
            assert_eq!(mix.efeitos[160+i].quadros,n);
            assert_eq!(mix.efeitos[160+i].retorno,0);
        }
    }

    #[test]
    fn brinquedos_coral_brinquedos_e_parceiros() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix=Mixer::novo(&dir,48_000);
        for (i,n) in [22512, 40757, 22675, 8496, 99994, 3739, 26041, 8127, 32183, 74606, 52013, 41756, 42098, 71037, 39010, 29420, 15604, 19505, 16964, 26820].into_iter().enumerate() {
            assert_eq!(mix.efeitos[223+i].quadros,n);
            assert_eq!(mix.efeitos[223+i].retorno,0);
        }
    }

    #[test]
    fn berco_banco_de_luz_e_cursor_dos_ovos() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix=Mixer::novo(&dir,48_000);
        for (i,n) in [56000, 28800, 160000, 208000, 166989, 112000, 30504, 12679, 9261, 26545, 74769, 32021, 32996, 14141, 2926].into_iter().enumerate() {
            assert_eq!(mix.efeitos[208+i].quadros,n);
            assert_eq!(mix.efeitos[208+i].retorno,0);
        }
    }

    #[test]
    fn desfecho_sala_final_e_digitamamon(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix=Mixer::novo(&dir,48_000);
        for (i,n) in [45187,42098,20237,95167,87495,99434,108980,55807,53639,15604].into_iter().enumerate(){
            assert_eq!(mix.efeitos[198+i].quadros,n);
            assert_eq!(mix.efeitos[198+i].retorno,0);
        }
    }

    #[test]
    fn megadramon_compartilha_com_machinedramon_o_bloco_48(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix=Mixer::novo(&dir,48_000);
        for (i,n) in [(62,73207),(190,42261),(191,35632),(192,40635),(193,24456),(194,43561),(195,15929),(196,43886),(197,24967)]{
            assert_eq!(mix.efeitos[i].quadros,n);
            assert_eq!(mix.efeitos[i].retorno,0);
        }
    }

    #[test]
    fn skullgreymon_tons_da_mansao_e_dos_guardioes(){
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix=Mixer::novo(&dir,48_000);
        let n=[54980,6121,32304,12930,70994,83018,55589,47804,9753,12028,27870,15149,69893,30883];
        for (i,&q) in n.iter().enumerate(){
            assert_eq!(mix.efeitos[176+i].quadros,q);
            assert_eq!(mix.efeitos[176+i].retorno,0);
        }
    }

    #[test]
    fn frigimon_avisos_da_neve_e_anuncio() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (i, n) in [(175, 23894), (66, 62578), (12, 108089), (16, 21943), (18, 1936)] {
            assert_eq!(mix.efeitos[i].quadros, n);
            assert_eq!(mix.efeitos[i].retorno, 0);
        }
    }

    #[test]
    fn mojyamon_confirmar_cancelar_recusar_e_partir() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix = Mixer::novo(&dir, 48_000);
        for (i, n) in [(172,8046), (173,1870), (174,10826), (10,8815), (12,108089)] {
            assert_eq!(mix.efeitos[i].quadros, n);
            assert_eq!(mix.efeitos[i].retorno, 0);
        }
    }

    #[test]
    fn raros_vozes_e_convites() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mix=Mixer::novo(&dir,48_000);
        for (i,n) in [20074,26801,13004,48112,40450,16399,54021,40450,38035,38197].into_iter().enumerate(){
            assert_eq!(mix.efeitos[162+i].quadros,n);
            assert_eq!(mix.efeitos[162+i].retorno,0);
        }
    }

    #[test]
    fn sem_dispositivo_ou_arquivos() {
        let mut som = Som::silencioso();
        assert!(som._saida.is_none());
        assert!(matches!(
            som.efeitos.try_send(1),
            Err(std::sync::mpsc::TrySendError::Disconnected(1))
        ));
        for i in 0..=255 {
            som.musica(i);
            som.efeito(i);
            som.volume(i as f32);
        }
        som.volume(f32::NAN);
        assert_eq!(som.controle.faixa.load(Relaxed), MUDO);
        assert_eq!(som.controle.volume.load(Relaxed), 1f32.to_bits());
        let mut mix = Mixer::novo(Path::new("recursos-inexistentes"), 44100);
        mix.tocar(2);
        assert_eq!(mix.quadro(1, 1.), [0.; 2]);
    }
}

#[cfg(test)]
#[test]
fn cuidados_pcm_da_oferta_e_dos_parceiros(){
    let d=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos/som");
    for (k,n) in [4714,6839,17230,63133,64366,59083,37231].into_iter().enumerate(){
        let p=Pcm::ler(&d.join(format!("{}.pcm",EFEITOS[243+k])),48_000).unwrap();
        assert_eq!(p.quadros,n);
        assert_eq!(p.passo,32_000./48_000.);
        assert_eq!(p.retorno,0);
    }
}

#[cfg(test)]
#[test]
fn giga_som_de_abertura_disparo_e_voz_de_devimon() {
    let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
    let mut mix=Mixer::novo(&dir,48_000);
    let mut s=Som::silencioso();
    let (tx,rx)=std::sync::mpsc::sync_channel(8);
    s.efeitos=tx;
    let mut eventos=Vec::new();
    let mut picos=[0.0_f32;2];
    for q in 1..=64 {
        s.giga(6,q);
        s.giga_efeito(q);
        while let Ok(slot)=rx.try_recv() {
            eventos.push((q,slot));
            mix.tocar(slot);
        }
        for _ in 0..2400 {
            for v in mix.quadro(MUDO,0.78) {
                assert!(v.is_finite() && v.abs()<=1.);
                let k=usize::from(q>=27);
                picos[k]=picos[k].max(v.abs());
            }
        }
    }
    assert_eq!(eventos,[(1,310),(10,192),(27,193),(27,311)]);
    assert_eq!(mix.efeitos[310].quadros,42098);
    assert_eq!(mix.efeitos[311].quadros,49575);
    assert!(picos.iter().all(|&v|v>0.01));
}
