//! Da abertura à segunda subida do Monte Infinito. Uma ficha, sem cartão,
//! sem restaurar o parceiro entre os duelos. A travessia usa o destino do roteiro.
use super::*;
include!("ensaio_renascimento.rs");
include!("ensaio_monzaemon.rs");
include!("ensaio_hagurumon.rs");
include!("ensaio_nanimon_continuo.rs");
include!("ensaio_cem.rs");
include!("ensaio_mansao_continua.rs");
include!("ensaio_monte_continuo.rs");
include!("ensaio_berco_continuo.rs");

const DT: f32 = 1. / 30.;
const DIR_RECURSOS: &str = "recursos";

fn tecla(b: u32) -> Teclas {
    Teclas {
        novas: b,
        pressionadas: b,
        ..Default::default()
    }
}

struct Percurso {
    j: Jogo,
    cena: Passeio,
    ilha: Ilha,
    mundo: Mundo,
    atores: Atores,
    t: Tela,
    som: Som,
}

impl Percurso {
    fn expresso_da_vila_ao_gelo(&mut self, saldo: i32) {
        let p = self;
        assert_eq!(p.cena.id, 204);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 505.), (DIR, 580. - x)]);
        assert_eq!(p.ilha.area(171).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 207);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 205.), (DIR, 163. - x)]);
        assert_eq!(p.ilha.area(207).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
        assert!(p.j.f.campanha.flag(89) && p.j.f.campanha.flag(351));
        // O painel oculta os destinos cujo marco ainda não foi visitado.
        let linha = [221, 190, 188]
            .into_iter()
            .filter(|&f| p.j.f.campanha.flag(f))
            .count();
        p.campo(OK, DT);
        assert!(p.j.pc.voo.is_some());
        for _ in 0..linha {
            p.atualizar(BAIXO, DT);
        }
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo);
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo - 2000);
        assert!(p.j.pc.voo.is_none());
        assert_eq!(p.j.fala, "Segurem firme!");
        p.falas(1);
        let viagem = p.j.f.campanha.travessia().expect("Expresso de Birdramon");
        assert_eq!(viagem, (93, 9));
        let a = p.ilha.area(viagem.0).unwrap();
        let origem = a.spawn(viagem.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(origem)).unwrap();
        p.campo(0, 0.26);
        assert_eq!(p.cena.p, origem);
    }

    fn dormir_sem_cartao(&mut self) {
        assert!(self.j.f.sono() && !self.j.f.banheiro());
        assert!(!self.j.pc.salva());
        original::abrir_menu(&mut self.j);
        for b in [BAIXO, ESQ, OK, BAIXO] {
            self.atualizar(b, DT);
        }
        assert_eq!(self.j.pc.tela, Pagina::Dormir);
        assert_eq!(self.j.escolha, 1);
        self.atualizar(OK, DT);
        assert_eq!(self.j.modo, Modo::Atlas);
        self.campo(0, DT);
    }

    fn esperar_canion(&mut self) {
        for _ in 0..1200 {
            if self.j.modo != Modo::Conversa || self.j.pc.cena_canion.is_none() {
                return;
            }
            self.atualizar(0, DT);
        }
        panic!(
            "Movimento do Cânion não terminou em {}: {:?}",
            self.cena.id, self.j.pc.cena_canion
        );
    }
    fn esperar_bosque(&mut self) {
        for _ in 0..160 {
            if self.j.pc.koda.is_none() {
                return;
            }
            assert_eq!(self.j.modo, Modo::Conversa);
            self.atualizar(0, DT);
        }
        panic!(
            "Movimento do bosque não terminou em {}: {:?}",
            self.cena.id, self.j.pc.koda
        );
    }
    fn foto(&self, nome: &str) {
        if let Some(dir) = std::env::var_os("DW_FOTOS_CAMPANHA") {
            self.t.salvar(&Path::new(&dir).join(format!("{nome}.png")));
        }
    }
    fn iniciar() -> Self {
        let dir = Path::new(DIR_RECURSOS);
        let mundo = Mundo::novo(dir);
        let ilha = Ilha::nova(dir);
        let mut som = Som::silencioso();
        let pasta = std::env::temp_dir().join(format!("dw-sem-cartao-{}", std::process::id()));
        let mut j = Jogo::novo(dir, pasta.join("inexistente.json"));
        Fluxo::iniciar(&mut j);
        // Partida nova, sem cartão, duas primeiras respostas, nomes pelo teclado.
        for b in [
            OK, OK, BAIXO, BAIXO, OK, ESQ, OK, OK, OK, OK, MENU, OK, MENU,
        ] {
            j.atualizar(tecla(b), DT, &mut som, &mundo);
        }
        assert!(!j.pc.salva());
        assert_eq!(j.pc.tela, Pagina::Cena);
        assert_eq!(j.f.amigo, 3);
        assert_eq!(j.f.equipados, [2]);
        assert_eq!((j.f.pv, j.f.pm, j.f.comida, j.f.dinheiro), (800, 600, 0, 0));
        assert_eq!(j.f.campanha.prosperidade(), 0);
        // O caminho pelos portais da névoa dependia dos nanossegundos
        // do relógio do PC. Fixar apenas o sorteio inicial desta partida.
        j.f.campanha.semente_ensaio(38458);
        // A coleta tem gerador próprio. Repetir o ensaio inteiro reproduz
        // as mesmas visitas e horários sem forçar o resultado de cada mapa.
        j.f.coleta.semente_ensaio(38458);
        for _ in campanha::abertura() {
            assert_eq!(j.pc.tela, Pagina::Cena);
            j.atualizar(tecla(OK), DT, &mut som, &mundo);
        }
        assert_eq!(j.modo, Modo::Campo);
        let (id, p) = j.f.exploracao.take().expect("saída da cena inicial");
        assert_eq!(id, 204);
        let cena = Passeio::abrir(dir, &mundo, ilha.area(id).unwrap(), Some(p)).unwrap();
        j.veio = Modo::Campo;
        j.modo = Modo::Atlas;
        let mut partida = Self {
            j,
            cena,
            ilha,
            mundo,
            atores: Atores::carregar(dir),
            t: Tela::nova(),
            som,
        };
        partida.campo(0, 0.26);
        partida
    }

    fn atualizar(&mut self, b: u32, dt: f32) {
        self.j.pc.posicao = Some((self.cena.id, self.cena.p));
        self.j.explorando = Some(self.cena.id);
        if self.j.modo == Modo::Atlas
            && self.j.luta.is_none()
            && !self.cena.esperando_porta_fatorial()
        {
            self.j.relogio(dt);
        }
        self.j.atualizar(tecla(b), dt, &mut self.som, &self.mundo);
    }

    fn campo(&mut self, b: u32, dt: f32) {
        assert_eq!(
            self.j.modo,
            Modo::Atlas,
            "área {} {:?}, {}: {} / minuto {}",
            self.cena.id,
            self.cena.p,
            self.j.autor,
            self.j.fala,
            self.j.f.minutos
        );
        self.atualizar(b, dt);
        assert!(!self.cena.quadro(
            Path::new(DIR_RECURSOS),
            &self.mundo,
            &self.ilha,
            &mut self.t,
            &self.atores,
            &mut self.j,
            tecla(b),
            dt,
        ));
    }

    // Percursos ortogonais em pixels do mapa. Passeio subdivide a corrida,
    // aplica as paredes e os raios de todos os moradores em cada subpasso.
    fn andar(&mut self, trechos: &[(u32, f32)]) {
        for &(direcao, pixels) in trechos {
            let (dx, dy) = match direcao {
                ESQ => (-pixels, 0.),
                DIR => (pixels, 0.),
                CIMA => (0., -pixels),
                BAIXO => (0., pixels),
                _ => unreachable!(),
            };
            let antes = self.cena.p;
            self.campo(
                direcao | CORRER,
                pixels / if dx == 0. { 112. * 0.8 } else { 112. },
            );
            let p = self.cena.p;
            assert!(
                (p.0 - antes.0 - dx).hypot(p.1 - antes.1 - dy) < 0.25,
                "obstrução em {}: {antes:?} + ({dx}, {dy}) → {p:?}, modo {:?} dia {} min {:.2} parceiro {} com {} vidas, {} h, fadiga {}, doença {}, PV {}, {}",
                self.cena.id, self.j.modo, self.j.f.dia, self.j.f.minutos,
                self.j.f.amigo, self.j.f.vidas(), self.j.f.longevidade(),
                self.j.f.criacao.cansaco, self.j.f.doente(), self.j.f.pv, self.j.fala
            );
            assert!(
                self.j.luta.is_none(),
                "encontro no caminho em {} {p:?}",
                self.cena.id
            );
        }
    }

    fn cruzar(&mut self, gatilho: u8, destino: usize) {
        let a = self.ilha.area(self.cena.id).unwrap();
        let s = a
            .saida(self.cena.p.0, self.cena.p.1)
            .unwrap_or_else(|| panic!("passagem ausente em {} {:?}", a.codigo, self.cena.p));
        assert_eq!((s.gatilho, s.destino), (gatilho, destino));
        self.campo(OK, DT);
        self.campo(0, 0.26);
        let chegada = if destino == 24 && gatilho == 111 {
            self.ilha.area(24).unwrap().spawn(0).unwrap()
        } else {
            s.chegada
        };
        assert_eq!((self.cena.id, self.cena.p), (destino, chegada));
        self.campo(0, 0.26);
    }

    fn falas(&mut self, n: usize) {
        for _ in 0..n {
            assert_eq!(self.j.modo, Modo::Conversa);
            self.atualizar(OK, DT);
        }
        assert_eq!(self.j.modo, Modo::Atlas, "{}", self.j.fala);
    }

    fn duelo(&mut self, id: u32, pv: i32, bits: i32, falas: usize) {
        let saldo = self.j.f.dinheiro;
        self.campo(OK, DT);
        if id == 139 {
            assert_eq!(self.j.modo, Modo::Conversa);
            assert_eq!(self.j.fala, "...!");
            assert!(self.j.luta.is_none());
            foto_conversa(self, "gabumon-conversa");
            self.falas(1);
        }
        // Primeiro desenho de batalha ativa a câmera da entrada pela praça.
        self.campo(0, DT);
        self.foto(&format!("duelo-{id}"));
        let l = self.j.luta.as_ref().expect("duelo de recrutamento");
        assert_eq!((l.ativo().id, l.ativo().max), (id, pv));
        assert_eq!(l.oponentes().len(), 1);
        if id == 3 {
            let (p, _) = l.apoio_luta(0).unwrap();
            let (r, _) = l.apoio_luta(1).unwrap();
            assert!(p.0 > r.0);
        }
        // Contra o Megaton Punch de Gabumon, usar a cura com mais antecedência.
        let limite = match id {
            139 => self.j.f.max - 115,
            164 | 152 => 260,
            _ => 350,
        };
        let mut botoes = std::collections::VecDeque::new();
        for i in 0..12_000 {
            let l = self.j.luta.as_ref().unwrap();
            if l.fase >= 3 {
                break;
            }
            let f = &self.j.f;
            let cura = bolsa::quantidade(f, 0) > 0;
            // Usar pelo menu os itens do kit de Tokomon ou adquiridos na loja.
            // A restauração abre automaticamente a seleção se os PV zeram.
            let b = if f.pv == 0 {
                botoes.clear();
                OK
            } else if let Some(b) = botoes.pop_front() {
                b
            } else if f.pv <= limite && cura {
                botoes.push_back(OK);
                MENU
            } else if f.pm < 100 && bolsa::quantidade(f, 4) > 0 {
                if cura {
                    botoes.push_back(BAIXO);
                }
                botoes.push_back(OK);
                MENU
            } else if id==164 && i==45 {
                // Confirmar Livre outra vez 1,5 s após o início do duelo.
                // O parceiro pode escolher outro ataque após o golpe de Palmon.
                OK
            } else if l.aceita_comando_final() && (id != 164 || i >= 990) {
                // Contra Palmon, concluir o ataque comum e a cura antes
                // de pedir o especial aos 33 s. Sobram dois discos para Kunemon.
                if id == 164 && i == 990 {
                    println!("Palmon, comando final no quadro {i}, {} PV, {} curas", f.pv, bolsa::quantidade(f, 0));
                }
                if i % 2 == 0 {
                    ESPECIAL
                } else {
                    EXTRA
                }
            } else {
                0
            };
            let anterior = (f.pv, l.ativo().pv);
            self.atualizar(b, DT);
            if matches!(id,139|164|152) {
                let f = &self.j.f;
                let atual = self.j.luta.as_ref().unwrap().ativo().pv;
                let nome = match id {164 => "Palmon", 152 => "Kunemon", _ => "Gabumon"};
                if (f.pv, atual) != anterior {
                    println!(
                        "Duelo com {nome} ({id}), quadro {i}: {} PV, {} PM, {} curas, rival {} PV",
                        f.pv,
                        f.pm,
                        bolsa::quantidade(f, 0),
                        atual
                    );
                }
            }
        }
        let l = self.j.luta.as_ref().unwrap();
        assert_eq!(
            l.fase,
            3,
            "duelo {id}: {} PV, {} PM, rival {} PV",
            self.j.f.pv,
            self.j.f.pm,
            l.ativo().pv
        );
        assert_eq!(self.j.f.dinheiro - saldo, bits);
        self.atualizar(OK, DT);
        assert!(self.j.luta.is_none());
        self.campo(0, DT);
        if id == 139 {
            assert!(self.j.fala.contains("não quero lutar"));
            foto_conversa(self, "gabumon-vitoria");
        }
        let premios = |f: &crate::jogo::Ficha| {
            f.no_chao
                .iter()
                .map(|q| (q.pos, q.item))
                .collect::<Vec<_>>()
        };
        let ganhos = premios(&self.j.f);
        let ate = match id {
            3 => 10,
            164 => 5,
            152 => 3,
            139 => 8,
            _ => unreachable!(),
        };
        for linha in 0..falas {
            let c = &self.j.f.campanha;
            assert_eq!(self.j.modo, Modo::Conversa);
            assert_eq!(c.interlocutor_presente(), linha < ate);
            let mut elenco = self.j.elenco.em(self.cena.id, self.j.f.minutos as u32 / 60);
            c.elenco_despedida(self.cena.id, &mut elenco);
            if linha < ate {
                assert_eq!(elenco.len(), 1);
                assert_eq!(elenco[0].id, id);
                assert!(!elenco[0].combate);
            } else {
                assert!(elenco.is_empty());
            }
            if linha == 0 {
                foto_conversa(self, &format!("despedida-{id}"));
            }
            if linha == ate {
                assert_eq!(self.j.autor, "Cidade Arquivo");
                assert!(!self.cena.quadro(
                    Path::new(DIR_RECURSOS),
                    &self.mundo,
                    &self.ilha,
                    &mut self.t,
                    &self.atores,
                    &mut self.j,
                    tecla(0),
                    0.
                ));
                foto_conversa(self, &format!("anuncio-{id}"));
            }
            self.atualizar(OK, DT);
        }
        assert_eq!(self.j.modo, Modo::Atlas);
        assert!(self.j.f.campanha.recrutou(id));
        assert_eq!(premios(&self.j.f), ganhos);
        println!(
            "Despedida do ator {id}: presente em {ate} de {falas} falas, {} itens mantidos.",
            ganhos.len()
        );
        println!(
            "Área {}, ator {id}: {} PV, {} PM, {} Bits, prosperidade {}",
            self.cena.id,
            self.j.f.pv,
            self.j.f.pm,
            self.j.f.dinheiro,
            self.j.f.campanha.prosperidade()
        );
    }
}

#[test]
fn agumon_palmon_e_kunemon_desde_a_abertura() {
    let mut p = Percurso::iniciar();
    p.andar(&[(CIMA, 16.), (ESQ, 24.)]);
    p.cruzar(112, 218);
    p.andar(&[(CIMA, 184.), (ESQ, 64.)]);
    for _ in 0..2 {
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Tokomon");
        p.falas(1);
        for (id, n) in [(0, 3), (4, 3), (11, 1), (13, 2), (14, 1), (38, 3)] {
            assert_eq!(bolsa::quantidade(&p.j.f, id), n);
        }
    }
    p.andar(&[(BAIXO, 208.), (DIR, 112.)]);
    p.cruzar(51, 204);
    p.andar(&[(BAIXO, 240.)]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 120.), (ESQ, 392.), (BAIXO, 56.)]);
    p.cruzar(51, 109);
    p.andar(&[(ESQ, 257.6)]);
    p.foto("encontro-3");
    p.duelo(3, 400, 100, 12);
    assert_eq!(p.j.f.campanha.prosperidade(), 1);
    assert_eq!(p.j.f.campanha.variante_vila(), Some(0));
    assert!(p.j.f.campanha.objetivo().contains("Palmon"));
    // Desvio real para a Academia antes de se aventurar pela mata.
    {
        p.andar(&[(DIR,9.6), (CIMA,184.), (DIR,8.)]);
        p.cruzar(110,112);
        p.andar(&[(CIMA,120.), (ESQ,136.), (DIR,176.), (CIMA,128.)]);
        let hora = p.j.f.minutos;
        p.campo(OK,DT);
        assert_eq!(p.j.pc.tela,Pagina::Treino);
        assert_eq!(p.j.pc.posto,1);
        p.atualizar(OK,DT);
        assert_eq!(p.j.pc.tela,Pagina::Sessao);
        p.atualizar(OK,DT);
        assert!((p.j.f.minutos-hora-60.).abs()<0.1);
        println!("Preparação de PV, {}, relógio {:.2}, {} PV, {} PM",p.j.fala,p.j.f.minutos,p.j.f.pv,p.j.f.pm);
        p.falas(1);
        println!("Refeição após o treino, {:.2}, pedido {}, erros {}",p.j.f.minutos,p.j.f.pede_comida(),p.j.f.criacao.erros);
        dar_carne(&mut p);
        assert!(!p.j.f.pede_comida());
        p.andar(&[(ESQ,96.), (BAIXO,352.)]);
        p.cruzar(110,109);
        p.andar(&[(ESQ,80.),(BAIXO,480.),(ESQ,248.),(BAIXO,88.)]);
    }
    let saldo = (p.j.f.pv, p.j.f.pm, p.j.f.dinheiro);
    p.cruzar(52, 111);
    p.andar(&[(ESQ, 304.), (BAIXO, 544.)]);
    p.cruzar(113, 0);
    // Contornar o banheiro e os ModokiBetamon sem iniciar outra batalha.
    p.andar(&[
        (BAIXO, 232.),
        (DIR, 40.),
        (BAIXO, 8.),
        (DIR, 160.),
        (BAIXO, 312.),
    ]);
    p.cruzar(112, 2);
    p.andar(&[(BAIXO, 8.), (DIR, 336.)]);
    assert_eq!((p.j.f.pv, p.j.f.pm, p.j.f.dinheiro), saldo);
    p.foto("encontro-164");
    for texto in ["...", "Uma flor.", "Eu sou uma flor."] {
        p.campo(OK, DT);
        assert_eq!(p.j.fala, texto);
        p.falas(1);
        assert!(p.j.luta.is_none() && !p.j.f.campanha.recrutou(46));
    }
    p.duelo(164, 900, 1000, 6);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(3) && c.recrutou(46));
    assert_eq!(c.cidade().len(), 2);
    assert_eq!(c.prosperidade(), 2);
    assert_eq!(c.variante_vila(), Some(1));
    assert!(c.objetivo().contains("Kunemon"));
    assert_eq!((p.j.f.dinheiro, p.j.f.comida), (1100, 2));
    assert!(!p.j.pc.salva());
    recrutar_kunemon(&mut p);
    recrutar_betamon(&mut p);
    recrutar_centarumon(&mut p);
    recrutar_unimon(&mut p);
    recrutar_gabumon(&mut p);
    recrutar_sukamon(&mut p);
    recrutar_elecmon(&mut p);
    recrutar_biyomon(&mut p);
    recrutar_coelamon(&mut p);
}

fn recrutar_kunemon(p: &mut Percurso) {
    assert_eq!(p.cena.id, 2);
    assert_eq!(p.j.f.campanha.prosperidade(), 2);
    assert!(!p.j.f.campanha.recrutou(32));
    let saldo = (p.j.f.pv, p.j.f.pm, p.j.f.dinheiro);
    let carne = bolsa::quantidade(&p.j.f, 38);
    assert_eq!(carne, 2);

    // Da clareira de Palmon, voltar à margem e contornar o RedVegiemon
    // pelo sul. A aproximação termina à esquerda da árvore de Kunemon.
    p.andar(&[(ESQ, 344.), (CIMA, 48.)]);
    p.cruzar(110, 0);
    p.andar(&[(CIMA, 152.), (DIR, 352.), (CIMA, 56.)]);
    p.cruzar(113, 1);
    p.andar(&[(DIR, 112.), (BAIXO, 160.), (DIR, 272.)]);
    assert_eq!((p.j.f.pv, p.j.f.pm, p.j.f.dinheiro), saldo);

    p.foto("encontro-152");
    // X fecha a conversa sem dar comida. Na segunda abordagem C oferece
    // uma das duas carnes que restam e inicia o duelo pelo diálogo normal.
    p.campo(OK, DT);
    assert!(p.j.fala.contains("[C] Oferecer carne"));
    p.falas(1);
    assert!(p.j.luta.is_none());
    assert_eq!(bolsa::quantidade(&p.j.f, 38), carne);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Conversa);
    p.atualizar(COMPARAR, DT);
    assert!(p.j.luta.is_some());
    assert_eq!(bolsa::quantidade(&p.j.f, 38), carne - 1);
    assert!(!p.j.f.campanha.recrutou(32));
    // O primeiro X do auxiliar confirma a ordem livre na luta já iniciada.
    p.duelo(152, 900, 1200, 4);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(3) && c.recrutou(46) && c.recrutou(32));
    assert_eq!(c.cidade().len(), 3);
    assert_eq!(c.prosperidade(), 3);
    assert_eq!(c.variante_vila(), Some(1));
    assert!(c.objetivo().contains("Betamon"));
    assert_eq!((p.j.f.dinheiro, p.j.f.comida), (2300, 1));
    assert!(!p.j.pc.salva());
}

fn dar_carne(p: &mut Percurso) {
    assert!(p.j.f.pede_comida());
    let antes = p.j.f.comida;
    original::abrir_menu(&mut p.j);
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Bolsa);
    let pos = p.j.f.ordem_itens.iter().position(|&id| id == 38).unwrap();
    for _ in 0..pos / 2 {
        p.atualizar(BAIXO, DT);
    }
    if pos % 2 == 1 {
        p.atualizar(DIR, DT);
    }
    assert_eq!(p.j.escolha, pos);
    for k in [OK, OK, VOLTAR, 0, VOLTAR] {
        p.atualizar(k, DT);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.comida, antes - 1);
}

fn recrutar_betamon(p: &mut Percurso) {
    fn esperar(p: &mut Percurso, minuto: f32) {
        // A espera só comprime os intervalos parados, como no ensaio do relógio.
        for _ in 0..100 {
            if p.j.f.minutos >= minuto {
                return;
            }
            p.campo(0, (minuto - p.j.f.minutos).min(60.));
        }
        panic!("Relógio parado em {}, esperava {minuto}", p.j.f.minutos);
    }

    fn porta_do_banco(p: &mut Percurso, destino: usize, entrada: usize) {
        // O banco e a volta à vila unificada são portas de roteiro.
        // Os destinos finais diferem da lista estática de Ilha::saidas.
        let pos = p.ilha.area(destino).unwrap().spawn(entrada).unwrap();
        p.campo(OK, DT);
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (destino, pos));
        p.campo(0, 0.26);
    }

    assert_eq!(p.cena.id, 1);
    assert_eq!(p.j.f.campanha.prosperidade(), 3);
    assert!(!p.j.f.campanha.ponte_floresta());
    assert_eq!((p.j.f.dinheiro, p.j.f.comida), (2300, 1));
    let erros = p.j.f.criacao.erros;

    // A primeira refeição foi dada na Academia. Esperar a travessia
    // enquanto se atende ao segundo pedido e ao banheiro na margem.
    p.andar(&[(ESQ, 272.), (CIMA, 176.), (ESQ, 144.)]);
    p.cruzar(110, 0);
    p.andar(&[(CIMA, 80.), (ESQ, 328.), (BAIXO, 40.)]);
    assert_eq!(p.ilha.area(0).unwrap().celula(p.cena.p.0, p.cena.p.1), 120);
    p.foto("banheiro");
    assert_eq!(erros,0);
    while p.j.f.minutos<765. && !p.j.f.banheiro() {
        p.campo(0,1.);
    }
    assert!(p.j.f.banheiro(),"banheiro às {}",p.j.f.minutos);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Banheiro");
    p.falas(1);
    assert!(!p.j.f.banheiro());
    while p.j.f.minutos < 801. && !p.j.f.pede_comida(){p.campo(0,1.);}
    dar_carne(p);
    assert!(!p.j.f.pede_comida());
    assert_eq!(p.j.f.comida, 0);
    p.andar(&[(CIMA, 40.), (DIR, 360.), (BAIXO, 56.)]);
    p.cruzar(113, 1);
    p.andar(&[(BAIXO, 40.), (DIR, 672.), (BAIXO, 152.), (DIR, 152.)]);
    p.cruzar(112, 4);
    p.andar(&[(BAIXO, 144.), (DIR, 48.)]);
    p.cruzar(111, 5);
    p.andar(&[(BAIXO, 88.), (DIR, 184.)]);
    p.campo(0, DT);
    assert_eq!(p.ilha.area(5).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    assert!(p.j.f.campanha.ponto().is_none());
    esperar(p, 900.);
    p.foto("coelamon");
    assert!(p.j.f.campanha.ponto().unwrap().contains("Chamar Coelamon"));
    p.campo(OK, DT);
    assert!(p.j.f.campanha.travessia().is_none());
    p.falas(7);
    // Mesmo consumo do embarque que main.rs faz ao fechar a conversa.
    let (destino, entrada) = p.j.f.campanha.travessia().unwrap();
    assert_eq!((destino, entrada), (12, 4));
    let area = p.ilha.area(destino).unwrap();
    let chegada = area.spawn(entrada).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, area, Some(chegada)).unwrap();
    assert_eq!(p.cena.p, chegada);
    p.campo(0, 0.26);
    assert!(p.j.f.campanha.travessia().is_none());
    assert!(!p.j.f.campanha.recrutou(49));

    // Pela parte sul de TROP01, longe dos Muchomon e do Piximon opcional.
    p.andar(&[
        (DIR, 440.),
        (CIMA, 40.),
        (DIR, 288.),
        (CIMA, 192.),
        (DIR, 24.),
    ]);
    p.cruzar(113, 15);
    p.andar(&[(DIR, 120.), (CIMA, 424.)]);
    p.campo(OK, DT);
    p.foto("betamon");
    assert_eq!(p.j.fala, "Gruun.");
    p.falas(12);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(4) && c.recrutou(128));
    assert_eq!((c.cidade().len(), c.prosperidade()), (4, 4));
    assert!(c.banca());
    assert!(c.objetivo().contains("Floresta Amida"));
    println!(
        "Betamon recrutado com {} PV, {} PM, {} Bits e prosperidade 4",
        p.j.f.pv, p.j.f.pm, p.j.f.dinheiro
    );
    assert_eq!(p.j.f.dinheiro, 2300);

    // A ponte só é reparada quando o jogador passa no evento 53 de TROP00.
    p.andar(&[(BAIXO, 488.), (ESQ, 104.)]);
    p.cruzar(110, 12);
    p.andar(&[
        (ESQ, 8.),
        (BAIXO, 168.),
        (ESQ, 288.),
        (BAIXO, 32.),
        (ESQ, 464.),
        (CIMA, 72.),
        (ESQ, 168.),
        (CIMA, 16.),
    ]);
    p.cruzar(111, 11);
    assert!(!p.j.f.campanha.ponte_floresta());
    p.andar(&[(ESQ, 296.), (CIMA, 88.)]);
    assert_eq!(p.ilha.area(11).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
    p.campo(0, DT);
    assert!(p.j.f.campanha.ponte_floresta());
    p.campo(0, DT);
    assert!(p.j.fala.contains("ponte"));
    p.falas(1);
    p.andar(&[(ESQ, 72.), (CIMA, 72.)]);
    p.cruzar(110, 9);
    p.andar(&[(BAIXO, 32.), (ESQ, 560.), (CIMA, 56.)]);
    p.cruzar(52, 180);

    // Primeira venda de Betamon sozinho. Depositar e resgatar o mesmo
    // disco no banco que Agumon passou a operar, sem alterar o estoque.
    p.andar(&[(ESQ, 248.), (CIMA, 124.), (ESQ, 200.)]);
    p.campo(OK, DT);
    p.foto("banca");
    assert_eq!(p.j.autor, "Betamon");
    p.falas(3);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Loja);
    let curas = bolsa::quantidade(&p.j.f, 0);
    p.atualizar(OK, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + 1);
    assert_eq!(p.j.f.dinheiro, 2200);
    p.atualizar(VOLTAR, DT);
    p.andar(&[(DIR, 128.), (CIMA, 116.)]);
    p.cruzar(52, 204);
    p.andar(&[(CIMA, 184.), (ESQ, 256.)]);
    porta_do_banco(p, 211, 0);
    p.andar(&[(CIMA, 24.), (DIR, 128.)]);
    p.campo(OK, DT);
    p.foto("banco");
    conferir_guiche(&p.t);
    assert_eq!(p.j.modo, Modo::Banco);
    assert_eq!(bolsa::guardado(&p.j.f, 0), 0);
    p.atualizar(OK, DT);
    assert_eq!(bolsa::guardado(&p.j.f, 0), 1);
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas);
    for k in [DIR, OK, VOLTAR] {
        p.atualizar(k, DT);
    }
    assert_eq!(bolsa::guardado(&p.j.f, 0), 0);
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + 1);
    p.andar(&[(ESQ, 200.), (BAIXO, 40.)]);
    porta_do_banco(p, 204, 3);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!((p.j.f.dinheiro, p.j.f.campanha.prosperidade()), (2200, 4));
    assert!(!p.j.pc.salva());
    println!(
        "Betamon, ponte, banca e banco: {} PV, {} PM, 2200 Bits, prosperidade 4",
        p.j.f.pv, p.j.f.pm
    );
}

// A sala e a câmera deste teste são fixas. Conferir o rosto separado do
// tampo, pois testar só a existência do NPC não detecta a parede do cofre.
fn conferir_guiche(t: &Tela) -> (usize, usize) {
    let mut rosto = 0;
    let mut iris = 0;
    let mut tampo = 0;
    for y in 145..278 {
        for x in 740..840 {
            let cor = t.px[y * crate::tela::W + x];
            let (r, g, b) = ((cor >> 16) & 255, (cor >> 8) & 255, cor & 255);
            let ouro = r > 192 && g > 116 && b < 135 && r > b + 100;
            if y < 210 && x >= 750 {
                rosto += usize::from(ouro);
            }
            if (155..209).contains(&y) && (755..839).contains(&x) {
                iris += usize::from(g > 90 && r < 65 && b < 120 && g > b + 20);
            }
            if y >= 236 && x < 835 {
                tampo += usize::from(ouro);
            }
        }
    }
    assert!(
        rosto > 1000 && iris >= 5,
        "rosto oculto no cofre: {rosto} amarelos e {iris} da íris"
    );
    assert_eq!(tampo, 0, "o atendente atravessou a superfície do guichê");
    (rosto, iris)
}

#[test]
fn agumon_visivel_atras_do_balcao() {
    let mut p = Percurso::iniciar();
    // Ensaio visual isolado, separado da partida nova sem ficha preparada.
    p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[203]})).unwrap();
    p.cena = Passeio::abrir(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        p.ilha.area(211).unwrap(),
        Some((275., 263.)),
    )
    .unwrap();
    p.campo(0, 0.30);
    let mut minimos = (usize::MAX, usize::MAX);
    for _ in 0..24 {
        p.campo(0, 0.1);
        let (rosto, iris) = conferir_guiche(&p.t);
        minimos = (minimos.0.min(rosto), minimos.1.min(iris));
    }
    println!("Guichê em 24 instantes, mínimos de rosto e íris: {minimos:?}.");
}

fn recrutar_centarumon(p: &mut Percurso) {
    assert_eq!(p.cena.id, 204);
    assert_eq!(p.cena.p, p.ilha.area(204).unwrap().spawn(3).unwrap());
    let c = &p.j.f.campanha;
    assert!(c.ponte_floresta() && c.recrutou(32) && c.recrutou(4));
    assert_eq!((c.cidade().len(), c.prosperidade()), (4, 4));
    assert!(!c.recrutou(36));
    let saldo = (p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 0));
    let erros = p.j.f.criacao.erros;

    // Do banco à passagem aberta por Kunemon e à ponte já reparada.
    p.andar(&[(BAIXO, 216.), (DIR, 208.)]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 112.), (DIR, 288.), (BAIXO, 56.), (DIR, 48.)]);
    p.cruzar(53, 9);
    p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
    p.cruzar(112, 11);
    p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
    p.cruzar(111, 12);

    // TROP01 começa perto de um Muchomon. Afastar-se primeiro para o sul
    // e contornar o segundo por baixo, sem cruzar o encontro com Piximon.
    p.andar(&[
        (BAIXO, 64.),
        (DIR, 128.),
        (BAIXO, 40.),
        (DIR, 472.),
        (CIMA, 32.),
        (DIR, 336.),
        (CIMA, 8.),
    ]);
    p.cruzar(112, 16);
    p.andar(&[(DIR, 248.), (CIMA, 568.)]);

    // A primeira fala começa durante a transição. O último quadro da
    // chegada em Percurso::cruzar só pode rodar depois dessas três falas.
    let s = p
        .ilha
        .area(16)
        .unwrap()
        .saida(p.cena.p.0, p.cena.p.1)
        .unwrap();
    assert_eq!((s.gatilho, s.destino), (110, 17));
    p.campo(OK, DT);
    p.campo(0, 0.26);
    assert_eq!((p.cena.id, p.cena.p), (17, s.chegada));
    assert_eq!(p.j.fala, "Alerta de invasão!");
    p.falas(3);
    p.campo(0, 0.26);

    seguir_corredores(p, true);
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (5, 6)
    );
    assert!(p.j.f.campanha.objetivo().contains("clínica"));
    assert_eq!((p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 0)), saldo);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.pc.salva());
}

fn seguir_corredores(p: &mut Percurso, registrar: bool) {
    // Uma parada dentro de cada faixa de tiro, inclusive as estreitas
    // antes das portas. Os números são os eventos do MAP lidos em jogo.
    // Deixar a campanha escolher a placa verde e seguir o zigue-zague.
    let pv = p.j.f.pv;
    let porta = p.j.f.campanha.alvo_amida().unwrap();
    let passos: &[(u32, f32, u8)] = match porta {
        68 => &[
            (CIMA, 32., 0),
            (ESQ, 184., 0),
            (CIMA, 36., 52),
            (CIMA, 154., 55),
            (DIR, 190., 56),
            (CIMA, 94., 57),
            (DIR, 162., 58),
            (CIMA, 200., 63),
            (ESQ, 162., 62),
            (CIMA, 34., 64),
            (ESQ, 154., 61),
            (CIMA, 36., 65),
            (CIMA, 24., 68),
        ],
        69 => &[
            (CIMA, 32., 0),
            (DIR, 202., 0),
            (CIMA, 36., 54),
            (CIMA, 248., 58),
            (ESQ, 196., 57),
            (CIMA, 104., 60),
            (ESQ, 162., 59),
            (CIMA, 130., 61),
            (DIR, 162., 64),
            (CIMA, 44., 66),
            (CIMA, 16., 69),
        ],
        70 => &[
            (CIMA, 68., 53),
            (CIMA, 154., 56),
            (ESQ, 166., 55),
            (CIMA, 198., 59),
            (DIR, 172., 60),
            (CIMA, 96., 62),
            (DIR, 146., 63),
            (CIMA, 72., 67),
            (CIMA, 22., 70),
        ],
        _ => panic!("porta de Amida inválida: {porta}"),
    };
    for &(direcao, distancia, faixa) in passos {
        p.andar(&[(direcao, distancia)]);
        let a = p.ilha.area(17).unwrap();
        assert_eq!(a.celula(p.cena.p.0, p.cena.p.1), faixa, "rota {porta}");
        // O roteiro lê a posição no início do quadro, antes do movimento.
        p.campo(0, DT);
        assert_eq!(p.j.f.pv, pv, "disparo na faixa {faixa} da rota {porta}");
        if registrar && (65..=67).contains(&faixa) {
            p.foto("amida-portoes");
        }
    }
    assert_eq!(p.j.modo, Modo::Conversa);
    assert_eq!(p.j.fala, "!!!");
    assert!(p.j.f.campanha.passou_amida());
    assert!(p.j.f.campanha.travessia().is_none());
    for _ in 0..2 {
        p.atualizar(OK, DT);
    }
    assert!(p.j.fala.contains("Sou Centarumon"));
    p.t.px.copy_from_slice(&p.cena.fundo);
    interface::conversa(&mut p.t, &p.j);
    if registrar {
        p.foto("centarumon");
    }
    p.falas(6);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(36) && c.recrutou(156));

    // Seguir somente o embarque liberado pelos oito diálogos, como main.rs.
    let (destino, entrada) = p.j.f.campanha.travessia().unwrap();
    assert_eq!((destino, entrada), (79, 0));
    let a = p.ilha.area(destino).unwrap();
    let chegada = a.spawn(entrada).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(chegada)).unwrap();
    p.campo(0, 0.26);
    assert_eq!((p.cena.id, p.cena.p), (79, chegada));
    assert!(p.j.f.campanha.travessia().is_none());
    println!(
        "Centarumon, porta {porta}: {} PV, {} PM, {} Bits, prosperidade {}",
        p.j.f.pv,
        p.j.f.pm,
        p.j.f.dinheiro,
        p.j.f.campanha.prosperidade()
    );
}

#[test]
fn caminhar_pelos_tres_corredores_de_amida() {
    // Ensaios isolados na entrada. A partida contínua usa o sorteio normal.
    let mut p = Percurso::iniciar();
    for (sorte, alvo) in [(2, 68), (1, 69), (3, 70)] {
        p.j.f.campanha = serde_json::from_value(serde_json::json!({"sorte":sorte})).unwrap();
        let a = p.ilha.area(17).unwrap();
        // Usar o ponto de chegada da rota, 12 px acima do início genérico.
        let entrada = p
            .ilha
            .area(16)
            .unwrap()
            .saidas
            .iter()
            .find(|s| s.gatilho == 110 && s.destino == 17)
            .unwrap()
            .chegada;
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(entrada)).unwrap();
        p.campo(0, 0.30);
        p.falas(3);
        p.campo(0, 0.26);
        assert_eq!(p.j.f.campanha.alvo_amida(), Some(alvo));
        seguir_corredores(&mut p, false);
        assert_eq!(p.j.f.campanha.prosperidade(), 2);
    }
}

#[test]
fn voltar_do_bosque_sem_repetir_a_travessia() {
    let mut p = Percurso::iniciar();
    // Caso isolado após a adesão de Centarumon. Caminhar de volta à
    // selva deve ser possível sem confirmar uma segunda passagem.
    p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[236]})).unwrap();
    let a = p.ilha.area(79).unwrap();
    let saida = a
        .saidas
        .iter()
        .find(|s| s.destino == 17 && s.gatilho == 110)
        .unwrap();
    p.cena = Passeio::abrir(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        a,
        Some((saida.x, saida.y)),
    )
    .unwrap();
    p.campo(0, 0.3);
    p.campo(OK, DT);
    for _ in 0..3 {
        p.campo(0, 0.26);
    }
    assert_eq!(p.cena.id, 17, "voltou automaticamente ao Bosque");
    assert_eq!(Some(p.cena.p), p.ilha.area(17).unwrap().spawn(1));
    p.andar(&[(BAIXO, 16.)]);
    assert_eq!(p.cena.id, 17);
}

fn foto_conversa(p: &mut Percurso, nome: &str) {
    p.t.px.copy_from_slice(&p.cena.fundo);
    interface::conversa(&mut p.t, &p.j);
    p.foto(nome);
}

// Como no laço da janela, atualizar a geometria e depois o painel
// nos quadros cujo gesto ou elenco mudou durante uma fala.
fn foto_de_cena(p: &mut Percurso, nome: &str) {
    assert_eq!(p.j.modo, Modo::Conversa);
    assert!(!p.cena.quadro(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        &p.ilha,
        &mut p.t,
        &p.atores,
        &mut p.j,
        tecla(0),
        0.
    ));
    foto_conversa(p, nome);
}

fn recrutar_unimon(p: &mut Percurso) {
    // Usar o destino que Passeio::porta decidiu. Nas duas entradas da
    // clínica e na volta do Bosque ele difere da ligação estática do Atlas.
    fn passar(p: &mut Percurso, destino: usize, pos: (f32, f32)) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, destino);
        assert!((p.cena.p.0 - pos.0).hypot(p.cena.p.1 - pos.1) < 0.01);
    }

    assert_eq!(p.cena.id, 79);
    assert_eq!(Some(p.cena.p), p.ilha.area(79).unwrap().spawn(0));
    assert_eq!(p.j.f.campanha.prosperidade(), 6);
    assert!(p.j.f.campanha.objetivo().contains("clínica"));
    let erros = p.j.f.criacao.erros;
    let dia = p.j.f.dia;
    let saldo = p.j.f.dinheiro;
    let bandagens = bolsa::quantidade(&p.j.f, 13);
    assert_eq!((saldo, p.j.f.comida), (2200, 0));

    // A chegada estática de 79/110 cairia em 72, o retorno automático
    // ao Bosque. A saída do roteiro tem de entregar o jogador fora dela.
    p.andar(&[(ESQ, 56.)]);
    let volta = p.ilha.area(17).unwrap().spawn(1).unwrap();
    passar(p, 17, volta);
    assert!(p.j.f.campanha.alvo_amida().is_none());
    p.andar(&[(BAIXO, 664.)]);
    p.cruzar(110, 16);
    p.andar(&[(DIR, 16.), (BAIXO, 536.), (ESQ, 328.)]);
    p.cruzar(111, 12);
    p.andar(&[
        (CIMA, 8.),
        (ESQ, 312.),
        (BAIXO, 32.),
        (ESQ, 464.),
        (CIMA, 72.),
        (ESQ, 168.),
        (CIMA, 16.),
    ]);
    p.cruzar(111, 11);
    p.andar(&[(ESQ, 368.), (CIMA, 160.)]);
    p.cruzar(110, 9);
    p.andar(&[(BAIXO, 32.), (ESQ, 560.), (CIMA, 56.)]);
    p.cruzar(52, 180);
    p.andar(&[(ESQ, 248.), (CIMA, 124.), (ESQ, 200.)]);

    // Repor a comida na banca de Betamon. Usar só o que Agumon pedir,
    // com uma segunda porção disponível para o percurso do dia seguinte.
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Loja);
    for b in [BAIXO, BAIXO, OK, OK, VOLTAR] {
        p.atualizar(b, DT);
    }
    assert_eq!((p.j.f.comida, p.j.f.dinheiro), (2, saldo - 100));
    println!(
        "Chegada à banca, dia {} minuto {:.2}, refeição pendente {}, erros {}",
        p.j.f.dia,
        p.j.f.minutos,
        p.j.f.pede_comida(),
        p.j.f.criacao.erros
    );
    while p.j.f.pede_comida() {
        dar_carne(p);
    }
    // O cansaço dos duelos pode adiantar o sono. Esperar em campo
    // somente até a janela natural do parceiro, sem mudar o relógio.
    for _ in 0..24 {
        if p.j.f.sono() {
            break;
        }
        p.campo(0, 5.);
    }
    assert!(
        p.j.f.sono() && !p.j.f.banheiro(),
        "hora {:.2}, sono {}, banheiro {}",
        p.j.f.minutos,
        p.j.f.sono(),
        p.j.f.banheiro()
    );
    let acordar = p.j.f.horario_sono().unwrap().1;
    original::abrir_menu(&mut p.j);
    for b in [BAIXO, ESQ, OK, BAIXO] {
        p.atualizar(b, DT);
    }
    // Conferir a segunda opção, Dormir, antes de X. Não usar cartão.
    assert_eq!(p.j.pc.tela, Pagina::Dormir);
    assert_eq!(p.j.escolha, 1);
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!((p.j.f.dia, p.j.f.minutos as u32), (dia + 1, acordar));
    assert!(!p.j.pc.salva());

    // Entrar pela fachada nova, dar a volta no balcão e falar com o
    // próprio Centarumon. A primeira consulta libera o encontro de MIHA05.
    p.andar(&[(BAIXO, 312.), (ESQ, 64.)]);
    p.foto("clinica-entrada");
    let chegada = p.ilha.area(213).unwrap().spawn(0).unwrap();
    passar(p, 213, chegada);
    p.andar(&[
        (ESQ, 280.),
        (BAIXO, 80.),
        (DIR, 8.),
        (BAIXO, 144.),
        (DIR, 184.),
    ]);
    assert!(p.j.f.campanha.objetivo().contains("clínica"));
    p.campo(OK, DT);
    assert!(p.j.f.campanha.objetivo().contains("Unimon"));
    assert_eq!(p.j.pc.consulta, crate::clinica::Consulta::Atendimento);
    for _ in 0..2 {
        p.atualizar(OK, DT);
    }
    foto_conversa(p, "clinica-consulta");
    p.atualizar(BAIXO, DT);
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.consulta, crate::clinica::Consulta::Farmacia);
    foto_conversa(p, "clinica-farmacia");
    p.atualizar(OK, DT);
    assert_eq!(p.j.f.dinheiro, saldo - 500);
    assert_eq!(bolsa::quantidade(&p.j.f, 13), bandagens + 1);
    p.atualizar(OK, DT);
    p.atualizar(COMPARAR, DT);
    // Na saída, Centarumon pode dar mais uma dica conforme o sorteio.
    for _ in 0..2 {
        if p.j.modo == Modo::Conversa {
            p.atualizar(OK, DT);
        }
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    p.andar(&[
        (ESQ, 184.),
        (CIMA, 144.),
        (ESQ, 8.),
        (CIMA, 72.),
        (DIR, 320.),
    ]);
    passar(p, 180, campanha::praca());

    // Voltar ao primeiro campo de Agumon, atravessar a mata a noroeste
    // e passar pelos dois Goburimon do Monte Panorama pelo lado leste.
    p.andar(&[(CIMA, 216.), (ESQ, 232.)]);
    p.cruzar(51, 109);
    p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
    p.cruzar(52, 111);
    p.andar(&[(CIMA, 32.), (ESQ, 528.), (CIMA, 96.), (ESQ, 24.)]);
    p.cruzar(111, 18);
    p.andar(&[
        (CIMA, 152.),
        (DIR, 144.),
        (CIMA, 72.),
        (ESQ, 8.),
        (CIMA, 32.),
        (ESQ, 88.),
        (CIMA, 192.),
        (ESQ, 144.),
        (CIMA, 32.),
        (ESQ, 8.),
        (CIMA, 152.),
        (DIR, 168.),
        (CIMA, 64.),
    ]);
    p.cruzar(111, 233);
    p.andar(&[(CIMA, 240.), (DIR, 16.)]);
    if p.j.f.pede_comida() {
        dar_carne(p);
    }
    p.campo(OK, DT);
    assert_eq!(p.j.pc.feira, crate::feira::Etapa::Socorrer);
    foto_conversa(p, "unimon-ferido");
    for _ in 0..4 {
        p.atualizar(OK, DT);
    }
    assert_eq!(p.j.pc.feira, crate::feira::Etapa::Curativo);
    // A lista de ofertas usa a ordem da mochila, omitindo os espaços.
    let pos =
        p.j.f
            .ordem_itens
            .iter()
            .copied()
            .filter(|&id| id != 255 && bolsa::quantidade(&p.j.f, id) > 0)
            .position(|id| id == 13)
            .unwrap();
    for _ in 0..pos {
        p.atualizar(BAIXO, DT);
    }
    assert_eq!(p.j.escolha, pos);
    foto_conversa(p, "unimon-bandagem");
    assert!(!p.j.f.campanha.recrutou(33));
    p.atualizar(OK, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, 13), bandagens);
    p.falas(8);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(33) && c.recrutou(153));
    assert_eq!((c.cidade().len(), c.prosperidade()), (6, 8));
    assert!(c.objetivo().contains("Gabumon"));
    assert_eq!(p.j.f.dinheiro, saldo - 500);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.pc.salva());
    println!(
        "Unimon no dia {}: {} PV, {} PM, {} Bits, prosperidade 8",
        p.j.f.dia, p.j.f.pv, p.j.f.pm, p.j.f.dinheiro
    );
}

#[test]
fn gabumon_espera_o_fim_da_fala_antes_do_duelo() {
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(120).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, None).unwrap();
    let mut atores = Vec::new();
    p.j.f.campanha.povoar_hora(120, 12, &mut atores);
    let n = *atores.iter().find(|n| n.id == 139).unwrap();
    assert!(original::encontro(&mut p.j, 120, n, false));
    assert_eq!(p.j.modo, Modo::Conversa);
    assert_eq!(p.j.fala, "...!");
    assert!(p.j.pc.resposta.is_none());
    p.atualizar(0, DT);
    assert!(p.j.luta.is_none());
    p.atualizar(OK, DT);
    let duelo = p.j.luta.as_ref().unwrap();
    assert_eq!(duelo.oponentes().len(), 1);
    assert_eq!((duelo.ativo().id, duelo.ativo().max), (139, 2000));
    assert!(!p.j.f.campanha.recrutou(17));
    assert!(campanha::abertura_duelo(209, 139).is_none());
    assert!(campanha::abertura_duelo(143, 139).is_none());
}

#[test]
fn tres_choques_de_elecmon_sem_nocaute() {
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(71).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, None).unwrap();
    let mut atores = Vec::new();
    p.j.f.campanha.povoar_hora(71, 12, &mut atores);
    let n = *atores.iter().find(|n| n.id == 140).unwrap();
    let inicio = p.j.f.campanha.clone();
    for (max, pv, apos) in [(803, 803, [643, 483, 323]), (800, 160, [1, 1, 1])] {
        p.j.f.campanha = inicio.clone();
        p.j.f.max = max;
        p.j.f.pv = pv;
        for (i, esperado) in apos.into_iter().enumerate() {
            assert!(original::encontro(&mut p.j, 71, n, false));
            assert_eq!(p.j.f.pv, esperado);
            p.falas(if i == 2 { 6 } else { 1 });
            assert_eq!(p.j.f.pv, esperado);
            assert_eq!(p.j.f.campanha.recrutou(18), i == 2);
        }
        assert!(!original::encontro(&mut p.j, 71, n, false));
        assert_eq!(p.j.f.pv, apos[2]);
        assert_eq!(p.j.f.campanha.prosperidade(), 1);
    }
}

fn comer(p: &mut Percurso) {
    if !p.j.f.pede_comida() {
        return;
    }
    if p.j.f.comida > 0 {
        dar_carne(p);
    }
    if !p.j.f.pede_comida() {
        return;
    }
    // Se faltou carne comum, recorrer à colheita de Palmon.
    let n = bolsa::quantidade(&p.j.f, 39);
    assert!(n > 0);
    original::abrir_menu(&mut p.j);
    p.atualizar(OK, DT);
    let pos = p.j.f.ordem_itens.iter().position(|&id| id == 39).unwrap();
    for _ in 0..pos / 2 {
        p.atualizar(BAIXO, DT);
    }
    if pos % 2 == 1 {
        p.atualizar(DIR, DT);
    }
    assert_eq!(p.j.escolha, pos);
    for b in [OK, OK, VOLTAR, 0, VOLTAR] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(bolsa::quantidade(&p.j.f, 39), n - 1);
    assert!(!p.j.f.pede_comida());
}

fn recrutar_gabumon(p: &mut Percurso) {
    fn passagem_loja(p: &mut Percurso, destino: usize) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, destino);
    }

    assert_eq!(p.cena.id, 233);
    assert_eq!(p.j.f.campanha.prosperidade(), 8);
    assert!(p.j.f.campanha.recrutou(33) && p.j.f.campanha.loja());
    assert!(!p.j.f.campanha.banca() && !p.j.f.campanha.recrutou(17));
    assert_eq!(p.j.f.dinheiro, 1700);
    let erros = p.j.f.criacao.erros;
    let atributos = p.j.f.criacao.atributos;

    // Voltar da trilha de Unimon pela passagem sul, ainda de madrugada.
    p.andar(&[(ESQ, 40.), (BAIXO, 280.)]);
    p.cruzar(110, 18);
    if p.j.f.pede_comida() && p.j.f.comida > 0 {
        dar_carne(p);
    }
    p.andar(&[
        (BAIXO, 32.),
        (ESQ, 168.),
        (BAIXO, 176.),
        (DIR, 32.),
        (BAIXO, 120.),
        (DIR, 200.),
        (BAIXO, 104.),
        (DIR, 8.),
        (BAIXO, 72.),
        (ESQ, 136.),
        (BAIXO, 192.),
    ]);
    p.cruzar(110, 111);
    p.andar(&[(BAIXO, 80.), (DIR, 520.)]);
    p.cruzar(110, 109);
    p.andar(&[(CIMA, 88.), (DIR, 392.), (CIMA, 336.), (DIR, 168.)]);
    p.cruzar(51, 180);
    p.andar(&[(DIR, 288.), (CIMA, 208.), (DIR, 64.)]);
    p.cruzar(52, 204);

    // O prazo do banheiro continua de onde parou na noite anterior.
    p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
    for _ in 0..24 {
        if p.j.f.banheiro() {
            break;
        }
        p.campo(0, 2.);
    }
    assert!(p.j.f.banheiro(), "relógio {}", p.j.f.minutos);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Banheiro");
    foto_conversa(p, "banheiro-dia2");
    p.falas(1);
    assert!(!p.j.f.banheiro());
    println!(
        "Banheiro, dia {} minuto {:.2}, erros {}",
        p.j.f.dia, p.j.f.minutos, p.j.f.criacao.erros
    );
    p.andar(&[
        (DIR, 360.),
        (CIMA, 208.),
        (ESQ, 128.),
        (CIMA, 68.),
        (ESQ, 8.),
    ]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Palmon");
    assert_eq!(p.j.f.colheu, p.j.f.dia);
    foto_conversa(p, "horta-dia2");
    println!(
        "Horta, dia {} minuto {:.2}, porções {}",
        p.j.f.dia,
        p.j.f.minutos,
        bolsa::quantidade(&p.j.f, 39)
    );
    assert!(matches!(bolsa::quantidade(&p.j.f, 39), 3 | 5));
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    comer(p);
    p.andar(&[
        (DIR, 24.),
        (BAIXO, 68.),
        (DIR, 112.),
        (BAIXO, 360.),
        (ESQ, 32.),
    ]);
    p.cruzar(51, 180);

    // Voltar à nova loja de Unimon. A primeira conversa é a apresentação.
    p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
    passagem_loja(p, 216);
    p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Unimon");
    p.falas(1);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Loja);
    let curas = bolsa::quantidade(&p.j.f, 0);
    let discos = bolsa::quantidade(&p.j.f, 4);
    for _ in 0..17 {
        p.atualizar(OK, DT);
    }
    p.atualizar(VOLTAR, DT);
    assert_eq!(p.j.f.dinheiro, 0);
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + 17);
    assert_eq!(bolsa::quantidade(&p.j.f, 4), discos);
    println!(
        "Loja de Unimon, dia {} minuto {:.2}, {} Bits, {} curas e {} discos de PM",
        p.j.f.dia,
        p.j.f.minutos,
        p.j.f.dinheiro,
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4)
    );
    p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
    passagem_loja(p, 180);

    // Refazer a trilha até a bifurcação da savana.
    p.andar(&[(ESQ, 232.), (BAIXO, 24.)]);
    p.cruzar(51, 109);
    // Com 805 PV um golpe forte de Gabumon pode derrubar o parceiro de uma vez.
    // Entrar pela trilha sul da Academia. Usar só os treinos normais.
    fn treino(p: &mut Percurso, posto: usize) {
        let hora = p.j.f.minutos;
        p.campo(OK, DT);
        assert_eq!(p.j.pc.tela, Pagina::Treino);
        assert_eq!(p.j.pc.posto, posto);
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.tela, Pagina::Sessao);
        p.atualizar(OK, DT);
        assert!((p.j.f.minutos - hora - 60.).abs() < 0.1);
        foto_conversa(p, &format!("academia-posto-{posto}"));
        println!(
            "Treino {posto}, dia {} minuto {:.2}, {} PV, {}, erros {}",
            p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.fala, p.j.f.criacao.erros
        );
        p.falas(1);
        comer(p);
    }
    p.andar(&[(ESQ, 248.), (CIMA, 184.), (DIR, 8.)]);
    p.cruzar(110, 112);
    p.andar(&[(CIMA, 120.), (ESQ, 136.)]);
    comer(p);
    treino(p, 3);
    p.andar(&[(DIR, 176.), (CIMA, 128.)]);
    let sessoes = 2;
    for _ in 0..sessoes {treino(p, 1);}
    p.andar(&[(ESQ, 96.), (BAIXO, 352.)]);
    p.cruzar(110, 109);
    p.andar(&[(ESQ, 80.), (BAIXO, 480.), (ESQ, 248.), (BAIXO, 88.)]);
    p.cruzar(52, 111);
    p.andar(&[(CIMA, 32.), (ESQ, 528.), (CIMA, 96.), (ESQ, 24.)]);
    p.cruzar(111, 18);
    p.andar(&[
        (CIMA, 152.),
        (DIR, 144.),
        (CIMA, 72.),
        (ESQ, 8.),
        (CIMA, 32.),
        (ESQ, 88.),
        (CIMA, 192.),
        (ESQ, 144.),
        (CIMA, 32.),
        (ESQ, 8.),
        (CIMA, 152.),
        (DIR, 168.),
        (CIMA, 64.),
    ]);
    p.cruzar(111, 233);
    p.andar(&[(ESQ, 64.), (CIMA, 432.)]);
    p.cruzar(112, 19);
    p.andar(&[(ESQ, 392.)]);
    p.cruzar(110, 20);
    comer(p);
    // A passagem entre Gotsumon e Goburimon é muito estreita.
    p.andar(&[
        (BAIXO, 32.),
        (ESQ, 5.),
        (BAIXO, 6.),
        (ESQ, 3.),
        (BAIXO, 6.),
        (ESQ, 2.),
        (BAIXO, 572.),
        (ESQ, 134.),
    ]);
    p.cruzar(51, 22);
    p.andar(&[
        (ESQ, 120.),
        (BAIXO, 128.),
        (ESQ, 112.),
        (BAIXO, 8.),
        (ESQ, 16.),
        (BAIXO, 8.),
        (ESQ, 288.),
        (CIMA, 168.),
        (ESQ, 48.),
    ]);
    p.cruzar(111, 69);
    p.andar(&[(CIMA, 16.), (DIR, 528.)]);
    p.cruzar(111, 74);
    p.andar(&[(DIR, 400.), (CIMA, 368.), (DIR, 56.)]);
    p.cruzar(111, 76);

    // Não saltar as duas faixas estreitas do resgate de Patamon.
    p.andar(&[(DIR, 40.), (CIMA, 376.)]);
    assert_eq!(p.ilha.area(76).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    println!(
        "Leomon, dia {} minuto {:.2}, {} PV e {} PM",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );
    for i in 0..=10 {
        let foto = match i {
            0 => Some("leomon-resgate"),
            3 => Some("leomon-intervencao"),
            6 => Some("leomon-socorro"),
            _ => None,
        };
        pagina_leomon(p, campanha::CenaLeomon::Resgate, i, foto);
    }
    retomar_leomon(p, (300.663, 298.363));
    assert!(p.j.f.campanha.flag(196));
    // A marcha do herói termina ao norte das duas faixas. Passar
    // pela 52 e voltar à saída sem repetir o resgate da 51.
    p.andar(&[(BAIXO, 16.)]);
    assert_eq!(p.ilha.area(76).unwrap().celula(p.cena.p.0, p.cena.p.1), 52);
    p.andar(&[(CIMA, 288.)]);
    p.cruzar(112, 77);
    p.andar(&[(ESQ, 104.), (CIMA, 384.), (DIR, 32.), (CIMA, 200.)]);
    p.cruzar(113, 138);
    p.andar(&[(CIMA, 280.), (ESQ, 368.), (CIMA, 288.), (ESQ, 96.)]);
    p.cruzar(111, 139);
    // Desviar das duas barreiras da vila dos Gekomon e do ponto de
    // Otamamon. A porta 112 de MIST01 não participa do sorteio da névoa.
    assert!(!p.j.f.campanha.vila_gekomon());
    p.andar(&[
        (CIMA, 88.),
        (ESQ, 312.),
        (CIMA, 392.),
        (DIR, 8.),
        (CIMA, 24.),
        (DIR, 296.),
        (CIMA, 192.),
    ]);
    p.cruzar(112, 115);
    assert!(p.j.f.campanha.nevoa_densa());
    p.andar(&[
        (DIR, 8.),
        (CIMA, 528.),
        (ESQ, 208.),
        (CIMA, 104.),
        (ESQ, 16.),
    ]);
    p.cruzar(112, 120);
    comer(p);
    p.andar(&[(ESQ, 208.), (CIMA, 152.), (ESQ, 32.)]);
    let mut esperados = atributos;
    esperados[0] += 80*sessoes;
    esperados[2] += 8 + 2*sessoes;
    esperados[4] += 2;
    assert_eq!(p.j.f.criacao.atributos, esperados);
    assert!(!p.j.f.campanha.recrutou(139));
    p.foto("gabumon-na-nevoa");
    println!(
        "Mirante, dia {} minuto {:.2}, {} PV e {} PM",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );

    p.duelo(139, 2000, 1000, 10);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(17) && c.recrutou(139));
    assert_eq!((c.cidade().len(), c.prosperidade()), (7, 9));
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.pc.salva());
    println!(
        "Gabumon, dia {}: {} PV, {} PM, {} Bits, {} curas, {} discos de PM e prosperidade 9",
        p.j.f.dia,
        p.j.f.pv,
        p.j.f.pm,
        p.j.f.dinheiro,
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4)
    );
}

fn recrutar_sukamon(p: &mut Percurso) {
    let erros = p.j.f.criacao.erros;
    assert_eq!(p.cena.id, 120);
    assert!(!p.j.f.campanha.tem_vara_velha());
    assert!(!p.j.f.campanha.recrutou(39));
    let saldo = p.j.f.dinheiro;
    // Voltar pela bifurcação do pântano sem a passagem da vila de Gekomon.
    p.andar(&[(DIR, 104.), (BAIXO, 144.), (DIR, 256.), (BAIXO, 56.)]);
    p.cruzar(110, 115);
    p.andar(&[(BAIXO, 72.), (DIR, 176.), (BAIXO, 568.), (ESQ, 80.)]);
    p.cruzar(110, 139);
    p.andar(&[
        (ESQ, 120.),
        (BAIXO, 168.),
        (ESQ, 184.),
        (BAIXO, 392.),
        (DIR, 352.),
        (BAIXO, 88.),
    ]);
    p.cruzar(110, 138);
    p.andar(&[(DIR, 112.), (BAIXO, 248.), (DIR, 408.), (BAIXO, 304.)]);
    p.cruzar(110, 77);
    p.andar(&[(BAIXO, 240.), (ESQ, 184.)]);
    p.cruzar(114, 164);
    p.andar(&[
        (DIR, 24.),
        (CIMA, 296.),
        (DIR, 160.),
        (CIMA, 120.),
        (DIR, 64.),
        (CIMA, 376.),
        (DIR, 64.),
        (CIMA, 24.),
    ]);
    p.cruzar(111, 165);
    // A vara está na faixa 51 de GOMI02. O recrutamento é outro evento.
    p.andar(&[(CIMA, 160.), (ESQ, 64.)]);
    assert!(p.j.fala.contains("Vara antiga"));
    foto_conversa(p, "vara-antiga");
    p.falas(1);
    assert!(p.j.f.campanha.tem_vara_velha());
    assert_eq!(p.j.f.campanha.prosperidade(), 9);
    p.andar(&[(DIR, 104.), (CIMA, 344.)]);
    p.campo(OK, DT);
    assert!(p.j.fala.contains("cidade?"));
    foto_conversa(p, "sukamon");
    p.falas(3);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(39));
    assert_eq!((c.cidade().len(), c.prosperidade()), (8, 10));
    assert_eq!(saldo, p.j.f.dinheiro);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.pc.salva());
    println!(
        "Sukamon, dia {} minuto {:.2}, {} PV, {} PM, {} Bits, Vara antiga e prosperidade 10",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm, p.j.f.dinheiro
    );
}

fn recrutar_elecmon(p: &mut Percurso) {
    assert_eq!(p.cena.id, 165);
    assert!(p.j.f.campanha.tem_vara_velha() && p.j.f.campanha.recrutou(39));
    assert!(!p.j.f.campanha.recrutou(18));
    let erros = p.j.f.criacao.erros;
    let saldo = p.j.f.dinheiro;
    let pm = p.j.f.pm;
    let curas = bolsa::quantidade(&p.j.f, 0);

    // Descer a sucata pelo lado oeste dos três inimigos de GOMI01.
    p.andar(&[(BAIXO, 544.), (ESQ, 32.)]);
    p.cruzar(110, 164);
    p.andar(&[
        (ESQ, 48.),
        (BAIXO, 192.),
        (ESQ, 32.),
        (BAIXO, 216.),
        (ESQ, 160.),
        (BAIXO, 432.),
        (ESQ, 64.),
    ]);
    p.cruzar(110, 77);
    p.andar(&[(BAIXO, 144.), (ESQ, 368.)]);
    p.cruzar(112, 72);
    // Patamon fica ao norte deste trecho.
    p.andar(&[(ESQ, 632.), (CIMA, 144.), (ESQ, 56.)]);
    p.cruzar(110, 71);
    p.andar(&[(ESQ, 184.), (BAIXO, 64.)]);

    // GIAS02, evento 5. Três interações distintas, cada choque custa
    // 20% dos PV máximos e só o último contato conclui o recrutamento.
    let inicio = p.j.f.pv;
    for i in 1..=3 {
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Conversa);
        let apos = (inicio - i * (p.j.f.max / 5)).max(1);
        assert_eq!(p.j.f.pv, apos);
        if i == 1 {
            assert!(p.j.fala.contains("choque"));
            foto_conversa(p, "elecmon-choque");
        } else if i == 3 {
            foto_conversa(p, "elecmon-coragem");
        }
        p.falas(if i == 3 { 6 } else { 1 });
        assert_eq!(p.j.f.pv, apos);
        assert_eq!(p.j.f.campanha.recrutou(18), i == 3);
    }
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (9, 11));
    println!(
        "Elecmon, dia {} minuto {:.2}, {} PV, {} PM e prosperidade 11",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );

    // Sair pelo nordeste sem tocar nos inimigos que retornam em GIAS02.
    p.andar(&[(CIMA, 48.), (DIR, 216.)]);
    p.cruzar(111, 72);
    p.andar(&[(DIR, 56.), (BAIXO, 136.), (DIR, 640.)]);
    p.cruzar(112, 77);
    p.andar(&[(CIMA, 64.), (DIR, 136.)]);
    assert_eq!(p.ilha.area(77).unwrap().celula(p.cena.p.0, p.cena.p.1), 120);

    // Aguardar a necessidade em campo. A refeição das 13h pode vir
    // primeiro e adianta o relógio do banheiro em dez minutos.
    for _ in 0..50 {
        comer(p);
        if p.j.f.banheiro() {
            break;
        }
        p.campo(0, 2.);
    }
    assert!(p.j.f.banheiro(), "minuto {}", p.j.f.minutos);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Banheiro");
    assert!(p.j.fala.contains("aliviado"));
    foto_conversa(p, "banheiro-savana");
    p.falas(1);
    assert!(!p.j.f.banheiro() && !p.j.f.pede_comida() && !p.j.f.sono());
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!((p.j.f.dinheiro, p.j.f.pm), (saldo, pm));
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas);
    assert!(!p.j.pc.salva());
    println!(
        "Savana, dia {} minuto {:.2}, {} PV, {} curas, {} carnes grandes, {} erros",
        p.j.f.dia,
        p.j.f.minutos,
        p.j.f.pv,
        curas,
        bolsa::quantidade(&p.j.f, 39),
        erros
    );
}

fn recrutar_biyomon(p: &mut Percurso) {
    assert_eq!(p.cena.id, 77);
    assert!(p.j.f.campanha.recrutou(18));
    assert!(!p.j.f.campanha.recrutou(45));
    let erros = p.j.f.criacao.erros;
    let antes = (p.j.f.pv, p.j.f.pm, p.j.f.dinheiro);

    // Do banheiro, contornar o inimigo a leste e seguir ao sul.
    p.andar(&[(DIR, 40.), (BAIXO, 328.), (ESQ, 64.)]);
    p.cruzar(111, 73);
    p.andar(&[(CIMA, 80.), (ESQ, 432.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.fala, "Quem é?");
    foto_conversa(p, "biyomon-fuga");
    p.falas(3);
    p.andar(&[(DIR, 72.), (BAIXO, 208.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.fala, "Aqui estou de novo.");
    p.falas(4);
    assert!(!p.j.f.campanha.recrutou(45));

    // Ao fugir da segunda conversa, Biyomon deixa livre a zona 52.
    // Em caso de erro o sorteio mandou a ave para outro canto. Atravessar
    // a faixa 62 permite esperar de novo na 52, sem alterar a sorte.
    let mut tentativas = 0;
    while !p.j.f.campanha.recrutou(45) {
        assert!(
            tentativas < 80,
            "Biyomon não chegou ao canto em 80 tentativas"
        );
        tentativas += 1;
        assert_eq!(p.ilha.area(73).unwrap().celula(p.cena.p.0, p.cena.p.1), 52);
        p.campo(OK, DT);
        assert!(p.j.fala.contains("espante Biyomon"));
        if p.j.f.campanha.recrutou(45) {
            p.atualizar(OK, DT);
            assert!(p.j.fala.contains("emboscada deu certo"));
            foto_conversa(p, "biyomon-emboscada");
            for i in 0..8 {
                assert!(p.j.f.campanha.interlocutor_presente());
                if i == 5 {
                    assert!(p.j.fala.contains("explicar tudo"));
                }
                if i == 7 {
                    assert_eq!(p.j.fala, "Vou para a cidade.");
                }
                p.atualizar(OK, DT);
            }
            assert!(!p.j.f.campanha.interlocutor_presente());
            assert!(p.j.fala.contains("Biyomon entrou"));
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(p, "biyomon-anuncio");
            p.falas(1);
        } else {
            p.atualizar(OK, DT);
            assert!(p.j.fala.contains("lugar errado"));
            p.falas(1);
            p.andar(&[(CIMA, 8.)]);
            assert_eq!(p.ilha.area(73).unwrap().celula(p.cena.p.0, p.cena.p.1), 62);
            p.andar(&[(BAIXO, 8.)]);
        }
    }
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (10, 12));
    assert_eq!((p.j.f.pv, p.j.f.pm, p.j.f.dinheiro), antes);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.pc.salva());
    println!(
        "Biyomon, dia {} minuto {:.2}, {} tentativas, {} PV, {} PM e prosperidade 12",
        p.j.f.dia, p.j.f.minutos, tentativas, p.j.f.pv, p.j.f.pm
    );
}

fn recrutar_coelamon(p: &mut Percurso) {
    assert_eq!((p.cena.id, p.j.f.dia), (73, 2));
    assert!(p.j.f.campanha.recrutou(45) && p.j.f.campanha.ponte_floresta());
    assert!(!p.j.f.campanha.recrutou(49));
    assert_eq!(p.j.f.colheu, p.j.f.dia);
    let erros = p.j.f.criacao.erros;
    let saldo = p.j.f.dinheiro;
    let curas = bolsa::quantidade(&p.j.f, 0);

    // Saída leste de GIAS04 após a espera no canto 52. A passagem
    // norte está livre enquanto a dupla deixa a savana.
    p.andar(&[(CIMA, 120.), (DIR, 400.)]);
    p.cruzar(111, 77);
    p.andar(&[(CIMA, 104.), (DIR, 456.), (BAIXO, 8.)]);
    p.cruzar(110, 76);
    p.andar(&[(BAIXO, 136.), (ESQ, 296.)]);
    p.cruzar(111, 78);
    // O resgate de Patamon abriu a conversa com Leomon. A tabuleta
    // continua no santuário, portanto não há recrutamento nesta visita.
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 0);
    p.andar(&[(ESQ, 392.), (CIMA, 390.)]);
    assert_eq!(p.ilha.area(78).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    for i in 0..=7 {
        let foto = (i == 0).then_some("leomon-convite");
        pagina_leomon(p, campanha::CenaLeomon::Convite, i, foto);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.f.campanha.flag(189));
    assert!(!p.j.f.campanha.recrutou(48));
    assert_eq!(p.j.f.campanha.prosperidade(), 12);
    p.andar(&[(BAIXO, 414.), (DIR, 424.)]);
    p.cruzar(110, 76);
    p.andar(&[(DIR, 272.), (BAIXO, 568.)]);
    p.cruzar(110, 74);
    p.andar(&[(ESQ, 160.), (BAIXO, 360.), (ESQ, 344.)]);
    p.cruzar(110, 69);
    p.andar(&[(ESQ, 456.), (BAIXO, 48.)]);
    p.cruzar(51, 22);
    p.andar(&[
        (DIR, 24.),
        (BAIXO, 136.),
        (DIR, 288.),
        (CIMA, 8.),
        (DIR, 16.),
        (CIMA, 8.),
        (DIR, 168.),
        (CIMA, 152.),
        (DIR, 104.),
    ]);
    p.cruzar(110, 20);
    // Contornar a dupla de Gotsumon e Goburimon em sentido contrário.
    p.andar(&[
        (DIR, 80.),
        (CIMA, 577.),
        (DIR, 2.),
        (CIMA, 6.),
        (DIR, 3.),
        (CIMA, 6.),
        (DIR, 5.),
        (CIMA, 72.),
    ]);
    p.cruzar(110, 19);
    p.andar(&[(DIR, 328.), (BAIXO, 16.)]);
    p.cruzar(112, 233);
    p.andar(&[(DIR, 40.), (BAIXO, 432.)]);
    p.cruzar(110, 18);
    p.andar(&[
        (BAIXO, 32.),
        (ESQ, 168.),
        (BAIXO, 176.),
        (DIR, 32.),
        (BAIXO, 120.),
        (DIR, 200.),
        (BAIXO, 104.),
        (DIR, 8.),
        (BAIXO, 72.),
        (ESQ, 136.),
        (BAIXO, 192.),
    ]);
    p.cruzar(110, 111);
    p.andar(&[(BAIXO, 32.), (DIR, 176.), (BAIXO, 592.)]);
    p.cruzar(113, 0);
    p.andar(&[(BAIXO, 240.), (DIR, 544.), (BAIXO, 64.)]);
    p.cruzar(113, 1);
    p.andar(&[(BAIXO, 40.), (DIR, 672.), (BAIXO, 152.), (DIR, 152.)]);
    p.cruzar(112, 4);
    p.andar(&[(BAIXO, 144.), (DIR, 48.)]);
    p.cruzar(111, 5);
    p.andar(&[(BAIXO, 88.), (DIR, 184.)]);
    p.campo(0, DT);
    assert_eq!(p.ilha.area(5).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    assert!(p
        .j
        .f
        .campanha
        .ponto()
        .unwrap()
        .contains("Falar com Coelamon"));
    // O evento 53 de TROP00 já marcou o conserto da ponte. Aqui há
    // uma despedida e oito falas finais, sem embarque para a selva.
    p.campo(OK, DT);
    assert!(p.j.fala.contains("ponte foi consertada"));
    foto_conversa(p, "coelamon-ponte");
    p.falas(9);
    assert!(p.j.f.campanha.travessia().is_none());
    let c = &p.j.f.campanha;
    assert!(c.recrutou(49) && c.recrutou(32));
    assert_eq!((c.cidade().len(), c.prosperidade()), (11, 14));
    println!(
        "Coelamon, dia {} minuto {:.2}, {} PV, {} PM e prosperidade 14",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );

    // Voltar pela ponte reparada e pela passagem de Kunemon até a praça.
    p.andar(&[(ESQ, 184.), (CIMA, 128.)]);
    p.cruzar(110, 4);
    p.andar(&[(ESQ, 72.), (CIMA, 216.), (ESQ, 16.)]);
    p.cruzar(110, 1);
    p.andar(&[(CIMA, 128.), (ESQ, 224.), (CIMA, 272.), (ESQ, 80.)]);
    p.cruzar(51, 9);
    p.andar(&[(CIMA, 504.), (ESQ, 184.), (CIMA, 56.)]);
    p.cruzar(52, 180);
    p.andar(&[(ESQ, 248.), (CIMA, 240.), (ESQ, 56.)]);
    p.cruzar(52, 204);
    p.andar(&[
        (CIMA, 144.),
        (ESQ, 16.),
        (CIMA, 208.),
        (ESQ, 128.),
        (CIMA, 68.),
        (ESQ, 8.),
    ]);

    // A porção do dia 2 cobre a refeição das 17h. Avançar pelo relógio
    // de campo, inclusive se o cansaço adiantar a hora de dormir.
    for _ in 0..48 {
        comer(p);
        if p.j.f.sono() {
            break;
        }
        p.campo(0, 5.);
    }
    assert!(p.j.f.sono() && !p.j.f.banheiro() && !p.j.f.pede_comida());
    let acordar = p.j.f.horario_sono().unwrap().1;
    original::abrir_menu(&mut p.j);
    for b in [BAIXO, ESQ, OK, BAIXO] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.pc.tela, Pagina::Dormir);
    assert_eq!(p.j.escolha, 1);
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!((p.j.f.dia, p.j.f.minutos as u32), (3, acordar));
    assert_eq!(p.j.f.colheu, 2);

    // O dia virou na horta. Retirar o lote e fechar a oferta de compra.
    let pos_horta = p.cena.p;
    let antes = bolsa::quantidade(&p.j.f, 39);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Palmon");
    assert_eq!(p.j.f.colheu, 3);
    let safra = bolsa::quantidade(&p.j.f, 39) - antes;
    assert!(matches!(safra, 3 | 5));
    foto_conversa(p, "horta-dia3");
    let (_, _, elenco) = campanha::quadro_horta(&p.j, 204).unwrap();
    assert_eq!(
        elenco.iter().map(|a| a.0).collect::<Vec<_>>(),
        [p.j.f.amigo, 164, 0]
    );
    assert_eq!(p.cena.p, pos_horta);
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.cena.p, pos_horta);
    assert!(campanha::quadro_horta(&p.j, 204).is_none());
    for _ in 0..16 {
        if p.j.f.minutos >= 300. {
            break;
        }
        p.campo(0, 5.);
    }
    assert!(p.j.f.minutos >= 300.);
    comer(p);
    assert!(!p.j.f.pede_comida() && !p.j.f.sono());
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas);
    assert!(!p.j.pc.salva());
    println!(
        "Horta, dia {} minuto {:.2}, {} PV, {} PM, safra {}, {} carnes grandes e {} erros",
        p.j.f.dia,
        p.j.f.minutos,
        p.j.f.pv,
        p.j.f.pm,
        safra,
        bolsa::quantidade(&p.j.f, 39),
        erros
    );
    recrutar_bakemon(p);
    recrutar_seadramon(p);
    recrutar_kuwagamon(p);
    recrutar_patamon(p);
    recrutar_penguinmon(p);
    retornar_do_gelo(p);
    evoluir_na_academia(p);
    preparar_santuario(p);
    suprimentos_angemon(p);
    ir_ao_santuario(p);
    guardas_do_gelo(p);
    despertar_angemon(p);
    voltar_do_santuario(p);
    depois_angemon(p);
    esperar_atalho(p);
    provisoes_greymon(p);
    recrutar_kabuterimon(p);
    recrutar_tyrannomon(p);
    recrutar_birdramon(p);
    recrutar_shellmon(p);
    recrutar_whamon(p);
    recrutar_ogremon(p);
    recrutar_numemon(p);
    recrutar_andromon_e_giromon(p);
    recrutar_ninjamon(p);
    recrutar_leomon(p);
    recrutar_kokatorimon(p);
    visitar_escultor(p);
    recrutar_etemon(p);
    comprar_banana_dourada(p);
    recrutar_vademon(p);
    recrutar_monochromon(p);
    recrutar_garurumon(p);
    recrutar_vegiemon(p);
    if let Some(dir) = std::env::var_os("DW_DIAGNOSTICO_CICLO") {
        let amostra = (p.cena.id, p.cena.p, &p.j.f);
        std::fs::write(Path::new(&dir).join("apos-vegiemon.json"),
            serde_json::to_vec(&amostra).unwrap()).unwrap();
    }
    recrutar_raros(p);
    recrutar_mojyamon(p);
    recrutar_frigimon(p);
    recrutar_skullgreymon(p);
    recrutar_megadramon(p);
    recrutar_trio_do_monte(p);
    recrutar_digitamamon(p);
    if let Some(dir) = std::env::var_os("DW_DIAGNOSTICO_CICLO") {
        assert!(!p.j.pc.salva());
        let amostra = (p.cena.id, p.cena.p, &p.j.f);
        std::fs::write(Path::new(&dir).join("cume-apos-segunda-visita.json"),
            serde_json::to_vec(&amostra).unwrap()).unwrap();
    }
    renascer_e_criar_numemon(p);
    vestir_monzaemon(p);
    resgatar_hagurumon(p);
    completar_nanimon(p);
    medalha_cidade_prospera(p);
}

// Resgate com Greymon e reencontro com o mesmo parceiro após digievoluir.
// A doença vem da máquina do Bosque, a Banana foi comprada de Etemon.
fn recrutar_frigimon(p: &mut Percurso) {
    use campanha::CenaFrigimon::{self, Abrigo, Convite, Resgate};

    fn vender(p: &mut Percurso) {
        usar_no_campo(p, 22);
        cuidar_etemon(p);
        abrir_balcao_etemon(p);
        // Só três prêmios efetivamente recebidos de Mojyamon. Vender
        // uma unidade de cada na loja, à metade do preço de catálogo.
        let saldo = p.j.f.dinheiro;
        p.atualizar(DIR, DT);
        for (id, valor) in [(19, 2000), (21, 2000), (97, 2500)] {
            let antes = bolsa::quantidade(&p.j.f, id);
            let dinheiro = p.j.f.dinheiro;
            let linha = bolsa::lista(&p.j).iter().position(|&i| i == id).unwrap();
            let seta = if p.j.escolha <= linha { BAIXO } else { CIMA };
            for _ in 0..p.j.escolha.abs_diff(linha) {
                p.atualizar(seta, DT);
            }
            p.atualizar(OK, DT);
            assert_eq!(bolsa::quantidade(&p.j.f, id), antes - 1);
            assert_eq!(p.j.f.dinheiro, dinheiro + valor);
        }
        assert_eq!(p.j.f.dinheiro, saldo + 6500);
        sair_balcao_etemon(p);
        p.andar(&[(DIR, 64.), (CIMA, 153.)]);
        p.cruzar(52, 204);
    }

    // Reproduzir o embarque no Expresso, selecionando apenas destinos
    // liberados. Na praça, os prédios e serviços já são os da cidade cheia.
    fn ir_ao_bosque(p: &mut Percurso) {
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 505.), (DIR, 580. - x)]);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 207);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 205.), (DIR, 163. - x)]);
        assert!(p.j.f.campanha.flag(188));
        let saldo = p.j.f.dinheiro;
        let linha = [221, 190]
            .into_iter()
            .filter(|&i| p.j.f.campanha.flag(i))
            .count();
        p.campo(OK, DT);
        assert!(p.j.pc.voo.is_some());
        for _ in 0..linha {
            p.atualizar(BAIXO, DT);
        }
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo);
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo - 1500);
        p.falas(1);
        seguir(p, (79, 9));
        p.andar(&[(BAIXO, 94.), (ESQ, 306.), (CIMA, 62.)]);
        p.cruzar(111, 80);
        p.andar(&[(DIR, 56.), (CIMA, 312.), (ESQ, 40.), (CIMA, 28.)]);
        assert_eq!(p.ilha.area(80).unwrap().celula(p.cena.p.0, p.cena.p.1), 111);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 81);
        p.andar(&[(ESQ, 184.), (CIMA, 192.)]);
        assert_eq!(p.ilha.area(81).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
    }

    fn maquina(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        let mut compras = 0;
        while bolsa::quantidade(&p.j.f, 68) == 0 {
            assert!(
                p.j.f.dinheiro >= 2200,
                "reservar o Expresso ao gelo após {compras} compras"
            );
            assert!(bolsa::cabe_uma(&p.j.f, 68));
            cuidar_etemon(p);
            p.campo(OK, DT);
            assert_eq!(p.j.autor, "Máquina surpresa");
            p.atualizar(OK, DT);
            compras += 1;
            assert_eq!(p.j.f.dinheiro, saldo - 200 * compras);
            if bolsa::quantidade(&p.j.f, 68) > 0 {
                foto_conversa(p, "frigimon-maquina");
            }
            p.falas(1);
        }
        println!(
            "KODA02, {compras} compra(s) de 200 Bits, {} Bits no bolso",
            p.j.f.dinheiro
        );
    }

    fn seguir(p: &mut Percurso, esperado: (usize, usize)) {
        let (id, k) = p.j.f.campanha.travessia().expect("viagem de roteiro");
        assert_eq!((id, k), esperado);
        let area = p.ilha.area(id).unwrap();
        let chegada = area.spawn(k).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, area, Some(chegada)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (id, chegada));
    }

    fn esperar(p: &mut Percurso) {
        for _ in 0..1_200 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_frigimon.is_none() {
                return;
            }
            if let (Some((cena, i)), Some(m)) =
                (p.j.f.campanha.fala_frigimon(), p.j.pc.cena_frigimon)
            {
                if !m.entrada
                    && matches!((cena, i), (Resgate, 0) | (Convite, 9))
                    && std::env::var_os("DW_VIDEO_FRIGIMON").is_some()
                    && std::env::var_os("DW_FOTOS_CAMPANHA").is_some()
                {
                    let q = (m.q / (20. * DT)).round() as usize;
                    foto_de_cena(p, &format!("video-frigimon-{i}-{q:04}"));
                }
                let alvo = match (cena, i, m.entrada) {
                    (Resgate, 0, false) => Some((54., "frigimon-socorro")),
                    (Convite, 9, false) => Some((19., "frigimon-partida")),
                    _ => None,
                };
                if let Some((q, nome)) = alvo {
                    if m.q <= q && m.q + DT * 20. > q {
                        foto_de_cena(p, nome);
                    }
                }
            }
            p.atualizar(0, DT);
        }
        panic!("cena parada em {:?}", p.j.f.campanha.fala_frigimon());
    }

    fn pagina(p: &mut Percurso, cena: CenaFrigimon, i: u8) {
        esperar(p);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.f.campanha.fala_frigimon(), Some((cena, i)));
        assert!(!p.j.f.campanha.flag(223));
        if matches!(cena, Resgate | Abrigo) {
            assert!(!p.j.f.campanha.flag(133));
        }
        let nome = match (cena, i) {
            (Resgate, 1) => Some("frigimon-frio"),
            (Abrigo, 2) => Some("frigimon-abrigo"),
            (Convite, 11) => Some("frigimon-voltar-depois"),
            (Convite, 2) => Some("frigimon-reencontro"),
            (Convite, 7) => Some("frigimon-sorvetes"),
            (Convite, 10) => Some("frigimon-anuncio"),
            _ => None,
        };
        if let Some(nome) = nome {
            foto_de_cena(p, nome);
        }
        p.atualizar(OK, DT);
        esperar(p);
    }

    fn visitar(p: &mut Percurso) {
        assert_eq!(p.cena.id, 94);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 183.)]);
        assert_eq!(p.ilha.area(94).unwrap().celula(x, p.cena.p.1), 52);
        p.cruzar(52, 137);
        // Contornar o móvel pelo lado esquerdo até ficar diante de 145.
        let (x, y) = p.cena.p;
        p.andar(&[(ESQ, x - 164.), (CIMA, y - 145.5)]);
        p.campo(OK, DT);
    }

    fn banana(p: &mut Percurso) {
        assert_eq!(p.j.f.amigo, 5);
        let antes = bolsa::quantidade(&p.j.f, 109);
        assert!(antes > 0);
        original::abrir_menu(&mut p.j);
        p.atualizar(OK, DT);
        assert_eq!(p.j.modo, Modo::Bolsa);
        let pos = p.j.f.ordem_itens.iter().position(|&i| i == 109).unwrap();
        for _ in 0..pos / 2 {
            p.atualizar(BAIXO, DT);
        }
        if pos % 2 != 0 {
            p.atualizar(DIR, DT);
        }
        assert_eq!(p.j.escolha, pos);
        p.atualizar(OK, DT);
        p.atualizar(OK, DT);
        assert_eq!(p.j.modo, Modo::Evoluir);
        assert_eq!(p.j.anterior, 5);
        assert_eq!(bolsa::quantidade(&p.j.f, 109), antes - 1);
        for _ in 0..100 {
            if p.j.modo != Modo::Evoluir {
                break;
            }
            p.atualizar(0, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.amigo, 42);
        assert!(!p.j.f.equipados.is_empty());
        p.campo(0, DT);
        p.foto("frigimon-etemon");
        println!(
            "Banana dourada: Greymon → Etemon, atributos {:?}, técnicas {:?}",
            p.j.f.criacao.atributos, p.j.f.equipados
        );
    }

    assert_eq!((p.cena.id, p.j.f.amigo), (133, 5));
    assert_eq!(p.j.f.campanha.cidade().len(), 41);
    assert!(p.j.f.campanha.recrutou(52));
    assert!(!p.j.f.campanha.flag(133));
    assert_eq!(bolsa::quantidade(&p.j.f, 109), 1);
    vender(p);
    ir_ao_bosque(p);
    maquina(p);
    usar_no_campo(p, 22);
    cuidar_etemon(p);
    let saldo = p.j.f.dinheiro;
    p.expresso_da_vila_ao_gelo(saldo);
    assert_eq!(p.cena.id, 93);
    assert!(!p.j.f.doente());
    usar_no_campo(p, 68);
    assert!(p.j.f.doente());
    p.andar(&[(BAIXO, 48.)]);
    assert_eq!(p.ilha.area(93).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    for i in 0..=1 {
        pagina(p, Resgate, i);
    }
    seguir(p, (137, 1));
    for i in 0..=13 {
        pagina(p, Abrigo, i);
    }
    assert!(!p.j.f.doente());
    assert!(p.j.f.campanha.flag(133));
    seguir(p, (94, 2));
    visitar(p);
    for i in 11..=12 {
        pagina(p, Convite, i);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(!p.j.f.campanha.recrutou(23));

    // A mudança precisa ocorrer após o resgate. O parceiro inicial
    // ainda é sensível ao frio na primeira visita de cortesia.
    p.andar(&[(BAIXO, 84.), (DIR, 22.)]);
    p.cruzar(110, 94);
    cuidar_etemon(p);
    banana(p);
    visitar(p);
    for i in 0..=10 {
        pagina(p, Convite, i);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(23) && c.flag(133) && c.flag(223));
    assert_eq!((c.cidade().len(), c.prosperidade()), (42, 80));
    assert_eq!(p.j.f.dinheiro, saldo - 2000);
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(!p.j.pc.salva());
    println!("Frigimon, 42 moradores e 80 de prosperidade. {} Bits, {} Pilotos, {} penicos, mochila {:?}",
        p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 22), bolsa::quantidade(&p.j.f, 32), p.j.f.ordem_itens);
    situacao_do_treino(p);
}

// Do 40º morador à coleção de Mojyamon. Reutilizar as duas ofertas
// provadas nos trechos anteriores e obter as outras sete em campo.
fn recrutar_mojyamon(p: &mut Percurso) {
    use campanha::EventoGelo::*;

    fn atravessar(p: &mut Percurso, destino: usize, entrada: usize) {
        let esperado = p.ilha.area(destino).unwrap().spawn(entrada).unwrap();
        p.campo(OK, DT);
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (destino, esperado));
        p.campo(0, 0.26);
    }

    // O crédito vem antes do débito. Reservar os dois produtos, dois
    // cogumelos, dois peixes e a vaga do prêmio antes da primeira troca.
    fn reservar(p: &mut Percurso) {
        fn vagas(p: &Percurso) -> usize {
            let ocupadas = p.j.f.ordem_itens.iter().filter(|&&i| i != 255).count();
            p.j.f.campanha.espacos_mochila().saturating_sub(ocupadas)
        }
        if vagas(p) >= 8 {
            return;
        }
        p.andar(&[(CIMA, 180.), (ESQ, 226.)]);
        atravessar(p, 211, 0);
        p.andar(&[(CIMA, 24.), (DIR, 128.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Banco);
        for id in bolsa::lista(&p.j) {
            if vagas(p) >= 8 {
                break;
            }
            if id >= 100 || matches!(id, 0 | 4 | 17 | 22 | 32 | 38..=41 | 44 | 62 | 65 | 69) {
                continue;
            }
            let n = bolsa::quantidade(&p.j.f, id);
            let saldo = bolsa::guardado(&p.j.f, id);
            if n + saldo > 99 {
                continue;
            }
            let linha = bolsa::lista(&p.j).iter().position(|&v| v == id).unwrap();
            let seta = if p.j.escolha <= linha { BAIXO } else { CIMA };
            for _ in 0..p.j.escolha.abs_diff(linha) {
                p.atualizar(seta, DT);
            }
            for _ in 0..n {
                p.atualizar(OK, DT);
            }
            assert_eq!(bolsa::guardado(&p.j.f, id), saldo + n);
            assert_eq!(bolsa::quantidade(&p.j.f, id), 0);
            println!("Banco de Agumon, depósito de {n} × {id}");
        }
        assert!(vagas(p) >= 8, "mochila {:?}", p.j.f.ordem_itens);
        p.atualizar(VOLTAR, DT);
        p.andar(&[(ESQ, 200.), (BAIXO, 40.)]);
        atravessar(p, 204, 3);
        let (x, y) = p.cena.p;
        let (u, v) = p.ilha.area(204).unwrap().spawn(0).unwrap();
        p.andar(&[(BAIXO, 46.), (DIR, u - x), (BAIXO, v - y - 46.)]);
    }

    fn produtos(p: &mut Percurso) {
        use crate::feira::Etapa;
        usar_no_campo(p, 22);
        cuidar_etemon(p);
        reservar(p);
        p.andar(&[
            (CIMA, 106.),
            (DIR, 106.),
            (CIMA, 268.),
            (ESQ, 184.),
            (CIMA, 62.),
            (ESQ, 24.),
        ]);
        let saldo = p.j.f.dinheiro;
        let cenouras = bolsa::quantidade(&p.j.f, 41);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Vegiemon");
        assert_eq!(p.j.f.colheu, p.j.f.dia);
        assert_eq!(p.j.pc.feira, Etapa::Vender);
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.feira, Etapa::Comprar);
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.feira, Etapa::Continuar);
        assert_eq!(p.j.f.dinheiro, saldo - 500);
        assert_eq!(bolsa::quantidade(&p.j.f, 41), cenouras + 1);
        foto_conversa(p, "mojyamon-supercenoura");
        p.atualizar(COMPARAR, DT);
        p.andar(&[
            (DIR, 24.),
            (BAIXO, 62.),
            (DIR, 184.),
            (BAIXO, 268.),
            (ESQ, 106.),
            (BAIXO, 106.),
        ]);
        abrir_balcao_etemon(p);
        comprar_etemon(p, &[(17, 1, 500), (22, 5, 300), (38, 40, 50), (32, 5, 300)]);
        sair_balcao_etemon(p);
        cuidar_etemon(p);
        ponte_etemon(p);
        p.andar(&[(BAIXO, 78.), (DIR, 102.), (BAIXO, 528.)]);
        p.cruzar(111, 1);
    }

    // MAYO02 sorteia 44 e 69 separadamente em cada entrada. Observar
    // somente os itens visíveis, sem tocar na semente da coleta.
    fn cogumelos(p: &mut Percurso) {
        fn coletar(p: &mut Percurso, id: u8, caminho: &[(u32, f32)], nome: &str) {
            if bolsa::quantidade(&p.j.f, id) != 0
                || !p.j.f.no_chao.iter().any(|q| q.area == 1 && q.item == id)
            {
                return;
            }
            assert!(bolsa::cabe_uma(&p.j.f, id));
            p.andar(caminho);
            p.campo(0, DT);
            p.foto(nome);
            p.campo(OK, DT);
            assert_eq!(bolsa::quantidade(&p.j.f, id), 1);
            for &(d, n) in caminho.iter().rev() {
                let volta = match d {
                    DIR => ESQ,
                    ESQ => DIR,
                    BAIXO => CIMA,
                    _ => unreachable!(),
                };
                p.andar(&[(volta, n)]);
            }
        }

        for visita in 1..=300 {
            assert_eq!(p.cena.id, 1);
            cuidar_etemon(p);
            coletar(
                p,
                44,
                &[(BAIXO, 36.), (DIR, 30.), (BAIXO, 120.), (ESQ, 248.)],
                "mojyamon-digicogumelo",
            );
            coletar(
                p,
                69,
                &[(BAIXO, 36.), (DIR, 30.), (BAIXO, 280.)],
                "mojyamon-cogumelo-feliz",
            );
            if [44, 69].iter().all(|&i| bolsa::quantidade(&p.j.f, i) > 0) {
                println!(
                    "Cogumelos em MAYO02 após {visita} visita(s), dia {} min {:.2}",
                    p.j.f.dia, p.j.f.minutos
                );
                return;
            }
            p.andar(&[(CIMA, 46.)]);
            p.cruzar(51, 9);
            p.andar(&[(ESQ, 32.), (BAIXO, 24.)]);
            p.cruzar(111, 1);
        }
        panic!("MAYO02 sem completar os dois cogumelos após 300 entradas");
    }

    fn pescar(p: &mut Percurso) {
        p.andar(&[(DIR, 24.), (BAIXO, 192.), (ESQ, 592.), (CIMA, 64.)]);
        p.cruzar(110, 0);
        p.andar(&[(BAIXO, 40.), (ESQ, 296.), (BAIXO, 192.)]);
        p.cruzar(112, 2);
        cuidar_etemon(p);
        p.andar(&[
            (DIR, 64.),
            (BAIXO, 200.),
            (ESQ, 16.),
            (BAIXO, 200.),
            (ESQ, 304.),
        ]);
        p.cruzar(111, 6);
        p.andar(&[(ESQ, 360.)]);
        assert_eq!(p.j.f.campanha.vara(), Some(0));
        // Deixar passar a janela do guardião. O encontro de Seadramon
        // tem prioridade na mesma faixa de água das duas espécies.
        while matches!(p.j.f.minutos as u32 / 60, 8 | 17) {
            cuidar_etemon(p);
            p.campo(0, 4.);
        }
        cuidar_etemon(p);
        let estoque = bolsa::quantidade(&p.j.f, 38);
        let mut tentativas = 0;
        while [62, 65].iter().any(|&i| bolsa::quantidade(&p.j.f, i) == 0) {
            let iscas = bolsa::quantidade(&p.j.f, 38);
            assert!(
                iscas > 2 && tentativas < 120,
                "MAYO06, {tentativas} lançamentos, {iscas} carnes, mochila {:?}",
                p.j.f.ordem_itens
            );
            tentativas += 1;
            original::abrir_menu(&mut p.j);
            p.atualizar(ESQ, DT);
            assert_eq!(p.j.escolha, 6);
            p.atualizar(OK, DT);
            assert!(p.j.pc.pesca.is_some());

            // Carne comum. Lançar junto à margem no encontro das zonas
            // de Digianchova e Truta negra. Esperar a boia afundar.
            for b in [OK, ESQ, ESQ, ESQ, ESQ, ESQ, OK, OK] {
                p.atualizar(b, DT);
            }
            for _ in 0..600 {
                if bolsa::quantidade(&p.j.f, 38) < iscas {
                    break;
                }
                p.atualizar(0, DT);
            }
            if bolsa::quantidade(&p.j.f, 38) == iscas {
                p.atualizar(COMPARAR, DT);
                assert_eq!(p.j.modo, Modo::Atlas);
                continue;
            }
            assert_eq!(bolsa::quantidade(&p.j.f, 38), iscas - 1);
            let a = bolsa::quantidade(&p.j.f, 62);
            let b = bolsa::quantidade(&p.j.f, 65);
            for _ in 0..90 {
                if p.j.pc.pesca.is_none() {
                    break;
                }
                p.atualizar(OK, DT);
            }
            assert!(p.j.pc.pesca.is_none());
            assert_eq!(p.j.autor, "Pesca");
            for (id, antes, nome) in [
                (62, a, "mojyamon-digianchova"),
                (65, b, "mojyamon-truta-negra"),
            ] {
                if antes == 0 && bolsa::quantidade(&p.j.f, id) == 1 {
                    foto_conversa(p, nome);
                }
            }
            p.falas(1);
        }
        println!("Pesca na margem sul, {tentativas} lançamentos, {} carnes usadas, {} Digianchova e {} Truta negra",
            estoque - bolsa::quantidade(&p.j.f, 38), bolsa::quantidade(&p.j.f, 62),
            bolsa::quantidade(&p.j.f, 65));
    }

    fn trocar(p: &mut Percurso, posto: usize, linha: usize, oferta: u8, premio: u8) {
        let f = &p.j.f;
        let antes = bolsa::quantidade(f, oferta);
        let recebidos = bolsa::quantidade(f, premio);
        let realizadas = f.campanha.trocas_feitas();
        let flag = (5 + 3 * posto + linha) as u16;
        assert!(!f.campanha.flag(flag));
        assert!(
            antes > 0 && bolsa::cabe_uma(f, premio),
            "troca {oferta} → {premio}, mochila {:?}",
            f.ordem_itens
        );
        p.campo(OK, DT);
        assert_eq!(p.j.pc.inverno, Saudacao { posto });
        p.atualizar(OK, DT);
        p.atualizar(OK, DT);
        for _ in 0..linha {
            p.atualizar(BAIXO, DT);
        }
        assert_eq!(p.j.pc.inverno, Trocas { posto, linha });
        if (posto, linha) == (0, 0) {
            foto_de_cena(p, "mojyamon-enseada");
        }
        p.atualizar(OK, DT);
        assert_eq!(
            p.j.pc.inverno,
            Confirmar {
                posto,
                linha,
                sim: true
            }
        );
        if (posto, linha) == (1, 1) {
            foto_de_cena(p, "mojyamon-oferta-truta");
        }
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.inverno, Recibo { posto });
        let f = &p.j.f;
        assert_eq!(bolsa::quantidade(f, oferta), antes - 1);
        assert_eq!(bolsa::quantidade(f, premio), recebidos + 1);
        assert_eq!(f.campanha.trocas_feitas(), realizadas + 1);
        assert!(f.campanha.flag(flag));
        assert_eq!(f.campanha.flag(14), realizadas == 8);
        assert!(!f.campanha.flag(252));
        p.atualizar(OK, DT);
        if realizadas != 8 {
            assert_eq!(p.j.modo, Modo::Atlas);
            return;
        }

        for segunda in [false, true] {
            assert_eq!(p.j.pc.inverno, Despedida { posto, segunda });
            if segunda {
                foto_de_cena(p, "mojyamon-despedida");
            }
            p.atualizar(OK, DT);
        }
        assert_eq!(posto, 2);
        assert!(p.j.pc.saida_mojyamon.is_some());
        let mut ciclos = 0;
        let gravar = std::env::var_os("DW_VIDEO_MOJYAMON").is_some()
            && std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
        while p.j.pc.saida_mojyamon.is_some() {
            assert!(ciclos < 70);
            if gravar {
                foto_de_cena(p, &format!("video-mojyamon-saida-{ciclos:04}"));
            }
            assert!(!p.j.f.campanha.flag(252));
            if ciclos == 24 {
                foto_de_cena(p, "mojyamon-corrida");
            }
            p.atualizar(0, 0.05);
            ciclos += 1;
        }
        assert_eq!(ciclos, 65);
        assert_eq!(p.j.pc.inverno, Anuncio { posto });
        assert!(!p.j.f.campanha.recrutou(52));
        foto_de_cena(p, "mojyamon-recrutado");
        p.atualizar(OK, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        let c = &p.j.f.campanha;
        assert!(c.recrutou(52) && c.flag(252) && c.flag(109));
        assert!(!c.flag(107) && !c.flag(108));
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (153, 17, 5));
    assert_eq!(p.j.f.campanha.trocas_feitas(), 2);
    assert!(p.j.f.campanha.flag(8) && p.j.f.campanha.flag(12));
    let banana = bolsa::quantidade(&p.j.f, 109);
    produtos(p);
    cogumelos(p);
    pescar(p);

    usar_no_campo(p, 22);
    cuidar_etemon(p);
    let saldo = p.j.f.dinheiro;
    p.expresso_da_vila_ao_gelo(saldo);
    p.andar(&[(BAIXO, 66.), (DIR, 336.)]);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 96);
    let (x, y) = p.cena.p;
    p.andar(&[
        (CIMA, y - 195.),
        (DIR, 179. - x),
        (BAIXO, 84.),
        (DIR, 80.),
        (BAIXO, 98.),
        (DIR, 136.),
        (BAIXO, 240.),
        (DIR, 264.),
    ]);
    p.cruzar(111, 132);

    // A passagem sul é distinta da trilha de Penguinmon. Conversar
    // no piso de FRZL15 diante de #170, sem acionar a margem norte.
    p.andar(&[(BAIXO, 72.), (DIR, 376.), (BAIXO, 298.), (DIR, 58.)]);
    assert_eq!(
        p.ilha.area(132).unwrap().celula(p.cena.p.0, p.cena.p.1),
        113
    );
    atravessar(p, 134, 1);
    p.andar(&[(CIMA, 26.)]);
    trocar(p, 0, 0, 44, 1);
    trocar(p, 0, 1, 41, 9);
    trocar(p, 0, 2, 69, 97);
    p.andar(&[(DIR, 52.), (BAIXO, 20.)]);
    atravessar(p, 132, 3);
    p.andar(&[(ESQ, 48.), (BAIXO, 232.), (ESQ, 192.)]);
    p.cruzar(112, 133);
    cuidar_etemon(p);
    p.andar(&[
        (BAIXO, 82.),
        (DIR, 313.),
        (BAIXO, 150.),
        (DIR, 69.),
        (BAIXO, 105.),
    ]);
    trocar(p, 1, 1, 65, 11);
    trocar(p, 1, 2, 17, 14);
    p.andar(&[
        (CIMA, 105.),
        (ESQ, 69.),
        (CIMA, 150.),
        (ESQ, 313.),
        (CIMA, 82.),
        (ESQ, 144.),
        (BAIXO, 308.),
        (DIR, 232.),
    ]);
    // Entregar o Onipotente recebido em troca da Supercenoura.
    trocar(p, 2, 0, 9, 19);
    trocar(p, 2, 2, 62, 21);
    assert!((5..=14).all(|id| p.j.f.campanha.flag(id)));
    assert_eq!(p.j.f.campanha.trocas_feitas(), 9);
    assert_eq!(p.j.f.campanha.cidade().len(), 41);
    assert_eq!(p.j.f.campanha.prosperidade(), 78);
    assert_eq!(p.j.f.dinheiro, saldo - 2000);
    assert_eq!(bolsa::quantidade(&p.j.f, 109), banana);
    cuidar_etemon(p);
    println!("Mojyamon, nove trocas, 41 moradores, 78 de prosperidade. {} Bits, {} Pilotos, mochila {:?}",
             p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 22), p.j.f.ordem_itens);
    situacao_do_treino(p);
}

// O disco de recuperação restaura PV, mas não trata a lesão. Uma
// bandagem no campo antes do sono evita que a lesão vire doença. Deixar
// os remédios disponíveis e não interferir no resgate de Frigimon.
fn tratar_lesao_de_greymon(p: &mut Percurso, ponto: &str) {
    assert_eq!(p.j.f.amigo, 5);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.luta.is_none() && !p.j.f.doente(), "{ponto}, doença anterior");
    if !p.j.f.ferido() {
        return;
    }
    let bandagens = bolsa::quantidade(&p.j.f, 13);
    let remedios = bolsa::quantidade(&p.j.f, 14);
    let vidas = p.j.f.vidas();
    assert!(bandagens > 0, "{ponto}, sem bandagem na bolsa");
    usar_no_campo(p, 13);
    assert_eq!(bolsa::quantidade(&p.j.f, 13), bandagens - 1);
    assert_eq!(bolsa::quantidade(&p.j.f, 14), remedios);
    assert_eq!(p.j.f.vidas(), vidas);
    assert!(!p.j.f.ferido() && !p.j.f.doente(), "{ponto}, lesão sem tratamento");
    println!("Bandagem em {ponto}, dia {} min {:.2}, {} restantes",
        p.j.f.dia, p.j.f.minutos, bandagens - 1);
}

// Três sorteios de entrada do MAPHEAD. Sair e voltar pela passagem real
// se o raro não estiver presente. O ensaio não consulta nem edita a semente.
fn recrutar_raros(p: &mut Percurso) {
    use campanha::CenaRaro::{self, Mamemon, MetalMamemon, Piximon};

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        if p.j.f.sono() {
            tratar_lesao_de_greymon(p, "sono entre os encontros raros");
            let dia = p.j.f.dia;
            let vidas = p.j.f.vidas();
            p.dormir_sem_cartao();
            assert_eq!(p.j.f.dia, dia + 1);
            assert_eq!(p.j.f.vidas(), vidas);
            assert!(!p.j.f.ferido() && !p.j.f.doente());
            alimentar_greymon(p);
        }
        assert_eq!(p.j.f.criacao.erros, 0);
        assert!(p.j.luta.is_none() && !p.j.pc.salva());
    }

    fn provisoes(p: &mut Percurso) {
        // Sair da lavoura pelo mesmo corredor da ida.
        let (x, y) = p.cena.p;
        p.andar(&[
            (DIR, 373.898 - x),
            (BAIXO, 243.144 - y),
            (DIR, 184.),
            (BAIXO, 268.),
            (ESQ, 106.),
            (BAIXO, 106.),
        ]);
        abrir_balcao_etemon(p);
        comprar_etemon(
            p,
            &[
                (0, 99, 100),
                (4, 25, 300),
                (22, 4, 300),
                (32, 5, 300),
                (38, 20, 50),
            ],
        );
        sair_balcao_etemon(p);
        recompor(p);
        p.andar(&[(DIR, 64.), (CIMA, 153.)]);
        p.cruzar(52, 204);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 575.), (ESQ, x - 58.), (CIMA, 72.), (ESQ, 42.)]);
        p.cruzar(111, 112);
        p.andar(&[(BAIXO, 28.), (ESQ, 174.), (CIMA, 124.), (ESQ, 138.)]);
        // Encerrar o dia 15 junto à árvore de ataque. Não salvar ao dormir.
        for _ in 0..60 {
            cuidar(p);
            if p.j.f.dia != 15 {
                break;
            }
            p.campo(0, 4.);
        }
        assert_eq!(p.j.f.dia, 16);
        let ataque = p.j.f.criacao.atributos[2];
        // Ataque de Greymon na academia verde custa 9 por aula.
        // Evitar a penalidade de 70 antes de procurar os três moradores.
        assert!(!p.j.f.ferido() && !p.j.f.doente());
        let sessoes = if p.j.f.criacao.cansaco + 7 * 9 < 70 { 7 } else { 4 };
        println!("Treino dos raros, fadiga inicial {}, {sessoes} sessões", p.j.f.criacao.cansaco);
        for _ in 0..sessoes {
            let antes = p.j.f.minutos;
            p.campo(OK, DT);
            assert_eq!(p.j.pc.tela, Pagina::Treino);
            assert_eq!(p.j.pc.posto, 3);
            p.atualizar(OK, DT);
            assert_eq!(p.j.pc.tela, Pagina::Sessao);
            p.atualizar(OK, DT);
            assert!((p.j.f.minutos - antes - 60.).abs() < 0.1);
            p.falas(1);
            cuidar(p);
        }
        assert!(p.j.f.criacao.atributos[2] > ataque);
        assert!(p.j.f.criacao.cansaco < 70, "fadiga após {sessoes} sessões");
        situacao_do_treino(p);
        p.andar(&[
            (DIR, 138.),
            (BAIXO, 124.),
            (DIR, 174.),
            (CIMA, 28.),
            (DIR, 54.),
        ]);
        p.cruzar(51, 204);
        p.andar(&[
            (DIR, 102.),
            (CIMA, 10.),
            (DIR, 416.),
            (BAIXO, 48.),
            (ESQ, 120.),
            (BAIXO, 116.),
        ]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 116.), (DIR, 88.)]);
        p.andar(&[(BAIXO, 88.), (DIR, 248.), (CIMA, 32.)]);
        p.cruzar(53, 9);
        p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
        p.cruzar(112, 11);
        p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
        p.cruzar(111, 12);
    }

    fn procurar(p: &mut Percurso, quem: CenaRaro) {
        let area = match quem {
            Piximon => 12,
            Mamemon => 19,
            MetalMamemon => 153,
        };
        for visita in 1..=400 {
            assert_eq!(p.cena.id, area);
            let raro = p.j.f.campanha.raro_na_visita();
            cuidar(p);
            assert_eq!(p.j.f.campanha.raro_na_visita(), raro);
            if raro.is_some() {
                assert_eq!(raro, Some(quem));
                println!(
                    "{quem:?} na visita {visita} a {area}, dia {}, min {:.2}, origem {:?}",
                    p.j.f.dia, p.j.f.minutos, p.cena.p
                );
                return;
            }
            match quem {
                Piximon => {
                    p.andar(&[(ESQ, 40.), (BAIXO, 15.)]);
                    p.cruzar(111, 11);
                    p.andar(&[(DIR, 43.)]);
                    p.cruzar(111, 12);
                }
                Mamemon => {
                    p.andar(&[(BAIXO, 24.)]);
                    p.cruzar(111, 234);
                    p.andar(&[(CIMA, 48.)]);
                    p.cruzar(111, 19);
                }
                MetalMamemon => {
                    p.andar(&[(ESQ, 55.), (CIMA, 24.)]);
                    p.cruzar(110, 152);
                    p.andar(&[(DIR, 42.)]);
                    p.cruzar(110, 153);
                }
            }
        }
        panic!("nenhum {quem:?} em 400 visitas");
    }

    fn esperar(p: &mut Percurso) {
        let gravar = std::env::var_os("DW_VIDEO_RAROS").is_some()
            && std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
        let mut quadro = 0;
        for _ in 0..750 {
            let Some(m) = p.j.pc.cena_raro else {
                return;
            };
            if p.j.modo != Modo::Conversa {
                return;
            }
            if let Some((quem, i)) = p.j.f.campanha.fala_raro() {
                if gravar
                    && !m.entrada
                    && matches!(
                        (quem, i),
                        (Piximon, 5) | (Mamemon, 2 | 3 | 6) | (MetalMamemon, 6)
                    )
                {
                    let nome = match quem {
                        Piximon => "piximon",
                        Mamemon => "mamemon",
                        MetalMamemon => "metalmamemon",
                    };
                    foto_de_cena(p, &format!("video-raros-{nome}-{i}-{quadro:04}"));
                    quadro += 1;
                }
                for (ator, pagina, ciclo, nome) in [
                    (Piximon, 5, 24., "piximon-partida"),
                    (Mamemon, 2, 23., "mamemon-surpresa"),
                    (Mamemon, 3, 7., "mamemon-gesto"),
                    (Mamemon, 6, 55., "mamemon-partida"),
                    (MetalMamemon, 6, 14., "metalmamemon-partida"),
                ] {
                    if (ator, pagina) == (quem, i)
                        && !m.entrada
                        && m.q <= ciclo
                        && m.q + DT * 20. > ciclo
                    {
                        foto_de_cena(p, nome);
                    }
                }
            }
            p.atualizar(0, DT);
        }
        panic!("pausa do encontro em {:?}", p.j.f.campanha.fala_raro());
    }

    fn recompor(p: &mut Percurso) {
        for _ in 0..15 {
            if p.j.f.pv < p.j.f.max {
                usar_no_campo(p, 0);
            } else if p.j.f.pm < p.j.f.criacao.atributos[1] {
                usar_no_campo(p, 4);
            } else {
                break;
            }
        }
        assert_eq!(p.j.f.pv, p.j.f.max);
        assert_eq!(p.j.f.pm, p.j.f.criacao.atributos[1]);
    }

    fn lutar(p: &mut Percurso, quem: CenaRaro) {
        procurar(p, quem);
        recompor(p);
        let (id, pv, bits, escolha, anuncio, flag, nome) = match quem {
            Piximon => {
                p.andar(&[(BAIXO, 64.), (DIR, 268.), (CIMA, 78.)]);
                (173, 5200, 3600, 4, 6, 255, "piximon")
            }
            Mamemon => {
                p.andar(&[(BAIXO, 10.), (ESQ, 224.), (CIMA, 72.)]);
                // O MAP usa uma patrulha horizontal. Esperar no lado leste
                // até o retorno do alvo sem perseguir o ator por cima da parede.
                for _ in 0..1200 {
                    let (x, y) = p.j.f.campanha.pe_raro().expect("Mamemon em MIHA01");
                    if (x - p.cena.p.0).hypot((y - p.cena.p.1) / 0.8) <= 46. {
                        break;
                    }
                    p.campo(0, DT);
                }
                let (x, y) = p.j.f.campanha.pe_raro().unwrap();
                assert!((x - p.cena.p.0).hypot((y - p.cena.p.1) / 0.8) <= 46.);
                (137, 4800, 2800, 1, 7, 213, "mamemon")
            }
            MetalMamemon => {
                p.andar(&[(CIMA, 30.), (DIR, 432.), (CIMA, 30.)]);
                (149, 5600, 4000, 3, 7, 227, "metalmamemon")
            }
        };
        let pe = p.cena.p;
        let saldo = p.j.f.dinheiro;
        let n = p.j.f.campanha.cidade().len();
        let pontos = p.j.f.campanha.prosperidade();
        let pagina = |p: &mut Percurso, i| {
            esperar(p);
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.campanha.fala_raro(), Some((quem, i)), "{}", p.j.fala);
            assert!(!p.j.f.campanha.flag(flag));
            let minuto = p.j.f.minutos;
            if i == 0 {
                foto_de_cena(p, &format!("{nome}-encontro"));
            } else if i == escolha {
                for _ in 0..23 {
                    p.atualizar(0, DT);
                }
                foto_de_cena(p, &format!("{nome}-desafio"));
            } else if i == anuncio {
                foto_de_cena(p, &format!("{nome}-anuncio"));
            }
            p.atualizar(OK, DT);
            esperar(p);
            assert_eq!(p.j.f.minutos, minuto);
        };
        p.campo(OK, DT);
        for i in 0..=escolha {
            pagina(p, i);
        }
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("luta do morador");
        assert_eq!(
            (l.ativo().id, l.ativo().pv, l.oponentes().len()),
            (id, pv, 1)
        );
        p.foto(&format!("{nome}-duelo"));
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "{quem:?}, fase {}, rival {} PV, parceiro {} PV, {} PM, {} curas, {} discos",
            l.fase,
            l.ativo().pv,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4)
        );
        assert_eq!((l.fase, l.ativo().pv), (3, 0));
        assert_eq!(p.j.f.dinheiro, saldo + bits);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
        for i in escolha + 1..=anuncio {
            pagina(p, i);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.cena.p, pe);
        let c = &p.j.f.campanha;
        assert!(c.flag(flag) && c.recrutou(u32::from(flag - 200)));
        assert_eq!(c.fala_raro(), None);
        assert_eq!((c.cidade().len(), c.prosperidade()), (n + 1, pontos + 3));
        tratar_lesao_de_greymon(p, nome);
        cuidar(p);
    }

    fn panorama(p: &mut Percurso) {
        usar_no_campo(p, 22);
        p.andar(&[(ESQ, 12.)]);
        p.cruzar(51, 180);
        p.andar(&[
            (BAIXO, 108.),
            (ESQ, 64.),
            (BAIXO, 84.),
            (ESQ, 328.),
            (CIMA, 16.),
        ]);
        p.cruzar(51, 109);
        cuidar(p);
        subir_panorama(p);
        p.andar(&[(CIMA, 234.), (DIR, 498.), (CIMA, 18.), (DIR, 42.)]);
        p.cruzar(111, 234);
        p.andar(&[(CIMA, 512.), (DIR, 140.), (CIMA, 184.)]);
        p.cruzar(111, 19);
    }

    fn fatorial(p: &mut Percurso) {
        fn diagonal(p: &mut Percurso, dx: f32) {
            let (x, y) = p.cena.p;
            p.campo(CORRER | DIR | CIMA, dx * std::f32::consts::SQRT_2 / 112.);
            assert!((p.cena.p.0 - x - dx).hypot(p.cena.p.1 - y + 0.8 * dx) < 0.25);
            assert!(p.j.luta.is_none());
        }

        usar_no_campo(p, 22);
        assert!(p.j.f.campanha.flag(83));
        p.andar(&[(CIMA, 110.), (DIR, 106.), (CIMA, 257.), (DIR, 48.)]);
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
        p.esperar_canion();
        for i in 3..=4 {
            assert_eq!(
                p.j.f.campanha.fala_canion(),
                Some((campanha::CenaCanion::CaisVila, i))
            );
            p.atualizar(OK, DT);
            p.esperar_canion();
        }
        let (id, n) = p.j.f.campanha.travessia().expect("cais de Whamon");
        assert_eq!((id, n), (152, 1));
        let area = p.ilha.area(id).unwrap();
        let pe = area.spawn(n).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, area, Some(pe)).unwrap();
        p.campo(0, 0.26);
        assert_eq!(p.cena.p, pe);
        p.andar(&[(DIR, 85.)]);
        diagonal(p, 190.);
        p.andar(&[(CIMA, 88.)]);
        diagonal(p, 40.);
        p.andar(&[(DIR, 310.)]);
        diagonal(p, 55.);
        p.cruzar(110, 153);
    }

    assert_eq!((p.j.f.dia, p.cena.id, p.j.f.amigo), (15, 204, 5));
    assert_eq!(p.j.f.campanha.cidade().len(), 37);
    assert!(p.j.f.campanha.flag(225));
    let banana = bolsa::quantidade(&p.j.f, 109);
    provisoes(p);
    let saldo = p.j.f.dinheiro;
    lutar(p, Piximon);
    panorama(p);
    lutar(p, Mamemon);
    fatorial(p);
    lutar(p, MetalMamemon);
    assert_eq!(p.j.f.dinheiro, saldo + 10_400);
    assert_eq!(bolsa::quantidade(&p.j.f, 109), banana);
    assert_eq!(p.j.f.campanha.cidade().len(), 40);
    assert_eq!(p.j.f.campanha.prosperidade(), 76);
    println!(
        "Raros, 40 moradores e 76 de prosperidade. {} Bits, {} Pilotos e {} penicos",
        p.j.f.dinheiro,
        bolsa::quantidade(&p.j.f, 22),
        bolsa::quantidade(&p.j.f, 32)
    );
    situacao_do_treino(p);
}

// Da revanche em FRZL08 à lavoura, no mesmo dia da colheita de Tanemon.
fn recrutar_vegiemon(p: &mut Percurso) {
    use crate::feira::Etapa;
    use campanha::CenaVegiemon::Broto;

    fn esperar(p: &mut Percurso) {
        let gravar = std::env::var_os("DW_VIDEO_VEGIEMON").is_some()
            && std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
        let mut quadro = 0;
        for _ in 0..1_200 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_vegiemon.is_none() {
                return;
            }
            if let (Some((Broto, i)), Some(m)) =
                (p.j.f.campanha.fala_vegiemon(), p.j.pc.cena_vegiemon)
            {
                if gravar && matches!((i, m.entrada), (10, true) | (26, false)) {
                    foto_de_cena(p, &format!("video-vegiemon-{i}-{quadro:04}"));
                    quadro += 1;
                }
                for (pagina, entrada, q, nome) in [
                    (10, true, 96., "vegiemon-chuva"),
                    (10, true, 236., "vegiemon-fumaca"),
                    (10, true, 310., "vegiemon-nascimento"),
                    (26, false, 10., "vegiemon-despedida"),
                ] {
                    if i == pagina && m.entrada == entrada && m.q <= q && m.q + DT * 20. > q {
                        foto_de_cena(p, nome);
                    }
                }
            }
            p.atualizar(0, DT);
        }
        panic!("pausa em TROP03 não terminou em {:?}", p.cena.p);
    }

    fn pagina(p: &mut Percurso, i: u8) {
        esperar(p);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(
            p.j.f.campanha.fala_vegiemon(),
            Some((Broto, i)),
            "{}",
            p.j.fala
        );
        assert!(!p.j.f.campanha.flag(225));
        match i {
            2 => foto_de_cena(p, "vegiemon-broto"),
            6 => foto_de_cena(p, "vegiemon-pergunta"),
            10 => foto_de_cena(p, "vegiemon-salto"),
            15 => foto_de_cena(p, "vegiemon-legumes"),
            20 => foto_de_cena(p, "vegiemon-convite"),
            27 => foto_de_cena(p, "vegiemon-anuncio"),
            _ => {}
        }
        p.atualizar(OK, DT);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.dia_fruta), (95, 15, 15));
    assert!(p.j.f.campanha.flag(222) && p.j.f.campanha.flag(86));
    assert!(!p.j.f.campanha.flag(225));
    let pilotos = bolsa::quantidade(&p.j.f, 22);
    let banana = bolsa::quantidade(&p.j.f, 109);
    let saldo = p.j.f.dinheiro;
    assert!(pilotos >= 2);
    assert_eq!(bolsa::quantidade(&p.j.f, 121), 1);
    cuidar_etemon(p);
    usar_no_campo(p, 22);
    p.andar(&[(ESQ, 12.)]);
    p.cruzar(51, 180);
    // Entre o restaurante e a arena. O trajeto antigo pela direita agora
    // atravessaria o piso bloqueado de um dos edifícios.
    p.andar(&[
        (BAIXO, 116.),
        (DIR, 88.),
        (BAIXO, 88.),
        (DIR, 248.),
        (CIMA, 32.),
    ]);
    p.cruzar(53, 9);
    p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
    p.cruzar(112, 11);
    p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
    p.cruzar(111, 12);
    cuidar_etemon(p);
    p.andar(&[(BAIXO, 64.), (DIR, 224.), (CIMA, 184.), (DIR, 64.)]);
    p.cruzar(110, 13);
    p.andar(&[(CIMA, 64.), (DIR, 664.)]);
    p.cruzar(112, 14);
    p.andar(&[(CIMA, 65.), (DIR, 195.), (CIMA, 140.), (ESQ, 35.)]);
    assert_eq!(p.ilha.area(14).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    let minuto = p.j.f.minutos;
    for i in 2..=6 {
        pagina(p, i);
    }
    esperar(p);
    assert_eq!(p.j.pc.feira, Etapa::Oferta);
    let itens =
        p.j.f
            .ordem_itens
            .iter()
            .copied()
            .filter(|&id| id != 255 && bolsa::quantidade(&p.j.f, id) > 0)
            .collect::<Vec<_>>();
    let alvo = itens.iter().position(|&id| id == 121).unwrap();
    for _ in 0..itens.len() {
        if p.j.escolha == alvo {
            break;
        }
        p.atualizar(BAIXO, DT);
    }
    assert_eq!(p.j.escolha, alvo);
    assert_eq!(itens[alvo], 121);
    foto_de_cena(p, "vegiemon-oferta");
    p.atualizar(OK, DT);
    esperar(p);
    assert_eq!(bolsa::quantidade(&p.j.f, 121), 0);
    for i in 10..=15 {
        pagina(p, i);
    }
    // X gosta de legumes, então a página 17 precede a 19.
    pagina(p, 17);
    for i in 19..=27 {
        pagina(p, i);
    }
    esperar(p);
    assert_eq!(p.j.f.minutos, minuto);
    assert_eq!(p.j.modo, Modo::Atlas);
    p.campo(0, DT);
    assert!((p.cena.p.0 - 158.305).hypot(p.cena.p.1 - 283.802) < 0.05);
    let c = &p.j.f.campanha;
    assert!(c.flag(186) && c.flag(225) && c.recrutou(25));
    assert_eq!((c.cidade().len(), c.prosperidade()), (37, 67));

    // A viagem anterior deixou o lote de hoje intacto. Voltar à vila
    // pelo segundo Piloto e pedir a colheita diretamente ao novo morador.
    cuidar_etemon(p);
    usar_no_campo(p, 22);
    p.andar(&[
        (CIMA, 106.),
        (DIR, 106.),
        (CIMA, 268.),
        // Contornar o canto do canteiro antes de se aproximar do atendente.
        (ESQ, 184.),
        (CIMA, 62.),
        (ESQ, 24.),
    ]);
    assert_eq!(p.cena.id, 204);
    assert_eq!(p.j.f.dia, 15);
    assert_ne!(p.j.f.colheu, p.j.f.dia);
    let antes = bolsa::quantidade(&p.j.f, 40);
    assert!(bolsa::cabe_uma(&p.j.f, 40));
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Vegiemon");
    assert_eq!(p.j.f.colheu, p.j.f.dia);
    assert_eq!(p.j.pc.feira, Etapa::Vender);
    let porcoes = bolsa::quantidade(&p.j.f, 40) - antes;
    assert!(matches!(porcoes, 3 | 5));
    foto_conversa(p, "vegiemon-colheita");
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.feira, Etapa::Comprar);
    foto_conversa(p, "vegiemon-mercado");
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(bolsa::quantidade(&p.j.f, 109), banana);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), pilotos - 2);
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(p.j.luta.is_none() && !p.j.pc.salva());
    println!(
        "Vegiemon, 37 moradores, 67 de prosperidade. Safra de {porcoes} filés, {saldo} Bits, {} Pilotos",
        bolsa::quantidade(&p.j.f, 22)
    );
    situacao_do_treino(p);
}

// Acordo em FRZL08. Nenhum ajuste de ficha entre o caixa de Monochromon
// e a revanche. O horário de chegada, e não a hora de apertar X, fixa os PV.
fn recrutar_garurumon(p: &mut Percurso) {
    fn preparar(p: &mut Percurso) {
        // Chips recolhidos no chão após Ninjamon e Etemon.
        let antes = p.j.f.criacao.atributos;
        for item in [26, 25] {
            usar_no_campo(p, item);
        }
        for i in [4, 5] {
            assert_eq!(p.j.f.criacao.atributos[i], antes[i] + 50);
        }

        // A lista contém somente técnicas aprendidas e aceitas pela forma.
        // Equipar Megalo Spark antes de remover Spit Fire pelo menu.
        let lista = crate::combate::aprendidos(&p.j);
        assert_eq!(p.j.f.equipados, [2]);
        original::abrir_menu(&mut p.j);
        for b in [DIR, OK, DIR] {
            p.atualizar(b, DT);
        }
        assert_eq!(p.j.pc.tela, Pagina::Digimon);
        assert_eq!(p.j.pc.aba, 1);
        for id in [11, 2] {
            let pos = lista.iter().position(|g| g.0 == id)
                .unwrap_or_else(|| panic!("Técnica {id} ausente para a revanche, disponíveis {lista:?}"));
            for _ in 0..lista.len() {
                if p.j.escolha == pos {
                    break;
                }
                p.atualizar(BAIXO, DT);
            }
            assert_eq!(p.j.escolha, pos);
            p.atualizar(OK, DT);
        }
        assert_eq!(p.j.f.equipados, [11]);
        for b in [VOLTAR, 0, VOLTAR] {
            p.atualizar(b, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
    }

    fn esperar(p: &mut Percurso) {
        for _ in 0..600 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_garurumon.is_none() {
                return;
            }
            p.atualizar(0, DT);
        }
        panic!("Garurumon não terminou a cena em {:?}", p.cena.p);
    }

    fn pagina(p: &mut Percurso, i: u8) {
        esperar(p);
        assert_eq!(p.j.modo, Modo::Conversa);
        let c = &p.j.f.campanha;
        assert_eq!(c.fala_garurumon(), Some(i), "{}", p.j.fala);
        assert_eq!(c.flag(195), i >= 7);
        assert!(!c.flag(222));
        let foto = match i {
            0 => Some("garurumon-encontro"),
            2 => Some("garurumon-resposta"),
            5 => Some("garurumon-convite"),
            6 => Some("garurumon-compromisso"),
            7 => Some("garurumon-pontual"),
            10 => Some("garurumon-sozinho"),
            14 => Some("garurumon-respeito"),
            16 => Some("garurumon-anuncio"),
            _ => None,
        };
        if let Some(nome) = foto {
            foto_de_cena(p, nome);
        }
        let minuto = p.j.f.minutos;
        p.atualizar(OK, DT);
        if matches!(i, 6 | 14 | 15)
            && std::env::var_os("DW_VIDEO_GARURUMON").is_some()
            && std::env::var_os("DW_FOTOS_CAMPANHA").is_some()
        {
            for quadro in 0..600 {
                if p.j.modo != Modo::Conversa || p.j.pc.cena_garurumon.is_none() {
                    break;
                }
                foto_de_cena(p, &format!("video-garurumon-{i}-{quadro:04}"));
                p.atualizar(0, DT);
            }
        }
        esperar(p);
        assert_eq!(p.j.f.minutos, minuto);
    }

    fn duelo(p: &mut Percurso, solo: bool) {
        let saldo = p.j.f.dinheiro;
        let itens = [0, 4].map(|id| bolsa::quantidade(&p.j.f, id));
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("duelo de Garurumon");
        let r = l.ativo();
        assert_eq!((l.oponentes().len(), l.solo), (1, solo));
        assert_eq!(
            (r.id, r.pv, r.max),
            (144, if solo { 2100 } else { 4200 }, 4200)
        );
        p.foto(if solo {
            "garurumon-revanche"
        } else {
            "garurumon-duelo"
        });
        if solo {
            // Não orientar, defender, usar itens nem comandar finalizador.
            let gravar = std::env::var_os("DW_VIDEO_GARURUMON").is_some()
                && std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
            for quadro in 0..12_000 {
                if p.j.luta.as_ref().unwrap().fase >= 3 {
                    break;
                }
                if gravar && quadro < 240 {
                    assert!(!p.cena.quadro(
                        Path::new(DIR_RECURSOS),
                        &p.mundo,
                        &p.ilha,
                        &mut p.t,
                        &p.atores,
                        &mut p.j,
                        tecla(0),
                        0.
                    ));
                    p.foto(&format!("video-garurumon-solo-{quadro:04}"));
                }
                p.atualizar(0, DT);
            }
            assert_eq!([0, 4].map(|id| bolsa::quantidade(&p.j.f, id)), itens);
        } else {
            combate_com_curas(p);
        }
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Garurumon solo={solo}, fase {}, Greymon {}/{} PV, {} PM, rival {} PV, {} Bits",
            l.fase,
            p.j.f.pv,
            p.j.f.max,
            p.j.f.pm,
            l.ativo().pv,
            p.j.f.dinheiro
        );
        assert_eq!((l.fase, l.ativo().pv), (3, 0));
        assert_eq!(p.j.f.dinheiro, saldo + 3200);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
    }

    fn enfrentar(p: &mut Percurso, solo: bool) {
        p.cruzar(111, 94);
        p.andar(&[(ESQ, 150.), (BAIXO, 180.), (ESQ, 132.), (BAIXO, 144.)]);
        // Aguardar em FRZL07, fora do alcance dos rivais, e só depois cruzar.
        let chegada = if solo {
            15. * 60. + 53.
        } else {
            13. * 60. + 24.
        };
        for _ in 0..100 {
            cuidar_etemon(p);
            if p.j.f.minutos >= chegada {
                break;
            }
            p.campo(0, (chegada - p.j.f.minutos).min(6.));
        }
        assert!((p.j.f.minutos - chegada).abs() < 0.01);
        for _ in 0..10 {
            if p.j.f.pv < p.j.f.max {
                usar_no_campo(p, 0);
            } else if p.j.f.pm < p.j.f.criacao.atributos[1] {
                usar_no_campo(p, 4);
            } else {
                break;
            }
        }
        assert_eq!(p.j.f.pv, p.j.f.max);
        assert_eq!(p.j.f.pm, p.j.f.criacao.atributos[1]);
        p.cruzar(111, 95);
        p.andar(&[
            (ESQ, 65.),
            (BAIXO, 85.),
            (ESQ, 95.),
            (BAIXO, 147.),
            (ESQ, 189.),
        ]);
        let pe = p.cena.p;
        assert!((pe.0 - 480.640).hypot(pe.1 - 293.707) < 0.05);
        assert_eq!(p.j.f.dia, if solo { 15 } else { 14 });
        assert_eq!(p.j.f.amigo, 5);
        assert_eq!(p.j.f.equipados, [11]);
        situacao_do_treino(p);
        p.campo(OK, DT);
        if solo {
            for i in [7, 9, 10] {
                pagina(p, i);
            }
        } else {
            pagina(p, 0);
        }
        duelo(p, solo);
        for i in if solo { 11..=16 } else { 1..=6 } {
            pagina(p, i);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.cena.p, pe);
        assert!(p.j.f.campanha.flag(195));
        assert_eq!(p.j.f.campanha.flag(222), solo);
        tratar_lesao_de_greymon(p, if solo { "revanche de Garurumon" } else { "Garurumon" });
    }

    fn treino(p: &mut Percurso, posto: usize) {
        let antes = p.j.f.minutos;
        cuidar_etemon(p);
        p.campo(OK, DT);
        assert_eq!(p.j.pc.tela, Pagina::Treino);
        assert_eq!(p.j.pc.posto, posto);
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.tela, Pagina::Sessao);
        p.atualizar(OK, DT);
        assert!((p.j.f.minutos - antes - 60.).abs() < 0.1);
        p.falas(1);
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
    }

    fn academia(p: &mut Percurso) {
        usar_no_campo(p, 22);
        p.andar(&[(CIMA, 42.), (ESQ, 393.), (CIMA, 72.), (ESQ, 42.)]);
        p.cruzar(111, 112);
        p.andar(&[(BAIXO, 28.), (ESQ, 174.), (CIMA, 124.), (ESQ, 138.)]);
        let antes = p.j.f.criacao.atributos;
        for _ in 0..4 {
            treino(p, 3);
        }
        assert!(p.j.f.criacao.atributos[2] > antes[2]);
        for _ in 0..60 {
            alimentar_greymon(p);
            if p.j.f.banheiro() {
                usar_no_campo(p, 32);
            }
            if p.j.f.sono() {
                break;
            }
            p.campo(0, 4.);
        }
        assert_eq!(p.j.f.dia, 14);
        tratar_lesao_de_greymon(p, "sono na academia");
        p.dormir_sem_cartao();
        assert_eq!(p.j.f.dia, 15);

        p.andar(&[(DIR, 185.), (CIMA, 124.)]);
        for _ in 0..7 {
            treino(p, 1);
        }
        assert!(p.j.f.criacao.atributos[0] > antes[0]);
        situacao_do_treino(p);
        p.andar(&[
            (BAIXO, 124.),
            (ESQ, 47.),
            (BAIXO, 124.),
            (DIR, 174.),
            (CIMA, 28.),
            (DIR, 54.),
        ]);
        p.cruzar(51, 204);
    }

    fn colher(p: &mut Percurso) {
        // É dia 15. Guardar o fruto para TROP03, inclusive se faltar PM.
        assert_eq!(p.j.f.dia, 15);
        assert_eq!(bolsa::quantidade(&p.j.f, 121), 0);
        assert!(bolsa::cabe_uma(&p.j.f, 121));
        p.andar(&[
            (DIR, 102.),
            (CIMA, 10.),
            (DIR, 416.),
            (CIMA, 213.),
            (ESQ, 97.),
            (CIMA, 19.),
        ]);
        use campanha::CenaVegiemon::{Planta, Tanemon};
        fn esperar_horta(p: &mut Percurso) {
            for _ in 0..600 {
                if p.j.modo != Modo::Conversa || p.j.pc.cena_vegiemon.is_none() {
                    return;
                }
                p.atualizar(0, DT);
            }
            panic!("espera da horta não terminou em {:?}", p.cena.p);
        }

        p.campo(OK, DT);
        let minuto = p.j.f.minutos;
        for i in 0..=4 {
            esperar_horta(p);
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.campanha.fala_vegiemon(), Some((Tanemon, i)));
            assert!(p.j.f.campanha.flag(86));
            if i == 2 {
                foto_de_cena(p, "vegiemon-tanemon");
            }
            p.atualizar(OK, DT);
        }
        esperar_horta(p);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.minutos, minuto);
        p.andar(&[(BAIXO, 19.), (DIR, 84.)]);
        p.campo(OK, DT);
        esperar_horta(p);
        assert_eq!(p.j.f.campanha.fala_vegiemon(), Some((Planta, 0)));
        assert_eq!(bolsa::quantidade(&p.j.f, 121), 0);
        foto_de_cena(p, "vegiemon-horta");
        p.atualizar(OK, DT);
        esperar_horta(p);
        assert_eq!(p.j.f.campanha.fala_vegiemon(), Some((Planta, 1)));
        assert_eq!(bolsa::quantidade(&p.j.f, 121), 1);
        foto_de_cena(p, "garurumon-planta");
        p.atualizar(OK, DT);
        esperar_horta(p);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.dia_fruta, 15);
        assert_eq!(bolsa::quantidade(&p.j.f, 121), 1);
        p.andar(&[(DIR, 32.), (BAIXO, 261.), (ESQ, 140.), (BAIXO, 116.)]);
        p.cruzar(51, 180);
    }

    fn clinica(p: &mut Percurso) {
        use crate::clinica::Consulta;
        fn porta(p: &mut Percurso, id: usize) {
            p.campo(OK, DT);
            p.campo(0, 0.26);
            p.campo(0, 0.26);
            assert_eq!(p.cena.id, id);
        }

        p.andar(&[(BAIXO, 128.), (ESQ, 78.), (BAIXO, 274.), (ESQ, 112.)]);
        porta(p, 213);
        p.andar(&[
            (ESQ, 280.),
            (BAIXO, 80.),
            (DIR, 8.),
            (BAIXO, 144.),
            (DIR, 184.),
        ]);
        for _ in 0..3 {
            cuidar_etemon(p);
            let antes = p.j.f.minutos;
            p.campo(OK, DT);
            assert_eq!(
                p.j.modo,
                Modo::Conversa,
                "Consulta em {:?}, dia {} min {}",
                p.cena.p,
                p.j.f.dia,
                p.j.f.minutos
            );
            if p.j.pc.consulta == Consulta::Fora {
                p.falas(3);
                p.campo(OK, DT);
            }
            assert_eq!(p.j.pc.consulta, Consulta::Atendimento);
            p.atualizar(OK, DT);
            assert_eq!(p.j.pc.consulta, Consulta::Repouso);
            p.atualizar(OK, DT);
            assert!((p.j.f.minutos - antes - 60.).abs() < 0.1);
            p.atualizar(OK, DT);
            p.atualizar(COMPARAR, DT);
            for _ in 0..2 {
                if p.j.modo == Modo::Conversa {
                    p.atualizar(OK, DT);
                }
            }
            assert_eq!(p.j.modo, Modo::Atlas);
            // No primeiro quadro de campo após a consulta ocorre o retorno
            // ao leito de ROOM04. A parede ao sul exige o desvio a oeste.
            p.campo(0, DT);
            let (x, y) = p.cena.p;
            let leito = p.ilha.area(213).unwrap().spawn(1).unwrap();
            assert!((x - leito.0).hypot(y - leito.1) < 0.05);
            p.andar(&[(ESQ, 76.), (BAIXO, 444.697 - y), (DIR, 337.560 - x + 76.)]);
        }
        cuidar_etemon(p);
        p.andar(&[
            (ESQ, 184.),
            (CIMA, 144.),
            (ESQ, 8.),
            (CIMA, 72.),
            (DIR, 320.),
        ]);
        porta(p, 180);
        p.andar(&[
            (CIMA, 108.),
            (DIR, 80.),
            (CIMA, 172.),
            (DIR, 76.),
            (CIMA, 160.),
        ]);
        p.cruzar(52, 204);
    }

    fn expresso(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        p.expresso_da_vila_ao_gelo(saldo);
        p.andar(&[(CIMA, 90.), (DIR, 110.)]);
    }

    assert_eq!((p.j.f.dia, p.cena.id, p.j.f.amigo), (14, 44, 5));
    assert!(p.j.f.campanha.flag(247));
    assert!(!p.j.f.campanha.flag(195) && !p.j.f.campanha.flag(222));
    let banana = bolsa::quantidade(&p.j.f, 109);
    preparar(p);
    cuidar_etemon(p);
    // Do recibo em GCAN09, contornar o abismo pelo caminho alto.
    p.andar(&[(BAIXO, 5.), (DIR, 240.), (CIMA, 26.), (DIR, 66.)]);
    p.cruzar(52, 43);
    p.andar(&[(DIR, 130.), (CIMA, 428.)]);
    p.cruzar(111, 38);
    p.andar(&[
        (CIMA, 318.),
        (DIR, 18.),
        (CIMA, 144.),
        (ESQ, 174.),
        (CIMA, 162.),
        (ESQ, 120.),
        (CIMA, 12.),
        (ESQ, 6.),
    ]);
    p.cruzar(111, 88);
    p.andar(&[(ESQ, 108.), (CIMA, 150.), (ESQ, 36.), (CIMA, 72.)]);
    p.cruzar(110, 89);
    p.andar(&[(ESQ, 102.), (CIMA, 630.)]);
    p.cruzar(110, 90);
    p.andar(&[
        (CIMA, 192.),
        (DIR, 252.),
        (CIMA, 108.),
        (DIR, 198.),
        (CIMA, 102.),
    ]);
    p.cruzar(110, 93);
    p.andar(&[(CIMA, 156.), (DIR, 222.), (CIMA, 246.), (DIR, 36.)]);
    enfrentar(p, false);
    assert_eq!(p.j.f.campanha.cidade().len(), 35);

    academia(p);
    colher(p);
    println!(
        "Planta da Chuva coletada no dia {} em {:.2} minutos",
        p.j.f.dia, p.j.f.minutos
    );
    clinica(p);
    println!(
        "Saída da clínica, dia {} min {:.2}, fadiga {}",
        p.j.f.dia, p.j.f.minutos, p.j.f.criacao.cansaco
    );
    expresso(p);
    enfrentar(p, true);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(22));
    assert_eq!((c.cidade().len(), c.prosperidade()), (36, 65));
    assert_eq!(bolsa::quantidade(&p.j.f, 121), 1);
    assert_eq!(bolsa::quantidade(&p.j.f, 109), banana);
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(p.j.luta.is_none() && !p.j.pc.salva());
    println!(
        "Garurumon, 36 moradores, 65 de prosperidade, {} Bits, {} curas, {} discos de PM, {} Pilotos, {} penicos",
        p.j.f.dinheiro,
        bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4),
        bolsa::quantidade(&p.j.f, 22), bolsa::quantidade(&p.j.f, 32)
    );
    situacao_do_treino(p);
}

// Seguir com a mesma ficha desde MIHA06. O próprio Expresso define a
// chegada ao Grande Cânion, e o recibo da loja define a volta a GCAN09.
fn recrutar_monochromon(p: &mut Percurso) {
    use campanha::balcao::{self, Fase::*};

    fn chegar(p: &mut Percurso, esperado: (usize, usize)) {
        let voo = p.j.f.campanha.travessia().expect("destino do roteiro");
        assert_eq!(voo, esperado);
        let a = p.ilha.area(voo.0).unwrap();
        let origem = a.spawn(voo.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(origem)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (voo.0, origem));
    }

    fn viagem(p: &mut Percurso) {
        usar_no_campo(p, 22);
        cuidar_etemon(p);
        abrir_balcao_etemon(p);
        comprar_etemon(p, &[(22, 4, 300), (32, 4, 300), (38, 22, 50)]);
        sair_balcao_etemon(p);
        p.andar(&[(DIR, 64.), (CIMA, 153.)]);
        p.cruzar(52, 204);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 505.), (DIR, 580. - x)]);
        assert_eq!(p.ilha.area(171).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 207);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 205.), (DIR, 163. - x)]);
        assert_eq!(p.ilha.area(207).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
        let saldo = p.j.f.dinheiro;
        p.campo(OK, DT);
        assert!(p.j.pc.voo.is_some());
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo);
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo - 1000);
        assert!(p.j.pc.voo.is_none());
        p.falas(1);
        chegar(p, (38, 9));

        // Corredor entre as duas paredes da estação. Com o bando já
        // derrotado e sem queda no precipício, o caminho continua por 43.
        p.andar(&[(BAIXO, 35.), (DIR, 35.), (BAIXO, 445.), (DIR, 60.)]);
        p.cruzar(51, 43);
        p.andar(&[(BAIXO, 404.), (ESQ, 120.), (BAIXO, 26.)]);
        p.cruzar(110, 44);
        p.andar(&[(BAIXO, 20.), (ESQ, 246.), (CIMA, 41.)]);
    }

    fn entrar(p: &mut Percurso) {
        assert_eq!(p.cena.id, 44);
        assert_eq!(p.ilha.area(44).unwrap().celula(p.cena.p.0, p.cena.p.1), 112);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 49);
        let a = p.ilha.area(49).unwrap();
        assert_eq!(Some(p.cena.p), a.spawn(0));
        p.andar(&[(ESQ, 98.)]);
        assert_eq!(p.ilha.area(49).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
    }

    fn foto(p: &mut Percurso, nome: &str) {
        if std::env::var_os("DW_FOTOS_CAMPANHA").is_some() {
            p.t.px.copy_from_slice(&p.cena.fundo);
            balcao::cena(&mut p.t, &p.j, &p.atores, &p.mundo);
            interface::conversa(&mut p.t, &p.j);
            p.foto(nome);
        }
    }

    // O freguês e o produto são visíveis no balcão. Os preços abaixo
    // são metas, não o resultado do sorteio. 0 = +50%, 5 = preço normal.
    // Preservar as vagas com a carne barata e negociar mais nos remédios.
    fn meta(cliente: usize, produto: usize, recusas: usize, vaga: u32, lucro: u32) -> usize {
        let parte = [5u32, 30, 100][produto];
        if lucro + 3 * parte >= 3072 {
            return 5;
        }
        if vaga == 20 {
            return 8u32.saturating_sub((3072 - lucro).div_ceil(parte)) as usize;
        }
        let precos = [
            [[1, 3, 5], [0, 0, 2], [0, 0, 0]],
            [[5, 5, 5], [3, 4, 5], [3, 3, 4]],
            [[5, 5, 5], [5, 5, 5], [4, 5, 5]],
            [[5, 5, 5], [0, 1, 2], [0, 0, 0]],
        ];
        precos[cliente][produto][recusas.min(2)]
    }

    fn turno(p: &mut Percurso, tentativa: usize) -> u32 {
        let saldo = p.j.f.dinheiro;
        let bolsa = serde_json::to_value(&p.j.f.bolsa).unwrap();
        let carne = p.j.f.comida;
        assert_eq!(p.j.f.campanha.flag(136), tentativa > 1);
        p.campo(OK, DT);
        let inicio = p.j.f.minutos;
        let dia = p.j.f.dia;
        // Captura opcional dos movimentos do primeiro turno real, em 30 Hz.
        let gravar = tentativa == 1
            && std::env::var_os("DW_VIDEO_MONOCHROMON").is_some()
            && std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
        let mut quadro = 0;
        let mut aguardar = |p: &mut Percurso| {
            for _ in 0..1200 {
                if !p
                    .j
                    .pc
                    .balcao
                    .as_ref()
                    .is_some_and(|b| b.movimento.is_some())
                {
                    return;
                }
                if gravar && quadro < 240 {
                    foto(p, &format!("video-monochromon-{quadro:04}"));
                    quadro += 1;
                }
                p.atualizar(0, DT);
            }
            panic!("Movimento do balcão não terminou em {}", p.j.fala);
        };
        for fala in if tentativa == 1 { 0..=14 } else { 16..=16 } {
            aguardar(p);
            let b = p.j.pc.balcao.as_ref().expect("convite da loja");
            assert_eq!((b.fase, b.fala), (Convite, Some(fala)));
            if fala == 14 {
                foto(p, "monochromon-convite");
            }
            p.atualizar(OK, DT);
        }
        assert!(p.j.f.campanha.flag(136));
        let mut repensar = 0;
        let mut vendas = 0;
        let mut caixa = 0;
        let mut intervalo = false;
        let mut receita = None;
        let mut anuncio = false;
        for _ in 0..1800 {
            aguardar(p);
            let Some(b) = p.j.pc.balcao.as_ref() else {
                break;
            };
            let (fase, fala, vaga, lucro) = (b.fase, b.fala, b.vagas, b.lucro);
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.minutos, inicio);
            assert!(!p.j.f.campanha.flag(247));
            let mut tecla = OK;
            match fase {
                Convite => panic!("o turno não iniciou"),
                Pedido | Atendimento => {
                    if vaga == 1 && fase == Pedido {
                        foto(p, "monochromon-cliente");
                    }
                }
                Preco => {
                    // A opção inicial aumenta, a seguinte mantém.
                    if meta(b.cliente, b.produto, b.recusas, vaga, lucro) == 5 {
                        p.atualizar(BAIXO, DT);
                    }
                }
                Oferta => {
                    let alvo = meta(b.cliente, b.produto, b.recusas, vaga, lucro);
                    let preco = [5, 30, 100][b.produto] * (15 - b.indice as u32);
                    assert_eq!(b.preco(), preco);
                    if b.indice != alvo && repensar < 5 {
                        repensar += 1;
                        tecla = COMPARAR;
                    } else {
                        repensar = 0;
                        if b.produto == 2 {
                            foto(p, "monochromon-remedio");
                        }
                    }
                }
                Recusa | Desistencia | Vazio => {}
                Venda => {
                    assert_eq!(lucro, caixa);
                    caixa += [5, 30, 100][b.produto] * (8 - b.indice as u32);
                    vendas += 1;
                }
                Lucro => {
                    assert_eq!(lucro, caixa);
                    if vendas == 1 {
                        foto(p, "monochromon-lucro");
                    }
                }
                Intervalo => {
                    if !intervalo {
                        assert!(vaga >= 10);
                        intervalo = true;
                        foto(p, "monochromon-intervalo");
                    }
                }
                Resultado | Salario => {
                    // Desistir na 20ª vaga consome também a espera final.
                    assert!((20..=21).contains(&vaga));
                    assert_eq!(lucro, caixa);
                    receita = Some(lucro);
                    if fala == Some(33) {
                        assert!(lucro >= 3072);
                        anuncio = true;
                        foto(p, "monochromon-anuncio");
                    }
                    if fala == Some(34) {
                        assert!(anuncio);
                        assert_eq!(p.j.f.dinheiro, saldo);
                        foto(p, "monochromon-recibo");
                    }
                }
            }
            p.atualizar(tecla, DT);
        }
        assert!(p.j.pc.balcao.is_none() && intervalo);
        assert_eq!(p.j.modo, Modo::Atlas);
        let lucro = receita.expect("fim de expediente");
        let salario = match lucro {
            0..=1791 => 500,
            1792..=3071 => 1500,
            _ => 2000,
        };
        assert_eq!(p.j.f.dinheiro, saldo + salario);
        assert_eq!(p.j.f.dia, dia);
        assert!((p.j.f.minutos - inicio - 480.).abs() < 0.01);
        assert_eq!(serde_json::to_value(&p.j.f.bolsa).unwrap(), bolsa);
        assert_eq!(p.j.f.comida, carne);
        assert_eq!(anuncio, lucro >= 3072);
        assert_eq!(p.j.f.campanha.flag(247), anuncio);
        assert_eq!(p.j.f.campanha.recrutou(47), anuncio);
        assert_eq!(p.j.f.campanha.prosperidade(), if anuncio { 63 } else { 61 });
        assert_eq!(p.j.f.criacao.erros, 0);
        println!(
            "Monochromon, turno {tentativa} dia {dia} min {inicio:.2}, {vendas} vendas, lucro {lucro}, pagamento {salario}, saldo {} Bits",
            p.j.f.dinheiro
        );
        chegar(p, (44, 2));
        lucro
    }

    fn cuidados(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        if p.j.f.sono() {
            p.dormir_sem_cartao();
        }
        assert!(!p.j.f.banheiro() && !p.j.f.pede_comida() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (234, 5, 12));
    assert!(p.j.f.campanha.recrutou(28));
    assert_eq!(p.j.f.campanha.cidade().len(), 34);
    assert_eq!(p.j.f.campanha.penhasco(), 43);
    assert!(!p.j.f.campanha.flag(247));
    let reserva = [0, 4, 109].map(|id| bolsa::quantidade(&p.j.f, id));
    viagem(p);
    for tentativa in 1..=6 {
        if tentativa != 1 {
            // Uma tentativa abaixo do limiar também paga e desembarca na
            // porta. Voltar a pé pela 112, sem reabrir a ficha ou o sorteio.
            let y = p.cena.p.1;
            p.andar(&[(CIMA, y - 185.)]);
        }
        entrar(p);
        cuidados(p);
        assert!(p.j.f.minutos < 16. * 60.);
        let lucro = turno(p, tentativa);
        cuidados(p);
        if lucro >= 3072 {
            break;
        }
    }
    assert_eq!(p.cena.id, 44);
    let c = &p.j.f.campanha;
    assert!(c.flag(247) && c.recrutou(47) && c.loja());
    assert_eq!((c.cidade().len(), c.prosperidade()), (35, 63));
    assert_eq!([0, 4, 109].map(|id| bolsa::quantidade(&p.j.f, id)), reserva);
    assert!(!p.j.pc.salva() && p.j.luta.is_none());
    println!(
        "Monochromon, 35 moradores, 63 de prosperidade, {} Bits, {} Pilotos e {} penicos",
        p.j.f.dinheiro,
        bolsa::quantidade(&p.j.f, 22),
        bolsa::quantidade(&p.j.f, 32)
    );
    situacao_do_treino(p);
}

fn recrutar_bakemon(p: &mut Percurso) {
    assert_eq!((p.cena.id, p.j.f.dia), (204, 3));
    assert!(p.j.f.campanha.ponte_floresta() && p.j.f.campanha.recrutou(49));
    assert!(!p.j.f.campanha.recrutou(37));
    let erros = p.j.f.criacao.erros;
    let antes = (p.j.f.pv, p.j.f.pm, p.j.f.dinheiro);

    // Da horta de Palmon à passagem de Kunemon e à ponte da selva.
    p.andar(&[
        (DIR, 24.),
        (BAIXO, 68.),
        (DIR, 112.),
        (BAIXO, 360.),
        (ESQ, 32.),
    ]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 112.), (DIR, 288.), (BAIXO, 56.), (DIR, 48.)]);
    p.cruzar(53, 9);
    p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
    p.cruzar(112, 11);
    p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
    p.cruzar(111, 12);

    // Seguir pelo norte de TROP01, longe da aparição de Piximon.
    p.andar(&[(BAIXO, 64.), (DIR, 224.), (CIMA, 184.), (DIR, 64.)]);
    p.cruzar(110, 13);
    p.andar(&[
        (CIMA, 144.),
        (DIR, 280.),
        (CIMA, 160.),
        (DIR, 32.),
        (CIMA, 216.),
        (ESQ, 24.),
    ]);
    p.cruzar(110, 34);
    // Em DGHA01 os dois inimigos da passagem deixam uma fresta em x=416.
    p.andar(&[(CIMA, 280.), (DIR, 206.), (CIMA, 284.), (ESQ, 12.)]);
    p.cruzar(110, 35);
    p.andar(&[(DIR, 280.), (CIMA, 368.), (ESQ, 40.)]);

    // Evento 5 do cemitério, com as três respostas Sim, Sim e Não.
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Conversa);
    assert_eq!(p.j.autor, "Bakemon");
    assert!(p.j.fala.starts_with("Bakke-bakke?"));
    foto_conversa(p, "bakemon-pergunta");
    let pos = p.cena.p;
    for i in 1..=9 {
        let presente = p.j.f.campanha.interlocutor_presente();
        p.atualizar(if i == 7 { COMPARAR } else { OK }, DT);
        assert_eq!(p.j.f.campanha.fala_bakemon(), Some(i));
        assert!(!p.j.f.campanha.recrutou(37));
        assert_eq!(p.j.f.campanha.prosperidade(), 14);
        let saiu = presente && !p.j.f.campanha.interlocutor_presente();
        assert_eq!(saiu, i == 8);
        if i == 7 || i == 8 {
            let mut ciclos = 0;
            while campanha::transicao_bakemon(&p.j) {
                assert!(ciclos < 130);
                if ciclos == 21 || (i == 8 && ciclos == 80) {
                    assert!(!p.cena.quadro(
                        Path::new(DIR_RECURSOS),
                        &p.mundo,
                        &p.ilha,
                        &mut p.t,
                        &p.atores,
                        &mut p.j,
                        tecla(0),
                        0.
                    ));
                    foto_conversa(
                        p,
                        if i == 7 {
                            "bakemon-grito"
                        } else if ciclos == 21 {
                            "bakemon-fuga"
                        } else {
                            "bakemon-fuga-fim"
                        },
                    );
                }
                p.atualizar(if ciclos % 2 == 0 { OK } else { 0 }, DT);
                assert_eq!(p.j.f.campanha.fala_bakemon(), Some(i));
                assert!(!p.j.f.campanha.recrutou(37));
                ciclos += 1;
            }
            assert!((ciclos - if i == 7 { 51_i32 } else { 114_i32 }).abs() <= 1);
        }
        assert!(!p.cena.quadro(
            Path::new(DIR_RECURSOS),
            &p.mundo,
            &p.ilha,
            &mut p.t,
            &p.atores,
            &mut p.j,
            tecla(0),
            0.
        ));
        assert_eq!(p.cena.p, pos);
        assert_eq!(
            campanha::quadro_bakemon(&p.j, 35).unwrap().2.len(),
            if i <= 7 { 3 } else { 2 }
        );
        match i {
            2 => foto_conversa(p, "bakemon-opcoes"),
            3 => assert!(p.j.fala.starts_with("Bakke! Bakke bakke?")),
            5 => assert!(p.j.fala.starts_with("Bakkeee... bakke bakke?")),
            7 => foto_conversa(p, "bakemon-resposta"),
            8 => foto_conversa(p, "bakemon-anuncio"),
            9 => assert_eq!(p.j.fala, "Acho que deu certo."),
            _ => {}
        }
    }
    p.falas(1);
    assert!(p.j.f.campanha.recrutou(37));
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (12, 16));
    assert_eq!((p.j.f.pv, p.j.f.pm, p.j.f.dinheiro), antes);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.pc.salva());
    println!(
        "Bakemon, dia {} minuto {:.2}, {} PV, {} PM e prosperidade 16",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );
}

fn recrutar_seadramon(p: &mut Percurso) {
    // A mensagem dourada no rodapé é o sinal visível de mordida.
    // Ler apenas o painel da pesca, sem consultar a espécie sob a água.
    fn mordeu(p: &mut Percurso) -> bool {
        use crate::tela::{INK, SUN, W};
        let faixa = 638 * W..670 * W;
        p.t.px[faixa.clone()].fill(INK);
        p.j.pc.pesca.as_ref().unwrap().desenhar(&mut p.t, &p.j);
        p.t.px[faixa].contains(&SUN)
    }

    fn foto_pesca(p: &mut Percurso, nome: &str) {
        if std::env::var_os("DW_FOTOS_CAMPANHA").is_some() {
            p.j.pc
                .pesca
                .as_ref()
                .unwrap()
                .cena(&mut p.t, &p.j, &p.atores, &p.mundo);
            p.foto(nome);
        }
    }

    fn iscas(p: &Percurso) -> i32 {
        bolsa::quantidade(&p.j.f, 38) + bolsa::quantidade(&p.j.f, 39)
    }

    assert_eq!((p.cena.id, p.j.f.dia), (35, 3));
    assert!(p.j.f.campanha.recrutou(37) && p.j.f.campanha.tem_vara_velha());
    assert!(!p.j.f.campanha.recrutou(10));
    let erros = p.j.f.criacao.erros;
    let saldo = p.j.f.dinheiro;

    // Voltar à selva e parar na cabine de TROP02. O contador do
    // banheiro da savana foi suspenso durante a noite, não reiniciado.
    // Passar ao sul do Tsukaimon que surge em (311,206; 445,864).
    p.andar(&[(DIR, 40.), (BAIXO, 368.), (ESQ, 272.), (BAIXO, 96.)]);
    p.cruzar(111, 34);
    p.andar(&[(BAIXO, 80.), (BAIXO, 176.), (ESQ, 216.), (BAIXO, 336.)]);
    p.cruzar(111, 13);
    p.andar(&[(BAIXO, 56.), (ESQ, 80.), (BAIXO, 32.), (ESQ, 16.)]);
    assert_eq!(p.ilha.area(13).unwrap().celula(p.cena.p.0, p.cena.p.1), 120);
    println!(
        "Saída do cemitério, dia 3 minuto {:.2}, pedido de comida {}, erros {}",
        p.j.f.minutos,
        p.j.f.pede_comida(),
        p.j.f.criacao.erros
    );
    comer(p);
    assert_eq!(p.j.f.criacao.erros, erros, "na saída do cemitério");
    // Se já houver pedido, atender. A chegada ao lago tem de ocorrer
    // a tempo de alimentar o parceiro antes da pesca das oito.
    if p.j.f.banheiro() {
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Banheiro");
        p.falas(1);
        assert!(!p.j.f.banheiro());
        println!("Banheiro, dia 3 minuto {:.2}", p.j.f.minutos);
    }
    p.andar(&[(ESQ, 160.), (BAIXO, 472.), (ESQ, 8.)]);
    p.cruzar(111, 12);
    comer(p);
    p.andar(&[(ESQ, 40.), (BAIXO, 112.), (ESQ, 248.)]);
    p.cruzar(111, 11);
    p.andar(&[(ESQ, 368.), (CIMA, 160.)]);
    p.cruzar(110, 9);
    comer(p);
    p.andar(&[(ESQ, 408.), (BAIXO, 560.)]);
    p.cruzar(111, 1);
    p.andar(&[(DIR, 24.), (BAIXO, 192.), (ESQ, 592.), (CIMA, 64.)]);
    p.cruzar(110, 0);
    comer(p);
    p.andar(&[(BAIXO, 40.), (ESQ, 296.), (BAIXO, 192.)]);
    p.cruzar(112, 2);
    p.andar(&[
        (DIR, 64.),
        (BAIXO, 200.),
        (ESQ, 16.),
        (BAIXO, 200.),
        (ESQ, 304.),
    ]);
    p.cruzar(111, 6);
    p.andar(&[(ESQ, 360.)]);
    assert_eq!(p.ilha.area(6).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
    for _ in 0..30 {
        comer(p);
        if p.j.f.minutos >= 480. {
            break;
        }
        p.campo(0, 5.);
    }
    println!(
        "Lago, dia 3 minuto {:.2}, banheiro {}, erros {}",
        p.j.f.minutos,
        p.j.f.banheiro(),
        p.j.f.criacao.erros
    );
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.f.pede_comida());
    assert!((480.0..540.0).contains(&p.j.f.minutos));
    assert_eq!(bolsa::quantidade(&p.j.f, 115), 0);
    assert_eq!(p.j.f.campanha.vara(), Some(0));
    assert!(bolsa::cabe_uma(&p.j.f, 115));
    let estoque = iscas(p);
    assert!(estoque > 0);
    let mut tentativas = 0;
    loop {
        assert!(tentativas < 80, "sem mordida na passagem de Seadramon");
        tentativas += 1;
        original::abrir_menu(&mut p.j);
        p.atualizar(ESQ, DT);
        assert_eq!(p.j.escolha, 6);
        p.atualizar(OK, DT);
        assert!(p.j.pc.pesca.is_some());

        // Cada nova pescaria sorteia o cardume normalmente. Preparar o
        // arremesso curto quando a sombra grande se aproxima da margem.
        // A boia cai no ciclo 142, junto à rota das 8h. Nos ciclos 144
        // e 152 o guardião pode morder, antes da próxima janela dos demais.
        for ciclo in 1..=153 {
            let b = match ciclo {
                1 | 123 | 125 => OK,
                2..=10 => ESQ,
                _ => 0,
            };
            p.atualizar(b, DT);
        }
        if mordeu(p) {
            break;
        }
        p.atualizar(COMPARAR, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(iscas(p), estoque);
    }
    foto_pesca(p, "seadramon-mordida");
    // A isca só sai da mochila quando a boia afunda. Fisgar e recolher
    // antes do primeiro puxão, aproveitando a distância curta da margem.
    for _ in 0..64 {
        if iscas(p) != estoque {
            break;
        }
        p.atualizar(0, DT);
    }
    assert_eq!(iscas(p), estoque - 1);
    foto_pesca(p, "seadramon-fisgada");
    for quadro in 0..32 {
        if p.j.pc.pesca.is_none() {
            break;
        }
        // Um toque para fisgar, depois manter o mesmo botão pressionado.
        let k = Teclas {
            pressionadas: OK,
            novas: if quadro == 0 { OK } else { 0 },
            ..Default::default()
        };
        p.j.atualizar(k, DT, &mut p.som, &p.mundo);
    }
    assert!(p.j.pc.pesca.is_none());
    assert_eq!(p.j.pc.lago, campanha::EventoLago::Guardiao, "{}", p.j.fala);
    for _ in 0..3 {
        p.atualizar(OK, DT);
    }
    assert!(!p.j.f.campanha.mais_falas());
    assert_eq!(p.j.escolha, 0);
    crate::pesca::encontro(&mut p.t, &p.j, &p.atores, &p.mundo);
    interface::conversa(&mut p.t, &p.j);
    p.foto("seadramon-amizade");
    p.atualizar(OK, DT); // Vamos ser amigos.
    assert!(p.j.f.campanha.recrutou(10));
    assert_eq!(bolsa::quantidade(&p.j.f, 115), 1);
    assert_eq!(p.j.pc.lago, campanha::EventoLago::Viajar);
    for _ in 0..5 {
        p.atualizar(OK, DT);
    }
    assert!(!p.j.f.campanha.mais_falas());
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(p.j.f.criacao.erros, erros);
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (13, 18));
    crate::pesca::encontro(&mut p.t, &p.j, &p.atores, &p.mundo);
    interface::conversa(&mut p.t, &p.j);
    p.foto("seadramon-flauta");
    assert!(!p.j.pc.salva());
    println!(
        "Seadramon, dia {} minuto {:.2}, {} arremessos, uma isca, Flauta azul e prosperidade 18",
        p.j.f.dia, p.j.f.minutos, tentativas
    );
}

fn esperar_besouro(p: &mut Percurso, nome: &str, quadros: usize) {
    let inicio = p.cena.p;
    assert!(campanha::pausa_besouro(&p.j));
    let mut n = 0;
    while campanha::pausa_besouro(&p.j) {
        assert!(n < quadros);
        if matches!(n, 12 | 30 | 58 | 88 | 118) {
            foto_de_cena(p, &format!("{nome}-{n}"));
        }
        p.atualizar(0, DT);
        n += 1;
    }
    assert_eq!(n, quadros);
    assert_eq!(inicio, p.cena.p);
}
fn recrutar_kuwagamon(p: &mut Percurso) {
    assert_eq!(p.j.pc.lago, campanha::EventoLago::Viajar);
    let erros = p.j.f.criacao.erros;
    p.atualizar(OK, DT);
    p.falas(1);
    // Mesma travessia de roteiro consumida em main.rs, sem criar uma
    // partida nova. O destino vem da resposta a Seadramon.
    let (destino, entrada) = p.j.f.campanha.travessia().unwrap();
    assert_eq!((destino, entrada), (105, 0));
    let area = p.ilha.area(destino).unwrap();
    let chegada = area.spawn(entrada).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, area, Some(chegada)).unwrap();
    assert_eq!(p.cena.p, chegada);
    p.campo(0, 0.26);
    p.andar(&[(ESQ, 176.), (CIMA, 400.), (ESQ, 8.)]);
    p.cruzar(111, 106);
    p.andar(&[(ESQ, 352.), (CIMA, 88.)]);
    p.cruzar(111, 108);
    // Chegar ao Kuwagamon do norte, distinguindo-o dos dois outros.
    p.andar(&[(ESQ, 280.), (CIMA, 208.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.pc.lago, campanha::EventoLago::Kuwa, "{}", p.j.fala);
    assert_eq!(p.j.autor, "Kuwagamon");
    foto_conversa(p, "kuwagamon-academia");
    p.atualizar(BAIXO, DT);
    assert_eq!(p.j.escolha, 1);
    foto_conversa(p, "kuwagamon-resposta");
    let pos = p.cena.p;
    for i in 0..5 {
        p.atualizar(OK, DT);
        if i == 1 {
            esperar_besouro(p, "kuwagamon-gesto", 23);
            foto_de_cena(p, "kuwagamon-reacao");
        } else if i == 4 {
            esperar_besouro(p, "kuwagamon-corrida", 131);
        }
        let c = &p.j.f.campanha;
        assert!(!c.recrutou(51));
        assert_eq!(c.prosperidade(), 18);
        assert_eq!(c.interlocutor_presente(), i < 4);
        assert_eq!(
            campanha::quadro_besouro(&p.j, 108).unwrap().2.len(),
            if i < 4 { 3 } else { 2 }
        );
        if i == 3 {
            assert!(p.j.fala.contains("Vou para a cidade"));
            foto_de_cena(p, "kuwagamon-despedida");
        } else if i == 4 {
            assert!(p.j.fala.contains("foi para a cidade"));
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(p, "kuwagamon-anuncio");
        }
    }
    p.falas(1);
    assert!(campanha::quadro_besouro(&p.j, 108).is_none());
    assert_eq!(p.cena.p, pos);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(51) && !c.recrutou(19));
    assert_eq!((c.cidade().len(), c.prosperidade()), (14, 20));
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!(bolsa::quantidade(&p.j.f, 115), 1);
    assert!(!p.j.pc.salva());
    println!(
        "Kuwagamon, dia {} minuto {:.2}, {} PV, {} PM, prosperidade 20",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );
}

// Captura opcional em tempo de jogo. O vídeo usa o próprio caminho
// de atualização e o mesmo desenho da conversa no executável.
#[test]
fn previa_bakemon_na_janela() {
    let dir = std::env::var_os("DW_FILME_BAKEMON");
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(35).unwrap();
    p.cena = Passeio::abrir(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        a,
        Some((517.812, 253.332)),
    )
    .unwrap();
    p.campo(0, 0.26);
    p.campo(OK, DT);
    let mut total = 0;
    for i in 0..10 {
        let mut pausa = 0;
        assert_eq!(p.j.f.campanha.fala_bakemon(), Some(i));
        while pausa < [24, 34, 23, 26, 21, 27, 21, 34, 33, 26][i] {
            assert!(total < 540);
            if !campanha::transicao_bakemon(&p.j) {
                pausa += 1;
            }
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            p.t.px.copy_from_slice(&p.cena.fundo);
            interface::conversa(&mut p.t, &p.j);
            if let Some(d) = &dir {
                p.t.salvar(&Path::new(d).join(format!("quadro-{total:04}.png")));
            }
            total += 1;
            p.atualizar(0, DT);
        }
        p.atualizar(if i == 6 { COMPARAR } else { OK }, DT);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.f.campanha.recrutou(37));
    println!("Prévia de Bakemon, {total} quadros a 30 por segundo.");
}

#[test]
fn bakemon_clique_e_reacao_de_quarenta_ciclos() {
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(35).unwrap();
    p.cena = Passeio::abrir(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        a,
        Some((517.812, 253.332)),
    )
    .unwrap();
    p.campo(0, 0.26);
    p.campo(OK, DT);
    p.atualizar(OK, DT);
    p.atualizar(OK, DT);
    for (x, i) in [(640, 2), (460, 3), (820, 10)] {
        if i == 10 {
            p.atualizar(OK, DT);
        }
        let k = Teclas {
            mouse: (x, 607),
            ..tecla(CLICK)
        };
        p.j.atualizar(k, DT, &mut p.som, &p.mundo);
        assert_eq!(p.j.f.campanha.fala_bakemon(), Some(i));
    }
    assert!(campanha::transicao_bakemon(&p.j));
    for q in 0..40 {
        assert!(campanha::transicao_bakemon(&p.j));
        assert_eq!(campanha::pose_bakemon(&p.j).0, 29);
        if q == 30 {
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(&mut p, "bakemon-reacao");
        }
        p.atualizar(OK, 0.05);
        assert_eq!(p.j.modo, Modo::Conversa);
    }
    assert!(!campanha::transicao_bakemon(&p.j));
    assert!(!p.cena.quadro(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        &p.ilha,
        &mut p.t,
        &p.atores,
        &mut p.j,
        tecla(0),
        0.
    ));
    foto_conversa(&mut p, "bakemon-erro");
    assert_eq!(p.j.fala, "Será que deixei ele bravo?");
    assert_eq!(p.j.f.jogador, p.j.autor);
    assert_eq!(campanha::quadro_bakemon(&p.j, 35).unwrap().2.len(), 2);
    p.falas(1);
    assert!(!p.j.f.campanha.recrutou(37));
    assert_eq!(p.j.f.campanha.prosperidade(), 0);
}

#[test]
fn kuwagamon_recusa_e_cancelamento_mantem_os_tres_na_academia() {
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(108).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some((280., 154.))).unwrap();
    p.campo(0, 0.3);
    for (tecla, frase) in [
        (OK, "vou treinar."),
        (COMPARAR, "Poxa, que decepção!"),
        (VOLTAR, "Poxa, que decepção!"),
    ] {
        p.campo(OK, DT);
        assert_eq!(p.j.pc.lago, campanha::EventoLago::Kuwa);
        p.atualizar(tecla, DT);
        assert!(p.j.fala.contains(frase), "{}", p.j.fala);
        assert!(p.j.f.campanha.interlocutor_presente());
        assert!(!p.j.f.campanha.recrutou(51));
        p.falas(1);
        assert!(!p.j.f.campanha.interlocutor_presente());
        let mut ns = vec![];
        p.j.f.campanha.povoar_hora(108, 10, &mut ns);
        assert_eq!(ns.iter().filter(|n| n.id == 169).count(), 3);
    }
}

fn recrutar_patamon(p: &mut Percurso) {
    assert_eq!((p.cena.id, p.j.f.dia), (108, 3));
    let erros = p.j.f.criacao.erros;
    let c = &p.j.f.campanha;
    assert!(c.recrutou(10) && c.recrutou(51) && !c.recrutou(31));
    assert_eq!((c.cidade().len(), c.prosperidade()), (14, 20));
    assert_eq!(bolsa::quantidade(&p.j.f, 115), 1);

    // Caminhar até a margem sul dos besouros e tocar a Flauta azul.
    p.andar(&[(BAIXO, 208.), (DIR, 312.)]);
    p.cruzar(110, 106);
    p.andar(&[(BAIXO, 96.), (DIR, 304.)]);
    p.cruzar(110, 105);
    p.andar(&[(DIR, 24.), (BAIXO, 360.), (DIR, 200.)]);
    assert_eq!(p.ilha.area(105).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
    p.campo(OK, DT);
    assert_eq!(p.j.pc.lago, campanha::EventoLago::Flauta(105));
    foto_conversa(p, "flauta-volta");
    p.atualizar(OK, DT);
    p.falas(1);
    // Consumo do embarque autorizado por Seadramon, como na ida.
    let (destino, entrada) = p.j.f.campanha.travessia().unwrap();
    assert_eq!((destino, entrada), (6, 0));
    let area = p.ilha.area(destino).unwrap();
    let chegada = area.spawn(entrada).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, area, Some(chegada)).unwrap();
    assert_eq!(p.cena.p, chegada);
    p.campo(0, 0.26);
    p.andar(&[(DIR, 48.)]);
    p.cruzar(110, 2);
    // O primeiro Goburimon está à direita da chegada. Contornar pelo sul.
    p.andar(&[
        (BAIXO, 24.),
        (DIR, 408.),
        (CIMA, 400.),
        (ESQ, 192.),
        (CIMA, 32.),
    ]);
    p.cruzar(110, 0);
    p.andar(&[(CIMA, 256.), (ESQ, 16.)]);
    assert_eq!(p.ilha.area(0).unwrap().celula(p.cena.p.0, p.cena.p.1), 120);
    for _ in 0..25 {
        if p.j.f.banheiro() {
            break;
        }
        p.campo(0, 1.);
    }
    assert!(p.j.f.banheiro(), "minuto {}", p.j.f.minutos);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Banheiro");
    foto_conversa(p, "cabine-mayo01");
    p.falas(1);
    assert!(!p.j.f.banheiro());
    assert_eq!(p.j.f.criacao.erros, erros);
    println!("Banheiro de MAYO01, dia 3 minuto {:.2}", p.j.f.minutos);

    p.andar(&[(CIMA, 8.), (DIR, 368.), (BAIXO, 48.)]);
    p.cruzar(113, 1);
    p.andar(&[
        (BAIXO, 40.),
        (DIR, 568.),
        (CIMA, 232.),
        (ESQ, 88.),
        (CIMA, 8.),
    ]);
    p.cruzar(51, 9);
    p.andar(&[
        (CIMA, 496.),
        (ESQ, 136.),
        (CIMA, 32.),
        (ESQ, 48.),
        (CIMA, 32.),
    ]);
    p.cruzar(52, 180);
    comer(p);
    // Contornar Bakemon, que agora mora na praça. A loja física tem
    // porta dinâmica e o turno das seis é o de Biyomon.
    fn loja(p: &mut Percurso, id: usize) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, id);
    }
    p.andar(&[(ESQ, 256.), (BAIXO, 64.), (ESQ, 248.), (CIMA, 144.)]);
    loja(p, 216);
    p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Biyomon");
    foto_conversa(p, "biyomon-balcao");
    p.falas(1);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Loja);
    let saldo = p.j.f.dinheiro;
    let curas = bolsa::quantidade(&p.j.f, 0);
    assert_eq!(saldo, 1000);
    // Se Gabumon consumiu o estoque, vender o remédio de Tokomon por
    // 500 Bits, preservando as bandagens e a comida do terceiro dia.
    if curas < 4 {
        assert_eq!(bolsa::quantidade(&p.j.f, 14), 1);
        p.atualizar(DIR, DT);
        for _ in 0..(1 + usize::from(curas > 0)) {
            p.atualizar(BAIXO, DT);
        }
        p.atualizar(OK, DT);
        assert_eq!(bolsa::quantidade(&p.j.f, 14), 0);
        assert_eq!(p.j.f.dinheiro, saldo + 500);
        p.atualizar(ESQ, DT);
    }
    let compras = p.j.f.dinheiro / 100;
    for _ in 0..compras {
        p.atualizar(OK, DT);
    }
    p.atualizar(VOLTAR, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + compras);
    assert_eq!(p.j.f.dinheiro, 0);
    p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
    loja(p, 180);
    // O desembarque antigo da loja cai parcialmente no raio de Bakemon.
    // Usar as coordenadas após a separação normal de colisao::andar.
    let (x, y) = p.cena.p;
    p.andar(&[(ESQ, x - 18.), (BAIXO, 235. - y)]);
    p.cruzar(51, 109);
    p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
    p.cruzar(52, 111);
    p.andar(&[(CIMA, 32.), (ESQ, 528.), (CIMA, 96.), (ESQ, 24.)]);
    p.cruzar(111, 18);
    p.andar(&[
        (CIMA, 152.),
        (DIR, 144.),
        (CIMA, 72.),
        (ESQ, 8.),
        (CIMA, 32.),
        (ESQ, 88.),
        (CIMA, 192.),
        (ESQ, 144.),
        (CIMA, 32.),
        (ESQ, 8.),
        (CIMA, 152.),
        (DIR, 168.),
        (CIMA, 64.),
    ]);
    p.cruzar(111, 233);
    p.andar(&[(ESQ, 64.), (CIMA, 432.)]);
    p.cruzar(112, 19);
    comer(p);
    p.andar(&[(ESQ, 392.)]);
    p.cruzar(110, 20);
    comer(p);
    // Reutilizar a fresta entre Gotsumon e Goburimon.
    p.andar(&[
        (BAIXO, 32.),
        (ESQ, 5.),
        (BAIXO, 6.),
        (ESQ, 3.),
        (BAIXO, 6.),
        (ESQ, 2.),
        (BAIXO, 572.),
        (ESQ, 134.),
    ]);
    p.cruzar(51, 22);
    comer(p);
    p.andar(&[
        (ESQ, 120.),
        (BAIXO, 128.),
        (ESQ, 112.),
        (BAIXO, 8.),
        (ESQ, 16.),
        (BAIXO, 8.),
        (ESQ, 288.),
        (CIMA, 168.),
        (ESQ, 48.),
    ]);
    p.cruzar(111, 69);
    // Bifurcação ao norte de GIAS01. Ir direto a GIAS03.
    p.andar(&[(ESQ, 144.), (CIMA, 136.)]);
    p.cruzar(112, 70);
    p.andar(&[(CIMA, 712.), (DIR, 64.)]);
    p.cruzar(111, 71);
    p.andar(&[(DIR, 72.), (CIMA, 496.), (DIR, 256.)]);
    p.cruzar(111, 72);
    p.andar(&[(DIR, 192.)]);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert!(!p.j.f.pede_comida());
    println!(
        "GIAS03, dia {} minuto {:.2}: {} PV, {} PM e {} curas",
        p.j.f.dia,
        p.j.f.minutos,
        p.j.f.pv,
        p.j.f.pm,
        bolsa::quantidade(&p.j.f, 0)
    );

    // DG.SCN 202928, 203050 e 203230. As revanches começam pelas
    // respostas a Patamon, sem reentrar no mapa nem renovar recursos.
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Conversa);
    assert_eq!(p.j.fala, "Vou derrubar você!");
    foto_conversa(p, "patamon-abertura");
    p.atualizar(OK, DT);
    for rodada in 1..=3 {
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("desafio de Patamon");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (151, 1000, 1)
        );
        p.foto(&format!("patamon-duelo-{rodada}"));
        let antes = p.j.f.dinheiro;
        let mut fila = std::collections::VecDeque::new();
        for ciclo in 0..12_000 {
            let l = p.j.luta.as_ref().unwrap();
            if l.fase >= 3 {
                break;
            }
            let f = &p.j.f;
            let cura = bolsa::quantidade(f, 0) > 0;
            let b = if f.pv == 0 {
                fila.clear();
                OK
            } else if let Some(b) = fila.pop_front() {
                b
            } else if f.pv <= 620 && cura {
                // Com o chute real já não há a mesma sequência de ataques.
                // Usar os discos da mochila antes da faixa de nocaute de
                // Spinning Shot, que pode tirar mais de 500 PV.
                fila.push_back(OK);
                MENU
            } else if f.pm < 85 && bolsa::quantidade(f, 4) > 0 {
                if cura {
                    fila.push_back(BAIXO);
                }
                fila.push_back(OK);
                MENU
            } else if l.aceita_comando_final() {
                if ciclo % 2 == 0 {
                    ESPECIAL
                } else {
                    EXTRA
                }
            } else {
                0
            };
            p.atualizar(b, DT);
        }
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Patamon {rodada}: fase {}, {} PV, {} PM, {} curas, {} discos de PM, rival {} PV",
            l.fase,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4),
            l.ativo().pv
        );
        assert_eq!(l.fase, 3);
        assert_eq!(p.j.f.dinheiro - antes, 500);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        if rodada < 3 {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert!(p.j.fala.contains("[X]"), "{}", p.j.fala);
            assert!(!p.j.f.campanha.recrutou(31));
            assert!(campanha::refazer_quadro_patamon(&p.j, true));
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(p, &format!("patamon-revanche-{rodada}"));
            p.atualizar(OK, DT);
        }
    }
    p.campo(0, DT);
    assert!(p.j.fala.starts_with("Não consigo vencer!"), "{}", p.j.fala);
    foto_conversa(p, "patamon-despedida");
    for i in 1..=7 {
        assert_eq!(campanha::fala_final_patamon(&p.j), Some(i));
        assert!(p.j.f.campanha.interlocutor_presente());
        if i == 5 {
            let mut espera = 0;
            while campanha::transicao_patamon(&p.j) {
                espera += 1;
                assert!(espera <= 68);
                if matches!(espera, 16 | 39 | 63) {
                    let (anim, q) = campanha::pose_patamon(&p.j);
                    assert_eq!(anim, 28);
                    assert!(!p.cena.quadro(
                        Path::new(DIR_RECURSOS),
                        &p.mundo,
                        &p.ilha,
                        &mut p.t,
                        &p.atores,
                        &mut p.j,
                        tecla(0),
                        0.
                    ));
                    foto_conversa(p, &format!("patamon-gesto-{espera}"));
                    println!("EPAT #28 em {q:.2}");
                }
                p.atualizar(OK, DT);
            }
            assert_eq!(espera, 68);
        }
        if i == 6 {
            assert!(campanha::pose_patamon(&p.j).1 > 40.);
            assert!(!campanha::transicao_patamon(&p.j));
        }
        if i == 7 {
            assert_eq!(campanha::pose_patamon(&p.j).0, 0);
        }
        p.atualizar(OK, DT);
    }
    assert_eq!(campanha::fala_final_patamon(&p.j), Some(8));
    let mut espera = 0;
    while campanha::transicao_patamon(&p.j) {
        assert!(espera < 151);
        assert!(!p.j.f.campanha.recrutou(31));
        if matches!(espera, 6 | 11 | 54) {
            let elenco = campanha::quadro_patamon(&p.j, 72).unwrap().2;
            assert_eq!(elenco.len(), if espera == 54 { 2 } else { 3 });
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(p, &format!("patamon-saida-{espera}"));
        }
        p.atualizar(VOLTAR, DT);
        espera += 1;
    }
    assert!((150..=151).contains(&espera));
    assert!(!p.j.f.campanha.interlocutor_presente());
    assert!(!p.j.f.campanha.recrutou(31));
    assert_eq!(p.j.fala, "Patamon entrou para a cidade!");
    assert!(!p.cena.quadro(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        &p.ilha,
        &mut p.t,
        &p.atores,
        &mut p.j,
        tecla(0),
        0.
    ));
    foto_conversa(p, "patamon-anuncio");
    p.falas(1);
    let c = &p.j.f.campanha;
    assert!(c.recrutou(31));
    assert_eq!((c.cidade().len(), c.prosperidade()), (15, 21));
    assert_eq!(p.j.f.dinheiro, 1500);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!(bolsa::quantidade(&p.j.f, 115), 1);
    assert!(!p.j.pc.salva());
    println!(
        "Patamon, dia {} minuto {:.2}, {} PV, {} PM, 1.500 Bits e prosperidade 21",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm
    );
}

// A prévia começa depois das três vitórias. Ela usa a mesma fila de
// texto, áudio e gestos que o jogo, com a ficha deste ensaio isolado.
#[test]
fn patamon_despedida_na_janela() {
    let dir = std::env::var_os("DW_FILME_PATAMON");
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(72).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some((300., 394.))).unwrap();
    p.campo(0, 0.26);
    for _ in 0..3 {
        assert!(p.j.f.campanha.vitoria(72, 151).is_some());
    }
    p.campo(0, DT);
    let mut total = 0;
    for (i, leitura) in [39, 43, 44, 62, 43, 84, 76, 53].into_iter().enumerate() {
        let mut pausa = 0;
        println!("Patamon, fala {} começa no quadro {total}", i + 1);
        while pausa < leitura {
            assert!(total < 780);
            assert_eq!(campanha::fala_final_patamon(&p.j), Some(i + 1));
            assert!(!p.j.f.campanha.recrutou(31));
            if !campanha::transicao_patamon(&p.j) {
                pausa += 1;
            }
            if let Some(d) = &dir {
                assert!(!p.cena.quadro(
                    Path::new(DIR_RECURSOS),
                    &p.mundo,
                    &p.ilha,
                    &mut p.t,
                    &p.atores,
                    &mut p.j,
                    tecla(0),
                    0.
                ));
                p.t.px.copy_from_slice(&p.cena.fundo);
                interface::conversa(&mut p.t, &p.j);
                p.t.salvar(&Path::new(d).join(format!("quadro-{total:04}.png")));
            }
            total += 1;
            p.atualizar(0, DT);
        }
        p.atualizar(OK, DT);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.f.campanha.recrutou(31));
    println!("Prévia de Patamon, {total} quadros a 30 por segundo.");
}

#[test]
fn patamon_recusar_ou_cancelar_reinicia_as_duas_revanches() {
    let mut p = Percurso::iniciar();
    let mut atores = vec![];
    p.j.f.campanha.povoar_hora(72, 10, &mut atores);
    let n = *atores.iter().find(|n| n.id == 151).unwrap();
    for (rodada, fechar) in [(1, COMPARAR), (1, VOLTAR), (2, COMPARAR), (2, VOLTAR)] {
        for i in 1..=rodada {
            let fala = p.j.f.campanha.vitoria(72, 151).unwrap();
            assert!(fala.starts_with(if i == 1 {
                "Vamos de novo?"
            } else {
                "Só mais um pouco... Vamos, mais uma vez!"
            }));
            original::dialogo(&mut p.j, 72, n, &fala);
            if i < rodada {
                p.atualizar(OK, DT);
                assert!(p.j.luta.take().is_some());
            }
        }
        p.atualizar(fechar, DT);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.fala, "Assim não tem graça!");
        assert!(!p.j.f.campanha.revanche_patamon());
        assert!(!p.j.f.campanha.recrutou(31));
        p.falas(1);
        assert!(original::encontro(&mut p.j, 72, n, false));
        assert_eq!(p.j.fala, "Vou derrubar você!");
        assert!(p.j.luta.is_none());
        p.atualizar(OK, DT);
        assert!(p.j.luta.take().is_some());
    }
}

#[test]
fn penguinmon_entra_na_caverna_sem_cruzar_a_parede() {
    let mut p = Percurso::iniciar();
    let a = p.ilha.area(134).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some((160.28, 200.78))).unwrap();
    p.campo(0, 0.30);
    let inicio = p.cena.p;
    p.campo(OK, DT);
    for _ in 0..7 {
        p.atualizar(OK, DT);
    }
    for i in 0..45 {
        let (centro, zoom, atores) = campanha::curling::quadro_penguinmon(&p.j, 134).unwrap();
        assert_eq!(atores.len(), 3);
        let cam = crate::paisagem::Camera::nova(
            p.mundo
                .obter(crate::atlas::indice_malha("FRZL15").unwrap())
                .unwrap(),
            centro,
            zoom,
        );
        let (x, y) = cam.tela(atores[2].1);
        assert!(
            (400.0..470.0).contains(&x) && (250.0..390.0).contains(&y),
            "quadro {i}, pés {x},{y}"
        );
        let (tx, ty) = cam.tela(atores[0].1);
        assert!((tx - x).hypot(ty - y) > 114., "sobreposição no quadro {i}");
        assert_eq!(p.cena.p, inicio);
        if matches!(i, 0 | 16 | 32 | 37 | 42) {
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            if i == 32 {
                // Conferir a silhueta acima do tronco. Os pés podem estar
                // bem posicionados mesmo que a parede recorte a cabeça.
                let mut roxo = 0;
                for linha in p
                    .cena
                    .fundo
                    .chunks_exact(crate::tela::W)
                    .take(y as usize - 62)
                    .skip(y as usize - 122)
                {
                    for &cor in &linha[x as usize - 65..x as usize + 65] {
                        if (cor & 255) > 135 && ((cor >> 8) & 255) < 105 {
                            roxo += 1;
                        }
                    }
                }
                assert!(
                    roxo > 1200,
                    "Cabeça de Penguinmon encoberta, apenas {roxo} pixels visíveis"
                );
            }
            foto_conversa(&mut p, &format!("penguinmon-caverna-{i}"));
        }
        p.atualizar(0, DT);
    }
    assert_eq!(p.cena.p, inicio);
    assert!(!campanha::curling::transicao_penguinmon(&p.j));
}

fn recrutar_penguinmon(p: &mut Percurso) {
    use crate::pista::Pista;

    fn pista(p: &Percurso) -> &Pista {
        p.j.pc
            .curling
            .as_ref()
            .expect("pista de Penguinmon")
            .tabuleiro()
    }
    fn foto_pista(p: &mut Percurso, nome: &str) {
        if std::env::var_os("DW_FOTOS_CAMPANHA").is_some() {
            assert!(campanha::curling::cena(&mut p.t, &p.j, &p.atores, &p.mundo));
            p.foto(nome);
        }
    }
    // Escolher o lançamento da primeira pedra disponível. Somente as
    // peças em repouso entram no cálculo. Avaliar o próprio lance em
    // uma cópia, sem consultar a IA, o sorteio ou o próximo lançamento.
    fn mira(tab: &Pista, i: usize) -> (i32, i32) {
        let [eu, rival] = tab.placar;
        let mut melhor = (i32::MIN, 0, 1);
        let fundo = [18, 15, 22, 18][tab.pedras[0][i].tipo];
        for d in [
            4i32, 1, 6, -3, 8, 12, 13, 14, 15, 10, 16, -8, 19, -13, 21, 23, -16, 26,
        ] {
            // Em d quadros a mira acelera 1 + 2 + ... + |d|.
            let ang = -1024 + d * (d.abs() + 1) / 2;
            for delta in [0, 1, -1, 2, -2, -3, -4, 3, -5, 5, -6, 7, 9, 11] {
                let f = fundo + delta;
                let mut tentativa = tab.clone();
                if !tentativa.lancar(i, ang, f * 100) {
                    continue;
                }
                for _ in 0..360 {
                    if tentativa.passo() {
                        break;
                    }
                }
                if tentativa.movendo {
                    continue;
                }
                let [a, b] = tentativa.placar;
                let zona = tentativa.pedras[0][i].zona;
                let ganho = (a - eu) - (b - rival);
                // Preferir os dois pontos do canto esquerdo, fora da
                // linha central, e valorizar a retirada da pedra rival.
                let nota = 100 * ganho + 10 * (a - eu) + if zona == 4 { 4 } else { 0 };
                if nota > melhor.0 {
                    melhor = (nota, d, f);
                }
                if ganho > 2 || (ganho == 2 && zona == 4 && rival <= 0) {
                    return (d, f);
                }
            }
        }
        assert_ne!(melhor.0, i32::MIN);
        (melhor.1, melhor.2)
    }

    let erros = p.j.f.criacao.erros;
    let antes = (p.j.f.pv, p.j.f.pm, p.j.f.dinheiro);
    assert_eq!((p.cena.id, p.j.f.dia), (72, 3));
    assert!(p.j.f.campanha.recrutou(31) && !p.j.f.campanha.recrutou(57));
    assert_eq!(p.j.f.campanha.prosperidade(), 21);
    // O grupo comum de GIAS03 só volta na próxima visita.
    // Verificar a posição real depois de sair da cena de Patamon.
    p.campo(0, DT);
    let (x, y) = p.cena.p;
    p.andar(&[(DIR, 322. - x), (BAIXO, 540. - y), (DIR, 420.)]);
    p.cruzar(112, 77);
    p.andar(&[(DIR, 280.), (CIMA, 200.), (DIR, 176.), (CIMA, 256.)]);
    p.cruzar(113, 138);
    p.andar(&[(CIMA, 280.), (ESQ, 368.), (CIMA, 288.), (ESQ, 96.)]);
    p.cruzar(111, 139);
    p.andar(&[
        (CIMA, 88.),
        (ESQ, 312.),
        (CIMA, 392.),
        (DIR, 8.),
        (CIMA, 24.),
        (DIR, 296.),
        (CIMA, 192.),
    ]);
    p.cruzar(112, 115);
    // Na curva da floresta a proximidade é consultada antes do
    // movimento. Não atribuir o tempo de todo o corredor a essa curva.
    p.andar(&[
        (DIR, 16.),
        (CIMA, 488.),
        (CIMA, 48.),
        (DIR, 56.),
        (DIR, 240.),
        (CIMA, 56.),
    ]);
    p.cruzar(111, 116);

    // Sem o encanto, MIST02/51 ora leva a MIST03, ora a MIST07.
    // MIST03/53 pode trazer a dupla de volta ao início de MIST02.
    // Escolher sempre a passagem leste. Deixar o motor sortear cada
    // visita e só reagir ao destino visualizado depois da transição.
    assert!(p.j.f.campanha.nevoa_densa());
    let mut portas = 0;
    while p.cena.id != 121 {
        assert!(portas < 24, "não encontrou a passagem de MIST07");
        let origem = p.cena.id;
        let gatilho = match origem {
            116 => {
                p.andar(&[(BAIXO, 112.), (DIR, 664.), (CIMA, 8.)]);
                51
            }
            117 => {
                p.andar(&[(BAIXO, 64.), (DIR, 560.), (CIMA, 144.), (DIR, 112.)]);
                53
            }
            _ => unreachable!(),
        };
        let a = p.ilha.area(origem).unwrap();
        assert_eq!(a.saida(p.cena.p.0, p.cena.p.1).unwrap().gatilho, gatilho);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        assert!(matches!(
            (origem, p.cena.id),
            (116, 117 | 121) | (117, 116 | 121)
        ));
        assert_eq!(p.ilha.area(p.cena.id).unwrap().spawn(0), Some(p.cena.p));
        p.campo(0, 0.26);
        portas += 1;
        comer(p);
    }
    p.andar(&[(DIR, 104.), (CIMA, 440.), (DIR, 328.), (CIMA, 24.)]);
    p.cruzar(112, 95);
    // Dar a volta pelo sul de Garurumon sem iniciar a primeira revanche.
    p.andar(&[
        (DIR, 64.),
        (BAIXO, 112.),
        (DIR, 536.),
        (CIMA, 200.),
        (DIR, 80.),
        (CIMA, 80.),
        (DIR, 120.),
        (CIMA, 48.),
    ]);
    p.cruzar(110, 94);
    p.andar(&[(CIMA, 272.), (DIR, 440.), (CIMA, 56.)]);
    p.cruzar(110, 93);
    p.andar(&[(ESQ, 24.), (BAIXO, 144.), (DIR, 360.)]);
    // Em FRZL12 a chegada toca o raio de um SnowAgumon. Verificar a
    // distância real depois da separação e contornar os dois por cima.
    let entrada = p
        .ilha
        .area(93)
        .unwrap()
        .saida(p.cena.p.0, p.cena.p.1)
        .unwrap();
    assert_eq!((entrada.gatilho, entrada.destino), (110, 96));
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 96);
    let (x, y) = p.cena.p;
    assert!((x - entrada.chegada.0).hypot(y - entrada.chegada.1) < 3.);
    p.andar(&[
        (CIMA, y - 195.),
        (DIR, 179. - x),
        (BAIXO, 84.),
        (DIR, 80.),
        (BAIXO, 98.),
        (DIR, 136.),
        (BAIXO, 240.),
        (DIR, 264.),
    ]);
    p.cruzar(111, 132);
    p.andar(&[(DIR, 160.), (BAIXO, 168.), (DIR, 264.), (CIMA, 24.)]);
    // A porta 114 chega pela esquerda. A 113 desembarca na outra margem.
    p.cruzar(114, 134);
    p.andar(&[(DIR, 64.)]);
    comer(p);
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!((p.j.f.pv, p.j.f.pm, p.j.f.dinheiro), antes);
    println!(
        "Praia dos Icebergs, dia {} minuto {:.2}, {} portas de névoa",
        p.j.f.dia, p.j.f.minutos, portas
    );

    let mochila = serde_json::to_value(&p.j.f.bolsa).unwrap();
    p.campo(OK, DT);
    // O quadro de aproximação ainda é de caminhada. A pausa começa
    // quando o convite já está aberto e cobre a partida até o placar.
    assert_eq!(p.j.autor, "Penguinmon");
    let hora = p.j.f.minutos;
    foto_conversa(p, "penguinmon-convite");
    for _ in 0..7 {
        p.atualizar(OK, DT);
    }
    for i in 0..45 {
        assert!(campanha::curling::marcha_penguinmon(&p.j).is_some());
        if matches!(i, 12 | 30 | 36 | 42) {
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(p, &format!("penguinmon-entrada-{i}"));
        }
        p.atualizar(0, DT);
    }
    assert!(!campanha::curling::transicao_penguinmon(&p.j));
    p.atualizar(COMPARAR, DT); // Pular a demonstração da primeira partida.
    for i in 0..5 {
        let tab = pista(p);
        assert_eq!((tab.vez, tab.usadas[0], tab.movendo), (0, i, false));
        let (d, f) = mira(tab, i);
        p.atualizar(OK, DT);
        for _ in 0..d.abs() {
            p.atualizar(if d < 0 { ESQ } else { DIR }, DT);
        }
        if i == 0 {
            foto_pista(p, "penguinmon-mira");
        }
        p.atualizar(OK, DT);
        for _ in 0..f {
            p.atualizar(0, DT);
        }
        p.atualizar(OK, DT);
        assert!(pista(p).movendo);
        for _ in 0..1000 {
            p.atualizar(0, DT);
            let tab = pista(p);
            if tab.resultado().is_some() || (!tab.movendo && tab.vez == 0) {
                break;
            }
        }
        let tab = pista(p);
        assert_eq!(tab.usadas[0], i + 1);
        println!(
            "Curling {}: mira {d}, força {}, placar {:?}",
            i + 1,
            f * 100,
            tab.placar
        );
    }
    assert_eq!(pista(p).usadas, [5, 5]);
    let resultado = pista(p).resultado().unwrap();
    foto_pista(p, "penguinmon-placar");
    assert_ne!(resultado, 0, "placar {:?}", pista(p).placar);
    assert_eq!(p.j.f.minutos, hora);
    p.atualizar(OK, DT);
    assert!(p.j.pc.curling.is_none());
    assert!(!p.j.f.campanha.recrutou(57));
    // Somente o placar perfeito acrescenta duas falas e a medalha.
    assert_eq!(
        p.j.f.campanha.medalhas().any(|(id, _)| id == 8),
        resultado == 2
    );
    if resultado == 2 {
        p.atualizar(OK, DT);
        p.atualizar(OK, DT);
    }
    assert!(p.j.fala.starts_with("Incrível!"), "{}", p.j.fala);
    let foto = |p: &mut Percurso, nome: &str| {
        assert!(!p.cena.quadro(
            Path::new(DIR_RECURSOS),
            &p.mundo,
            &p.ilha,
            &mut p.t,
            &p.atores,
            &mut p.j,
            tecla(0),
            0.
        ));
        foto_conversa(p, nome);
    };
    foto(p, "penguinmon-promessa");
    for _ in 0..3 {
        assert!(p.j.f.campanha.interlocutor_presente());
        p.atualizar(OK, DT);
    }
    assert!(!p.j.f.campanha.interlocutor_presente());
    assert!(!p.j.f.campanha.recrutou(57));
    assert_eq!(p.j.autor, "Cidade Arquivo");
    for i in 0..90 {
        assert!(campanha::curling::saida_penguinmon(&p.j));
        if matches!(i, 7 | 18 | 65) {
            foto(p, &format!("penguinmon-saida-{i}"));
        }
        p.atualizar(OK, DT);
    }
    assert!(!campanha::curling::saida_penguinmon(&p.j));
    assert!(!p.j.f.campanha.recrutou(57));
    foto(p, "penguinmon-anuncio");
    p.falas(1);
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (16, 22));
    assert_eq!(p.j.f.criacao.erros, erros);
    assert_eq!(serde_json::to_value(&p.j.f.bolsa).unwrap(), mochila);
    assert_eq!((p.j.f.pv, p.j.f.pm, p.j.f.dinheiro), antes);
    assert!(!p.j.pc.salva());
    println!(
        "Penguinmon, dia {} minuto {:.2}, {} PV, {} PM, {} Bits e prosperidade 22",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm, p.j.f.dinheiro
    );
}

// Continuação da mesma ficha. Não reabre o inventário se o item
// iniciar a viagem, cuja troca de área pertence ao laço de main.rs.
fn usar_no_campo(p: &mut Percurso, item: u8) {
    let antes = bolsa::quantidade(&p.j.f, item);
    assert!(antes > 0, "falta item {item}");
    original::abrir_menu(&mut p.j);
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Bolsa);
    let pos = p.j.f.ordem_itens.iter().position(|&v| v == item).unwrap();
    for _ in 0..pos / 2 {
        p.atualizar(BAIXO, DT);
    }
    if pos % 2 == 1 {
        p.atualizar(DIR, DT);
    }
    assert_eq!(p.j.escolha, pos);
    p.atualizar(OK, DT);
    p.atualizar(OK, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, item), antes - 1);
    if item == 22 {
        assert_eq!(p.j.modo, Modo::Campo);
        assert!(p.j.viagem.is_some());
        crate::voltar_de_piloto(&mut p.j, &p.ilha);
        assert!(p.j.viagem.is_none());
        let (area, entrada) = p.j.f.exploracao.take().unwrap();
        assert_eq!(area, 204);
        let a = p.ilha.area(area).unwrap();
        assert_eq!(Some(entrada), a.spawn(0));
        assert!((entrada.0 - 451.898).hypot(entrada.1 - 617.144) < 0.01);
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(entrada)).unwrap();
        p.j.veio = Modo::Campo;
        p.j.modo = Modo::Atlas;
        p.campo(0, 0.26);
    } else {
        for b in [VOLTAR, 0, VOLTAR] {
            p.atualizar(b, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
    }
}

fn situacao_do_treino(p: &Percurso) {
    let f = &p.j.f;
    let c = &f.criacao;
    println!("Longevidade {} h, geração {}, vidas {}", f.longevidade(), f.geracao(), f.vidas());
    println!("Dia {} min {:.2} área {} {:?}, {} h, {:?} peso {} disciplina {} felicidade {} fadiga {} erros {}. Carne {}/{}, Greymon {:?}, Centarumon {:?}",
        f.dia, f.minutos, p.cena.id, p.cena.p, f.progresso(5).horas, c.atributos, c.peso,
        c.disciplina, c.felicidade, c.cansaco, c.erros, f.comida, bolsa::quantidade(f, 39),
        f.progresso(5).ok, f.progresso(36).ok);
}

fn retornar_do_gelo(p: &mut Percurso) {
    fn porta(p: &mut Percurso, destino: usize) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, destino);
    }
    assert_eq!(p.cena.id, 134);
    assert!(p.j.f.campanha.recrutou(57));
    situacao_do_treino(p);
    let (x, y) = p.cena.p;
    p.andar(&[(ESQ, x - 20.), (BAIXO, 205. - y)]);
    p.cruzar(110, 132);
    p.andar(&[(ESQ, 32.), (BAIXO, 512.), (ESQ, 192.)]);
    p.cruzar(112, 133);
    p.andar(&[
        (BAIXO, 82.),
        (DIR, 313.),
        (BAIXO, 150.),
        (DIR, 69.),
        (BAIXO, 105.),
    ]);
    let carne = bolsa::quantidade(&p.j.f, 39);
    assert!(carne > 0);
    let antes = bolsa::quantidade(&p.j.f, 22);
    use campanha::EventoGelo::*;
    p.campo(OK, DT);
    assert_eq!(p.j.pc.inverno, Saudacao { posto: 1 });
    foto_conversa(p, "mojyamon-praia");
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Colecionador { posto: 1 });
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Trocas { posto: 1, linha: 0 });
    foto_conversa(p, "mojyamon-piloto");
    p.atualizar(OK, DT);
    assert_eq!(
        p.j.pc.inverno,
        Confirmar {
            posto: 1,
            linha: 0,
            sim: true
        }
    );
    assert_eq!(bolsa::quantidade(&p.j.f, 39), carne);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), antes);
    foto_conversa(p, "mojyamon-confirmar");
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Recibo { posto: 1 });
    assert_eq!(bolsa::quantidade(&p.j.f, 39), carne - 1);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), antes + 1);
    foto_conversa(p, "mojyamon-recibo");
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    usar_no_campo(p, 22);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), antes);
    assert_eq!(p.cena.id, 204);
    assert_eq!(p.j.f.campanha.prosperidade(), 22);
    assert!(!p.j.f.campanha.recrutou(52));
    assert!(p.j.f.campanha.trocou_no_leste());
    p.foto("mojyamon-retorno");
    p.andar(&[(ESQ, 12.)]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
    porta(p, 216);
    p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Patamon");
    foto_conversa(p, "patamon-balcao");
    p.falas(1);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Loja);
    let saldo = p.j.f.dinheiro;
    let curas = bolsa::quantidade(&p.j.f, 0);
    let carne = p.j.f.comida;
    let penicos = bolsa::quantidade(&p.j.f, 32);
    // Reservar quatro carnes para compensar o atraso nos portais da névoa.
    // Carne e penico são as duas últimas posições da prateleira.
    p.atualizar(CIMA, DT);
    for _ in 0..16 {
        p.atualizar(OK, DT);
    }
    assert_eq!(p.j.f.comida, carne + 16);
    for b in [CIMA, OK, BAIXO, BAIXO] {
        p.atualizar(b, DT);
    }
    assert_eq!(bolsa::quantidade(&p.j.f, 32), penicos + 1);
    for _ in 0..4 {
        p.atualizar(OK, DT);
    }
    assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + 4);
    assert_eq!(p.j.f.dinheiro, saldo - 1500);
    p.atualizar(VOLTAR, DT);
    println!("Almoço na loja às {:.2}, pedido {}, erros {}",p.j.f.minutos,p.j.f.pede_comida(),p.j.f.criacao.erros);
    assert_eq!(p.j.f.criacao.erros,0);
    usar_no_campo(p, 38);
    assert!(!p.j.f.pede_comida());
    p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
    porta(p, 180);
    let (x, y) = p.cena.p;
    p.andar(&[(ESQ, x - 18.), (BAIXO, 235. - y)]);
    p.cruzar(51, 109);
    p.andar(&[(ESQ, 248.), (CIMA, 184.), (DIR, 8.)]);
    p.cruzar(110, 112);
    p.andar(&[(CIMA, 120.), (ESQ, 136.)]);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

fn evoluir_na_academia(p: &mut Percurso) {
    fn treino(p: &mut Percurso, posto: usize) {
        let antes = p.j.f.minutos;
        assert_eq!(p.j.f.amigo, 3);
        assert!(!p.j.f.sono() && !p.j.f.banheiro());
        p.campo(OK, DT);
        assert_eq!(p.j.pc.tela, Pagina::Treino);
        assert_eq!(p.j.pc.posto, posto);
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.tela, Pagina::Sessao);
        p.atualizar(OK, DT);
        assert!((p.j.f.minutos - antes - 60.).abs() < 0.1);
        foto_conversa(p, &format!("greymon-treino-{posto}"));
        p.falas(1);
        situacao_do_treino(p);
        assert_eq!(p.j.f.criacao.erros, 0);
    }
    fn elogio(p: &mut Percurso) {
        let disciplina = p.j.f.criacao.disciplina;
        original::abrir_menu(&mut p.j);
        for b in [BAIXO, OK] {
            p.atualizar(b, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.criacao.disciplina, (disciplina - 5).max(0));
    }
    fn intervalo(p: &mut Percurso) {
        // O banheiro foi usado na tarde do dia 3. O relógio fica suspenso
        // durante a noite. A pausa do meio da manhã cobre o novo pedido,
        // mesmo quando o cansaço adiantou a hora de dormir.
        if p.j.f.minutos >= 518. && bolsa::quantidade(&p.j.f, 32) > 0 {
            for _ in 0..41 {
                comer(p);
                if p.j.f.banheiro() {
                    break;
                }
                p.campo(0, 5.);
            }
            assert!(p.j.f.banheiro());
            usar_no_campo(p, 32);
            assert!(!p.j.f.banheiro());
        }
        comer(p);
        assert_eq!(p.j.f.criacao.erros, 0);
    }
    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (112, 3, 3));
    // O almoço já foi servido no balcão antes do fim do pedido.
    assert!(!p.j.f.pede_comida());
    assert_eq!(p.j.f.criacao.erros,0);
    assert!(p.j.f.minutos < 900.);
    for _ in 0..2 {
        if p.j.f.criacao.atributos[2] < 105 {
            treino(p, 3);
        }
    }
    assert!(p.j.f.criacao.atributos[2] >= 100);
    p.andar(&[(ESQ, 56.), (CIMA, 112.)]);
    while p.j.f.minutos < 943. && p.j.f.criacao.atributos[3] < 100 {
        treino(p, 2);
    }
    p.andar(&[
        (DIR, 128.),
        (BAIXO, 256.),
        (DIR, 208.),
        (CIMA, 48.),
        (DIR, 80.),
    ]);
    p.cruzar(51, 204);
    p.andar(&[(DIR, 56.)]);
    for _ in 0..45 {
        if p.j.f.banheiro() {
            break;
        }
        p.campo(0, 3.);
    }
    assert!(p.j.f.banheiro());
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Banheiro");
    p.falas(1);
    p.andar(&[
        (DIR, 368.),
        (CIMA, 216.),
        (ESQ, 124.),
        (CIMA, 60.79),
        (ESQ, 8.33),
    ]);
    for _ in 0..40 {
        comer(p);
        if p.j.f.sono() {
            break;
        }
        p.campo(0, 5.);
    }
    assert!(p.j.f.sono() && !p.j.f.banheiro());
    situacao_do_treino(p);
    original::abrir_menu(&mut p.j);
    for b in [BAIXO, ESQ, OK, BAIXO] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.pc.tela, Pagina::Dormir);
    assert_eq!(p.j.escolha, 1);
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.dia, 4);
    assert_eq!(p.j.f.colheu, 3);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Palmon");
    assert_eq!(p.j.f.colheu, 4);
    foto_conversa(p, "horta-dia4");
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    p.andar(&[
        (DIR, 8.),
        (BAIXO, 64.),
        (DIR, 128.),
        (BAIXO, 184.),
        (ESQ, 448.),
        (BAIXO, 64.),
    ]);
    p.cruzar(111, 112);
    p.andar(&[(BAIXO, 40.), (ESQ, 248.), (CIMA, 240.), (ESQ, 120.)]);
    situacao_do_treino(p);
    // Não atingir os 25 kg antes da hora. Uma evolução concorrente
    // poderia passar primeiro no critério de peso, erros e disciplina.
    while p.j.f.criacao.atributos[3] < 100 {
        intervalo(p);
        treino(p, 2);
    }
    p.andar(&[(DIR, 112.), (CIMA, 144.)]);
    // A defesa também elevou INT. Projete apenas o múltiplo dos
    // ganhos normais de INT para escolher quantas corridas serão úteis.
    let [_, _, atq, def, _, int] = p.j.f.criacao.atributos;
    // O Agumon deste trajeto recebe 9 de INT na aula após Kuwagamon.
    let aula = if p.j.f.campanha.recrutou(51) { 9 } else { 8 };
    let prevista = int + ((100 - int).max(0) + aula - 1) / aula * aula;
    let alvo_vel = (3 * prevista - atq - def).max(100);
    while p.j.f.criacao.atributos[4] < alvo_vel {
        intervalo(p);
        treino(p, 0);
    }
    // O relógio natural de 72 h ainda não fechou. Antes da aula final,
    // melhorar também os PM e a defesa para a travessia do Santuário.
    p.andar(&[(DIR, 160.), (CIMA, 68.)]);
    for _ in 0..3 {
        if p.j.f.progresso(5).horas >= 70 || p.j.f.criacao.cansaco >= 59 {
            break;
        }
        intervalo(p);
        treino(p, 4);
    }
    p.andar(&[(BAIXO, 68.), (ESQ, 340.), (CIMA, 72.)]);
    while p.j.f.criacao.atributos[5] < 100 {
        intervalo(p);
        if p.j.f.criacao.atributos[5] >= 100 - aula {
            for _ in 0..96 {
                intervalo(p);
                if p.j.f.progresso(5).horas >= 71 {
                    break;
                }
                p.campo(0, 5.);
            }
            assert!(p.j.f.progresso(5).horas >= 71);
            // Elogiar o parceiro pelo treino. Impedir que a disciplina
            // sozinha complete o bônus de Centarumon antes da última aula.
            while p.j.f.criacao.disciplina >= 60 {
                elogio(p);
            }
            while p.j.f.criacao.peso < 25 {
                let item = if bolsa::quantidade(&p.j.f, 39) > 0 {
                    39
                } else {
                    38
                };
                usar_no_campo(p, item);
            }
            assert_eq!(p.j.f.natural(), None);
        }
        treino(p, 5);
    }
    situacao_do_treino(p);
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(p.j.f.progresso(5).pronto);
    assert_eq!(p.j.f.natural(), Some(5));
    p.atualizar(0, DT);
    assert_eq!(p.j.modo, Modo::Evoluir);
    assert_eq!(p.j.anterior, 3);
    for _ in 0..100 {
        if p.j.modo == Modo::Atlas {
            break;
        }
        p.atualizar(0, DT);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.amigo, 5);
    assert!(!p.j.pc.salva());
    assert!(!p.j.f.equipados.is_empty());
    p.campo(0, DT);
    p.foto("greymon-academia");
    println!(
        "Greymon na academia, dia {} min {:.2}, {} PV, {} PM, técnicas {:?}",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm, p.j.f.equipados
    );
}

// Após evoluir_na_academia. A comida maior que sobra é a passagem de volta.
fn alimentar_greymon(p: &mut Percurso) {
    for _ in 0..5 {
        if !p.j.f.pede_comida() {
            break;
        }
        if p.j.f.comida > 0 {
            usar_no_campo(p, 38);
        } else {
            assert!(
                bolsa::quantidade(&p.j.f, 39) > 1,
                "reservar a troca de Mojyamon"
            );
            usar_no_campo(p, 39);
        }
    }
    assert!(!p.j.f.pede_comida());
    assert_eq!(p.j.f.criacao.erros, 0);
}

fn preparar_santuario(p: &mut Percurso) {
    assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (112, 5, 4));
    situacao_do_treino(p);
    p.andar(&[(DIR, 216.), (BAIXO, 448.), (DIR, 264.), (CIMA, 32.)]);
    p.cruzar(51, 204);
    p.andar(&[(DIR, 56.)]);
    let mut usou = false;
    for _ in 0..84 {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            p.campo(OK, DT);
            assert_eq!(p.j.autor, "Banheiro");
            p.falas(1);
            usou = true;
        }
        if p.j.f.sono() {
            break;
        }
        p.campo(0, 5.);
    }
    assert!(p.j.f.sono() && !p.j.f.banheiro());
    original::abrir_menu(&mut p.j);
    for b in [BAIXO, ESQ, OK, BAIXO] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.pc.tela, Pagina::Dormir);
    assert_eq!(p.j.escolha, 1);
    p.atualizar(OK, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.dia, 5);
    // Se a luta de Patamon ou a névoa tiverem atrasado a evolução,
    // o pedido pode ser feito nos primeiros minutos da manhã.
    if !usou {
        println!("Ao acordar, {:.2}, dia {}, fome {}, banheiro {}",p.j.f.minutos,p.j.f.dia,p.j.f.pede_comida(),p.j.f.banheiro());
        for _ in 0..86 {
            alimentar_greymon(p);
            if p.j.f.banheiro() {
                break;
            }
            p.campo(0, 5.);
        }
        println!("Primeiro pedido após a evolução, {:.2}, dia {}",p.j.f.minutos,p.j.f.dia);
        assert!(p.j.f.banheiro());
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Banheiro");
        p.falas(1);
    }
    p.andar(&[
        (DIR, 368.),
        (CIMA, 216.),
        (ESQ, 124.),
        (CIMA, 60.79),
        (ESQ, 8.33),
    ]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Palmon");
    assert_eq!(p.j.f.colheu, 5);
    foto_conversa(p, "horta-dia5");
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    while p.j.f.minutos < 360. {
        p.campo(0, 5.);
    }
    alimentar_greymon(p);
    // Evolução às 15h. Uma carne às 16h, mais quatro às 6h.
    // Duas porções de Palmon cobrem o almoço. A terceira será trocada.
    situacao_do_treino(p);
    assert!(bolsa::quantidade(&p.j.f, 39) >= 3);
    while p.j.f.minutos < 420. {
        p.campo(0, 5.);
    }
    p.andar(&[
        (DIR, 24.),
        (BAIXO, 68.),
        (DIR, 112.),
        (BAIXO, 360.),
        (ESQ, 32.),
    ]);
    p.cruzar(51, 180);
    p.andar(&[(ESQ, 64.), (BAIXO, 192.), (ESQ, 328.), (CIMA, 16.)]);
    p.cruzar(51, 109);
    println!(
        "Partida, {} curas, {} PM, {} restaurações, {} bandagens",
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4),
        bolsa::quantidade(&p.j.f, 11),
        bolsa::quantidade(&p.j.f, 13)
    );
    situacao_do_treino(p);
}

// Mesmo parceiro e mesma mochila. A luta de TUNN04 libera o emprego em TUNN05.
fn suprimentos_angemon(p: &mut Percurso) {
    fn entrada_da_mina(p: &mut Percurso) {
        assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (109, 5, 5));
        p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
        p.cruzar(52, 111);
        p.andar(&[(ESQ, 432.), (BAIXO, 352.), (ESQ, 120.)]);
        p.cruzar(112, 7);
        p.andar(&[(CIMA, 24.), (ESQ, 344.), (CIMA, 56.), (ESQ, 184.)]);
        p.cruzar(111, 24);
        p.andar(&[(ESQ, 296.), (BAIXO, 296.), (ESQ, 32.)]);
        p.cruzar(111, 25);
        p.andar(&[(BAIXO, 80.), (ESQ, 392.), (BAIXO, 24.)]);
        p.cruzar(113, 27);
        p.andar(&[(BAIXO, 56.)]);
    }

    fn liberar_fretes(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        p.campo(OK, DT);
        foto_conversa(p, "drimogemon-oficina");
        p.falas(3);
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("duelo da escavação");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (158, 1200, 1)
        );
        let mut fila = std::collections::VecDeque::new();
        for i in 0..12_000 {
            let l = p.j.luta.as_ref().unwrap();
            if l.fase >= 3 {
                break;
            }
            let f = &p.j.f;
            let cura = bolsa::quantidade(f, 0) > 0;
            let b = if f.pv == 0 {
                fila.clear();
                OK
            } else if let Some(b) = fila.pop_front() {
                b
            } else if f.pv <= f.max - 490 && cura {
                fila.push_back(OK);
                MENU
            } else if f.pm < 160 && bolsa::quantidade(f, 4) > 0 {
                if cura {
                    fila.push_back(BAIXO);
                }
                fila.push_back(OK);
                MENU
            } else if l.aceita_comando_final() {
                if i % 2 == 0 {
                    ESPECIAL
                } else {
                    EXTRA
                }
            } else {
                0
            };
            p.atualizar(b, DT);
        }
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "TUNN04 fase {}, {} PV, {} PM, {} curas, rival {} PV",
            l.fase,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            l.ativo().pv
        );
        assert_eq!(l.fase, 3);
        assert_eq!(p.j.f.dinheiro - saldo, 100);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        p.falas(8);
        p.andar(&[(CIMA, 88.), (DIR, 16.)]);
        p.cruzar(110, 25);
        p.andar(&[
            (DIR, 296.),
            (BAIXO, 56.),
            (DIR, 176.),
            (CIMA, 72.),
            (DIR, 256.),
        ]);
        p.cruzar(112, 28);
        p.andar(&[(DIR, 684.), (CIMA, 50.)]);
        situacao_do_treino(p);
    }

    fn trabalhar(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        let a = p.j.f.criacao.atributos;
        for viagem in 1..=6 {
            alimentar_greymon(p);
            assert!(p.j.f.criacao.cansaco < 70);
            assert!(!p.j.f.sono() && !p.j.f.banheiro());
            // Após o quinto pagamento, o operário avança para o segundo ponto.
            if viagem == 6 {
                p.andar(&[(CIMA, 44.)]);
            }
            p.campo(OK, DT);
            p.falas(if viagem == 1 { 11 } else { 3 });
            assert!(p.j.f.campanha.caixa_na_pilha());
            if viagem == 6 {
                p.andar(&[(BAIXO, 44.)]);
            }
            caixa_ate_a_entrada(p);
            if viagem == 6 {
                p.andar(&[(CIMA, 44.)]);
            }
            p.campo(OK, DT);
            p.falas(3);
            assert!(!p.j.f.campanha.carregando());
            assert_eq!(p.j.f.dinheiro, saldo + viagem * 500);
            let b = p.j.f.criacao.atributos;
            assert_eq!(
                [b[0] - a[0], b[2] - a[2], b[3] - a[3]],
                [50 * viagem, 5 * viagem, 5 * viagem]
            );
            println!("Frete {viagem}, {} Bits", p.j.f.dinheiro);
            situacao_do_treino(p);
        }
        alimentar_greymon(p);
    }

    fn comprar_na_volta(p: &mut Percurso) {
        fn porta(p: &mut Percurso, destino: usize) {
            p.campo(OK, DT);
            p.campo(0, 0.26);
            p.campo(0, 0.26);
            assert_eq!(p.cena.id, destino);
        }
        p.andar(&[(BAIXO, 112.), (ESQ, 726.)]);
        p.cruzar(110, 25);
        p.andar(&[(ESQ, 200.), (BAIXO, 56.), (ESQ, 160.), (CIMA, 160.)]);
        p.cruzar(110, 24);
        p.andar(&[(DIR, 64.), (CIMA, 224.), (DIR, 336.), (BAIXO, 8.)]);
        p.cruzar(110, 7);
        p.andar(&[(BAIXO, 8.), (DIR, 232.), (BAIXO, 64.), (DIR, 360.)]);
        p.cruzar(52, 111);
        p.andar(&[(DIR, 64.), (CIMA, 296.), (DIR, 464.)]);
        p.cruzar(110, 109);
        p.andar(&[(CIMA, 88.), (DIR, 392.), (CIMA, 336.), (DIR, 168.)]);
        p.cruzar(51, 180);
        p.andar(&[(DIR, 165.37), (CIMA, 49.713)]);
        porta(p, 216);
        p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
        p.campo(OK, DT);
        if p.j.modo == Modo::Conversa {
            p.falas(1);
            p.campo(OK, DT);
        }
        assert_eq!(p.j.modo, Modo::Loja);
        let saldo = p.j.f.dinheiro;
        let curas = bolsa::quantidade(&p.j.f, 0);
        let carnes = p.j.f.comida;
        for _ in 0..26 {
            p.atualizar(OK, DT);
        }
        p.atualizar(CIMA, DT);
        for _ in 0..10 {
            p.atualizar(OK, DT);
        }
        assert_eq!(p.j.f.dinheiro, saldo - 3100);
        assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + 26);
        assert_eq!(p.j.f.comida, carnes + 10);
        p.atualizar(VOLTAR, DT);
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        porta(p, 180);
        let (x, y) = p.cena.p;
        p.andar(&[
            (ESQ, x - 18.),
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 192.),
            (DIR, 64.),
            (CIMA, 33.),
        ]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        situacao_do_treino(p);
    }

    fn amanhecer_na_vila(p: &mut Percurso) {
        fn cuidados(p: &mut Percurso) {
            alimentar_greymon(p);
            if p.j.f.banheiro() {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            }
        }
        for _ in 0..100 {
            cuidados(p);
            if p.j.f.sono() {
                break;
            }
            p.campo(0, 5.);
        }
        assert!(p.j.f.sono() && !p.j.f.banheiro());
        original::abrir_menu(&mut p.j);
        for b in [BAIXO, ESQ, OK, BAIXO] {
            p.atualizar(b, DT);
        }
        assert_eq!(p.j.pc.tela, Pagina::Dormir);
        assert_eq!(p.j.escolha, 1); // Dormir sem salvar.
        p.atualizar(OK, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.dia, 6);
        // Sem penico, aguardar o pedido ao lado da cabine antes de subir.
        while p.j.f.minutos < 470. && !p.j.f.banheiro() {
            alimentar_greymon(p);
            p.campo(0, 2.);
        }
        assert!(p.j.f.banheiro());
        println!("Cabine antes da horta, dia 6 minuto {:.2}", p.j.f.minutos);
        cuidados(p);
        assert!(!p.j.f.banheiro());
        p.andar(&[
            (DIR, 360.),
            (CIMA, 208.),
            (ESQ, 128.),
            (CIMA, 68.),
            (ESQ, 8.),
        ]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Palmon");
        assert_eq!(p.j.f.colheu, 6);
        p.atualizar(COMPARAR, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        while p.j.f.minutos < 420. {
            p.campo(0, 1.);
        }
        p.andar(&[
            (DIR, 24.),
            (BAIXO, 68.),
            (DIR, 112.),
            (BAIXO, 360.),
            (ESQ, 32.),
        ]);
        p.cruzar(51, 180);
        p.andar(&[(ESQ, 64.), (BAIXO, 192.), (ESQ, 328.), (CIMA, 16.)]);
        p.cruzar(51, 109);
        situacao_do_treino(p);
        assert_eq!(p.j.f.criacao.erros, 0);
        assert!(!p.j.pc.salva());
        println!(
            "Após os fretes, {}/{} PV, {} PM, {} curas, {} discos de PM",
            p.j.f.pv,
            p.j.f.max,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4)
        );
    }
    entrada_da_mina(p);
    liberar_fretes(p);
    trabalhar(p);
    comprar_na_volta(p);
    amanhecer_na_vila(p);
}

fn caixa_ate_a_entrada(p: &mut Percurso) {
    // Contornar a caixa pelo norte e pegá-la na célula 81.
    p.andar(&[(ESQ, 60.), (BAIXO, 20.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Túneis");
    p.falas(1);
    assert!(p.j.f.campanha.carregando());
    p.andar(&[(BAIXO, 48.), (ESQ, 666.)]);
    p.cruzar(110, 25);
    p.andar(&[(ESQ, 200.), (BAIXO, 56.), (ESQ, 160.), (CIMA, 160.)]);
    p.cruzar(110, 24);
    p.andar(&[(DIR, 80.), (CIMA, 256.), (DIR, 176.)]);
    // A célula 51 de TUNN01 descarrega a caixa automaticamente.
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    assert_eq!(p.j.autor, "Túneis");
    assert!(p.j.fala.contains("despejada"));
    p.falas(1);
    assert!(p.j.f.campanha.carregando());
    p.andar(&[(ESQ, 176.), (BAIXO, 320.), (ESQ, 48.)]);
    p.cruzar(111, 25);
    p.andar(&[
        (DIR, 8.),
        (BAIXO, 120.),
        (DIR, 168.),
        (CIMA, 64.),
        (DIR, 272.),
    ]);
    p.cruzar(112, 28);
    p.andar(&[(DIR, 684.), (CIMA, 50.)]);
}

fn depois_angemon(p: &mut Percurso) {
    // A ligação mudou com a reforma de Jijimon e muda de novo quando a lava esfria.
    // Conferir a posição de chegada que Passeio escolheu, sem reposicionar a ficha.
    fn atravessar(p: &mut Percurso, area: usize, entrada: Option<usize>) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, area);
        if let Some(i) = entrada {
            assert_eq!(Some(p.cena.p), p.ilha.area(area).unwrap().spawn(i));
        }
    }

    fn visitar_arquivista(p: &mut Percurso) {
        assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 6, 5));
        assert!(p.j.f.campanha.recrutou(20));
        assert!(p.j.f.campanha.casa_reformada());
        p.andar(&[(ESQ, 32.), (CIMA, 288.)]);
        assert_eq!(p.ilha.area(174).unwrap().celula(p.cena.p.0, p.cena.p.1), 52);
        atravessar(p, 205, Some(0));
        p.andar(&[(CIMA, 64.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Angemon");
        assert!(p.j.fala.contains("voltou"));
        p.atualizar(OK, DT);
        assert!(p.j.fala.contains("arquivista"));
        foto_conversa(p, "angemon-arquivista");
        p.falas(3);
        p.campo(OK, DT);
        for pista in [
            "Vou contar",
            "canteiro",
            "E depois",
            "Dinossauros",
            "E também",
            "lava",
        ] {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.autor, "Angemon");
            assert!(
                p.j.fala.contains(pista),
                "Esperava {pista}, ouvi {}",
                p.j.fala
            );
            if pista == "lava" {
                foto_conversa(p, "angemon-pista-lava");
            }
            p.atualizar(OK, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        p.andar(&[(DIR, 24.), (BAIXO, 104.)]);
        atravessar(p, 204, Some(2));
        p.andar(&[(BAIXO, 240.), (DIR, 16.)]);
        p.cruzar(51, 180);
    }

    fn preparar_fretes(p: &mut Percurso) {
        // Plantão de Patamon, 12h–17h59. As três primeiras posições são curas.
        p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
        atravessar(p, 216, None);
        p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Loja);
        let saldo = p.j.f.dinheiro;
        let curas = bolsa::quantidade(&p.j.f, 0);
        let pm = bolsa::quantidade(&p.j.f, 4);
        let wc = bolsa::quantidade(&p.j.f, 32);
        let piloto = bolsa::quantidade(&p.j.f, 22);
        for _ in 0..12 {
            p.atualizar(OK, DT);
        }
        for b in [
            BAIXO, BAIXO, BAIXO, OK, CIMA, CIMA, CIMA, CIMA, CIMA, OK, CIMA, OK,
        ] {
            p.atualizar(b, DT);
        }
        assert_eq!(bolsa::quantidade(&p.j.f, 0), curas + 12);
        assert_eq!(bolsa::quantidade(&p.j.f, 4), pm + 1);
        assert_eq!(bolsa::quantidade(&p.j.f, 32), wc + 1);
        assert_eq!(bolsa::quantidade(&p.j.f, 22), piloto + 1);
        assert_eq!(p.j.f.dinheiro, saldo - 2100);
        p.atualizar(VOLTAR, DT);
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        atravessar(p, 180, None);
        let (x, y) = p.cena.p;
        p.andar(&[(ESQ, x - 18.), (BAIXO, 235. - y)]);
        p.cruzar(51, 109);
        p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
        p.cruzar(52, 111);
        p.andar(&[(ESQ, 432.), (BAIXO, 352.), (ESQ, 120.)]);
        p.cruzar(112, 7);
        p.andar(&[(CIMA, 24.), (ESQ, 344.), (CIMA, 56.), (ESQ, 184.)]);
        p.cruzar(111, 24);
        p.andar(&[(ESQ, 296.), (BAIXO, 296.), (ESQ, 32.)]);
        p.cruzar(111, 25);
        p.andar(&[
            (DIR, 8.),
            (BAIXO, 120.),
            (DIR, 168.),
            (CIMA, 64.),
            (DIR, 272.),
        ]);
        p.cruzar(112, 28);
        p.andar(&[(DIR, 684.), (CIMA, 94.)]);
        situacao_do_treino(p);
    }

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
            assert!(!p.j.f.banheiro());
        }
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn concluir_escavacao(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        let a = p.j.f.criacao.atributos;
        for n in 7..=10 {
            cuidar(p);
            assert!(!p.j.f.sono() && p.j.f.criacao.cansaco < 70);
            p.campo(OK, DT);
            p.falas(3);
            assert!(p.j.f.campanha.caixa_na_pilha());
            p.andar(&[(BAIXO, 44.)]);
            caixa_ate_a_entrada(p);
            p.andar(&[(CIMA, 44.)]);
            p.campo(OK, DT);
            p.falas(if n == 10 { 5 } else { 3 });
            assert!(!p.j.f.campanha.carregando());
            assert_eq!(p.j.f.dinheiro, saldo + 500 * (n - 6));
            println!("Frete {n}, {} Bits", p.j.f.dinheiro);
            situacao_do_treino(p);
        }
        let b = p.j.f.criacao.atributos;
        assert_eq!([b[0] - a[0], b[2] - a[2], b[3] - a[3]], [200, 20, 20]);
        cuidar(p);
        assert!(!p.j.f.campanha.rocha_removida());
        p.andar(&[(CIMA, 88.), (ESQ, 24.)]);
        p.cruzar(111, 29);
        p.andar(&[(CIMA, 14.)]);
        p.campo(OK, DT);
        foto_conversa(p, "drimogemon-rocha");
        for _ in 0..6 {
            p.atualizar(OK, DT);
        }
        for i in 0..296 {
            if matches!(i, 76 | 222 | 261) {
                foto_de_cena(p, &format!("obra-pedra-{i}"));
            }
            assert!(p.j.pc.obra.em_movimento() && !p.j.f.campanha.rocha_removida());
            p.atualizar(0, DT);
        }
        p.falas(6);
        assert!(p.j.f.campanha.rocha_removida());
        let (id, entrada) = p.j.f.campanha.travessia().unwrap();
        assert_eq!((id, entrada), (30, 0));
        let area = p.ilha.area(id).unwrap();
        p.cena =
            Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, area, area.spawn(entrada)).unwrap();
        p.campo(0, 0.26);
        assert_eq!(Some(p.cena.p), p.ilha.area(id).unwrap().spawn(entrada));
        p.andar(&[
            (CIMA, 16.),
            (DIR, 136.),
            (CIMA, 40.),
            (DIR, 112.),
            (CIMA, 32.),
            (DIR, 88.),
            (CIMA, 40.),
        ]);
        p.cruzar(111, 31);
    }

    fn recrutar_meramon(p: &mut Percurso) {
        cuidar(p);
        if p.j.f.max - p.j.f.pv >= 500 {
            usar_no_campo(p, 0);
        }
        if p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
            usar_no_campo(p, 4);
        }
        let saldo = p.j.f.dinheiro;
        p.andar(&[(CIMA, 48.), (DIR, 280.), (CIMA, 72.), (DIR, 136.)]);
        assert_eq!(p.j.modo, Modo::Conversa);
        foto_conversa(p, "meramon-lava");
        for _ in 0..5 {
            p.atualizar(OK, DT);
        }
        for _ in 0..210 {
            assert!(campanha::pausa_meramon(&p.j));
            p.atualizar(0, DT);
        }
        assert!(!campanha::pausa_meramon(&p.j));
        p.falas(2);
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("duelo de Meramon");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (133, 2600, 1)
        );
        p.foto("meramon-greymon");
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Meramon fase {}, {} PV, {} PM, {} curas, rival {} PV",
            l.fase,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            l.ativo().pv
        );
        assert_eq!(l.fase, 3);
        assert_eq!(p.j.f.dinheiro - saldo, 2400);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        for fala in 7..=17 {
            assert!(!p.j.f.campanha.recrutou(9));
            assert_eq!(p.j.f.campanha.prosperidade(), 24);
            assert_eq!(p.j.f.campanha.interlocutor_presente(), fala < 17);
            assert_eq!(p.j.modo, Modo::Conversa);
            if matches!(fala, 7 | 16 | 17) {
                foto_de_cena(p, &format!("meramon-fala-{fala}"));
            }
            p.atualizar(OK, DT);
            if fala == 16 {
                for i in 0..150 {
                    if matches!(i, 0 | 36 | 60 | 84 | 144) {
                        foto_de_cena(p, &format!("meramon-saida-{i}"));
                    }
                    assert!(campanha::pausa_meramon(&p.j));
                    p.atualizar(0, DT);
                }
                assert!(!campanha::pausa_meramon(&p.j));
            }
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.f.campanha.recrutou(9));
        assert_eq!(p.j.f.campanha.prosperidade(), 26);
        situacao_do_treino(p);
    }

    fn iniciar_atalho(p: &mut Percurso) {
        cuidar(p);
        p.andar(&[
            (ESQ, 136.),
            (BAIXO, 72.),
            (ESQ, 280.),
            (BAIXO, 48.),
            (ESQ, 48.),
        ]);
        atravessar(p, 122, Some(1));
        p.andar(&[
            (BAIXO, 8.),
            (ESQ, 56.),
            (BAIXO, 40.),
            (ESQ, 72.),
            (BAIXO, 8.),
            (ESQ, 48.),
            (BAIXO, 32.),
            (ESQ, 200.),
            (BAIXO, 48.),
            (ESQ, 24.),
        ]);
        p.cruzar(112, 123);
        p.andar(&[(BAIXO, 32.), (DIR, 176.)]);
        p.cruzar(51, 32);
        p.andar(&[(ESQ, 192.), (CIMA, 48.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Drimogemon");
        foto_conversa(p, "drimogemon-tres-dias");
        p.falas(1);
        assert!(!p.j.f.campanha.atalho_aberto());
        assert!(!p.j.f.campanha.recrutou(38));
        println!(
            "Começo do atalho, dia {} min {:.2}, {} Bits",
            p.j.f.dia, p.j.f.minutos, p.j.f.dinheiro
        );
        cuidar(p);
        usar_no_campo(p, 22);
        assert_eq!(p.cena.id, 204);
        assert_eq!(p.j.f.criacao.erros, 0);
        assert!(!p.j.pc.salva());
        situacao_do_treino(p);
    }

    visitar_arquivista(p);
    preparar_fretes(p);
    concluir_escavacao(p);
    recrutar_meramon(p);
    iniciar_atalho(p);
}

fn esperar_atalho(p: &mut Percurso) {
    fn banheiro_da_vila(p: &mut Percurso) {
        assert_eq!(p.cena.id, 204);
        assert_eq!(
            p.ilha.area(204).unwrap().celula(p.cena.p.0, p.cena.p.1),
            120
        );
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            p.campo(OK, DT);
            assert_eq!(p.j.autor, "Banheiro");
            p.falas(1);
        }
        assert!(!p.j.f.banheiro());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn aguardar(p: &mut Percurso, limite: f32) {
        banheiro_da_vila(p);
        while !p.j.f.sono() && p.j.f.minutos < limite {
            p.campo(0, (limite - p.j.f.minutos).clamp(1., 10.));
            banheiro_da_vila(p);
        }
    }

    fn dormir_na_vila(p: &mut Percurso) {
        aguardar(p, 1200.);
        let dia = p.j.f.dia;
        situacao_do_treino(p);
        assert!(p.j.f.sono() && !p.j.f.banheiro());
        assert!(!p.j.f.campanha.atalho_aberto());
        p.dormir_sem_cartao();
        assert_eq!(p.j.f.dia, dia + 1);
        assert!(!p.j.f.campanha.recrutou(38));
        assert_eq!(p.j.f.campanha.prosperidade(), 26);
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn comprar_provisoes(p: &mut Percurso) {
        fn porta(p: &mut Percurso, id: usize) {
            p.campo(OK, DT);
            p.campo(0, 0.26);
            p.campo(0, 0.26);
            assert_eq!(p.cena.id, id);
        }
        // Duas posições finais do estoque normal, penico e carne.
        p.andar(&[(DIR, 344.), (BAIXO, 152.), (ESQ, 12.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
        porta(p, 216);
        p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Loja);
        let saldo = p.j.f.dinheiro;
        let carne = p.j.f.comida;
        let penicos = bolsa::quantidade(&p.j.f, 32);
        p.atualizar(CIMA, DT);
        for _ in 0..16 {
            p.atualizar(OK, DT);
        }
        p.atualizar(CIMA, DT);
        p.atualizar(OK, DT);
        assert_eq!(p.j.f.dinheiro, saldo - 1100);
        assert_eq!(p.j.f.comida, carne + 16);
        assert_eq!(bolsa::quantidade(&p.j.f, 32), penicos + 1);
        p.atualizar(VOLTAR, DT);
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        porta(p, 180);
        let (x, y) = p.cena.p;
        p.andar(&[
            (ESQ, x - 18.),
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 192.),
            (DIR, 64.),
            (CIMA, 33.),
        ]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        banheiro_da_vila(p);
    }

    fn colheita(p: &mut Percurso) {
        aguardar(p, 300.);
        // TWNA após a reforma. Subir pelo corredor a leste da escadaria.
        let antes = bolsa::quantidade(&p.j.f, 39);
        p.andar(&[
            (DIR, 448.),
            (CIMA, 222.),
            (ESQ, 216.),
            (CIMA, 54.),
            (ESQ, 8.),
        ]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Palmon");
        assert_eq!(p.j.f.colheu, p.j.f.dia);
        assert!(bolsa::quantidade(&p.j.f, 39) > antes);
        p.atualizar(COMPARAR, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        p.andar(&[
            (DIR, 8.),
            (BAIXO, 54.),
            (DIR, 216.),
            (BAIXO, 222.),
            (ESQ, 448.),
        ]);
        banheiro_da_vila(p);
        situacao_do_treino(p);
    }

    fn cuidados_na_trilha(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
            assert!(!p.j.f.banheiro());
        }
        assert!(!p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn visitar_obra(p: &mut Percurso) {
        aguardar(p, 420.);
        p.andar(&[(DIR, 344.), (BAIXO, 152.), (ESQ, 12.)]);
        p.cruzar(51, 180);
        p.andar(&[(ESQ, 64.), (BAIXO, 192.), (ESQ, 328.), (CIMA, 16.)]);
        p.cruzar(51, 109);
        p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
        p.cruzar(52, 111);
        p.andar(&[(ESQ, 432.), (BAIXO, 352.), (ESQ, 120.)]);
        p.cruzar(112, 7);
        p.andar(&[(CIMA, 24.), (ESQ, 344.), (CIMA, 56.), (ESQ, 184.)]);
        // Mesmo com a escavação aberta ainda não há travessia direta sem 238.
        assert!(!p.j.f.campanha.recrutou(38));
        p.cruzar(111, 24);
        p.andar(&[(ESQ, 296.), (BAIXO, 296.), (ESQ, 32.)]);
        p.cruzar(111, 25);
        p.andar(&[
            (DIR, 8.),
            (BAIXO, 120.),
            (DIR, 168.),
            (CIMA, 64.),
            (DIR, 272.),
        ]);
        p.cruzar(112, 28);
        cuidados_na_trilha(p);
        p.andar(&[(DIR, 684.), (CIMA, 182.), (ESQ, 24.)]);
        p.cruzar(111, 29);
        p.andar(&[(DIR, 96.), (CIMA, 70.)]);
        p.cruzar(51, 122);
        p.andar(&[(BAIXO, 32.), (ESQ, 48.)]);
        p.cruzar(112, 123);
        p.andar(&[(BAIXO, 32.), (DIR, 176.)]);
        p.cruzar(51, 32);
        assert!(p.j.f.campanha.atalho_aberto());
        assert!(!p.j.f.campanha.recrutou(38));
        // (105.329,149.539) fica no piso 0 e ao alcance da conversa do
        // ator 158 na posição nova depois das três viradas de dia.
        p.andar(&[(ESQ, 192.), (CIMA, 16.), (ESQ, 24.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Drimogemon");
        assert!(p.j.fala.contains("aberto"), "{}", p.j.fala);
        foto_conversa(p, "drimogemon-abertura");
        for i in 1..=7 {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.campanha.interlocutor_presente(), i < 7);
            if matches!(i, 6 | 7) {
                foto_de_cena(p, &format!("drimogemon-fala-{i}"));
            }
            assert_eq!(p.j.f.campanha.prosperidade(), 26);
            p.atualizar(OK, DT);
            if i == 6 {
                for n in 0..132 {
                    assert!(p.j.pc.obra.em_movimento());
                    if n == 115 {
                        foto_de_cena(p, "drimogemon-saida");
                    }
                    p.atualizar(0, DT);
                }
            }
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.f.campanha.recrutou(38));
        assert_eq!(p.j.f.campanha.prosperidade(), 28);
        println!(
            "Drimogemon recrutado no dia {} min {:.2}, prosperidade 28",
            p.j.f.dia, p.j.f.minutos
        );
    }

    fn voltar_pelo_atalho(p: &mut Percurso) {
        cuidados_na_trilha(p);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 108.), (ESQ, x - 22.)]);
        p.cruzar(51, 23);
        p.andar(&[(DIR, 46.)]);
        assert_eq!(p.ilha.area(23).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Conversa);
        foto_conversa(p, "drimogemon-travessia");
        p.atualizar(OK, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        let (id, k) = p.j.f.campanha.travessia().expect("travessia de volta");
        assert_eq!((id, k), (7, 1));
        let a = p.ilha.area(id).unwrap();
        let chegada = a.spawn(k);
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, chegada).unwrap();
        p.campo(0, 0.26);
        assert_eq!(Some(p.cena.p), chegada);
        p.andar(&[(BAIXO, 14.), (DIR, 232.), (BAIXO, 64.), (DIR, 366.)]);
        p.cruzar(52, 111);
        p.andar(&[(DIR, 64.), (CIMA, 296.), (DIR, 464.)]);
        p.cruzar(110, 109);
        p.andar(&[(CIMA, 88.), (DIR, 392.), (CIMA, 336.), (DIR, 168.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 22.), (DIR, 288.), (CIMA, 224.), (DIR, 64.)]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        banheiro_da_vila(p);
        assert_eq!(p.j.f.dia, 9);
        assert_eq!(p.j.f.campanha.prosperidade(), 28);
        assert!(!p.j.pc.salva());
        situacao_do_treino(p);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 6, 5));
    assert!(p.j.f.campanha.recrutou(9));
    assert!(!p.j.f.campanha.recrutou(38));
    let (x, y) = p.cena.p;
    p.andar(&[(CIMA, y - 465.832), (ESQ, x - 107.862)]);
    for dia in 7..=9 {
        dormir_na_vila(p);
        assert_eq!(p.j.f.dia, dia);
        if dia == 7 {
            comprar_provisoes(p);
        }
        colheita(p);
    }
    visitar_obra(p);
    voltar_pelo_atalho(p);
}

fn subir_panorama(p: &mut Percurso) {
    assert_eq!((p.cena.id, p.j.f.amigo), (109, 5));
    p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
    p.cruzar(52, 111);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
    p.andar(&[(CIMA, 32.), (ESQ, 528.), (CIMA, 96.), (ESQ, 24.)]);
    p.cruzar(111, 18);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
    p.andar(&[
        (CIMA, 152.),
        (DIR, 144.),
        (CIMA, 72.),
        (ESQ, 8.),
        (CIMA, 32.),
        (ESQ, 88.),
        (CIMA, 192.),
        (ESQ, 144.),
        (CIMA, 32.),
        (ESQ, 8.),
        (CIMA, 152.),
        (DIR, 168.),
        (CIMA, 64.),
    ]);
    p.cruzar(111, 233);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
}

fn ate_frzl06(p: &mut Percurso) -> usize {
    fn cuidados(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
    }
    subir_panorama(p);
    p.andar(&[(ESQ, 64.), (CIMA, 432.)]);
    p.cruzar(112, 19);
    p.andar(&[(ESQ, 392.)]);
    p.cruzar(110, 20);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
    p.andar(&[
        (BAIXO, 32.),
        (ESQ, 5.),
        (BAIXO, 6.),
        (ESQ, 3.),
        (BAIXO, 6.),
        (ESQ, 2.),
        (BAIXO, 572.),
        (ESQ, 134.),
    ]);
    if p.j.f.campanha.atalho_aberto() {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 23);
    } else {
        p.cruzar(51, 22);
    }
    p.andar(&[
        (ESQ, 120.),
        (BAIXO, 128.),
        (ESQ, 112.),
        (BAIXO, 8.),
        (ESQ, 16.),
        (BAIXO, 8.),
        (ESQ, 288.),
        (CIMA, 168.),
        (ESQ, 48.),
    ]);
    if p.cena.id == 23 {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 69);
    } else {
        p.cruzar(111, 69);
    }
    cuidados(p);
    p.andar(&[(ESQ, 144.), (CIMA, 136.)]);
    p.cruzar(112, 70);
    p.andar(&[(CIMA, 712.), (DIR, 64.)]);
    p.cruzar(111, 71);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
    p.andar(&[(DIR, 72.), (CIMA, 496.), (DIR, 256.)]);
    p.cruzar(111, 72);
    // Patamon já mora na cidade. Descer contornando os dois habitantes.
    p.andar(&[(DIR, 56.), (BAIXO, 136.), (DIR, 640.)]);
    p.cruzar(112, 77);
    p.andar(&[(DIR, 280.), (CIMA, 200.), (DIR, 176.), (CIMA, 256.)]);
    p.cruzar(113, 138);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
    p.andar(&[(CIMA, 280.), (ESQ, 368.), (CIMA, 288.), (ESQ, 96.)]);
    p.cruzar(111, 139);
    p.andar(&[
        (CIMA, 88.),
        (ESQ, 312.),
        (CIMA, 392.),
        (DIR, 8.),
        (CIMA, 24.),
        (DIR, 296.),
        (CIMA, 192.),
    ]);
    p.cruzar(112, 115);
    cuidados(p);
    p.andar(&[
        (DIR, 16.),
        (CIMA, 488.),
        (CIMA, 48.),
        (DIR, 56.),
        (DIR, 240.),
        (CIMA, 56.),
    ]);
    p.cruzar(111, 116);
    let mut portas = 0;
    while p.cena.id != 121 {
        assert!(portas < 24);
        let origem = p.cena.id;
        match origem {
            116 => p.andar(&[(BAIXO, 112.), (DIR, 664.), (CIMA, 8.)]),
            117 => p.andar(&[(BAIXO, 64.), (DIR, 560.), (CIMA, 144.), (DIR, 112.)]),
            _ => unreachable!(),
        }
        p.campo(OK, DT);
        p.campo(0, 0.26);
        assert!(matches!(
            (origem, p.cena.id),
            (116, 117 | 121) | (117, 116 | 121)
        ));
        p.campo(0, 0.26);
        portas += 1;
        cuidados(p);
    }
    p.andar(&[(DIR, 104.), (CIMA, 440.), (DIR, 328.), (CIMA, 24.)]);
    p.cruzar(112, 95);
    if p.j.f.dia==6 {
        alimentar_greymon(p);
        if p.j.f.banheiro(){usar_no_campo(p,32);}
    }
    p.andar(&[
        (DIR, 64.),
        (BAIXO, 112.),
        (DIR, 536.),
        (CIMA, 200.),
        (DIR, 80.),
        (CIMA, 80.),
        (DIR, 120.),
        (CIMA, 48.),
    ]);
    p.cruzar(110, 94);
    p.andar(&[(CIMA, 272.), (DIR, 440.), (CIMA, 56.)]);
    p.cruzar(110, 93);
    portas
}

fn ir_ao_santuario(p: &mut Percurso) {
    let portas = ate_frzl06(p);
    p.andar(&[(ESQ, 40.), (BAIXO, 376.), (ESQ, 216.)]);
    p.cruzar(112, 90);
    p.andar(&[
        (BAIXO, 32.),
        (ESQ, 320.),
        (BAIXO, 64.),
        (ESQ, 320.),
        (CIMA, 168.),
        (ESQ, 48.),
    ]);
    p.cruzar(111, 91);
    p.andar(&[(ESQ, 144.), (CIMA, 512.), (ESQ, 24.)]);
    p.cruzar(110, 92);
    p.andar(&[(BAIXO, 8.), (DIR, 72.)]);
    p.cruzar(110, 97);
    println!(
        "Santuário, dia {} min {:.2}, {} portas de névoa",
        p.j.f.dia, p.j.f.minutos, portas
    );
    alimentar_greymon(p);
    p.andar(&[(DIR, 224.), (CIMA, 200.), (DIR, 80.)]);
    assert!(p.j.fala.contains("viva"), "{}", p.j.fala);
    foto_conversa(p, "angemon-estatua");
    p.falas(2);
    p.andar(&[(BAIXO, 16.)]);
    assert_eq!(p.j.modo, Modo::Conversa);
    p.falas(2);
    p.andar(&[(CIMA, 16.)]);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 98);
    p.andar(&[
        (DIR, 4.),
        (CIMA, 240.),
        (DIR, 44.),
        (CIMA, 36.),
        (DIR, 256.),
    ]);
    p.cruzar(53, 103);
    p.andar(&[(BAIXO, 32.), (DIR, 408.)]);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 100);
    // Em (391,63; 268,84) só o segundo Hyogamon está na janela lógica.
    // O primeiro começa em y=397 e o Gururumon termina em y=147, fora
    // da faixa [149,389]. Separar os duelos evita a luta de grupo.
    p.andar(&[
        (CIMA, 60.),
        (DIR, 76.),
        (CIMA, 52.),
        (DIR, 96.),
        (CIMA, 152.),
        (DIR, 72.),
        (CIMA, 18.),
    ]);
    p.foto("angemon-guardiao");
    alimentar_greymon(p);
    situacao_do_treino(p);
}

fn combate_com_curas(p: &mut Percurso) {
    // No Monte Infinito os mesmos discos precisam durar até MetalGreymon.
    // Os pares indicam PV perdidos antes da cura pequena e quadros de
    // espera para o primeiro comando de finalizador, a 30 Hz. A mochila,
    // a escolha do parceiro e o resultado de cada combate vêm do jogo.
    let rival = p.j.luta.as_ref().unwrap().ativo().id;
    let (ferimento, atraso) = match (p.cena.id, rival) {
        // Contra Greymon, a bomba chega depois de o gesto terminar.
        // O jogador de teste ajusta a cura e o momento da ordem do finalizador.
        (204, 129) => (350, 60),
        (204, 131) => (1580, 0),
        (210, 108) if p.j.f.campanha.flag(326) => (1580, 0),
        (210, 108) => (1580, 60),
        (247, 130) => (1580, 120),
        (254, 172) => (1400, 90),
        (222, 136) => (1400, 0),
        // Contra Machinedramon vale a regra comum. Curar ao perder 410 PV
        // e pedir o finalizador assim que a barra permitir.
        // No reencontro, o novo instante de contato de Meltdown muda
        // a janela para curar e dar a primeira ordem de finalizador.
        (225, 174) => (410, 90),
        _ => (410, 0),
    };
    let mut pronto = None;
    // Nos três duelos do MAPHEAD, a reserva precisa cobrir a técnica
    // escolhida para o parceiro. O perfil fornece o custo básico em PM.
    let reserva_pm = if p.j.f.campanha.raro_na_visita().is_some() || matches!(p.cena.id,68|221|204|210|247|254|222|225) {
        crate::combate::aprendidos(&p.j)
            .into_iter()
            .filter(|(id, _, poder, _)| *poder > 0 && p.j.f.equipados.contains(id))
            .map(|(_, _, _, pm)| pm)
            .max()
            .unwrap_or(160)
            .max(160)
    } else {
        160
    };
    let mut fila = std::collections::VecDeque::new();
    for i in 0..12_000 {
        let l = p.j.luta.as_ref().unwrap();
        if l.fase >= 3 {
            break;
        }
        let f = &p.j.f;
        let cura = bolsa::quantidade(f, 0) > 0;
        let b = if f.pv == 0 {
            fila.clear();
            OK
        } else if let Some(b) = fila.pop_front() {
            b
        } else if p.cena.id == 225 && l.ativo().id == 174 && i < 160 && f.pv > f.max - 550 && (15..=17).any(|id|bolsa::quantidade(f,id)>0) {
            // Selecionar pelo fim da lista de itens, priorizando a defesa.
            let alvo=[16,15,17].into_iter().find(|&id|bolsa::quantidade(f,id)>0).unwrap();
            for id in alvo..=21 {
                if bolsa::quantidade(f,id)>0 {fila.push_back(CIMA);}
            }
            fila.push_back(OK);
            MENU
        } else if p.cena.id == 225 && l.ativo().id == 174 && f.pv <= f.max - 900 && bolsa::quantidade(f, 1) > 0 {
            if cura {fila.push_back(BAIXO);}
            fila.push_back(OK);
            MENU
        } else if p.cena.id == 100 && l.ativo().id == 105 && f.pv <= f.max - 125 && cura {
            fila.push_back(OK);
            MENU
        } else if f.pv <= f.max - ferimento && cura {
            fila.push_back(OK);
            MENU
        } else if matches!(p.cena.id,222|225) && !cura && f.pv <= f.max - 1300 && bolsa::quantidade(f,1)>0 {
            // Sem o disco pequeno, o médio passa à primeira posição.
            fila.push_back(OK);
            MENU
        } else if f.pm < reserva_pm && bolsa::quantidade(f, 4) > 0 {
            for id in 0..=3 {
                if bolsa::quantidade(f,id)>0 {fila.push_back(BAIXO);}
            }
            fila.push_back(OK);
            MENU
        // Com este sorteio inicial, Greymon aprende Megalo Spark
        // na clareira se a primeira ordem de finalizador sair no quadro 819.
        // A escolha só afeta o teclado deste percurso de teste.
        } else if l.aceita_comando_final()
            && i >= *pronto.get_or_insert(i) + atraso
            && (p.cena.id != 117 || l.ativo().id != 168 || i >= 819)
        {
            if i % 2 == 0 {
                ESPECIAL
            } else {
                EXTRA
            }
        } else {
            0
        };
        if rival==129 && (i%30==0 || b!=0) {
            println!("Desafio da vila {i} {b} {} {} {} {} {}",f.pv,f.pm,bolsa::quantidade(f,0),l.ativo().pv,l.fase);
        }
        p.atualizar(b, DT);
    }
}

fn guardas_do_gelo(p: &mut Percurso) {
    fn duelo(p: &mut Percurso, id: u32, pv: i32, bits: i32) {
        let saldo = p.j.f.dinheiro;
        p.campo(OK, DT);
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("encontro em ICSA04");
        println!(
            "ICSA04 início em {:?}, adversário {id}, {} PV, {} PM, {} curas, {} discos de PM",
            p.cena.p,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4)
        );
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (id, pv, 1)
        );
        let modo = if p.j.f.campanha.recrutou(57) {
            "angemon"
        } else {
            "isolado"
        };
        p.foto(&format!("{modo}-duelo-{id}"));
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "ICSA04 adversário {id}, fase {}, {} PV, {} PM, {} curas, {} discos de PM, rival {} PV",
            l.fase,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4),
            l.ativo().pv
        );
        assert_eq!(l.fase, 3);
        assert_eq!(p.j.f.dinheiro - saldo, bits);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        assert_eq!(p.cena.id, 100);
    }
    duelo(p, 72, 2900, 1200);
    p.andar(&[(CIMA, 80.), (DIR, 56.), (CIMA, 32.), (DIR, 48.)]);
    duelo(p, 105, 2800, 900);
    p.andar(&[(CIMA, 23.), (DIR, 56.), (CIMA, 32.), (DIR, 32.)]);
    p.cruzar(52, 101);
}

// Prova isolada de consumo. Os atributos são os medidos na primeira
// chegada ao corredor no dia 5. O suprimento extra existe somente aqui.
#[test]
fn angemon_suprimentos_dos_guardas() {
    let p = &mut Percurso::iniciar();
    p.j.f.amigo = 5;
    p.j.f.dia = 5;
    p.j.f.minutos = 654.53;
    p.j.preparar(true);
    let f = &mut p.j.f;
    f.criacao.atributos = [1462, 1189, 153, 153, 154, 152];
    f.criacao.peso = 29;
    f.criacao.disciplina = 53;
    f.criacao.felicidade = 100;
    f.max = 1462;
    f.pv = 1462;
    f.pm = 1189;
    f.aprender(2);
    f.equipados = vec![2];
    f.comida = 0;
    f.ordem_itens.clear();
    f.bolsa = bolsa::vazia();
    assert!(bolsa::receber(f, 0, 35));
    assert!(bolsa::receber(f, 4, 3));
    let a = p.ilha.area(100).unwrap();
    p.cena = Passeio::abrir(
        Path::new(DIR_RECURSOS),
        &p.mundo,
        a,
        Some((391.62665, 268.84454)),
    )
    .unwrap();
    p.campo(0, 0.26);
    guardas_do_gelo(p);
    assert_eq!(p.cena.id, 101);
    assert!(!p.j.pc.salva());
    println!(
        "ICSA04 isolado, {} curas e {} discos de PM consumidos",
        35 - bolsa::quantidade(&p.j.f, 0),
        3 - bolsa::quantidade(&p.j.f, 4)
    );
}

fn retorno_pela_icsa02(p: &mut Percurso) {
    assert_eq!(p.cena.id, 101);
    assert!(!p.j.f.campanha.recrutou(20));
    // DG.SCN, ICSA05/52 = 4B 62 03 FF. O portal 54 usa 4B 61 02 FF,
    // portanto chegaria a ICSA01 sem chamar o evento de despertar.
    p.andar(&[(CIMA, 196.), (ESQ, 304.), (BAIXO, 20.)]);
    let mapa = p.ilha.area(101).unwrap();
    assert_eq!(mapa.celula(p.cena.p.0, p.cena.p.1), 52);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 98);
    assert!(!p.j.f.campanha.recrutou(20));
    let corredor = p.ilha.area(98).unwrap();
    assert_eq!(Some(p.cena.p), corredor.spawn(3));
    // Entre os dois Icemon. O gatilho precisa ser 51 no próprio piso.
    p.andar(&[(BAIXO, 196.), (ESQ, 24.), (BAIXO, 312.), (ESQ, 52.)]);
    let corredor = p.ilha.area(98).unwrap();
    assert_eq!(corredor.celula(p.cena.p.0, p.cena.p.1), 51);
    let s = corredor.saida(p.cena.p.0, p.cena.p.1).unwrap();
    assert_eq!((s.gatilho, s.destino), (51, 97));
    p.foto("angemon-saida-corredor");
    // Só o ramo com a luz (322) chama 4B 61 01 05.
    p.campo(OK, DT);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 97);
    if p.j.modo == Modo::Atlas {
        p.campo(0, 0.26);
    }
    assert_eq!(p.j.modo, Modo::Conversa);
}

fn sair_do_atrio(p: &mut Percurso) {
    assert_eq!(p.cena.id, 97);
    assert!(p.j.f.campanha.recrutou(20));
    let area = p.ilha.area(97).unwrap();
    let s = area
        .saidas
        .iter()
        .find(|s| (s.gatilho, s.destino) == (110, 92))
        .unwrap();
    let destino = (s.x, s.y);
    // A faixa transversal a y=252 dá acesso à saída sul tanto da
    // escadaria quanto do ponto em que a cena devolve o controle.
    println!(
        "Angemon, retomada em ICSA01 {:?}, saída para FRZL05 {:?}",
        p.cena.p, destino
    );
    for (eixo_x, alvo) in [(false, 252.), (true, destino.0), (false, destino.1)] {
        let delta = alvo - if eixo_x { p.cena.p.0 } else { p.cena.p.1 };
        if delta.abs() > 0.05 {
            let direcao = match (eixo_x, delta > 0.) {
                (true, true) => DIR,
                (true, false) => ESQ,
                (false, true) => BAIXO,
                (false, false) => CIMA,
            };
            p.andar(&[(direcao, delta.abs())]);
        }
    }
    p.cruzar(110, 92);
}

fn despertar_angemon(p: &mut Percurso) {
    fn portal(p: &mut Percurso, gatilho: u8, destino: usize) {
        let a = p.ilha.area(p.cena.id).unwrap();
        assert_eq!(a.celula(p.cena.p.0, p.cena.p.1), gatilho);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, destino);
        if p.j.modo == Modo::Atlas {
            p.campo(0, 0.26);
        }
    }
    assert!(!p.j.f.campanha.recrutou(20));
    assert_eq!(p.cena.id, 101);
    alimentar_greymon(p);
    p.andar(&[(CIMA, 336.), (DIR, 268.), (CIMA, 24.)]);
    p.foto("angemon-portais");
    portal(p, 55, 102);
    // ICSA06. Entrar pela fresta da esquerda, desviando do Hyogamon.
    p.andar(&[
        (ESQ, 64.),
        (BAIXO, 70.),
        (ESQ, 2.),
        (BAIXO, 64.),
        (BAIXO, 38.),
        (DIR, 86.),
    ]);
    assert_eq!(p.j.modo, Modo::Conversa);
    assert!(p.j.fala.contains("luz"));
    foto_conversa(p, "angemon-luz");
    p.falas(5);
    assert!(!p.j.f.campanha.recrutou(20));
    p.andar(&[
        (ESQ, 86.),
        (CIMA, 102.),
        (DIR, 2.),
        (CIMA, 66.),
        (CIMA, 44.),
        (DIR, 62.),
    ]);
    portal(p, 51, 101);
    retorno_pela_icsa02(p);
    for i in 1..=14 {
        assert!(!p.j.f.campanha.recrutou(20));
        assert_eq!(p.j.f.campanha.prosperidade(), 22);
        assert_eq!(p.j.modo, Modo::Conversa);
        if matches!(i, 1 | 3 | 5 | 14) {
            assert!(!p.cena.quadro(
                Path::new(DIR_RECURSOS),
                &p.mundo,
                &p.ilha,
                &mut p.t,
                &p.atores,
                &mut p.j,
                tecla(0),
                0.
            ));
            foto_conversa(p, &format!("angemon-despertar-{i}"));
        }
        p.atualizar(OK, DT);
        if matches!(i, 2 | 13) {
            let espera = if i == 2 { 90 } else { 144 };
            for _ in 0..espera {
                assert!(p.j.pc.angemon.is_some());
                p.atualizar(0, DT);
            }
            assert!(p.j.pc.angemon.is_none());
        }
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.f.campanha.recrutou(20));
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (17, 24));
    println!(
        "Angemon, dia {} min {:.2}, {} PV, {} PM, {} Bits, prosperidade 24",
        p.j.f.dia, p.j.f.minutos, p.j.f.pv, p.j.f.pm, p.j.f.dinheiro
    );
}

fn atravessar_lago_gelado(p: &mut Percurso) {
    assert_eq!(p.cena.id, 96);
    let (x, y) = p.cena.p;
    p.andar(&[
        (CIMA, y - 195.),
        (DIR, 179. - x),
        (BAIXO, 84.),
        (DIR, 80.),
        (BAIXO, 98.),
        (DIR, 136.),
        (BAIXO, 240.),
        (DIR, 264.),
    ]);
    p.cruzar(111, 132);
    p.andar(&[(BAIXO, 680.), (DIR, 160.)]);
    p.cruzar(112, 133);
}

fn voltar_do_santuario(p: &mut Percurso) {
    use campanha::EventoGelo::*;
    assert_eq!(p.cena.id, 97);
    p.campo(0, 0.26);
    alimentar_greymon(p);
    sair_do_atrio(p);
    p.andar(&[(BAIXO, 16.), (DIR, 32.)]);
    p.cruzar(111, 91);
    p.andar(&[(DIR, 32.), (BAIXO, 528.), (DIR, 256.)]);
    p.cruzar(111, 90);
    p.andar(&[
        (DIR, 8.),
        (BAIXO, 80.),
        (DIR, 320.),
        (CIMA, 64.),
        (DIR, 360.),
        (CIMA, 112.),
    ]);
    p.cruzar(110, 93);
    alimentar_greymon(p);
    p.andar(&[(DIR, 152.), (CIMA, 232.), (DIR, 408.)]);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    atravessar_lago_gelado(p);
    alimentar_greymon(p);
    p.andar(&[
        (BAIXO, 82.),
        (DIR, 313.),
        (BAIXO, 150.),
        (DIR, 69.),
        (BAIXO, 105.),
    ]);
    let carne = bolsa::quantidade(&p.j.f, 39);
    assert!(carne > 0);
    let antes = bolsa::quantidade(&p.j.f, 22);
    p.campo(OK, DT);
    assert_eq!(p.j.pc.inverno, Saudacao { posto: 1 });
    foto_conversa(p, "angemon-troca-repetida");
    p.atualizar(OK, DT);
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Trocas { posto: 1, linha: 0 });
    p.atualizar(OK, DT);
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Recibo { posto: 1 });
    assert_eq!(bolsa::quantidade(&p.j.f, 39), carne - 1);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), antes + 1);
    p.atualizar(OK, DT);
    usar_no_campo(p, 22);
    assert_eq!(p.cena.id, 204);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), antes);
    assert_eq!(p.j.f.campanha.prosperidade(), 24);
    assert!(!p.j.f.campanha.recrutou(52));
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

#[test]
fn biyomon_visivel_nos_quatro_cantos() {
    // Aqui o ensaio isolado percorre os quatro resultados da emboscada.
    // A partida nova usa o sorteio do jogo.
    let mut p = Percurso::iniciar();
    for alvo in 0..4u8 {
        let a = p.ilha.area(73).unwrap();
        let mut c = (1..=80)
            .find_map(|sorte| {
                let mut c: campanha::Campanha =
                    serde_json::from_value(serde_json::json!({"sorte":sorte})).unwrap();
                c.campo(73, 51 + alvo, 2);
                for _ in 0..2 {
                    c.interagir(73, 163)?;
                    while c.proxima_fala().is_some() {}
                }
                c.agir_no_ponto(false)?;
                c.recrutou(45).then_some(c)
            })
            .unwrap();
        assert!(c.interlocutor_presente());
        let (id, fala) = c.proxima_fala().unwrap();
        assert_eq!(id, 0);
        p.j.f.campanha = c;
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, None).unwrap();
        p.j.dizer("Treinador", &fala);
        let (_, _, atores) = campanha::quadro_biyomon(&p.j, 73).unwrap();
        assert_eq!(atores.len(), 3);
        assert_eq!(atores[2].0, 163);
        // Os pés dos três modelos devem ficar dentro da área visível.
        let (centro, zoom, _) = campanha::quadro_biyomon(&p.j, 73).unwrap();
        let s = crate::atlas::indice_malha("GIAS04")
            .and_then(|i| p.mundo.obter(i))
            .unwrap();
        let cam = crate::paisagem::Camera::nova(s, centro, zoom);
        for (id, pos, _, _, _) in &atores {
            let (x, y) = cam.tela(*pos);
            assert!(
                (70.0..=1210.0).contains(&x) && (135.0..=465.0).contains(&y),
                "canto {alvo}, ator {id}, ({x}, {y})"
            );
        }
        assert!((atores[0].1 .0 - atores[2].1 .0).abs() >= 43.);
        let pos = p.cena.p;
        assert!(!p.cena.quadro(
            Path::new(DIR_RECURSOS),
            &p.mundo,
            &p.ilha,
            &mut p.t,
            &p.atores,
            &mut p.j,
            tecla(0),
            0.
        ));
        assert_eq!(p.cena.p, pos);
        foto_conversa(&mut p, &format!("biyomon-canto-{}", 51 + alvo));
        for _ in 0..8 {
            assert!(p.j.f.campanha.interlocutor_presente());
            p.atualizar(OK, DT);
        }
        assert_eq!(campanha::quadro_biyomon(&p.j, 73).unwrap().2.len(), 2);
        p.falas(1);
        assert!(campanha::quadro_biyomon(&p.j, 73).is_none());
        p.j.dizer("Treinador", "Vamos seguir.");
        assert!(campanha::quadro_biyomon(&p.j, 73).is_none());
    }
}

fn provisoes_greymon(p: &mut Percurso) {
    fn porta(p: &mut Percurso, area: usize) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, area);
    }

    // Da entrada sul de TWNA, passa pela praça e usa o balcão de ROOM06.
    fn loja(p: &mut Percurso) {
        p.andar(&[(ESQ, 12.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
        porta(p, 216);
        p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Loja);
        assert_eq!(p.j.escolha, 0);
    }

    fn sair_da_loja(p: &mut Percurso) {
        p.atualizar(VOLTAR, DT);
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        porta(p, 180);
        let x = p.cena.p.0;
        p.andar(&[(ESQ, x - 18.)]);
    }

    fn comprar(p: &mut Percurso, id: u8, n: i32, preco: i32) {
        let antes = bolsa::quantidade(&p.j.f, id);
        let saldo = p.j.f.dinheiro;
        for i in 1..=n {
            p.atualizar(OK, DT);
            assert_eq!(
                bolsa::quantidade(&p.j.f, id),
                antes + i,
                "compra de {id} na linha {}",
                p.j.escolha
            );
            assert_eq!(p.j.f.dinheiro, saldo - i * preco);
        }
    }

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn caminho_ao_gelo(p: &mut Percurso) {
        let y = p.cena.p.1;
        p.andar(&[(BAIXO, 235. - y)]);
        p.cruzar(51, 109);
        cuidar(p);
        ate_frzl06(p);
        cuidar(p);
        p.andar(&[(ESQ, 24.), (BAIXO, 144.), (DIR, 360.)]);
        // A chegada passa pela separação do SnowAgumon em FRZL12.
        porta(p, 96);
        atravessar_lago_gelado(p);
        assert_eq!(p.cena.id, 133);
        cuidar(p);
        p.andar(&[(ESQ, 144.), (BAIXO, 308.), (DIR, 232.)]);
    }

    fn trocar_no_centro(p: &mut Percurso, n: i32) {
        use campanha::EventoGelo::*;
        let saldo = p.j.f.dinheiro;
        assert_eq!(bolsa::quantidade(&p.j.f, 20), 0);
        for i in 0..n {
            assert!(bolsa::cabe_uma(&p.j.f, 20));
            p.campo(OK, DT);
            assert_eq!(p.j.pc.inverno, Saudacao { posto: 2 });
            for b in [OK, OK, BAIXO, OK] {
                p.atualizar(b, DT);
            }
            assert_eq!(
                p.j.pc.inverno,
                Confirmar {
                    posto: 2,
                    linha: 1,
                    sim: true
                }
            );
            if i == 0 {
                foto_conversa(p, "mojyamon-cura-media");
            }
            assert_eq!(bolsa::quantidade(&p.j.f, 1), n - i);
            p.atualizar(OK, DT);
            assert_eq!(p.j.pc.inverno, Recibo { posto: 2 });
            assert_eq!(bolsa::quantidade(&p.j.f, 20), i + 1);
            assert_eq!(bolsa::quantidade(&p.j.f, 1), n - i - 1);
            p.atualizar(OK, DT);
            assert_eq!(p.j.modo, Modo::Atlas);
        }
        assert_eq!(p.j.f.dinheiro, saldo);
        assert!(!p.j.f.campanha.recrutou(52));
    }

    fn vender_e_abastecer(p: &mut Percurso, n: i32) {
        let saldo = p.j.f.dinheiro;
        p.atualizar(DIR, DT);
        let linha = bolsa::lista(&p.j)
            .iter()
            .position(|&id| id == 20)
            .expect("disco de defesa");
        for _ in 0..linha {
            p.atualizar(BAIXO, DT);
        }
        for i in 1..=n {
            p.atualizar(OK, DT);
            assert_eq!(bolsa::quantidade(&p.j.f, 20), n - i);
            assert_eq!(p.j.f.dinheiro, saldo + i * 2000);
        }
        println!(
            "Mojyamon: {n} trocas, saldo após venda {} Bits, dia {} min {:.2}",
            p.j.f.dinheiro, p.j.f.dia, p.j.f.minutos
        );
        p.atualizar(ESQ, DT);
        assert_eq!(p.j.escolha, 0);
        let curas = bolsa::quantidade(&p.j.f, 0);
        let pm = bolsa::quantidade(&p.j.f, 4);
        comprar(p, 0, 60 - curas, 100);
        println!("Antes de Greymon, {} curas compradas por {} Bits. Estoque {}",60-curas,(60-curas)*100,bolsa::quantidade(&p.j.f,0));
        // Biyomon inclui a Supercura entre a Cura G e o Disquete de PM.
        // Com Patamon, que começa às 12h, o exclusivo fica depois.
        let linha_pm = if (360.0..720.0).contains(&p.j.f.minutos) {
            4
        } else {
            3
        };
        for _ in 0..linha_pm {
            p.atualizar(BAIXO, DT);
        }
        comprar(p, 4, 4 - pm, 300);
        assert_eq!(
            (bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4)),
            (60, 4)
        );
    }

    fn desafio(p: &mut Percurso) {
        let y = p.cena.p.1;
        p.andar(&[
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 192.),
            (DIR, 64.),
            (CIMA, 33.),
        ]);
        p.cruzar(52, 204);
        cuidar(p);
        p.andar(&[(ESQ, 64.), (CIMA, 281.)]);
        assert_eq!(p.ilha.area(174).unwrap().celula(p.cena.p.0, p.cena.p.1), 52);
        porta(p, 205);
        p.andar(&[(ESQ, 88.), (CIMA, 72.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Jijimon");
        // Uma notícia completa. O assunto depende da ordem dos moradores.
        for _ in 0..12 {
            if p.j.modo != Modo::Conversa {
                break;
            }
            p.atualizar(OK, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        p.andar(&[(BAIXO, 72.), (DIR, 112.), (BAIXO, 40.)]);
        porta(p, 204);
        assert_eq!(Some(p.cena.p), p.ilha.area(204).unwrap().spawn(2));
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.fala, "Achei você!");
        fn aguardar(p: &mut Percurso, etapa: i32) {
            for n in 0..110 {
                if !campanha::pausa_greymon(&p.j) {
                    return;
                }
                if matches!(
                    (etapa, n),
                    (-1, 40) | (1, 36) | (7, 18) | (10, 30) | (10, 78)
                ) {
                    foto_de_cena(p, &format!("greymon-marcha-{etapa}-{n}"));
                }
                p.atualizar(0, DT);
            }
            panic!("espera da fala {etapa}");
        }
        fn avancar(p: &mut Percurso, i: u8) {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.campanha.grey.unwrap().fala, i);
            assert!(!p.j.f.campanha.recrutou(5));
            for _ in 0..30 {
                p.atualizar(0, DT);
            }
            foto_de_cena(p, &format!("greymon-fala-{i}"));
            p.atualizar(OK, DT);
            aguardar(p, i as i32);
        }
        aguardar(p, -1);
        let saldo = p.j.f.dinheiro;
        for i in 0..8 {
            avancar(p, i);
        }
        assert!(!p.j.f.campanha.recrutou(5));
        p.campo(0, DT);
        let l =
            p.j.luta
                .as_ref()
                .expect("Greymon diante da casa de Jijimon");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (129, 4800, 1)
        );
        p.foto("greymon-duelo");
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Greymon fase {}, {} PV, {} PM, {} curas, {} disquetes, rival {} PV",
            l.fase,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4),
            l.ativo().pv
        );
        assert_eq!(l.fase, 3);
        assert_eq!(p.j.f.dinheiro, saldo + 2900);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        assert!(p.j.fala.contains("amadores"), "{}", p.j.fala);
        for i in 8..12 {
            avancar(p, i);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.f.campanha.recrutou(5));
        assert_eq!(p.j.f.campanha.prosperidade(), 30);
        assert_eq!(p.j.f.criacao.erros, 0);
        assert!(!p.j.pc.salva());
        situacao_do_treino(p);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 9, 5));
    assert_eq!(p.j.f.campanha.prosperidade(), 28);
    assert!(p.j.f.campanha.recrutou(38));
    assert!(!p.j.f.campanha.recrutou(5));
    assert_eq!(p.j.f.dinheiro, 3300);
    assert_eq!(bolsa::quantidade(&p.j.f, 1), 0);
    p.andar(&[(DIR, 344.), (BAIXO, 152.)]);
    loja(p);
    // Um penico de reserva se o último foi usado no túnel. O Piloto e
    // o penico são respectivamente a terceira e segunda linhas do fim.
    let falta = bolsa::quantidade(&p.j.f, 32) == 0;
    let n = if falta { 5 } else { 6 };
    p.atualizar(BAIXO, DT);
    comprar(p, 1, n, 500);
    for _ in 0..4 {
        p.atualizar(CIMA, DT);
    }
    comprar(p, 22, 1, 300);
    if falta {
        p.atualizar(BAIXO, DT);
        comprar(p, 32, 1, 300);
    }
    assert!(
        bolsa::cabe_uma(&p.j.f, 20),
        "sem espaço para a primeira troca"
    );
    sair_da_loja(p);
    caminho_ao_gelo(p);
    trocar_no_centro(p, n);
    usar_no_campo(p, 22);
    assert_eq!(p.cena.id, 204);
    loja(p);
    vender_e_abastecer(p, n);
    sair_da_loja(p);
    desafio(p);
}

// Duas fichas descartáveis para verificar as duas plantas da casa sem
// depender da ordem dos recrutamentos no ensaio da campanha contínua.
#[test]
fn greymon_no_piso_das_duas_casas_sem_botao() {
    for reformada in [false, true] {
        let mut p = Percurso::iniciar();
        let mut flags = vec![87, 203];
        if reformada {
            flags.push(220);
        }
        p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":flags})).unwrap();
        p.j.f.amigo = 5;
        let a = p.ilha.area(204).unwrap();
        let spawn = a.spawn(2).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(spawn)).unwrap();
        p.campo(0, 0.26);
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
        if !reformada {
            assert!(p.j.f.campanha.grey.is_none());
            p.andar(&[(BAIXO, 14.)]);
        }
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.fala, "Achei você!");
        let pe = p.cena.p;
        let nome = if reformada { "nova" } else { "antiga" };
        for i in 0..8 {
            for n in 0..105 {
                if !campanha::pausa_greymon(&p.j) {
                    break;
                }
                assert!(n < 104);
                p.atualizar(OK, DT);
            }
            assert_eq!(p.j.f.campanha.grey.unwrap().fala, i);
            assert_eq!(p.j.modo, Modo::Conversa);
            for _ in 0..30 {
                p.atualizar(0, DT);
            }
            if [0, 1, 2, 6].contains(&i) {
                foto_de_cena(&mut p, &format!("greymon-{nome}-{i}"));
            }
            p.atualizar(OK, DT);
        }
        assert!(campanha::pausa_greymon(&p.j));
        for _ in 0..60 {
            if p.j.luta.is_some() {
                break;
            }
            p.atualizar(0, DT);
        }
        assert_eq!(p.j.luta.as_ref().unwrap().ativo().id, 129);
        assert_eq!(p.cena.p, pe);
        assert!(!p.j.f.campanha.recrutou(5));
        assert!(!p.j.pc.salva());
    }
}

// Continuação direta de provisoes_greymon. A arena já existe e a Flauta
// azul conquistada com Seadramon ainda está na mochila.
fn recrutar_kabuterimon(p: &mut Percurso) {
    use campanha::EventoLago::{Flauta, Kabuteri};

    fn cuidados(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            let a = p.ilha.area(p.cena.id).unwrap();
            if a.celula(p.cena.p.0, p.cena.p.1) == 120 {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            } else {
                usar_no_campo(p, 32);
            }
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn ir_para_a_floresta(p: &mut Percurso) {
        // Usar a posição deixada pela despedida de Greymon em TWNA02.
        let (x, y) = p.cena.p;
        p.andar(&[(BAIXO, 621.54 - y), (DIR, 433.901 - x)]);
        p.cruzar(51, 180);
        if bolsa::quantidade(&p.j.f, 32) == 0 {
            // A reserva da viagem anterior pode já ter sido usada na neve.
            p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
            p.campo(OK, DT);
            p.campo(0, 0.26);
            p.campo(0, 0.26);
            assert_eq!(p.cena.id, 216);
            p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
            p.campo(OK, DT);
            assert_eq!(p.j.modo, Modo::Loja);
            let saldo = p.j.f.dinheiro;
            for tecla in [CIMA, CIMA, OK, VOLTAR] {
                p.atualizar(tecla, DT);
            }
            assert_eq!(p.j.f.dinheiro, saldo - 300);
            assert_eq!(bolsa::quantidade(&p.j.f, 32), 1);
            p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
            p.campo(OK, DT);
            p.campo(0, 0.26);
            p.campo(0, 0.26);
            assert_eq!(p.cena.id, 180);
            let (x, y) = p.cena.p;
            p.andar(&[(ESQ, x - 18.), (BAIXO, 235. - y)]);
        } else {
            p.andar(&[(ESQ, 64.), (BAIXO, 192.), (ESQ, 328.), (CIMA, 16.)]);
        }
        p.cruzar(51, 109);
        alimentar_greymon(p);
        p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
        p.cruzar(52, 111);
        p.andar(&[(ESQ, 304.), (BAIXO, 544.)]);
        p.cruzar(113, 0);
        p.andar(&[
            (BAIXO, 232.),
            (DIR, 40.),
            (BAIXO, 8.),
            (DIR, 132.),
            (BAIXO, 24.),
        ]);
        assert_eq!(p.ilha.area(0).unwrap().celula(p.cena.p.0, p.cena.p.1), 120);
        cuidados(p);
        p.andar(&[(DIR, 28.), (BAIXO, 288.)]);
        p.cruzar(112, 2);
        p.andar(&[
            (DIR, 64.),
            (BAIXO, 200.),
            (ESQ, 16.),
            (BAIXO, 200.),
            (ESQ, 304.),
        ]);
        p.cruzar(111, 6);
        p.andar(&[(ESQ, 360.)]);
        cuidados(p);
    }

    fn flauta(p: &mut Percurso, origem: usize, destino: usize) {
        assert_eq!(p.cena.id, origem);
        assert_eq!(
            p.ilha.area(origem).unwrap().celula(p.cena.p.0, p.cena.p.1),
            81
        );
        assert_eq!(bolsa::quantidade(&p.j.f, 115), 1);
        p.campo(OK, DT);
        assert_eq!(p.j.pc.lago, Flauta(origem));
        p.atualizar(OK, DT);
        p.falas(1);
        let (id, entrada) =
            p.j.f
                .campanha
                .travessia()
                .expect("Seadramon aceitou levar a dupla");
        assert_eq!((id, entrada), (destino, 0));
        let a = p.ilha.area(id).unwrap();
        let chegada = a.spawn(entrada).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(chegada)).unwrap();
        p.campo(0, 0.26);
        assert_eq!(p.cena.p, chegada);
        assert_eq!(bolsa::quantidade(&p.j.f, 115), 1);
    }

    fn voltar(p: &mut Percurso) {
        p.andar(&[(BAIXO, 144.), (ESQ, 40.), (BAIXO, 104.)]);
        p.cruzar(110, 106);
        p.andar(&[(ESQ, 336.), (BAIXO, 100.)]);
        p.cruzar(110, 105);
        p.andar(&[(DIR, 24.), (BAIXO, 360.), (DIR, 200.)]);
        alimentar_greymon(p);
        flauta(p, 105, 6);
        p.andar(&[(DIR, 48.)]);
        p.cruzar(110, 2);
        p.andar(&[
            (BAIXO, 24.),
            (DIR, 408.),
            (CIMA, 400.),
            (ESQ, 192.),
            (CIMA, 32.),
        ]);
        p.cruzar(110, 0);
        p.andar(&[(CIMA, 256.), (ESQ, 16.)]);
        assert_eq!(p.ilha.area(0).unwrap().celula(p.cena.p.0, p.cena.p.1), 120);
        cuidados(p);
        p.andar(&[
            (CIMA, 16.),
            (ESQ, 128.),
            (CIMA, 8.),
            (ESQ, 40.),
            (CIMA, 280.),
        ]);
        p.cruzar(51, 111);
        p.andar(&[(CIMA, 456.), (DIR, 352.)]);
        p.cruzar(110, 109);
        p.andar(&[(CIMA, 88.), (DIR, 392.), (CIMA, 336.), (DIR, 168.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 22.), (DIR, 288.), (CIMA, 224.), (DIR, 64.)]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        assert_eq!(
            p.ilha.area(204).unwrap().celula(p.cena.p.0, p.cena.p.1),
            120
        );
        cuidados(p);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 9, 5));
    let c = &p.j.f.campanha;
    assert!(c.recrutou(5) && c.recrutou(10) && c.recrutou(51) && !c.recrutou(19));
    assert_eq!((c.cidade().len(), c.prosperidade()), (20, 30));
    ir_para_a_floresta(p);
    let saldo = p.j.f.dinheiro;
    flauta(p, 6, 105);
    p.andar(&[(ESQ, 176.), (CIMA, 400.), (ESQ, 8.)]);
    p.cruzar(111, 106);
    p.andar(&[(CIMA, 96.), (DIR, 312.)]);
    p.cruzar(112, 107);
    cuidados(p);
    p.andar(&[(CIMA, 144.), (ESQ, 40.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Kabuterimon");
    assert_eq!(p.j.pc.lago, Kabuteri);
    assert!(p.j.fala.contains("Cansei de treinar"), "{}", p.j.fala);
    p.atualizar(OK, DT);
    p.atualizar(OK, DT);
    assert_eq!(p.j.fala, "Onde você treina?");
    assert!(!p.j.f.campanha.mais_falas());
    p.atualizar(BAIXO, DT);
    assert_eq!(p.j.escolha, 1);
    foto_conversa(p, "kabuterimon-arena");
    assert!(!p.j.f.campanha.recrutou(19));
    p.atualizar(OK, DT);
    assert!(p.j.fala.contains("treinar por lá"), "{}", p.j.fala);
    foto_de_cena(p, "kabuterimon-despedida");
    p.atualizar(OK, DT);
    esperar_besouro(p, "kabuterimon-corrida", 90);
    assert!(p.j.fala.contains("entrou para a cidade"), "{}", p.j.fala);
    assert!(!p.j.f.campanha.recrutou(19));
    assert_eq!(p.j.f.campanha.prosperidade(), 30);
    assert!(!p.j.f.campanha.interlocutor_presente());
    foto_de_cena(p, "kabuterimon-anuncio");
    p.falas(1);
    assert!(p.j.f.campanha.recrutou(19));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (21, 32)
    );
    println!(
        "Kabuterimon no dia {} min {:.2}, 21 moradores e prosperidade 32",
        p.j.f.dia, p.j.f.minutos
    );
    voltar(p);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(p.j.f.campanha.prosperidade(), 32);
    assert_eq!(p.j.f.dia, 9);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

#[test]
fn kabuterimon_recusa_cancelamento_e_presenca_dos_tres() {
    let mut p = Percurso::iniciar();
    p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[205]})).unwrap();
    let a = p.ilha.area(107).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some((109.16, 258.8))).unwrap();
    p.campo(0, 0.30);
    for tecla in [OK, COMPARAR, VOLTAR] {
        p.campo(OK, DT);
        p.atualizar(OK, DT);
        p.atualizar(OK, DT);
        assert_eq!(p.j.fala, "Onde você treina?");
        if tecla != OK {
            p.atualizar(BAIXO, DT);
        }
        p.atualizar(tecla, DT);
        assert!(p.j.fala.contains("luta de verdade"), "{}", p.j.fala);
        p.falas(1);
        assert!(!p.j.f.campanha.recrutou(19));
        assert!(!p.j.f.campanha.interlocutor_presente());
        let mut ns = vec![];
        p.j.f.campanha.povoar_hora(107, 10, &mut ns);
        assert_eq!(ns.iter().filter(|n| n.id == 141).count(), 3);
    }
}

#[test]
fn besouros_desimpedir_corrida_e_manter_colegas() {
    for (area, id, pos, ator, espera) in [
        (107, 19, (109.16, 258.8), 141, 90),
        (108, 51, (280., 154.), 169, 131),
    ] {
        let mut p = Percurso::iniciar();
        p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[205]})).unwrap();
        if area == 107 {
            p.j.f.amigo = 5;
        }
        let a = p.ilha.area(area).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.3);
        // A colisão ao entrar pode afastar o treinador do parceiro. A cena
        // precisa devolver o jogador ao ponto da interação, após esse ajuste.
        let pos = p.cena.p;
        p.campo(OK, DT);
        if area == 107 {
            p.atualizar(OK, DT);
            p.atualizar(OK, DT);
        }
        p.atualizar(BAIXO, DT);
        foto_de_cena(&mut p, &format!("besouros-{area}-dialogo"));
        p.atualizar(OK, DT);
        if area == 108 {
            p.atualizar(OK, DT);
            esperar_besouro(&mut p, "besouros-gesto", 23);
            p.atualizar(OK, DT);
            p.atualizar(OK, DT);
        }
        p.atualizar(OK, DT);
        esperar_besouro(&mut p, &format!("besouros-{area}"), espera);
        let c = &mut p.j.f.campanha;
        let mut ns = vec![];
        c.povoar_hora(area, 10, &mut ns);
        c.elenco_despedida(area, &mut ns);
        assert_eq!(ns.iter().filter(|n| n.id == ator).count(), 2);
        assert!(!c.recrutou(id));
        p.falas(1);
        assert!(p.j.f.campanha.recrutou(id));
        assert_eq!(p.j.f.campanha.prosperidade(), 4);
        assert_eq!(p.cena.p, pos);
    }
}

// Chamar imediatamente após a volta de Kabuterimon ao banheiro da vila.
fn recrutar_tyrannomon(p: &mut Percurso) {
    // Inspecionar os indicadores persistentes sem reconstruir a ficha.
    fn marcos(p: &Percurso, esperado: [bool; 5]) {
        let c = &p.j.f.campanha;
        let reais = [144, 187, 188, 313, 208].map(|n| c.flag(n));
        assert_eq!(reais, esperado, "área {}, fala {}", p.cena.id, p.j.fala);
        assert_eq!(c.bloqueio_bosque(79, 80), !esperado[0]);
        assert_eq!(c.bloqueio_bosque(82, 83), !esperado[1]);
        assert_eq!(c.recrutou(8), esperado[4]);
        assert_eq!(c.prosperidade(), if esperado[4] { 34 } else { 32 });
        assert_eq!(c.cidade().len(), if esperado[4] { 22 } else { 21 });
    }

    fn elenco(p: &Percurso, ids: &[u32]) {
        let a = p.cena.id;
        let hora = p.j.f.minutos as u32 / 60;
        let mut c = p.j.f.campanha.clone();
        let mut ns = p.j.elenco.em(a, hora);
        c.povoar_hora(a, hora, &mut ns);
        c.elenco_despedida(a, &mut ns);
        let mut presentes: Vec<_> = ns.iter().map(|n| n.id).collect();
        presentes.sort_unstable();
        assert_eq!(presentes.as_slice(), ids, "área {a}, fala {}", p.j.fala);
    }

    // O bloqueio da câmera pode começar antes da primeira fala e sobreviver
    // à última. Durante a marcha não enviar confirmações extras ao roteiro.
    fn movimento(p: &mut Percurso, ciclos: usize, nome: &str) {
        for _ in 0..ciclos {
            assert_eq!(p.j.modo, Modo::Conversa);
            p.atualizar(0, DT);
        }
        foto_de_cena(p, nome);
    }

    fn avancar(p: &mut Percurso, tecla: u32) {
        assert_eq!(p.j.modo, Modo::Conversa);
        p.atualizar(tecla, DT);
        p.esperar_bosque();
    }

    fn necessidades(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            let a = p.ilha.area(p.cena.id).unwrap();
            if a.celula(p.cena.p.0, p.cena.p.1) == 120 {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            } else {
                usar_no_campo(p, 32);
            }
        }
        assert!(!p.j.f.banheiro());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn cuidar(p: &mut Percurso) {
        necessidades(p);
        assert!(
            !p.j.f.sono(),
            "sono no mapa {} min {}",
            p.cena.id,
            p.j.f.minutos
        );
    }

    fn abastecer(p: &mut Percurso) {
        cuidar(p);
        p.andar(&[(DIR, 344.), (BAIXO, 152.), (ESQ, 12.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 216);
        p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Loja);
        // O plantão e as curas gastas nos duelos anteriores podem variar.
        // Ler o estoque exibido e navegar pelo menu até a linha de cada item.
        for (id, meta, preco) in [
            (0, 55, 100),
            (4, 6, 300),
            (22, 1, 300),
            (32, 2, 300),
            (38, 6, 50),
        ] {
            let n = (meta - bolsa::quantidade(&p.j.f, id)).max(0);
            let saldo = p.j.f.dinheiro;
            let linha = bolsa::lista(&p.j).iter().position(|&k| k == id).unwrap();
            for _ in p.j.escolha..linha {
                p.atualizar(BAIXO, DT);
            }
            assert_eq!(p.j.escolha, linha);
            for _ in 0..n {
                p.atualizar(OK, DT);
            }
            assert_eq!(p.j.f.dinheiro, saldo - preco * n, "item {id}");
            assert!(bolsa::quantidade(&p.j.f, id) >= meta);
        }
        p.atualizar(VOLTAR, DT);
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 180);
        // A fachada do restaurante ocupa o antigo caminho leste da praça.
        // Fazer a curva por baixo de Kunemon, ao norte da arena.
        let (x, y) = p.cena.p;
        p.andar(&[
            (ESQ, x - 18.),
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 76.),
            (DIR, 154.),
            (BAIXO, 86.),
            (DIR, 248.),
            (CIMA, 32.),
        ]);
        p.cruzar(53, 9);
    }

    fn atravessar_amida(p: &mut Percurso) {
        p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
        p.cruzar(112, 11);
        p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
        p.cruzar(111, 12);
        cuidar(p);
        p.andar(&[
            (BAIXO, 64.),
            (DIR, 128.),
            (BAIXO, 40.),
            (DIR, 472.),
            (CIMA, 32.),
            (DIR, 336.),
            (CIMA, 8.),
        ]);
        p.cruzar(112, 16);
        p.andar(&[(DIR, 248.), (CIMA, 568.)]);
        p.cruzar(110, 17);
        assert!(p.j.f.campanha.recrutou(36));
        assert!(p.j.f.campanha.alvo_amida().is_none());
        let pv = p.j.f.pv;
        // Após o recrutamento de Centarumon, a saída efetiva é a faixa
        // 72 além da porta central. Passo::Bosque usa a entrada 0 de KODA00.
        p.andar(&[(CIMA, 648.)]);
        assert_eq!(p.ilha.area(17).unwrap().celula(p.cena.p.0, p.cena.p.1), 72);
        p.campo(0, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 79);
        assert_eq!(Some(p.cena.p), p.ilha.area(79).unwrap().spawn(0));
        assert_eq!(p.j.f.pv, pv);
        cuidar(p);
    }

    fn duelo(p: &mut Percurso, id: u32, pv: i32, bits: i32) {
        let saldo = p.j.f.dinheiro;
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("duelo do Bosque Antigo");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (id, pv, 1)
        );
        assert!(!l.solo);
        p.foto(&format!("bosque-duelo-{id}"));
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!("Bosque {id}, fase {}, rival {} PV, parceiro {} PV {} PM, {} curas e {} discos, dia {} min {:.2}",
            l.fase, l.ativo().pv, p.j.f.pv, p.j.f.pm, bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4), p.j.f.dia, p.j.f.minutos);
        assert_eq!(l.fase, 3);
        assert_eq!(p.j.f.dinheiro, saldo + bits);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        p.esperar_bosque();
        assert_eq!(p.j.modo, Modo::Conversa);
        assert!(!p.j.f.campanha.recrutou(8));
        assert_eq!(p.j.f.campanha.prosperidade(), 32);
    }

    fn guarda(p: &mut Percurso) {
        if p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
            usar_no_campo(p, 4);
        }
        marcos(p, [false; 5]);
        elenco(p, &[132]);
        p.andar(&[(BAIXO, 104.), (ESQ, 104.)]);
        movimento(p, 12, "tyrannomon-aproximacao");
        p.esperar_bosque();
        assert!(p.j.fala.contains("bagunçar"), "{}", p.j.fala);
        foto_de_cena(p, "tyrannomon-chegada");
        for _ in 0..4 {
            avancar(p, OK);
        }
        duelo(p, 132, 3100, 2500);
        assert!(p.j.fala.contains("Por acaso"));
        for i in 4..=25 {
            marcos(p, [false; 5]);
            elenco(p, &[132]);
            if matches!(i, 4 | 14 | 25) {
                foto_de_cena(p, &format!("tyrannomon-guarda-{i}"));
            }
            if i == 25 {
                assert!(p.j.fala.contains("Preciso voltar"));
                p.atualizar(OK, DT);
                marcos(p, [true, false, false, false, false]);
                movimento(p, 10, "tyrannomon-saida-da-guarda");
                p.esperar_bosque();
            } else {
                avancar(p, OK);
            }
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        marcos(p, [true, false, false, false, false]);
        // Os inimigos comuns somente chegam ao recarregar o MAP.
        elenco(p, &[]);
        let (x, y) = p.cena.p;
        if y < 317.3 {
            p.andar(&[(BAIXO, 317.442 - y)]);
        }
        p.andar(&[(ESQ, x - 19.738), (CIMA, 64.)]);
        p.cruzar(111, 80);
        p.andar(&[(DIR, 56.), (CIMA, 312.), (ESQ, 40.), (CIMA, 28.)]);
        // Esta faixa estreita não integra as saídas estáticas de rotas.bin.
        assert_eq!(p.ilha.area(80).unwrap().celula(p.cena.p.0, p.cena.p.1), 111);
        println!(
            "KODA01/111 em {:?} com itens {:?}",
            p.cena.p,
            p.j.f
                .no_chao
                .iter()
                .map(|q| (q.item, q.pos))
                .collect::<Vec<_>>()
        );
        p.foto("leomon-koda01");
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 81);
        assert_eq!(Some(p.cena.p), p.ilha.area(81).unwrap().spawn(0));
        cuidar(p);
        assert_eq!(p.j.ritmo_ilha(), 0.5);
        p.andar(&[(ESQ, 104.), (CIMA, 496.)]);
        p.cruzar(111, 82);
        marcos(p, [true, false, false, false, false]);
        elenco(p, &[132]);
        p.andar(&[(DIR, 72.), (CIMA, 332.)]);
        p.esperar_bosque();
        // 79/51. O diálogo direto de 79/5 não oferece a escolha.
        for i in 0..=15 {
            marcos(p, [true, i >= 14, false, false, false]);
            if i == 4 {
                assert!(p.j.fala.contains("ajudar"), "{}", p.j.fala);
                foto_de_cena(p, "tyrannomon-pedido");
            }
            if i == 13 {
                p.atualizar(OK, DT);
                marcos(p, [true, false, false, false, false]);
                movimento(p, 4, "tyrannomon-corrida-lateral");
                p.esperar_bosque();
            } else {
                if i == 14 {
                    assert!(p.j.fala.contains("comida"));
                    elenco(p, &[132]);
                    foto_de_cena(p, "tyrannomon-passagem");
                }
                avancar(p, OK);
            }
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        marcos(p, [true, true, false, false, false]);
        p.andar(&[(CIMA, 96.), (ESQ, 32.)]);
        p.cruzar(111, 83);
        cuidar(p);
    }

    fn meteorito(p: &mut Percurso) {
        assert_eq!(p.j.ritmo_ilha(), 2.);
        p.andar(&[(CIMA, 32.), (ESQ, 112.)]);
        p.esperar_bosque();
        assert!(p.j.fala.contains("completamente diferente"), "{}", p.j.fala);
        marcos(p, [true, true, false, false, false]);
        foto_de_cena(p, "tyrannomon-tempo-acelerado");
        avancar(p, OK);
        marcos(p, [true, true, false, false, false]);
        avancar(p, OK);
        marcos(p, [true, true, true, false, false]);
        assert_eq!(p.j.modo, Modo::Atlas);
        p.andar(&[
            (ESQ, 240.),
            (CIMA, 184.),
            (ESQ, 32.),
            (CIMA, 24.),
            (ESQ, 16.),
            (CIMA, 160.),
            (ESQ, 104.),
            (CIMA, 24.),
        ]);
        p.cruzar(111, 84);
        // A passagem escondida do túnel de ossos fica além da saída
        // para Saberdramon. Não é preciso combater o pássaro para usá-la.
        p.andar(&[(ESQ, 102.)]);
        p.cruzar(112, 87);
        p.andar(&[(ESQ, 120.), (CIMA, 384.)]);
        p.cruzar(111, 86);
        p.esperar_bosque();
        elenco(p, &[113]);
        cuidar(p);
        if p.j.f.max - p.j.f.pv >= 500 {
            usar_no_campo(p, 0);
        }
        if p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
            usar_no_campo(p, 4);
        }
        p.andar(&[(CIMA, 160.), (ESQ, 48.)]);
        p.campo(OK, DT);
        p.esperar_bosque();
        assert!(p.j.fala.contains("meteorito"), "{}", p.j.fala);
        avancar(p, OK);
        assert!(p.j.fala.contains("Deixar como está"));
        foto_de_cena(p, "meteormon-examinar");
        // C é a segunda opção. O disco salta para 22 e 23, depois para
        // 5..12. A primeira resposta passa pelas falas 2..4 no lugar delas.
        avancar(p, COMPARAR);
        assert!(p.j.fala.contains("Vamos quebrar"), "{}", p.j.fala);
        p.atualizar(OK, DT);
        movimento(p, 14, "meteormon-greymon");
        p.esperar_bosque();
        assert!(p.j.fala.contains("imprudente"), "{}", p.j.fala);
        foto_de_cena(p, "meteormon-voz");
        p.atualizar(OK, DT);
        movimento(p, 8, "meteormon-despertar");
        p.esperar_bosque();
        assert_eq!(p.j.fala, "Uau!");
        for i in 5..=12 {
            if i == 7 {
                assert!(p.j.fala.contains("Meu nome é Meteormon"));
                foto_de_cena(p, "meteormon-nome");
            }
            avancar(p, OK);
        }
        duelo(p, 113, 3400, 2800);
        assert!(p.j.fala.contains("Eu desisto"));
        for i in 13..=20 {
            marcos(p, [true, true, true, false, false]);
            elenco(p, &[113]);
            if i == 20 {
                assert!(p.j.fala.contains("olhada na ilha"));
                p.atualizar(OK, DT);
                movimento(p, 30, "meteormon-partida");
                marcos(p, [true, true, true, false, false]);
                p.esperar_bosque();
            } else {
                avancar(p, OK);
            }
        }
        // A despedida visual termina ANTES da fala 21. A confirmação
        // desta fala é que permite contar o resultado a Tyrannomon.
        assert!(p.j.fala.contains("nenhuma pista"));
        elenco(p, &[]);
        marcos(p, [true, true, true, false, false]);
        foto_de_cena(p, "meteormon-ausente");
        avancar(p, OK);
        assert_eq!(p.j.modo, Modo::Atlas);
        marcos(p, [true, true, true, true, false]);
        elenco(p, &[]);
    }

    fn voltar(p: &mut Percurso) {
        p.andar(&[(BAIXO, 196.), (DIR, 32.)]);
        p.cruzar(110, 87);
        p.andar(&[(BAIXO, 352.), (DIR, 160.)]);
        p.cruzar(110, 84);
        p.andar(&[(ESQ, 62.), (BAIXO, 12.)]);
        p.cruzar(110, 83);
        // Na volta, as duas lutas somaram 40 minutos. O primeiro aviso de
        // sono permite alcançar o guarda e usar o Piloto antes de dormir.
        necessidades(p);
        let retorno = p.j.f.minutos;
        let vidas = p.j.f.vidas();
        println!("Voltando do meteorito no minuto {:.2}, sono {}, vidas {}",retorno,p.j.f.sono(),vidas);
        p.andar(&[
            (DIR, 32.),
            (BAIXO, 144.),
            (DIR, 16.),
            (BAIXO, 24.),
            (DIR, 32.),
            (BAIXO, 192.),
            (DIR, 408.),
            (BAIXO, 72.),
        ]);
        p.cruzar(110, 82);
        assert_eq!(p.j.ritmo_ilha(), 0.5);
        p.andar(&[(DIR, 8.), (BAIXO, 32.)]);
        p.campo(OK, DT);
        p.esperar_bosque();
        assert!(p.j.fala.contains("O que era"), "{}", p.j.fala);
        for i in 6..=25 {
            marcos(p, [true, true, true, true, i == 25]);
            match i {
                6..=9 => elenco(p, &[132]),
                10..=23 => elenco(p, &[124, 132]),
                _ => elenco(p, &[124]),
            }
            match i {
                6 => foto_de_cena(p, "tyrannomon-retorno"),
                10 => {
                    assert!(p.j.fala.contains("Tome isso"));
                    foto_de_cena(p, "tyrannomon-mestre-chegada");
                    p.atualizar(OK, DT);
                    movimento(p, 36, "tyrannomon-mestre-marcha");
                    elenco(p, &[124, 132]);
                    p.esperar_bosque();
                    continue;
                }
                11 => {
                    assert!(p.j.fala.contains("inútil"));
                    foto_de_cena(p, "tyrannomon-mestre");
                }
                23 => {
                    assert!(p.j.fala.contains("Até mais"));
                    p.atualizar(OK, DT);
                    movimento(p, 28, "tyrannomon-partida");
                    marcos(p, [true, true, true, true, false]);
                    p.esperar_bosque();
                    continue;
                }
                24 => {
                    assert!(p.j.fala.contains("Tyrannomon entrou para a cidade"));
                    foto_de_cena(p, "tyrannomon-anuncio");
                }
                25 => {
                    assert!(p.j.fala.contains("sabe fazer"));
                    foto_de_cena(p, "tyrannomon-novo-guarda");
                }
                _ => {}
            }
            avancar(p, OK);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        marcos(p, [true; 5]);
        elenco(p, &[124]);
        usar_no_campo(p, 22);
        assert_eq!(p.cena.id, 204);
        let (x, y) = p.cena.p;
        p.andar(&[(CIMA, y - 465.832), (ESQ, x - 107.862)]);
        assert_eq!(p.j.f.dia, 9);
        assert_eq!(p.j.f.vidas(),vidas);
        assert_eq!(p.j.f.criacao.erros,0);
        assert!(p.j.f.minutos-retorno<60.);
        marcos(p, [true; 5]);
        println!(
            "Volta à vila com Tyrannomon, dia 9 min {:.2}, 22 moradores e prosperidade 34",
            p.j.f.minutos
        );
        // A ponte e o tremor cabem antes da noite no cânion.
        necessidades(p);
        assert!(p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 9, 5));
    let c = &p.j.f.campanha;
    assert!(c.recrutou(36) && c.recrutou(19) && c.recrutou(5) && !c.recrutou(8));
    assert_eq!((c.cidade().len(), c.prosperidade()), (21, 32));
    marcos(p, [false; 5]);
    abastecer(p);
    let saldo = p.j.f.dinheiro;
    atravessar_amida(p);
    guarda(p);
    meteorito(p);
    voltar(p);
    assert_eq!(p.j.f.dinheiro, saldo + 5300);
    assert_eq!(p.j.f.dia, 9);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

#[test]
fn koda_mestre_caminha_e_so_credita_apos_o_anuncio() {
    use crate::campanha::CenaBosque;
    let mut p = Percurso::iniciar();
    p.j.f.amigo = 5;
    p.j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[144,187,188,313]})).unwrap();
    let a = p.ilha.area(82).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some((175., 128.))).unwrap();
    p.campo(0, 0.3);
    let antes = p.j.f.campanha.prosperidade();
    assert!(crate::campanha::falar_bosque(&mut p.j, 82, 132));
    for i in 6..=25 {
        assert_eq!(
            p.j.f.campanha.fala_bosque(),
            Some((CenaBosque::Regresso, i))
        );
        assert_eq!(p.j.f.campanha.recrutou(8), i == 25);
        assert_eq!(
            p.j.f.campanha.prosperidade(),
            antes + if i == 25 { 2 } else { 0 }
        );
        if matches!(i, 6 | 10 | 11 | 23 | 24 | 25) {
            foto_de_cena(&mut p, &format!("koda-mestre-{i}"));
        }
        p.atualizar(OK, DT);
        if matches!(i, 10 | 23) {
            let n = if i == 10 { 120 } else { 90 };
            for q in 1..=n {
                assert!(p.j.pc.koda.is_some(), "{q} de {n}");
                assert!(!p.j.f.campanha.flag(208));
                p.atualizar(if q % 2 == 0 { OK } else { 0 }, DT);
                if matches!(q, 15 | 45 | 75) {
                    foto_de_cena(&mut p, &format!("koda-mestre-{i}-{q}"));
                }
            }
            assert!(p.j.pc.koda.is_none());
        } else {
            p.esperar_bosque();
        }
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.f.campanha.flag(208));
}

#[test]
fn greymon_retorno_a_cabine_pelo_oeste() {
    // Reproduzir o fim da travessia de Tyrannomon com os mesmos comandos.
    // O registro da partida real não participa do teste.
    let mut p = Percurso::iniciar();
    p.j.f.amigo = 5;
    p.j.f.dia = 10;
    p.j.f.minutos = 240.;
    p.j.f.campanha =
        serde_json::from_value(serde_json::json!({"flags":[203,246,225,208,205,238]})).unwrap();
    p.j.f.preparar_criacao();
    let a = p.ilha.area(204).unwrap();
    let origem = (315.86322, 465.8313);
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(origem)).unwrap();
    p.campo(0, 0.3);
    p.andar(&[(ESQ, 208.)]);
    p.campo(0, DT);
    assert_eq!(
        p.ilha.area(204).unwrap().celula(p.cena.p.0, p.cena.p.1),
        120
    );
    p.foto("greymon-volta-cabine");
    let antes = p.cena.p;
    for _ in 0..3 {
        p.campo(0, DT);
    }
    assert_eq!(p.cena.p, antes);
    p.foto("greymon-parado-cabine");
    p.andar(&[(DIR, 208.)]);
    assert!((p.cena.p.0 - origem.0).abs() < 0.25);
    p.foto("greymon-volta-leste");
}

// Chamar depois de recrutar_tyrannomon(p), na mesma ficha, ao amanhecer.
fn recrutar_birdramon(p: &mut Percurso) {
    use campanha::CenaCanion::{Bando, Elevador, Ninho, Ponte, RumorBando, RumorPonte, Tremor};

    fn local(p: &Percurso, area: usize, pos: (f32, f32)) {
        assert_eq!(p.cena.id, area);
        let (x, y) = p.cena.p;
        assert!(
            (x - pos.0).hypot(y - pos.1) < 0.25,
            "retomada em {area}: esperado {pos:?}, obtido {:?}",
            p.cena.p
        );
    }

    fn celula(p: &Percurso) -> u8 {
        let (x, y) = p.cena.p;
        p.ilha.area(p.cena.id).unwrap().celula(x, y)
    }

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            if celula(p) == 120 {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            } else {
                usar_no_campo(p, 32);
            }
        }
        assert!(!p.j.f.banheiro());
        assert_eq!(p.j.f.sono(), p.j.f.dia == 9);
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn avancar(p: &mut Percurso) {
        assert_eq!(p.j.modo, Modo::Conversa, "{} {:?}", p.cena.id, p.cena.p);
        p.atualizar(OK, DT);
        p.esperar_canion();
    }

    fn pagina(p: &Percurso, cena: campanha::CenaCanion, i: u8) {
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(
            p.j.f.campanha.fala_canion(),
            Some((cena, i)),
            "área {} {:?}, {} / {}",
            p.cena.id,
            p.cena.p,
            p.j.autor,
            p.j.fala
        );
    }

    fn embarcar(p: &mut Percurso, destino: usize) {
        // Mesmo consumo do embarque que main.rs ao fechar a conversa.
        assert_eq!(p.j.modo, Modo::Atlas);
        let (area, entrada) = p.j.f.campanha.travessia().expect("destino do roteiro");
        assert_eq!((area, entrada), (destino, 0));
        let a = p.ilha.area(area).unwrap();
        let chegada = a.spawn(entrada).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(chegada)).unwrap();
        p.campo(0, 0.26);
        local(p, destino, chegada);
        assert!(p.j.f.campanha.travessia().is_none());
    }

    fn yuramon(p: &mut Percurso, ponte: bool) {
        assert_eq!(p.cena.id, 204);
        if ponte {
            // Da cabine, aproximar-se pelo leste de Yuramon.
            p.andar(&[(DIR, 104.), (BAIXO, 76.)]);
        } else {
            // Volta do Piloto pela entrada sul da vila, spawn 0.
            p.andar(&[(ESQ, 240.), (CIMA, 76.)]);
        }
        p.campo(OK, DT);
        p.esperar_canion();
        let (cena, fim) = if ponte {
            (RumorPonte, 2)
        } else {
            (RumorBando, 5)
        };
        pagina(p, cena, 0);
        assert_eq!(p.j.autor, "Yuramon");
        assert!(p.j.fala.contains("Grande Cânion"), "{}", p.j.fala);
        assert_eq!(p.j.f.campanha.flag(197), !ponte);
        avancar(p);
        foto_de_cena(
            p,
            if ponte {
                "canion-yuramon-ponte"
            } else {
                "canion-yuramon-bando"
            },
        );
        for i in 1..fim {
            pagina(p, cena, i);
            avancar(p);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.f.campanha.flag(124));
        assert_eq!(p.j.f.campanha.ponte_canion(), !ponte);
        p.andar(&[(DIR, 240.), (BAIXO, 76.), (ESQ, 12.)]);
        p.cruzar(51, 180);
    }

    fn loja(p: &mut Percurso) {
        p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 216);
        p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
        p.campo(OK, DT);
        if p.j.modo == Modo::Conversa {
            p.falas(1);
            p.campo(OK, DT);
        }
        assert_eq!(p.j.modo, Modo::Loja);
        // Todos os plantões regulares têm estes produtos. O preço e os
        // débitos passam pelo balcão e incluem o Piloto usado na ponte.
        for (id, meta, preco) in [
            // Levar reserva para o trio da caverna após as seis
            // lutas da rota. Todas as unidades saem do saldo da ficha.
            (0, 84, 100),
            (4, 8, 300),
            (22, 1, 300),
            (32, 2, 300),
            (38, 6, 50),
        ] {
            let linha = bolsa::lista(&p.j).iter().position(|&v| v == id).unwrap();
            for _ in p.j.escolha..linha {
                p.atualizar(BAIXO, DT);
            }
            assert_eq!(p.j.escolha, linha);
            let antes = bolsa::quantidade(&p.j.f, id);
            let n = (meta - antes).max(0);
            let saldo = p.j.f.dinheiro;
            assert!(saldo >= preco * n, "saldo {saldo} para {n} do item {id}");
            for _ in 0..n {
                p.atualizar(OK, DT);
            }
            assert_eq!(bolsa::quantidade(&p.j.f, id), antes + n, "compra de {id}");
            assert_eq!(p.j.f.dinheiro, saldo - n * preco);
            if id == 0 {
                println!("Antes do cânion, {n} curas compradas por {} Bits. Estoque {}",n*preco,bolsa::quantidade(&p.j.f,0));
            }
        }
        p.atualizar(VOLTAR, DT);
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 180);
        let (x, y) = p.cena.p;
        p.andar(&[
            (ESQ, x - 18.),
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 76.),
            (DIR, 154.),
        ]);
    }

    fn ir_ate_a_ponte(p: &mut Percurso, comprar: bool) {
        if comprar {
            loja(p);
        } else {
            p.andar(&[(BAIXO, 116.), (DIR, 88.)]);
        }
        // Entre o restaurante e a arena, ao sul da entrada de Kunemon.
        p.andar(&[(BAIXO, 88.), (DIR, 248.), (CIMA, 32.)]);
        p.cruzar(53, 9);
        p.andar(&[(BAIXO, 72.), (DIR, 560.), (CIMA, 16.)]);
        p.cruzar(112, 11);
        p.andar(&[(BAIXO, 160.), (DIR, 368.)]);
        p.cruzar(111, 12);
        cuidar(p);
        p.andar(&[(BAIXO, 64.), (DIR, 224.), (CIMA, 184.), (DIR, 64.)]);
        p.cruzar(110, 13);
        // Saída sul de TROP02 para TROP03, antes do cemitério.
        p.andar(&[(CIMA, 64.), (DIR, 664.)]);
        p.cruzar(112, 14);
        p.andar(&[(CIMA, 64.), (DIR, 208.), (CIMA, 480.)]);
        p.cruzar(110, 36);
        cuidar(p);
        p.andar(&[(CIMA, 544.), (DIR, 20.), (CIMA, 16.)]);
        assert_eq!(celula(p), 53);
    }

    fn descobrir_ponte(p: &mut Percurso) {
        p.esperar_canion();
        for i in 0..3 {
            pagina(p, Ponte, i);
            assert!(!p.j.f.campanha.ponte_canion());
            match i {
                0 => assert!(p.j.fala.contains("ponte invisível"), "{}", p.j.fala),
                2 => {
                    assert!(p.j.fala.contains("andar por cima"), "{}", p.j.fala);
                    foto_de_cena(p, "canion-ponte-invisivel");
                }
                _ => {}
            }
            avancar(p);
        }
        assert!(p.j.f.campanha.ponte_canion());
        assert!(!p.j.f.campanha.flag(197));
        p.campo(0, DT);
        local(p, 36, (408.408, 103.036));
        usar_no_campo(p, 22);
        assert_eq!(bolsa::quantidade(&p.j.f, 22), 0);
        cuidar(p);
    }

    fn tremor(p: &mut Percurso) {
        assert_eq!(p.j.modo, Modo::Atlas);
        p.andar(&[(CIMA, 60.), (DIR, 60.), (CIMA, 30.)]);
        p.cruzar(111, 44);
        // Passar por baixo dos dois guardas, mesmo na troca do turno.
        p.andar(&[
            (BAIXO, 24.),
            (DIR, 72.),
            (BAIXO, 16.),
            (DIR, 508.),
            (BAIXO, 12.),
            (DIR, 96.),
            (CIMA, 20.),
            (DIR, 64.),
        ]);
        p.cruzar(52, 43);
        cuidar(p);
        assert!(p.j.f.campanha.flag(197));
        assert!(!p.j.f.campanha.flag(141) && !p.j.f.campanha.flag(142));
        p.andar(&[(ESQ, 216.), (CIMA, 304.)]);
        p.esperar_canion();
        pagina(p, Tremor, 0);
        assert!(p.j.f.campanha.flag(141) && p.j.f.campanha.flag(143));
        avancar(p);
        pagina(p, Tremor, 1);
        assert!(p.j.fala.contains("tremer"), "{}", p.j.fala);
        foto_de_cena(p, "canion-tremor");
        avancar(p);
        p.campo(0, DT);
        local(p, 43, (110.768, 92.459));
        assert!(p.j.f.campanha.flag(141) && p.j.f.campanha.flag(143));
        assert!(!p.j.f.campanha.flag(142));
        let (x, y) = p.cena.p;
        p.andar(&[(DIR, 216. - x), (BAIXO, 198. - y)]);
        assert_eq!(celula(p), 54);
        assert!(!p.j.f.campanha.flag(143));
        assert_eq!(p.j.f.campanha.penhasco(), 43);
    }

    fn duelo(p: &mut Percurso, grupo: &[(u32, i32)], bits: i32, foto: &str) {
        let saldo = p.j.f.dinheiro;
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("duelo do Grande Cânion");
        assert!(!l.solo);
        let adversarios = l
            .oponentes()
            .iter()
            .map(|n| (n.id, n.max))
            .collect::<Vec<_>>();
        assert_eq!(adversarios.as_slice(), grupo);
        p.foto(foto);
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        let restantes = l.oponentes().iter().map(|n| n.pv).collect::<Vec<_>>();
        println!("Cânion {grupo:?}, fase {}, rivais {restantes:?}, parceiro {} PV {} PM, {} curas e {} discos, dia {} min {:.2}",
            l.fase, p.j.f.pv, p.j.f.pm, bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4), p.j.f.dia, p.j.f.minutos);
        assert_eq!(l.fase, 3);
        assert!(restantes.iter().all(|&pv| pv == 0));
        assert_eq!(p.j.f.dinheiro, saldo + bits);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        p.esperar_canion();
        assert_eq!(p.j.modo, Modo::Conversa);
    }

    fn emboscada(p: &mut Percurso) {
        // Abordar 51 pelo sul. Tocar a célula 52 pelo norte antes de 51
        // impediria o ataque do bando até a próxima entrada no mapa.
        // Acampar ao sul do gatilho. Na manhã seguinte, aproximar-se
        // pela célula 51 antes que o grupo deixe o local.
        p.andar(&[(BAIXO, 186.), (DIR, 400.)]);
        cuidar(p);
        situacao_do_treino(p);
        assert_eq!(p.j.f.dia, 9);
        assert_eq!(p.cena.id, 43);
        let acampamento = p.cena.p;
        p.dormir_sem_cartao();
        assert_eq!(p.j.f.dia, 10);
        assert_eq!(p.cena.id, 43);
        assert_eq!(p.cena.p, acampamento);
        assert!(!p.j.f.sono());
        assert!(p.j.f.campanha.recrutou(8));
        assert!([144, 187, 188, 313, 208].iter().all(|&k| p.j.f.campanha.flag(k)));
        cuidar(p);
        p.foto("canion-amanhecer");
        situacao_do_treino(p);
        p.andar(&[(CIMA, 120.)]);
        p.esperar_canion();
        assert!(!p.j.f.campanha.flag(98));
        for i in 0..11 {
            pagina(p, Bando, i);
            assert!(!p.j.f.campanha.flag(198));
            match i {
                0 => assert!(p.j.fala.contains("bandidos"), "{}", p.j.fala),
                2 => {
                    foto_de_cena(p, "canion-emboscada");
                    local(p, 43, (581.708, 122.189));
                }
                5 => foto_de_cena(p, "canion-ogremon"),
                _ => {}
            }
            avancar(p);
        }
        duelo(
            p,
            &[(154, 3600), (3, 900), (3, 900)],
            650,
            "canion-duelo-bando",
        );
        for i in 11..=12 {
            pagina(p, Bando, i);
            assert!(!p.j.f.campanha.flag(198) && !p.j.f.campanha.flag(155));
            if i == 11 {
                foto_de_cena(p, "canion-ogremon-fuga");
            }
            avancar(p);
        }
        assert!(p.j.f.campanha.flag(198) && p.j.f.campanha.flag(155));
        assert!(!p.j.f.campanha.recrutou(34));
        assert_eq!(p.j.f.campanha.prosperidade(), 34);
        p.campo(0, DT);
        local(p, 43, (581.708, 122.189));
        cuidar(p);
    }

    fn subir(p: &mut Percurso) {
        let y = p.cena.p.1;
        p.andar(&[(CIMA, y - 20.)]);
        p.cruzar(111, 38);
        p.andar(&[(CIMA, 312.), (DIR, 40.), (CIMA, 136.)]);
        assert_eq!(celula(p), 82);
        cuidar(p);
        while p.j.f.max - p.j.f.pv >= 410 && bolsa::quantidade(&p.j.f, 0) > 0 {
            usar_no_campo(p, 0);
        }
        while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 && bolsa::quantidade(&p.j.f, 4) > 0 {
            usar_no_campo(p, 4);
        }
        p.campo(OK, DT);
        p.esperar_canion();
        pagina(p, Elevador, 0);
        avancar(p);
        pagina(p, Elevador, 1);
        foto_de_cena(p, "canion-elevador");
        avancar(p);
        embarcar(p, 129);
    }

    fn ninho(p: &mut Percurso) {
        assert!(!p.j.f.campanha.recrutou(21));
        p.andar(&[(ESQ, 288.)]);
        p.esperar_canion();
        for i in 0..3 {
            pagina(p, Ninho, i);
            if i == 1 {
                assert!(p.j.fala.contains("ninho"), "{}", p.j.fala);
                foto_de_cena(p, "canion-ninho");
            }
            avancar(p);
        }
        duelo(p, &[(143, 3700)], 1000, "canion-duelo-birdramon");
        for i in 3..=16 {
            pagina(p, Ninho, i);
            assert!(!p.j.f.campanha.recrutou(21));
            assert_eq!(p.j.f.campanha.prosperidade(), 34);
            match i {
                3 => foto_de_cena(p, "canion-birdramon"),
                15 => foto_de_cena(p, "canion-voo"),
                16 => {
                    assert!(p.j.fala.contains("Birdramon"), "{}", p.j.fala);
                    foto_de_cena(p, "canion-anuncio");
                }
                _ => {}
            }
            avancar(p);
        }
        assert!(p.j.f.campanha.flag(221) && p.j.f.campanha.recrutou(21));
        assert_eq!(p.j.f.campanha.prosperidade(), 36);
        // O voo de retorno é parte do convite. Não há compra no Expresso.
        embarcar(p, 204);
        cuidar(p);
        p.foto("canion-retorno");
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 9, 5));
    assert_eq!(celula(p), 120);
    assert!(p.j.f.campanha.recrutou(8));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (22, 34)
    );
    for flag in [103, 124, 141, 142, 143, 155, 197, 198, 221] {
        assert!(!p.j.f.campanha.flag(flag), "pré-condição inesperada {flag}");
    }
    cuidar(p);
    yuramon(p, true);
    ir_ate_a_ponte(p, true);
    let saldo = p.j.f.dinheiro;
    descobrir_ponte(p);
    yuramon(p, false);
    ir_ate_a_ponte(p, false);
    tremor(p);
    emboscada(p);
    subir(p);
    ninho(p);
    assert_eq!(p.j.f.dinheiro, saldo + 1650);
    assert_eq!(p.j.f.campanha.cidade().len(), 23);
    println!("Retorno de Birdramon no dia {} com 23 moradores, 36 de prosperidade e 1650 Bits nos dois combates.",p.j.f.dia);
    assert_eq!(p.j.f.dia, 10);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

// Na mesma partida, depois de recrutar_birdramon(p). O voo até o cânion
// é pago no balcão. A volta à plataforma baixa exige contornar a montanha.
fn recrutar_shellmon(p: &mut Percurso) {
    use campanha::CenaCanion::{
        CabineOgro, Elevador, Formacao, Fortaleza, Guarda, Sentinela, Shellmon, Voz,
    };

    // Alvos em pixels do mapa. Cada eixo usa as teclas e a colisão normal,
    // inclusive nas curvas de 2 ou 3 pixels da passarela de GCAN02.
    fn x(p: &mut Percurso, alvo: f32) {
        let dx = alvo - p.cena.p.0;
        if dx.abs() > 0.01 {
            p.andar(&[(if dx < 0. { ESQ } else { DIR }, dx.abs())]);
        }
    }
    fn y(p: &mut Percurso, alvo: f32) {
        let dy = alvo - p.cena.p.1;
        if dy.abs() > 0.01 {
            p.andar(&[(if dy < 0. { CIMA } else { BAIXO }, dy.abs())]);
        }
    }
    fn celula(p: &Percurso) -> u8 {
        let (x, y) = p.cena.p;
        p.ilha.area(p.cena.id).unwrap().celula(x, y)
    }
    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }
    fn preparar(p: &mut Percurso) {
        cuidar(p);
        while p.j.f.max - p.j.f.pv >= 410 && bolsa::quantidade(&p.j.f, 0) > 0 {
            usar_no_campo(p, 0);
        }
        while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 && bolsa::quantidade(&p.j.f, 4) > 0 {
            usar_no_campo(p, 4);
        }
    }
    fn pagina(p: &Percurso, cena: campanha::CenaCanion, i: u8) {
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(
            p.j.f.campanha.fala_canion(),
            Some((cena, i)),
            "área {} {:?}, {} / {}",
            p.cena.id,
            p.cena.p,
            p.j.autor,
            p.j.fala
        );
    }
    fn responder(p: &mut Percurso, tecla: u32) {
        assert_eq!(p.j.modo, Modo::Conversa);
        p.atualizar(tecla, DT);
        p.esperar_canion();
    }
    fn embarcar(p: &mut Percurso, area: usize, entrada: usize) {
        assert_eq!(p.j.modo, Modo::Atlas);
        let viagem = p.j.f.campanha.travessia().expect("viagem do roteiro");
        assert_eq!(viagem, (area, entrada));
        let a = p.ilha.area(viagem.0).unwrap();
        let destino = a.spawn(viagem.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(destino)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (area, destino));
        assert!(p.j.f.campanha.travessia().is_none());
    }
    fn expresso(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        assert!(saldo >= 1000);
        y(p, 505.);
        x(p, 580.);
        assert_eq!(p.ilha.area(171).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 207);
        y(p, 205.);
        x(p, 163.);
        assert_eq!(celula(p), 81);
        assert!(!p.j.f.campanha.flag(89));
        p.campo(OK, DT);
        for i in 0..5 {
            assert!(p.j.pc.voo.is_some());
            assert_eq!(p.j.autor, "Birdramon");
            if i == 1 {
                foto_de_cena(p, "shellmon-expresso");
            }
            responder(p, OK);
        }
        assert!(p.j.f.campanha.flag(89));
        responder(p, OK); // Primeira rota, Grande Cânion.
        assert_eq!(p.j.f.dinheiro, saldo);
        assert!(p.j.f.campanha.travessia().is_none());
        responder(p, OK);
        assert_eq!(p.j.f.dinheiro, saldo - 1000);
        assert!(p.j.pc.voo.is_none());
        assert_eq!(p.j.fala, "Segurem firme!");
        responder(p, OK);
        embarcar(p, 38, 9);
    }
    fn cabine(p: &mut Percurso, destino: usize) {
        assert_eq!(celula(p), if p.cena.id == 38 { 82 } else { 81 });
        assert!(p.j.f.campanha.flag(155));
        p.campo(OK, DT);
        p.esperar_canion();
        pagina(p, Elevador, 0);
        responder(p, OK);
        pagina(p, Elevador, 1);
        responder(p, COMPARAR); // Descer um andar na ida, subir um na volta.
        embarcar(p, destino, 2);
    }
    fn guarda(p: &mut Percurso) {
        y(p, 243.);
        x(p, 340.);
        cabine(p, 41);
        x(p, 220.);
        y(p, 616.);
        x(p, 158.);
        p.cruzar(110, 40);
        x(p, 730.);
        y(p, 376.);
        x(p, 399.);
        p.campo(OK, DT);
        p.esperar_canion();
        for i in 0..4 {
            pagina(p, Guarda, i);
            assert!(!p.j.f.campanha.flag(200));
            if i == 0 {
                foto_de_cena(p, "shellmon-guarda");
            }
            responder(p, OK);
        }
        assert!(p.j.f.campanha.flag(200) && p.j.luta.is_none());
        embarcar(p, 45, 0);
    }
    fn lutar(p: &mut Percurso, rivais: &[(u32, i32)], ganho: i32, foto: &str) {
        let saldo = p.j.f.dinheiro;
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("luta no caminho de Shellmon");
        let ids: Vec<_> = l.oponentes().iter().map(|n| (n.id, n.max)).collect();
        assert_eq!(ids.as_slice(), rivais);
        p.foto(foto);
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Shellmon {ids:?}, fase {}, {} PV {} PM, {} curas e {} discos de PM, dia {} min {:.2}",
            l.fase,
            p.j.f.pv,
            p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4),
            p.j.f.dia,
            p.j.f.minutos
        );
        assert_eq!(l.fase, 3);
        assert!(l.oponentes().iter().all(|n| n.pv == 0));
        assert_eq!(p.j.f.dinheiro, saldo + ganho);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        p.esperar_canion();
    }
    fn fortaleza(p: &mut Percurso) {
        // Passar pelo flanco direito dos três Gabumon do primeiro salão.
        y(p, 241.);
        x(p, 236.);
        y(p, 177.);
        x(p, 274.);
        y(p, 89.);
        x(p, 245.);
        y(p, 79.);
        p.cruzar(111, 46);
        x(p, 448.);
        y(p, 165.);
        x(p, 369.);
        y(p, 83.);
        x(p, 393.);
        p.cruzar(111, 47);
        // O trio de Agumon fecha toda a saída de OGRE02. Abordar o
        // primeiro pela esquerda sem dar tempo ao gatilho de proximidade.
        preparar(p);
        y(p, 195.);
        x(p, 326.);
        y(p, 169.);
        p.campo(OK, DT);
        p.esperar_canion();
        pagina(p, Formacao(5), 0);
        foto_de_cena(p, "shellmon-formacao");
        responder(p, OK);
        lutar(p, &[(3, 1100); 3], 1200, "shellmon-duelo-agumons");
        assert_eq!(p.j.modo, Modo::Atlas);
        preparar(p);
        x(p, 414.);
        y(p, 156.);
        // As curas que os Agumon deixam no chão têm prioridade sobre
        // a porta. Cada X recolhe somente a unidade mais próxima.
        while p
            .j
            .f
            .no_chao
            .iter()
            .any(|q| q.area == 47 && crate::colisao::distancia(p.cena.p, q.pos) < 44.)
        {
            let antes = bolsa::quantidade(&p.j.f, 0);
            p.campo(OK, DT);
            assert_eq!(bolsa::quantidade(&p.j.f, 0), antes + 1);
        }
        p.cruzar(111, 48);
        // Entre os dois guardas do salão, distintos dos dois do chefe.
        x(p, 338.);
        y(p, 170.);
        x(p, 260.);
        y(p, 157.);
        p.esperar_canion();
        for i in 0..=4 {
            pagina(p, Fortaleza, i);
            assert!(!p.j.f.campanha.flag(175) && !p.j.f.campanha.flag(176));
            if i == 2 {
                foto_de_cena(p, "shellmon-fortaleza");
            }
            responder(p, OK);
        }
        lutar(
            p,
            &[(154, 4000), (3, 1100), (3, 1100)],
            900,
            "shellmon-duelo-ogremon",
        );
        for i in 5..=11 {
            pagina(p, Fortaleza, i);
            assert!(!p.j.f.campanha.flag(175));
            assert_eq!(p.j.f.campanha.flag(176), i >= 10);
            if i == 10 {
                foto_de_cena(p, "shellmon-fuga");
            }
            responder(p, OK);
        }
        p.campo(0, DT);
        assert!(p.j.f.campanha.flag(175) && p.j.f.campanha.flag(176));
        assert!(!p.j.f.campanha.recrutou(34));
        let (u, v) = p.cena.p;
        assert!(
            (u - 420.293).hypot(v - 118.659) < 0.25,
            "após a fuga {:?}",
            p.cena.p
        );
        cuidar(p);
        x(p, 411.);
        y(p, 82.);
        // O contato com 51 abre a pergunta sem pressionar X.
        p.esperar_canion();
        pagina(p, CabineOgro, 1);
        responder(p, OK);
        embarcar(p, 37, 3);
        assert!(p.j.f.campanha.flag(180) && !p.j.f.campanha.flag(181));
        assert_eq!(p.j.f.campanha.plataforma(), 39);
    }
    fn passarela(p: &mut Percurso, ida: bool) {
        // Mesmo corredor de GCAN02 nos dois sentidos. Traçar a curva
        // pelos centros das células mantém os pés longe das duas bordas.
        let rampa = [
            (271., 150.),
            (271., 142.),
            (277., 142.),
            (277., 113.),
            (303., 113.),
            (303., 110.),
            (330., 110.),
            (330., 107.),
            (358., 107.),
            (358., 104.),
            (386., 104.),
            (386., 101.),
            (413., 101.),
            (413., 99.),
        ];
        for k in 0..rampa.len() {
            let (u, v) = rampa[if ida { k } else { rampa.len() - 1 - k }];
            x(p, u);
            y(p, v);
        }
        x(p, if ida { 512. } else { 227. });
        assert_eq!(celula(p), if ida { 51 } else { 81 });
    }
    fn pedido(p: &mut Percurso) {
        passarela(p, true);
        p.cruzar(51, 39);
        preparar(p);
        y(p, 470.);
        x(p, 404.);
        y(p, 317.);
        x(p, 430.);
        // O Goburimon de GCAN04 ocupa toda a largura útil do desfiladeiro.
        p.campo(OK, DT);
        p.esperar_canion();
        pagina(p, Sentinela, 0);
        responder(p, OK);
        lutar(p, &[(80, 1000)], 300, "shellmon-goburimon");
        assert_eq!(p.j.modo, Modo::Atlas);
        y(p, 280.);
        x(p, 419.);
        y(p, 220.);
        x(p, 383.);
        y(p, 184.);
        x(p, 365.);
        y(p, 145.);
        p.esperar_canion();
        for i in 0..=10 {
            pagina(p, Voz, i);
            assert!(!p.j.f.campanha.flag(182));
            if i == 0 || i == 6 {
                foto_de_cena(
                    p,
                    if i == 0 {
                        "shellmon-grito"
                    } else {
                        "shellmon-pedido"
                    },
                );
            }
            responder(p, OK);
        }
        assert!(p.j.f.campanha.flag(182) && !p.j.f.campanha.flag(235));
        p.campo(0, DT);
        cuidar(p);
        y(p, 184.);
        x(p, 383.);
        y(p, 220.);
        x(p, 419.);
        y(p, 280.);
        x(p, 430.);
        y(p, 317.);
        x(p, 404.);
        y(p, 470.);
        x(p, 128.);
        y(p, 711.);
        x(p, 103.);
        y(p, 751.);
        p.cruzar(110, 37);
        passarela(p, false);
        p.campo(OK, DT);
        p.esperar_canion();
        // X no título e X na pergunta. Mesmo havendo um cogumelo
        // alcançável perto do botão, a interação do painel tem prioridade.
        pagina(p, CabineOgro, 0);
        responder(p, OK);
        pagina(p, CabineOgro, 1);
        foto_de_cena(p, "shellmon-descida");
        responder(p, OK);
        embarcar(p, 48, 1);
        assert!(p.j.f.campanha.flag(181) && !p.j.f.campanha.flag(180));
        assert_eq!(p.j.f.campanha.plataforma(), 127);
    }
    fn contornar(p: &mut Percurso) {
        // Subir de novo pela sala do chefe levantaria o piso. Sair da
        // fortaleza pela frente e voltar à plataforma pelo lado do gelo.
        y(p, 491.);
        p.cruzar(110, 47);
        x(p, 190.);
        y(p, 280.);
        x(p, 64.);
        p.cruzar(110, 46);
        y(p, 199.);
        x(p, 490.);
        y(p, 216.);
        x(p, 614.);
        p.cruzar(110, 45);
        x(p, 221.);
        y(p, 358.);
        p.cruzar(110, 40);
        y(p, 377.);
        x(p, 880.);
        y(p, 338.);
        p.cruzar(110, 41);
        cuidar(p);
        y(p, 202.);
        x(p, 332.);
        y(p, 174.);
        cabine(p, 38);
        x(p, 232.);
        y(p, 188.);
        x(p, 98.);
        y(p, 67.);
        x(p, 26.);
        y(p, 57.);
        x(p, 10.);
        p.cruzar(111, 88);
        x(p, 295.);
        y(p, 380.);
        x(p, 108.);
        y(p, 404.);
        assert_eq!(celula(p), 51);
        assert_eq!(p.j.f.campanha.plataforma(), 127);
        // A conexão estática de FRZL01 aponta para a variante alta.
        // Usar a escolha de Passeio::porta e permitir o ajuste de colisão.
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 127);
        // O ajuste do spawn pode deixar o treinador a menos de 36 px
        // da saída para a neve, que tem prioridade sobre a conversa.
        x(p, 303.);
        let (u, v) = p.cena.p;
        let d = crate::colisao::distancia((u, v), (353.131, 80.761));
        let raio = crate::colisao::separacao(0, 155);
        assert!(
            (raio..raio + 21.).contains(&d),
            "entrada {:?}, distância {d}",
            p.cena.p
        );
    }
    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 10, 5));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (23, 36)
    );
    for f in [155, 198, 221] {
        assert!(p.j.f.campanha.flag(f));
    }
    for f in [175, 176, 180, 181, 182, 200, 235] {
        assert!(!p.j.f.campanha.flag(f), "flag inicial {f}");
    }
    let saldo = p.j.f.dinheiro;
    cuidar(p);
    expresso(p);
    guarda(p);
    fortaleza(p);
    pedido(p);
    contornar(p);
    p.campo(OK, DT);
    p.esperar_canion();
    for i in 0..=11 {
        pagina(p, Shellmon, i);
        assert!(!p.j.f.campanha.flag(235));
        assert_eq!(p.j.f.campanha.prosperidade(), 36);
        match i {
            0 => foto_de_cena(p, "shellmon-resgate"),
            8 => foto_de_cena(p, "shellmon-convite"),
            11 => foto_de_cena(p, "shellmon-anuncio"),
            _ => {}
        }
        responder(p, OK);
    }
    assert!(p.j.f.campanha.flag(235) && p.j.f.campanha.recrutou(35));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (24, 38)
    );
    assert_eq!(p.j.f.dinheiro, saldo - 1000 + 1200 + 900 + 300);
    assert_eq!(p.j.f.dia, 10);
    p.campo(0, DT);
    cuidar(p);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

// Após recrutar_whamon. A flag 150 mantém o caminho de MAYO11 aberto
// para quem entra a pé e suspende o expresso do túnel até obter a 234.
fn recrutar_ogremon(p: &mut Percurso) {
    use campanha::CenaCanion::{Tunel, Vencido};

    fn celula(p: &Percurso) -> u8 {
        p.ilha
            .area(p.cena.id)
            .unwrap()
            .celula(p.cena.p.0, p.cena.p.1)
    }
    fn porta(p: &mut Percurso, id: usize) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, id);
    }
    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            if p.cena.id == 204 && celula(p) == 120 {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            } else {
                usar_no_campo(p, 32);
            }
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }
    fn voltar_da_praia(p: &mut Percurso) {
        use campanha::EventoGelo::*;
        let saldo = p.j.f.dinheiro;
        p.andar(&[(CIMA, 32.), (DIR, 68.)]);
        p.cruzar(110, 132);
        p.andar(&[(BAIXO, 84.), (DIR, 212.), (BAIXO, 184.), (DIR, 112.)]);
        p.cruzar(112, 133);
        // A mesma troca de FRZL14 feita ao voltar do Santuário. Não se
        // ganha o último tesouro de Mojyamon repetindo uma única oferta.
        p.andar(&[
            (BAIXO, 82.),
            (DIR, 313.),
            (BAIXO, 150.),
            (DIR, 69.),
            (BAIXO, 105.),
        ]);
        let carne = bolsa::quantidade(&p.j.f, 39);
        let antes = bolsa::quantidade(&p.j.f, 22);
        assert!(carne > 0 && bolsa::cabe_uma(&p.j.f, 22));
        p.campo(OK, DT);
        assert_eq!(p.j.pc.inverno, Saudacao { posto: 1 });
        p.atualizar(OK, DT);
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.inverno, Trocas { posto: 1, linha: 0 });
        p.atualizar(OK, DT);
        assert_eq!(
            p.j.pc.inverno,
            Confirmar {
                posto: 1,
                linha: 0,
                sim: true
            }
        );
        foto_conversa(p, "ogremon-piloto");
        p.atualizar(OK, DT);
        assert_eq!(p.j.pc.inverno, Recibo { posto: 1 });
        assert_eq!(bolsa::quantidade(&p.j.f, 39), carne - 1);
        assert_eq!(bolsa::quantidade(&p.j.f, 22), antes + 1);
        p.atualizar(OK, DT);
        assert!(!p.j.f.campanha.recrutou(52));
        usar_no_campo(p, 22);
        assert_eq!(p.cena.id, 204);
        assert_eq!(p.j.f.dinheiro, saldo);
        assert_eq!(bolsa::quantidade(&p.j.f, 22), antes);
        cuidar(p);
    }
    fn provisoes(p: &mut Percurso) {
        // A luta na caverna soma 10.700 PV. Completar apenas as pilhas
        // que baixaram do necessário, com os preços do balcão da praça.
        balcao_da_praca(p, [24, 4, 2, 4]);
        let (x, y) = p.cena.p;
        p.andar(&[(ESQ, x - 18.), (BAIXO, 235. - y)]);
        p.cruzar(51, 109);
    }
    fn entrar_na_mina(p: &mut Percurso) {
        p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
        p.cruzar(52, 111);
        p.andar(&[(ESQ, 432.), (BAIXO, 352.), (ESQ, 120.)]);
        p.cruzar(112, 7);
        p.andar(&[(CIMA, 24.), (ESQ, 344.), (CIMA, 56.), (ESQ, 184.)]);
        assert_eq!(celula(p), 53);
        assert!(p.j.f.campanha.perseguicao_tunel() && p.j.f.campanha.atalho_aberto());
        p.foto("ogremon-mina");
        porta(p, 24);
        assert_eq!(p.cena.p, p.ilha.area(24).unwrap().spawn(0).unwrap());
        assert!(p.j.f.campanha.travessia().is_none());
        cuidar(p);
        while p.j.f.max - p.j.f.pv >= 410 {
            usar_no_campo(p, 0);
        }
        while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
            usar_no_campo(p, 4);
        }
        p.andar(&[(ESQ, 296.), (BAIXO, 296.), (ESQ, 32.)]);
        p.cruzar(111, 25);
        // A saída de rotas.bin chega na célula 0, a um passo da faixa.
        if celula(p) != 51 {
            let y = p.cena.p.1;
            p.andar(&[(BAIXO, 278. - y)]);
        }
        assert_eq!(celula(p), 51);
        p.esperar_canion();
        assert_eq!(p.j.modo, Modo::Conversa);
    }
    fn duelo(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        for i in 0..6 {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.campanha.fala_canion(), Some((Tunel, i)));
            assert!(p.j.f.campanha.perseguicao_tunel());
            assert_eq!(p.j.f.campanha.prosperidade(), 40);
            if i == 0 {
                foto_de_cena(p, "ogremon-bloqueio");
            } else if i == 4 {
                foto_de_cena(p, "ogremon-revanche");
            }
            p.atualizar(OK, DT);
            p.esperar_canion();
        }
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("último duelo de Ogremon");
        let ids: Vec<_> = l.oponentes().iter().map(|r| (r.id, r.max)).collect();
        assert_eq!(ids.as_slice(), &[(3, 500), (3, 500), (154, 3600)]);
        p.foto("ogremon-tunel");
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Ogremon {ids:?}, fase {}, rivais {:?}, Greymon {} PV {} PM, {} curas e {} discos, {} Bits, dia {} min {:.2}",
            l.fase, l.oponentes().iter().map(|r| r.pv).collect::<Vec<_>>(),
            p.j.f.pv, p.j.f.pm, bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4),
            p.j.f.dinheiro, p.j.f.dia, p.j.f.minutos
        );
        assert_eq!(l.fase, 3);
        assert!(l.oponentes().iter().all(|n| n.pv == 0));
        assert_eq!(p.j.f.dinheiro, saldo + 450);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        p.esperar_canion();
        for i in 6..=21 {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(p.j.f.campanha.fala_canion(), Some((Tunel, i)));
            assert!(!p.j.f.campanha.flag(234));
            assert_eq!(p.j.f.campanha.prosperidade(), 40);
            match i {
                6 => foto_de_cena(p, "ogremon-caidos"),
                10 => foto_de_cena(p, "ogremon-confissao"),
                13 => foto_de_cena(p, "ogremon-convite"),
                21 => foto_de_cena(p, "ogremon-anuncio"),
                _ => {}
            }
            p.atualizar(OK, DT);
            p.esperar_canion();
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.f.campanha.flag(234) && p.j.f.campanha.recrutou(34));
        assert!(!p.j.f.campanha.perseguicao_tunel());
        assert_eq!(
            (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
            (26, 42)
        );
        p.campo(0, DT);
        assert!(p.j.f.campanha.ogremon_caidos());
        let (x, y) = p.cena.p;
        assert!(
            (x - 460.717).hypot(y - 358.052) < 0.25,
            "retomada {:?}",
            p.cena.p
        );
        // Alcançar os guardas por cima, fora do raio de coleta das curas.
        p.andar(&[(DIR, 2.), (CIMA, 39.)]);
        for (evento, nome) in [(10, "ogremon-direita"), (9, "ogremon-esquerda")] {
            if evento == 9 {
                p.andar(&[(ESQ, 32.)]);
            }
            p.campo(OK, DT);
            p.esperar_canion();
            assert_eq!(p.j.f.campanha.fala_canion(), Some((Vencido(evento), 0)));
            foto_de_cena(p, nome);
            p.atualizar(OK, DT);
            p.esperar_canion();
            assert_eq!(p.j.modo, Modo::Atlas);
            assert!(p.j.luta.is_none() && p.j.f.campanha.ogremon_caidos());
        }
        assert_eq!(p.j.f.dinheiro, saldo + 450);
        cuidar(p);
    }
    fn atalho(p: &mut Percurso, cel: u8, esperado: (usize, usize), foto: &str) {
        assert_eq!(celula(p), cel);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Conversa);
        foto_conversa(p, foto);
        p.atualizar(OK, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        let (id, entrada) = p.j.f.campanha.travessia().expect("atalho de Drimogemon");
        assert_eq!((id, entrada), esperado);
        let a = p.ilha.area(id).unwrap();
        let pos = a.spawn(entrada).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (id, pos));
        assert!(p.j.f.campanha.travessia().is_none());
    }
    fn voltar(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        let y = p.cena.p.1;
        p.andar(&[(CIMA, y - 229.)]);
        p.cruzar(110, 24);
        assert!(!p.j.f.campanha.ogremon_caidos());
        p.andar(&[(DIR, 64.), (CIMA, 224.), (DIR, 356.), (BAIXO, 8.)]);
        p.cruzar(110, 7);
        // Agora a mesma faixa autoriza X nos dois sentidos.
        p.andar(&[(ESQ, 18.), (CIMA, 14.)]);
        atalho(p, 53, (23, 2), "ogremon-atalho");
        p.andar(&[(DIR, 46.)]);
        atalho(p, 51, (7, 1), "ogremon-atalho-volta");
        p.andar(&[(BAIXO, 14.), (DIR, 232.), (BAIXO, 64.), (DIR, 366.)]);
        p.cruzar(52, 111);
        p.andar(&[(DIR, 64.), (CIMA, 296.), (DIR, 464.)]);
        p.cruzar(110, 109);
        p.andar(&[(CIMA, 88.), (DIR, 392.), (CIMA, 336.), (DIR, 168.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 22.), (DIR, 288.), (CIMA, 224.), (DIR, 64.)]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        assert_eq!(celula(p), 120);
        cuidar(p);
        assert_eq!(p.j.f.dinheiro, saldo);
        assert_eq!(p.j.f.campanha.prosperidade(), 42);
        assert_eq!(p.j.f.dia, 10);
        assert!(!p.j.pc.salva());
        p.foto("ogremon-vila");
        situacao_do_treino(p);
    }
    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (135, 10, 5));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (25, 40)
    );
    assert!(p.j.f.campanha.flag(150) && p.j.f.campanha.flag(224));
    assert!(!p.j.f.campanha.flag(234) && !p.j.f.campanha.carregando());
    let antes = p.j.f.dinheiro;
    voltar_da_praia(p);
    provisoes(p);
    println!(
        "Reabastecimento para o túnel: {} Bits, restam {} curas, {} discos e {} carnes",
        antes - p.j.f.dinheiro,
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4),
        p.j.f.comida
    );
    entrar_na_mina(p);
    duelo(p);
    voltar(p);
}

// Depois de recrutar_shellmon(p), sem recarregar a ficha ou sair do campo.
fn recrutar_whamon(p: &mut Percurso) {
    use campanha::CenaCanion::{ConviteMar, Desembarque, NovaFortaleza, Resgate};

    fn x(p: &mut Percurso, alvo: f32) {
        let d = alvo - p.cena.p.0;
        if d.abs() > 0.01 {
            p.andar(&[(if d < 0. { ESQ } else { DIR }, d.abs())]);
        }
    }
    fn y(p: &mut Percurso, alvo: f32) {
        let d = alvo - p.cena.p.1;
        if d.abs() > 0.01 {
            p.andar(&[(if d < 0. { CIMA } else { BAIXO }, d.abs())]);
        }
    }
    fn celula(p: &Percurso) -> u8 {
        let (x, y) = p.cena.p;
        p.ilha.area(p.cena.id).unwrap().celula(x, y)
    }
    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert!(!p.j.f.sono() && !p.j.f.banheiro());
        assert_eq!(p.j.f.criacao.erros, 0);
    }
    fn avancar(p: &mut Percurso) {
        assert_eq!(p.j.modo, Modo::Conversa, "{} / {}", p.cena.id, p.j.fala);
        p.atualizar(OK, DT);
        p.esperar_canion();
    }
    fn embarcar(p: &mut Percurso, area: usize, entrada: usize) {
        assert_eq!(p.j.modo, Modo::Atlas);
        let viagem = p.j.f.campanha.travessia().expect("travessia de Whamon");
        assert_eq!(viagem, (area, entrada));
        let a = p.ilha.area(viagem.0).unwrap();
        let destino = a.spawn(viagem.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(destino)).unwrap();
        p.campo(0, 0.26);
        p.esperar_canion();
        assert_eq!(p.cena.id, area);
    }
    fn praia(p: &mut Percurso) {
        // A variante baixa de GCAN04 usa as saídas da alta, inclusive 111.
        x(p, 330.);
        y(p, 20.);
        assert_eq!(celula(p), 111);
        let s = p
            .ilha
            .area(39)
            .unwrap()
            .saida(p.cena.p.0, p.cena.p.1)
            .unwrap();
        assert_eq!((s.gatilho, s.destino), (111, 88));
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (88, s.chegada));
        y(p, 273.);
        x(p, 466.);
        y(p, 158.);
        p.cruzar(110, 89);
        x(p, 312.);
        y(p, 25.);
        p.cruzar(110, 90);
        y(p, 313.);
        x(p, 540.);
        y(p, 225.);
        x(p, 748.);
        p.cruzar(110, 93);
        y(p, 286.);
        x(p, 595.);
        y(p, 269.);
        // A separação automática na chegada a FRZL12 também ocorre na
        // primeira viagem até Penguinmon. Manter o caminho pelo alto.
        let s = p
            .ilha
            .area(93)
            .unwrap()
            .saida(p.cena.p.0, p.cena.p.1)
            .unwrap();
        assert_eq!((s.gatilho, s.destino), (110, 96));
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 96);
        assert!((p.cena.p.0 - s.chegada.0).hypot(p.cena.p.1 - s.chegada.1) < 3.);
        y(p, 195.);
        x(p, 179.);
        y(p, 279.);
        x(p, 259.);
        y(p, 377.);
        x(p, 395.);
        y(p, 617.);
        x(p, 659.);
        p.cruzar(111, 132);
        cuidar(p);
        x(p, 108.);
        y(p, 380.);
        x(p, 12.);
        p.cruzar(111, 135);
        y(p, 215.);
        x(p, 489.);
        y(p, 573.);
        assert_eq!(celula(p), 81);
    }
    fn pagina(p: &Percurso, cena: campanha::CenaCanion, i: u8) {
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(
            p.j.f.campanha.fala_canion(),
            Some((cena, i)),
            "{}",
            p.j.fala
        );
    }
    fn caverna(p: &mut Percurso) {
        p.campo(OK, DT);
        p.esperar_canion();
        for i in (0..=11).chain([15, 16]) {
            pagina(p, ConviteMar, i);
            assert!(p.j.f.campanha.flag(352));
            assert!(!p.j.f.campanha.flag(150) && !p.j.f.campanha.flag(224));
            match i {
                2 => foto_de_cena(p, "whamon-praia"),
                11 => foto_de_cena(p, "whamon-pedido"),
                16 => foto_de_cena(p, "whamon-costas"),
                _ => {}
            }
            avancar(p); // X na escolha 11, ajudar.
        }
        embarcar(p, 142, 1);
        pagina(p, Desembarque, 0);
        foto_de_cena(p, "whamon-desembarque");
        avancar(p);
        p.campo(0, DT);
        let (u, v) = p.cena.p;
        assert!(
            (u - 482.050).hypot(v - 235.672) < 0.25,
            "desembarque {:?}",
            p.cena.p
        );
        x(p, 608.);
        y(p, 244.);
        let s = p
            .ilha
            .area(142)
            .unwrap()
            .saida(p.cena.p.0, p.cena.p.1)
            .unwrap();
        assert_eq!((s.gatilho, s.destino), (110, 143));
        assert!(p.j.f.campanha.submarino());
        p.foto("whamon-submarino");
        p.campo(OK, DT);
        p.campo(0, 0.26);
        if p.j.modo == Modo::Atlas {
            p.campo(0, 0.26);
        }
        // A célula 51 é uma única casa da grade, sob o spawn 0 do MAP.
        assert_eq!(p.cena.id, 143);
        assert_eq!(p.cena.p, p.ilha.area(143).unwrap().spawn(0).unwrap());
        assert_eq!(celula(p), 51);
        p.esperar_canion();
        pagina(p, NovaFortaleza, 0);
    }
    fn lutar(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        for i in 0..16 {
            pagina(p, NovaFortaleza, i);
            assert!(!p.j.f.campanha.flag(150) && !p.j.f.campanha.flag(224));
            match i {
                5 => foto_de_cena(p, "whamon-ogremon"),
                13 => foto_de_cena(p, "whamon-guarda-costas"),
                _ => {}
            }
            avancar(p);
        }
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("batalha da caverna");
        let ids: Vec<_> = l.oponentes().iter().map(|n| (n.id, n.max)).collect();
        assert_eq!(ids.as_slice(), &[(154, 4400), (139, 1800), (112, 4500)]);
        p.foto("whamon-duelo");
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Whamon {ids:?}, fase {}, rivais {:?}, {} PV {} PM, {} curas e {} discos de PM, dia {} min {:.2}",
            l.fase, l.oponentes().iter().map(|r| r.pv).collect::<Vec<_>>(),
            p.j.f.pv, p.j.f.pm, bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4),
            p.j.f.dia, p.j.f.minutos
        );
        assert_eq!(l.fase, 3);
        assert!(l.oponentes().iter().all(|n| n.pv == 0));
        assert_eq!(p.j.f.dinheiro, saldo + 3000);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        p.esperar_canion();
        for i in 16..=18 {
            pagina(p, NovaFortaleza, i);
            assert!(!p.j.f.campanha.flag(150) && !p.j.f.campanha.flag(224));
            if i == 18 {
                foto_de_cena(p, "whamon-perseguicao");
            }
            avancar(p);
        }
        assert!(p.j.f.campanha.flag(150) && !p.j.f.campanha.flag(224));
        assert_eq!(p.j.f.campanha.prosperidade(), 38);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (127, 10, 5));
    assert!(p.j.f.campanha.flag(175) && p.j.f.campanha.flag(235));
    for f in [150, 224, 352, 672] {
        assert!(!p.j.f.campanha.flag(f), "flag inicial {f}");
    }
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (24, 38)
    );
    let saldo = p.j.f.dinheiro;
    praia(p);
    cuidar(p);
    while p.j.f.max - p.j.f.pv >= 410 && bolsa::quantidade(&p.j.f, 0) > 0 {
        usar_no_campo(p, 0);
    }
    while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 && bolsa::quantidade(&p.j.f, 4) > 0 {
        usar_no_campo(p, 4);
    }
    let ovo = bolsa::quantidade(&p.j.f, 110);
    caverna(p);
    lutar(p);
    embarcar(p, 142, 0);
    for i in 0..=21 {
        pagina(p, Resgate, i);
        assert_eq!(p.j.f.campanha.submarino(), i <= 9);
        assert!(!p.j.f.campanha.flag(224));
        assert_eq!(p.j.f.campanha.prosperidade(), 38);
        match i {
            4 => foto_de_cena(p, "whamon-resgate"),
            11 => foto_de_cena(p, "whamon-caverna"),
            16 => foto_de_cena(p, "whamon-convite"),
            21 => foto_de_cena(p, "whamon-anuncio"),
            _ => {}
        }
        avancar(p);
    }
    assert!(p.j.f.campanha.flag(224) && p.j.f.campanha.recrutou(24));
    assert!(!p.j.f.campanha.recrutou(34));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (25, 40)
    );
    assert!(!p.j.f.campanha.flag(672));
    assert_eq!(bolsa::quantidade(&p.j.f, 110), ovo);
    embarcar(p, 135, 0);
    assert_eq!(p.cena.p, p.ilha.area(135).unwrap().spawn(0).unwrap());
    assert!(p.j.f.campanha.travessia().is_none());
    assert_eq!(p.j.f.dinheiro, saldo + 3000);
    assert_eq!(p.j.f.dia, 10);
    cuidar(p);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

// Duas visitas independentes com as mesmas coordenadas. A ficha de teste
// muda apenas o recrutamento, para comparar a escultura no mesmo ângulo.
#[test]
fn kokatorimon_escultura_antes_e_depois() {
    let mut p = Percurso::iniciar();
    let mut antes = Vec::new();
    let pos = (229., 493.);
    for recrutado in [false, true] {
        let a = p.ilha.area(204).unwrap();
        let flags = if recrutado { vec![203, 250] } else { vec![203] };
        p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":flags})).unwrap();
        p.j.f.minutos = 540.;
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
        p.campo(0, DT);
        assert_eq!(p.cena.p, pos);
        assert_eq!(p.j.f.campanha.estatua_kokatorimon(), recrutado);
        assert!(!p.j.pc.salva());
        if !recrutado {
            antes = p.t.px.clone();
            p.foto("kokatorimon-vila-antes");
        } else {
            let mudanca = antes.iter().zip(&p.t.px).filter(|(a, b)| a != b).count();
            assert!(
                mudanca > 1000 && mudanca < 200000,
                "{mudanca} pixels diferentes"
            );
            println!("Kokatorimon na vila, {mudanca} pixels diferentes na mesma câmera");
            p.foto("kokatorimon-vila-depois");
        }
    }
}

// A visita inicial do escultor pode ocorrer em qualquer hora. Reabrir o mapa
// para comparar a luz sem alterar o relógio dentro da cena ou o cartão do jogador.
#[test]
fn escultura_vila_mesmo_enquadramento_em_tres_horarios() {
    let mut p = Percurso::iniciar();
    let video = std::env::var_os("DW_VIDEO_ESTATUA").is_some()
        && std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
    let mut amostras: Vec<Vec<u32>> = Vec::new();
    let pos = (229., 493.);
    for (hora, turno) in [(9, "manha"), (17, "tarde"), (21, "noite")] {
        let a = p.ilha.area(204).unwrap();
        p.j.f.campanha = serde_json::from_value(serde_json::json!({"flags":[203,250]})).unwrap();
        p.j.f.minutos = hora as f32 * 60.;
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
        p.campo(0, DT);
        assert_eq!(p.cena.p, pos);
        assert!(p.j.f.campanha.estatua_kokatorimon());
        assert!(!p.j.pc.salva());
        let recorte: Vec<_> = (135..286)
            .flat_map(|linha| {
                p.t.px[linha * 1280 + 380..linha * 1280 + 450]
                    .iter()
                    .copied()
            })
            .collect();
        for anterior in &amostras {
            let mudancas = recorte.iter().zip(anterior).filter(|(a, b)| a != b).count();
            assert!(mudancas > 1000, "{turno} mudou apenas {mudancas} pixels");
        }
        amostras.push(recorte);
        p.foto(&format!("escultura-{turno}"));
        if video {
            for q in 0..72 {
                let b = if q < 30 {
                    CIMA
                } else if q < 60 {
                    BAIXO
                } else {
                    0
                };
                p.campo(b, DT);
                assert_eq!(p.cena.id, 204);
                assert_eq!(p.j.modo, Modo::Atlas);
                assert!(!p.j.f.campanha.bloqueio_estatua_kokatorimon(
                    p.ilha.area(204).unwrap().grade(p.cena.p.0, p.cena.p.1)
                ));
                p.foto(&format!("video-escultura-{turno}-{q:04}"));
            }
        }
    }
    assert_eq!(amostras.len(), 3);
}

// Continuar da entrega da pedra a Leomon. O aviso da saída 51 de
// MIST02 mostra se a névoa levou à clareira ou à trilha da Terra Gelada.
fn recrutar_kokatorimon(p: &mut Percurso) {
    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert!(!p.j.f.banheiro());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn esperar(p: &mut Percurso) {
        let fotos = std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
        let gravar = fotos && std::env::var_os("DW_VIDEO_KOKATORIMON").is_some();
        for quadro in 0..1800 {
            if p.j.modo != Modo::Conversa {
                return;
            }
            let Some(m) = p.j.pc.cena_kokatorimon else {
                return;
            };
            if fotos {
                let i = p.j.f.campanha.fala_kokatorimon().unwrap();
                let inicio = if m.entrada { "e" } else { "s" };
                if i == 10 && !m.entrada && m.q <= 14. && m.q + DT * 20. > 14. {
                    foto_de_cena(p, "kokatorimon-partida");
                }
                if gravar && matches!(i, 1 | 2 | 5 | 9 | 10 | 12) {
                    foto_de_cena(p, &format!("video-kokatorimon-{i}-{inicio}-{quadro:04}"));
                }
            }
            p.atualizar(0, DT);
        }
        panic!(
            "Movimento de Kokatorimon em {:?}",
            p.j.f.campanha.fala_kokatorimon()
        );
    }

    fn pagina(p: &mut Percurso, i: u8) {
        let minuto = p.j.f.minutos;
        esperar(p);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.f.campanha.fala_kokatorimon(), Some(i), "{}", p.j.fala);
        assert!(!p.j.f.campanha.flag(250));
        assert_eq!(p.j.f.campanha.prosperidade(), 53);
        assert_eq!(p.j.f.campanha.pe_kokatorimon().is_some(), i <= 10);
        match i {
            0 => foto_de_cena(p, "kokatorimon-desafio"),
            1 => foto_de_cena(p, "kokatorimon-manha"),
            5 => foto_de_cena(p, "kokatorimon-convite"),
            8 => foto_de_cena(p, "kokatorimon-minhoca"),
            11 => foto_de_cena(p, "kokatorimon-anuncio"),
            12 => foto_de_cena(p, "kokatorimon-duvida"),
            _ => {}
        }
        p.atualizar(OK, DT);
        esperar(p);
        assert_eq!(p.j.f.minutos, minuto);
    }

    fn travessia(p: &mut Percurso) {
        let mut visitas = 0;
        loop {
            visitas += 1;
            assert!(visitas <= 24, "a placa nunca indicou MIST03");
            assert_eq!(p.cena.id, 116);
            p.andar(&[(BAIXO, 112.), (DIR, 664.), (CIMA, 8.)]);
            let a = p.ilha.area(116).unwrap();
            assert_eq!(a.saida(p.cena.p.0, p.cena.p.1).unwrap().gatilho, 51);
            let destino = p.j.f.campanha.porta_nevoa(116, 51).unwrap();
            if destino == (117, 0) {
                break;
            }
            assert_eq!(destino, (121, 0));
            // A placa da trilha indica que é preciso voltar ao bosque
            // para procurar a clareira em outra visita, sem mudar a sorte.
            p.andar(&[(BAIXO, 8.), (ESQ, 664.), (CIMA, 112.), (ESQ, 60.)]);
            p.cruzar(110, 115);
            p.andar(&[(DIR, 138.)]);
            p.cruzar(111, 116);
            cuidar(p);
        }
        cuidar(p);
        assert!(!p.j.f.sono() && p.j.f.dia == 11);
        p.foto("kokatorimon-placa");

        // Dormir antes da transição. Entrar à tarde e apenas cruzar 52
        // depois de acordar não carrega o ator 5 no MAPHEAD de MIST03.
        for _ in 0..100 {
            if p.j.f.sono() {
                break;
            }
            p.campo(0, 6.);
            cuidar(p);
        }
        assert!(p.j.f.sono() && !p.j.f.banheiro());
        p.dormir_sem_cartao();
        cuidar(p);
        assert_eq!((p.cena.id, p.j.f.dia), (116, 12));
        assert!((240.0..241.0).contains(&p.j.f.minutos));
        assert_eq!(p.j.f.campanha.porta_nevoa(116, 51), Some((117, 0)));
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, 117);
        assert_eq!(p.ilha.area(117).unwrap().spawn(0), Some(p.cena.p));
        assert!(p.j.f.campanha.flag(174));
        assert!(!p.j.f.campanha.flag(250));
        println!(
            "MIST03 após {visitas} visitas à árvore dos sinos. Dia {}, minuto {:.2}",
            p.j.f.dia, p.j.f.minutos
        );
    }

    let c = &p.j.f.campanha;
    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (78, 11, 5));
    assert!(c.recrutou(48) && !c.recrutou(50));
    assert_eq!((c.cidade().len(), c.prosperidade()), (31, 53));
    let saldo = p.j.f.dinheiro;
    let (x, y) = p.cena.p;
    p.andar(&[(ESQ, x - 302.), (BAIXO, 593. - y), (DIR, 425.)]);
    p.cruzar(110, 76);
    p.andar(&[(CIMA, 18.), (DIR, 186.), (CIMA, 126.)]);
    p.cruzar(112, 77);
    p.andar(&[(ESQ, 104.), (CIMA, 384.), (DIR, 32.), (CIMA, 200.)]);
    p.cruzar(113, 138);
    cuidar(p);
    p.andar(&[(CIMA, 280.), (ESQ, 368.), (CIMA, 288.), (ESQ, 96.)]);
    p.cruzar(111, 139);
    p.andar(&[
        (CIMA, 88.),
        (ESQ, 312.),
        (CIMA, 392.),
        (DIR, 8.),
        (CIMA, 24.),
        (DIR, 296.),
        (CIMA, 192.),
    ]);
    p.cruzar(112, 115);
    cuidar(p);
    p.andar(&[
        (DIR, 16.),
        (CIMA, 488.),
        (CIMA, 48.),
        (DIR, 56.),
        (DIR, 240.),
        (CIMA, 56.),
    ]);
    p.cruzar(111, 116);
    travessia(p);
    p.andar(&[(CIMA, 108.), (DIR, 199.), (CIMA, 48.)]);
    assert_eq!(p.ilha.area(117).unwrap().celula(p.cena.p.0, p.cena.p.1), 52);
    p.foto("kokatorimon-clareira");
    p.andar(&[(CIMA, 39.)]);
    // Esperar o retorno da ronda a partir do lado sul, sem atravessar
    // o raio do oponente. X só interage ao alcance normal do campo.
    for _ in 0..180 {
        if p.j.modo == Modo::Conversa {
            break;
        }
        let (u, v) = p.j.f.campanha.pe_kokatorimon().expect("ronda em MIST03");
        let (x, y) = p.cena.p;
        let d = (x - u).hypot((y - v) / 0.8);
        let tecla = if d < 62. { OK } else { 0 };
        p.campo(tecla, 0.1);
    }
    assert!((240.0..420.0).contains(&p.j.f.minutos));
    assert_eq!(p.j.f.dinheiro, saldo);
    pagina(p, 0);
    p.campo(0, DT);
    let l = p.j.luta.as_ref().expect("duelo de Kokatorimon");
    assert_eq!(
        (l.ativo().id, l.ativo().max, l.oponentes().len()),
        (168, 4200, 1)
    );
    p.foto("kokatorimon-duelo");
    combate_com_curas(p);
    let l = p.j.luta.as_ref().unwrap();
    println!(
        "Kokatorimon, fase {}, rival {} PV, Greymon {} PV {} PM, {} curas e {} discos, dia {} min {:.2}",
        l.fase, l.ativo().pv, p.j.f.pv, p.j.f.pm,
        bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4),
        p.j.f.dia, p.j.f.minutos
    );
    assert_eq!((l.fase, l.ativo().pv), (3, 0));
    assert_eq!(p.j.f.dinheiro, saldo + 2800);
    assert!(p.j.f.sabe(11), "Greymon deixou a clareira sem Megalo Spark");
    println!("Megalo Spark aprendido na rota até Kokatorimon, dia {}", p.j.f.dia);
    assert!(!p.j.f.campanha.recrutou(50));
    p.atualizar(OK, DT);
    assert!(p.j.luta.is_none());
    p.campo(0, DT);
    for i in 1..=12 {
        pagina(p, i);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    p.campo(0, DT);
    let c = &p.j.f.campanha;
    assert!(c.flag(250) && c.recrutou(50));
    assert_eq!(c.fala_kokatorimon(), None);
    assert_eq!((c.cidade().len(), c.prosperidade()), (32, 55));
    println!(
        "Kokatorimon recrutado no dia {}, {} moradores, {} de prosperidade, {} Bits",
        p.j.f.dia,
        c.cidade().len(),
        c.prosperidade(),
        p.j.f.dinheiro
    );
    cuidar(p);
    assert_eq!(p.j.f.dia, 12);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

// Depois da vitória, as duas saídas de MIST03 ainda obedecem à
// névoa. Seguir para leste e atravessar o lago em direção a Mojyamon.
fn visitar_escultor(p: &mut Percurso) {
    use campanha::EventoGelo::*;

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    assert_eq!((p.cena.id, p.j.f.dia), (117, 12));
    assert!(p.j.f.campanha.recrutou(50) && !p.j.f.campanha.flag(84));
    let saldo = p.j.f.dinheiro;
    let mut portas = 0;
    while p.cena.id != 121 {
        assert!(portas < 24);
        let origem = p.cena.id;
        let gatilho = match origem {
            117 => {
                // Na primeira passagem a posição é a do confronto. Nas
                // demais a dupla terá desembarcado na entrada oeste.
                let (x, y) = p.cena.p;
                p.andar(&[
                    (BAIXO, 517. - y),
                    (DIR, 636. - x),
                    (CIMA, 144.),
                    (DIR, 112.),
                ]);
                53
            }
            116 => {
                p.andar(&[(BAIXO, 112.), (DIR, 664.), (CIMA, 8.)]);
                51
            }
            _ => unreachable!(),
        };
        let a = p.ilha.area(origem).unwrap();
        assert_eq!(a.saida(p.cena.p.0, p.cena.p.1).unwrap().gatilho, gatilho);
        p.campo(OK, DT);
        p.campo(0, 0.26);
        assert!(matches!(
            (origem, p.cena.id),
            (116, 117 | 121) | (117, 116 | 121)
        ));
        assert_eq!(p.ilha.area(p.cena.id).unwrap().spawn(0), Some(p.cena.p));
        p.campo(0, 0.26);
        portas += 1;
        cuidar(p);
    }
    p.andar(&[(DIR, 104.), (CIMA, 440.), (DIR, 328.), (CIMA, 24.)]);
    p.cruzar(112, 95);
    p.andar(&[
        (DIR, 64.),
        (BAIXO, 112.),
        (DIR, 536.),
        (CIMA, 200.),
        (DIR, 80.),
        (CIMA, 80.),
        (DIR, 120.),
        (CIMA, 48.),
    ]);
    p.cruzar(110, 94);
    p.andar(&[(CIMA, 272.), (DIR, 440.), (CIMA, 56.)]);
    p.cruzar(110, 93);
    cuidar(p);
    p.andar(&[(ESQ, 24.), (BAIXO, 144.), (DIR, 360.)]);
    // FRZL12 desloca os pés na chegada para separar o SnowAgumon.
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    atravessar_lago_gelado(p);
    cuidar(p);
    p.andar(&[
        (BAIXO, 82.),
        (DIR, 313.),
        (BAIXO, 150.),
        (DIR, 69.),
        (BAIXO, 105.),
    ]);
    let carne = bolsa::quantidade(&p.j.f, 39);
    let piloto = bolsa::quantidade(&p.j.f, 22);
    assert!(carne > 0 && bolsa::cabe_uma(&p.j.f, 22));
    p.campo(OK, DT);
    assert_eq!(p.j.pc.inverno, Saudacao { posto: 1 });
    p.atualizar(OK, DT);
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Trocas { posto: 1, linha: 0 });
    p.atualizar(OK, DT);
    foto_conversa(p, "kokatorimon-piloto");
    p.atualizar(OK, DT);
    assert_eq!(p.j.pc.inverno, Recibo { posto: 1 });
    assert_eq!(bolsa::quantidade(&p.j.f, 39), carne - 1);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), piloto + 1);
    p.atualizar(OK, DT);
    usar_no_campo(p, 22);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), piloto);
    assert_eq!(p.cena.id, 204);
    cuidar(p);
    let c = &p.j.f.campanha;
    assert!(c.estatua_kokatorimon() && !c.flag(84));
    assert!(c.bloqueio_estatua_kokatorimon(Some((34., 70.))));
    assert!(!c.bloqueio_estatua_kokatorimon(Some((38., 75.))));
    p.andar(&[(CIMA, 118.), (ESQ, 230.)]);
    p.foto("kokatorimon-estatua");
    p.campo(OK, DT);
    assert!(p.j.f.campanha.flag(84));
    assert_eq!(p.j.autor, "Kokatorimon");
    assert!(p.j.fala.contains("chegou bem na hora"));
    foto_de_cena(p, "kokatorimon-escultor");
    p.falas(5);
    p.campo(OK, DT);
    assert!(p.j.fala.contains("imagem"));
    foto_de_cena(p, "kokatorimon-inspiracao");
    p.falas(1);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(p.j.f.campanha.cidade().len(), 32);
    assert_eq!(p.j.f.campanha.prosperidade(), 55);
    assert_eq!(p.j.f.criacao.erros, 0);
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

// Da estátua de Kokatorimon até a árvore da Floresta Nativa e a banca
// da ponte. Os dois regressos por item passam pelo menu e por TWNA/0.
fn cuidar_etemon(p: &mut Percurso) {
    alimentar_greymon(p);
    if p.j.f.banheiro() {
        usar_no_campo(p, 32);
    }
    assert!(!p.j.f.sono() && !p.j.f.banheiro());
    assert_eq!(p.j.f.criacao.erros, 0);
}

fn abrir_balcao_etemon(p: &mut Percurso) {
    assert_eq!(p.cena.id, 204);
    p.andar(&[(ESQ, 12.)]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 216);
    p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
    p.campo(OK, DT);
    if p.j.modo == Modo::Conversa {
        p.falas(1);
        p.campo(OK, DT);
    }
    assert_eq!(p.j.modo, Modo::Loja);
}

fn comprar_etemon(p: &mut Percurso, compras: &[(u8, i32, i32)]) {
    assert_eq!(p.j.modo, Modo::Loja);
    for &(id, meta, preco) in compras {
        let antes = bolsa::quantidade(&p.j.f, id);
        let n = (meta - antes).max(0);
        if n == 0 {
            continue;
        }
        let saldo = p.j.f.dinheiro;
        assert!(
            saldo >= n * preco && bolsa::cabe_uma(&p.j.f, id),
            "item {id} × {n}, saldo {saldo}, mochila {:?}",
            p.j.f.ordem_itens
        );
        let linha = bolsa::lista(&p.j).iter().position(|&v| v == id).unwrap();
        let seta = if p.j.escolha <= linha { BAIXO } else { CIMA };
        for _ in 0..p.j.escolha.abs_diff(linha) {
            p.atualizar(seta, DT);
        }
        assert_eq!(p.j.escolha, linha);
        for _ in 0..n {
            p.atualizar(OK, DT);
        }
        assert_eq!(bolsa::quantidade(&p.j.f, id), meta);
        assert_eq!(p.j.f.dinheiro, saldo - n * preco);
    }
}

fn sair_balcao_etemon(p: &mut Percurso) {
    p.atualizar(VOLTAR, DT);
    p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 180);
    let (x, y) = p.cena.p;
    p.andar(&[(ESQ, x - 18.), (BAIXO, 252. - y), (DIR, 328.), (CIMA, 76.)]);
}

fn ponte_etemon(p: &mut Percurso) {
    p.andar(&[(DIR, 154.), (BAIXO, 88.), (DIR, 248.), (CIMA, 32.)]);
    p.cruzar(53, 9);
}

fn esperar_etemon(p: &mut Percurso) {
    let fotos = std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
    let gravar = fotos && std::env::var_os("DW_VIDEO_ETEMON").is_some();
    for quadro in 0..1800 {
        if p.j.modo != Modo::Conversa {
            return;
        }
        let Some(m) = p.j.pc.cena_etemon else {
            return;
        };
        if fotos {
            if let Some((campanha::CenaEtemon::Arvore, i)) = p.j.f.campanha.fala_etemon() {
                let fase = if m.entrada { "e" } else { "s" };
                let cruzou = |v: f32| m.q <= v && m.q + DT * 20. > v;
                match (i, m.entrada) {
                    (1, false) if cruzou(9.) => foto_de_cena(p, "etemon-salto"),
                    (1, false) if cruzou(m.fim - 29.) => foto_de_cena(p, "etemon-impacto"),
                    (5, false) if cruzou(17.) => foto_de_cena(p, "etemon-saida"),
                    _ => {}
                }
                if gravar {
                    foto_de_cena(p, &format!("video-etemon-{i}-{fase}-{quadro:04}"));
                }
            }
        }
        p.atualizar(0, DT);
    }
    panic!("Espera de Etemon em {:?}", p.j.f.campanha.fala_etemon());
}

fn pagina_etemon(p: &mut Percurso, cena: campanha::CenaEtemon, i: u8, b: u32, foto: Option<&str>) {
    let minuto = p.j.f.minutos;
    esperar_etemon(p);
    assert_eq!(p.j.modo, Modo::Conversa);
    assert_eq!(
        p.j.f.campanha.fala_etemon(),
        Some((cena, i)),
        "{}",
        p.j.fala
    );
    if let Some(nome) = foto {
        foto_de_cena(p, nome);
    }
    p.atualizar(b, DT);
    esperar_etemon(p);
    assert_eq!(p.j.f.minutos, minuto);
}

// A chegada a MIHA06 depende de duas leituras do jornal de Shellmon.
// O trajeto preserva o saldo e a Banana Dourada, se já tiver sido comprada.
fn recrutar_vademon(p: &mut Percurso) {
    use crate::paisagem::{CIRCULO_2, CIRCULO_3};
    use campanha::EventoBosque::Jornal;

    fn jornal(p: &mut Percurso, numero: usize) {
        assert_eq!(p.cena.id, 180);
        p.andar(&[(DIR, 164.), (BAIXO, 148.), (DIR, 80.)]);
        assert_eq!(p.ilha.area(180).unwrap().celula(p.cena.p.0, p.cena.p.1), 82);
        let saldo = p.j.f.dinheiro;
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Conversa);
        let minuto = p.j.f.minutos;
        p.atualizar(0, 0.30);
        if numero == 2 {
            assert!(matches!(p.j.pc.bosque, Jornal(5)));
            for edicao in [4, 3, 2] {
                p.atualizar(ESQ, DT);
                assert!(matches!(p.j.pc.bosque, Jornal(n) if n == edicao));
            }
            assert!(!p.j.f.campanha.flag(152));
            foto_de_cena(p, "vademon-jornal-2");
            p.atualizar(OK, DT);
            assert!(matches!(
                p.j.pc.bosque,
                campanha::EventoBosque::JornalEscolha(2)
            ));
            assert!(p.j.f.campanha.flag(152));
        } else {
            assert_eq!(numero, 8);
            assert!(matches!(p.j.pc.bosque, Jornal(8)));
            assert!(p.j.f.campanha.flag(153));
            foto_de_cena(p, "vademon-jornal-8");
        }
        p.atualizar(COMPARAR, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.dinheiro, saldo);
        assert_eq!(p.j.f.minutos, minuto);
        p.andar(&[(ESQ, 80.), (CIMA, 148.), (ESQ, 164.)]);
    }

    fn esperar(p: &mut Percurso) {
        for _ in 0..1200 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_vademon.is_none() {
                return;
            }
            p.atualizar(0, DT);
        }
        panic!(
            "Movimento de Vademon na fala {:?}",
            p.j.f.campanha.fala_vademon()
        );
    }

    fn circulos(p: &mut Percurso, visita: u8) {
        assert_eq!(p.cena.id, 234);
        let (inicio, fim, variante) = match visita {
            1 => (0, 1, None),
            2 => (2, 2, Some(CIRCULO_2)),
            3 => (3, 21, Some(CIRCULO_3)),
            _ => unreachable!(),
        };
        assert_eq!(p.j.f.campanha.circulos(), variante);
        if let Some(indice) = variante {
            assert!(p.mundo.obter(indice).is_some());
        }
        // 52 não tem o texto da primeira visita. Na segunda, chegar
        // pela direita sem pisar em 51 nem apertar o botão de ação.
        let celula = if visita == 2 {
            p.andar(&[(CIMA, 320.), (DIR, 96.), (CIMA, 70.)]);
            52
        } else {
            p.andar(&[(CIMA, 390.)]);
            51
        };
        assert_eq!(
            p.ilha.area(234).unwrap().celula(p.cena.p.0, p.cena.p.1),
            celula
        );
        if p.j.modo == Modo::Atlas {
            p.campo(0, DT);
        }
        let minuto = p.j.f.minutos;
        for i in inicio..=fim {
            esperar(p);
            assert_eq!(p.j.modo, Modo::Conversa, "fala {i} de MIHA06");
            let c = &p.j.f.campanha;
            assert_eq!(c.fala_vademon(), Some(i), "{}", p.j.fala);
            assert_eq!(c.flag(118), visita > 1);
            assert_eq!(c.flag(154), visita > 2);
            assert!(!c.flag(228));
            assert_eq!(c.prosperidade(), 58);
            match i {
                0 => foto_de_cena(p, "vademon-desenhos"),
                2 => foto_de_cena(p, "vademon-circulos"),
                3 => foto_de_cena(p, "vademon-clareira"),
                7 => foto_de_cena(p, "vademon-visitante"),
                13 => foto_de_cena(p, "vademon-apelo"),
                18 => foto_de_cena(p, "vademon-resposta"),
                19 => foto_de_cena(p, "vademon-anuncio"),
                21 => foto_de_cena(p, "vademon-despedida"),
                _ => {}
            }
            p.atualizar(OK, DT);
        }
        esperar(p);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.minutos, minuto);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        let (x, y) = match visita {
            1 => (196.299, 329.922),
            2 => (381.979, 337.229),
            _ => (189.063, 317.839),
        };
        assert!(
            (p.cena.p.0 - x).hypot(p.cena.p.1 - y) < 0.25,
            "retomada {:?}",
            p.cena.p
        );
        let c = &p.j.f.campanha;
        assert_eq!(c.fala_vademon(), None);
        assert!(c.flag(118));
        assert_eq!(c.flag(152), visita >= 2);
        assert_eq!(c.flag(154), visita >= 2);
        assert_eq!(c.flag(153), visita == 3);
        assert_eq!(c.flag(228), visita == 3);
        assert_eq!(c.recrutou(28), visita == 3);
        assert_eq!(c.prosperidade(), if visita == 3 { 61 } else { 58 });
    }

    assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (204, 5, 12));
    let c = &p.j.f.campanha;
    assert_eq!((c.cidade().len(), c.prosperidade()), (33, 58));
    assert!(c.recrutou(35) && c.recrutou(42));
    assert!([118, 152, 153, 154, 228].into_iter().all(|f| !c.flag(f)));
    let pilotos = bolsa::quantidade(&p.j.f, 22);
    let saldo = p.j.f.dinheiro;
    let reserva = [0, 4, 109].map(|id| bolsa::quantidade(&p.j.f, id));
    assert!(pilotos >= 3);
    for visita in 1..=3 {
        // Ambas as voltas usam o item comprado antes da luta com Etemon.
        if visita != 1 {
            usar_no_campo(p, 22);
        }
        assert_eq!(p.cena.id, 204);
        cuidar_etemon(p);
        p.andar(&[(ESQ, 12.)]);
        p.cruzar(51, 180);
        p.andar(&[(BAIXO, 108.)]);
        match visita {
            2 => jornal(p, 2),
            3 => jornal(p, 8),
            _ => {}
        }
        p.andar(&[(ESQ, 64.), (BAIXO, 84.), (ESQ, 328.), (CIMA, 16.)]);
        p.cruzar(51, 109);
        cuidar_etemon(p);
        subir_panorama(p);
        cuidar_etemon(p);
        p.andar(&[(CIMA, 234.), (DIR, 498.), (CIMA, 18.), (DIR, 42.)]);
        p.cruzar(111, 234);
        circulos(p, visita);
        cuidar_etemon(p);
        assert_eq!(p.j.f.dinheiro, saldo);
    }
    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (234, 12, 5));
    assert_eq!([0, 4, 109].map(|id| bolsa::quantidade(&p.j.f, id)), reserva);
    assert_eq!(bolsa::quantidade(&p.j.f, 22), pilotos - 2);
    assert_eq!(p.j.f.campanha.cidade().len(), 34);
    assert!(!p.j.pc.salva());
    println!(
        "Vademon, 34 moradores, 61 de prosperidade, {} Bits, {} Pilotos, dia {} min {:.2}",
        saldo,
        pilotos - 2,
        p.j.f.dia,
        p.j.f.minutos
    );
    situacao_do_treino(p);
}

fn recrutar_etemon(p: &mut Percurso) {
    use campanha::CenaEtemon::{Arvore, Inscricao, Vendedor};
    assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (204, 5, 12));
    assert!(p.j.f.campanha.flag(84) && p.j.f.campanha.flag(258));
    assert_eq!(p.j.f.campanha.prosperidade(), 55);
    assert!(!p.j.f.campanha.flag(242));

    // Regressar pelo caminho da estátua e usar a loja antes do duelo.
    p.andar(&[(DIR, 230.), (BAIXO, 118.)]);
    abrir_balcao_etemon(p);
    comprar_etemon(
        p,
        &[
            (0, 48, 100),
            (4, 8, 300),
            (22, 5, 300),
            (32, 2, 300),
            (38, 8, 50),
        ],
    );
    sair_balcao_etemon(p);
    cuidar_etemon(p);
    ponte_etemon(p);
    p.andar(&[(BAIXO, 78.), (DIR, 102.), (BAIXO, 528.)]);
    p.cruzar(111, 1);
    p.andar(&[
        (BAIXO, 36.),
        (DIR, 18.),
        (BAIXO, 240.),
        (ESQ, 450.),
        (BAIXO, 144.),
        (ESQ, 30.),
    ]);
    p.cruzar(111, 3);
    cuidar_etemon(p);
    if p.j.f.pv < p.j.f.max {
        usar_no_campo(p, 0);
    }
    while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
        usar_no_campo(p, 4);
    }

    // Contornar pela direita a zona 51 para ler a inscrição 81
    // antes de caminhar pela frente do tronco.
    p.andar(&[(BAIXO, 80.), (DIR, 344.), (CIMA, 64.), (ESQ, 28.)]);
    assert_eq!(p.ilha.area(3).unwrap().celula(p.cena.p.0, p.cena.p.1), 81);
    let hp = p.j.f.pv;
    p.campo(OK, DT);
    for i in 0..=2 {
        pagina_etemon(p, Inscricao, i, OK, (i == 2).then_some("etemon-inscricao"));
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.pv, hp);
    p.andar(&[(BAIXO, 45.)]);
    assert_eq!(p.ilha.area(3).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    pagina_etemon(p, Arvore, 0, OK, Some("etemon-arvore"));
    pagina_etemon(p, Arvore, 1, OK, Some("etemon-emboscada"));
    assert_eq!(p.j.f.pv, (hp - p.j.f.max * 30 / 100).max(1));
    let saldo = p.j.f.dinheiro;
    p.campo(0, DT);
    let l = p.j.luta.as_ref().expect("emboscada de Etemon");
    assert_eq!(
        (l.ativo().id, l.ativo().max, l.oponentes().len()),
        (162, 5600, 1)
    );
    p.foto("etemon-duelo");
    combate_com_curas(p);
    let l = p.j.luta.as_ref().unwrap();
    println!(
        "Etemon, fase {}, rival {} PV, Greymon {} PV {} PM, {} curas, {} discos, dia {} min {:.2}",
        l.fase,
        l.ativo().pv,
        p.j.f.pv,
        p.j.f.pm,
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4),
        p.j.f.dia,
        p.j.f.minutos
    );
    assert_eq!((l.fase, l.ativo().pv), (3, 0));
    assert_eq!(p.j.f.dinheiro, saldo + 7777);
    assert!(!p.j.f.campanha.flag(242));
    assert!(p.j.f.no_chao.iter().any(|q| q.area == 3 && q.item == 25));
    p.atualizar(OK, DT);
    assert!(p.j.luta.is_none());
    p.campo(0, DT);
    for i in 2..=6 {
        assert_eq!(p.j.f.campanha.prosperidade(), 55);
        assert!(!p.j.f.campanha.flag(242));
        let foto = match i {
            2 => Some("etemon-derrota"),
            5 => Some("etemon-partida"),
            6 => Some("etemon-anuncio"),
            _ => None,
        };
        pagina_etemon(p, Arvore, i, OK, foto);
    }
    p.campo(0, DT);
    assert!(p.j.f.campanha.recrutou(42) && p.j.f.campanha.flag(242));
    assert_eq!(p.j.f.campanha.prosperidade(), 58);
    assert_eq!(p.j.f.campanha.cidade().len(), 33);
    assert_eq!(p.j.f.campanha.fala_etemon(), None);
    // A aterrissagem do #29 deixa o chip um pouco a oeste da faixa 51.
    p.andar(&[(ESQ, 16.)]);
    let chip = bolsa::quantidade(&p.j.f, 25);
    p.campo(OK, DT);
    assert_eq!(bolsa::quantidade(&p.j.f, 25), chip + 1);
    p.foto("etemon-chip");
    usar_no_campo(p, 22);

    // Repor o gasto real antes de falar com o vendedor. Com menos de
    // 50 mil Bits a conversa acaba na quarta fala, sem menu de compra.
    abrir_balcao_etemon(p);
    comprar_etemon(p, &[(0, 40, 100), (4, 8, 300), (32, 2, 300), (38, 12, 50)]);
    sair_balcao_etemon(p);
    cuidar_etemon(p);
    ponte_etemon(p);
    let saldo = p.j.f.dinheiro;
    assert!(saldo < 50_000);
    p.andar(&[(DIR, 94.)]);
    p.campo(OK, DT);
    for i in 0..4 {
        pagina_etemon(p, Vendedor, i, OK, (i == 3).then_some("etemon-ponte"));
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(bolsa::quantidade(&p.j.f, 109), 0);
    usar_no_campo(p, 22);
    cuidar_etemon(p);
    assert!(bolsa::quantidade(&p.j.f, 22) >= 3);
    assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (204, 5, 12));
    assert_eq!(p.j.f.campanha.prosperidade(), 58);
    assert!(!p.j.pc.salva());
    println!(
        "Após Etemon, {saldo} Bits, {} curas, {} discos e {} Pilotos.",
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4),
        bolsa::quantidade(&p.j.f, 22)
    );
    situacao_do_treino(p);
}

// Complemento opcional do mesmo percurso. Vender só as pilhas obtidas nas
// trocas desta etapa. A mercadoria de Etemon fica guardada para uso futuro.
fn comprar_banana_dourada(p: &mut Percurso) {
    use campanha::CenaEtemon::Vendedor;
    use campanha::EventoGelo::{Confirmar, Recibo, Saudacao};

    fn viajar_ao_gelo(p: &mut Percurso) {
        let saldo = p.j.f.dinheiro;
        sair_balcao_etemon(p);
        // Ao norte de Betamon, evitar a posição noturna de Elecmon.
        p.andar(&[(DIR, 64.), (CIMA, 153.)]);
        p.cruzar(52, 204);
        p.expresso_da_vila_ao_gelo(saldo);
        p.andar(&[(BAIXO, 66.), (DIR, 336.)]);
        // Em FRZL12 o primeiro SnowAgumon pode afastar o jogador da entrada.
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        atravessar_lago_gelado(p);
        cuidar_etemon(p);
        p.andar(&[(ESQ, 144.), (BAIXO, 308.), (DIR, 232.)]);
    }

    fn troca(p: &mut Percurso, n: i32) {
        let antes = bolsa::quantidade(&p.j.f, 1);
        let discos = bolsa::quantidade(&p.j.f, 20);
        let saldo = p.j.f.dinheiro;
        for i in 1..=n {
            assert!(bolsa::cabe_uma(&p.j.f, 20));
            p.campo(OK, DT);
            assert_eq!(p.j.pc.inverno, Saudacao { posto: 2 });
            for b in [OK, OK, BAIXO, OK] {
                p.atualizar(b, DT);
            }
            assert_eq!(
                p.j.pc.inverno,
                Confirmar {
                    posto: 2,
                    linha: 1,
                    sim: true
                }
            );
            p.atualizar(OK, DT);
            assert_eq!(p.j.pc.inverno, Recibo { posto: 2 });
            assert_eq!(bolsa::quantidade(&p.j.f, 1), antes - i);
            assert_eq!(bolsa::quantidade(&p.j.f, 20), discos + i);
            if i == n {
                foto_conversa(p, "etemon-trocas");
            }
            p.atualizar(OK, DT);
            assert_eq!(p.j.modo, Modo::Atlas);
        }
        assert_eq!(p.j.f.dinheiro, saldo);
        assert!(!p.j.f.campanha.recrutou(52));
        usar_no_campo(p, 22);
        cuidar_etemon(p);
        abrir_balcao_etemon(p);
        p.atualizar(DIR, DT);
        let linha = bolsa::lista(&p.j).iter().position(|&v| v == 20).unwrap();
        for _ in 0..linha {
            p.atualizar(BAIXO, DT);
        }
        for i in 1..=n {
            p.atualizar(OK, DT);
            assert_eq!(bolsa::quantidade(&p.j.f, 20), discos + n - i);
            assert_eq!(p.j.f.dinheiro, saldo + 2000 * i);
        }
        p.atualizar(ESQ, DT);
        assert_eq!(p.j.escolha, 0);
    }

    assert_eq!((p.cena.id, p.j.f.amigo), (204, 5));
    assert!(p.j.f.campanha.flag(242) && p.j.f.campanha.flag(258));
    let inicial = p.j.f.dinheiro;
    let reserva = [0, 4, 22].map(|id| bolsa::quantidade(&p.j.f, id));
    let antes = bolsa::quantidade(&p.j.f, 1);
    let mut viagens = 0;
    let mut vendas = 0;
    abrir_balcao_etemon(p);
    // Garantir pelo menos 8.000 Bits de folga e um Piloto extra para a
    // volta da ponte. Cada ciclo custa 2.000 do voo e 300 do retorno.
    while p.j.f.dinheiro < 58_300 {
        let caixa = p.j.f.dinheiro;
        let financiar = (58_300 - caixa + 2300 + 1499) / 1500;
        let n = financiar.min((caixa - 2300) / 500).min(99 - antes);
        assert!(
            n >= 2 && viagens < 4,
            "saldo {caixa}, lote {n}, viagens {viagens}"
        );
        comprar_etemon(p, &[(1, antes + n, 500), (22, reserva[2] + 1, 300)]);
        viajar_ao_gelo(p);
        troca(p, n);
        viagens += 1;
        vendas += n;
        assert_eq!(p.j.f.dinheiro, caixa + 1500 * n - 2300);
        assert_eq!(bolsa::quantidade(&p.j.f, 1), antes);
        assert_eq!(bolsa::quantidade(&p.j.f, 22), reserva[2]);
        println!(
            "Banana dourada, viagem {viagens}, {n} negócios, saldo {} Bits, dia {} min {:.2}",
            p.j.f.dinheiro, p.j.f.dia, p.j.f.minutos
        );
    }
    comprar_etemon(p, &[(22, reserva[2] + 1, 300)]);
    sair_balcao_etemon(p);
    ponte_etemon(p);
    p.andar(&[(DIR, 94.)]);
    let saldo = p.j.f.dinheiro;
    assert_eq!(saldo, inicial + 1500 * vendas - 2300 * viagens - 300);
    assert!(saldo >= 58_000 && bolsa::cabe_uma(&p.j.f, 109));
    assert_eq!(bolsa::quantidade(&p.j.f, 109), 0);
    for (tecla, resposta) in [(COMPARAR, 11), (OK, 10)] {
        p.campo(OK, DT);
        for i in 0..7 {
            pagina_etemon(p, Vendedor, i, OK, None);
        }
        assert_eq!(p.j.f.dinheiro, saldo);
        assert_eq!(bolsa::quantidade(&p.j.f, 109), 0);
        let foto = (tecla == OK).then_some("etemon-banana");
        pagina_etemon(p, Vendedor, 7, tecla, foto);
        pagina_etemon(p, Vendedor, resposta, OK, None);
        let comprou = i32::from(tecla == OK);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.dinheiro, saldo - 50_000 * comprou);
        assert_eq!(bolsa::quantidade(&p.j.f, 109), comprou);
    }
    usar_no_campo(p, 22);
    cuidar_etemon(p);
    assert_eq!((p.cena.id, p.j.f.amigo, p.j.f.dia), (204, 5, 12));
    assert_eq!([0, 4, 22].map(|id| bolsa::quantidade(&p.j.f, id)), reserva);
    assert_eq!(p.j.f.campanha.cidade().len(), 33);
    assert_eq!(p.j.f.campanha.prosperidade(), 58);
    assert!(p.j.f.dinheiro >= 8000 && !p.j.pc.salva());
    println!(
        "Após a compra da Banana Dourada, {} moradores, {} de prosperidade e {} Bits",
        p.j.f.campanha.cidade().len(),
        p.j.f.campanha.prosperidade(),
        p.j.f.dinheiro
    );
    situacao_do_treino(p);
}

fn pagina_leomon(p: &mut Percurso, cena: campanha::CenaLeomon, i: u8, foto: Option<&str>) {
    fn esperar(p: &mut Percurso) {
        let fotos = std::env::var_os("DW_FOTOS_CAMPANHA").is_some();
        let video = fotos && std::env::var_os("DW_VIDEO_LEOMON").is_some();
        for quadro in 0..1800 {
            if p.j.modo != Modo::Conversa {
                return;
            }
            let Some(m) = p.j.pc.cena_leomon else {
                return;
            };
            if fotos {
                use campanha::CenaLeomon::*;
                let (c, i) = p.j.f.campanha.fala_leomon().unwrap();
                let cruzou = |v: f32| m.q <= v && m.q + DT * 20. > v;
                let nome = match (c, i, m.entrada) {
                    (Resgate, 0, true) if cruzou(39.) => Some("leomon-perseguicao"),
                    (Resgate, 4, false) if cruzou(29.) => Some("leomon-salto"),
                    (Resgate, 4, false) if cruzou(45.) => Some("leomon-impacto"),
                    (Resgate, 9, false) if cruzou(8.) => Some("leomon-saida"),
                    (Monumento, 0, false) if cruzou(70.) => Some("leomon-panorama"),
                    (Pedra, 0, false) if cruzou(m.fim - 13.) => Some("leomon-recolher"),
                    (Convite, 14, false) if cruzou(18.) => Some("leomon-partida"),
                    _ => None,
                };
                if let Some(n) = nome {
                    foto_de_cena(p, n);
                }
                if video
                    && matches!(
                        (c, i),
                        (Resgate, 0 | 3 | 4 | 9) | (Pedra, 0) | (Monumento, 0) | (Convite, 14)
                    )
                {
                    let fase = if m.entrada { "e" } else { "s" };
                    foto_de_cena(p, &format!("video-leomon-{c:?}-{i}-{fase}-{quadro:04}"));
                }
            }
            p.atualizar(0, DT);
        }
        panic!(
            "Cena de Leomon em {} {:?}",
            p.cena.id,
            p.j.f.campanha.fala_leomon()
        );
    }
    let minuto = p.j.f.minutos;
    esperar(p);
    assert_eq!(p.j.modo, Modo::Conversa, "{} {:?}", p.cena.id, p.cena.p);
    assert_eq!(
        p.j.f.campanha.fala_leomon(),
        Some((cena, i)),
        "{}",
        p.j.fala
    );
    assert!(!p.j.f.campanha.flag(248));
    use campanha::CenaLeomon::*;
    match (cena, i) {
        (Resgate, 0) => {
            assert!(p.j.f.campanha.em_resgate());
            assert_eq!(p.j.fala, "O que foi?");
        }
        (Convite, 0) => assert_eq!(p.j.autor, "Leomon"),
        (Convite, 16) => assert_eq!(bolsa::quantidade(&p.j.f, 118), 1),
        (Monumento, 0) => assert!(!p.j.f.campanha.flag(134)),
        (Pedra, _) => {
            assert!(!p.j.f.campanha.flag(135));
            assert_eq!(bolsa::quantidade(&p.j.f, 118), i32::from(i == 5));
        }
        _ => {}
    }
    if let Some(nome) = foto {
        foto_de_cena(p, nome);
    }
    p.atualizar(OK, DT);
    esperar(p);
    assert_eq!(p.j.f.minutos, minuto);
}

fn retomar_leomon(p: &mut Percurso, alvo: (f32, f32)) {
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.campanha.fala_leomon(), None);
    p.campo(0, 0.);
    let (x, y) = p.cena.p;
    assert!(
        (x - alvo.0).hypot(y - alvo.1) < 0.25,
        "retomada em {}: {x}, {y} em vez de {alvo:?}",
        p.cena.id
    );
}

// Da chegada real da galeria ao sul até o monumento, voltando pelo
// outro lado do mineiro. O percurso é o mesmo na partida e na prova curta.
fn tabuleta_de_leomon(p: &mut Percurso, fotos: bool) {
    use campanha::CenaLeomon::{Mineiro, Monumento, Pedra};
    let pontos = p.j.f.campanha.prosperidade();
    assert_eq!(p.cena.id, 126);
    assert!(!p.j.f.campanha.flag(134) && p.j.f.campanha.tabuleta_visivel());
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 0);
    assert!(bolsa::cabe_uma(&p.j.f, 118));
    p.andar(&[
        (CIMA, 16.),
        (DIR, 152.),
        (CIMA, 64.),
        (DIR, 184.),
        (BAIXO, 384.),
        (ESQ, 96.),
        (BAIXO, 16.),
    ]);
    p.cruzar(111, 114);
    p.andar(&[(ESQ, 80.), (BAIXO, 12.), (ESQ, 50.)]);
    p.campo(OK, DT);
    pagina_leomon(p, Mineiro, 0, fotos.then_some("leomon-mineiro"));
    assert_eq!(p.j.modo, Modo::Atlas);
    p.andar(&[(BAIXO, 53.), (ESQ, 220.), (CIMA, 65.), (ESQ, 100.)]);
    p.cruzar(111, 113);
    p.andar(&[(ESQ, 72.), (CIMA, 168.)]);
    pagina_leomon(p, Monumento, 0, fotos.then_some("leomon-monumento"));
    assert!(p.j.f.campanha.flag(134));
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 0);

    // Os dois gatilhos são automáticos. A página 4 é a de mochila cheia.
    p.andar(&[(ESQ, 60.), (CIMA, 100.)]);
    for i in [0, 1, 2, 3, 5] {
        let foto = match i {
            0 if fotos => Some("leomon-pedra"),
            1 if fotos => Some("leomon-inscricao"),
            5 if fotos => Some("leomon-tabuleta"),
            _ => None,
        };
        pagina_leomon(p, Pedra, i, foto);
    }
    retomar_leomon(p, (301.944, 144.196));
    assert!(p.j.f.campanha.flag(135) && !p.j.f.campanha.tabuleta_visivel());
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 1);
    // O fim da animação deixa o jogador ainda na célula 52.
    assert_eq!(p.ilha.area(113).unwrap().celula(p.cena.p.0, p.cena.p.1), 52);
    p.campo(OK, DT);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 1);

    p.andar(&[(BAIXO, 264.), (DIR, 144.), (BAIXO, 72.)]);
    p.cruzar(110, 114);
    p.andar(&[
        (BAIXO, 40.),
        (DIR, 135.),
        (BAIXO, 10.),
        (DIR, 235.),
        (CIMA, 110.),
    ]);
    p.cruzar(110, 126);
    p.andar(&[
        (CIMA, 248.),
        (DIR, 48.),
        (CIMA, 128.),
        (ESQ, 224.),
        (BAIXO, 72.),
        (ESQ, 128.),
    ]);
    p.cruzar(110, 25);
    assert_eq!(p.j.f.campanha.prosperidade(), pontos);
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 1);
    assert!(!p.j.f.campanha.recrutou(48));
}

#[test]
fn percurso_tabuleta_leomon() {
    // Só a prova isolada começa após a entrada da galeria. A partida
    // longa verifica também o acesso a 126 por Meramon e prosperidade.
    let mut p = Percurso::iniciar();
    let entrada = p
        .ilha
        .area(25)
        .unwrap()
        .saidas
        .iter()
        .find(|s| s.gatilho == 52 && s.destino == 126)
        .expect("ligação TUNN02 → TUNN03_2")
        .chegada;
    let a = p.ilha.area(126).unwrap();
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(entrada)).unwrap();
    p.campo(0, 0.26);
    assert_eq!(p.cena.p, entrada);
    tabuleta_de_leomon(&mut p, false);
    assert_eq!(p.cena.id, 25);
    assert_eq!(p.j.f.campanha.prosperidade(), 0);
    assert!(!p.j.pc.salva());
}

fn recrutar_leomon(p: &mut Percurso) {
    use campanha::CenaLeomon::Convite;

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn atalho(p: &mut Percurso, escolha: u32, destino: (usize, usize)) {
        assert_eq!(p.cena.id, 7);
        assert_eq!(p.ilha.area(7).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert!(matches!(p.j.pc.tunel, campanha::EventoTunel::Travessia(7)));
        p.atualizar(escolha, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        let viagem = p.j.f.campanha.travessia().expect("travessia da mina");
        assert_eq!(viagem, destino);
        let a = p.ilha.area(viagem.0).unwrap();
        let pos = a.spawn(viagem.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (viagem.0, pos));
        assert!(p.j.f.campanha.travessia().is_none());
    }

    let saldo = p.j.f.dinheiro;
    let dia = p.j.f.dia;
    let c = &p.j.f.campanha;
    assert_eq!(
        (p.cena.id, c.cidade().len(), c.prosperidade()),
        (204, 30, 51)
    );
    assert!(c.flag(196) && c.flag(189) && !c.flag(248));
    assert!(c.atalho_aberto() && !c.perseguicao_tunel());
    assert!(c.recrutou(9) && c.galeria_sul() == 126);
    cuidar(p);
    p.andar(&[(DIR, 344.), (BAIXO, 152.), (ESQ, 12.)]);
    p.cruzar(51, 180);
    p.andar(&[(ESQ, 64.), (BAIXO, 192.), (ESQ, 328.), (CIMA, 16.)]);
    p.cruzar(51, 109);
    p.andar(&[(ESQ, 368.), (BAIXO, 336.), (ESQ, 192.), (BAIXO, 88.)]);
    p.cruzar(52, 111);
    p.andar(&[(ESQ, 432.), (BAIXO, 352.), (ESQ, 120.)]);
    p.cruzar(112, 7);
    p.andar(&[(CIMA, 24.), (ESQ, 344.), (CIMA, 56.), (ESQ, 184.)]);
    // C recusa a corrida até o monte. Entrar a pé e tomar a galeria sul.
    atalho(p, COMPARAR, (24, 0));
    cuidar(p);
    p.andar(&[(ESQ, 296.), (BAIXO, 296.), (ESQ, 32.)]);
    p.cruzar(111, 25);
    p.andar(&[(BAIXO, 336.)]);
    p.cruzar(52, 126);
    tabuleta_de_leomon(p, true);
    cuidar(p);

    p.andar(&[(CIMA, 288.)]);
    p.cruzar(110, 24);
    p.andar(&[(DIR, 64.), (CIMA, 224.), (DIR, 356.), (BAIXO, 8.)]);
    p.cruzar(110, 7);
    p.andar(&[(ESQ, 18.), (CIMA, 14.)]);
    atalho(p, OK, (23, 2));
    p.andar(&[(ESQ, 455.), (CIMA, 425.)]);
    // As saídas norte de MIHA04B são lidas da planta MIHA04A.
    assert_eq!(p.ilha.area(23).unwrap().celula(p.cena.p.0, p.cena.p.1), 111);
    p.campo(OK, DT);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 69);
    p.campo(0, 0.26);
    cuidar(p);
    p.andar(&[(CIMA, 16.), (DIR, 528.)]);
    p.cruzar(111, 74);
    if let Some(dir) = std::env::var_os("DW_DIAGNOSTICO_CICLO") {
        // Estado de coleta desta partida sintética, sem interferir no sorteio.
        let estado = (p.j.f.dia, p.j.f.minutos, &p.j.f.coleta);
        std::fs::write(Path::new(&dir).join("coleta-leomon.json"),
            serde_json::to_vec(&estado).unwrap()).unwrap();
    }
    // A mesma ficha e os quatro sorteios normais de GIAS05 por visita.
    // As entradas pelo oeste alternam com as do norte. Os três melões
    // observados nesta partida vêm do ponto (529.975,598.449), DG.SCN 209002.
    let mut colhidos = 0;
    let mut oeste = true;
    println!("Antes dos melões, dia {} min {:.2}, {} h restantes, mochila {:?}",
        p.j.f.dia, p.j.f.minutos, p.j.f.longevidade(), p.j.f.ordem_itens);
    // Após o novo percurso de treino, percorrer o oeste da savana
    // nas primeiras nove voltas e retornar a ele entre as voltas 18 e 22.
    // Cada travessia usa os controles e as saídas de 69/74/76.
    for (volta, por_oeste) in (0..32).map(|i| (i + 1, i < 9 || (17..22).contains(&i))) {
        cuidar(p);
        match (oeste, por_oeste) {
            (true, true) => p.andar(&[(ESQ, 24.), (BAIXO, 32.)]),
            (true, false) => p.andar(&[(DIR, 400.), (CIMA, 368.), (DIR, 56.)]),
            (false, true) => p.andar(&[(ESQ, 88.), (BAIXO, 356.), (ESQ, 424.)]),
            (false, false) => p.andar(&[(CIMA, 52.)]),
        }
        if por_oeste {
            p.cruzar(110, 69);
            p.andar(&[(DIR, 42.)]);
            p.cruzar(111, 74);
        } else {
            p.cruzar(111, 76);
            p.andar(&[(BAIXO, 24.)]);
            p.cruzar(110, 74);
        }
        oeste = por_oeste;
        if !p.j.f.no_chao.iter().any(|q| q.area == 74 && q.item == 70) {
            continue;
        }
        let ida = if oeste {
            [(BAIXO, 104.), (DIR, 456.), (BAIXO, 104.)]
        } else {
            [(ESQ, 72.), (BAIXO, 528.), (DIR, 48.)]
        };
        p.andar(&ida);
        let n = bolsa::quantidade(&p.j.f, 70);
        assert!(bolsa::cabe_uma(&p.j.f, 70), "mochila {:?}", p.j.f.ordem_itens);
        p.campo(0, DT);
        if colhidos == 0 {
            p.foto("geracao-melao");
        }
        p.campo(OK, DT);
        assert_eq!(bolsa::quantidade(&p.j.f, 70), n + 1);
        let horas = p.j.f.longevidade();
        usar_no_campo(p, 70);
        assert_eq!(p.j.f.longevidade(), horas + 20);
        colhidos += 1;
        println!("Melão {colhidos} na volta {volta}, dia {} min {:.2}, {} h restantes",
            p.j.f.dia, p.j.f.minutos, p.j.f.longevidade());
        if p.j.f.doente() {
            usar_no_campo(p, 14);
            assert!(!p.j.f.doente());
        }
        cuidar(p);
        for (d, n) in ida.into_iter().rev() {
            p.andar(&[(match d { ESQ => DIR, DIR => ESQ, BAIXO => CIMA, _ => unreachable!() }, n)]);
        }
    }
    assert_eq!(colhidos, 3, "melões encontrados em GIAS05");
    assert!(!oeste);
    p.andar(&[(CIMA, 52.)]);
    p.cruzar(111, 76);
    p.andar(&[(ESQ, 12.), (CIMA, 504.), (ESQ, 258.)]);
    p.cruzar(111, 78);
    p.andar(&[(ESQ, 392.), (CIMA, 390.)]);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert_eq!(p.j.f.campanha.fala_leomon(), None);
    p.andar(&[(DIR, 35.), (CIMA, 13.)]);

    // O convite do dia 2 já deixou a flag 189. X abre a página da
    // segunda visita antes de entregar a única pedra ao próprio Leomon.
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 1);
    p.campo(OK, DT);
    pagina_leomon(p, Convite, 16, Some("leomon-reencontro"));
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 0);
    for i in 8..=15 {
        let foto = match i {
            8 => Some("leomon-entrega"),
            11 => Some("leomon-ancestrais"),
            15 => Some("leomon-anuncio"),
            _ => None,
        };
        assert_eq!(p.j.f.campanha.prosperidade(), 51);
        pagina_leomon(p, Convite, i, foto);
    }
    assert_eq!(p.j.modo, Modo::Atlas);
    p.campo(0, DT);
    let c = &p.j.f.campanha;
    assert!(c.flag(248) && c.recrutou(48));
    assert_eq!((c.cidade().len(), c.prosperidade()), (31, 53));
    println!(
        "Leomon recrutado no dia {}, {} moradores, {} de prosperidade, {} Bits",
        p.j.f.dia,
        c.cidade().len(),
        c.prosperidade(),
        p.j.f.dinheiro
    );
    assert_eq!(c.fala_leomon(), None);
    assert_eq!(bolsa::quantidade(&p.j.f, 118), 0);
    assert_eq!(p.j.f.dinheiro, saldo);
    assert_eq!(p.j.f.dia, dia);
    assert!(!p.j.pc.salva());
    cuidar(p);
    situacao_do_treino(p);
}

// Pela passagem de Kunemon desde o restaurante, sem reabrir a ficha.
// Depois da luta, voltar à loja pelos dois andares e fechar o ciclo na vila.
fn recrutar_ninjamon(p: &mut Percurso) {
    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            if p.cena.id == 204 {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            } else {
                usar_no_campo(p, 32);
            }
        }
        assert!(!p.j.f.sono() && !p.j.f.banheiro());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn esperar(p: &mut Percurso) {
        for _ in 0..1200 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_ninjamon.is_none() {
                return;
            }
            let m = p.j.pc.cena_ninjamon.unwrap();
            if std::env::var_os("DW_FOTOS_CAMPANHA").is_some() {
                let cruzar = |v: f32| m.q <= v && m.q + DT * 20. > v;
                match p.j.f.campanha.fala_ninjamon() {
                    Some(0) if cruzar(m.fim - 68.) => foto_de_cena(p, "ninjamon-folhas"),
                    Some(0) if cruzar(m.fim - 13.) => foto_de_cena(p, "ninjamon-fumaca"),
                    Some(6) if m.passos[1] > 0. && cruzar(10.) => {
                        foto_de_cena(p, "ninjamon-corrida")
                    }
                    Some(8) if cruzar(45.) => foto_de_cena(p, "ninjamon-fuga"),
                    _ => {}
                }
            }
            p.atualizar(0, DT);
        }
        panic!(
            "Ninjamon parou na página {:?}",
            p.j.f.campanha.fala_ninjamon()
        );
    }

    fn pagina(p: &mut Percurso, i: u8) {
        esperar(p);
        assert_eq!(p.j.modo, Modo::Conversa);
        assert_eq!(p.j.f.campanha.fala_ninjamon(), Some(i), "{}", p.j.fala);
        assert!(!p.j.f.campanha.flag(258));
        assert_eq!(p.j.f.campanha.prosperidade(), 49);
        let minuto = p.j.f.minutos;
        match i {
            0 => foto_de_cena(p, "ninjamon-ponte"),
            2 => foto_de_cena(p, "ninjamon-fama"),
            4 => foto_de_cena(p, "ninjamon-escolha"),
            6 => foto_de_cena(p, "ninjamon-discipulo"),
            9 => foto_de_cena(p, "ninjamon-anuncio"),
            _ => {}
        }
        p.atualizar(OK, DT);
        esperar(p);
        assert_eq!(p.j.f.minutos, minuto);
    }

    fn luta(p: &mut Percurso) {
        // O X na pergunta 4 leva ao duelo sem a resposta alternativa 5.
        for i in 0..=4 {
            pagina(p, i);
        }
        p.campo(0, DT);
        let saldo = p.j.f.dinheiro;
        let l = p.j.luta.as_ref().expect("desafio de Ninjamon");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (175, 3800, 1)
        );
        assert_eq!(p.j.f.campanha.fala_ninjamon(), None);
        p.foto("ninjamon-duelo");
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Ninjamon, fase {}, rival {} PV, Greymon {} PV {} PM, {} curas e {} discos, dia {} min {:.2}",
            l.fase, l.ativo().pv, p.j.f.pv, p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4),
            p.j.f.dia, p.j.f.minutos
        );
        assert_eq!((l.fase, l.ativo().pv), (3, 0));
        assert_eq!(p.j.f.dinheiro, saldo + 2048);
        assert!(!p.j.f.campanha.recrutou(58));
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        for i in 6..=9 {
            pagina(p, i);
        }
        p.campo(0, DT);
        assert!(p.j.f.campanha.flag(258) && p.j.f.campanha.recrutou(58));
        assert_eq!(p.j.f.campanha.fala_ninjamon(), None);
        assert_eq!(p.j.f.campanha.prosperidade(), 51);
        assert_eq!(p.j.f.campanha.cidade().len(), 30);
        assert!(
            (p.cena.p.0 - 161.878).hypot(p.cena.p.1 - 566.846) < 0.25,
            "volta do desafio {:?}",
            p.cena.p
        );
        // O prêmio continua no chão mesmo quando a conversa esconde o ícone.
        let n = bolsa::quantidade(&p.j.f, 26);
        assert!(p.j.f.no_chao.iter().any(|q| q.item == 26 && q.area == 9));
        p.andar(&[(CIMA, 20.)]);
        p.campo(OK, DT);
        assert_eq!(bolsa::quantidade(&p.j.f, 26), n + 1);
        assert!(!p.j.f.no_chao.iter().any(|q| q.item == 26 && q.area == 9));
        p.andar(&[(BAIXO, 20.)]);
        cuidar(p);
        situacao_do_treino(p);
    }

    fn loja(p: &mut Percurso) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
    }

    fn segundo_andar(p: &mut Percurso) {
        // As duas diagonais passam ao sul de Biyomon e ao norte da arena.
        p.campo(CORRER | ESQ | BAIXO, 84. * std::f32::consts::SQRT_2 / 112.);
        p.andar(&[(ESQ, 288.)]);
        p.campo(CORRER | ESQ | CIMA, 132. * std::f32::consts::SQRT_2 / 112.);
        p.andar(&[(CIMA, 33.6)]);
        assert!(
            (p.cena.p.0 - 217.059).hypot(p.cena.p.1 - 187.447) < 0.25,
            "porta da loja {:?}",
            p.cena.p
        );
        loja(p);
        assert_eq!(p.cena.id, 216);
        assert!(p.j.f.campanha.escada());
        p.andar(&[(ESQ, 216.), (CIMA, 32.), (ESQ, 60.)]);
        p.cruzar(52, 217);
        let saldo = p.j.f.dinheiro;
        p.andar(&[(ESQ, 147.)]);
        for (bloco, total, clique, foto) in
            [(0, 6, 3, "ninjamon-loja"), (1, 11, 4, "ninjamon-conselhos")]
        {
            assert_eq!(p.j.f.campanha.dica_ninjamon(), bloco);
            p.campo(OK, DT);
            let minuto = p.j.f.minutos;
            for i in 0..total {
                assert_eq!(p.j.modo, Modo::Conversa, "loja {i}/{total}");
                assert!(!p.j.fala.is_empty());
                assert_eq!(p.j.f.campanha.dica_ninjamon(), bloco);
                if i == clique {
                    foto_de_cena(p, foto);
                }
                p.atualizar(OK, DT);
            }
            assert_eq!(p.j.modo, Modo::Atlas);
            assert_eq!(p.j.f.minutos, minuto);
            assert_eq!(p.j.f.dinheiro, saldo);
            assert_eq!(p.j.f.campanha.prosperidade(), 51);
            assert_eq!(p.j.f.campanha.dica_ninjamon(), 1 - bloco);
            if bloco == 0 {
                // PStat 44 persiste na travessia entre andares.
                p.andar(&[(DIR, 201.), (CIMA, 12.)]);
                p.cruzar(51, 216);
                assert_eq!(p.j.f.campanha.dica_ninjamon(), 1);
                p.andar(&[(ESQ, 50.)]);
                p.cruzar(52, 217);
                p.andar(&[(ESQ, 147.)]);
            }
        }

        // O resgate em FACT11B é o primeiro da ficha a abrir esta loja.
        assert!(!p.j.f.campanha.flag(70));
        p.andar(&[(CIMA, 20.)]);
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Numemon");
        assert!(p.j.f.campanha.flag(70));
        foto_de_cena(p, "ninjamon-numemon");
        p.falas(1);
        p.campo(OK, DT);
        assert_eq!(p.j.modo, Modo::Loja);
        p.atualizar(VOLTAR, DT);
        assert_eq!(p.j.f.dinheiro, saldo);
        p.andar(&[(BAIXO, 20.), (DIR, 201.), (CIMA, 12.)]);
        p.cruzar(51, 216);
    }

    fn provisoes(p: &mut Percurso) {
        p.andar(&[(DIR, 139.), (CIMA, 30.)]);
        p.campo(OK, DT);
        if p.j.modo == Modo::Conversa {
            p.falas(1);
            p.campo(OK, DT);
        }
        assert_eq!(p.j.modo, Modo::Loja);
        let inicial = p.j.f.dinheiro;
        for (id, meta, preco) in [(0, 40, 100), (4, 8, 300), (32, 2, 300), (38, 8, 50)] {
            let linha = bolsa::lista(&p.j).iter().position(|&v| v == id).unwrap();
            for _ in p.j.escolha..linha {
                p.atualizar(BAIXO, DT);
            }
            assert_eq!(p.j.escolha, linha);
            let saldo = p.j.f.dinheiro;
            let antes = bolsa::quantidade(&p.j.f, id);
            let n = (meta - antes).max(0);
            assert!(saldo >= n * preco);
            for _ in 0..n {
                p.atualizar(OK, DT);
            }
            assert_eq!(bolsa::quantidade(&p.j.f, id), antes + n);
            assert_eq!(p.j.f.dinheiro, saldo - n * preco);
        }
        p.atualizar(VOLTAR, DT);
        println!(
            "Após Ninjamon, compras de {} Bits. Saldo {} Bits, {} curas e {} discos.",
            inicial - p.j.f.dinheiro,
            p.j.f.dinheiro,
            bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4)
        );
        p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
        loja(p);
        assert_eq!(p.cena.id, 180);
        let (x, y) = p.cena.p;
        p.andar(&[
            (ESQ, x - 18.),
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 192.),
            (DIR, 64.),
            (CIMA, 33.),
        ]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        assert_eq!(
            p.ilha.area(204).unwrap().celula(p.cena.p.0, p.cena.p.1),
            120
        );
        cuidar(p);
    }

    assert_eq!((p.cena.id, p.j.f.amigo), (180, 5));
    assert!(p.j.f.campanha.flag(211) && p.j.f.campanha.flag(241));
    assert!(p.j.f.campanha.recrutou(32) && p.j.f.campanha.ponte_floresta());
    assert_eq!(p.j.f.campanha.cidade().len(), 29);
    assert_eq!(p.j.f.campanha.prosperidade(), 49);
    assert_eq!(p.j.f.campanha.fala_ninjamon(), None);
    let dia = p.j.f.dia;
    cuidar(p);
    while p.j.f.max - p.j.f.pv >= 410 {
        usar_no_campo(p, 0);
    }
    while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
        usar_no_campo(p, 4);
    }
    p.andar(&[(BAIXO, 84.), (DIR, 182.), (CIMA, 36.)]);
    p.cruzar(53, 9);
    p.andar(&[(BAIXO, 78.), (DIR, 90.)]);
    assert_eq!(p.j.f.campanha.fala_ninjamon(), None);
    // Cruzar 51 sem X. Somente a cena pode reposicionar os personagens.
    p.campo(BAIXO | CORRER, 336. / 89.6);
    if p.j.modo == Modo::Atlas {
        p.campo(0, DT);
    }
    luta(p);
    p.andar(&[
        (ESQ, 20.),
        (CIMA, 339.),
        (ESQ, 90.),
        (CIMA, 66.),
        (ESQ, 37.),
    ]);
    p.cruzar(52, 180);
    segundo_andar(p);
    provisoes(p);
    assert_eq!(p.j.f.campanha.prosperidade(), 51);
    assert_eq!(p.j.f.dia, dia);
    // A convocação ao Monte exige a conversa com Jijimon em 205.
    assert!(!p.j.f.campanha.flag(354) && !p.j.f.campanha.flag(88));
    assert!(!p.j.pc.salva());
    situacao_do_treino(p);
}

// Mesma viagem. A confirmação da praça restaura o computador, mas só
// as conversas seguintes dão os dois créditos de recrutamento.
fn recrutar_andromon_e_giromon(p: &mut Percurso) {
    use campanha::CenaFabrica::{Andromon, Restaurado};

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        // Os duelos adiantam o sono. Aceitar o pedido em campo, sem
        // recarregar a ficha nem forçar a hora da próxima visita.
        if p.j.f.sono() {
            assert_eq!(p.j.f.dia, 10);
            situacao_do_treino(p);
            p.dormir_sem_cartao();
            assert_eq!(p.j.f.dia, 11);
            alimentar_greymon(p);
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn diagonal(p: &mut Percurso, dx: f32, dy: f32) {
        let h = if dx > 0. { DIR } else { ESQ };
        let v = if dy > 0. { BAIXO } else { CIMA };
        let (x, y) = p.cena.p;
        p.campo(CORRER | h | v, dx.abs() * std::f32::consts::SQRT_2 / 112.);
        assert!(
            (p.cena.p.0 - x - dx).hypot(p.cena.p.1 - y - dy) < 0.25,
            "diagonal em {}: ({x}, {y}) + ({dx}, {dy}) → {:?}",
            p.cena.id,
            p.cena.p
        );
        assert!(p.j.luta.is_none());
    }

    fn esperar(p: &mut Percurso) {
        for _ in 0..1800 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_fabrica.is_none() {
                return;
            }
            p.atualizar(0, DT);
        }
        panic!(
            "Câmera da fábrica em {} {:?}",
            p.cena.id,
            p.j.f.campanha.fala_fabrica()
        );
    }

    fn porta(p: &mut Percurso, destino: usize) {
        let origem = p.cena.id;
        p.campo(OK, DT);
        // Acesso 81 em FACT07 tem uma animação própria antes da passagem.
        for _ in 0..8 {
            esperar(p);
            if p.cena.id != origem {
                break;
            }
            p.campo(0, 0.26);
        }
        assert_eq!(p.cena.id, destino, "saída de {origem} em {:?}", p.cena.p);
        p.campo(0, 0.26);
    }

    fn conversar(
        p: &mut Percurso,
        cena: campanha::CenaFabrica,
        paginas: std::ops::RangeInclusive<u8>,
        flag: u16,
    ) {
        p.campo(OK, DT);
        esperar(p);
        let minuto = p.j.f.minutos;
        let pontos = p.j.f.campanha.prosperidade();
        for i in paginas {
            assert_eq!(p.j.modo, Modo::Conversa);
            assert_eq!(
                p.j.f.campanha.fala_fabrica(),
                Some((cena, i)),
                "{}",
                p.j.fala
            );
            assert!(!p.j.f.campanha.flag(flag));
            assert_eq!(p.j.f.campanha.prosperidade(), pontos);
            match (cena, i) {
                (Andromon, 32) => foto_de_cena(p, "andromon-reparo"),
                (Andromon, 5) => foto_de_cena(p, "andromon-arquivo"),
                (Andromon, 2) => foto_de_cena(p, "andromon-anuncio"),
                (Restaurado, 0) => foto_de_cena(p, "giromon-restaurado"),
                (Restaurado, 7) => foto_de_cena(p, "giromon-anuncio"),
                _ => {}
            }
            p.atualizar(OK, DT);
            esperar(p);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.minutos, minuto);
        assert!(p.j.f.campanha.flag(flag));
        assert_eq!(p.j.f.campanha.fala_fabrica(), None);
        p.campo(0, DT);
        assert!(p.j.luta.is_none());
    }

    fn deixar_esgoto(p: &mut Percurso) {
        p.cruzar(51, 163);
        p.andar(&[(ESQ, 55.)]);
        diagonal(p, -105., -84.);
        p.andar(&[(ESQ, 30.)]);
        p.cruzar(52, 154);
    }

    fn controle(p: &mut Percurso, reparado: bool) {
        p.cruzar(53, 157);
        p.andar(&[(CIMA, 186.)]);
        assert_eq!(p.j.f.campanha.prosperidade(), 43);
        assert!(!p.j.f.campanha.flag(240));
        if reparado {
            assert_eq!(p.j.f.campanha.computador(), 159);
            conversar(p, Andromon, 3..=20, 330);
            assert!(!p.j.f.campanha.recrutou(40));
            assert_eq!(p.j.f.campanha.prosperidade(), 43);
            conversar(p, Andromon, 1..=2, 240);
            assert!(p.j.f.campanha.recrutou(40));
            assert_eq!(p.j.f.campanha.cidade().len(), 28);
            assert_eq!(p.j.f.campanha.prosperidade(), 46);
            situacao_do_treino(p);
        } else {
            conversar(p, Andromon, 21..=35, 328);
            assert!(!p.j.f.campanha.flag(329));
            assert_eq!(p.j.f.campanha.computador(), 160);
        }
        cuidar(p);
        diagonal(p, 240., 192.);
        p.cruzar(51, 154);
    }

    fn barco(p: &mut Percurso, vila: bool) {
        use campanha::CenaCanion::{CaisVila, VoltaMar};
        let saldo = p.j.f.dinheiro;
        assert!(p.j.f.campanha.flag(83));
        let (cena, paginas, destino) = if vila {
            p.campo(OK, DT);
            (VoltaMar, 0..=1, (204, 0))
        } else {
            if p.j.modo == Modo::Atlas {
                p.campo(0, DT);
            }
            (CaisVila, 3..=4, (152, 1))
        };
        p.esperar_canion();
        for i in paginas {
            assert_eq!(p.j.f.campanha.fala_canion(), Some((cena, i)));
            p.atualizar(OK, DT);
            p.esperar_canion();
        }
        let viagem = p.j.f.campanha.travessia().expect("Whamon");
        assert_eq!(viagem, destino);
        let a = p.ilha.area(viagem.0).unwrap();
        let pos = a.spawn(viagem.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (viagem.0, pos));
        assert_eq!(p.j.f.dinheiro, saldo);
        cuidar(p);
    }

    fn praca(p: &mut Percurso) {
        p.cruzar(51, 153);
        p.andar(&[(ESQ, 54.), (BAIXO, 234.), (ESQ, 378.), (CIMA, 12.)]);
        p.cruzar(110, 152);
        cuidar(p);
        p.andar(&[
            (ESQ, 24.),
            (BAIXO, 42.),
            (ESQ, 420.),
            (BAIXO, 186.),
            (ESQ, 78.),
        ]);
        barco(p, true);
        if !p.j.f.campanha.recrutou(41) {
            // A viagem do porto à vila por si só não faz o conserto.
            assert!(!p.j.f.campanha.flag(329));
            assert_eq!(p.j.f.campanha.computador(), 160);
        }
        p.andar(&[(ESQ, 12.)]);
        p.cruzar(51, 180);
        assert!(p.j.f.campanha.flag(329));
        assert_eq!(p.j.f.campanha.computador(), 159);
    }

    fn jornal(p: &mut Percurso) {
        use campanha::EventoBosque::Jornal;
        diagonal(p, 200., 160.);
        p.andar(&[(BAIXO, 60.)]);
        diagonal(p, 45., 36.);
        p.campo(OK, DT);
        // A câmera do mural leva cinco ciclos. A edição de capa é a 5,
        // e sem a primeira visita aos círculos a 2 ainda não existe.
        assert_eq!(p.j.modo, Modo::Conversa);
        p.atualizar(0, 0.30);
        assert!(matches!(p.j.pc.bosque, Jornal(5)));
        for numero in [4, 3, 1] {
            p.atualizar(ESQ, DT);
            assert!(matches!(p.j.pc.bosque, Jornal(n) if n == numero));
        }
        foto_de_cena(p, "andromon-jornal");
        for numero in [3, 4, 5] {
            p.atualizar(DIR, DT);
            assert!(matches!(p.j.pc.bosque, Jornal(n) if n == numero));
        }
        p.atualizar(VOLTAR, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.campanha.prosperidade(), 43);
        diagonal(p, -45., -36.);
        p.andar(&[(CIMA, 60.)]);
        diagonal(p, -200., -160.);
        p.andar(&[(CIMA, 34.)]);
        p.cruzar(52, 204);
    }

    fn arquivos(p: &mut Percurso) {
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        // Quando o parceiro acorda às quatro, os vigias de FACT03 e
        // FACT09 ainda são os noturnos. Embarcar com a equipe diurna.
        loop {
            if p.j.f.banheiro() {
                p.campo(OK, DT);
                assert_eq!(p.j.autor, "Banheiro");
                p.falas(1);
            }
            cuidar(p);
            if p.j.f.dia == 11 && p.j.f.minutos >= 420. {
                break;
            }
            assert!(p.j.f.dia == 11 || p.j.f.minutos < 1200.);
            let limite = if p.j.f.dia == 11 { 420. } else { 1200. };
            p.campo(0, (limite - p.j.f.minutos).clamp(1., 10.));
        }
        p.andar(&[(CIMA, 24.), (DIR, 432.), (CIMA, 192.), (DIR, 66.)]);
        barco(p, false);
        p.andar(&[(DIR, 85.)]);
        diagonal(p, 190., -152.);
        p.andar(&[(CIMA, 88.)]);
        diagonal(p, 40., -32.);
        p.andar(&[(DIR, 310.)]);
        diagonal(p, 55., -44.);
        p.cruzar(110, 153);
        p.andar(&[(DIR, 120.)]);
        diagonal(p, 210., -168.);
        p.andar(&[(CIMA, 56.), (CIMA, 64.)]);
        diagonal(p, 15., -12.);
        p.cruzar(51, 154);
        cuidar(p);
        p.andar(&[(BAIXO, 30.), (DIR, 450.), (CIMA, 30.)]);
        controle(p, true);
    }

    fn chaveiro(p: &mut Percurso) {
        use campanha::VisitaNanimon::{Fuga, Pergunta, Premio, Resposta};
        assert!(p.j.f.campanha.flag(330));
        assert!(!p.j.f.campanha.flag(336));
        assert_eq!(p.j.f.campanha.espacos_mochila(), 10);
        p.andar(&[(ESQ, 170.)]);
        diagonal(p, -105., -84.);
        p.andar(&[(CIMA, 116.)]);
        p.cruzar(54, 163);
        p.andar(&[(DIR, 150.)]);
        diagonal(p, 90., 72.);
        p.cruzar(51, 220);
        p.andar(&[(CIMA, 42.), (DIR, 66.), (CIMA, 90.)]);
        p.campo(OK, DT);
        assert!(matches!(p.j.pc.nanimon, Some(Pergunta(220))));
        p.atualizar(OK, DT);
        assert!(matches!(p.j.pc.nanimon, Some(Resposta(220))));
        foto_de_cena(p, "andromon-nanimon");
        p.atualizar(OK, DT);
        for q in 0..60 {
            if !matches!(p.j.pc.nanimon, Some(Fuga(220, _))) {
                break;
            }
            assert!(!p.j.f.campanha.flag(336));
            assert_eq!(p.j.f.campanha.espacos_mochila(), 10);
            if q == 28 {
                foto_de_cena(p, "andromon-fuga");
            }
            p.atualizar(0, DT);
        }
        assert!(matches!(p.j.pc.nanimon, Some(Premio)));
        assert!(p.j.f.campanha.flag(336) && p.j.f.campanha.flag(47));
        assert_eq!(p.j.f.campanha.espacos_mochila(), 20);
        assert!(!p.j.f.campanha.recrutou(53));
        assert_eq!(p.j.f.campanha.prosperidade(), 46);
        foto_de_cena(p, "andromon-chaveiro");
        p.atualizar(OK, DT);
        assert!(p.j.pc.nanimon.is_none());
        p.andar(&[(BAIXO, 90.), (ESQ, 66.), (BAIXO, 42.), (ESQ, 46.)]);
        deixar_esgoto(p);
        cuidar(p);
    }

    fn restaurado(p: &mut Percurso) {
        p.andar(&[(BAIXO, 80.)]);
        diagonal(p, 110., 88.);
        p.andar(&[(DIR, 345.)]);
        p.cruzar(52, 155);
        assert!(!p.j.f.campanha.fiscalizacao());
        p.andar(&[(CIMA, 60.), (DIR, 354.)]);
        p.cruzar(52, 161);
        p.andar(&[
            (DIR, 515.),
            (CIMA, 170.),
            (DIR, 75.),
            (CIMA, 95.),
            (ESQ, 60.),
            (CIMA, 20.),
            (ESQ, 5.),
            (CIMA, 95.),
        ]);
        p.cruzar(110, 158);
        p.andar(&[(ESQ, 200.), (CIMA, 460.)]);
        assert_eq!(p.j.f.campanha.computador(), 159);
        porta(p, 159);
        assert_eq!(p.cena.p, p.ilha.area(159).unwrap().spawn(0).unwrap());
        cuidar(p);
        p.andar(&[(ESQ, 156.), (CIMA, 420.), (ESQ, 42.)]);
        assert!(p.j.f.campanha.flag(344));
        assert!(!p.j.f.campanha.recrutou(41));
        conversar(p, Restaurado, 0..=7, 241);
        assert!(p.j.f.campanha.recrutou(41));
        assert_eq!(p.j.f.campanha.cidade().len(), 29);
        assert_eq!(p.j.f.campanha.prosperidade(), 49);
        situacao_do_treino(p);
    }

    fn visitar_vitrola(p: &mut Percurso) {
        p.andar(&[(BAIXO, 354.), (DIR, 284.), (BAIXO, 90.)]);
        porta(p, 158);
        p.andar(&[(ESQ, 35.), (BAIXO, 435.), (DIR, 75.), (BAIXO, 10.)]);
        p.cruzar(110, 161);
        p.andar(&[
            (ESQ, 35.),
            (BAIXO, 75.),
            (DIR, 15.),
            (BAIXO, 20.),
            (DIR, 50.),
            (BAIXO, 170.),
            (ESQ, 550.),
            (BAIXO, 50.),
            (ESQ, 85.),
        ]);
        p.cruzar(111, 155);
        cuidar(p);
        p.andar(&[
            (ESQ, 90.),
            (CIMA, 42.),
            (ESQ, 234.),
            (BAIXO, 6.),
            (ESQ, 12.),
        ]);
        p.cruzar(51, 154);
        p.andar(&[(ESQ, 126.), (BAIXO, 24.), (ESQ, 486.)]);
        praca(p);
        diagonal(p, 120., 96.);
        p.andar(&[(DIR, 62.)]);
        porta(p, 215);
        assert!(p.j.f.campanha.cozinheiro().is_some());
        assert!(!p.j.f.campanha.flag(64));
        p.andar(&[(CIMA, 68.)]);
        p.campo(OK, DT);
        assert!(p.j.pc.vitrola.is_some());
        assert!(p.j.f.campanha.flag(64));
        foto_de_cena(p, "giromon-vitrola");
        // O ensaio usa Som::silencioso. A seleção e a faixa solicitada
        // são verificáveis sem tocar áudio no dispositivo do jogador.
        for b in [OK, ESQ, ESQ, CIMA, OK, 0, 0, 0] {
            p.atualizar(b, DT);
        }
        assert_eq!(p.j.faixa(), crate::som::VITROLA);
        p.t.px.copy_from_slice(&p.cena.fundo);
        assert!(campanha::vitrola::painel(&mut p.t, &p.j));
        p.foto("giromon-musicas");
        p.atualizar(OK, DT);
        assert_ne!(p.j.faixa(), crate::som::VITROLA);
        p.atualizar(OK, DT);
        p.atualizar(COMPARAR, DT);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert!(p.j.pc.vitrola.is_none());
        assert_ne!(p.j.faixa(), crate::som::VITROLA);
        p.andar(&[(BAIXO, 68.), (ESQ, 44.)]);
        porta(p, 180);
        let (x, y) = campanha::restaurante::RETORNO;
        assert!((p.cena.p.0 - x).hypot(p.cena.p.1 - y) < 0.25);
        cuidar(p);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (220, 10, 5));
    assert!(p.j.f.campanha.flag(211) && p.j.f.campanha.flag(341));
    assert!(!p.j.f.campanha.flag(328));
    assert_eq!(p.j.f.campanha.cidade().len(), 27);
    let recursos = (p.j.f.dinheiro, p.j.f.pv, p.j.f.pm);
    let inicio = p.j.f.minutos;
    diagonal(p, -75., -60.);
    deixar_esgoto(p);
    p.andar(&[
        (BAIXO, 102.),
        (DIR, 36.),
        (BAIXO, 12.),
        (DIR, 36.),
        (BAIXO, 54.),
        (DIR, 198.),
        (CIMA, 30.),
    ]);
    controle(p, false);
    p.andar(&[(ESQ, 510.)]);
    praca(p);
    jornal(p);
    arquivos(p);
    chaveiro(p);
    restaurado(p);
    visitar_vitrola(p);
    assert_eq!(p.j.f.dinheiro, recursos.0);
    assert_eq!(p.j.f.campanha.prosperidade(), 49);
    assert_eq!(p.j.f.campanha.espacos_mochila(), 20);
    assert_eq!(p.j.f.dia, 11);
    let duracao = 1440. - inicio + p.j.f.minutos;
    assert!(duracao > 0.);
    assert!(!p.j.pc.salva());
    println!(
        "Reparos e vitrola em {:.2} min, {} Bits, PV {}→{}, PM {}→{}, {} curas, {} discos",
        duracao,
        p.j.f.dinheiro,
        recursos.1,
        p.j.f.pv,
        recursos.2,
        p.j.f.pm,
        bolsa::quantidade(&p.j.f, 0),
        bolsa::quantidade(&p.j.f, 4)
    );
    situacao_do_treino(p);
}

// De 204/0 pelo balcão até voltar à praça. Comprar só o que falta em cada pilha.
fn balcao_da_praca(p: &mut Percurso, [cura, pm, banheiro, carne]: [i32; 4]) {
    fn porta_loja(p: &mut Percurso, destino: usize) {
        p.campo(OK, DT);
        p.campo(0, 0.26);
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, destino);
    }
    p.andar(&[(ESQ, 12.)]);
    p.cruzar(51, 180);
    p.andar(&[(BAIXO, 128.), (ESQ, 192.), (CIMA, 8.)]);
    porta_loja(p, 216);
    p.andar(&[(CIMA, 56.), (ESQ, 88.)]);
    p.campo(OK, DT);
    if p.j.modo == Modo::Conversa {
        p.falas(1);
        p.campo(OK, DT);
    }
    assert_eq!(p.j.modo, Modo::Loja);
    for (id, meta, preco) in [
        (0, cura, 100),
        (4, pm, 300),
        (32, banheiro, 300),
        (38, carne, 50),
    ] {
        let linha = bolsa::lista(&p.j).iter().position(|&v| v == id).unwrap();
        for _ in p.j.escolha..linha {
            p.atualizar(BAIXO, DT);
        }
        assert_eq!(p.j.escolha, linha);
        let antes = bolsa::quantidade(&p.j.f, id);
        let n = (meta - antes).max(0);
        let saldo = p.j.f.dinheiro;
        assert!(saldo >= n * preco);
        for _ in 0..n {
            p.atualizar(OK, DT);
        }
        assert_eq!(bolsa::quantidade(&p.j.f, id), antes + n, "item {id}");
        assert_eq!(p.j.f.dinheiro, saldo - n * preco);
    }
    p.atualizar(VOLTAR, DT);
    p.andar(&[(DIR, 120.), (BAIXO, 72.)]);
    porta_loja(p, 180);
}

// Dia 10. Conseguir a informação dos guardas a pé antes do meio-dia. A
// primeira entrada em FACT09 dispensa nova espera na volta da loja.
fn recrutar_numemon(p: &mut Percurso) {
    use campanha::CenaFabrica::{Andromon, Doente, Guarda, Nevoa, Numemon, Pane, Turno};

    fn esperar(p: &mut Percurso) {
        for _ in 0..1800 {
            if p.j.modo != Modo::Conversa || p.j.pc.cena_fabrica.is_none() {
                return;
            }
            p.atualizar(0, DT);
        }
        panic!(
            "Câmera da fábrica em {} {:?}",
            p.cena.id,
            p.j.f.campanha.fala_fabrica()
        );
    }

    fn pagina(p: &mut Percurso, cena: campanha::CenaFabrica, i: u8) {
        esperar(p);
        assert_eq!(p.j.modo, Modo::Conversa, "{} {:?}", p.cena.id, p.cena.p);
        assert_eq!(
            p.j.f.campanha.fala_fabrica(),
            Some((cena, i)),
            "{}",
            p.j.fala
        );
        let minuto = p.j.f.minutos;
        match (cena, i) {
            (Nevoa, 1) => foto_de_cena(p, "fatorial-nevoa"),
            (Doente, 0) => foto_de_cena(p, "fatorial-doente"),
            (Guarda(11), 11) => foto_de_cena(p, "fatorial-opcoes"),
            (Guarda(11), 13) => foto_de_cena(p, "fatorial-pergunta"),
            (Guarda(11), 15) => foto_de_cena(p, "fatorial-horario"),
            (Turno, 0) => foto_de_cena(p, "fatorial-turno"),
            (Andromon, 44) => foto_de_cena(p, "fatorial-maquinas"),
            (Pane, 4) => foto_de_cena(p, "fatorial-pane"),
            (Pane, 6) => foto_de_cena(p, "fatorial-retorno"),
            (Pane, 7) => foto_de_cena(p, "fatorial-queda"),
            (Numemon, 3) => foto_de_cena(p, "fatorial-salto"),
            (Numemon, 12) => foto_de_cena(p, "fatorial-convite"),
            (Numemon, 14) => foto_de_cena(p, "fatorial-anuncio"),
            _ => {}
        }
        // X em "Troca de turno", C em "Quando é a troca?".
        p.atualizar(
            if (cena, i) == (Guarda(11), 13) {
                COMPARAR
            } else {
                OK
            },
            DT,
        );
        if (cena, i) == (Numemon, 13) || (cena, i) == (Pane, 5) {
            let (n, nome) = if cena == Pane {
                (23, "fatorial-faiscas")
            } else {
                (45, "fatorial-partida")
            };
            for _ in 0..n {
                assert!(p.j.pc.cena_fabrica.is_some());
                p.atualizar(0, DT);
            }
            foto_de_cena(p, nome);
        }
        esperar(p);
        assert_eq!(p.j.f.minutos, minuto);
    }

    fn retomar(p: &mut Percurso, alvo: (f32, f32)) {
        p.campo(0, DT);
        let (x, y) = p.cena.p;
        assert!(
            (x - alvo.0).hypot(y - alvo.1) < 0.25,
            "retomada em {}: {x}, {y} em vez de {alvo:?}",
            p.cena.id
        );
    }

    fn diagonal(p: &mut Percurso, dx: f32, dy: f32) {
        let h = if dx > 0. { DIR } else { ESQ };
        let v = if dy > 0. { BAIXO } else { CIMA };
        let (x, y) = p.cena.p;
        p.campo(CORRER | h | v, dx.abs() * std::f32::consts::SQRT_2 / 112.);
        assert!(
            (p.cena.p.0 - x - dx).hypot(p.cena.p.1 - y - dy) < 0.25,
            "diagonal em {}: ({x}, {y}) + ({dx}, {dy}) → {:?}",
            p.cena.id,
            p.cena.p
        );
        assert!(p.j.luta.is_none());
    }

    fn porta(p: &mut Percurso, id: usize) {
        p.campo(OK, DT);
        if p.cena.id == 158 && matches!(id, 159 | 160 | 162) {
            assert!(p.cena.esperando_porta_fatorial());
            let tempo = p.j.f.minutos;
            p.campo(0, 1.);
            assert_eq!(p.j.f.minutos, tempo);
            assert_eq!(p.cena.id, 158);
            assert!(!p.cena.esperando_porta_fatorial());
        }
        p.campo(0, 0.26);
        assert_eq!(p.cena.id, id);
        p.campo(0, 0.26);
    }

    fn cuidar(p: &mut Percurso) {
        alimentar_greymon(p);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        assert!(!p.j.f.banheiro() && !p.j.f.sono());
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn whamon(p: &mut Percurso, ida: bool) {
        use campanha::CenaCanion::{CaisVila, VoltaMar};
        let saldo = p.j.f.dinheiro;
        let (cena, paginas, destino) = if ida {
            // A faixa do cais é a da variante construída de TWNA.
            let inicio = if p.j.f.campanha.flag(83) { 3 } else { 0 };
            p.andar(&[(CIMA, 24.), (DIR, 432.), (CIMA, 192.), (DIR, 66.)]);
            if p.j.modo == Modo::Atlas {
                p.campo(0, DT);
            }
            (CaisVila, inicio..=4, (152, 1))
        } else {
            p.campo(OK, DT);
            (VoltaMar, 0..=1, (204, 0))
        };
        p.esperar_canion();
        for i in paginas {
            assert_eq!(p.j.f.campanha.fala_canion(), Some((cena, i)));
            p.atualizar(OK, DT);
            p.esperar_canion();
        }
        let viagem = p.j.f.campanha.travessia().expect("viagem pelo cais");
        assert_eq!(viagem, destino);
        let a = p.ilha.area(viagem.0).unwrap();
        let pos = a.spawn(viagem.1).unwrap();
        p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
        p.campo(0, 0.26);
        assert_eq!((p.cena.id, p.cena.p), (viagem.0, pos));
        assert_eq!(p.j.f.dinheiro, saldo);
        assert!(p.j.f.campanha.flag(83));
        cuidar(p);
    }

    fn porto(p: &mut Percurso) {
        whamon(p, true);
        p.andar(&[(DIR, 85.)]);
        diagonal(p, 190., -152.);
        p.andar(&[(CIMA, 88.)]);
        diagonal(p, 40., -32.);
        p.andar(&[(DIR, 310.)]);
        diagonal(p, 55., -44.);
        p.cruzar(110, 153);
        p.andar(&[(DIR, 120.)]);
        diagonal(p, 210., -168.);
        // Conferir o afastamento do Guardromon no início da subida.
        p.andar(&[(CIMA, 56.), (CIMA, 64.)]);
        diagonal(p, 15., -12.);
        p.cruzar(51, 154);
        cuidar(p);
    }

    fn esgoto(p: &mut Percurso) {
        p.cruzar(54, 163);
        p.andar(&[(DIR, 150.)]);
        diagonal(p, 90., 72.);
        p.cruzar(51, 220);
    }

    fn investigar(p: &mut Percurso) {
        p.andar(&[(CIMA, 48.)]);
        diagonal(p, 140., -112.);
        esgoto(p);
        for i in 0..=3 {
            pagina(p, Nevoa, i);
        }
        retomar(p, (522.196, 282.702));
        assert!(p.j.f.campanha.flag(340));
        p.andar(&[(DIR, 80.)]);
        diagonal(p, 75., 60.);
        p.campo(OK, DT);
        for i in 0..=8 {
            pagina(p, Doente, i);
        }
        assert!(p.j.f.campanha.flag(342));
        p.andar(&[(ESQ, 85.)]);
        diagonal(p, -95., -76.);
        p.cruzar(51, 163);
        p.andar(&[(ESQ, 55.)]);
        diagonal(p, -105., -84.);
        p.andar(&[(ESQ, 30.)]);
        p.cruzar(52, 154);
        p.andar(&[(BAIXO, 80.)]);
        diagonal(p, 110., 88.);
        p.andar(&[(DIR, 345.)]);
    }

    fn guarda(p: &mut Percurso, segunda: bool) {
        p.cruzar(52, 155);
        println!("Guarda 11, segunda {segunda}, minuto {:.2}", p.j.f.minutos);
        assert!(p.j.f.campanha.fiscalizacao());
        p.andar(&[(CIMA, 42.), (DIR, 208.)]);
        p.campo(OK, DT);
        let flag = if segunda { 331 } else { 347 };
        let paginas = if segunda {
            [0, 10, 11, 12, 13, 15, 16]
        } else {
            [0, 4, 5, 6, 7, 8, 9]
        };
        for i in paginas {
            assert!(!p.j.f.campanha.flag(flag));
            pagina(p, Guarda(11), i);
        }
        assert!(p.j.f.campanha.flag(flag));
        assert!(p.j.f.campanha.fiscalizacao());
        p.andar(&[(ESQ, 230.)]);
        p.cruzar(51, 154);
    }

    fn administrador(p: &mut Percurso, desligar: bool) {
        p.andar(&[(ESQ, 84.), (CIMA, 18.)]);
        p.cruzar(53, 157);
        p.andar(&[(CIMA, 186.)]);
        p.campo(OK, DT);
        if !desligar {
            pagina(p, Andromon, 50);
        }
        let flag = if desligar { 341 } else { 343 };
        for i in if desligar { 39..=44 } else { 52..=64 } {
            assert!(!p.j.f.campanha.flag(flag));
            pagina(p, Andromon, i);
        }
        assert!(p.j.f.campanha.flag(flag));
        assert_eq!(p.j.f.campanha.fabrica_ativa(), !desligar);
        diagonal(p, 240., 192.);
        p.cruzar(51, 154);
    }

    fn atravessar(p: &mut Percurso, primeira: bool) {
        p.cruzar(52, 155);
        if primeira {
            pagina(p, Turno, 0);
            assert!(!p.j.f.campanha.flag(332));
        }
        assert!(!p.j.f.campanha.fiscalizacao());
        p.andar(&[(CIMA, 60.), (DIR, 354.)]);
        p.cruzar(52, 161);
        assert!(p.j.f.campanha.flag(332));
    }

    fn sair_da_fabrica(p: &mut Percurso) {
        p.cruzar(111, 155);
        assert!(!p.j.f.campanha.fiscalizacao());
        p.andar(&[
            (ESQ, 90.),
            (CIMA, 42.),
            (ESQ, 234.),
            (BAIXO, 6.),
            (ESQ, 12.),
        ]);
        p.cruzar(51, 154);
    }

    fn reabastecer(p: &mut Percurso) {
        p.andar(&[(ESQ, 44.)]);
        sair_da_fabrica(p);
        p.andar(&[(ESQ, 126.), (BAIXO, 24.), (ESQ, 486.)]);
        p.cruzar(51, 153);
        p.andar(&[(ESQ, 54.), (BAIXO, 234.), (ESQ, 378.), (CIMA, 12.)]);
        p.cruzar(110, 152);
        p.andar(&[
            (ESQ, 24.),
            (BAIXO, 42.),
            (ESQ, 420.),
            (BAIXO, 186.),
            (ESQ, 78.),
        ]);
        whamon(p, false);
        let saldo = p.j.f.dinheiro;
        balcao_da_praca(p, [55, 12, 3, 8]);
        let (x, y) = p.cena.p;
        p.andar(&[
            (ESQ, x - 18.),
            (BAIXO, 252. - y),
            (DIR, 328.),
            (CIMA, 192.),
            (DIR, 64.),
            (CIMA, 33.),
        ]);
        p.cruzar(52, 204);
        p.andar(&[(CIMA, 144.), (ESQ, 376.)]);
        cuidar(p);
        println!(
            "Fatorial, compras de {} Bits, saldo {}",
            saldo - p.j.f.dinheiro,
            p.j.f.dinheiro
        );
        porto(p);
        p.andar(&[(BAIXO, 30.), (DIR, 636.)]);
        assert!(p.j.f.minutos > 725.);
        atravessar(p, false);
    }

    fn duelo(p: &mut Percurso, id: u32, vida: i32, bits: i32, nome: &str) {
        let saldo = p.j.f.dinheiro;
        p.campo(0, DT);
        let l = p.j.luta.as_ref().expect("duelo da Cidade Fatorial");
        assert_eq!(
            (l.ativo().id, l.ativo().max, l.oponentes().len()),
            (id, vida, 1)
        );
        p.foto(nome);
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!(
            "Fatorial {id}, fase {}, rival {} PV, Greymon {} PV {} PM, {} curas e {} discos, dia {} min {:.2}",
            l.fase, l.ativo().pv, p.j.f.pv, p.j.f.pm,
            bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4),
            p.j.f.dia, p.j.f.minutos
        );
        assert_eq!(l.fase, 3);
        assert_eq!(l.ativo().pv, 0);
        assert_eq!(p.j.f.dinheiro, saldo + bits);
        assert_eq!(p.j.f.campanha.prosperidade(), 42);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        esperar(p);
    }

    fn maquina(p: &mut Percurso) {
        // Contornar os dois monitores ao norte. A porta de 158 usa a
        // versão avariada da sala até os reparos da cidade.
        p.andar(&[
            (DIR, 515.),
            (CIMA, 170.),
            (DIR, 75.),
            (CIMA, 95.),
            (ESQ, 60.),
            (CIMA, 20.),
            (ESQ, 5.),
            (CIMA, 95.),
        ]);
        p.cruzar(110, 158);
        p.andar(&[(ESQ, 200.), (CIMA, 460.)]);
        assert_eq!(p.j.f.campanha.computador(), 160);
        porta(p, 160);
        cuidar(p);
        while p.j.f.max - p.j.f.pv >= 410 {
            usar_no_campo(p, 0);
        }
        while p.j.f.criacao.atributos[1] - p.j.f.pm >= 500 {
            usar_no_campo(p, 4);
        }
        p.andar(&[(ESQ, 84.), (CIMA, 282.)]);
        for i in 0..=5 {
            pagina(p, Pane, i);
        }
        duelo(p, 161, 5700, 3500, "fatorial-giromon");
        for i in 6..=7 {
            assert!(!p.j.f.campanha.flag(344));
            pagina(p, Pane, i);
        }
        retomar(p, (309.579, 316.218));
        assert!(p.j.f.campanha.flag(344) && p.j.f.campanha.fabrica_ativa());
        assert!(!p.j.f.campanha.flag(241));
        p.andar(&[(BAIXO, 164.)]);
        diagonal(p, 295., 236.);
        porta(p, 158);
        p.andar(&[(ESQ, 35.), (BAIXO, 435.), (DIR, 75.), (BAIXO, 10.)]);
        p.cruzar(110, 161);
        p.andar(&[
            (ESQ, 35.),
            (BAIXO, 75.),
            (DIR, 15.),
            (BAIXO, 20.),
            (DIR, 50.),
            (BAIXO, 170.),
            (ESQ, 550.),
            (BAIXO, 50.),
            (ESQ, 85.),
        ]);
        sair_da_fabrica(p);
    }

    assert_eq!((p.cena.id, p.j.f.dia, p.j.f.amigo), (204, 10, 5));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (26, 42)
    );
    assert!(p.j.f.campanha.flag(234) && p.j.f.campanha.flag(224));
    for f in [211, 331, 332, 340, 341, 342, 343, 344, 347] {
        assert!(!p.j.f.campanha.flag(f), "flag inicial {f}");
    }
    cuidar(p);
    porto(p);
    investigar(p);
    guarda(p, false);
    administrador(p, false);
    p.andar(&[(DIR, 174.)]);
    guarda(p, true);
    p.andar(&[(DIR, 42.)]);
    cuidar(p);
    // O turno é decidido na entrada. Aguardar no lado de fora, sem
    // alterar o relógio nem forçar as flags de permissão.
    assert_eq!(p.cena.id, 154);
    while p.j.f.minutos < 719. {
        p.campo(0, (719. - p.j.f.minutos).min(1.));
    }
    assert!(
        p.j.f.minutos < 725.,
        "perdeu o turno, min {}",
        p.j.f.minutos
    );
    atravessar(p, true);
    reabastecer(p);
    maquina(p);
    administrador(p, true);
    cuidar(p);
    p.andar(&[(ESQ, 170.)]);
    diagonal(p, -105., -84.);
    p.andar(&[(CIMA, 116.)]);
    esgoto(p);
    for i in 0..=3 {
        pagina(p, Numemon, i);
    }
    duelo(p, 135, 200, 100, "fatorial-numemon");
    for i in 4..=14 {
        assert!(!p.j.f.campanha.flag(211));
        assert_eq!(p.j.f.campanha.prosperidade(), 42);
        pagina(p, Numemon, i);
    }
    retomar(p, (570.510, 321.287));
    assert!(p.j.f.campanha.flag(211));
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (27, 43)
    );
    for f in [240, 241, 328, 329, 330] {
        assert!(!p.j.f.campanha.flag(f), "flag posterior {f}");
    }
    assert!(!p.j.pc.salva());
    // O segundo combate atravessa as 15h. Atender a fome e o
    // banheiro aqui e descansar na sala de Andromon, logo em seguida.
    alimentar_greymon(p);
    if p.j.f.banheiro() {
        usar_no_campo(p, 32);
    }
    assert!(!p.j.f.banheiro());
    assert_eq!(p.j.f.criacao.erros, 0);
    println!("Após Numemon, dia {} min {:.2}, sono {}",p.j.f.dia,p.j.f.minutos,p.j.f.sono());
    situacao_do_treino(p);
}

// Trecho de OMOC02 em sala, com duas fichas preparadas.
#[test]
fn fantasia_145_aceita_so_numemon_e_respeita_as_pausas(){
    for id in [3,11] {
        let mut p=Percurso::iniciar();
        p.j.f.amigo=id;
        p.j.preparar(true);
        p.cena=Passeio::abrir(Path::new(DIR_RECURSOS),&p.mundo,p.ilha.area(145).unwrap(),Some((433.,273.))).unwrap();
        p.campo(0,0.3);
        p.campo(OK,DT);
        assert_eq!(p.j.modo,Modo::Conversa);
        assert!(campanha::pausa_fantasia(&p.j));
        let hora=p.j.f.minutos;
        let mut falas=vec![];
        for _ in 0..680 {
            if p.j.modo==Modo::Atlas {break}
            let f=p.j.pc.fantasia.unwrap();
            if p.j.modo==Modo::Conversa && !f.movimento {
                falas.push(f.i);
                foto_de_cena(&mut p,&format!("fantasia-{id}-{}",f.i));
            }
            // Segurar a confirmação não deve cortar a marcha nem a evolução.
            p.atualizar(OK,DT);
        }
        assert_eq!(p.j.modo,Modo::Atlas);
        assert!(p.j.pc.fantasia.is_none() && !p.j.f.campanha.mais_falas());
        assert_eq!(p.j.f.minutos,hora);
        assert_eq!(p.j.f.amigo,if id==11{14}else{3});
        assert_eq!(falas,if id==11{[0,1,2,3]}else{[0,1,4,5]});
        assert_eq!(p.j.f.campanha.flag(116),id!=11);
        p.campo(0,DT);
        assert!((p.cena.p.0-491.164).hypot(p.cena.p.1-266.745)<1.);
        if id==3 {
            p.foto("fantasia-deitada");
            p.campo(OK,DT);
            assert!(p.j.pc.fantasia.unwrap().reexame);
            assert!(!p.j.f.campanha.mais_falas());
            for _ in 0..24 {p.atualizar(0,DT);}
            foto_de_cena(&mut p,"fantasia-reexame");
            p.atualizar(OK,DT);
            assert_eq!(p.j.modo,Modo::Atlas);
            assert!(p.j.pc.retomada_canion.is_none());
            p.j.f.campanha.campo(144,0,1);
            p.j.f.campanha.campo(145,0,1);
            assert!(!p.j.f.campanha.flag(116));
        }
        assert!(!p.j.f.campanha.recrutou(14));
        assert!(!p.j.pc.salva());
    }
}
#[test]
fn refeicao_pela_mochila_sem_custo_duplo(){
    let mut p=Percurso::iniciar();
    assert!(bolsa::mudar(&mut p.j.f,38,3));
    let inicio=p.j.f.comida;
    let hora=p.j.f.minutos;
    let pos=p.cena.p;
    original::abrir_menu(&mut p.j);
    for b in [OK,OK,OK] {p.atualizar(b,DT);}
    assert_eq!(p.j.modo,Modo::Bolsa);
    assert_eq!(p.j.f.comida,inicio-1);
    assert!(p.j.pc.refeicao.is_some());
    let mut anterior=vec![];
    let filme=std::env::var_os("DW_VIDEO_REFEICAO").is_some();
    for i in 0..180 {
        if p.j.pc.refeicao.is_none(){break;}
        if filme || matches!(i,0|7|13|18|30|42){
            assert!(!p.cena.quadro(Path::new(DIR_RECURSOS),&p.mundo,&p.ilha,&mut p.t,&p.atores,&mut p.j,tecla(0),0.));
            if matches!(i,7|13|18|30|42){
                assert!(anterior!=p.cena.fundo);
                anterior=p.cena.fundo.clone();
            }
            p.t.px.copy_from_slice(&p.cena.fundo);
            p.foto(&format!("refeicao-{i:03}"));
        }
        p.atualizar(0,0.05);
    }
    assert!(p.j.pc.refeicao.is_none());
    assert_eq!(p.j.modo,Modo::Bolsa);
    assert_eq!(p.j.f.comida,inicio-1);
    assert_eq!(p.cena.p,pos);
    assert_eq!(p.j.f.minutos,hora);
    for b in [OK,OK] {p.atualizar(b,DT);}
    assert!(p.j.pc.refeicao.is_some());
    p.atualizar(OK,DT);
    assert!(p.j.pc.refeicao.is_none());
    assert_eq!(p.j.f.comida,inicio-2);
    for b in [OK,OK,VOLTAR] {p.atualizar(b,DT);}
    assert_eq!(p.j.modo,Modo::Menu);
    assert!(p.j.pc.refeicao.is_none());
    assert_eq!(p.j.f.comida,inicio-3);
}
