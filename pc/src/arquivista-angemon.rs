impl Campanha {
    // MAPHEAD.SCN 10924..10968. O arquivo ilha/npcs.json já traz Jijimon.
    // ROOM10.MAP, índices 1 e 2. A inversão dos eixos segue exportar-campanha.py.
    fn elenco_arquivista(&self, ns: &mut Vec<Npc>) {
        ns.retain(|n| !matches!(n.id, 142 | 30));
        if self.flags.contains(&220) {
            ns.push(Npc {
                id: 142,
                p: (299.918, 169.316),
                ang: -0.72628,
                combate: false,
                pv: 500,
                bits: 100,
            });
        }
        ns.push(Npc {
            id: 30,
            p: (137.360, 276.737),
            ang: 2.32246,
            combate: false,
            pv: 500,
            bits: 100,
        });
    }

    fn atender_arquivista(&mut self, id: u32) -> bool {
        if self.local != Some(205) || self.mais_falas() {
            return false;
        }
        if id == 30 {
            // DG.SCN 165/7, 500466. Tokomon da casa reformada não oferece o kit.
            let texto = if !self.flags.contains(&224) && self.flags.contains(&175) {
                "Parece que Yuramon juntou mais alguns rumores."
            } else if self.flags.contains(&124) && self.flags.contains(&103) {
                "Ouvi dizer que Yuramon está sabendo de novidades."
            } else if self.prosperidade() >= 6 {
                "A cidade está crescendo e mudando desde que viemos para cá."
            } else {
                "{jogador}, seu jeito de se aventurar é bem diferente!"
            };
            self.falas.push_back((30, texto.into()));
            return true;
        }
        if id != 142 || !self.flags.contains(&220) {
            return false;
        }
        // DG.SCN 165/6 em 499670 chama 211/8 em 720910. A flag 81 é
        // gravada antes da primeira fala, mesmo com a cidade completa.
        if self.marcar(81) {
            self.falas.extend(
                [
                    "Que bom que voltou, {jogador}!",
                    "Sou o arquivista de Jijimon.",
                    "Registro as informações de Jijimon e as repasso a você.",
                    "Se ficar sem saber o que fazer, fale comigo. Eu vou indicar o caminho.",
                ]
                .map(|texto| (142, texto.into())),
            );
        } else if self.prosperidade() == 100 {
            self.falas.push_back((
                142,
                "Todos os Digimon se reuniram na cidade. Muito obrigado!".into(),
            ));
        } else {
            self.dicas_arquivista();
        }
        true
    }

    fn dicas_arquivista(&mut self) {
        // DG.SCN 211/8, 721416..729982. PStat 41 percorre as 42 condições
        // por ordem. PStat 40 limita a três pistas, não a três caixas de
        // texto. Ambos voltam a zero no encerramento em 729974.
        enum Regra {
            Falta(u16),
            FaltaUm(u16, u16),
            Visitas(u8),
            AposFinal,
        }
        use Regra::*;
        const DICAS: [(Regra, &str); 42] = [
            (Falta(246), "Há Digimon vegetais na floresta. Quanto mais perto você chega, mais difícil fica enxergá-los."),
            (Falta(232), "Os Digimon insetos gostam de vegetação, como a que cresce nos arredores da cidade."),
            (Falta(236), "Na Selva Tropical, há uma floresta que parece um labirinto. Um Digimon forte a protege."),
            (Falta(249), "Um velho morador do rio está esperando por alguém."),
            (Falta(204), "Há um Digimon que adora as margens de águas quentes."),
            (Falta(237), "Os cemitérios têm fantasmas. E os fantasmas adoram conversar com você."),
            (Falta(225), "O canteiro da cidade esconde um segredo. Pergunte a uma planta sobre outra planta."),
            (Falta(208), "A Região dos Dinossauros Antigos é perigosa, mas vale a pena dar uma olhada."),
            (Falta(209), "Há lava dentro do Monte Panorama. Alguns Digimon adoram o calor."),
            (Falta(223), "Não se deve levar um Digimon que adora calor a um lugar frio, mas..."),
            (Falta(222), "Muitos Digimon da Terra Gelada aceitariam vir com você. Procure a oeste."),
            (Falta(221), "Um Digimon pássaro vive no alto do Grande Cânion."),
            (Falta(235), "O Grande Cânion é um labirinto. Depois que você entra, é difícil sair."),
            (Falta(218), "Na Savana Gear, há um Digimon que adora eletricidade."),
            (Falta(250), "No Bosque da Névoa, pode aparecer um Digimon que acorda bem cedo."),
            (Falta(247), "Há uma loja no Grande Cânion que pertence a um Digimon."),
            (Falta(233), "Você pode encontrar um Digimon capaz de cruzar o Monte Panorama com uma só batida de asas."),
            (FaltaUm(231, 245), "A Savana Gear é boa para os Digimon que não voam alto. Procure por lá."),
            (Falta(205), "Alguns Digimon já devem ter ouvido falar de você. Talvez queiram desafiar você."),
            (Falta(257), "Na Terra Gelada, há Digimon que vivem em cavernas e convidam os outros para entrar."),
            (Falta(238), "Convide os Digimon trabalhadores para a cidade depois que terminarem o serviço."),
            (Falta(217), "O Bosque da Névoa é ótimo para se esconder. Também cabe a você guiar os Digimon escondidos."),
            (Falta(258), "Quando começarem a correr rumores sobre você, volte à cidade."),
            (Falta(224), "Uma sombra enorme aparece na costa da Terra Gelada. Será um Digimon?"),
            (Falta(252), "Ajude os Digimon que gostam de colecionar coisas. Procure na Terra Gelada."),
            (Falta(213), "No topo do Monte Panorama, um Digimon vai desafiar você se o encontrar."),
            (Falta(211), "Alguns Digimon vivem em lugares úmidos, como os esgotos. Ajude a resolver os problemas deles."),
            (Falta(210), "Alguns Digimon insetos vivem do outro lado do Lago Olho de Dragão. Experimente pescar lá."),
            (Falta(241), "Quando um Digimon androide quebra, ele consegue se consertar bem rápido."),
            (Falta(142), "Se você temer o perigo, vai perder de vista o seu objetivo."),
            (Falta(198), "Preste atenção a tudo que ouvir na cidade sobre quem precisa de ajuda."),
            (Falta(150), "Um sujeito mal-encarado acabou de se mudar para um lugar bem povoado. Talvez seja..."),
            (Falta(135), "Dizem que há uma tabuleta antiga enterrada. Alguém precisa desenterrá-la."),
            (Falta(255), "Um Digimon raro aparece na selva e desafia os outros para lutar."),
            (Falta(242), "Talvez existam Digimon que moram nas árvores. Quem sabe?"),
            (Falta(227), "Na cidade de ferro a oeste, um Digimon raro pode aparecer e desafiar os outros."),
            (Falta(228), "Existe um Digimon alienígena. Talvez vocês se encontrem um dia."),
            (Visitas(0), "Um Digimon que parece uma fera mítica mora em uma casa que perdeu os donos."),
            (Visitas(1), "Continue procurando Nanimon até descobrir o verdadeiro tesouro."),
            (Falta(129), "Myotismon desapareceu. Siga as pistas na mansão dele."),
            (Falta(50), "Ainda há Digimon desconhecidos, mas termine primeiro sua missão principal."),
            (AposFinal, "O último Digimon nascerá no último lugar aonde você for. Entendeu?"),
        ];
        // PStat 21 usa o mesmo contador de visitas reconstruído em nanimon.rs.
        let visitas = dados()
            .nanimon
            .iter()
            .filter(|n| self.flags.contains(&n.flag))
            .count();
        self.falas
            .push_back((142, "Vou contar o que sei. Vamos ver...".into()));
        let mut total = 0;
        for (regra, texto) in DICAS {
            let mostrar = match regra {
                Falta(f) => !self.flags.contains(&f),
                FaltaUm(a, b) => !self.flags.contains(&a) || !self.flags.contains(&b),
                Visitas(n) => visitas == n as usize,
                AposFinal => !self.flags.contains(&256) && self.flags.contains(&50),
            };
            if !mostrar {
                continue;
            }
            self.falas.push_back((142, texto.into()));
            if matches!(regra, Falta(142)) {
                // 727290 e 727398 formam uma só dica.
                self.falas.push_back((
                    142,
                    "Tenha coragem de tentar escalar um penhasco perigoso pelo menos uma vez."
                        .into(),
                ));
            }
            total += 1;
            if total == 3 || matches!(regra, AposFinal) {
                break;
            }
            let transicao = if total == 1 {
                "E depois..."
            } else {
                "E também..."
            };
            self.falas.push_back((142, transicao.into()));
        }
    }
}

#[cfg(test)]
mod testes_arquivista {
    use super::*;
    use crate::jogo::Jogo;

    #[test]
    fn elenco_antes_e_depois_do_anuncio() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let elenco = crate::elenco::Elenco::novo(&dir);
        for hora in [10, 22] {
            let mut ns = elenco.em(205, hora);
            let mut c = Campanha::default();
            c.marcar(214); // a casa pode ter sido reformada por outro motivo
            c.povoar_hora(205, hora, &mut ns);
            assert!(ns.iter().any(|n| n.id == 117));
            assert!(ns.iter().any(|n| n.id == 30));
            assert!(!ns.iter().any(|n| n.id == 142));
            assert!(!c.atender_arquivista(142));
            c.marcar(220);
            for _ in 0..2 {
                c.povoar_hora(205, hora, &mut ns);
                for id in [117, 142, 30] {
                    assert_eq!(ns.iter().filter(|n| n.id == id && !n.combate).count(), 1);
                }
            }
            assert!(!c.atender_arquivista(117));
            assert!(c.atender_arquivista(30));
            assert_eq!(c.proxima_fala().unwrap().0, 30);
            assert!(!c.flags.contains(&81));
            assert!(!c.flags.contains(&56));
        }
    }

    #[test]
    fn quatro_falas_uma_vez_e_tres_dicas_por_consulta() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.f.jogador = "Diego".into();
        j.f.campanha.entrar(205);
        j.f.campanha.marcar(220);
        let mut ns = Vec::new();
        j.f.campanha.elenco_arquivista(&mut ns);
        let n = *ns.iter().find(|n| n.id == 142).unwrap();
        assert!(falar_gelo(&mut j, 205, n));
        assert!(j.f.campanha.flags.contains(&81));
        for (i, palavra) in ["Diego", "arquivista", "informações", "caminho"]
            .iter()
            .enumerate()
        {
            if i != 0 {
                assert!(crate::original::continuacao(&mut j));
            }
            assert!(j.fala.contains(*palavra));
        }
        assert!(!j.f.campanha.mais_falas());
        let mut c: Campanha =
            serde_json::from_slice(&serde_json::to_vec(&j.f.campanha).unwrap()).unwrap();
        c.marcar(246);
        for _ in 0..2 {
            assert!(c.atender_arquivista(142));
            for trecho in [
                "Vamos ver",
                "insetos",
                "depois",
                "labirinto",
                "também",
                "rio",
            ] {
                let (id, fala) = c.proxima_fala().unwrap();
                assert_eq!(id, 142);
                assert!(fala.contains(trecho));
            }
            assert!(!c.mais_falas());
        }
        c.entrar(218);
        assert!(!c.atender_arquivista(142));
        assert!(!c.atender_arquivista(30));
    }
}
