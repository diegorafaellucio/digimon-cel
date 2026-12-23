// Prova contínua após a segunda subida. O relógio avança em campo
// e os pedidos são atendidos com o estoque comprado na própria partida.
fn renascer_e_criar_numemon(p: &mut Percurso) {
    use crate::berco::Etapa;

    fn necessidades(p: &mut Percurso) {
        assert_eq!(p.j.modo, Modo::Atlas);
        if p.j.f.banheiro() {
            usar_no_campo(p, 32);
        }
        alimentar_greymon(p);
        if p.j.f.sono() {
            p.dormir_sem_cartao();
        }
        assert_eq!(p.j.f.criacao.erros, 0);
    }

    fn passar_tempo(p: &mut Percurso) {
        // Nunca ultrapassar uma hora cheia nem o menor prazo de banheiro
        // (12 minutos com disciplina zero) sem conferir o parceiro.
        let passo = (60. - p.j.f.minutos % 60.).clamp(DT, 10.);
        p.atualizar(0, passo);
    }

    fn foto_berco(p: &mut Percurso, nome: &str) {
        if std::env::var_os("DW_FOTOS_CAMPANHA").is_some() {
            crate::berco::desenhar(&mut p.t, &p.j, &p.atores);
            p.foto(nome);
        }
    }

    assert_eq!((p.cena.id, p.j.f.amigo), (225, 42));
    assert_eq!(p.j.f.campanha.cidade().len(), 48);
    assert_eq!(p.j.f.campanha.prosperidade(), 96);
    assert!(p.j.f.campanha.finalizou() && p.j.f.campanha.flag(256));
    assert!(p.j.f.vidas() > 0 && !p.j.pc.salva());
    usar_no_campo(p, 22);
    abrir_balcao_etemon(p);
    // Reservar a passagem de 2.000 Bits da próxima geração. O preço
    // das compras é debitado pelo balcão normal da praça.
    // Completar o estoque da viagem de Numemon antes de usar a
    // verba restante para carne. A passagem deve continuar paga
    // mesmo se Digitamamon consumir mais discos de PM.
    comprar_etemon(p, &[(0, 36, 100), (4, 12, 300)]);
    let faltam_penicos = (20 - bolsa::quantidade(&p.j.f, 32)).max(0);
    let verba = p.j.f.dinheiro - 2_000 - 300 * faltam_penicos;
    assert!(verba >= 0);
    let carne = (bolsa::quantidade(&p.j.f, 38) + verba / 50).min(99);
    comprar_etemon(p, &[(38, carne, 50), (32, 20, 300)]);
    assert!(p.j.f.dinheiro >= 2_000);
    println!("Após a compra para a segunda geração, {} carnes e {} Bits",carne,p.j.f.dinheiro);
    sair_balcao_etemon(p);
    p.andar(&[(DIR, 64.), (CIMA, 153.)]);
    p.cruzar(52, 204);
    let (geracao, vidas) = (p.j.f.geracao(), p.j.f.vidas());
    let (nivel, antes) = (
        p.j.f.campanha.nivel_treinador() as i32,
        p.j.f.criacao.atributos,
    );
    let heranca: [i32; 6] = std::array::from_fn(|i| {
        [90, 110, 10, 11, 9, 10][i] + antes[i] * nivel / 100
    });
    let aprendeu = (0..58).filter(|&k| p.j.f.sabe(k)).collect::<Vec<_>>();
    println!("Volta do cume, geração {geracao} com {vidas} vidas, nível {nivel}, dia {} hora {:.2}, {} h restantes",
        p.j.f.dia, p.j.f.minutos / 60., p.j.f.longevidade());
    for _ in 0..3000 {
        if p.j.pc.berco.is_some() { break; }
        assert_eq!((p.j.f.amigo, p.j.f.vidas()), (42, vidas));
        necessidades(p);
        if p.j.pc.berco.is_none() {
            passar_tempo(p);
        }
    }
    assert_eq!(p.j.modo, Modo::Conversa);
    assert!(p.j.pc.berco.is_some());
    assert_eq!(p.j.f.longevidade(), 0);
    let nome = p.j.f.parceiro.clone();
    let bens = |p: &Percurso| (
        p.j.f.jogador.clone(), p.j.f.dinheiro, p.j.f.comida,
        serde_json::to_value(&p.j.f.bolsa).unwrap(),
        p.j.f.ordem_itens.clone(),
    );
    let patrimonio = bens(p);
    let (mut ovo, mut manteve, mut falas) = (false, false, 0);
    let gravar = std::env::var_os("DW_VIDEO_BERCO").is_some();
    let (mut saida, mut eclosao) = (0, 0);
    for _ in 0..3600 {
        let Some(b) = p.j.pc.berco.as_ref() else { break };
        if gravar {
            let quadro = match b.etapa {
                Etapa::Saida => Some(("despedida", &mut saida)),
                Etapa::Eclosao => Some(("eclosao", &mut eclosao)),
                _ => None,
            };
            if let Some((fase, indice)) = quadro {
                foto_berco(p, &format!("video-berco-{fase}-{:04}", *indice));
                *indice += 1;
            }
        }
        let b = p.j.pc.berco.as_ref().unwrap();
        let acao = match b.etapa {
            Etapa::Saida => {
                if b.q >= 119. && b.q < 119. + 20. * DT {
                    foto_berco(p, "geracao-fim-natural");
                }
                0
            }
            Etapa::Fala => {
                if falas == 0 { foto_berco(p, "geracao-jijimon"); }
                falas += 1;
                OK
            }
            Etapa::Ovos => {
                assert_eq!(b.ovo, 0);
                assert!(!ovo);
                ovo = true;
                foto_berco(p, "geracao-ovos");
                OK
            }
            Etapa::Eclosao => {
                if b.q >= 280. && b.q < 280. + 20. * DT {
                    foto_berco(p, "geracao-nasceu");
                }
                0
            }
            Etapa::DecidirNome => {
                assert!(ovo && !manteve);
                manteve = true;
                foto_berco(p, "geracao-manter-nome");
                VOLTAR
            }
            Etapa::Nome | Etapa::ConfirmarNome => panic!("o nome anterior foi mantido"),
            Etapa::Volta => 0,
        };
        p.atualizar(acao, DT);
    }
    assert!(ovo && manteve && p.j.pc.berco.is_none());
    assert_eq!(falas, 3);
    assert_eq!(p.j.f.parceiro, nome);
    assert_eq!(p.j.f.amigo, 1);
    assert_eq!(p.j.f.geracao(), geracao + 1);
    assert_eq!(p.j.f.vidas(), 3);
    assert_eq!(p.j.f.longevidade(), 360);
    assert_eq!(p.j.f.campanha.nivel_treinador() as i32, nivel);
    assert_eq!(p.j.f.criacao.atributos, heranca);
    assert_eq!((p.j.f.pv, p.j.f.pm), (heranca[0], heranca[1]));
    assert_eq!(bens(p), patrimonio);
    assert!(aprendeu.iter().all(|&k| p.j.f.sabe(k)));
    roteiro_monte(p, (205, 1));
    p.foto("geracao-botamon");
    println!("Botamon dia {}, geração {}, nível {nivel}, herança {heranca:?}, {} Bits",
        p.j.f.dia, p.j.f.geracao(), p.j.f.dinheiro);

    // Koromon pode gerar Agumon ou Gabumon conforme os atributos herdados.
    // Em ambos, os pesos de referência dos Champions variam de 20 a 40.
    // Chegar a 52 kg tira o critério de peso (intervalo máximo de 35 a 45).
    // Sem treinar nem usar chips, os atributos de recém-nascido também
    // ficam abaixo dos mínimos das formas candidatas.
    let mut etapas = Vec::new();
    let mut viu_72 = false;
    for _ in 0..3000 {
        if p.j.f.amigo == 11 {
            break;
        }
        if p.j.modo == Modo::Atlas {
            necessidades(p);
        }
        if p.j.modo == Modo::Atlas {
            let horas = p.j.f.progresso(11).horas;
            if matches!(p.j.f.amigo, 3 | 17) && horas >= 55 {
                while p.j.f.criacao.peso < 52 {
                    let id = [40, 39, 38].into_iter()
                        .find(|&i| bolsa::quantidade(&p.j.f, i) > 0)
                        .expect("alimentos comprados na vila ou colhidos na horta");
                    let peso = p.j.f.criacao.peso;
                    usar_no_campo(p, id);
                    assert!(p.j.f.criacao.peso > peso);
                }
                if (72..96).contains(&horas) && !viu_72 {
                    let progresso = p.j.f.progresso(11);
                    assert!(progresso.ok[0] && !progresso.pronto);
                    viu_72 = true;
                    println!("Rookie {} às {} h, {} kg e atributos {:?}, nenhuma rota comum pronta",
                        p.j.f.amigo, horas, p.j.f.criacao.peso, p.j.f.criacao.atributos);
                }
            }
            passar_tempo(p);
        }
        if p.j.modo != Modo::Evoluir {
            assert_eq!(p.j.modo, Modo::Atlas);
            continue;
        }
        let de = p.j.f.amigo;
        let para = p.j.formas[p.j.escolha];
        let progresso = p.j.f.progresso(para);
        assert!(progresso.pronto, "rota {de} → {para} prematura, {}h", progresso.horas);
        let atributos = p.j.f.criacao.atributos;
        let (pv, pm) = (p.j.f.pv, p.j.f.pm);
        match (de, para) {
            (1, 2) => assert!(progresso.horas >= 6),
            (2, 3 | 17) => assert!(progresso.horas >= 24),
            (3 | 17, 11) => {
                assert!(progresso.horas >= 96 && viu_72);
                assert!(p.j.f.criacao.peso > 45);
                assert!(progresso.ok[0]);
            }
            _ => panic!("evolução inesperada {de} → {para}, {} h, {atributos:?}, {} kg",
                progresso.horas, p.j.f.criacao.peso),
        }
        assert_eq!(p.j.f.criacao.erros, 0);
        etapas.push(para);
        let vida = p.j.f.longevidade();
        p.atualizar(0, 2.5);
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.amigo, para);
        assert_eq!(p.j.f.longevidade(), vida);
        assert_eq!(p.j.f.progresso(11).horas, 0);
        assert_eq!(p.j.f.pv, pv.min(p.j.f.max));
        assert_eq!(p.j.f.pm, pm.min(p.j.f.criacao.atributos[1]));
        if para == 11 {
            assert_eq!(p.j.f.criacao.atributos, atributos.map(|v| v * 8 / 10));
        }
        println!("Evolução natural {de} → {para} às {} h, dia {} min {:.2}, {} h restantes, {:?}, {} carnes e {} penicos",
            progresso.horas, p.j.f.dia, p.j.f.minutos, p.j.f.longevidade(),
            p.j.f.criacao.atributos, p.j.f.comida, bolsa::quantidade(&p.j.f, 32));
        p.campo(0, DT);
        p.foto(match para {
            2 => "geracao-koromon",
            11 => "geracao-numemon",
            _ => "geracao-rookie",
        });
    }
    assert!(matches!(etapas.as_slice(), [2, 3 | 17, 11]));
    assert_eq!((p.j.f.geracao(), p.j.f.vidas(), p.j.f.amigo), (geracao + 1, 3, 11));
    assert_eq!(p.j.f.campanha.cidade().len(), 48);
    assert_eq!(p.j.f.campanha.prosperidade(), 96);
    assert!(p.j.f.campanha.finalizou() && p.j.f.campanha.flag(256));
    assert!(p.j.f.criados.contains(&42) && p.j.f.criados.contains(&11));
    assert!(!p.j.pc.salva());
    if let Some(dir) = std::env::var_os("DW_DIAGNOSTICO_CICLO") {
        let estado = (p.cena.id, p.cena.p, &p.j.f);
        std::fs::write(Path::new(&dir).join("apos-numemon.json"),
            serde_json::to_vec(&estado).unwrap()).unwrap();
    }
}
