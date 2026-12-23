use super::*;
use crate::janela::{Teclas, OK};
fn jogo() -> crate::jogo::Jogo {
    let mut j = crate::jogo::Jogo::novo(std::path::Path::new("recursos"), Default::default());
    j.f.original = true;
    j.f.amigo = 3;
    j.f.bolsa = crate::bolsa::vazia();
    j
}
fn ids(c: &mut Campanha, a: usize, h: u32) -> Vec<u32> {
    let mut ns = vec![];
    c.povoar_hora(a, h, &mut ns);
    ns.iter().map(|n| n.id).collect()
}
#[test]
fn elenco_com_nevoa_recruta_e_turno() {
    let mut c = Campanha::default();
    for h in [12, 22] {
        assert_eq!(ids(&mut c, 116, h), [91, 91, 91]);
        assert_eq!(ids(&mut c, 117, h), [80, 80, 80]);
        assert_eq!(ids(&mut c, 118, h), [80]);
        assert_eq!(ids(&mut c, 121, h), [89, 89, 89]);
    }
    assert_eq!(ids(&mut c, 117, 5), [168]);
    c.marcar(250);
    assert_eq!(ids(&mut c, 117, 5), [80, 80, 80]);
    c.marcar(114);
    for (a, dia, noite) in [
        (116, vec![89, 89], vec![101, 101]),
        (117, vec![91, 91], vec![80, 80]),
        (118, vec![89, 91], vec![106, 106]),
        (121, vec![80, 80, 89], vec![96, 96]),
        (138, vec![67, 67, 67], vec![110, 110, 110]),
    ] {
        for h in [7, 18] {
            assert_eq!(ids(&mut c, a, h), dia)
        }
        for h in [19, 6] {
            assert_eq!(ids(&mut c, a, h), noite)
        }
    }
    let n = c.adversario(139, 110).unwrap();
    assert_eq!(
        (n.pv, n.pm, n.bits, n.golpes),
        (2100, 2000, 500, [46, 47, 48, 49])
    );
}
#[test]
fn visita_derrota_e_uma_travessia() {
    let mut c = Campanha {
        sorte: 1,
        ..Default::default()
    };
    assert_eq!(ids(&mut c, 139, 19), [109]);
    let mut c: Campanha = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(ids(&mut c, 139, 13), [109]);
    assert_eq!(c.travessia(), None);
    assert!(c.vitoria(139, 109).is_some());
    assert!(c.vitoria(139, 109).is_none());
    assert_eq!(ids(&mut c, 139, 13), [110, 110, 110, 110]);
    assert_eq!(c.travessia(), None);
    while c.proxima_fala().is_some() {}
    assert_eq!(c.travessia(), Some((141, 0)));
    assert_eq!(c.travessia(), None);
    assert_eq!(ids(&mut c, 141, 13), [119, 110, 110, 110]);
    c.pantano.audiencia = false;
    c.sorte = 1;
    assert_eq!(ids(&mut c, 139, 13), [67, 67]);
    assert_eq!(ids(&mut c, 139, 20), [110, 110]);
    assert_eq!(c.prosperidade(), 0);
}
#[test]
fn audiencia_depois_de_cherrymon_peixe_unico_apos_recarga() {
    let mut j = jogo();
    assert!(crate::bolsa::receber(&mut j.f, 67, 99));
    j.f.campanha.marcar(147);
    j.f.campanha.pantano.audiencia = true;
    assert!(audiencia_pantano(&mut j));
    assert!(!audiencia_pantano(&mut j));
    assert_eq!(j.pc.pantano, EventoPantano::Presente);
    while crate::original::continuacao(&mut j) {}
    assert!(avancar_pantano(
        &mut j,
        Teclas {
            novas: OK,
            ..Default::default()
        }
    ));
    assert!(j.f.campanha.pantano.peixe && j.f.campanha.vila_gekomon());
    assert!(!j.f.campanha.flags.contains(&114));
    assert_eq!(crate::bolsa::quantidade(&j.f, 67), 99);
    j.f.campanha = serde_json::from_value(serde_json::to_value(&j.f.campanha).unwrap()).unwrap();
    assert!(crate::bolsa::mudar(&mut j.f, 67, -2));
    assert!(trono_pantano(&mut j));
    while crate::original::continuacao(&mut j) {}
    assert!(trono_pantano(&mut j));
    assert!(!j.f.campanha.pantano.peixe);
    assert_eq!(crate::bolsa::quantidade(&j.f, 67), 98);
}
#[test]
fn dica_da_fantasia_antes_do_merito() {
    let mut j = jogo();
    assert!(fantasia(&mut j));
    assert!(!j.f.campanha.flags.contains(&116));
    // A pista é registrada ao avançar a primeira fala, antes de abrir o zíper.
    let mut som=crate::som::Som::silencioso();
    for _ in 0..720 {
        if j.pc.fantasia.is_none() {break}
        assert!(animar_fantasia(&mut j,Teclas {novas:OK,..Default::default()},1./30.,&mut som));
    }
    assert!(j.pc.fantasia.is_none());
    assert!(j.f.campanha.flags.contains(&116));
    assert!(trono_pantano(&mut j));
    assert!(!j.f.campanha.flags.contains(&116));
    assert!(j
        .f
        .campanha
        .falas
        .iter()
        .any(|(_, f)| f.contains("Numemon")));
    while crate::original::continuacao(&mut j) {}
    assert!(trono_pantano(&mut j));
    assert_eq!(j.pc.lago, EventoLago::Fora);
    assert!(falar_pantano(
        &mut j,
        141,
        atores_pantano(141)[2].ator(false)
    ));
    while crate::original::continuacao(&mut j) {}
    assert!(trono_pantano(&mut j));
    assert_eq!(j.pc.lago, EventoLago::Merito);
}
