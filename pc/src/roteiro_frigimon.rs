// DG.SCN. O evento externo 203/51 leva ao iglu pela chegada 1.
// O indicador de trânsito é distinto da flag 133, gravada em 382534.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaFrigimon {
    Resgate,
    Abrigo,
    Convite,
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoFrigimon {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}

impl Campanha {
    pub(crate) fn fala_frigimon(&self) -> Option<(CenaFrigimon, u8)> {
        self.frigimon
    }
}

fn movimento_frigimon(
    j: &crate::jogo::Jogo,
    cena: CenaFrigimon,
    i: u8,
    entrada: bool,
) -> Option<MovimentoFrigimon> {
    let fim = duracao_frigimon(j, cena, i, entrada);
    (fim > 0.).then_some(MovimentoFrigimon {
        q: 0.,
        fim,
        entrada,
    })
}

pub(crate) fn quadro_frigimon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa || j.f.campanha.local != Some(area) {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_frigimon()?;
    Some(plano_frigimon(j, cena, i, t, p))
}

fn pagina_frigimon(j: &mut crate::jogo::Jogo, cena: CenaFrigimon, i: u8) {
    use CenaFrigimon::*;
    let anterior = j.f.campanha.frigimon.replace((cena, i));
    let tempo = j.pc.tempo_fala;
    let (ator, texto) = match cena {
        Resgate => (0, if i == 0 { "Hein?" } else { "O quê?!" }),
        Abrigo => {
            let f = &dados().inverno.iglu[i as usize];
            // O campo de nome 07 67 foi exportado sem o nome nestes dois textos.
            let texto = match i {
                8 => "{parceiro} não aguenta o frio. Você foi imprudente! A culpa é sua.",
                11 => "E se {parceiro} cair de novo? É melhor voltar logo para casa!",
                _ => f.texto.as_str(),
            };
            (f.ator, texto)
        }
        Convite => {
            let f = &encontro(137, 145).unwrap().falas[i as usize];
            (f.ator, f.texto.as_str())
        }
    };
    let nome = match ator {
        0 => j.f.jogador.as_str(),
        255 => "Cidade Arquivo",
        _ => j.nome(ator),
    }
    .to_owned();
    // No iglu, 6722 seguido de 6707 usa a espécie atual do parceiro.
    let parceiro = if cena == Abrigo && matches!(i, 8 | 11) {
        j.nome(j.f.amigo)
    } else {
        &j.f.parceiro
    };
    let fala = texto.replace("{parceiro}", parceiro);
    j.dizer(&nome, &fala);
    if matches!(
        (anterior, i),
        (Some((Convite, 7)), 8) | (Some((Convite, 8)), 9)
    ) {
        // O gesto #11 de Frigimon continua enquanto falam os dois personagens.
        j.pc.tempo_fala = tempo;
    }
    j.pc.cena_frigimon = movimento_frigimon(j, cena, i, true);
}

fn iniciar_frigimon(j: &mut crate::jogo::Jogo, cena: CenaFrigimon) -> bool {
    use CenaFrigimon::*;
    let c = &j.f.campanha;
    if c.frigimon.is_some() || c.mais_falas() || j.pc.inverno != EventoGelo::Fora {
        return false;
    }
    let i = match cena {
        // O chamador já conferiu o grupo de espécies e a célula de cada mapa.
        Resgate if j.f.doente() && !c.flag(133) && c.etapa(133) == 0 => 0,
        Abrigo if c.local == Some(137) && c.etapa(133) == 1 => {
            // 2065 e 4065 no início de FRZL18/51 limpam lesão e doença,
            // sem alterar PV, PM ou consumir um remédio.
            let _ = j.f.tratar(true);
            0
        }
        Convite if c.local == Some(137) && c.flag(133) && !c.flag(223) => {
            // 382544 compara a espécie atual com os 17 IDs de FRZL07.
            // Não exige comparar gerações nem lembrar a espécie do resgate.
            if c.sensivel(94) {
                11
            } else {
                0
            }
        }
        _ => return false,
    };
    j.pc.origem_frigimon = None;
    j.pc.resposta = None;
    pagina_frigimon(j, cena, i);
    true
}

fn avancar_frigimon(j: &mut crate::jogo::Jogo, cena: CenaFrigimon, i: u8) {
    use CenaFrigimon::*;
    let c = &mut j.f.campanha;
    match (cena, i) {
        (Resgate, 1) => {
            c.mudar(133, 1);
            c.embarque = Some((137, 1));
        }
        (Abrigo, 13) => {
            c.mudar(133, 0);
            c.marcar(133);
            c.embarque = Some((94, 2));
        }
        (Convite, 10) => {
            // 383690 e 383694. 0548 já retirou o ator ao abrir o anúncio.
            c.marcar(223);
        }
        (Convite, 12) => {}
        _ => {
            pagina_frigimon(j, cena, i + 1);
            return;
        }
    }
    c.frigimon = None;
    j.pc.cena_frigimon = None;
    j.pc.origem_frigimon = None;
    j.modo = crate::jogo::Modo::Atlas;
}

pub(crate) fn animar_frigimon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    let Some((cena, i)) = j.f.campanha.fala_frigimon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_frigimon {
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate > m.q {
            sons_frigimon(j, cena, i, m, ate, &mut |slot| s.efeito(slot));
        }
        if ate >= m.fim {
            j.pc.cena_frigimon = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
            } else {
                avancar_frigimon(j, cena, i);
            }
        } else {
            m.q = ate;
            j.pc.cena_frigimon = Some(m);
        }
        // A confirmação no último ciclo não pode pular a próxima fala.
        return true;
    }
    let de = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_frigimon(j, cena, i, de, j.pc.tempo_fala * 20., &mut |slot| {
        s.efeito(slot)
    });
    if k.nova(OK | CLICK | VOLTAR) {
        s.efeito(1);
        j.pc.cena_frigimon = movimento_frigimon(j, cena, i, false);
        if j.pc.cena_frigimon.is_none() {
            avancar_frigimon(j, cena, i);
        }
    }
    true
}
#[cfg(test)]
mod testes_frigimon {
    use super::CenaFrigimon::*;
    use super::*;
    use crate::janela::{Teclas, OK};
    use crate::jogo::{Jogo, Modo};
    use crate::som::Som;
    use std::path::Path;

    fn jogo() -> Jogo {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        j.modo = Modo::Atlas;
        j.f.original = true;
        j.f.jogador = "Diego".into();
        j.f.parceiro = "Foguinho".into();
        j.f.amigo = 5;
        j.f.campanha.parceiro(5);
        j.f.campanha.campo(93, 53, 15);
        j
    }
    fn ok(j: &mut Jogo, s: &mut Som, ciclos: u32) {
        assert!(animar_frigimon(
            j,
            Teclas {
                novas: OK,
                ..Default::default()
            },
            ciclos as f32 / 20.,
            s
        ));
    }
    fn aguardar(j: &mut Jogo, s: &mut Som) {
        if let Some(m) = j.pc.cena_frigimon {
            let anterior = j.f.campanha.fala_frigimon();
            let n = m.fim as u32;
            assert_eq!(n as f32, m.fim);
            ok(j, s, n - 1);
            assert_eq!(j.f.campanha.fala_frigimon(), anterior);
            assert!(j.pc.cena_frigimon.is_some());
            ok(j, s, 1);
            assert!(j.pc.cena_frigimon.is_none());
        }
    }
    fn elenco(j: &Jogo) -> Vec<Npc> {
        let mut ns = Vec::new();
        j.f.campanha.elenco_gelo(137, &mut ns);
        ns
    }
    #[test]
    fn doenca_e_resgate_ate_a_saida_do_iglu() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        // SLUS 8010528C. O bit 40 é doença, não lesão isolada (20).
        j.f.pv = 1;
        j.f.max = 3000;
        j.f.criacao.cansaco = 100;
        j.f.lutar();
        assert!(j.f.ferido() && !j.f.doente());
        assert!(!cena_gelo(&mut j, 93, 53, true));
        assert!(crate::bolsa::mudar(&mut j.f, 68, 1));
        crate::bolsa::usar(&mut j, 68, &mut s).unwrap();
        let saude = (j.f.pv, j.f.pm);
        assert!(j.f.doente());
        assert!(!cena_gelo(&mut j, 93, 81, false));
        j.f.campanha.parceiro(17);
        assert!(!cena_gelo(&mut j, 93, 53, false));
        j.f.campanha.parceiro(5);
        assert!(cena_gelo(&mut j, 93, 53, false));
        assert_eq!(j.pc.cena_frigimon.unwrap().fim, 4.);
        aguardar(&mut j, &mut s);
        assert_eq!(j.f.campanha.fala_frigimon(), Some((Resgate, 0)));
        ok(&mut j, &mut s, 1);
        assert_eq!(j.pc.cena_frigimon.unwrap().fim, 102.);
        aguardar(&mut j, &mut s);
        assert_eq!(j.f.campanha.fala_frigimon(), Some((Resgate, 1)));
        assert!(j.f.doente());
        assert_eq!(j.f.campanha.travessia(), None);
        ok(&mut j, &mut s, 1);
        assert_eq!(j.f.campanha.travessia(), Some((137, 1)));
        assert!(j.f.doente());
        j.f.campanha.campo(137, 0, 15);
        assert_eq!(elenco(&j)[0].id, 145);
        assert!(cena_gelo(&mut j, 137, 0, false));
        assert!(!j.f.doente() && !j.f.ferido());
        assert_eq!((j.f.pv, j.f.pm), saude);
        for i in 0..=13 {
            aguardar(&mut j, &mut s);
            assert_eq!(j.f.campanha.fala_frigimon(), Some((Abrigo, i)));
            assert!(!j.f.campanha.flag(133));
            assert!(!j.fala.contains('{'));
            if matches!(i, 8 | 11) {
                assert!(j.fala.contains("Greymon"));
            }
            assert!(!cena_gelo(&mut j, 137, 0, false));
            ok(&mut j, &mut s, 1);
        }
        assert!(j.f.campanha.flag(133));
        assert_eq!(j.f.campanha.etapa(133), 0);
        assert_eq!(j.f.campanha.travessia(), Some((94, 2)));
        assert_eq!(j.f.campanha.travessia(), None);
        j.f.campanha.campo(93, 53, 15);
        j.f.ingerir(68);
        assert!(j.f.doente() && !cena_gelo(&mut j, 93, 53, false));
    }
    #[test]
    fn convite_por_especie_e_anuncio_antes_dos_pontos() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        j.f.campanha.campo(137, 0, 16);
        j.f.campanha.marcar(133);
        let pontos = j.f.campanha.prosperidade();
        let n = elenco(&j)[0];
        for id in [5, 21, 17] {
            j.f.amigo = id;
            j.f.campanha.parceiro(id);
            assert!(falar_gelo(&mut j, 137, n));
            let paginas = if id == 17 { 0..=10 } else { 11..=12 };
            for i in paginas {
                aguardar(&mut j, &mut s);
                assert_eq!(j.f.campanha.fala_frigimon(), Some((Convite, i)));
                assert_eq!(elenco(&j).is_empty(), i == 10);
                assert_eq!(j.f.campanha.prosperidade(), pontos);
                assert!(!j.f.campanha.flag(223));
                assert!(!falar_gelo(&mut j, 137, n));
                if matches!(i, 8 | 9) {
                    assert!(j.pc.tempo_fala > 0.);
                }
                ok(&mut j, &mut s, 1);
                if i == 9 {
                    assert_eq!(j.pc.cena_frigimon.unwrap().fim, 77.);
                }
            }
            assert_eq!(j.modo, Modo::Atlas);
            assert_eq!(j.f.campanha.fala_frigimon(), None);
            assert_eq!(j.f.campanha.flag(223), id == 17);
        }
        assert!(!falar_gelo(&mut j, 137, n));
        assert_eq!(j.f.campanha.prosperidade(), pontos + 2);
        let c: Campanha =
            serde_json::from_slice(&serde_json::to_vec(&j.f.campanha).unwrap()).unwrap();
        assert!(c.flag(133) && c.flag(223) && c.recrutou(23));
        assert_eq!(c.fala_frigimon(), None);
    }
}
