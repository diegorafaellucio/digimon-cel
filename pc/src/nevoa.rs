// MIST02..05 e MIST07. Os destinos e os saltos para a história seguem
// DG.SCN (ver pc/verificar-pantano.py). A grade da vila fica em STIC02.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Nevoa {
    tentativas: u8, // valor persistente 120, compartilhado pelas duas entradas
    sorteios: [u8; 2],
    #[serde(skip)]
    pergunta: bool,
    #[serde(skip)]
    dissipando: bool,
}

impl Campanha {
    pub fn ver_nevoa(&self) -> bool {
        !self.flags.contains(&147) || self.nevoa.dissipando
    }

    pub fn nevoa_densa(&self) -> bool {
        !self.flags.contains(&114) && !self.flags.contains(&147)
    }

    pub fn barreira_pantano(&self, grade: Option<(f32, f32)>) -> bool {
        // 139/254. A instrução 124 preenche com 128 dois retângulos
        // de dimensões 9×8 e 8×8. A saída norte para MIST01 fica livre.
        !self.flags.contains(&319)
            && grade.is_some_and(|(x, y)| {
                ((32.0..41.0).contains(&x) && (39.0..47.0).contains(&y))
                    || ((35.0..43.0).contains(&x) && (34.0..42.0).contains(&y))
            })
    }

    // O disco sorteia ao atravessar. O PC consulta o destino também para
    // desenhar a saída. Antecipar o sorteio uma vez por porta em cada visita
    // evita alterar a viagem ao mover a câmera ou recarregar o mesmo mapa.
    pub fn rotas_nevoa(&mut self, area: usize) {
        self.nevoa.pergunta = false;
        self.nevoa.dissipando = false;
        if matches!(area, 115 | 121) {
            self.marcar(112);
        }
        if matches!(area, 116..=118 | 121) && self.nevoa_densa() {
            for i in 0..2 {
                self.sortear();
                self.nevoa.sorteios[i] = (self.sorte % 100) as u8;
            }
        }
    }

    pub fn porta_nevoa(&self, area: usize, cel: u8) -> Option<(usize, usize)> {
        // Com o encanto de ShogunGekomon (114) ou após Cherrymon (147),
        // prevalece a rota normal. Sem guia, a comparação é estrita (<).
        let (normal, limite, a, b) = match (area, cel) {
            (116, 51) => ((117, 0), 69, (117, 0), (121, 0)),
            (116, 52) => ((118, 0), 49, (118, 0), (121, 0)),
            (117, 51) => ((116, 1), 49, (116, 1), (121, 2)),
            (117, 53) => ((121, 0), 69, (121, 0), (116, 0)),
            (118, 51) => ((116, 2), 69, (116, 2), (121, 1)),
            (118, 52) => ((119, 0), 69, (118, 0), (116, 0)),
            (121, 51) => ((117, 1), 69, (117, 1), (118, 1)),
            (121, 52) => ((119, 1), 69, (117, 1), (121, 2)),
            _ => return None,
        };
        let decima = normal.0 == 119 && self.nevoa.tentativas >= 9;
        Some(if decima || !self.nevoa_densa() {
            normal
        } else if self.nevoa.sorteios[usize::from(cel != 51)] < limite {
            a
        } else {
            b
        })
    }

    // Chamado na troca de mapa, ainda com a área e o gatilho de origem.
    pub fn cruzou_nevoa(&mut self, area: usize, cel: u8) {
        if !matches!((area, cel), (118 | 121, 52)) || !self.nevoa_densa() {
            return;
        }
        let destino = self.porta_nevoa(area, cel);
        self.nevoa.tentativas = (self.nevoa.tentativas % 10 + 1) % 10;
        if destino.is_some_and(|(para, _)| para == area) {
            // Retornar a outro lado da mesma sala também é uma nova visita.
            self.local = None;
        }
    }

    fn historia_cherrymon(&mut self, primeira: bool) {
        // MIST05 evento 51. O evento 5 volta ao mesmo texto em 0x52c38,
        // depois da pergunta do treinador e sem repetir o feitiço.
        if primeira {
            let conhece = self.flags.contains(&309);
            self.falas.extend([
                (121, "Bem-vindo, jovem.".into()),
                (
                    0,
                    if conhece {
                        "Você é o Cherrymon, certo?"
                    } else {
                        "Quem está aí?"
                    }
                    .into(),
                ),
                (121, "O que você quer de um velho como eu?".into()),
                (
                    0,
                    if conhece {
                        "Primeiro, tire essa névoa."
                    } else {
                        "Não enxergo nada com essa névoa. Pode fazer alguma coisa?"
                    }
                    .into(),
                ),
                (121, "Ah, então é isso. Entendo.".into()),
                (0, "... Você não consegue?".into()),
                (
                    121,
                    "Antes, escute o que tenho a dizer. Por onde começo?".into(),
                ),
                (
                    0,
                    "Se sabe alguma coisa sobre a crise na ilha, por favor, me conte.".into(),
                ),
                (121, "Sei, sei... A crise.".into()),
            ]);
        } else {
            self.falas.push_back((121, "Vou contar o que sei.".into()));
        }
        for fala in [
            "A ilha começou a mudar há oitenta anos, quando a própria terra se transformou.",
            "Foi nessa época que, de repente, surgiram as terras a nordeste da ilha.",
            "Desde então, os Digimon foram embora, pouco a pouco. As espécies se separaram.",
            "Cada espécie passou a falar sua própria língua.",
            "Esqueceram a língua que usavam na cidade...",
            "No fim, a Cidade Arquivo perdeu quase todos os seus habitantes.",
            "E então os Digimon começaram a perder a memória!",
            "A história da ilha, o próprio passado, até os sentidos... Tudo piora a cada dia.",
            "Há uma coisa importante que preciso lhe contar, mas nem eu consigo mais me lembrar.",
            "No fim, porém, tudo vai se encaixar. Alguém está fazendo com que seja assim!",
            "Com o tempo, os Digimon vão achar que essa crise é normal.",
            "Só você e a força que a Cidade Arquivo tem de unir os Digimon podem impedir isso!",
            "Reúna os Digimon na cidade e faça um milagre acontecer. Tenho certeza de que vai conseguir.",
            "Ufa... Me empolguei. Pronto, já disse tudo.",
        ] {
            self.falas.push_back((121, fala.into()));
        }
        if self.marcar(148) {
            self.nevoa.dissipando = true;
            for fala in [
                "Agora, vamos acabar com a névoa.",
                "Criei a névoa da floresta para poder conversar com você. Ah, mais uma coisa...",
                "Outros habitantes da floresta também conhecem o passado.",
                "Vá até o fundo da floresta e tente encontrá-los.",
            ] {
                self.falas.push_back((121, fala.into()));
            }
        }
    }
}

pub fn cena_nevoa(
    j: &mut crate::jogo::Jogo,
    area: usize,
    cel: u8,
    ok: bool,
    perto_cherry: bool,
) -> bool {
    if area != 119 || !j.f.original || j.modo != crate::jogo::Modo::Atlas || j.luta.is_some() {
        return false;
    }
    let c = &mut j.f.campanha;
    if (cel == 51 || ok && perto_cherry) && c.marcar(147) {
        c.historia_cherrymon(true);
        j.pc.resposta = None;
        return crate::original::continuacao(j);
    }
    if ok && perto_cherry {
        c.nevoa.pergunta = true;
        j.pc.resposta = None;
        j.escolha = 0;
        j.dizer("Cherrymon", "Veio ouvir este velho falar mais uma vez?");
        return true;
    }
    false
}

pub fn avancar_nevoa(j: &mut crate::jogo::Jogo, k: crate::janela::Teclas) -> bool {
    use crate::janela::{BAIXO, CIMA, CLICK, COMPARAR, DIR, ESQ, OK, VOLTAR};
    let c = &mut j.f.campanha;
    if c.nevoa.dissipando && c.falas.len() <= 3 && k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        c.nevoa.dissipando = false;
    }
    if !c.nevoa.pergunta {
        return false;
    }
    if k.nova(CIMA | BAIXO | ESQ | DIR) {
        j.escolha = (j.escolha + if k.nova(CIMA | ESQ) { 2 } else { 1 }) % 3;
        return true;
    }
    if k.nova(CLICK) {
        let (x, y) = k.mouse;
        if !(760..1169).contains(&x) || !(309..471).contains(&y) {
            return true;
        }
        j.escolha = ((y - 309) / 54) as usize;
    } else if !k.nova(OK | VOLTAR | COMPARAR) {
        return true;
    }
    let opcao = if k.nova(VOLTAR | COMPARAR) {
        2
    } else {
        j.escolha
    };
    c.nevoa.pergunta = false;
    j.escolha = 0;
    match opcao {
        0 => {
            c.historia_cherrymon(false);
            crate::original::continuacao(j);
        }
        // O evento 5 fornece o índice 5 ao treino normal e ao caça-níqueis.
        // A rotina compartilhada cobra uma hora e aplica o custo de cansaço.
        1 => crate::original::treinar(j, 5),
        _ => j.dizer("Cherrymon", "Ha, ha, ha!"),
    }
    true
}

pub fn painel_nevoa(t: &mut crate::tela::Tela, j: &crate::jogo::Jogo) {
    if !j.f.campanha.nevoa.pergunta {
        return;
    }
    use crate::tela::*;
    t.painel(742, 249, 445, 238);
    t.texto(772, 283, "Ensinamentos da floresta", 24, MINT);
    let parceiro = format!("Treinar {}", j.f.parceiro);
    for (i, nome) in ["A história da ilha", parceiro.as_str(), "Agora não"]
        .iter()
        .enumerate()
    {
        let y = 309 + 54 * i as i32;
        let ativa = j.escolha == i;
        t.caixa(760, y, 409, 48, 10, if ativa { SUN } else { NAVY }, 256);
        t.texto(782, y + 24, nome, 21, if ativa { INK } else { WHITE });
        if ativa {
            t.centro(1137, y + 24, "X", 18, INK);
        }
    }
}

#[cfg(test)]
mod testes_da_nevoa {
    use super::Campanha;
    use crate::janela::{Teclas, BAIXO, OK, VOLTAR};
    use crate::jogo::{Jogo, Modo};

    fn recursos() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos")
    }

    #[test]
    fn portoes_do_pantano_so_abrem_com_319() {
        let mut c = Campanha::default();
        for (x, y, bloqueado) in [
            (31.99, 39., false),
            (32., 39., true),
            (40.99, 46.99, true),
            (41., 45., false),
            (40., 47., false),
            (34.99, 34., false),
            (35., 34., true),
            (42.99, 41.99, true),
            (43., 41., false),
            (42., 42., false),
            (51., 36., false),
        ] {
            assert_eq!(c.barreira_pantano(Some((x, y))), bloqueado);
        }
        c.marcar(309);
        assert!(c.barreira_pantano(Some((38., 40.))));
        c.marcar(319);
        assert!(!c.barreira_pantano(Some((38., 40.))));
    }

    #[test]
    fn oito_saidas_com_e_sem_guia() {
        let ilha = crate::ilha::Ilha::nova(&recursos());
        let mut c = Campanha::default();
        c.sorte = 5327;
        c.rotas_nevoa(139);
        assert_eq!(c.sorte, 5327);
        assert!(c.nevoa_densa() && c.ver_nevoa());
        assert_eq!(c.porta_nevoa(117, 52), None);
        for (area, k, guia, a, b, chance) in [
            (116, 51, (117, 0), (117, 0), (121, 0), 69),
            (116, 52, (118, 0), (118, 0), (121, 0), 49),
            (117, 51, (116, 1), (116, 1), (121, 2), 49),
            (117, 53, (121, 0), (121, 0), (116, 0), 69),
            (118, 51, (116, 2), (116, 2), (121, 1), 69),
            (118, 52, (119, 0), (118, 0), (116, 0), 69),
            (121, 51, (117, 1), (117, 1), (118, 1), 69),
            (121, 52, (119, 1), (117, 1), (121, 2), 69),
        ] {
            c.entrar(area);
            for (n, i) in [guia, a, b] {
                assert!(ilha.area(n).unwrap().spawn(i).is_some(), "{n}/{i}");
            }
            for valor in 0..100 {
                c.nevoa.sorteios = [valor; 2];
                assert_eq!(
                    c.porta_nevoa(area, k),
                    Some(if valor < chance { a } else { b })
                );
            }
            for flag in [114, 147] {
                let mut guiada = c.clone();
                guiada.marcar(flag);
                assert!(!guiada.nevoa_densa());
                assert_eq!(guiada.ver_nevoa(), flag == 114);
                assert_eq!(guiada.porta_nevoa(area, k), Some(guia));
                guiada.cruzou_nevoa(area, k);
                assert_eq!(guiada.nevoa.tentativas, 0);
            }
        }
        assert!(c.flags.contains(&112));
    }

    #[test]
    fn decima_tentativa_persiste_entre_as_duas_passagens() {
        let mut c: Campanha = serde_json::from_str(r#"{"sorte":22461}"#).unwrap();
        for vez in 0..10 {
            let a = if vez % 2 == 0 { 118 } else { 121 };
            c.entrar(a);
            let sorte = c.sorte;
            let d = c.porta_nevoa(a, 52).unwrap();
            for _ in 0..30 {
                c.entrar(a);
                assert_eq!(c.porta_nevoa(a, 52), Some(d));
            }
            assert_eq!(c.sorte, sorte);
            assert_eq!(c.nevoa.tentativas, vez);
            c = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
            assert_eq!(c.porta_nevoa(a, 52), Some(d));
            if vez == 9 {
                assert_eq!(d, (119, 1));
            } else {
                assert_ne!(d.0, 119);
            }
            c.cruzou_nevoa(a, 52);
            if d.0 == a {
                assert!(c.local.is_none());
            }
        }
        assert_eq!(c.nevoa.tentativas, 0);
        c.entrar(118);
        c.nevoa.sorteios = [0, 0];
        assert_eq!(c.porta_nevoa(118, 52), Some((118, 0)));
        c.cruzou_nevoa(118, 52);
        assert!(c.local.is_none());
    }

    #[test]
    fn chegada_repeticao_e_treino_com_cherrymon() {
        let mut j = Jogo::novo(&recursos(), Default::default());
        let tecla = |b| Teclas {
            novas: b,
            pressionadas: b,
            ..Default::default()
        };
        j.f.original = true;
        j.f.jogador = "Diego".into();
        j.f.amigo = 3;
        j.f.campanha.entrar(119);
        j.modo = Modo::Atlas;
        assert!(!super::cena_nevoa(&mut j, 119, 0, false, false));
        assert!(super::cena_nevoa(&mut j, 119, 51, false, false));
        assert!(j.f.campanha.flags.contains(&147));
        assert!(j.f.campanha.flags.contains(&148));
        assert_eq!(j.f.campanha.falas.front().unwrap().1, "Quem está aí?");
        while j.f.campanha.mais_falas() {
            assert!(!super::avancar_nevoa(&mut j, tecla(OK)));
            assert!(crate::original::continuacao(&mut j));
        }
        assert!(!j.f.campanha.ver_nevoa());
        j.modo = Modo::Atlas;
        assert!(!super::cena_nevoa(&mut j, 119, 51, false, false));
        assert!(super::cena_nevoa(&mut j, 119, 51, true, true));
        assert!(super::avancar_nevoa(&mut j, tecla(OK)));
        assert!(j.f.campanha.falas.front().unwrap().1.contains("oitenta"));
        assert_eq!(j.f.campanha.falas.len(), 14);
        j.f.campanha.falas.clear();
        j.modo = Modo::Atlas;
        assert!(super::cena_nevoa(&mut j, 119, 0, true, true));
        assert!(super::avancar_nevoa(&mut j, tecla(VOLTAR)));
        assert!(!j.f.campanha.nevoa.pergunta);
        j.modo = Modo::Atlas;
        assert!(super::cena_nevoa(&mut j, 119, 0, true, true));
        assert!(super::avancar_nevoa(&mut j, tecla(BAIXO)));
        assert!(super::avancar_nevoa(&mut j, tecla(OK)));
        assert_eq!(j.pc.posto, 5);
        assert_eq!(j.modo, Modo::Menu);
        let mut c = Campanha::default();
        c.marcar(309);
        c.historia_cherrymon(true);
        assert!(c.falas[1].1.contains("Cherrymon"));
    }
}
