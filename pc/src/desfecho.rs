// MGEN99/51, TEND01 e TEND02/51, TWNA02/254.
type Pe = (f32, f32);
#[derive(Deserialize)]
struct Finalista {
    #[serde(flatten)]
    pos: Posicao,
    #[serde(flatten)]
    ficha: Adversario,
    treinador: Pe,
    parceiro: Pe,
}
#[derive(Deserialize)]
struct AtorFinal {
    #[serde(flatten)]
    pos: Posicao,
    #[serde(default)]
    passos: Vec<Pe>,
    pouso: Option<Pe>,
    embarque: Option<Pe>,
}
#[derive(Deserialize)]
struct Desfecho {
    copias: DadosCopias,
    lutas: [Finalista; 2],
    atores: [AtorFinal; 2],
    plateia: [Posicao; 3],
    treinador: Pe,
    parceiro: Pe,
    parceiro_volta: Pe,
    flags_trio: [u16; 3],
    flag_volta: u16,
    carta: usize,
    medalha: u16,
}
fn chefe_final(id: u32) -> Option<&'static Finalista> {
    dados().desfecho.lutas.iter().find(|n| n.pos.id == id)
}

impl Campanha {
    pub fn finalizou(&self) -> bool {
        self.flags.contains(&50)
    }
    pub fn nivel_treinador(&self) -> u8 {
        self.nivel.min(10)
    }
    pub fn medalha_final(&self) -> bool {
        self.flags.contains(&dados().desfecho.medalha)
    }
    fn chegada_final(&mut self) {
        self.visita_final = VisitaFinal::default();
        self.mudar(50, 0);
        self.mudar(43, 0);
    }
    fn elenco_final(&self, a: usize, ns: &mut Vec<Npc>) {
        if a != 225 {
            return;
        }
        ns.clear();
        if self.flags.contains(&256) || self.etapa(50) >= 3 {
            return;
        }
        if self.flags.contains(&50) {
            let n = &dados().desfecho.lutas[1];
            n.pos.inserir(ns, false, Some(n.ficha))
        } else {
            let mut n = dados().desfecho.atores[0].pos;
            n.ang = 0.;
            n.inserir(ns, false, None);
        }
    }
    fn vitoria_final(&mut self, id: u32) -> Option<String> {
        if self.local != Some(225) || self.etapa(50) != 2 || self.flag(256) {
            return None;
        }
        let (apos, msg) = match (id, self.finalizou()) {
            (115, false) => (3, "Machinedramon derrotado."),
            (174, true) => (4, "Digitamamon derrotado."),
            _ => return None,
        };
        // A confirmação do resultado ainda não termina o evento 225/51.
        self.mudar(50, apos);
        Some(msg.into())
    }
    fn creditar_desfecho(&mut self, cena: CenaDesfecho) {
        if self.local != Some(225) {
            return;
        }
        match (cena, self.etapa(50)) {
            (CenaDesfecho::Machinedramon, 3) if self.marcar(50) => {
                // 581942..582018. Restaure os três antes de selecionar TEND01/02.
                for f in dados().desfecho.flags_trio {
                    self.marcar(f);
                }
                self.sortear_copia();
                let nova = self.flag(220) || self.flag(214) || self.prosperidade() >= 50;
                self.embarque = Some((if nova { 237 } else { 236 }, 0));
            }
            (CenaDesfecho::Digitamamon, 4) if self.finalizou() => {
                self.marcar(256);
            }
            _ => {}
        }
    }
    fn aceitar_volta(&mut self) -> bool {
        if !self.finalizou() || !self.marcar(dados().desfecho.flag_volta) {
            return false;
        }
        if self.nivel < 10 {
            self.nivel += 1;
        }
        true
    }
    fn entregar_medalha(&mut self) {
        self.marcar(dados().desfecho.medalha);
    }
    fn entregar_carta(&mut self) {
        self.album.receber(dados().desfecho.carta);
    }
    // Nos testes de pós-jogo que começam após a cena, conclua as três etapas.
    #[cfg(test)]
    fn volta_final(&mut self) -> bool {
        if !self.aceitar_volta() {
            return false;
        }
        self.entregar_medalha();
        self.entregar_carta();
        true
    }
}

fn texto_desfecho(cena: CenaDesfecho, i: u8) -> (u32, &'static str) {
    let falas: &[(u32, &str)] = match cena {
        CenaDesfecho::Machinedramon => &[
            (0, "!"),
            (0, "É ele! Encontrei!"),
            (0, "Você é o chefe!"),
            (116, "Prazer em conhecer você. Sou Analogman."),
            (
                116,
                "Sei tudo sobre você. Só não sabia que era uma criança.",
            ),
            (116, "Não acredito que uma criança atrapalhou meus planos."),
            (116, "Faltava tão pouco para eu dominar o mundo da rede."),
            (
                0,
                "Você já é adulto! Pare com isso. Está machucando todo mundo!",
            ),
            (116, "Não me importo de machucar Digimon."),
            (
                116,
                "Os Digimon deveriam obedecer aos humanos como escravos.",
            ),
            (
                0,
                "Você está errado! Eles têm sentimentos e vontade própria. Somos amigos!",
            ),
            (116, "Vamos lutar e ver quem é melhor. Escravos ou amigos?"),
            (116, "Sua vez, Machinedramon!"),
            (0, "Conseguimos, {parceiro}!"),
            (116, "Não pode ser! Meu servo mais poderoso!"),
            (0, "Viu como você estava errado?"),
            (116, "Ora, ora..."),
            (
                0,
                "Deixe a ilha em paz e peça desculpas. Eles vão perdoar você.",
            ),
            (
                116,
                "Eu nunca devia ter confiado em Digimon. Vou resolver isso sozinho.",
            ),
            (0, "O que você vai fazer?!"),
            (
                116,
                "Vou explodir a ilha e escapar para outro mundo. Que pena, garoto!",
            ),
            (0, "Não!"),
            (116, "Agora acabou para você!"),
            (0, "Desculpem, pessoal. Não posso fazer mais nada."),
            (254, "Vai ficar tudo bem."),
            (0, "Hein?"),
            (
                116,
                "A transferência falhou! Tem algo errado com o programa. O que está acontecendo?!",
            ),
            (0, "Ouço as vozes de todos! Quem está aí?"),
            (117, "Estamos enviando nossa energia para você agora."),
            (30, "Consegue ouvir a gente?"),
            (3, "Chegamos a tempo!"),
            (0, "Pessoal..."),
            (116, "Não! Essa coisa não funciona! Socorro! Aaaah!"),
            (0, "Ele sumiu! O que aconteceu?"),
            (117, "Não sei. Mas..."),
            (0, "Jijimon? Vai explodir! Faça alguma coisa!"),
            (117, "Ele já deve estar chegando."),
            (0, "Airdramon!"),
            (131, "Depressa, subam!"),
            (255, "Analogman desapareceu."),
            (255, "A paz voltou à Ilha Arquivo."),
            (255, "E então..."),
        ],
        CenaDesfecho::Digitamamon => &[
            (0, "!!!"),
            (0, "Um ovo!"),
            (0, "Será que é do Machinedramon?"),
            (0, "Isso pode dar problema!"),
            (255, "Digitamamon entrou para a cidade!"),
        ],
        CenaDesfecho::Despedida => &[
            (117, "Chegou a hora."),
            (0, "Queria ficar, mas minha mãe deve estar preocupada."),
            (
                117,
                "Obrigado, {jogador}. Queria poder retribuir tudo o que você fez.",
            ),
            (30, "Não se esqueça de nós!"),
            (131, "Vamos nos encontrar de novo. Tenho certeza."),
            (0, "Foi muito bom estar com vocês. Obrigado."),
            (117, "Vamos fazer uma cerimônia de despedida."),
            (0, "{parceiro}, nossa aventura foi incrível!"),
            (
                255,
                "Salvar o fim da aventura neste cartão?     [X] Sim     [C] Não",
            ),
        ],
        CenaDesfecho::Volta => &[
            (0, "Voltei!"),
            (
                0,
                "Obrigado pelo convite. Vamos continuar juntos, {parceiro}!",
            ),
            (255, "Seu nível de treinador subiu!"),
            (255, "Parabéns! Você ganhou uma medalha."),
            (255, "Você ganhou a carta de Machinedramon!"),
        ],
    };
    falas[i as usize]
}

pub fn recuar_final(j: &mut crate::jogo::Jogo, perdeu: bool) {
    if j.f.campanha.local != Some(225) || j.f.campanha.etapa(50) != 2 {
        return;
    }
    j.f.campanha.mudar(50, 0);
    j.f.campanha.visita_final = VisitaFinal::default();
    j.pc.origem_desfecho = None;
    j.pc.cena_desfecho = None;
    j.f.campanha.embarque = Some(if perdeu { (204, 2) } else { (222, 1) });
    j.dizer(
        &j.f.jogador.clone(),
        if perdeu {
            "Vamos voltar à cidade para descansar."
        } else {
            "Vamos recuar até a passarela."
        },
    );
}
