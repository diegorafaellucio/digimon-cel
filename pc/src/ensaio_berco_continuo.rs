
// Ficha preparada no limite de idade. A partir daqui, apenas o relógio,
// os comandos e a troca de sala do jogo. Não é o ensaio da campanha.
#[test]
fn berco_despedida_escolha_e_retorno_na_mesma_partida() {
    use crate::berco::Etapa;
    let mut p = Percurso::iniciar();
    let nome = p.j.f.parceiro.clone();
    let tempo = p.j.f.longevidade();
    p.j.f.somar_longevidade(-tempo);
    p.atualizar(0, DT);
    let dia = p.j.f.dia;
    let hora = p.j.f.minutos;
    let foto = |p: &mut Percurso, nome: &str, etapa: Etapa| {
        assert_eq!(p.j.pc.berco.as_ref().expect(nome).etapa, etapa);
        crate::berco::desenhar(&mut p.t, &p.j, &p.atores);
        assert!(p.t.px.iter().skip(1).any(|&px| px != p.t.px[0]));
        p.foto(nome);
    };
    let esperar = |p: &mut Percurso, n: usize| {
        for _ in 0..n {
            p.atualizar(0, 0.05);
        }
    };
    esperar(&mut p, 119);
    foto(&mut p, "berco-despedida", Etapa::Saida);
    esperar(&mut p, 320);
    foto(&mut p, "berco-jijimon", Etapa::Fala);
    for _ in 0..3 { p.atualizar(OK, DT); }
    esperar(&mut p, 39);
    foto(&mut p, "berco-ovos", Etapa::Ovos);
    p.atualizar(DIR, DT);
    p.atualizar(OK, DT);
    for (n, nome) in [(78,"casca"),(89,"luz"),(57,"nascendo"),(60,"bebe")] {
        esperar(&mut p, n);
        foto(&mut p, &format!("berco-{nome}"), Etapa::Eclosao);
    }
    esperar(&mut p, 40);
    foto(&mut p, "berco-nome", Etapa::DecidirNome);
    p.atualizar(OK, DT);
    foto(&mut p, "berco-teclado", Etapa::Nome);
    p.atualizar(VOLTAR, DT);
    p.atualizar(VOLTAR, DT);
    assert_eq!(p.j.f.parceiro, nome);
    assert_eq!((p.j.f.geracao(), p.j.f.amigo, p.j.f.vidas()), (2,15,3));
    esperar(&mut p, 24);
    assert_eq!((p.j.f.dia,p.j.f.minutos),(dia,hora));
    assert_eq!(p.j.modo, Modo::Atlas);
    assert!(p.j.pc.berco.is_none());
    assert_eq!(p.j.f.campanha.travessia(), Some((218, 1)));
    assert_eq!(p.j.f.campanha.travessia(), None);
    assert!(!p.j.pc.salva());
}
