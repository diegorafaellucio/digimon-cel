// Confirmação na casa reformada. Consumir as notícias na ordem normal
// de Jijimon, incluindo o pedido de ajuda do pós-jogo antes da medalha.
fn medalha_cidade_prospera(p: &mut Percurso) {
    assert_eq!(p.cena.id, 204);
    assert_eq!(
        (p.j.f.campanha.cidade().len(), p.j.f.campanha.prosperidade()),
        (50, 100)
    );
    assert_eq!(p.j.f.campanha.espacos_mochila(), 30);
    let nivel = p.j.f.campanha.nivel_treinador();
    assert!(nivel < 10 && !p.j.f.campanha.flag(216) && !p.j.f.campanha.flag(375));
    p.andar(&[(ESQ, 32.), (CIMA, 288.)]);
    porta_monzaemon(p, 205, 0);
    p.andar(&[(CIMA, 67.)]);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Angemon");
    assert!(p.j.fala.contains("Todos os Digimon"));
    foto_de_cena(p, "geracao-angemon");
    p.falas(1);
    p.andar(&[(ESQ, 88.), (CIMA, 5.)]);
    for i in 0..60 {
        p.campo(OK, DT);
        assert_eq!(p.j.autor, "Jijimon");
        if p.j.f.campanha.flag(216) {
            assert!(p.j.fala.contains("100"));
            foto_de_cena(p, "prosperidade-jijimon");
            p.atualizar(OK, DT);
            assert_eq!(p.j.modo, Modo::Conversa);
            assert!(p.j.fala.contains("Cidade próspera"));
            foto_de_cena(p, "geracao-medalha");
            p.falas(1);
            println!(
                "Cidade próspera após {i} conversas, nível {} e {} de prosperidade.",
                p.j.f.campanha.nivel_treinador(),
                p.j.f.campanha.prosperidade()
            );
            break;
        }
        for _ in 0..24 {
            if p.j.modo != Modo::Conversa {
                break;
            }
            p.atualizar(OK, DT);
        }
        assert_eq!(p.j.modo, Modo::Atlas);
        assert_eq!(p.j.f.campanha.nivel_treinador(), nivel);
    }
    assert!(p.j.f.campanha.flag(216) && p.j.f.campanha.flag(375));
    assert_eq!(p.j.f.campanha.nivel_treinador(), nivel + 1);
    p.campo(OK, DT);
    assert_eq!(p.j.autor, "Jijimon");
    assert!(p.j.fala.contains("100"));
    p.falas(1);
    assert_eq!(p.j.f.campanha.nivel_treinador(), nivel + 1);
    assert!(!p.j.pc.salva());
}
