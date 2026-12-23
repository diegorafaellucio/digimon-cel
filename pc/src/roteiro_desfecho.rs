// Eventos de MGEN99/51, TEND01/02 e TWNA02/254. Cada índice corresponde
// a uma caixa de DG.SCN. Despedida 8 é o cartão, 9 e Volta 5 são os STR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenaDesfecho {
    Machinedramon,
    Digitamamon,
    Despedida,
    Volta,
}

#[derive(Clone, Copy, Debug)]
pub struct MovimentoDesfecho {
    pub(crate) q: f32,
    pub(crate) fim: f32,
    pub(crate) entrada: bool,
}

#[derive(Clone, Default)]
struct VisitaFinal {
    fala: Option<(CenaDesfecho, u8)>,
    duelo: bool,
}
impl Campanha {
    pub(crate) fn fala_desfecho(&self) -> Option<(CenaDesfecho, u8)> {
        self.visita_final.fala
    }
}

fn movimento_desfecho(
    j: &crate::jogo::Jogo,
    cena: CenaDesfecho,
    i: u8,
    entrada: bool,
) -> Option<MovimentoDesfecho> {
    let fim = duracao_desfecho(j, cena, i, entrada);
    (fim > 0.).then_some(MovimentoDesfecho {
        q: 0.,
        fim,
        entrada,
    })
}

pub(crate) fn quadro_desfecho(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original
        || j.modo != crate::jogo::Modo::Conversa
        || j.f.campanha.local != Some(area)
        || filme_desfecho(j)
    {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_desfecho()?;
    Some(plano_desfecho(j, cena, i, t, p))
}

fn pagina_desfecho(j: &mut crate::jogo::Jogo, cena: CenaDesfecho, i: u8) {
    j.f.campanha.visita_final.fala = Some((cena, i));
    if filme_desfecho(j) {
        j.pc.cena_desfecho = None;
        j.dizer("", "");
        j.pc.filme = Some(Filme::novo(
            &j.pasta_filmes,
            cena == CenaDesfecho::Despedida,
        ));
        return;
    }
    let (id, msg) = texto_desfecho(cena, i);
    let autor = match id {
        0 => &j.f.jogador,
        116 => "Analogman",
        254 => "???",
        255 if cena == CenaDesfecho::Despedida => "Cartão",
        255 => "Ilha Arquivo",
        _ => j.nome(id),
    }
    .to_owned();
    let texto = msg
        .replace("{jogador}", &j.f.jogador)
        .replace("{parceiro}", &j.f.parceiro);
    j.dizer(&autor, &texto);
    j.pc.cena_desfecho = movimento_desfecho(j, cena, i, true);
}

pub(crate) fn cena_final(j: &mut crate::jogo::Jogo, a: usize, cel: u8, acao: bool) -> bool {
    use CenaDesfecho::*;
    let c = &mut j.f.campanha;
    if c.local != Some(a) || c.mais_falas() || c.visita_final.fala.is_some() || c.visita_final.duelo
    {
        return false;
    }
    let (cena, i) = match a {
        204 if c.finalizou() && !c.flag(dados().desfecho.flag_volta) => (Volta, 5),
        236 | 237 if c.finalizou() && c.etapa(43) == 0 => {
            c.mudar(43, 1);
            j.pc.gravou_final = false;
            (Despedida, 0)
        }
        // Além da faixa 51, conservar X se uma ficha mais antiga já
        // estiver junto ao ator do outro lado da faixa.
        225 if !c.flag(256) && c.etapa(50) == 0 && (cel == 51 || acao) => {
            c.mudar(50, 1);
            (
                if c.finalizou() {
                    Digitamamon
                } else {
                    Machinedramon
                },
                0,
            )
        }
        _ => return false,
    };
    j.pc.origem_desfecho = None;
    j.pc.resposta = None;
    pagina_desfecho(j, cena, i);
    true
}

fn encerrar_desfecho(j: &mut crate::jogo::Jogo) {
    j.pc.cena_desfecho = None;
    j.pc.origem_desfecho = None;
    j.f.campanha.visita_final = VisitaFinal::default();
    j.modo = crate::jogo::Modo::Atlas;
}

fn combate_desfecho(j: &mut crate::jogo::Jogo, id: u32) {
    let n = chefe_final(id).unwrap();
    let mut atores = Vec::new();
    n.pos.inserir(&mut atores, false, Some(n.ficha));
    let c = &mut j.f.campanha;
    c.visita_final.fala = None;
    c.visita_final.duelo = true;
    c.mudar(50, 2);
    j.pc.cena_desfecho = None;
    j.modo = crate::jogo::Modo::Atlas;
    j.desafiar(atores[0], 225);
}

pub(crate) fn retorno_desfecho(j: &mut crate::jogo::Jogo) {
    let c = &mut j.f.campanha;
    if c.local != Some(225) || !std::mem::take(&mut c.visita_final.duelo) {
        return;
    }
    match c.etapa(50) {
        3 => pagina_desfecho(j, CenaDesfecho::Machinedramon, 13),
        4 => pagina_desfecho(j, CenaDesfecho::Digitamamon, 4),
        _ => {
            c.mudar(50, 0);
            j.pc.origem_desfecho = None;
        }
    }
}

// No retorno, TWNA02/254 deve encontrar 50 e não 43. Não grave a festa,
// que não tem saída física. A mesma posição é usada pela ficha em memória.
fn copia_desfecho(j: &crate::jogo::Jogo) -> crate::jogo::Ficha {
    let mut copia = j.f.clone();
    copia.exploracao = Some((204, (421.053, 455.495)));
    copia.campanha.visita_final = VisitaFinal::default();
    copia.campanha.mudar(43, 0);
    copia.campanha.mudar(50, 0);
    copia
}

fn titulo_desfecho(j: &mut crate::jogo::Jogo) {
    let temporario = (!j.pc.gravou_final).then(|| Box::new(copia_desfecho(j)));
    // SLUS 800EEBC8..EBD4. A sequência EDR devolve o controle ao título.
    j.explorando = None;
    j.f = Default::default();
    crate::original::Fluxo::iniciar(j);
    j.pc.final_temporario = temporario;
    j.pc.tela = crate::original::Pagina::Principal;
    j.escolha = 1;
    j.dura = 0.;
}

fn proxima_desfecho(j: &mut crate::jogo::Jogo, cena: CenaDesfecho, i: u8) {
    use CenaDesfecho::*;
    match (cena, i) {
        (Machinedramon, 12) => combate_desfecho(j, 115),
        (Digitamamon, 3) => combate_desfecho(j, 174),
        (Machinedramon, 41) | (Digitamamon, 4) => {
            j.f.campanha.creditar_desfecho(cena);
            encerrar_desfecho(j);
        }
        (Despedida, 6) => pagina_desfecho(j, cena, if j.pc.salva() { 8 } else { 7 }),
        (Despedida, 8) => pagina_desfecho(j, cena, 7),
        (Despedida, 7) => pagina_desfecho(j, cena, 9),
        (Despedida, 9) => titulo_desfecho(j),
        (Volta, 5) => pagina_desfecho(j, cena, 0),
        (Volta, 1) => {
            // TWNA02/254, 471464. Primeiro o reencontro, só então 43
            // e o aumento de nível se não atingiu 10.
            let c = &mut j.f.campanha;
            let subiu = c.nivel < 10;
            if !c.aceitar_volta() {
                encerrar_desfecho(j);
                return;
            }
            if subiu {
                pagina_desfecho(j, cena, 2);
            } else {
                c.entregar_medalha();
                pagina_desfecho(j, cena, 3);
            }
        }
        (Volta, 2) => {
            j.f.campanha.entregar_medalha();
            pagina_desfecho(j, cena, 3);
        }
        (Volta, 3) => {
            j.f.campanha.entregar_carta();
            pagina_desfecho(j, cena, 4);
        }
        (Volta, 4) => encerrar_desfecho(j),
        _ => pagina_desfecho(j, cena, i + 1),
    }
}

pub(crate) fn animar_desfecho(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    let Some((c, i)) = j.f.campanha.fala_desfecho() else {
        return false;
    };
    let dt = dt.max(0.);
    if filme_desfecho(j) {
        let pulou = k.nova(OK | COMPARAR | CLICK | VOLTAR);
        if pulou
            || !j
                .pc
                .filme
                .as_mut()
                .is_some_and(|f| f.avancar(dt, s, &mut j.pc.tempo_fala))
        {
            j.pc.filme = None;
            s.musica(4);
            proxima_desfecho(j, c, i);
        }
        return true;
    }
    if let Some(mut m) = j.pc.cena_desfecho {
        let ate = (m.q + dt * 20.).min(m.fim);
        if ate > m.q {
            sons_desfecho(j, c, i, m, ate, &mut |slot| s.efeito(slot));
        }
        if ate < m.fim {
            m.q = ate;
            j.pc.cena_desfecho = Some(m);
        } else {
            j.pc.cena_desfecho = None;
            if m.entrada {
                j.pc.tempo_fala = 0.;
            } else {
                proxima_desfecho(j, c, i);
            }
        }
        return true;
    }
    let de = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt;
    sons_fala_desfecho(j, c, i, de, j.pc.tempo_fala * 20., &mut |slot| {
        s.efeito(slot)
    });
    let salvar = (c, i) == (CenaDesfecho::Despedida, 8);
    if k.nova(OK | CLICK | VOLTAR) || (salvar && k.nova(COMPARAR)) {
        // Nunca gravar por cancelamento, inclusive se houver duas teclas
        // no mesmo quadro ou se a escolha de cartão foi recusada.
        if salvar && j.pc.salva() && k.nova(OK | CLICK) && !k.nova(COMPARAR | VOLTAR) {
            if copia_desfecho(j).salvar(&j.arquivo).is_err() {
                j.dizer(
                    "Cartão",
                    "Não foi possível salvar.    [X] Tentar novamente    [C] Continuar sem salvar",
                );
                return true;
            }
            j.pc.gravou_final = true;
            j.salvo = true;
        }
        s.efeito(1);
        j.pc.cena_desfecho = movimento_desfecho(j, c, i, false);
        if j.pc.cena_desfecho.is_none() {
            proxima_desfecho(j, c, i);
        }
    }
    true
}

#[cfg(test)]
mod testes_desfecho {
    use super::CenaDesfecho::*;
    use super::*;
    use crate::{
        janela::{Teclas, COMPARAR, OK},
        jogo::{Jogo, Modo},
        original::Pagina,
        som::Som,
    };

    fn jogo() -> Jogo {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        crate::original::Fluxo::iniciar(&mut j);
        j.pc.tela = Pagina::Fora;
        j.modo = Modo::Atlas;
        j.f.original = true;
        j.f.amigo = 9;
        j.preparar(true);
        j.f.pv = 37;
        j.f.pm = 13;
        j.pasta_filmes = dir.join("sem-filmes");
        j
    }
    fn tecla(b: u32) -> Teclas {
        Teclas {
            novas: b,
            pressionadas: b,
            ..Default::default()
        }
    }
    fn esperar(j: &mut Jogo, s: &mut Som) {
        for _ in 0..4 {
            if let Some(m) = j.pc.cena_desfecho {
                assert!(animar_desfecho(j, tecla(OK), m.fim / 20. + 0.001, s));
            } else {
                return;
            }
        }
        assert!(j.pc.cena_desfecho.is_none());
    }
    fn avancar(j: &mut Jogo, s: &mut Som, c: CenaDesfecho, i: u8) {
        esperar(j, s);
        assert_eq!(j.f.campanha.fala_desfecho(), Some((c, i)));
        assert!(animar_desfecho(j, tecla(OK), 0.05, s));
        esperar(j, s);
    }
    #[test]
    fn mgen99_credita_depois_da_historia_e_do_anuncio_sem_repetir() {
        let mut j = jogo();
        let mut s = Som::silencioso();
        for (c, id, fim, delta) in [(Machinedramon, 115, 12, 7), (Digitamamon, 174, 3, 3)] {
            j.f.campanha.campo(225, 0, 1);
            let anteriores = j.f.campanha.prosperidade();
            assert!(!cena_final(&mut j, 225, 0, false));
            assert!(cena_final(&mut j, 225, 51, false));
            j.pc.origem_desfecho = Some(((378., 254.), (352., 262.)));
            for i in 0..=fim {
                avancar(&mut j, &mut s, c, i);
            }
            assert_eq!(j.luta.take().unwrap().ativo().id, id);
            assert!(j.f.campanha.vitoria(225, id).is_some());
            assert!(j.f.campanha.vitoria(225, id).is_none());
            retorno_desfecho(&mut j);
            for i in fim + 1..=if id == 115 { 41 } else { 4 } {
                assert_eq!(j.f.campanha.prosperidade(), anteriores);
                assert!(j.f.campanha.travessia().is_none());
                avancar(&mut j, &mut s, c, i);
            }
            assert_eq!(j.f.campanha.prosperidade(), anteriores + delta);
            assert!(j.f.campanha.fala_desfecho().is_none());
            assert!(!cena_final(&mut j, 225, 51, true));
            if id == 115 {
                assert_eq!(j.f.campanha.travessia(), Some((236, 0)));
                j.f.campanha.campo(204, 0, 1);
            } else {
                assert!(j.f.campanha.flag(256));
            }
        }
        assert_eq!(j.f.campanha.prosperidade(), 10);
    }

    #[test]
    fn recusar_cartao_mantem_ficha_no_titulo_e_preserva_pv_e_pm_ate_voltar() {
        for nivel in [0, 10] {
            let mut j = jogo();
            let mut s = Som::silencioso();
            j.f.campanha.marcar(50);
            j.f.campanha.nivel = nivel;
            j.f.campanha.campo(236, 0, 1);
            assert!(cena_final(&mut j, 236, 0, false));
            for i in 0..=6 {
                avancar(&mut j, &mut s, Despedida, i);
            }
            assert_eq!(j.f.campanha.fala_desfecho(), Some((Despedida, 8)));
            // Não há caminho de arquivo configurado. O cancelamento não grava.
            assert!(animar_desfecho(&mut j, tecla(COMPARAR), 0.05, &mut s));
            avancar(&mut j, &mut s, Despedida, 7);
            assert_eq!(j.f.campanha.fala_desfecho(), Some((Despedida, 9)));
            assert!(animar_desfecho(&mut j, tecla(0), 8.1, &mut s));
            assert_eq!(
                (j.modo, j.pc.tela, j.escolha),
                (Modo::Titulo, Pagina::Principal, 1)
            );
            assert!(j.pc.final_temporario.is_some());
            assert!(crate::original::atualizar(&mut j, tecla(OK), 0.05, &mut s));
            assert_eq!(j.modo, Modo::Campo);
            assert!(!j.pc.salva() && j.pc.final_temporario.is_none());
            assert_eq!(j.f.exploracao.take().unwrap().0, 204);
            assert_eq!((j.f.pv, j.f.pm), (37, 13));
            j.modo = Modo::Atlas;
            j.f.campanha.campo(204, 0, 1);
            assert!(cena_final(&mut j, 204, 0, false));
            for i in [5, 0, 1] {
                assert!(!j.f.campanha.flag(43));
                avancar(&mut j, &mut s, Volta, i);
            }
            assert!(j.f.campanha.flag(43));
            assert_eq!(j.f.campanha.nivel_treinador(), (nivel + 1).min(10));
            if nivel < 10 {
                assert!(!j.f.campanha.medalha_final());
                avancar(&mut j, &mut s, Volta, 2);
            }
            assert!(j.f.campanha.medalha_final());
            assert_eq!(j.f.campanha.album.qtd(65), 0);
            avancar(&mut j, &mut s, Volta, 3);
            assert_eq!(j.f.campanha.album.qtd(65), 1);
            avancar(&mut j, &mut s, Volta, 4);
            assert!(!cena_final(&mut j, 204, 0, true));
            assert_eq!((j.f.pv, j.f.pm), (37, 13));
        }
    }
}
