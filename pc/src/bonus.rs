//! Treino bônus da Academia Verde. As sequências e perfis foram lidos em
//! TRN_REL.BIN (USA), offsets 0x69AC e 0x6ACC. Referências das regras:
//! https://github.com/jype0/dw_decomp/blob/main/src/trn/trn_slots.c
//! https://github.com/jype0/dw_decomp/blob/main/src/trn/trn_reward.c
//! No PC o sorteio tem semente própria, a animação usa passos de 1/20 s e
//! o ganho normal é o da rotina de criação do PC, já arredondado por espécie.
use crate::{
    janela::{Teclas, CLICK, MENU, OK, VOLTAR},
    jogo::{Jogo, Modo},
    original::Pagina,
    som::Som,
    tela::{lerp, Tela, INK, LIGHT, MINT, SUN, W, WHITE},
};

const ORDEM: [usize; 6] = [4, 0, 3, 2, 1, 5];
const ESTAT: [&str; 6] = ["PV", "PM", "Ataque", "Defesa", "Velocidade", "Inteligência"];
const ROLOS: [[u8; 13]; 3] = [
    [1, 2, 3, 4, 5, 6, 7, 1, 3, 5, 2, 4, 6],
    [6, 4, 2, 5, 3, 1, 2, 5, 3, 6, 1, 4, 7],
    [7, 6, 5, 4, 6, 5, 4, 3, 2, 1, 3, 2, 1],
];
const PERFIS: [u8; 10] = [0, 0, 0, 0, 0, 1, 1, 1, 1, 2];

#[derive(Default)]
pub struct Bonus {
    pos: [usize; 3],
    desloc: [u8; 3],
    passos: [u8; 3],
    girando: [bool; 3],
    alvo: [u8; 3],
    confirmar: bool,
    ativo: bool,
    pedidos: usize,
    perfil: u8,
    semente: u32,
    fracao: f32,
    premio: i32,
    espera: u8,
    antes: [i32; 6],
    aviso: String,
    terminou: bool,
}

fn sorte(n: &mut u32, m: u32) -> usize {
    *n = n.wrapping_mul(1103515245).wrapping_add(12345);
    ((*n >> 16) % m) as usize
}

fn fator(simbolos: [u8; 3], posto: usize) -> i32 {
    let [a, b, c] = simbolos;
    if a != b || b != c {
        5
    } else if a == 7 {
        100
    } else if a as usize == 1 + ORDEM[posto] {
        40
    } else {
        20
    }
}

impl Bonus {
    fn simbolo(&self, i: usize, d: usize) -> u8 {
        ROLOS[i][(self.pos[i] + 13 - d) % 13]
    }
    fn parar(&mut self) {
        let i = self.pedidos;
        if i >= 3 {
            return;
        }
        self.pedidos += 1;
        let proximo = self.simbolo(i, 1);
        let dupla = self.alvo[0] == self.alvo[1];
        let ouro = self.alvo[..i].iter().all(|&s| s == 7);
        // A assistência comum procura o símbolo anterior até dois passos.
        // Sem assistência o último rolo desvia da coincidência. O perfil
        // especial procura o símbolo dourado enquanto ele estiver alinhado.
        let busca = match self.perfil {
            1 if i > 0 && (i == 1 || dupla) && self.alvo[0] != 7 => Some(self.alvo[0]),
            2 if ouro => Some(7),
            _ => None,
        };
        if let Some(alvo) = busca {
            if let Some(d) = (1..=2).find(|&d| self.simbolo(i, d) == alvo) {
                self.passos[i] = (d - 1) as u8;
                self.alvo[i] = alvo;
            }
        } else {
            self.alvo[i] = proximo;
            if i == 2
                && dupla
                && proximo == self.alvo[0]
                && (self.perfil == 0 || self.perfil == 1 && proximo == 7)
            {
                self.passos[i] = 1 + sorte(&mut self.semente, 2) as u8;
            }
        }
    }
    fn passo(&mut self, posto: usize, s: &mut Som) {
        for i in 0..3 {
            if !self.girando[i] {
                continue;
            }
            let y = self.desloc[i] + 16;
            self.desloc[i] = if y == 32 { 31 } else { y % 32 };
            if y <= 32 {
                continue;
            }
            self.pos[i] = (self.pos[i] + 12) % 13;
            if i < self.pedidos {
                if self.passos[i] == 0 {
                    self.girando[i] = false;
                    self.desloc[i] = 0;
                    s.efeito(0)
                } else {
                    self.passos[i] -= 1
                }
            }
        }
        if std::mem::take(&mut self.confirmar) {
            self.parar()
        }
        if self.girando == [false; 3] {
            self.premio = fator(std::array::from_fn(|i| self.simbolo(i, 0)), posto);
            s.efeito(if self.premio > 5 { 4 } else { 1 });
        }
    }
}

fn voltar(j: &mut Jogo) {
    j.modo = Modo::Atlas;
    j.pc.tela = Pagina::Fora;
    j.escolha = 0;
    j.pc.exibicao = 0.;
    j.trava = 0.25;
}

pub fn iniciar(j: &mut Jogo) {
    if j.pc.posto >= 6 {
        return voltar(j);
    }
    let mut seed = j.tempo.to_bits().rotate_left(13)
        ^ j.f.dia.wrapping_mul(0x9e3779b9)
        ^ (j.f.minutos as u32).rotate_left(7)
        ^ j.f.amigo
        ^ (j.pc.posto as u32);
    let perfil = PERFIS[sorte(&mut seed, 10)];
    j.pc.bonus = Bonus {
        perfil,
        pos: std::array::from_fn(|_| sorte(&mut seed, 13)),
        semente: seed,
        ..Bonus::default()
    };
    j.pc.tela = Pagina::Bonus;
    j.pc.exibicao = 0.;
    j.modo = Modo::Menu;
    j.escolha = 0;
    j.dura = 0.;
}

fn concluir(j: &mut Jogo, s: &mut Som) {
    premiar(j);
    crate::original::ginasio::iniciar(j, true, s);
}

pub(crate) fn resumo_ginasio(j: &Jogo) -> String {
    let b = &j.pc.bonus;
    let mut partes = vec![nome(b.premio).to_owned()];
    for (i, nome) in ["PV", "PM", "Ataque", "Defesa", "Velocidade", "Inteligência"].iter().enumerate() {
        let ganho = j.f.criacao.atributos[i] - b.antes[i];
        if ganho > 0 { partes.push(format!("{nome} +{ganho}")); }
    }
    if !b.aviso.is_empty() { partes.push(b.aviso.clone()); }
    partes.join("   ·   ")
}

fn premiar(j: &mut Jogo) {
    let area = crate::original::area_treino(j);
    let b = &mut j.pc.bonus;
    if b.terminou || b.premio == 0 {
        return;
    }
    b.terminou = true;
    b.antes = j.f.criacao.atributos;
    let exausto = j.f.criacao.cansaco >= 100;
    // Uma única chamada. Inclusive no erro passam uma hora, a energia e o
    // cansaço normais do posto. Técnicas e cuidados continuam em Ficha.
    let msg = j.f.concluir_treino(j.pc.posto, area);
    let attrs = &mut j.f.criacao.atributos;
    for (i, v) in attrs.iter_mut().enumerate() {
        let base = *v - b.antes[i];
        if !exausto && base > 0 {
            let teto = if i < 2 { 9999 } else { 999 };
            *v = (b.antes[i] + (base * b.premio / 10).min(999)).min(teto);
        }
    }
    if msg.contains("Nova técnica") {
        b.aviso = "Nova técnica aprendida!".into()
    } else if !msg.contains(" +") {
        b.aviso = msg
    } else if exausto {
        b.aviso = "Exaustão limita o ganho a um ponto por atributo.".into()
    }
    j.preparar(false);
}

pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) {
    if j.pc.tela != Pagina::Bonus {
        return;
    }
    let ok = k.nova(OK | CLICK);
    let sai = k.nova(VOLTAR | MENU);
    let area = crate::original::area_treino(j);
    let b = &mut j.pc.bonus;
    if b.terminou {
        if ok || sai {
            voltar(j);
            s.efeito(1)
        }
        return;
    }
    if !b.ativo {
        if sai {
            return voltar(j);
        }
        if ok {
            j.f.iniciar_treino(j.pc.posto, area);
            b.ativo = true;
            b.girando = [true; 3];
            s.efeito(1)
        }
        return;
    }
    if b.premio != 0 && (ok || sai) {
        return concluir(j, s);
    }
    if ok && b.pedidos < 3 {
        b.confirmar = true
    }
    b.fracao += dt.clamp(0., 1.) * 20.;
    while b.fracao >= 1. {
        b.fracao -= 1.;
        if b.premio == 0 {
            b.passo(j.pc.posto, s)
        } else {
            b.espera += 1;
            if b.espera >= 30 {
                return concluir(j, s);
            }
        }
    }
}

// Os emblemas seguem as placas da academia. Coordenadas no espaço de
// um símbolo 32 × 32, recortadas na boca de cada rolo durante a animação.
fn tinta(s: u8, x: f32, y: f32) -> u32 {
    let d = x.hypot(y);
    let a = x.abs();
    let l = |x0: f32, y0: f32, r: f32| (x - x0).hypot(y - y0) < r;
    let rosa = 0xf24972;
    let esc = 0x12233b;
    let ouro = 0xffbc32;
    let gelo = 0x60ebff;
    match s {
        1 => {
            let p = a / 11.8;
            let q = -y / 11.3 - 0.09;
            if (p * p + q * q - 1.).powi(3) < p * p * q.powi(3) {
                return if l(-6., -6., 2.) || l(-2.8, -5., 0.8) {
                    WHITE
                } else if y > 7. || a > 12. {
                    0xc32058
                } else {
                    rosa
                };
            }
        }
        2 if d < 13. => {
            return if d > 11.5 {
                gelo
            } else if d > 10. {
                esc
            } else if d > 5.9 {
                WHITE
            } else if l(-1.5, -2., 1.6) {
                gelo
            } else {
                esc
            }
        }
        3 if d < 13. => {
            if d > 11. || (y + x * 0.74).abs() < 1.8 {
                return rosa;
            }
            if d < 3. {
                return ouro;
            }
            return if (y.atan2(x) * 8.).cos() > -0.25 {
                WHITE
            } else {
                esc
            };
        }
        4 => {
            if l(-2.6, -4., 2.) {
                return WHITE;
            }
            if d < 7. {
                return if y < 3. { 0x32bbfc } else { 0x1661bf };
            }
            if d < 8. {
                return esc;
            }
            if d < 11.5 + 2.6 * (y.atan2(x) * 10.).cos() {
                return ouro;
            }
        }
        5 if y.abs() < 10. => {
            let p = x + y.abs() * 0.86;
            if p < -3. && x > -12. {
                return rosa;
            }
            if (-1.5..4.5).contains(&p) {
                return SUN;
            }
            if (6.4..12.4).contains(&p) {
                return WHITE;
            }
        }
        6 => {
            if a < 11. && y > -10. && y < 10. + (10. - a) * 0.25 {
                return if a < 1. || a > 9. || y > 7. {
                    0x3185c9
                } else if y < -8. + (10. - a) * 0.25 {
                    0x73cfff
                } else if (-5.0..6.0).contains(&y) && (y + 12. - a * 0.2).rem_euclid(4.) < 1.2 {
                    0x64829a
                } else {
                    WHITE
                };
            }
        }
        7 => {
            if l(-4., 4., 1.3)
                || l(4., 4., 1.3)
                || (a < 2.4 && (y - 7.5 + x * x * 0.18).abs() < 0.7)
            {
                return esc;
            }
            if l(-5., -2., 1.5) || l(-7., 3., 1.) || l(0., -7., 1.2) {
                return WHITE;
            }
            for (u, v, r) in [
                (0., 7., 12.5),
                (-0.5, 0., 9.5),
                (0., -5., 6.3),
                (-1., -9., 3.5),
            ] {
                let k = ((x - u) / r).powi(2) + ((y - v) / 4.5).powi(2);
                if k < 1. {
                    return if k > 0.8 || y - v > 2.5 {
                        0xc26b16
                    } else if y - v < -1.9 {
                        0xffed84
                    } else {
                        ouro
                    };
                }
            }
        }
        _ => {}
    }
    0
}

fn icone(t: &mut Tela, x: i32, y: i32, s: u8, centro: i32) {
    use std::sync::OnceLock;
    static ARTE: [OnceLock<Vec<u32>>; 7] = [const { OnceLock::new() }; 7];
    let img = ARTE[(s - 1) as usize].get_or_init(|| {
        let bruto: Vec<_> = (0..96 * 96)
            .map(|i| tinta(s, (i % 96 - 48) as f32 / 3., (i / 96 - 48) as f32 / 3.))
            .collect();
        (0..96 * 96)
            .map(|i| {
                if bruto[i] != 0 {
                    bruto[i]
                } else if [1, -1, 96, -96, 2, -2, 192, -192]
                    .into_iter()
                    .any(|d| bruto.get((i as i32 + d) as usize).copied().unwrap_or(0) != 0)
                {
                    INK
                } else {
                    0
                }
            })
            .collect()
    });
    let top = (centro - 96).max(y - 48);
    let fim = (centro + 96).min(y + 48);
    for py in top..fim {
        for px in 0..96 {
            let c = img[(py - y + 48) as usize * 96 + px];
            if c == 0 {
                continue;
            }
            let opacidade = ((py - centro).abs() - 56).max(0) as u32 * 4;
            t.px[py as usize * W + (x - 48) as usize + px] = lerp(c, INK, opacidade);
        }
    }
}

fn caixa(t: &mut Tela, x: i32, y: i32, w: i32, h: i32) {
    t.caixa(x, y, w, h, 9, 0x02050c, 256);
    t.caixa(x + 2, y + 2, w - 4, h - 4, 8, 0x70d6ef, 256);
    t.caixa(x + 5, y + 5, w - 10, h - 10, 6, 0x0b1a2d, 256);
}

fn nome(p: i32) -> &'static str {
    match p {
        5 => "Sem trinca   ×0,5",
        20 => "Trinca   ×2",
        40 => "Trinca do posto   ×4",
        100 => "Trinca dourada   ×10",
        _ => "Treino bônus",
    }
}

fn resultado(t: &mut Tela, j: &Jogo) {
    let b = &j.pc.bonus;
    caixa(t, 316, 94, 648, 382);
    t.centro(640, 133, nome(b.premio), 30, SUN);
    t.caixa(340, 162, 600, 2, 1, 0x31647d, 256);
    t.caixa(772, 167, 2, 286, 0, 0x31647d, 256);
    for (i, label) in ESTAT.iter().enumerate() {
        let y = 194 + i as i32 * 47;
        let valor = j.f.criacao.atributos[i];
        let inc = valor - b.antes[i];
        let max = if i < 2 { 9999. } else { 999. };
        t.texto(354, y, label, 24, SUN);
        t.centro(660, y - 4, &valor.to_string(), 24, WHITE);
        t.barra(
            574,
            y + 12,
            172,
            6,
            valor as f32 / max,
            if inc > 0 { MINT } else { LIGHT },
        );
        if inc > 0 {
            let c = 0x57defe;
            for k in 0..10 {
                t.caixa(810 - k, y - 10 + k, 2 * k + 1, 1, 0, c, 256);
            }
            t.caixa(807, y, 7, 10, 0, c, 256);
            t.texto(834, y, &inc.to_string(), 25, c)
        }
    }
    if !b.aviso.is_empty() {
        caixa(t, 186, 502, 908, 66);
        t.centro(640, 534, &b.aviso, 22, WHITE);
    }
    caixa(t, 461, 596, 358, 65);
    t.centro(640, 629, "X   Continuar", 24, WHITE);
}

pub fn desenhar(t: &mut Tela, j: &Jogo) {
    let b = &j.pc.bonus;
    if b.terminou {
        return resultado(t, j);
    }
    let cy = 234;
    caixa(t, 391, 67, 498, 316);
    t.centro(
        640,
        104,
        &format!("Treino bônus   ·   {}", crate::original::posto_treino(j)),
        26,
        SUN,
    );
    for i in 0..3 {
        let x = 517 + i as i32 * 123;
        let foco = i == b.pedidos && b.ativo;
        let c = if foco {
            SUN
        } else if b.premio > 5 {
            MINT
        } else {
            0x58869d
        };
        t.caixa(x - 53, cy - 99, 106, 198, 6, c, 256);
        t.caixa(x - 50, cy - 96, 100, 192, 4, 0x496278, 256);
        t.caixa(x - 50, cy - 48, 100, 96, 0, 0xd5f4f7, 256);
        let interpolado = if b.girando[i] {
            (48. * b.fracao) as i32
        } else {
            0
        };
        for d in -2..=1 {
            let n = ROLOS[i][(b.pos[i] + (13 + d) as usize) % 13];
            icone(
                t,
                x,
                cy + d * 96 + 3 * b.desloc[i] as i32 + interpolado,
                n,
                cy,
            );
        }
        if foco {
            for k in 0..10 {
                t.caixa(x - k, cy + 105 + k, 2 * k + 1, 1, 0, SUN, 256)
            }
        }
    }
    for i in 0..16 {
        t.caixa(427 + i, cy - 16 + i, 1, 33 - i * 2, 0, SUN, 256);
        t.caixa(853 - i, cy - 16 + i, 1, 33 - i * 2, 0, SUN, 256);
    }
    let instrucao = if b.premio != 0 {
        nome(b.premio)
    } else if !b.ativo {
        "X   Girar    ·    Esc   Voltar"
    } else {
        [
            "X   Parar 1º rolo",
            "X   Parar 2º rolo",
            "X   Parar 3º rolo",
            "Aguarde…",
        ][b.pedidos]
    };
    t.centro(
        640,
        358,
        instrucao,
        22,
        if b.premio > 5 { SUN } else { WHITE },
    );
    caixa(t, 181, 561, 918, 108);
    t.centro(
        640,
        593,
        &format!(
            "Três {} valem ×4. Três cocôs dourados valem ×10.",
            [
                "corações",
                "alvos",
                "rodas vermelhas",
                "sóis",
                "setas duplas",
                "livros"
            ][ORDEM[j.pc.posto]]
        ),
        23,
        MINT,
    );
    t.centro(
        640,
        633,
        "Outra trinca dobra os ganhos. Sem trinca, você ganha metade.",
        22,
        WHITE,
    );
}

#[cfg(test)]
mod testes {
    use super::*;
    fn partida(posto: usize) -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.amigo = 3;
        j.f.minutos = 480.;
        j.f.criacao.atributos = [800, 600, 80, 60, 70, 70];
        j.preparar(true);
        j.pc.posto = posto;
        iniciar(&mut j);
        j
    }
    fn tecla(j: &mut Jogo, s: &mut Som, n: u32, dt: f32) {
        atualizar(
            j,
            Teclas {
                novas: n,
                pressionadas: n,
                ..Default::default()
            },
            dt,
            s,
        )
    }
    #[test]
    fn quatro_premios_e_seis_placas() {
        for (posto, icone) in [5, 1, 4, 3, 2, 6].into_iter().enumerate() {
            assert_eq!(fator([icone; 3], posto), 40);
            assert_eq!(fator([icone, 7, icone], posto), 5);
            assert_eq!(fator([7; 3], posto), 100);
            assert_eq!(fator([icone % 6 + 1; 3], posto), 20);
        }
    }
    #[test]
    fn rolos_e_assistencia_do_disco() {
        let mut b = Bonus {
            perfil: 2,
            pos: [8, 0, 2],
            ..Default::default()
        };
        for _ in 0..3 {
            b.parar()
        }
        assert_eq!(b.alvo, [7; 3]);
        assert_eq!(b.passos, [1, 0, 1]);
        let pos = [1, 6, 10]; // símbolo 1 no passo seguinte dos três rolos
        let mut b = Bonus {
            perfil: 0,
            pos,
            ..Default::default()
        };
        for _ in 0..3 {
            b.parar()
        }
        assert!(b.passos[2] > 0);
        let mut b = Bonus {
            perfil: 1,
            pos,
            ..Default::default()
        };
        for _ in 0..3 {
            b.parar()
        }
        assert_eq!(b.alvo, [1; 3]);
        assert_eq!(b.passos, [0; 3]);
    }
    #[test]
    fn treino_por_teclas_aplica_uma_unica_sessao() {
        let mut s = Som::silencioso();
        let mut j = partida(1);
        j.pc.bonus.perfil = 1;
        j.pc.bonus.pos = [1, 6, 11];
        tecla(&mut j, &mut s, OK, 0.05);
        for _ in 0..3 {
            tecla(&mut j, &mut s, OK, 0.05)
        }
        tecla(&mut j, &mut s, 0, 0.5);
        assert_eq!(j.pc.bonus.premio, 40);
        assert_eq!(j.f.minutos, 480.);
        tecla(&mut j, &mut s, OK, 0.1);
        assert_eq!(j.f.criacao.atributos, [1120, 600, 88, 60, 70, 70]);
        assert_eq!(j.f.max, 1120);
        assert_eq!(j.f.minutos, 540.);
        assert_eq!(j.pc.tela, Pagina::Bonus);
        tecla(&mut j, &mut s, OK, 0.1);
        assert!(j.pc.tela == Pagina::Fora && j.modo == Modo::Atlas);
        tecla(&mut j, &mut s, OK, 0.1);
        assert_eq!(j.f.minutos, 540.);
    }
    #[test]
    fn bonus_usa_a_reforma_da_academia_uma_vez() {
        let mut j = partida(1);
        j.pc.posicao = Some((112, (464., 391.)));
        j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[219]})).unwrap();
        j.pc.bonus.premio = 20;
        premiar(&mut j);
        premiar(&mut j);
        assert_eq!(j.f.criacao.atributos, [992, 600, 84, 60, 70, 70]);
        assert_eq!(j.f.minutos, 540.);
    }

    #[test]
    fn repeticao_na_roleta_conta_so_ao_girar_mesmo_no_erro() {
        let mut j = partida(1);
        j.pc.posicao = Some((112, (464., 391.)));
        j.f.amigo = 2;
        j.f.preparar_criacao();
        j.f.criacao.treinos_infantis[0] = 9;
        let mut s = Som::silencioso();
        tecla(&mut j, &mut s, VOLTAR, 0.);
        assert_eq!(j.f.criacao.treinos_infantis[0], 9);
        iniciar(&mut j);
        tecla(&mut j, &mut s, OK, 0.);
        assert_eq!(j.f.criacao.treinos_infantis[0], 10);
        let pv = j.f.criacao.atributos[0];
        j.pc.bonus.premio = 5;
        premiar(&mut j);
        premiar(&mut j);
        assert_eq!(j.f.criacao.treinos_infantis[0], 10);
        assert_eq!(j.f.criacao.atributos[0] - pv, 40);
    }

    #[test]
    fn cancelar_antes_de_girar_e_limite_por_atributo() {
        let mut s = Som::silencioso();
        let mut j = partida(1);
        tecla(&mut j, &mut s, VOLTAR, 0.);
        assert_eq!(j.f.minutos, 480.);
        assert_eq!(j.pc.tela, Pagina::Fora);
        iniciar(&mut j);
        j.f.criacao.atributos[0] = 9900;
        j.pc.bonus.premio = 100;
        premiar(&mut j);
        assert_eq!(j.f.criacao.atributos[0], 9999);
        assert_eq!(j.f.criacao.atributos[2], 100);
        let mut j = partida(1);
        j.f.criacao.cansaco = 100;
        j.pc.bonus.premio = 100;
        premiar(&mut j);
        assert_eq!(j.f.criacao.atributos[0], 801);
    }
}
