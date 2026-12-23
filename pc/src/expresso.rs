//! Expresso de Birdramon, ROOM12. O trajeto é só de ida. As rotas são
//! filtradas na ordem da tabela do jogo. Ter poucos Bits não oculta destinos.
use super::{Campanha, Npc, Posicao};
use crate::{
    ilha::{Area, Ilha, Saida},
    janela::*,
    jogo::Jogo,
    som::Som,
    tela::*,
};

// TWNA05 (171), entrada 4, no mesmo sistema de coordenadas de TWNA01.
pub const RETORNO: (f32, f32) = (556.913, 503.278);

// Diferença de colisão entre TWNA05 e o piso-base da cidade, canto sudeste.
// Faixas inclusivas por linha. As seis células da porta ficam livres.
const FACHADA: [(u8, u8); 12] = [
    (66, 67),
    (66, 68),
    (65, 70),
    (66, 71),
    (66, 71),
    (66, 71),
    (65, 71),
    (65, 72),
    (65, 72),
    (68, 72),
    (69, 71),
    (69, 70),
];
pub fn parede(grade: Option<(f32, f32)>) -> bool {
    let Some((x, y)) = grade else { return false };
    let Some(i) = (y as usize).checked_sub(67) else {
        return false;
    };
    FACHADA
        .get(i)
        .is_some_and(|&(a, b)| (a as f32..(b + 1) as f32).contains(&x))
}

pub fn porta(c: &Campanha, a: &Area, ilha: &Ilha, p: (f32, f32)) -> Option<Saida> {
    let (x, y) = p;
    match a.id {
        204 if c.flags.contains(&221) && ilha.area(171)?.celula(x, y) == 53 => Some(Saida {
            x,
            y,
            destino: 207,
            gatilho: 53,
            chegada: ilha.area(207)?.spawn(0)?,
        }),
        207 if a.celula(x, y) == 51 => Some(Saida {
            x,
            y,
            destino: 204,
            gatilho: 51,
            chegada: RETORNO,
        }),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct Rota {
    nome: &'static str,
    area: usize,
    entrada: usize,
    flag: u16,
    bits: i32,
}
impl Rota {
    const fn nova(nome: &'static str, area: usize, entrada: usize, flag: u16, bits: i32) -> Self {
        Self {
            nome,
            area,
            entrada,
            flag,
            bits,
        }
    }
}

// Executável USA, 0xA024C, seis registros <BBHI>. O filtro em 0x80107AB8
// habilita a confirmação (bit 7) apenas se o saldo cobrir a tarifa.
const ROTAS: [Rota; 6] = [
    Rota::nova("Grande Cânion", 38, 9, 221, 1000),
    Rota::nova("Savana Gear", 70, 9, 190, 1000),
    Rota::nova("Bosque Antigo", 79, 9, 188, 1500),
    Rota::nova("Terra Congelada", 93, 9, 351, 2000),
    Rota::nova("Floresta da Névoa", 119, 9, 147, 2500),
    Rota::nova("Terra dos Besouros", 105, 0, 210, 2500),
];

impl Campanha {
    pub(super) fn elenco_expresso(&mut self, area: usize, ns: &mut Vec<Npc>) {
        // DG.SCN 0x596B4, 0x52894 e 0x3F06A. Os dois primeiros eventos
        // exigem pisar na célula 51. O último é automático (evento 254).
        // Podem ocorrer antes de recrutar Birdramon.
        match (area, self.celula) {
            (131, 51) => {
                self.marcar(190);
            }
            (119, 51) => {
                self.marcar(147);
            }
            (93, _) => {
                self.marcar(351);
            }
            (207, _) => {
                ns.clear();
                if self.flags.contains(&221) {
                    Posicao {
                        area,
                        id: 143,
                        p: (206.446, 180.651),
                        ang: -0.90355,
                    }
                    .inserir(ns, false, None);
                }
                // MAPHEAD.SCN 0x2B14, ator de índice 1.
                if self.flags.contains(&248) {
                    Posicao {
                        area,
                        id: 166,
                        p: (74.212, 210.354),
                        ang: 1.69954,
                    }
                    .inserir(ns, false, None);
                }
            }
            _ => {}
        }
    }
    fn destinos(&self) -> Vec<Rota> {
        ROTAS
            .into_iter()
            .filter(|v| self.flags.contains(&v.flag))
            .collect()
    }
    // PStats 247 e 248 do evento 1251 equivalem à travessia já usada
    // pelos outros transportes. A fala de partida ainda precisa fechar.
    fn embarcar_voo(&mut self, v: Rota, saldo: &mut i32) -> bool {
        if self.local != Some(207)
            || self.embarque.is_some()
            || !self.flags.contains(&221)
            || !self.flags.contains(&v.flag)
            || *saldo < v.bits
        {
            return false;
        }
        *saldo -= v.bits;
        self.embarque = Some((v.area, v.entrada));
        true
    }
}

pub fn leomon(j: &mut Jogo) {
    if !j.f.original || !j.f.campanha.flags.contains(&248) {
        return;
    }
    j.pc.resposta = None;
    j.f.campanha.falas.extend([
        (166, "Ei, {jogador}!".into()),
        (
            166,
            "Às vezes volto à Savana Gear para patrulhar a região.".into(),
        ),
        (
            166,
            "Ouvi dizer que há lojas na praia da Savana Gear. Você já viu?".into(),
        ),
    ]);
    crate::original::continuacao(j);
}

#[derive(Clone, Copy, PartialEq)]
enum Etapa {
    Apresentacao(usize),
    Escolha,
    Confirmar,
}
pub struct Pedido {
    destinos: Vec<Rota>,
    opcao: usize,
    etapa: Etapa,
}

// ROOM12/81, 0x7B01E. A primeira conversa já termina na lista de voos.
const FALAS: [&str; 5] = [
    "Ah, {jogador} e {parceiro}! Vocês vieram!",
    "Agora trabalho com entregas. Levo qualquer coisa!",
    "Vocês não têm nada para despachar além de vocês mesmos, né?",
    "E se eu levasse vocês dois? Boa ideia, hein?",
    "Levo vocês a qualquer lugar, a qualquer hora. Cobrando, claro!",
];

fn falar(j: &mut Jogo, etapa: Etapa) {
    let frase = match etapa {
        Etapa::Apresentacao(i) => FALAS[i],
        _ => "Para onde querem ir?",
    };
    let frase = frase
        .replace("{jogador}", &j.f.jogador)
        .replace("{parceiro}", &j.f.parceiro);
    j.dizer("Birdramon", &frase);
}

pub fn atender(j: &mut Jogo) {
    if !j.f.original || !j.f.campanha.flags.contains(&221) || j.pc.voo.is_some() {
        return;
    }
    j.pc.resposta = None;
    let etapa = if j.f.campanha.marcar(89) {
        Etapa::Apresentacao(0)
    } else {
        Etapa::Escolha
    };
    j.pc.voo = Some(Pedido {
        destinos: j.f.campanha.destinos(),
        opcao: 0,
        etapa,
    });
    falar(j, etapa);
}

const LINHA: i32 = 54;
impl Pedido {
    fn topo(&self) -> i32 {
        360 - (236 + LINHA * self.destinos.len() as i32) / 2
    }
    fn linha(&self, i: usize) -> i32 {
        self.topo() + 105 + LINHA * i as i32
    }
    fn rodape(&self) -> i32 {
        self.linha(self.destinos.len()) + 77
    }
}

pub fn atualizar(j: &mut Jogo, k: Teclas, s: &mut Som) {
    let Some(mut p) = j.pc.voo.take() else { return };
    let (x, y) = k.mouse;
    let clique = k.nova(CLICK);
    let botoes = clique && (p.rodape() - 24..p.rodape() + 25).contains(&y);
    let cancelar = k.nova(VOLTAR | COMPARAR) || (botoes && (325..520).contains(&x));
    let confirmar = k.nova(OK) || (botoes && (64..316).contains(&x));
    if let Etapa::Apresentacao(i) = p.etapa {
        if k.nova(OK | CLICK | VOLTAR | COMPARAR) {
            s.efeito(1);
            p.etapa = if i + 1 < FALAS.len() {
                Etapa::Apresentacao(i + 1)
            } else {
                Etapa::Escolha
            };
            falar(j, p.etapa);
        }
    } else if cancelar {
        s.efeito(1);
        if p.etapa == Etapa::Confirmar {
            p.etapa = Etapa::Escolha;
        } else {
            j.dizer("Birdramon", "Talvez seja melhor ir por conta própria.");
            return;
        }
    } else if p.etapa == Etapa::Escolha {
        let n = p.destinos.len();
        if k.nova(CIMA | BAIXO) {
            p.opcao = (p.opcao + if k.nova(CIMA) { n - 1 } else { 1 }) % n;
            s.efeito(0);
        }
        let linha = clique && (66..520).contains(&x) && (p.linha(0)..p.linha(n)).contains(&y);
        if linha {
            p.opcao = ((y - p.linha(0)) / LINHA) as usize
        }
        if confirmar || linha {
            if j.f.dinheiro >= p.destinos[p.opcao].bits {
                p.etapa = Etapa::Confirmar;
                s.efeito(1);
            } else {
                s.efeito(0);
            }
        }
    } else if confirmar {
        if j.f
            .campanha
            .embarcar_voo(p.destinos[p.opcao], &mut j.f.dinheiro)
        {
            s.efeito(1);
            j.dizer("Birdramon", "Segurem firme!");
            return;
        }
        p.etapa = Etapa::Escolha;
    }
    j.pc.voo = Some(p);
}

// Emblema de asa em três penas sobre o sol da cidade.
fn asa(t: &mut Tela, x: f32, y: f32) {
    let mut p = crate::icones::Paint {
        tela: t,
        x,
        y,
        s: 1.,
    };
    p.dot(0., 0., 31., 0x1c465f);
    p.dot(0., 0., 27., 0x0c3047);
    p.dot(-9., -1., 12., 0xff8841);
    p.dot(-8., -4., 10., SUN);
    for (i, cor) in [WHITE, 0xffdb79, 0xff9953].into_iter().enumerate() {
        let y = i as f32 * 8.;
        let a = 25. - i as f32 * 6.;
        p.line(-12. + i as f32 * 3., y, 7., -6. + y, 8., 0x0c3047);
        p.line(7., -6. + y, a, -18. + y + 2. * i as f32, 8., 0x0c3047);
        p.line(-12. + i as f32 * 3., y, 7., -6. + y, 5., cor);
        p.line(7., -6. + y, a, -18. + y + 2. * i as f32, 5., cor);
    }
    p.line(-23., 9., -18., 8., 3., MINT);
    p.line(-18., 15., -13., 14., 3., MINT);
}

pub fn painel(t: &mut Tela, j: &Jogo) -> bool {
    let Some(p) = j.pc.voo.as_ref() else {
        return false;
    };
    if matches!(p.etapa, Etapa::Apresentacao(_)) {
        return false;
    }
    let topo = p.topo();
    let baixo = p.rodape();
    let confirmar = p.etapa == Etapa::Confirmar;
    let saldo = j.f.dinheiro;
    let voo = p.destinos[p.opcao];
    t.painel(40, topo, 506, 720 - 2 * topo);
    asa(t, 98., (topo + 50) as f32);
    t.texto(145, topo + 36, "Expresso", 30, WHITE);
    t.texto(145, topo + 68, "Birdramon", 19, MINT);
    t.caixa(338, topo + 29, 181, 43, 15, 0x213d53, 256);
    t.centro(428, topo + 50, &format!("{} Bits", saldo), 19, SUN);
    t.caixa(68, topo + 90, 450, 2, 0, 0x335369, 256);
    for (i, destino) in p.destinos.iter().enumerate() {
        let y = p.linha(i);
        let marcado = i == p.opcao;
        let disponivel = saldo >= destino.bits;
        let cor = if !disponivel {
            0xffab96
        } else if marcado {
            SUN
        } else {
            LIGHT
        };
        if marcado {
            t.caixa(
                63,
                y - 3,
                460,
                51,
                15,
                if confirmar { MINT } else { SUN },
                256,
            )
        }
        t.caixa(
            66,
            y,
            454,
            45,
            12,
            if marcado { 0x205160 } else { NAVY },
            256,
        );
        t.caixa(
            80,
            y + 9,
            27,
            27,
            13,
            if marcado { SUN } else { 0x294760 },
            256,
        );
        t.centro(
            93,
            y + 22,
            &(i + 1).to_string(),
            16,
            if marcado { INK } else { LIGHT },
        );
        t.texto(
            121,
            y + 22,
            destino.nome,
            20,
            if marcado { WHITE } else { LIGHT },
        );
        t.centro(459, y + 22, &format!("{} B", destino.bits), 18, cor);
    }
    let (info, cor) = if confirmar {
        ("Só ida. Não posso trazer vocês de volta.".to_owned(), SUN)
    } else if saldo < voo.bits {
        (
            format!("Faltam {} Bits para este voo.", voo.bits - saldo),
            0xffab96,
        )
    } else {
        ("Para onde querem ir?".to_owned(), MINT)
    };
    t.centro(293, baixo - 56, &info, 18, cor);
    t.caixa(68, baixo - 31, 450, 2, 0, 0x335369, 256);
    t.caixa(
        76,
        baixo - 16,
        32,
        32,
        9,
        if confirmar {
            SUN
        } else if saldo < voo.bits {
            LIGHT
        } else {
            MINT
        },
        256,
    );
    t.centro(92, baixo, "X", 17, INK);
    t.texto(
        119,
        baixo,
        if confirmar { "Embarcar" } else { "Escolher" },
        19,
        WHITE,
    );
    t.caixa(339, baixo - 16, 32, 32, 9, LIGHT, 256);
    t.centro(355, baixo, "C", 17, INK);
    t.texto(
        382,
        baixo,
        if confirmar { "Voltar" } else { "Sair" },
        19,
        WHITE,
    );
    true
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::Path;
    fn recursos() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos")
    }

    #[test]
    fn porta_e_retorno_nas_seis_variantes_da_cidade() {
        let ilha = Ilha::nova(&recursos());
        let cidade = ilha.area(204).unwrap();
        let anexo = ilha.area(171).unwrap();
        let sala = ilha.area(207).unwrap();
        let mut c = Campanha::default();
        assert!(porta(&c, cidade, &ilha, (578.251, 504.946)).is_none());
        c.marcar(221);
        let mut contagem = (0, 0);
        for y in 50..100 {
            for x in 60..100 {
                let (u, v) = cidade.projetar(x as f32 + 0.5, y as f32 + 0.5);
                let novo = anexo.celula(u, v);
                let parede = parede(cidade.grade(u, v));
                assert_eq!(parede, novo == 128 && cidade.celula(u, v) != 128, "{x} {y}");
                contagem.0 += usize::from(parede);
                let passagem = porta(&c, cidade, &ilha, (u, v));
                assert_eq!(passagem.is_some(), novo == 53);
                if let Some(s) = passagem {
                    assert!(!parede);
                    assert_eq!((s.destino, s.gatilho), (207, 53));
                    assert_eq!(Some(s.chegada), sala.spawn(0));
                    contagem.1 += 1;
                }
            }
        }
        assert_eq!(contagem, (62, 6));
        let volta = porta(&c, sala, &ilha, (85.059, 241.705)).unwrap();
        assert_eq!((volta.destino, volta.chegada), (204, RETORNO));
        assert!(porta(&c, cidade, &ilha, RETORNO).is_none());
        assert!(porta(&c, sala, &ilha, sala.spawn(0).unwrap()).is_none());
        for id in [171, 172, 173, 177, 178, 179] {
            let variante = ilha.area(id).unwrap();
            assert_eq!(variante.celula(578.251, 504.946), 53);
            assert!(variante.livre(RETORNO.0, RETORNO.1));
            let retorno = variante.spawn(4).unwrap();
            assert!((retorno.0 - RETORNO.0).hypot(retorno.1 - RETORNO.1) < 0.01);
        }
        assert_eq!(sala.celula(172.202, 197.875), 81);
    }

    #[test]
    fn marcos_antes_da_abertura_e_elenco_do_salao() {
        let mut c = Campanha::default();
        let mut ns = Vec::new();
        for n in [75, 131, 119] {
            c.campo(n, 0, 1);
            c.elenco_expresso(n, &mut ns);
        }
        assert!(c.destinos().is_empty());
        for (n, k) in [(119, 51), (131, 51), (93, 0)] {
            c.campo(n, k, 1);
            c.elenco_expresso(n, &mut ns);
        }
        assert_eq!(
            c.destinos().iter().map(|v| v.area).collect::<Vec<_>>(),
            [70, 93, 119]
        );
        let mut saldo = 1000;
        c.campo(207, 81, 1);
        assert!(!c.embarcar_voo(ROTAS[1], &mut saldo));
        c.marcar(221);
        c.elenco_expresso(207, &mut ns);
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [143]);
        c.marcar(248);
        for _ in 0..2 {
            c.elenco_expresso(207, &mut ns);
        }
        assert_eq!(ns.iter().map(|n| n.id).collect::<Vec<_>>(), [143, 166]);
        assert!(!ns.iter().any(|n| n.combate));
        assert!(!c.embarcar_voo(ROTAS[5], &mut saldo));
        assert_eq!(saldo, 1000);
        assert_eq!(c.travessia(), None);
    }

    #[test]
    fn seis_tarifas_e_pousos_sem_cobranca_duplicada() {
        let ilha = Ilha::nova(&recursos());
        let mut c = Campanha::default();
        c.campo(207, 81, 1);
        for f in [210, 147, 351, 188, 190, 221] {
            c.marcar(f);
        }
        let rotas = c.destinos();
        assert_eq!(rotas.len(), 6);
        for (v, (area, entrada, bits)) in rotas.into_iter().zip([
            (38, 9, 1000),
            (70, 9, 1000),
            (79, 9, 1500),
            (93, 9, 2000),
            (119, 9, 2500),
            (105, 0, 2500),
        ]) {
            let mut saldo = bits - 1;
            assert!(!c.embarcar_voo(v, &mut saldo));
            assert_eq!(saldo, bits - 1);
            assert_eq!(c.travessia(), None);
            saldo += 1;
            assert!(c.embarcar_voo(v, &mut saldo));
            assert_eq!(saldo, 0);
            saldo = 6000;
            assert!(!c.embarcar_voo(v, &mut saldo));
            assert_eq!(saldo, 6000);
            assert_eq!(c.travessia(), Some((area, entrada)));
            assert!(c.travessia().is_none());
            assert!(ilha.area(area).unwrap().spawn(entrada).is_some(), "{area}");
        }
    }

    #[test]
    fn apresentacao_unica_cancelar_e_confirmar() {
        let mut j = Jogo::novo(&recursos(), Default::default());
        j.f.original = true;
        j.f.dinheiro = 1000;
        j.f.campanha.campo(207, 81, 1);
        j.f.campanha.marcar(221);
        j.f.campanha.marcar(351);
        let mut s = Som::silencioso();
        let mut tecla = |j: &mut Jogo, novas| {
            atualizar(
                j,
                Teclas {
                    novas,
                    ..Default::default()
                },
                &mut s,
            )
        };
        atender(&mut j);
        for i in 0..5 {
            assert!(j.pc.voo.as_ref().unwrap().etapa == Etapa::Apresentacao(i));
            tecla(&mut j, OK);
        }
        tecla(&mut j, CIMA);
        assert_eq!(j.pc.voo.as_ref().unwrap().opcao, 1);
        tecla(&mut j, OK);
        assert!(j.pc.voo.as_ref().unwrap().etapa == Etapa::Escolha);
        tecla(&mut j, BAIXO);
        tecla(&mut j, OK);
        assert!(j.pc.voo.as_ref().unwrap().etapa == Etapa::Confirmar);
        tecla(&mut j, COMPARAR);
        tecla(&mut j, VOLTAR);
        assert!(j.pc.voo.is_none());
        assert_eq!(j.f.dinheiro, 1000);
        assert_eq!(j.f.campanha.travessia(), None);
        atender(&mut j);
        assert!(j.pc.voo.as_ref().unwrap().etapa == Etapa::Escolha);
        tecla(&mut j, OK);
        tecla(&mut j, OK);
        assert!(j.pc.voo.is_none());
        assert_eq!(j.f.dinheiro, 0);
        assert_eq!(j.f.campanha.travessia(), Some((38, 9)));
    }
}
