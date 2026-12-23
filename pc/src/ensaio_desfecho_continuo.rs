// Teste sem cartão. A câmera do monte e as cenas do encerramento
// recebem os mesmos controles e o mesmo passo do ensaio contínuo.
fn esperar_desfecho(p: &mut Percurso) {
    use campanha::CenaDesfecho::*;
    for _ in 0..2400 {
        let Some(m) = p.j.pc.cena_desfecho.as_ref() else { return };
        let (c, i) = p.j.f.campanha.fala_desfecho().expect("fala durante a animação final");
        let q = m.q;
        let alvo = match (c, i, m.entrada) {
            (Machinedramon, 12, false) => Some((70., "fim-chegada-machinedramon")),
            (Machinedramon, 13, true) => Some((13., "fim-machinedramon-vencido")),
            (Machinedramon, 20, false) => Some((22., "fim-notebook")),
            (Machinedramon, 36, false) => Some((66., "fim-airdramon")),
            (Machinedramon, 38, false) => Some((23., "fim-embarque")),
            (Despedida, 4, false) => Some((73., "fim-festa")),
            (Despedida, 7, false) => Some((48., "fim-despedida")),
            (Digitamamon, 2, false) => Some((14., "fim-ovo")),
            (Digitamamon, 4, true) => Some((16., "fim-digitamamon-partida")),
            _ => None,
        };
        let frame = (q / (DT * 20.)).round() as usize;
        let entrada = m.entrada;
        if let Some((quadro, nome)) = alvo {
            if q <= quadro && q + DT * 20. > quadro {
                foto_de_cena(p, nome);
            }
        }
        if std::env::var_os("DW_VIDEO_DESFECHO").is_some() {
            foto_de_cena(p, &format!("video-fim-{c:?}-{i}-{entrada}-{frame:04}"));
        }
        p.atualizar(0, DT);
    }
    panic!("animação final não encerrou: {:?}", p.j.f.campanha.fala_desfecho());
}

fn pagina_desfecho(p: &mut Percurso, cena: campanha::CenaDesfecho, i: u8) {
    use campanha::CenaDesfecho::*;
    esperar_desfecho(p);
    assert_eq!(p.j.modo, Modo::Conversa);
    let c = &p.j.f.campanha;
    assert_eq!(c.fala_desfecho(), Some((cena, i)), "{} {:?}", p.cena.id, p.cena.p);
    match cena {
        Machinedramon => {
            assert!(!c.finalizou() && [6, 7, 12].into_iter().all(|n| !c.recrutou(n)));
            assert_eq!(c.prosperidade(), 86);
        }
        Digitamamon => {
            assert!(!c.flag(256) && !c.recrutou(56));
            assert_eq!(c.prosperidade(), 93);
        }
        Despedida => assert!(!p.j.pc.salva() && c.finalizou()),
        Volta => {
            assert_eq!(c.flag(43), i >= 2);
            assert_eq!(c.medalha_final(), i >= 3);
        }
    }
    let nome = match (cena, i) {
        (Machinedramon, 3) => Some("fim-analogman"),
        (Machinedramon, 12) => Some("fim-invocacao"),
        (Machinedramon, 29) => Some("fim-vozes"),
        (Machinedramon, 38) => Some("fim-resgate"),
        (Despedida, 0) => Some("fim-jijimon"),
        (Volta, 0) => Some("fim-volta"),
        (Volta, 3) => Some("fim-medalha"),
        (Volta, 4) => Some("fim-carta"),
        (Digitamamon, 1) => Some("fim-ovo-cume"),
        (Digitamamon, 4) => Some("fim-digitamamon-cidade"),
        _ => None,
    };
    if let Some(nome) = nome {
        foto_de_cena(p, nome);
    }
    assert!(!p.j.pc.salva());
    p.atualizar(OK, DT);
    esperar_desfecho(p);
}

fn recrutar_trio_do_monte(p: &mut Percurso) {
    use campanha::CenaDesfecho::{Despedida, Machinedramon, Volta};
    use campanha::CenaMonte::MetalGreymon;
    assert_eq!((p.cena.id, p.j.f.amigo), (254, 42));
    assert!(p.j.f.campanha.flag(254) && !p.j.f.campanha.flag(326));
    assert_eq!(p.j.f.campanha.prosperidade(), 86);
    assert!(!p.j.pc.salva());
    cuidar_etemon(p);

    // Contra os três adversários do topo, Megalo Spark tem afinidade
    // 45/30. Tirar Dynamite Kick pelo painel sem apagar a aprendizagem.
    let lista = crate::combate::aprendidos(&p.j);
    assert_eq!(p.j.f.equipados, [44, 11]);
    original::abrir_menu(&mut p.j);
    for b in [DIR, OK, DIR] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.pc.tela, Pagina::Digimon);
    assert_eq!(p.j.pc.aba, 1);
    let indice = lista.iter().position(|g| g.0 == 44).unwrap();
    for _ in 0..lista.len() {
        if p.j.escolha == indice { break; }
        p.atualizar(BAIXO, DT);
    }
    assert_eq!(p.j.escolha, indice);
    p.atualizar(OK, DT);
    assert_eq!(p.j.f.equipados, [11]);
    for b in [VOLTAR, 0, VOLTAR] {
        p.atualizar(b, DT);
    }
    assert_eq!(p.j.modo, Modo::Atlas);

    p.andar(&[(BAIXO, 246.), (ESQ, 242.), (CIMA, 316.)]);
    p.cruzar(51, 222);
    p.andar(&[(CIMA, 570.)]);
    assert_eq!(p.ilha.area(222).unwrap().celula(p.cena.p.0, p.cena.p.1), 53);
    for i in 0..=10 {
        esperar_monte(p);
        assert_eq!(p.j.f.campanha.fala_monte(), Some((MetalGreymon, i)));
        assert!(!p.j.f.campanha.flag(326));
        if matches!(i, 2 | 10) {
            foto_de_cena(p, if i == 2 { "monte-metalgreymon" } else { "monte-metalgreymon-liberto" });
        }
        p.atualizar(OK, DT);
        if i == 10 {
            for _ in 0..90 {
                if p.j.pc.cena_monte.is_none() { break; }
                quadro_do_monte(p);
            }
            if p.j.pc.cena_monte.is_some() {
                foto_de_cena(p, "monte-metalgreymon-partida");
            }
        }
        esperar_monte(p);
        if i == 6 {
            duelo_monte(p, 136, 8600, 6200, "metalgreymon");
        }
    }
    assert!(p.j.f.campanha.flag(326));
    assert!([6, 7, 12].into_iter().all(|id| !p.j.f.campanha.recrutou(id)));
    cuidar_etemon(p);
    p.andar(&[(CIMA, 140.)]);
    p.foto("monte-portal-cume");
    let h = p.j.f.campanha.prosperidade();
    println!("Antes de Machinedramon, retorno à loja com {} curas e {} discos, dia {} min {:.2}",
        bolsa::quantidade(&p.j.f,0),bolsa::quantidade(&p.j.f,4),p.j.f.dia,p.j.f.minutos);
    if let Some(dir)=std::env::var_os("DW_DIAGNOSTICO_CICLO") {
        let estado=(p.cena.id,p.cena.p,&p.j.f);
        std::fs::write(Path::new(&dir).join("apos-metalgreymon.json"),serde_json::to_vec(&estado).unwrap()).unwrap();
    }
    usar_no_campo(p,22);
    voltar_a_arena(p);
    assert_eq!(p.j.f.campanha.prosperidade(), h);
    assert!(!p.j.f.campanha.finalizou());
    assert!(p.j.f.campanha.flag(326));
    p.andar(&[(CIMA, 225.)]);
    assert_eq!(p.ilha.area(225).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    for i in 0..=12 {
        pagina_desfecho(p, Machinedramon, i);
    }
    duelo_monte(p, 115, 9400, 9999, "machinedramon");
    for i in 13..=41 {
        pagina_desfecho(p, Machinedramon, i);
    }
    let c = &p.j.f.campanha;
    assert!(c.finalizou() && [6, 7, 12].into_iter().all(|id| c.recrutou(id)));
    assert_eq!((c.cidade().len(), c.prosperidade()), (47, 93));
    assert!(!c.recrutou(56) && !c.medalha_final());
    let nivel = c.nivel_treinador();
    let cartas = |p: &Percurso| serde_json::to_value(&p.j.f.campanha).unwrap()["album"]["copias"][65]
        .as_u64().unwrap_or_default();
    let antes = cartas(p);
    roteiro_monte(p, (237, 0));
    for i in 0..=7 {
        pagina_desfecho(p, Despedida, i);
    }
    // Continue pelo título preservando os danos, gastos e o relógio
    // da luta. O quadro que abre o segundo filme avança só uma fração.
    let vida = (p.j.f.pv, p.j.f.pm);
    let itens = |p: &Percurso| (p.j.f.dinheiro, bolsa::quantidade(&p.j.f, 0), bolsa::quantidade(&p.j.f, 4));
    let saldo = itens(p);
    let tempo = (p.j.f.dia, p.j.f.minutos);
    continuar_sem_cartao(p);
    assert_eq!((p.j.f.pv, p.j.f.pm), vida);
    assert_eq!(itens(p), saldo);
    assert_eq!(p.j.f.dia, tempo.0);
    assert!((p.j.f.minutos - tempo.1).abs() < 0.5);
    assert_eq!(p.j.f.equipados, [11]);
    for i in 0..=4 {
        if i == 2 && nivel == 10 {
            continue;
        }
        pagina_desfecho(p, Volta, i);
    }
    let c = &p.j.f.campanha;
    assert!(c.flag(43) && c.medalha_final());
    assert_eq!(c.nivel_treinador(), (nivel + 1).min(10));
    assert_eq!(cartas(p), (antes + 1).min(9));
    assert_eq!(p.j.modo, Modo::Atlas);
    p.campo(0, DT);
    cuidar_etemon(p);
    assert_eq!(p.j.f.campanha.prosperidade(), 93);
    assert!(!p.j.pc.salva());
    println!("Desfecho, 47 moradores e 93 de prosperidade. {} Bits.", p.j.f.dinheiro);
    situacao_do_treino(p);
}

// O ensaio contínuo foi iniciado sem cartão. Continuar pelo próprio
// título usa o retorno em memória do jogo. Não gravar nem reler arquivo.
fn continuar_sem_cartao(p: &mut Percurso) {
    use campanha::CenaDesfecho::{Despedida, Volta};
    assert_eq!(p.j.f.campanha.fala_desfecho(), Some((Despedida, 9)));
    assert_eq!(p.j.modo, Modo::Conversa);
    assert!(!p.j.pc.salva());
    p.atualizar(COMPARAR, DT);
    assert_eq!(p.j.modo, Modo::Titulo);
    assert_eq!(p.j.pc.tela, Pagina::Principal);
    assert_eq!(p.j.escolha, 1);
    p.j.atualizar(tecla(OK), DT, &mut p.som, &p.mundo);
    assert_eq!(p.j.modo, Modo::Campo);
    assert!(!p.j.pc.salva());
    let (id, pos) = p.j.f.exploracao.take().expect("Continuação no título");
    assert_eq!(id, 204);
    let a = p.ilha.area(id).unwrap();
    assert!(crate::colisao::distancia(pos, a.spawn(9).unwrap()) < 0.01);
    p.cena = Passeio::abrir(Path::new(DIR_RECURSOS), &p.mundo, a, Some(pos)).unwrap();
    p.j.veio = Modo::Campo;
    p.j.modo = Modo::Atlas;
    // Na retomada, esperar a abertura da tela antes do evento automático.
    for _ in 0..10 {
        p.campo(0, DT);
        if p.j.modo != Modo::Atlas { break; }
    }
    assert_eq!(p.j.f.campanha.fala_desfecho(), Some((Volta, 5)));
    assert!(!p.j.f.campanha.flag(43));
    p.atualizar(COMPARAR, DT);
    esperar_desfecho(p);
    assert_eq!(p.j.f.campanha.fala_desfecho(), Some((Volta, 0)));
}

// Identifica o ponto do MAP, não apenas a espécie. Dois atores iguais
// podem ter participado do duelo anterior ou continuar no caminho.
fn guarda_do_monte(p: &Percurso, id: u32, pos: (f32, f32)) -> bool {
    let area = p.cena.id;
    p.j.elenco
        .em(area, p.j.f.minutos as u32 / 60)
        .into_iter()
        .find(|n| n.id == id && n.p == pos)
        .unwrap_or_else(|| panic!("faltou #{id} em {area} {pos:?}"))
        .disponivel(area, &p.j.f.derrotou)
}

// Reentrada pelo percurso normal. A opção Last Battle de TWNA01/54
// pertence ao menu de depuração do disco e não faz parte desta rota.
// Após a saída de MetalGreymon, o roteiro não o recria. Podemos
// comprar provisões e refazer o caminho antes ou depois do resgate.
fn voltar_a_arena(p:&mut Percurso) {
    fn abrir_caminho(p: &mut Percurso, id: u32, origem: (f32, f32), nome: &str) {
        if !guarda_do_monte(p, id, origem) {
            return; // reforço já derrotado na luta anterior
        }
        let a = p.cena.id;
        let distancia = crate::colisao::distancia(p.cena.p, origem);
        let raio = crate::colisao::separacao(0, id);
        assert!((raio..(raio + 21.).max(48.)).contains(&distancia));
        let saldo = p.j.f.dinheiro;
        p.campo(OK, DT);
        p.campo(0, DT);
        let l = p.j.luta.as_ref().unwrap_or_else(|| panic!("faltou luta {nome} em {:?}", p.cena.p));
        let grupo = l.oponentes().iter().map(|r| (r.id, r.max)).collect::<Vec<_>>();
        assert_eq!(grupo[0].0, id);
        assert!((1..=3).contains(&grupo.len()));
        // As adesões de aliados vêm da formação normal do campo.
        let premio = grupo.iter().map(|&(ator, pv)| match (a, ator, pv) {
            (247, 88, 4200) => 1900,
            (247 | 254, 85, 3800) => 1300,
            (254, 105, 3600) => 1400,
            _ => panic!("ficha inesperada de {nome} em {a}: {ator} com {pv} PV"),
        }).sum::<i32>();
        p.foto(&format!("cume-{nome}"));
        combate_com_curas(p);
        let l = p.j.luta.as_ref().unwrap();
        println!("Retorno ao cume em {a} {:?}, rivais {grupo:?}, fase {}, {} PV, {} PM, {} curas, {} discos, dia {} min {:.2}",
            p.cena.p, l.fase, p.j.f.pv, p.j.f.pm, bolsa::quantidade(&p.j.f, 0),
            bolsa::quantidade(&p.j.f, 4), p.j.f.dia, p.j.f.minutos);
        assert_eq!(l.fase, 3);
        assert!(l.oponentes().iter().all(|r| r.pv == 0));
        assert_eq!(p.j.f.dinheiro - saldo, premio);
        p.atualizar(OK, DT);
        assert!(p.j.luta.is_none());
        p.campo(0, DT);
        assert_eq!((p.j.modo, p.cena.id), (Modo::Atlas, a));
        assert!(!guarda_do_monte(p, id, origem));
        cuidar_etemon(p);
    }

    abrir_balcao_etemon(p);
    let saldo = p.j.f.dinheiro;
    let retorno=p.j.f.campanha.finalizou();
    // Na volta, separar o valor que falta para a sexta cura média.
    // As três curas pequenas a menos liberam 300 Bits da ficha.
    let pequenas=if retorno {96} else {99};
    comprar_etemon(p, &[(22, 2, 300), (32, 3, 300), (0, pequenas, 100), (4, if retorno { 18 } else { 26 }, 300)]);
    if retorno {
        comprar_etemon(p, &[(16, 5, 500), (15, 6, 500), (17, 3, 500)]);
    }
    // A resistência do parceiro depende do treinamento anterior à evolução.
    // Reservar curas médias para o fim das duas lutas no cume.
    let preco = p.j.itens.preco(1);
    if bolsa::lista(&p.j).contains(&1) && preco>0 {
        let meta=(bolsa::quantidade(&p.j.f,1)+p.j.f.dinheiro/preco).min(if p.j.f.campanha.finalizou() {20} else {12});
        comprar_etemon(p,&[(1,meta,preco)]);
    }
    println!("Reserva para o cume, {} curas médias",bolsa::quantidade(&p.j.f,1));
    println!("Retorno ao cume: gastou {} dos {} Bits na loja.", saldo - p.j.f.dinheiro, saldo);
    sair_balcao_etemon(p);
    p.andar(&[(DIR, 64.), (CIMA, 153.)]);
    p.cruzar(52, 204);
    p.andar(&[
        (ESQ, 64.), (CIMA, 228.), (DIR, 110.), (CIMA, 144.),
        (ESQ, 104.), (CIMA, 160.), (DIR, 180.),
    ]);
    let a = p.ilha.area(204).unwrap();
    assert!(p.j.f.campanha.passagem_monte(a.grade(p.cena.p.0, p.cena.p.1)));
    p.foto("cume-volta-cachoeira");
    p.campo(OK, DT);
    p.campo(0, 0.26);
    p.campo(0, 0.26);
    assert_eq!(p.cena.id, 166);
    primeiro_ao_sexto(p);

    // MGEN06. Sem Devimon, os dois Vermilimon e os três Piddomon
    // ocupam novamente a ponte. Passar por baixo do grupo da direita.
    p.andar(&[(DIR, 38.)]);
    abrir_caminho(p, 88, (210.293, 102.583), "vermilimon");
    p.andar(&[
        (BAIXO, 16.), (DIR, 64.), (BAIXO, 16.), (DIR, 104.),
        (CIMA, 12.), (DIR, 172.),
    ]);
    abrir_caminho(p, 85, (550.38, 112.174), "piddomon");
    // O segundo X precisa estar a mais de 44 px de um eventual prêmio.
    p.andar(&[(DIR, 68.), (BAIXO, 41.)]);
    abrir_caminho(p, 85, (604.379, 142.206), "piddomon-sul");
    p.andar(&[(DIR, 276.)]);
    p.cruzar(51, 248);
    setimo_ao_decimo(p);

    // MGEN10. O grupo voltou depois da visita anterior. O trajeto
    // contorna o miolo da sala, a leste e depois pelo canto sul.
    p.andar(&[(BAIXO, 44.)]);
    abrir_caminho(p, 85, (646.659, 257.273), "piddomon-leste");
    p.andar(&[(BAIXO, 80.), (DIR, 16.), (BAIXO, 136.), (ESQ, 492.), (CIMA, 312.)]);
    p.cruzar(51, 222);
    p.andar(&[(CIMA, 570.)]);
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.f.campanha.fala_monte().is_none());
    p.andar(&[(CIMA, 140.)]);
    p.cruzar(52, 225);
    descansar_na_arena(p);
}

fn descansar_na_arena(p:&mut Percurso) {
    // Na volta ao cume Etemon pode pedir descanso antes da arena.
    // Cuidar pelo menu, sem adiantar o relógio ou trocar atributos no teste.
    if p.j.f.sono() {
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        let antes = (p.j.f.dia,p.j.f.minutos);
        p.foto("cume-hora-de-dormir");
        p.dormir_sem_cartao();
        println!("Na entrada da arena, repouso de {:?} a {:?}.",antes,(p.j.f.dia,p.j.f.minutos));
        assert_eq!(p.cena.id,225);
    }
    cuidar_etemon(p);
}

fn recrutar_digitamamon(p: &mut Percurso) {
    use campanha::CenaDesfecho::Digitamamon;

    let c = &p.j.f.campanha;
    assert!(c.finalizou() && c.flag(43) && c.medalha_final());
    assert_eq!((c.cidade().len(), c.prosperidade()), (47, 93));
    assert!(!c.flag(256) && !c.recrutou(56));
    assert_eq!(p.cena.id, 204);
    assert!(!p.j.pc.salva());
    cuidar_etemon(p);
    // Rua da vila, praça, compras com os prêmios dos confrontos anteriores.
    let (x, y) = p.cena.p;
    p.andar(&[(BAIXO, 617. - y), (DIR, 452. - x)]);
    voltar_a_arena(p);
    p.campo(0, 1.);
    p.andar(&[(CIMA, 225.)]);
    assert_eq!(p.ilha.area(225).unwrap().celula(p.cena.p.0, p.cena.p.1), 51);
    for i in 0..=3 {
        pagina_desfecho(p, Digitamamon, i);
    }
    duelo_monte(p, 174, 9999, 9999, "digitamamon");
    assert!(!p.j.f.campanha.flag(256));
    pagina_desfecho(p, Digitamamon, 4);
    let c = &p.j.f.campanha;
    assert!(c.flag(256) && c.recrutou(56));
    assert_eq!((c.cidade().len(), c.prosperidade()), (48, 96));
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(!p.j.pc.salva());
    println!("Digitamamon, {} moradores, {} de prosperidade e {} Bits.",
        c.cidade().len(), c.prosperidade(), p.j.f.dinheiro);
    situacao_do_treino(p);
}
