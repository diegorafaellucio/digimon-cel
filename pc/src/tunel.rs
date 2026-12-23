// DG.SCN 28 a 32. A escavação e o atalho usam o dia absoluto da ficha,
// inclusive quando o parceiro dorme ou o cartão é recarregado.
#[derive(Deserialize)]
struct AtorComFalas {
    #[serde(flatten)]
    ator: Posicao,
    falas: Vec<FalaEvento>,
}
#[derive(Deserialize)]
struct Mineiro {
    #[serde(flatten)]
    ator: Posicao,
    texto: String,
}
impl Mineiro {
    fn corresponde(&self, area: usize, n: Npc) -> bool {
        self.ator.area == area && self.ator.id == n.id && self.ator.p == n.p
    }
}
#[derive(Deserialize)]
struct Tunel {
    prosperidade_sul: u32,
    sul: AtorComFalas,
    ajudantes: Vec<Mineiro>,
    lava_fria: Vec<Mineiro>,
    cozinha: AtorComFalas,
    terra: AtorComFalas,
    trabalhador: Posicao,
    rocha: AtorComFalas,
    pequenos: Vec<u32>,
    duelo: Adversario,
}
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
enum CaixaTerra {
    #[default]
    Livre,
    Aceita,
    Cheia,
    Vazia,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Escavacao {
    inicio: Option<u32>,
    viagens: u8,
    caixa: CaixaTerra,
    atalho: Option<u32>,
}
#[derive(Default, Clone, Copy)]
pub enum EventoTunel {
    #[default]
    Fora,
    Duelo(usize, Npc),
    Oferta,
    Travessia(usize),
}
impl Campanha {
    fn operario(&mut self, area: usize, linhas: &[usize]) {
        let t = &dados().tunel;
        let n = match area {
            26 => &t.sul,
            27 => &t.cozinha,
            28 => &t.terra,
            29 => &t.rocha,
            _ => unreachable!(),
        };
        for &i in linhas {
            let f = &n.falas[i];
            self.falas.push_back((f.ator, f.texto.clone()))
        }
    }
    fn retirou_terra(&self) -> bool {
        let e = &self.escavacao;
        e.viagens >= 10
            || e.inicio.is_some_and(|d| {
                self.dia.saturating_sub(d) >= 5
                    && matches!(e.caixa, CaixaTerra::Livre | CaixaTerra::Aceita)
            })
    }
    pub fn rocha_removida(&self) -> bool {
        self.flags.contains(&120) || self.recrutou(9)
    }
    fn prazo_atalho(&self) -> bool {
        self.flags.contains(&353)
            && self
                .escavacao
                .atalho
                .is_some_and(|d| self.dia.saturating_sub(d) >= 3)
    }
    pub fn atalho_aberto(&self) -> bool {
        self.flags.contains(&126) || self.recrutou(38)
    }
    // Só concluir a conversa após o fechamento de sua última caixa.
    fn fechar_obra(&mut self) {
        match self.local {
            Some(27) if self.etapa(140) == 2 => {
                self.mudar(140, 0);
                self.marcar(140);
            }
            Some(29) if self.etapa(120) == 1 => {
                self.mudar(120, 0);
                if self.marcar(120) {
                    self.embarque = Some((30, 0));
                }
            }
            Some(32) if self.etapa(353) == 1 => {
                self.mudar(353, 0);
                if self.marcar(353) {
                    self.escavacao.atalho = Some(self.dia);
                }
            }
            Some(32) if self.despedida == Some((32, None)) => {
                self.marcar(238);
            }
            _ => {}
        }
    }
    pub fn perseguicao_tunel(&self) -> bool {
        self.flags.contains(&150) && !self.flags.contains(&234)
    }
    pub fn galeria_sul(&self) -> usize {
        if self.recrutou(9) && self.prosperidade() >= dados().tunel.prosperidade_sul {
            126
        } else {
            26
        }
    }
    fn equipe_tunel(&self, area: usize, ns: &mut Vec<Npc>) {
        let t = &dados().tunel;
        match area {
            24 | 25 => {
                // O bando de Ogremon substitui os três habitantes apenas
                // na perseguição do roteiro, após a flag 150.
                ns.retain(|n| n.id != 154);
                if self.carregando() {
                    for n in ns {
                        if n.id == 80 {
                            n.combate = false
                        }
                    }
                }
            }
            26 => t.sul.ator.inserir(ns, false, None),
            27 => t.cozinha.ator.inserir(ns, false, Some(t.duelo)),
            28 => {
                ns.retain(|n| n.id != 158);
                if !self.retirou_terra() {
                    let pos = if self.escavacao.viagens >= 5 {
                        t.trabalhador
                    } else {
                        t.terra.ator
                    };
                    pos.inserir(ns, false, None);
                }
            }
            29 if !self.recrutou(9) => t.rocha.ator.inserir(ns, false, None),
            33 | 123 | 125 => {
                ns.retain(|n| n.id != 127);
                for d in t.lava_fria.iter().filter(|d| d.ator.area == area) {
                    ns.push(Npc {
                        id: d.ator.id,
                        p: d.ator.p,
                        ang: d.ator.ang,
                        combate: false,
                        pv: 500,
                        bits: 100,
                    });
                }
            }
            _ => {}
        }
    }
    fn vitoria_tunel(&mut self, area: usize, id: u32) -> Option<String> {
        if self.local != Some(area) {
            return None;
        }
        match (area, id) {
            (27, 158) if self.etapa(140) == 1 && !self.flags.contains(&140) => {
                self.mudar(140, 2);
                self.operario(27, &[4, 5, 6, 7, 8, 9, 10, 11]);
                Some("A escavação pode continuar.".into())
            }
            (31, 133) if self.etapa(230) > 0 && !self.recrutou(9) => {
                let e = encontro(31, 133).unwrap();
                if self.etapa(230) == 2 {
                    self.enfileirar(e, &[19, 20]);
                    self.enfileirar(e, &[10, 11, 12, 13, 14, 15, 16, 17]);
                } else {
                    self.enfileirar(e, &[7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]);
                }
                self.mudar(230, 0);
                self.despedida = Some((31, Some(133)));
                Some("Meramon quer conversar.".into())
            }
            _ => None,
        }
    }
    fn conversa_tunel(&mut self, area: usize, n: Npc, cansaco: i32) -> (EventoTunel, bool) {
        use CaixaTerra::*;
        use EventoTunel::*;
        let mut efeito = Fora;
        let mut pagar = false;
        match (area, n.id) {
            (26, 158) => {
                self.marcar(44);
                self.operario(26, &[0, 1, 2, 3]);
            }
            (27, 158) if self.flags.contains(&140) => self.operario(27, &[12]),
            (27, 158) => {
                self.operario(27, &[1, 2, 3]);
                self.mudar(140, 1);
                efeito = Duelo(area, n);
            }
            (28, 158) if !self.flags.contains(&140) => self.operario(28, &[11]),
            (28, 158) if !self.retirou_terra() => match self.escavacao.caixa {
                Cheia => self.operario(28, &[5]),
                Aceita => self.operario(28, &[6]),
                Vazia => {
                    self.escavacao.caixa = Livre;
                    self.escavacao.viagens += 1;
                    self.operario(28, &[2, 3, 4]);
                    if self.retirou_terra() {
                        self.operario(28, &[0, 1])
                    }
                    pagar = true
                }
                Livre if self.escavacao.inicio.is_none() => {
                    self.escavacao.inicio = Some(self.dia);
                    self.operario(28, &[12, 13, 14, 15, 16, 17, 18, 19, 20, 21]);
                    efeito = Oferta;
                }
                Livre if cansaco >= 70 => self.operario(28, &[7, 8]),
                Livre => {
                    self.operario(28, &[9, 10]);
                    efeito = Oferta;
                }
            },
            (29, 158) if self.rocha_removida() => self.operario(29, &[12]),
            (29, 158) if self.retirou_terra() => {
                self.operario(29, &[0, 1, 2, 3, 4, 5]);
                if dados().tunel.pequenos.contains(&self.parceiro) {
                    self.operario(29, &[13]);
                } else {
                    self.mudar(120, 1);
                    self.operario(29, &[6, 7, 8, 9, 10, 11]);
                }
            }
            (31, 133) if self.rocha_removida() && !self.recrutou(9) => {
                let e = encontro(area, n.id).unwrap();
                if self.marcar(230) {
                    self.mudar(230, 1);
                    self.enfileirar(e, &[0, 1, 2, 3, 4, 5, 6]);
                } else {
                    self.mudar(230, 2);
                    self.enfileirar(e, &[18]);
                }
                efeito = Duelo(area, n);
            }
            (32, 158) if self.recrutou(9) && !self.recrutou(38) => {
                let e = encontro(area, n.id).unwrap();
                if !self.flags.contains(&353) {
                    self.mudar(353, 1);
                    self.enfileirar(e, &[0]);
                } else if self.prazo_atalho() || self.atalho_aberto() {
                    self.despedida = Some((32, Some(158)));
                    self.enfileirar(e, &[1, 2, 3, 4, 5, 6, 8]);
                } else {
                    self.enfileirar(e, &[7]);
                }
            }
            _ => {}
        }
        (efeito, pagar)
    }
    pub fn caixa_na_pilha(&self) -> bool {
        self.local == Some(28)
            && self.escavacao.caixa == CaixaTerra::Aceita
            && !self.retirou_terra()
    }
    pub fn carregando(&self) -> bool {
        matches!(self.escavacao.caixa, CaixaTerra::Cheia | CaixaTerra::Vazia)
    }
    pub fn bloqueio_tunel(&self, area: usize, destino: usize) -> Option<&'static str> {
        match (area, destino) {
            (24, 7) | (25, 26 | 27 | 126) if self.carregando() => {
                Some("Devolva a caixa a Drimogemon antes de sair.")
            }
            (28, 29) if !self.retirou_terra() => {
                Some("Escavação em andamento. Fale com Drimogemon.")
            }
            (29, 30 | 122) if !self.rocha_removida() => {
                Some("Uma rocha bloqueia a passagem. Fale com Drimogemon.")
            }
            (32, 23) if !self.atalho_aberto() => Some("A obra do atalho ainda está em andamento."),
            _ => None,
        }
    }
    pub fn instrucao_obra(&self) -> Option<String> {
        use CaixaTerra::*;
        let e = &self.escavacao;
        match self.local? {
            24 | 25 | 28 if e.inicio.is_some() && !self.retirou_terra() => Some(match e.caixa {
                Aceita => "Pegue a caixa na pilha de terra".into(),
                Cheia => "Leve a terra à entrada do túnel".into(),
                Vazia => "Volte a Drimogemon para receber".into(),
                Livre => format!("Terra retirada    {} / 10", e.viagens),
            }),
            32 if !self.atalho_aberto() => e
                .atalho
                .map(|d| format!("Atalho    {} / 3 dias", self.dia.saturating_sub(d))),
            _ => None,
        }
    }
    pub fn ponto_obra(&self) -> Option<&'static str> {
        match (self.local?, self.celula, self.escavacao.caixa) {
            (28, 81, CaixaTerra::Aceita) if !self.retirou_terra() => {
                Some("X    Pegar caixa de terra")
            }
            (24, 51, CaixaTerra::Cheia) => Some("X    Despejar a terra"),
            _ => None,
        }
    }
    pub fn usar_caixa(&mut self) -> Option<&'static str> {
        self.ponto_obra()?;
        if self.local == Some(28) {
            self.escavacao.caixa = CaixaTerra::Cheia;
            Some("Você pegou uma caixa de terra.")
        } else {
            self.escavacao.caixa = CaixaTerra::Vazia;
            Some("Terra despejada. Leve a caixa vazia a Drimogemon.")
        }
    }
}

pub fn falar_tunel(j: &mut crate::jogo::Jogo, area: usize, n: Npc) -> bool {
    let t = &dados().tunel;
    let falas = match (area, n.id) {
        (24 | 25, 80) if j.f.campanha.carregando() => Some(&t.ajudantes),
        (33 | 123 | 125, 127) => Some(&t.lava_fria),
        _ => None,
    };
    if let Some(d) = falas.and_then(|lista| lista.iter().find(|d| d.corresponde(area, n))) {
        j.pc.resposta = None;
        j.dizer(
            if n.id == 80 {
                "Goburimon"
            } else {
                "DemiMeramon"
            },
            &d.texto,
        );
        return true;
    }
    if !matches!((area, n.id), (26..=29 | 32, 158) | (31, 133)) {
        return false;
    }
    let f = &mut j.f;
    let (evento, pagar) = f.campanha.conversa_tunel(area, n, f.criacao.cansaco);
    if pagar {
        f.dinheiro = f.dinheiro.saturating_add(500).min(999999).max(f.dinheiro);
        for (k, soma, limite) in [(0, 50, 9999), (2, 5, 999), (3, 5, 999)] {
            let v = &mut f.criacao.atributos[k];
            *v = (*v + soma).min(limite);
        }
        f.max = f.criacao.atributos[0];
        f.criacao.cansaco = (f.criacao.cansaco + 10).min(100);
    }
    j.pc.tunel = evento;
    j.pc.resposta = None;
    crate::original::continuacao(j)
}
// DG.SCN 48090 e 94690. Antes de atravessar é possível entrar a pé.
pub fn oferecer_atalho(j: &mut crate::jogo::Jogo, area: usize) -> bool {
    let c = &mut j.f.campanha;
    if c.perseguicao_tunel() {
        if area != 23 {
            return false;
        }
        // MIHA04B em 94690. O retorno só começa ao fechar a segunda fala.
        c.trecho_canion(CenaCanion::Pressentimento, 0, &[
            (0, "Estou com um mau pressentimento..."),
            (0, "Você também? Foi o que pensei."),
        ]);
        j.pc.tunel = EventoTunel::Fora;
        j.pc.canion = EventoCanion::Fora;
        j.pc.resposta = None;
        return crate::original::continuacao(j);
    }
    if !c.recrutou(38) {
        return false;
    }
    j.pc.tunel = EventoTunel::Travessia(area);
    j.pc.resposta = None;
    let nome = j.f.jogador.clone();
    j.dizer(
        &nome,
        if area == 7 {
            "Não há mais nada no túnel... Vamos atravessar correndo?"
        } else {
            "Não há nada no túnel. Vamos atravessá-lo?"
        },
    );
    true
}
pub fn avancar_tunel(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::{janela::*, jogo::Modo};
    if j.f.campanha.mais_falas() || !k.nova(OK | CLICK | COMPARAR | VOLTAR) {
        return false;
    }
    match std::mem::take(&mut j.pc.tunel) {
        EventoTunel::Fora => return false,
        EventoTunel::Travessia(de) => {
            let correr = if k.nova(CLICK) {
                match k.mouse {
                    (304..=600, 610..=672) => true,
                    (680..=976, 610..=672) => false,
                    _ => {
                        j.pc.tunel = EventoTunel::Travessia(de);
                        return true;
                    }
                }
            } else {
                k.nova(OK)
            };
            j.f.campanha.embarque = Some(match (de, correr) {
                (7, true) => (23, 2),
                (7, false) => (24, 0),
                (23, true) => (7, 1),
                (23, false) => (32, 1),
                _ => return false,
            });
            j.modo = Modo::Atlas;
        }
        EventoTunel::Duelo(area, n) => {
            j.modo = Modo::Atlas;
            j.desafiar(n, area);
        }
        EventoTunel::Oferta => {
            if k.nova(OK | CLICK) {
                j.f.campanha.escavacao.caixa = CaixaTerra::Aceita;
                j.f.campanha.operario(28, &[22]);
            } else {
                j.f.campanha.operario(28, &[23]);
            }
            crate::original::continuacao(j);
        }
    }
    true
}

pub fn pausa_meramon(j: &crate::jogo::Jogo) -> bool {
    matches!(j.pc.meramon, Some((28 | 4, _)))
}
pub fn animar_meramon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    let avanca = k.nova(OK | VOLTAR | CLICK);
    let c = &j.f.campanha;
    if let Some((anim, antes)) = j.pc.meramon {
        let q = antes + dt.max(0.) * 20.;
        if anim == 0 {
            if c.falas.is_empty() && avanca {
                j.pc.meramon = None;
            } else {
                j.pc.meramon = Some((0, q.min(230.)));
            }
            return false;
        }
        let cruzou = |n: f32| antes + 0.001 < n && q + 0.001 >= n;
        if anim == 28 {
            for n in [20., 40., 60.] {
                if cruzou(n) {
                    s.efeito(14);
                }
            }
        } else {
            for n in [1., 7., 11., 17., 21., 27., 31., 37., 41., 47., 51.] {
                if cruzou(n) {
                    s.efeito(10);
                }
            }
        }
        // Aos 70 ciclos a dupla corre até o ator. Reservar 30 para a
        // aproximação no PC e os dois intervalos de 20 antes da fala 5.
        let fim = if anim == 28 { 140. } else { 100. };
        if q + 0.001 >= fim {
            j.pc.meramon = if anim == 4 {
                s.efeito(12);
                None
            } else {
                Some((0, q))
            };
            crate::original::continuacao(j);
        } else {
            j.pc.meramon = Some((anim, q));
        }
        return true;
    }
    if !avanca {
        return false;
    }
    if matches!(j.pc.tunel, EventoTunel::Duelo(31, _)) && c.falas.len() == 2 {
        j.pc.meramon = Some((28, 0.));
        return true;
    }
    if c.despedida == Some((31, Some(133))) && c.falas.len() == 1 {
        j.pc.meramon = Some((4, 0.));
        return true;
    }
    false
}
pub fn corrida_meramon(q: f32) -> (f32, f32) {
    // Projeção da raiz de EMER a cada cinco ciclos, até a célula de destino.
    let pts = [
        (627.94, 120.26),
        (614.12, 128.90),
        (599.47, 138.),
        (584.14, 147.68),
        (567.72, 157.95),
        (550.28, 168.87),
        (531.66, 180.44),
        (511.84, 192.84),
        (490.64, 206.10),
        (468.07, 220.24),
        (443.67, 235.50),
        (417.38, 251.95),
        (415.19, 253.30),
    ];
    let q = q.clamp(0., 56.);
    let i = (q / 5.) as usize;
    let t = (q - i as f32 * 5.) / if i == 11 { 1. } else { 5. };
    let ((x, y), (u, v)) = (pts[i], pts[i + 1]);
    (x + (u - x) * t, y + (v - y) * t)
}
// 800D9440..800D9648. 800D9548 soma a DRAWING_OFFSET_X (80134EC0),
// conservando Y. O valor 1/2/3/2/1 é a amplitude do incremento alternado.
// A curva fechada abaixo já inclui a soma desde o primeiro ciclo. Assim até
// um salto de vários ticks ou um redesenho do mesmo frame tem o mesmo valor.
fn deslocamento_meramon(ciclo: u32) -> i32 {
    match ciclo {
        210.. => 0,
        q if q % 2 == 0 => -1,
        31..=59 | 121..=179 => 1,
        61..=119 => 2,
        _ => 0,
    }
}

pub(crate) fn tremor_meramon(
    mut cam: crate::paisagem::Camera,
    largura_4x: usize,
    ciclo: u32,
) -> crate::paisagem::Camera {
    let dx = deslocamento_meramon(ciclo);
    if dx == 0 {
        return cam;
    }
    // 800B5A28 soma dx à projeção. No PC a origem é subtraída em Camera::tela.
    // Arredondar o deslocamento em pixels de tela, sem perder linhas da altura
    // nem replicar colunas da borda em uma câmera encostada na lateral.
    let limite = (largura_4x as f32 * 0.25 * cam.zoom - crate::tela::W as f32)
        .floor()
        .max(0.);
    let origem = (cam.x * cam.zoom).round();
    let pixels = (dx as f32 * cam.zoom).round();
    cam.x = (origem - pixels).clamp(0., limite) / cam.zoom;
    cam
}

#[cfg(test)]
mod testes_tremor_tunel {
    use super::{deslocamento_meramon, tremor_meramon};
    use crate::{paisagem::Camera, tela::W};

    #[test]
    fn curva_do_slus_e_retorno_a_origem() {
        let mut x = 0;
        for q in 0..210 {
            let passo = match q {
                0..=30 => 1,
                31..=60 => 2,
                61..=120 => 3,
                121..=180 => 2,
                _ => 1,
            };
            x += if q % 2 == 0 { -passo } else { passo };
            assert_eq!(deslocamento_meramon(q), x, "ciclo {q}");
        }
        assert_eq!(x, 0);
        assert_eq!(deslocamento_meramon(210), 0);
        assert_eq!(deslocamento_meramon(u32::MAX), 0);
    }

    #[test]
    fn mesma_camera_para_altura_e_atores_sem_esticar_as_bordas() {
        let largura = 896 * 4;
        let base = Camera {
            x: 270.,
            y: 14.,
            zoom: 3.,
        };
        let centro = base.tela((628., 120.));
        for (q, dx) in [(0, -3.), (31, 3.), (61, 6.), (209, 0.), (210, 0.)] {
            let cam = tremor_meramon(base, largura, q);
            assert_eq!(cam.tela((628., 120.)), (centro.0 + dx, centro.1));
            assert_eq!((cam.y, cam.zoom), (base.y, base.zoom));
        }
        for zoom in [2., 2.65, 3.] {
            let max_x = 896. - W as f32 / zoom;
            for x in [0., max_x] {
                let cam = Camera { x, zoom, ..base };
                for q in [0, 31, 61, 120, 121, 209, 210] {
                    let c = tremor_meramon(cam, largura, q);
                    let primeira = (c.x + 0.5 / zoom) * 4.;
                    let ultima = (c.x + (W as f32 - 0.5) / zoom) * 4.;
                    assert!(primeira >= 0. && ultima < largura as f32);
                    assert_eq!((c.y, c.zoom), (base.y, zoom));
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub enum CenaObra {
    #[default]
    Fora,
    Empurrar(f32),
    Livre,
    Saida(f32),
}
impl CenaObra {
    pub fn em_movimento(self) -> bool {
        matches!(self, Self::Empurrar(_) | Self::Saida(_))
    }
    pub fn pedra(self) -> Option<u32> {
        match self {
            Self::Empurrar(q) if q + 0.001 >= 50. => Some((q + 0.001 - 50.) as u32),
            Self::Livre => Some(122),
            _ => None,
        }
    }
}
// O parceiro se aproxima em 30 ciclos, aguarda 20, desloca a
// pedra em 13 passos e espera outros 20+5 antes de falar.
pub fn animar_obra(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    use CenaObra::*;
    let c = &j.f.campanha;
    let avanca = k.nova(OK | VOLTAR | CLICK);
    match j.pc.obra {
        Fora if avanca && c.local == Some(29) && c.etapa(120) == 1 && c.falas.len() == 6 => {
            j.pc.obra = Empurrar(0.);
        }
        Fora if avanca && c.despedida == Some((32, Some(158))) && c.falas.len() == 1 => {
            j.pc.obra = Saida(0.);
        }
        Empurrar(antes) => {
            let q = antes + dt.max(0.) * 20.;
            for passo in [
                1., 22., 43., 64., 85., 91., 97., 103., 107., 111., 115., 118., 121., 122.,
            ] {
                if antes + 0.001 < 50. + passo && q + 0.001 >= 50. + passo {
                    s.efeito(13);
                }
            }
            if q + 0.001 >= 197. {
                j.pc.obra = Livre;
                crate::original::continuacao(j);
            } else {
                j.pc.obra = Empurrar(q);
            }
        }
        Livre => {
            if avanca && c.falas.is_empty() {
                j.pc.obra = Fora;
            }
            return false;
        }
        Saida(antes) => {
            let q = antes + dt.max(0.) * 20.;
            for n in [6., 18., 31., 43., 56., 68., 81.] {
                if antes + 0.001 < n && q + 0.001 >= n {
                    s.efeito(16);
                }
            }
            if q + 0.001 >= 88. {
                j.pc.obra = Fora;
                s.efeito(12);
                crate::original::continuacao(j);
            } else {
                j.pc.obra = Saida(q);
            }
        }
        _ => return false,
    }
    true
}
pub fn correr_drimogemon(q: f32) -> (f32, f32) {
    let pontos = [
        (132.379, 97.861),
        (200.1, 114.7),
        (279.4, 134.6),
        (373.8, 158.3),
        (416.822, 168.881),
    ];
    let q = q.clamp(0., 88.);
    let i = (q / 25.) as usize;
    let t = (q - 25. * i as f32) / if i == 3 { 13. } else { 25. };
    let ((x, y), (u, v)) = (pontos[i], pontos[i + 1]);
    (x + (u - x) * t, y + (v - y) * t)
}
