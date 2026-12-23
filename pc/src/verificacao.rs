use super::*;
pub fn executar(dir: &Path, m: &Mundo, a: &Atores, t: &mut Tela) {
    let dst = dir.parent().unwrap().join("testes");
    fs::create_dir_all(&dst).unwrap();
    let save = dir.parent().unwrap().join("progresso.json");
    if save.is_file() {
        let bytes = fs::read(&save).unwrap();
        let mut continuar = Jogo::novo(dir, save.clone());
        assert!(continuar.salvo, "Save incompatível com a versão do PC");
        continuar.iniciar(true);
        assert_eq!(fs::read(&save).unwrap(), bytes);
        fs::write(
            dst.join("compatibilidade.txt"),
            "Continuar leu o progresso existente. Arquivo idêntico ao final da leitura.",
        )
        .unwrap();
    }
    let mut j = Jogo::novo(dir, dst.join("exemplo-sem-save.json"));
    let mut s = Som::silencioso();
    let mut w = Janela::nova(false);
    let _ = w.entrada();
    let mut atlas = Atlas::novo(dir);
    let foto = |j: &Jogo, t: &mut Tela, nome: &str| {
        interface::desenhar(t, j, a, m);
        w.apresentar(&t.px);
        t.salvar(&dst.join(format!("{nome}.png")));
    };
    assert_eq!(j.lista.len(), 176);
    foto(&j, t, "abertura");
    let botao = |b| Teclas {
        pressionadas: b,
        novas: b,
        ..Default::default()
    };
    for (aparelho, dia) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut novo = Jogo::novo(dir, dst.join("exemplo-sem-save.json"));
        novo.atualizar(botao(OK), 0.02, &mut s, m);
        if !aparelho {
            novo.atualizar(botao(DIR), 0.02, &mut s, m);
        }
        novo.atualizar(botao(OK), 0.02, &mut s, m);
        if !dia {
            novo.atualizar(botao(DIR), 0.02, &mut s, m);
        }
        if aparelho && dia {
            foto(&novo, t, "perguntas")
        }
        novo.atualizar(botao(OK), 0.02, &mut s, m);
        if aparelho && !dia {
            foto(&novo, t, "gabumon")
        }
        novo.atualizar(botao(OK), 0.02, &mut s, m);
        assert_eq!(novo.f.amigo, if dia { 3 } else { 17 });
        assert_eq!(novo.modo, Modo::Campo);
    }
    for i in 0..paisagem::ARQS.len() {
        m.aguardar(i);
        assert!(m.obter(i).is_some());
    }
    roteiro::validar(dir, m);
    crate::ensaio::executar(dir, m, a, t, &dst);
    j.iniciar(false);
    j.viagem = None;
    j.dura = 0.;
    j.ang = 0.67;
    foto(&j, t, "vila");
    let perf = |j: &Jogo, t: &mut Tela| {
        let h = Instant::now();
        for _ in 0..12 {
            interface::desenhar(t, j, a, m)
        }
        h.elapsed().as_secs_f32() * 1000. / 12.
    };
    let campo = perf(&j, t);
    j.modo = Modo::Menu;
    foto(&j, t, "menu");
    j.modo = Modo::Guia;
    foto(&j, t, "rotas");
    j.modo = Modo::Campo;
    j.situar(0, (379., 251.));
    foto(&j, t, "atras-da-casa");
    j.situar(1, (336., 229.));
    j.trava = 0.;
    let x = Teclas {
        novas: OK,
        pressionadas: OK,
        ..Default::default()
    };
    j.atualizar(x, 0.016, &mut s, m);
    assert_eq!(j.modo, Modo::Conversa);
    foto(&j, t, "jijimon");
    j.atualizar(x, 0.016, &mut s, m);
    j.situar(4, (435., 505.));
    j.trava = 0.;
    j.atualizar(x, 0.016, &mut s, m);
    assert_eq!(j.modo, Modo::Batalha);
    foto(&j, t, "batalha");
    let luta = perf(&j, t);
    j.luta = None;
    j.modo = Modo::Visor;
    for id in [3, 5, 38, 79, 146] {
        j.escolha = j.lista.iter().position(|q| q.0 == id).unwrap();
        foto(&j, t, &format!("visor-{id}"));
        j.comparar = true;
        foto(&j, t, &format!("porte-{id}"));
        j.comparar = false;
    }
    let v = perf(&j, t);
    j.escolha = j.lista.iter().position(|q| q.0 == 3).unwrap();
    for i in 1..=crate::ficha::PAGINAS {
        j.atualizar(
            Teclas {
                novas: GUIA,
                ..Default::default()
            },
            0.016,
            &mut s,
            m,
        );
        assert_eq!(j.pagina, i);
        foto(&j, t, &format!("ficha-{i}"));
    }
    j.f.xp = 40;
    j.modo = Modo::Menu;
    j.escolha = 5;
    j.atualizar(x, 0.016, &mut s, m);
    assert_eq!(j.modo, Modo::Evoluir);
    assert_eq!(j.formas[0], 5);
    foto(&j, t, "evoluir");
    j.atualizar(x, 0.016, &mut s, m);
    assert_eq!(j.efeito, 0.);
    j.dura = 0.;
    j.f.criacao.atributos = [2200, 2000, 201, 220, 259, 254];
    j.f.criacao.peso = 30;
    for _ in 0..4 {
        j.f.descansar();
        j.f.minutos = 420.;
        j.f.dia += 1
    }
    j.f.criacao.peso = 30;
    j.f.criacao.disciplina = 99;
    j.f.criacao.erros = 0;
    assert!(j.f.progresso(5).pronto);
    j.atualizar(x, 0.016, &mut s, m);
    for i in 0..50 {
        j.atualizar(Teclas::default(), 0.05, &mut s, m);
        if i == 34 {
            foto(&j, t, "evolucao")
        }
    }
    assert_eq!(j.f.amigo, 5);
    j.iniciar(false);
    j.viagem = None;
    j.dura = 0.;
    j.modo = Modo::Campo;
    for (i, p) in [
        (0, (226., 415.)),
        (1, (85., 452.)),
        (2, (303., 212.)),
        (3, (437., 192.)),
        (4, (520., 465.)),
    ] {
        j.situar(if i < 3 { 0 } else { 3 }, p);
        j.trava = 0.;
        foto(&j, t, &format!("ponto-{i}"));
        if i < 3 {
            j.atualizar(x, 0.016, &mut s, m);
            foto(&j, t, &format!("servico-{i}"));
            j.modo = Modo::Campo;
        }
    }
    fs::write(dst.join("desempenho.txt"),format!("Média de 12 quadros CPU, sem cópia para a janela. Campo {campo:.2} ms, batalha {luta:.2} ms, visor {v:.2} ms.")).unwrap();
    j.modo = Modo::Campo;
    for (i, p) in [(1, (530., 453.)), (4, (407., 180.)), (3, (140., 551.))] {
        j.situar(3, p);
        j.trava = 0.;
        j.atualizar(x, 0.016, &mut s, m);
        assert_eq!(j.proximo, i + 1);
        j.dura = 1.4;
        foto(&j, t, &format!("treinar-{i}"));
        j.proximo = 0;
        j.dura = 0.;
    }
    for i in [8, 9] {
        j.situar(i, (206., 265.));
        foto(&j, t, &format!("desfiladeiro-{i}"))
    }
    j.viagem = Some(jogo::Viagem {
        t: 0.30,
        d: 0,
        alvo: mapas::INICIO,
        mudou: false,
    });
    interface::desenhar(t, &j, a, m);
    assert!(t.px.iter().all(|c| *c == 0x061426));
    j.viagem = None;
    interface::desenhar(t, &j, a, m);
    let normal = t.px.clone();
    t.z.fill(250.);
    t.px.fill(0xaa1122);
    interface::desenhar(t, &j, a, m);
    assert_eq!(normal, t.px);
    assert!(!atlas.quadro(t, m, Teclas::default(), 0.016));
    t.salvar(&dst.join("atlas.png"));
    let ilha = Ilha::nova(dir);
    let mut qt = 0;
    let mut catalogo = String::from("id\tcodigo\tnome\tvisual\tmalha\tsaidas\tdesde_cidade\n");
    let mut alcancaveis = std::collections::BTreeSet::new();
    let mut visitar = vec![204];
    while let Some(id) = visitar.pop() {
        if alcancaveis.insert(id) {
            visitar.extend(ilha.area(id).unwrap().saidas.iter().map(|p| p.destino));
        }
    }
    let mut com_malha = 0;
    let mut terrenos = 0;
    let mut com_saidas = 0;
    for a in ilha.areas() {
        let (tipo, arquivo) = if let Some(i) = atlas::indice_malha(&a.codigo) {
            let sup = m.obter(i).expect("Malha não carregada");
            assert_eq!(
                (sup.w, sup.h),
                (4 * a.largura, 4 * a.altura),
                "{}",
                a.codigo
            );
            if paisagem::variante_praca(&a.codigo).is_some() || paisagem::variante_vila(&a.codigo).is_some(){
                // Usar o mesmo enquadramento para comparar a vila e a praça em cada etapa.
                let anterior=a.superficie(dir).expect("Terreno anterior da cidade");
                for (arquivo,plano) in [(format!("{}-antes",a.codigo),&anterior),
                    (format!("passeio-{}",a.codigo),sup)] {
                    let destino=fs::File::create(dst.join(format!("{arquivo}.png"))).unwrap();
                    let mut png=png::Encoder::new(std::io::BufWriter::new(destino),(plano.w/2) as u32,(plano.h/2) as u32);
                    png.set_color(png::ColorType::Rgb);
                    png.set_depth(png::BitDepth::Eight);
                    let mut dados=Vec::with_capacity(plano.w*plano.h*3/4);
                    for y in (0..plano.h).step_by(2) {
                        for x in (0..plano.w).step_by(2) {
                            let i=y*plano.w+x;
                            let a=crate::tela::lerp(plano.pixels[i],plano.pixels[i+1],128);
                            let b=crate::tela::lerp(plano.pixels[i+plano.w],plano.pixels[i+plano.w+1],128);
                            let c=crate::tela::lerp(a,b,128);
                            dados.extend_from_slice(&[(c>>16) as u8,(c>>8) as u8,c as u8]);
                        }
                    }
                    let mut gravar=png.write_header().unwrap();
                    gravar.write_image_data(&dados).unwrap();
                    gravar.finish().unwrap();
                }
            }
            com_malha += 1;
            (
                if i >= paisagem::ARQS.len() || matches!(a.codigo.as_str(), "TOPN01" | "TEND01") {
                    "compartilhada"
                } else {
                    "própria"
                },
                paisagem::ARQS.get(i).copied().unwrap_or(match a.id {
                    168..=173=>"city", 174..=179=>"despedida", _=>"hub"
                }),
            )
        } else if dir
            .join("terrenos")
            .join(format!("{}.mesh", a.codigo))
            .is_file()
        {
            terrenos += 1;
            ("terreno", a.codigo.as_str())
        } else {
            ("relevo", "")
        };
        if !a.saidas.is_empty() {
            com_saidas += 1;
        }
        catalogo.push_str(&format!(
            "{}\t{}\t{}\t{tipo}\t{arquivo}\t{}\t{}\n",
            a.id,
            a.codigo,
            atlas::nome(&a.codigo),
            a.saidas.len(),
            if alcancaveis.contains(&a.id) {
                "sim"
            } else {
                "não"
            }
        ));
        let p = a.inicio();
        assert!(a.livre(p.0, p.1), "Ponto inicial de {}", a.codigo);
        for i in 0..10 {
            if let Some((x, y)) = a.spawn(i) {
                assert!(a.livre(x, y))
            }
        }
        for e in &a.saidas {
            let b = ilha.area(e.destino).unwrap();
            assert!(b.livre(e.chegada.0, e.chegada.1));
            qt += 1;
        }
    }
    assert_eq!(ilha.areas().len(), 242);
    assert!(qt >= 300);
    let total = ilha.areas().len();
    let faltam = total - com_malha;
    let pendente = format!("{:.1}", faltam as f64 * 100. / total as f64).replace('.', ",");
    fs::write(dst.join("cenarios.tsv"), &catalogo).unwrap();
    let regioes = serde_json::to_string(&atlas::REGIOES).unwrap();
    let dados = serde_json::to_string(&catalogo).unwrap();
    fs::write(
        dst.join("cenarios.js"),
        format!("window.ilhaPC = {{regioes:{regioes},tabela:{dados}}};\n"),
    )
    .unwrap();
    fs::write(dst.join("progresso.txt"),format!(
        "Cenários da ilha\n{total} entradas no Atlas\n{} malhas modeladas individualmente\nUso de malha compartilhada em {} mapas\n{terrenos} terrenos gerados por programa com textura projetada\n{} áreas somente em relevo\n{faltam} cenários que ainda usam terreno automático ou relevo ({pendente}%)\n{com_saidas} áreas com saídas\n{} áreas sem saídas\n{qt} ligações direcionadas\n{} áreas ligadas à cidade pela rede de passagens\n\nO percentual mede o uso de malhas próprias e compartilhadas. Campanha, personagens e mecânicas são trabalhos separados.\n",
        paisagem::ARQS.len(), com_malha - paisagem::ARQS.len(),faltam-terrenos, total-com_saidas, alcancaveis.len())).unwrap();
    j.modo = Modo::Atlas;
    j.f.amigo = 3;
    let cidade = ilha.por_codigo("TWNA01").unwrap();
    let perto = cidade.saidas.iter().find(|e| e.destino == 218).unwrap();
    let mut livre = Passeio::abrir(dir, m, cidade, Some((perto.x, perto.y))).unwrap();
    for i in 0..25 {
        let k = if i == 11 { x } else { Teclas::default() };
        assert!(!livre.quadro(dir, m, &ilha, t, a, &mut j, k, 0.05));
    }
    assert_eq!(livre.id, 218);
    let clareira = ilha.por_codigo("TROP02").unwrap();
    let porta = (250., 173.);
    assert!(clareira.livre(porta.0, porta.1));
    let mut selva = Passeio::abrir(dir, m, clareira, Some(porta)).unwrap();
    for _ in 0..9 {
        selva.quadro(dir, m, &ilha, t, a, &mut j, Teclas::default(), 0.05);
    }
    t.salvar(&dst.join("banheiro-selva.png"));
    selva.quadro(dir, m, &ilha, t, a, &mut j, x, 0.05);
    assert_eq!(j.modo, Modo::Conversa);
    assert_eq!(j.autor, "Banheiro");
    j.modo = Modo::Atlas;
    j.f.amigo = 38;
    // Para o comparativo, o mesmo Passeio recorre à superfície anterior do
    // Atlas quando não há malhas individuais no diretório de terrenos.
    let anteriores = Mundo::novo(&dir.join("terrenos"));
    for cod in [
        "FRZL01", "TROP01", "FRZL02", "TROP02", "FACT01", "MAYO01_2", "TUNN01", "GCAN01",
        "MGEN01", "MGEN02", "MGEN03", "MGEN04", "MGEN05", "MGEN06", "MGEN07", "MGEN08",
        "MGEN09", "MGEN10", "MGEN11", "MGEN12", "MGEN13", "MGEN14", "MGEN15", "MGEN16",
        "MGEN17", "MGEN98", "MGEN99", "ROOM11",
        "ROOM10", "ROOM02", "ROOM12", "ROOM13", "ROOM19", "ROOM05A", "ROOM05B", "ROOM20", "TEND01", "TEND02",
        "TROP03", "TROP04", "TROP06", "TWNB01", "ROOM04", "TROP00", "TROP05", "MIHA05", "TUNN06",
        "TUNN08", "TUNN09", "TUNN04", "TUNN05", "TUNN07", "ROOM14", "TUNN02", "TUNN10", "GOMI01",
        "GOMI02", "GKYO01", "GKYO02", "OMOC01", "OMOC02", "OMOC03", "OMOC04", "OMOC05", "OMOC06",
        "OMOC07", "OMOC08", "GCAN11", "MIST01", "MIST02", "MIST03", "MIST04", "MIST05", "MIST06",
        "MIST07", "STIC01", "STIC02", "YAKA02", "YAKA11A", "YAKA11B", "YAKA12", "YAKA13", "YAKA14",
        "YAKA15", "YAKA16", "YAKA17", "YAKA18", "YAKA22", "YAKA23", "YAKA24", "YAKA25", "YAKA26",
        "CHKA01", "SAIB01", "SAIB02", "SAIB03", "BETL01", "BETL02", "BETL03", "BETL04", "FRZL03",
        "FRZL04", "FRZL05", "FRZL06", "FRZL07", "FRZL08", "FRZL12", "FRZL13", "FRZL14", "FRZL15",
        "FRZL18", "ICSA01", "ICSA02", "ICSA03", "ICSA04", "ICSA05", "ICSA06", "ICSA07", "ICSA08",
        "KODA00", "KODA01", "KODA02", "KODA03", "KODA04", "KODA05", "KODA06", "KODA07", "KODA08",
        "MIHA00", "MIHA01", "MIHA02", "MIHA03", "MIHA04A", "MIHA04B", "MIHA06", "MAYO04A",
        "MAYO04B", "MAYO05", "MAYO06", "MAYO11", "MAYO10", "MAYO08A", "MAYO08B", "DGHA01",
        "DGHA02", "GIAS00", "GIAS02", "GIAS03", "GIAS04", "GIAS07", "GIAS08", "GIAS09", "LEOM01",
        "LEOM02", "GCAN03", "GCAN06", "GCAN07", "GCAN08_1", "GCAN08_2", "GCAN09", "GCAN10",
        "GCAN02", "GCAN04", "GCAN04_2", "GCAN05", "OGRE00", "OGRE01", "OGRE02", "OGRE03", "OGRE04",
        "OGRE10", "OGRE11", "FRZL16", "FRZL17", "FACT02", "FACT03", "FACT04", "FACT05", "FACT06",
        "FACT07", "FACT08A", "FACT08B", "FACT09", "FACT10", "FACT11A", "FACT11B", "GIAS01",
        "GIAS06A", "GIAS06B", "ROOM06", "ROOM07", "GIAS05", "TUNN07_2", "TUNN07_3", "TUNN08_2",
        "TUNN08_3", "TUNN03_2", "TUNN03",
    ] {
        if let Some(area) = ilha.por_codigo(cod) {
            let original = j.f.amigo;
            if cod.starts_with("OMOC")
                || cod.starts_with("MIST")
                || cod.starts_with("STIC")
                || cod.starts_with("YAKA")
                || cod.starts_with("SAIB")
                || cod.starts_with("MGEN")
                || matches!(cod, "ROOM11" | "ROOM10" | "ROOM02" | "ROOM12" | "ROOM13" | "ROOM19" | "ROOM05A" | "ROOM05B" | "ROOM20" | "TEND01" | "TEND02")
                || cod == "CHKA01"
                || cod == "GCAN11"
            {
                j.f.amigo = 9
            }
            if matches!(cod,"ROOM05A"|"ROOM05B"|"ROOM20") {
                let mut antigo=Passeio::abrir(dir,&anteriores,area,None).unwrap();
                for _ in 0..9 {
                    antigo.quadro(dir,&anteriores,&ilha,t,a,&mut j,Teclas::default(),0.05);
                }
                t.salvar(&dst.join(format!("{cod}-antes.png")));
            }
            let mut livre = Passeio::abrir(dir, m, area, None).unwrap();
            for _ in 0..9 {
                livre.quadro(dir, m, &ilha, t, a, &mut j, Teclas::default(), 0.05);
            }
            t.salvar(&dst.join(format!("passeio-{cod}.png")));
            j.f.amigo = original;
            if cod == "TROP01" {
                livre.quadro(
                    dir,
                    m,
                    &ilha,
                    t,
                    a,
                    &mut j,
                    Teclas {
                        novas: GUIA,
                        ..Default::default()
                    },
                    0.05,
                );
                t.salvar(&dst.join("guia-do-passeio.png"))
            }
        }
    }
    j.f.amigo = 3;
    j.preparar(true);
    let local = ilha.area(109).unwrap();
    let n = j
        .elenco
        .em(109, 10)
        .into_iter()
        .find(|n| n.id == 3 && n.combate)
        .unwrap();
    let mut encontro = Passeio::abrir(dir, m, local, Some(n.p)).unwrap();
    for _ in 0..9 {
        encontro.quadro(dir, m, &ilha, t, a, &mut j, Teclas::default(), 0.05);
    }
    encontro.quadro(dir, m, &ilha, t, a, &mut j, x, 0.05);
    assert_eq!(j.luta.as_ref().unwrap().ativo().id, 3);
    for _ in 0..120 {
        j.atualizar(Teclas::default(), 1. / 30., &mut s, m);
        if let Some(l) = &j.luta {
            if l.fase == 1 && l.tempo > 0.28 {
                encontro.quadro(dir, m, &ilha, t, a, &mut j, Teclas::default(), 1. / 30.);
                t.salvar(&dst.join("combate-ilha.png"));
                break;
            }
        }
    }
    j.atualizar(
        Teclas {
            novas: VOLTAR,
            ..Default::default()
        },
        0.05,
        &mut s,
        m,
    );
    j.atualizar(x, 0.05, &mut s, m);
    assert!(j.luta.is_none());
    assert_eq!(j.modo, Modo::Atlas);
    fs::write(dst.join("passeio.txt"),format!("{} áreas. {} travessias direcionadas. Travessia simulada da Cidade Arquivo para a Casa de Jijimon.",ilha.areas().len(),qt)).unwrap();
    let _ = fs::remove_file(dst.join("erro.txt"));
    let classico = fs::read_to_string(dst.join("classico.txt")).unwrap();
    fs::write(dst.join("resultado.txt"),format!("OK. Janela Win32, {} malhas individuais, percurso de Jijimon, treinos, combate, banco, horta, banheiro, saves, limpeza de cor e profundidade, 176 registros de personagens e Atlas.\n{classico}",paisagem::ARQS.len())).unwrap();
}
