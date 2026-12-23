// Controles, fotografias e execução real dos duelos no ensaio do campo.
macro_rules! controles_campo {
    ($dir:ident,$m:ident,$ilha:ident,$a:ident,$dst:ident) => {{
        let tecla = move |b| Teclas {
            novas: b,
            pressionadas: b,
            ..Default::default()
        };
        let abrir = move |id, p| {
            let q = Passeio::abrir($dir, $m, $ilha.area(id).unwrap(), Some(p)).unwrap();
            assert_eq!(q.p, p, "Piso bloqueado em {id}");
            q
        };
        let quadro = move |p: &mut Passeio, j: &mut Jogo, t: &mut Tela, b, dt| {
            assert!(!p.quadro($dir, $m, $ilha, t, $a, j, tecla(b), dt))
        };
        let foto = move |nome: &str, t: &mut Tela, j: &Jogo, p: &Passeio| {
            if j.modo == Modo::Conversa {
                t.px.copy_from_slice(&p.fundo);
                crate::pesca::encontro(t, j, $a, $m);
                crate::campanha::balcao::cena(t, j, $a, $m);
                interface::conversa(t, j);
            }
            t.salvar(&$dst.join(format!("classico-{nome}.png")));
        };
        let fim = move |j: &mut Jogo, s: &mut Som| {
            assert_eq!(j.modo, Modo::Conversa);
            let limite = if j.pc.waru.is_some() {
                720
            } else if j.f.campanha.fala_desfecho().is_some() {
                3600
            } else if j.f.campanha.fala_monte().is_some() {
                900
            } else if j.f.campanha.fala_skullgreymon().is_some() {
                960 // inclui as quatro panorâmicas da primeira visita a YAKA11A
            } else if j.pc.cena_fabrica.is_some() || j.f.campanha.fala_fabrica().is_some() {
                1800
            } else if j.f.campanha.fala_vademon().is_some() {
                1400 // o deslocamento completo envolve o treinador, o parceiro e Vademon
            } else if j.f.campanha.fala_etemon().is_some() {
                640 // reação antes do duelo e corrida após a vitória
            } else if j.pc.koda.is_some() || j.f.campanha.fala_bosque().is_some() {
                // As despedidas do Bosque incluem caminhadas a 20 ciclos/s.
                640
            } else if j.f.original && j.f.campanha.interlocutor_presente() {
                192
            } else {
                32
            };
            for _ in 0..limite {
                if j.modo != Modo::Conversa {
                    break;
                }
                let b = if matches!(j.pc.bosque,crate::campanha::EventoBosque::JornalEscolha(_)) {
                    crate::janela::VOLTAR
                } else if j.pc.koda.is_some() || j.pc.cena_fabrica.is_some() || j.pc.cena_vademon.is_some() {
                    0
                } else if j.f.campanha.fala_fabrica()
                    == Some((crate::campanha::CenaFabrica::Guarda(11), 13)) {
                    crate::janela::COMPARAR // Quando é a troca?
                } else {
                    OK
                };
                j.atualizar(tecla(b), 1. / 30., s, $m)
            }
            assert_eq!(j.modo, Modo::Atlas)
        };
        let luta =
            move |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, s: &mut Som, id, pv, bits:i32, nome: &str| {
                let l = j.luta.as_ref().expect("duelo da campanha");
                assert_eq!(l.oponentes().len(), 1);
                assert_eq!((l.ativo().id, l.ativo().max), (id, pv));
                let saldo = j.f.dinheiro;
                let mut capturou = false;
                for passo in 0..6400 {
                    // Após o primeiro ataque, usar E e Q quando a barra permitir.
                    // A carga vem da luta. A ficha e o resultado não são alterados.
                    let b = if capturou && j.luta.as_ref().unwrap().aceita_comando_final() {
                        if passo%2==0 { ESPECIAL } else { EXTRA }
                    } else {0};
                    j.atualizar(tecla(b), 1. / 30., s, $m);
                    let l = j.luta.as_ref().unwrap();
                    if !capturou && l.fase == 1 && l.tempo >= 0.44 {
                        quadro(q, j, t, 0, 0.04);
                        foto(nome, t, j, q);
                        capturou = true
                    }
                    if j.luta.as_ref().unwrap().fase >= 3 {
                        break;
                    }
                }
                assert!(capturou);
                assert_eq!(j.luta.as_ref().unwrap().fase, 3);
                assert_eq!(j.f.dinheiro - saldo, bits);
                j.atualizar(tecla(OK), 1. / 30., s, $m);
                assert!(j.luta.is_none());
                quadro(q, j, t, 0, 0.05);
                fim(j, s);
            };
        let cruzar = move |q: &mut Passeio, j: &mut Jogo, t: &mut Tela, dest:usize| {
            quadro(q, j, t, 0, 0.3);
            quadro(q, j, t, OK, 0.04);
            if q.id == 158 && matches!(dest, 159 | 160 | 162) {
                let pos = q.p;
                assert!(q.esperando_porta_fatorial());
                for etapa in 0..20 {
                    quadro(q, j, t, 0, 0.05);
                    if matches!(etapa,0|10|19) {
                        foto(&format!("fatorial-porta-{dest}-{etapa}"),t,j,q);
                    }
                    assert_eq!((q.id, q.p), (158, pos));
                }
                assert!(!q.esperando_porta_fatorial());
            }
            for _ in 0..11 {
                quadro(q, j, t, 0, 0.05)
            }
            assert_eq!(q.id, dest, "{} {} {:?}", j.autor, j.fala, q.p);
        };
        (tecla,abrir,quadro,foto,fim,luta,cruzar)
    }};
}
