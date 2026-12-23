// GOMI02. DG.SCN 458752 + 78 encaminha o contato 5 ao evento 81.
// Os estados do balcão só vivem enquanto a conversa está aberta.
fn falas_rei(j: &mut crate::jogo::Jogo, paginas: &[(u32, &str)]) -> bool {
    for &(autor, texto) in paginas {
        j.f.campanha.falas.push_back((autor, texto.to_owned()));
    }
    conversar_gelo(j)
}

fn atender_rei(j: &mut crate::jogo::Jogo) -> bool {
    use EventoLago::*;
    if !j.f.original || j.luta.is_some() || j.pc.lago != Fora || j.f.campanha.mais_falas() {
        return false;
    }
    j.escolha = 0;
    let voltou = j.f.campanha.flag(363);
    if j.f.amigo != 39 {
        return if voltou {
            falas_rei(j, &[(120, "Você de novo! Saia daqui agora!")])
        } else {
            falas_rei(j, &[
                (120, "Veio pedir alguma coisa?"),
                (0, "Bem..."),
                (120, "Se tem algum pedido, esqueça! Eu sou o rei Sukamon!"),
                (0, "Acho que não vou conseguir convidá-lo para a cidade."),
            ])
        };
    }
    // Cartões sem os dados da transformação não permitem adivinhar
    // a espécie de origem pelo último registro ou pelo catálogo.
    if j.f.origem_sukamon().is_none() {
        j.dizer("Rei Sukamon", "A forma anterior não foi registrada. Não posso restaurá-la.");
        return true;
    }
    if voltou {
        j.pc.lago = Reverter;
        falas_rei(j, &[
            (120, "Você de novo! Saia daqui!"),
            (0, "Hum..."),
            (120, "Você é uma praga! Assim está bom?!"),
        ])
    } else {
        j.pc.lago = Rei;
        falas_rei(j, &[(120, "Bom ver vocês, meus amigos. Se quiserem viver aqui, têm minha permissão.")])
    }
}

fn resposta_rei(j: &mut crate::jogo::Jogo, escolha: usize) -> bool {
    if escolha == 0 {
        return falas_rei(j, &[
            (120, "Que bom... O quê? Mas você é analógico. Não pode morar aqui."),
            (0, "Precisamos ficar juntos!"),
            (120, "Então saia daqui com ele!"),
        ]);
    }
    j.pc.lago = EventoLago::Reverter;
    falas_rei(j, &[
        (120, "O quê? O que você está dizendo?"),
        (0, "Ele não era um Sukamon. Majestade, por favor, devolva a forma original dele!"),
        (120, "Mas não é ótimo que ele tenha virado Sukamon?"),
        (0, "Não, agora não está nada bom. Por favor!"),
        (120, "É preciso se esforçar muito para virar Sukamon."),
        (0, "Ele virou Sukamon naturalmente. Esse é o problema."),
        (120, "Vocês são inacreditáveis!"),
    ])
}

fn avancar_rei(j: &mut crate::jogo::Jogo) -> bool {
    use crate::jogo::Modo;
    // 4902 → SLUS 800DF654. A origem vem do registro 5.
    if j.pc.lago == EventoLago::Reverter {
        if let Some(alvo) = j.f.origem_sukamon() {
            j.anterior = 39;
            j.formas = vec![alvo];
            j.escolha = 0;
            j.efeito = 2.4;
            j.dura = 0.;
            j.modo = Modo::Evoluir;
            return true;
        }
    } else if j.pc.lago == EventoLago::RetornoRei && j.f.amigo != 39 {
        // 458752 + 1818, só após a última fala.
        j.f.campanha.marcar(363);
    }
    j.pc.lago = EventoLago::Fora;
    j.modo = Modo::Atlas;
    true
}

pub(crate) fn depois_do_rei(j: &mut crate::jogo::Jogo) {
    if j.pc.lago == EventoLago::Reverter && j.anterior == 39 && j.f.amigo != 39 {
        j.pc.lago = EventoLago::RetornoRei;
        falas_rei(j, &[(0, "Uau! Obrigado, majestade!"), (120, "Saia daqui agora!")]);
    }
}

#[cfg(test)]
mod testes_rei_sukamon {
    use super::*;
    use crate::{jogo::{Ficha, Jogo, Modo}, janela::{Teclas,OK,VOLTAR}, som::Som};
    use std::path::Path;
    fn preparar() -> Jogo {
        let mut j = Jogo::novo(Path::new("recursos"),Default::default());
        j.f.original = true;
        j.f.amigo = 5;
        j.preparar(true);
        j.f.criacao.atributos = [2001, 2003, 301, 200, 333, 331];
        j.f.digievoluir(39);
        j.preparar(true);
        j.f = serde_json::from_slice(&serde_json::to_vec(&j.f).unwrap()).unwrap();
        j.preparar(false);
        j.pc.ativo = true;
        j.pc.posicao = Some((165,(159.,151.)));
        j.modo = Modo::Atlas;
        j
    }
    fn tecla(j:&mut Jogo, k:u32) {
        assert!(avancar_lago(j, Teclas{novas:k as _, ..Default::default()}));
    }
    fn ler(j:&mut Jogo) {
        while j.f.campanha.mais_falas() { assert!(crate::original::continuacao(j)); }
    }
    #[test]
    fn origem_apos_recarga_e_restauracao_sem_duplicar() {
        let mut j = preparar();
        assert_eq!(j.f.origem_sukamon(),Some(5));
        assert_eq!(j.f.criacao.atributos,[1000,1001,150,100,166,165]);
        j.f.criacao.atributos=[1007,996,151,105,163,175];
        j.f.pv=22;j.f.pm=31;
        assert!(!cena_lago(&mut j,165,81,false));
        assert!(cena_lago(&mut j,165,81,true));
        j.escolha=1;
        tecla(&mut j,OK as _);
        ler(&mut j);
        assert_eq!(j.f.amigo,39);
        tecla(&mut j,OK as _);
        assert!(j.modo==Modo::Evoluir);
        let mundo=crate::paisagem::Mundo::novo(Path::new("sem-cenarios-de-teste"));
        j.atualizar(Default::default(),2.5,&mut Som::silencioso(),&mundo);
        assert_eq!(j.f.amigo,5);
        assert_eq!(j.f.criacao.atributos,[2004,2001,301,202,332,336]);
        assert_eq!((j.f.pv,j.f.pm),(22,31));
        assert_eq!(j.f.criados,[5,39]);
        assert_eq!(j.f.origem_sukamon(),None);
        assert!(!j.f.campanha.flag(363));
        assert!(j.modo==Modo::Conversa);
        ler(&mut j);
        tecla(&mut j,OK as _);
        assert!(j.f.campanha.flag(363));
        assert!(j.modo==Modo::Atlas);
        assert_eq!(j.pc.lago,EventoLago::Fora);
    }
    #[test]
    fn cancelar_morar_ou_faltar_historico_nao_reverte() {
        let mut j=preparar();
        let original=serde_json::to_value(&j.f).unwrap();
        assert!(atender_rei(&mut j));
        tecla(&mut j,VOLTAR as _);
        assert_eq!(original,serde_json::to_value(&j.f).unwrap());
        assert!(atender_rei(&mut j));
        tecla(&mut j,OK as _);
        ler(&mut j);
        assert_eq!(original,serde_json::to_value(&j.f).unwrap());
        let mut antiga=original;
        antiga["criacao"].as_object_mut().unwrap().remove("antes_de_sukamon");
        let f: Ficha=serde_json::from_value(antiga).unwrap();
        j.f=f;
        assert!(atender_rei(&mut j));
        assert_eq!(j.pc.lago,EventoLago::Fora);
        assert_eq!(j.f.origem_sukamon(),None);
        assert_eq!(j.f.amigo,39);
    }
}
