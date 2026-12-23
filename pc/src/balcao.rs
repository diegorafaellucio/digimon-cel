//! Turno de Monochromon. GCAN11 e DG.SCN 199–202. Os lucros são
//! do estabelecimento. Só o pagamento final vai para o treinador.
use super::{dados, encontro, Encontro, Pe, Posicao};
use crate::{
    atores::Atores,
    janela::*,
    jogo::{Jogo, Modo},
    paisagem::{Camera, Mundo},
    som::Som,
    tela::*,
};
use serde::Deserialize;
#[derive(Deserialize)]
pub(super) struct Loja {
    clientes: [Cliente; 4],
    limites: [u32; 3],
    faixas: [u32; 4],
    salarios: [i32; 3],
}
#[derive(Deserialize)]
struct Cliente {
    ator: Posicao,
    pedido: [u32; 2],
    compra: [[u32; 9]; 3],
    saida: [u32; 3],
}
fn regras() -> &'static Loja {
    &dados().balcao
}
fn evento() -> &'static Encontro {
    encontro(49, 165).unwrap()
}
const ITENS: [&str; 3] = ["Carne", "Penico portátil", "Remédio"];
const PRECO: [u32; 3] = [50, 300, 1000];

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Fase {
    #[default]
    Convite,
    Pedido,
    Atendimento,
    Preco,
    Oferta,
    Recusa,
    Desistencia,
    Vazio,
    Venda,
    Lucro,
    Intervalo,
    Resultado,
    Salario,
}
use Fase::*;

#[derive(Default)]
pub struct Turno {
    pub(crate) fase: Fase,
    pub(crate) fala: Option<u8>,
    pub(crate) movimento: Option<MovimentoLoja>,
    origem: Option<(Pe, Pe)>,
    pub(crate) vagas: u32,
    intervalo: bool,
    pub(crate) lucro: u32,
    ultimo: u32,
    pub(crate) cliente: usize,
    pub(crate) produto: usize,
    pub(crate) indice: usize, // 0 = +50%, 5 = preço normal, 8 = -30%
    pub(crate) recusas: usize,
    cursor: usize,
}
impl Loja {
    fn salario(&self, lucro: u32) -> usize {
        self.faixas[2..].partition_point(|&limite| lucro >= limite)
    }
    fn tipo_cliente(&self, valor: u32) -> usize {
        self.limites.partition_point(|&limite| valor >= limite)
    }
}

impl Turno {
    fn fregues(&self) -> &'static Cliente {
        &regras().clientes[self.cliente]
    }
    pub(crate) fn preco(&self) -> u32 {
        PRECO[self.produto] / 10 * (15 - self.indice as u32)
    }
    fn ganho(&self) -> u32 {
        PRECO[self.produto] / 10 * (8 - self.indice as u32)
    }
    fn opcoes(&self) -> usize {
        if self.movimento.is_some() {
            return 0;
        }
        match self.fase {
            Convite if matches!(self.fala, Some(14 | 16)) => 2,
            Oferta => 2,
            Preco => 3,
            _ => 0,
        }
    }
    fn mudar(&mut self, fase: Fase) {
        self.fase = fase;
        self.fala = None;
        self.cursor = 0;
    }
    fn pagina(&mut self, j: &mut Jogo, fase: Fase, i: u8) {
        self.mudar(fase);
        self.fala = Some(i);
        let f = &evento().falas[i as usize];
        let autor = match i {
            33 => "Cidade Arquivo",
            34 => "Balcão",
            _ if f.ator == 0 => &j.f.jogador,
            _ => j.nome(f.ator),
        }
        .to_owned();
        j.dizer(&autor, &f.texto);
    }
    fn mover(&mut self, j: &Jogo, acao: AcaoLoja) {
        self.movimento = Some(iniciar_movimento(self, j.f.amigo, acao));
    }
    fn receber(&mut self, j: &mut Jogo) {
        // 153228 testa o fim antes da pausa. Um cliente que desiste
        // ocupa outra vaga e pode fazer o contador passar de 9 a 11.
        if self.vagas >= 20 {
            self.mover(j, AcaoLoja::Fim);
        } else if !self.intervalo && self.vagas >= 10 {
            self.intervalo = true;
            self.pagina(j, Intervalo, 17);
        } else {
            self.vagas += 1;
            let c = &mut j.f.campanha;
            self.cliente = regras().tipo_cliente(c.sorteio(9));
            let pedido = c.sorteio(100);
            self.produto = self.fregues().pedido.partition_point(|&l| pedido >= l);
            self.recusas = 0;
            self.mudar(Pedido);
            self.mover(j, AcaoLoja::Entrada);
        }
    }
    fn falar_cliente(&self, j: &mut Jogo, frase: &str) {
        j.dizer(&j.nome(self.fregues().ator.id).to_owned(), frase)
    }
    fn falar_treinador(&mut self, j: &mut Jogo, fase: Fase, frase: &str) {
        self.mudar(fase);
        j.dizer(&j.f.jogador.clone(), frase);
    }
    fn pedir(&mut self, j: &mut Jogo) {
        let pedidos = [
            [
                "Ei, me vê uma carne!",
                "Uma carne cairia bem agora.",
                "Quero carne.",
                "Ei, tem carne por aqui?",
            ],
            [
                "Me dá um penico portátil!",
                "Eu preciso de um penico portátil.",
                "Faço qualquer coisa por um penico portátil.",
                "Que aperto! Preciso de um penico portátil!",
            ],
            [
                "Tem remédio aí?",
                "Queria comprar um remédio.",
                "Estou procurando remédio.",
                "Preciso de remédio, depressa!",
            ],
        ];
        self.falar_cliente(j, pedidos[self.produto][self.cliente]);
    }
    fn atender(&mut self, j: &mut Jogo) {
        let frases = [
            [
                "Boas-vindas! Você quer carne, né? Bem...",
                "Temos carne de primeira! Deixe-me ver...",
                "Quer um pouco de carne, certo? Então...",
                "Quer carne, né? Pois bem...",
            ],
            [
                "Olá! Precisa de um penico portátil?",
                "Temos um ótimo penico portátil!",
                "Quer um penico portátil barato?",
                "Boas-vindas! Um penico portátil, certo?",
            ],
            [
                "Olá! Está procurando remédio?",
                "Boas-vindas! Precisa de remédio?",
                "Um remédio, certo?",
                "Boas-vindas! Quer um remédio?",
            ],
        ];
        let renegociar = [
            [
                "Bom... então...",
                "Você acha? Então...",
                "Pode ser. Nesse caso...",
                "Sério? Então...",
            ],
            [
                "É mesmo? Então...",
                "Sério? Nesse caso...",
                "Ah, é? Então...",
                "Não gostou? Então...",
            ],
            [
                "É mesmo? Então...",
                "Sério? Nesse caso...",
                "Tudo bem. Então...",
                "Você acha? Então...",
            ],
        ];
        let grupo = if self.fase == Recusa {
            renegociar
        } else {
            frases
        };
        self.falar_treinador(j, Atendimento, grupo[self.produto][self.cliente]);
    }
    fn decidir(&mut self, j: &mut Jogo) {
        let f = self.fregues();
        let aceitou = j.f.campanha.sorteio(100) < f.compra[self.produto][self.indice];
        if aceitou {
            let frases = [
                [
                    "Ótimo, negócio fechado!",
                    "Fechado!",
                    "Está bem, vou levar!",
                    "Tudo bem, eu compro!",
                ],
                [
                    "Fechado!",
                    "Certo, temos um acordo!",
                    "Tudo bem, vou levar!",
                    "Tudo bem, eu compro!",
                ],
                [
                    "Vou levar!",
                    "Pode embrulhar!",
                    "Fechamos negócio!",
                    "Tudo bem, eu compro!",
                ],
            ];
            self.mudar(Venda);
            self.falar_cliente(j, frases[self.produto][self.cliente]);
        } else {
            let desistiu = j.f.campanha.sorteio(100) < f.saida[self.recusas.min(2)];
            self.recusas += 1;
            self.mudar(if desistiu { Desistencia } else { Recusa });
            let tchau = [
                "Fui! Vou embora!",
                "Vou comprar em outro lugar!",
                "Estou perdendo meu tempo com você!",
                "Já chega! Vou embora!",
            ];
            let queixa = [
                [
                    "Faz um desconto!",
                    "Não está cobrando demais?",
                    "Isso está muito caro!",
                    "Que preço é esse?",
                ],
                [
                    "Acho meio caro.",
                    "Está cobrando demais!",
                    "Vamos lá, me dá um desconto!",
                    "Isso é caro demais!",
                ],
                [
                    "Você cobra caro demais.",
                    "Está caro demais!",
                    "Isso é um assalto!",
                    "Está meio caro.",
                ],
            ];
            self.falar_cliente(
                j,
                if desistiu {
                    tchau[self.cliente]
                } else {
                    queixa[self.produto][self.cliente]
                },
            );
        }
    }
    // SLUS 80102EC0..2F00. Preservar carteiras antigas acima do limite.
    fn pagar(&self, j: &mut Jogo) {
        let antes = j.f.dinheiro;
        let valor = regras().salarios[regras().salario(self.lucro)];
        j.f.dinheiro = antes.saturating_add(valor).min(999_999).max(antes);
    }
    fn terminar(&mut self, j: &mut Jogo) {
        // 154116/154300/155324. Só o último X consome o tempo de
        // serviço. O maior salário é pago *depois* de ambas as mensagens.
        if self.fala == Some(34) {
            self.pagar(j);
            j.f.campanha.marcar(evento().flag);
            j.f.campanha.mudar(evento().flag, 0);
        }
        j.f.turno_balcao();
        j.f.campanha.embarque = Some((44, 2));
        j.modo = Modo::Atlas;
    }
    fn finalizar_movimento(&mut self, j: &mut Jogo, acao: AcaoLoja) {
        match acao {
            AcaoLoja::Troca | AcaoLoja::Saida => self.receber(j),
            AcaoLoja::Entrada => self.pedir(j),
            AcaoLoja::Proposta => {
                self.mudar(Preco);
                j.dizer(
                    "Balcão",
                    &format!(
                        "Qual preço vou pedir? O preço normal é de {} Bits.",
                        PRECO[self.produto]
                    ),
                );
            }
            AcaoLoja::Venda => {
                // 619248..619282. O caixa muda após 10 ciclos, antes
                // do demonstrativo. No desconto máximo o lucro é zero.
                self.ultimo = self.ganho();
                self.lucro += self.ultimo;
                self.mudar(Lucro);
                j.dizer(
                    "Balcão",
                    &format!(
                        "Lucro total de {} Bits. Esta venda rendeu {} Bits.",
                        self.lucro, self.ultimo
                    ),
                );
            }
            AcaoLoja::Desistencia => {
                let espera = [
                    "Será que vem mais alguém?",
                    "Sem clientes... Que tédio!",
                    "Cadê os clientes?",
                    "Não vem ninguém...",
                ];
                self.falar_treinador(j, Vazio, espera[self.cliente]);
            }
            AcaoLoja::Intervalo => {
                // 3864 escreve o byte alto em P243. Testes <=2 e <=5.
                let nivel = regras().faixas[..2].partition_point(|&f| self.lucro >= f);
                self.pagina(j, Intervalo, 18 + nivel as u8);
            }
            AcaoLoja::Fim => self.pagina(j, Resultado, 21),
        }
    }
    fn avancar(&mut self, j: &mut Jogo, s: &mut Som) -> bool {
        match self.fase {
            Convite => match self.fala {
                Some(14 | 16) if self.cursor == 1 => self.pagina(j, Convite, 15),
                Some(14 | 16) => self.mover(j, AcaoLoja::Troca),
                Some(15) => {
                    j.modo = Modo::Atlas;
                    return false;
                }
                Some(i) => self.pagina(j, Convite, i + 1),
                None => return false,
            },
            Pedido | Recusa => self.atender(j),
            Atendimento => self.mover(j, AcaoLoja::Proposta),
            Preco => {
                self.indice = match self.cursor {
                    0 => j.f.campanha.sorteio(5) as usize,
                    1 => 5,
                    _ => 6 + j.f.campanha.sorteio(3) as usize,
                };
                self.falar_treinador(
                    j,
                    Oferta,
                    &format!(
                        "{} por {} Bits. Que tal?",
                        ITENS[self.produto],
                        self.preco()
                    ),
                );
            }
            Oferta if self.cursor == 0 => self.decidir(j),
            Oferta => self.mover(j, AcaoLoja::Proposta),
            Desistencia => self.mover(j, AcaoLoja::Desistencia),
            Vazio => {
                self.vagas += 1;
                self.receber(j);
            }
            Venda => self.mover(j, AcaoLoja::Venda),
            Lucro => self.mover(j, AcaoLoja::Saida),
            Intervalo if self.fala == Some(17) => self.mover(j, AcaoLoja::Intervalo),
            Intervalo => self.receber(j),
            Resultado => match self.fala {
                Some(21) => self.pagina(j, Resultado, 22 + regras().salario(self.lucro) as u8),
                Some(22 | 23) => {
                    self.pagar(j);
                    self.mudar(Salario);
                    j.dizer(
                        "Balcão",
                        if regras().salario(self.lucro) == 0 {
                            "Recebi 500 Bits!"
                        } else {
                            "Recebi 1.500 Bits!"
                        },
                    );
                }
                Some(32) => {
                    s.efeito(12);
                    self.pagina(j, Resultado, 33);
                }
                Some(33) => self.pagina(j, Salario, 34),
                Some(i) => self.pagina(j, Resultado, i + 1),
                None => return false,
            },
            Salario => {
                self.terminar(j);
                return false;
            }
        }
        true
    }
}

pub fn porta(area: usize, k: u8) -> Option<(usize, usize)> {
    match (area, k) {
        (44, 112) => Some((49, 0)),
        (49, 110) => Some((44, 2)),
        _ => None,
    }
}
pub fn iniciar(j: &mut Jogo, treinador: Pe, parceiro: Pe) -> bool {
    let c = &mut j.f.campanha;
    if c.local != Some(49) || c.recrutou(47) || c.embarque.is_some() || j.pc.balcao.is_some() {
        return false;
    }
    let primeira = c.marcar(136);
    let mut turno = Turno {
        origem: Some((treinador, parceiro)),
        ..Default::default()
    };
    turno.pagina(j, Convite, if primeira { 0 } else { 16 });
    j.pc.balcao = Some(turno);
    true
}

const X: i32 = 885;
const Y: i32 = 282;
pub fn atualizar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) -> bool {
    let Some(mut t) = j.pc.balcao.take() else {
        return false;
    };
    if j.f.campanha.local != Some(49) || j.f.campanha.recrutou(47) {
        j.modo = Modo::Atlas;
        return true;
    }
    // Não transferir o X de uma caminhada à página seguinte.
    if let Some(mut mov) = t.movimento.take() {
        let ate = (mov.q + dt.max(0.) * 20.).min(mov.fim);
        sons_movimento(&t, j.f.amigo, mov, ate, &mut |som| s.efeito(som));
        if ate >= mov.fim {
            t.finalizar_movimento(j, mov.acao);
        } else {
            mov.q = ate;
            t.movimento = Some(mov);
        }
        j.pc.balcao = Some(t);
        return true;
    }
    let n = t.opcoes();
    let mut confirmar = k.nova(OK);
    if n > 0 {
        if k.nova(CIMA | BAIXO | ESQ | DIR) {
            t.cursor = (t.cursor + if k.nova(CIMA | ESQ) { n - 1 } else { 1 }) % n;
            s.efeito(1)
        }
        if k.nova(CLICK)
            && (X..X + 338).contains(&k.mouse.0)
            && (Y..Y + n as i32 * 56).contains(&k.mouse.1)
        {
            t.cursor = ((k.mouse.1 - Y) / 56) as usize;
            confirmar = true
        }
        if k.nova(COMPARAR | VOLTAR) && matches!(t.fase, Convite | Oferta) {
            t.cursor = 1;
            confirmar = true
        }
    } else {
        confirmar |= k.nova(CLICK | COMPARAR | VOLTAR)
    }
    if !confirmar || t.avancar(j, s) {
        j.pc.balcao = Some(t)
    }
    true
}

include!("palco_monochromon.rs");
pub fn desenhar(t: &mut Tela, j: &Jogo) -> bool {
    let Some(q) = &j.pc.balcao else { return false };
    if q.movimento.is_some() {
        return true;
    }
    if q.fase != Convite {
        t.caixa(32, 28, 356, 122, 18, INK, 246);
        t.texto(57, 54, "TURNO NA LOJA", 16, MINT);
        t.centro(330, 54, &format!("{} / 20", q.vagas.min(20)), 17, LIGHT);
        t.texto(57, 93, "Lucro", 21, WHITE);
        t.texto(158, 93, &format!("{} Bits", q.lucro), 29, SUN);
        for i in 0..20 {
            t.caixa(
                56 + i * 15 + (i / 10) * 6,
                122,
                12,
                6,
                2,
                if i < q.vagas as i32 { MINT } else { 0x35536b },
                256,
            )
        }
        if q.fase == Lucro {
            t.caixa(42, 160, 290, 51, 13, INK, 239);
            t.centro(
                187,
                185,
                &format!("Nesta venda   +{} Bits", q.ultimo),
                20,
                MINT,
            );
        }
    }
    if q.opcoes() == 0 {
        return false;
    }
    let (titulo, opcoes) = match q.fase {
        Convite => (
            "Turno de oito horas",
            vec!["Aceitar o trabalho".to_string(), "Agora não".to_string()],
        ),
        Preco => (
            ITENS[q.produto],
            vec![
                "Aumentar o preço".to_string(),
                format!("Manter por {} Bits", PRECO[q.produto]),
                "Dar desconto".to_string(),
            ],
        ),
        Oferta => (
            "Confirmar o preço",
            vec![
                format!("Oferecer por {} Bits", q.preco()),
                "Repensar".to_string(),
            ],
        ),
        _ => return false,
    };
    t.painel(X - 18, Y - 59, 374, 71 + opcoes.len() as i32 * 56);
    if matches!(q.fase, Preco | Oferta) {
        crate::bolsa::icone(t, X + 19, Y - 28, [38, 32, 14][q.produto], 20);
        t.texto(X + 52, Y - 28, titulo, 22, MINT);
    } else {
        t.texto(X + 8, Y - 28, titulo, 22, MINT)
    }
    for (i, descricao) in opcoes.into_iter().enumerate() {
        let y = Y + 56 * i as i32;
        let foco = i == q.cursor;
        t.caixa(X, y, 338, 49, 12, if foco { SUN } else { NAVY }, 256);
        t.centro(
            X + 169,
            y + 25,
            &descricao,
            20,
            if foco { INK } else { WHITE },
        )
    }
    t.texto(874, 653, "Setas   Escolher      X   Confirmar", 17, LIGHT);
    true
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn probabilidades_e_precos_usa() {
        let l = regras();
        assert_eq!(
            (0..9).map(|n| l.tipo_cliente(n)).collect::<Vec<_>>(),
            [0, 0, 0, 1, 1, 1, 2, 2, 3]
        );
        assert_eq!(l.clientes[2].compra[2][0..3], [2, 2, 2]);
        assert_eq!(l.clientes[2].compra[0][0..3], [1, 1, 1]);
        assert_eq!(l.clientes[3].saida, [50, 50, 100]);
        assert_eq!(l.clientes[0].saida, [5, 15, 50]);
        for (produto, base) in PRECO.into_iter().enumerate() {
            for indice in 0..9 {
                let q = Turno {
                    produto,
                    indice,
                    ..Default::default()
                };
                assert_eq!(q.preco() - q.ganho(), base * 7 / 10);
            }
        }
    }
    fn partida() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.original = true;
        j.f.campanha.campo(49, 81, 7);
        j
    }
    fn fim_movimento(t: &mut Turno, j: &mut Jogo) {
        let m = t.movimento.take().unwrap();
        t.finalizar_movimento(j, m.acao);
    }

    #[test]
    fn convite_recusa_retorno_e_bloqueio_de_entrada() {
        let mut j = partida();
        let mut s = Som::silencioso();
        let abrir = |j: &mut Jogo| iniciar(j, (208., 165.), (172., 174.));
        let tecla = |j: &mut Jogo, b, s: &mut Som| {
            assert!(atualizar(
                j,
                Teclas {
                    novas: b,
                    ..Default::default()
                },
                0.05,
                s
            ))
        };
        let antes = (j.f.dinheiro, j.f.minutos, j.f.campanha.sorte);
        assert!(abrir(&mut j));
        for i in 0..14 {
            let t = j.pc.balcao.as_ref().unwrap();
            assert_eq!((t.fala, t.opcoes()), (Some(i), 0));
            tecla(&mut j, OK, &mut s);
        }
        assert_eq!(j.pc.balcao.as_ref().unwrap().opcoes(), 2);
        tecla(&mut j, VOLTAR, &mut s);
        assert_eq!(j.pc.balcao.as_ref().unwrap().fala, Some(15));
        tecla(&mut j, OK, &mut s);
        assert!(j.pc.balcao.is_none());
        assert_eq!(antes, (j.f.dinheiro, j.f.minutos, j.f.campanha.sorte));
        assert_eq!(j.f.campanha.travessia(), None);
        assert!(abrir(&mut j));
        assert_eq!(j.pc.balcao.as_ref().unwrap().fala, Some(16));
        tecla(&mut j, OK, &mut s);
        tecla(&mut j, OK, &mut s);
        let t = j.pc.balcao.as_ref().unwrap();
        assert_eq!((t.vagas, t.movimento.unwrap().q, t.opcoes()), (0, 1., 0));
        assert!(!abrir(&mut j));
    }

    #[test]
    fn desconto_repensar_e_desistencia() {
        let mut j = partida();
        let mut s = Som::silencioso();
        let mut t = Turno {
            fase: Preco,
            cliente: 3,
            produto: 2,
            vagas: 9,
            cursor: 2,
            ..Default::default()
        };
        j.f.campanha.sorte = 1;
        t.avancar(&mut j, &mut s);
        assert_eq!(t.fase, Oferta);
        assert!((700..=900).contains(&t.preco()));
        t.cursor = 1;
        t.avancar(&mut j, &mut s);
        assert_eq!(t.movimento.unwrap().fim, 10.);
        fim_movimento(&mut t, &mut j);
        assert_eq!((t.fase, t.vagas, t.recusas, t.lucro), (Preco, 9, 0, 0));
        t.avancar(&mut j, &mut s);
        assert!((1100..=1500).contains(&t.preco()));
        t.recusas = 2;
        j.f.campanha.sorte = 1;
        t.avancar(&mut j, &mut s);
        assert_eq!(t.fase, Desistencia);
        t.avancar(&mut j, &mut s);
        fim_movimento(&mut t, &mut j);
        assert_eq!((t.fase, t.vagas, t.lucro), (Vazio, 9, 0));
        t.avancar(&mut j, &mut s);
        assert_eq!((t.fase, t.fala, t.vagas), (Intervalo, Some(17), 10));
        t.avancar(&mut j, &mut s);
        fim_movimento(&mut t, &mut j);
        assert_eq!(t.fala, Some(18));
        t.avancar(&mut j, &mut s);
        fim_movimento(&mut t, &mut j);
        assert_eq!((t.recusas, t.vagas, t.fase), (0, 11, Pedido));
    }

    #[test]
    fn lucro_somente_no_decimo_ciclo_e_pausa_por_byte_alto() {
        let mut j = partida();
        let mut s = Som::silencioso();
        let mut t = Turno {
            fase: Venda,
            produto: 2,
            indice: 0,
            ..Default::default()
        };
        t.avancar(&mut j, &mut s);
        j.pc.balcao = Some(t);
        let k = || Teclas {
            novas: OK,
            ..Default::default()
        };
        assert!(atualizar(&mut j, k(), 0.45, &mut s));
        assert_eq!(j.pc.balcao.as_ref().unwrap().lucro, 0);
        assert!(atualizar(&mut j, k(), 0.05, &mut s));
        let mut t = j.pc.balcao.take().unwrap();
        assert_eq!((t.lucro, t.fase), (800, Lucro));
        for (valor, frase) in [(767, 18), (768, 19), (1535, 19), (1536, 20)] {
            t.lucro = valor;
            t.finalizar_movimento(&mut j, AcaoLoja::Intervalo);
            assert_eq!(t.fala, Some(frase));
        }
        t.vagas = 21;
        t.receber(&mut j);
        assert_eq!(t.movimento.unwrap().fim, 40.);
        fim_movimento(&mut t, &mut j);
        assert_eq!(t.fala, Some(21));
    }

    #[test]
    fn pagamento_e_virada_do_dia() {
        let mut s = Som::silencioso();
        for (lucro, salario, entrou) in [
            (0, 500, false),
            (1791, 500, false),
            (1792, 1500, false),
            (3071, 1500, false),
            (3072, 2000, true),
        ] {
            let mut j = partida();
            j.f.minutos = 1200.;
            j.f.dia = 7;
            let mut t = Turno {
                lucro,
                ..Default::default()
            };
            let antes = j.f.dinheiro;
            t.pagina(&mut j, Resultado, 21);
            t.avancar(&mut j, &mut s);
            assert_eq!(j.f.dinheiro, antes);
            if entrou {
                for i in 24..=33 {
                    assert_eq!(t.fala, Some(i));
                    assert!(t.avancar(&mut j, &mut s));
                }
                assert_eq!(t.fala, Some(34));
                assert_eq!(j.f.dinheiro, antes);
            } else {
                assert_eq!(t.fala, Some(if salario == 500 { 22 } else { 23 }));
                assert!(t.avancar(&mut j, &mut s));
                assert_eq!(j.f.dinheiro, antes + salario);
            }
            assert_eq!(t.fase, Salario);
            assert_eq!(j.f.minutos, 1200.);
            assert!(!j.f.campanha.recrutou(47));
            assert_eq!(j.f.campanha.travessia(), None);
            assert!(!t.avancar(&mut j, &mut s));
            assert_eq!(
                (j.f.dia, j.f.minutos, j.f.dinheiro),
                (8, 240., antes + salario)
            );
            assert_eq!(j.f.campanha.recrutou(47), entrou);
            assert_eq!(j.f.campanha.loja(), entrou);
            assert_eq!(j.f.campanha.travessia(), Some((44, 2)));
            assert_eq!(j.f.campanha.travessia(), None);
            if entrou {
                assert!(!iniciar(&mut j, (208., 165.), (180., 172.)));
                assert_eq!(j.f.campanha.prosperidade(), 2);
            }
        }
    }

    #[test]
    fn teto_da_carteira_do_treinador() {
        let mut j = partida();
        let t = Turno {
            lucro: 3072,
            ..Default::default()
        };
        j.f.dinheiro = 999_500;
        t.pagar(&mut j);
        assert_eq!(j.f.dinheiro, 999_999);
    }
}
