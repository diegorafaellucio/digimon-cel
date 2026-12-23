#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod atores;
mod coleta;
mod berco;
mod janela;
mod luz;
mod refeicao;
mod higiene;
mod mapas;
mod maquina;
mod materiais;
mod paisagem;
mod pesca;
mod pedras;
mod pista;
mod tela;
mod medalha;

mod atlas;
mod interface;
mod jogo;
mod som;
mod verificacao;
use atlas::Atlas;
use atores::Atores;
use janela::*;
use jogo::{Jogo, Modo};
use paisagem::Mundo;
use som::Som;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tela::*;

// Ao voltar direto à conversa do rei, o fundo ainda contém Sukamon.
// Refazer uma vez, sem adiantar o relógio nem repetir a ação de campo.
fn refazer_apos_evolucao(evoluindo: bool, j: &Jogo) -> bool {
    evoluindo && j.f.original && j.modo == Modo::Conversa
}

fn pasta(teste: bool) -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let raiz = exe.parent().unwrap();
    if teste && !raiz.join("recursos").exists() {
        std::env::current_dir().unwrap()
    } else {
        raiz.to_owned()
    }
}
fn main() {
    let teste = std::env::args().any(|s| s == "--teste");
    let raiz = pasta(teste);
    let dir = raiz.join("recursos");
    let arquivo = raiz.join(if teste {
        "testes/erro.txt"
    } else {
        "erro-pc.txt"
    });
    std::panic::set_hook(Box::new(move |info| {
        let msg = format!("Falha durante o jogo.\n{info}");
        let _ = fs::write(&arquivo, &msg);
        if !teste && std::thread::current().name() == Some("main") {
            janela::aviso(&msg)
        }
    }));
    if !dir.join("atores/lista.txt").is_file() || !dir.join("mapas/city.mesh").is_file() {
        panic!("Mantenha a pasta recursos ao lado de Digimon World PC.exe.")
    }
    let mundo = Mundo::novo(&dir);
    let atores = Atores::carregar(&dir);
    let mut t = Tela::nova();
    if teste {
        return verificacao::executar(&dir, &mundo, &atores, &mut t);
    }
    jogar(&dir, &raiz, &mundo, &atores, &mut t);
}
mod bolsa;
mod bonus;
mod campanha;
mod cardapio;
mod cozinheiros;
mod clinica;
mod colisao;
mod combate;
mod criacao;
mod elenco;
mod ensaio;
mod escala;
mod feira;
mod ficha;
mod grupo;
mod icones;
mod ilha;
mod original;
mod passeio;
mod planta;
mod portas;
mod portes;
mod roteiro;
use ilha::Ilha;
use passeio::Passeio;

// O item 22 chama o evento 1245 de MAPHEAD.SCN. Todas as versões da
// cidade usam a entrada 0 para a volta, inclusive após as reformas.
fn voltar_de_piloto(j: &mut Jogo, ilha: &Ilha) {
    j.viagem = None;
    j.f.exploracao = Some((204, ilha.area(204).and_then(|a| a.spawn(0))
        .unwrap_or((451.898, 617.144))));
}

fn jogar(dir: &Path, raiz: &Path, mundo: &Mundo, atores: &Atores, t: &mut Tela) {
    let mut j = Jogo::novo(dir, raiz.join("progresso.json"));
    original::Fluxo::iniciar(&mut j);
    let mut atlas = Atlas::novo(dir);
    let ilha = Ilha::nova(dir);
    let mut livre: Option<Passeio> = None;
    let mut fundo_exploracao: Option<Vec<u32>> = None;
    let mut janela = Janela::nova(true);
    let mut som = Som::novo(dir);
    let mut anterior = Instant::now();
    let mut pausa = false;
    let mut confirmar_saida = false;
    unsafe {
        windows_sys::Win32::Media::timeBeginPeriod(1);
    }
    while let Some(k) = janela.entrada() {
        let agora = Instant::now();
        let dt = agora.duration_since(anterior).as_secs_f32().min(0.05);
        anterior = agora;
        if !janela.foco {
            if !pausa {
                if j.pc.filme.is_some() {som.pausar_filme(true);}
                som.volume(0.);
                pausa = true
            }
            std::thread::sleep(Duration::from_millis(60));
            continue;
        }
        if pausa {
            som.pausar_filme(false);
            som.volume(if j.mudo { 0. } else { 0.78 });
            pausa = false
        }
        j.pc.posicao = livre.as_ref().map(|c| (c.id, c.p));
        let atlas_aberto = j.modo == Modo::Atlas;
        let em_combate = j.luta.is_some();
        let em_porta = livre.as_ref().is_some_and(Passeio::em_porta_fatorial);
        j.pc.ciclo_protegido = em_porta || livre.as_ref().is_some_and(|c| c.guia);
        if livre.as_ref().is_some_and(|c| !c.guia && !c.esperando_porta_fatorial()) && j.modo == Modo::Atlas && !em_combate {
            j.relogio(dt);
        }
        let livre_anterior = livre.is_some();
        let pode_interagir = (j.modo == Modo::Campo && j.viagem.is_none())
            || (livre_anterior && j.modo == Modo::Atlas && j.veio != Modo::Titulo && !em_combate && !em_porta);
        let mut usou = false;
        if pode_interagir
            && j.f.original
            && livre.as_ref().is_some_and(|c| !c.guia)
            && k.nova(MENU | VOLTAR)
        {
            original::abrir_menu(&mut j);
            som.efeito(1);
            usou = true
        }
        if j.dura <= 0. || !pode_interagir || k.novas & !TITULO != 0 {
            confirmar_saida = false;
        }
        if !usou && pode_interagir && k.nova(SALVAR | TITULO) {
            let sem = j.f.original && !j.pc.salva();
            let sair = if sem && k.nova(TITULO) {
                if confirmar_saida {
                    true
                } else {
                    confirmar_saida = true;
                    j.aviso("Sem cartão. Aperte F6 outra vez para sair sem salvar.");
                    false
                }
            } else {
                j.f.exploracao = livre.as_ref().map(|c| (c.id, c.p));
                let salvo = j.tentar_salvar();
                j.f.exploracao = None;
                k.nova(TITULO) && salvo
            };
            if sair {
                confirmar_saida = false;
                j.dura = 0.;
                livre = None;
                j.f = Default::default();
                j.explorando = None;
                original::Fluxo::iniciar(&mut j);
            }
            usou = true
        }
        if !usou && pode_interagir && k.nova(BOLSA) {
            bolsa::abrir(&mut j, false);
            usou = true;
        }
        if j.modo == Modo::Campo && j.viagem.is_none() && k.nova(PASSEIO) && !livre_anterior {
            let id = [204, 218, 180, 112, 109, 0, 1, 2, 110, 111][j.f.m];
            livre = ilha
                .area(id)
                .and_then(|a| Passeio::abrir(dir, mundo, a, Some(j.f.pos)));
            if livre.is_some() {
                j.veio = Modo::Campo;
                j.modo = Modo::Atlas;
                j.dura = 0.;
                usou = true;
                som.efeito(5)
            }
        }
        let bolsa_aberta = j.modo == Modo::Bolsa;
        let gesto_bolsa_antes = j.pc.refeicao.is_some() || higiene::cena_na_bolsa(&j);
        let cabine_antes = higiene::cena_na_cabine(&j);
        let evoluindo = j.modo == Modo::Evoluir;
        let conversando = j.modo == Modo::Conversa;
        let gelo_antes = j.pc.inverno;
        let santuario_antes = campanha::fase_santuario(&j);
        let canion_antes=j.pc.tinmon.is_some() || j.pc.fantasia.is_some() || j.pc.cena_desfecho.is_some() || j.pc.cena_monte.is_some() || j.pc.cena_skullgreymon.is_some() || j.pc.cena_frigimon.is_some() || j.pc.cena_raro.is_some() || j.pc.cena_vegiemon.is_some() || j.pc.cena_garurumon.is_some() || j.pc.cena_vademon.is_some() || j.pc.cena_etemon.is_some() || j.pc.cena_kokatorimon.is_some() || j.pc.cena_leomon.is_some() || j.pc.cena_ninjamon.is_some() || j.pc.cena_canion.is_some() || j.pc.cena_fabrica.is_some();
        let besouro_antes=j.pc.besouro.is_some() || j.pc.koda.is_some();
        let obra_antes=j.pc.obra.em_movimento();
        let meramon_antes = j.pc.meramon.is_some();
        let angemon_antes = j.pc.angemon.is_some();
        let animando_pinguim = campanha::curling::transicao_penguinmon(&j);
        let despedida = conversando && j.f.campanha.interlocutor_presente();
        let oferta = j.pc.feira == feira::Etapa::Oferta;
        j.explorando = livre.as_ref().map(|c| c.id);
        j.atualizar(
            if usou || em_porta { Teclas::default() } else { k },
            dt,
            &mut som,
            mundo,
        );
        let animar_nanimon = matches!(j.pc.nanimon, Some(campanha::VisitaNanimon::Fuga(..) | campanha::VisitaNanimon::Premio)) && j.modo == Modo::Conversa;
        let animar_final = j.modo == Modo::Conversa && j.f.original
            && matches!(j.explorando,Some(226 | 104 | 66 | 47 | 119 | 139 | 141));
        if animar_final {j.pc.tempo_fala+=dt;}
        // Recriar o fundo uma só vez quando o ator deixa a conversa.
        let canion_antes=canion_antes || j.pc.waru.is_some();
        let saiu = despedida && j.modo == Modo::Conversa && !j.f.campanha.interlocutor_presente();
        let animar_bakemon = j.modo == Modo::Conversa && j.explorando==Some(35)
            && j.f.campanha.fala_bakemon().is_some();
        let gesto_bolsa = j.modo == Modo::Bolsa && (j.pc.refeicao.is_some() || higiene::cena_na_bolsa(&j));
        if gesto_bolsa || higiene::cena_na_cabine(&j)
            || refazer_apos_evolucao(evoluindo, &j)
            || ((gesto_bolsa_antes || cabine_antes) && matches!(j.modo, Modo::Bolsa | Modo::Conversa | Modo::Menu))
            || (oferta && j.pc.feira == feira::Etapa::Legumes) || animar_nanimon || animar_final || animar_bakemon || saiu
            || (j.modo == Modo::Conversa && (canion_antes || j.f.campanha.fala_desfecho().is_some() || j.f.campanha.fala_monte().is_some() || j.f.campanha.fala_skullgreymon().is_some() || j.f.campanha.fala_frigimon().is_some() || j.f.campanha.fala_raro().is_some() || j.f.campanha.fala_vegiemon().is_some() || j.f.campanha.fala_garurumon().is_some() || j.f.campanha.fala_vademon().is_some() || j.f.campanha.fala_etemon().is_some() || j.f.campanha.fala_kokatorimon().is_some() || j.f.campanha.fala_leomon().is_some() || j.f.campanha.fala_ninjamon().is_some() || j.f.campanha.fala_canion().is_some() || j.f.campanha.fala_fabrica().is_some() || besouro_antes || j.pc.koda.is_some() || j.pc.besouro.is_some() || j.f.campanha.grey.is_some() || obra_antes || j.pc.obra.em_movimento() || meramon_antes || j.pc.meramon.is_some() || angemon_antes || j.pc.angemon.is_some()
                || santuario_antes != campanha::fase_santuario(&j)
                || santuario_antes == campanha::FaseSantuario::Angemon))
            || (gelo_antes != j.pc.inverno && matches!(j.pc.inverno,campanha::EventoGelo::Anuncio{..}))
            || animando_pinguim || campanha::curling::transicao_penguinmon(&j)
            || campanha::refazer_quadro_patamon(&j, em_combate)
            || (j.explorando == Some(72) && campanha::fala_final_patamon(&j).is_some()) {
            // Durante os filmes, a tela é opaca e não precisa reprojetar a praça.
            if let Some(c) = livre.as_mut().filter(|_| !campanha::filme_desfecho(&j)) {
                c.quadro(dir, mundo, &ilha, t, atores, &mut j, Teclas::default(), if animar_final {dt}else{0.});
                fundo_exploracao = None;
            }
        }
        if conversando && j.modo == Modo::Titulo {
            livre = None;
            fundo_exploracao = None;
        }
        if conversando && j.modo == Modo::Atlas && j.f.original {
            if let Some((id, n)) = j.f.campanha.travessia() {
                if let Some(c) = ilha
                    .area(id)
                    .and_then(|a| Passeio::abrir(dir, mundo, a, a.spawn(n)))
                {
                    livre = Some(c);
                    som.efeito(5);
                } else {
                    j.aviso("Não foi possível atravessar.")
                }
            }
        }
        if bolsa_aberta && j.modo == Modo::Menu && livre_anterior {
            if j.f.original {
                original::abrir_menu(&mut j)
            } else {
                j.modo = Modo::Atlas
            }
        }
        if livre_anterior && j.viagem.is_some() {
            if j.f.original {
                voltar_de_piloto(&mut j, &ilha);
            }
            livre = None;
            j.modo = Modo::Campo
        }
        // O primeiro quadro depois da abertura já pertence à área de destino.
        if j.modo == Modo::Campo && j.viagem.is_none() && livre.is_none() {
            if let Some((id, pos)) = j.f.exploracao.take() {
                livre = ilha
                    .area(id)
                    .and_then(|a| {
                        let p = campanha::retorno_cela_antiga(&j.f, a, pos);
                        Passeio::abrir(dir, mundo, a, Some(p))
                    });
                if livre.is_none() && j.f.original {
                    livre = ilha
                        .area(204)
                        .and_then(|a| Passeio::abrir(dir, mundo, a, None));
                }
                if livre.is_some() {
                    j.veio = Modo::Campo;
                    j.modo = Modo::Atlas;
                } else if j.f.original {
                    original::Fluxo::iniciar(&mut j);
                    j.aviso("Não foi possível carregar a cidade.");
                } else {
                    j.aviso("Área indisponível. Você voltou ao ponto da missão.");
                }
            }
        }
        if livre.is_some() && j.modo == Modo::Campo {
            j.modo = Modo::Atlas;
        }
        if j.sair {
            break;
        }
        if j.modo == Modo::Atlas {
            let teclas = if !usou && atlas_aberto && (!em_combate || j.luta.is_some()) {
                k
            } else {
                Teclas::default()
            };
            if livre.is_none() && (teclas.nova(PASSEIO) || atlas.clique_passeio(teclas)) {
                livre = ilha
                    .por_codigo(atlas.codigo())
                    .and_then(|a| Passeio::abrir(dir, mundo, a, None));
                if livre.is_some() {
                    som.efeito(5);
                    t.px.fill(INK)
                } else {
                    j.aviso("Sem ponto inicial disponível nesta área")
                }
            } else if let Some(ref mut cena) = livre {
                if cena.quadro(dir, mundo, &ilha, t, atores, &mut j, teclas, dt) {
                    livre = None;
                    if j.veio == Modo::Campo {
                        j.modo = Modo::Campo;
                        j.trava = 0.35
                    } else {
                        atlas.quadro(t, mundo, Teclas::default(), dt);
                    }
                } else {
                    cena.sons_porta_fatorial(&mut som);
                }
            } else if atlas.quadro(t, mundo, teclas, dt) {
                j.modo = j.veio;
                j.escolha = if j.modo == Modo::Titulo { 3 } else { 8 };
            }
        }
        // Não mostre a cidade da missão ao abrir a mochila em outra área.
        if livre.is_some()
            && matches!(
                j.modo,
                Modo::Bolsa | Modo::Banco | Modo::Conversa | Modo::Menu | Modo::Loja
            )
        {
            let fundo = fundo_exploracao.get_or_insert_with(|| {
                if let Some(c) = livre
                    .as_ref()
                    .filter(|c| j.f.original && c.fundo.len() == W * H)
                {
                    c.fundo.clone()
                } else {
                    t.px.clone()
                }
            });
            t.px.copy_from_slice(fundo);
            if original::ginasio::desenhar(t, &j, atores, mundo) {
                // A encenação substitui o fundo congelado até fechar o resultado.
            } else if j.modo == Modo::Menu {
                original::painel(t, &j, atores);
                if j.dura > 0. {
                    t.caixa(244, 657, 792, 51, 16, INK, 251);
                    t.centro(640, 682, &j.popup, 19, MINT)
                }
            } else if j.modo == Modo::Conversa {
                if j.pc.berco.is_some() {
                    berco::desenhar(t, &j, atores);
                } else if campanha::torneio::painel(t,&j) || campanha::expresso::painel(t,&j) || campanha::vitrola::painel(t, &j) || campanha::restaurante::painel(t, &j) || campanha::curling::cena(t, &j, atores, mundo) {
                    // O serviço já desenhou a seleção sobre o fundo do campo.
                } else if let Some(p) = &j.pc.pesca {
                    p.cena(t, &j, atores, mundo);
                } else {
                    pesca::encontro(t, &j, atores, mundo);
                    campanha::balcao::cena(t, &j, atores, mundo);
                    interface::conversa(t, &j);
                }
            } else if !gesto_bolsa {
                bolsa::desenhar(t, &j);
            }
        } else if j.modo != Modo::Atlas {
            fundo_exploracao = None;
            interface::desenhar(t, &j, atores, mundo)
        } else {
            fundo_exploracao = None;
            if j.dura > 0. {
                t.caixa(347, 111, 586, 45, 14, INK, 244);
                t.centro(640, 134, &j.popup, 19, MINT)
            }
        }
        if k.nova(CAPTURAR) {
            let dest = raiz.join("capturas");
            let data = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            if fs::create_dir_all(&dest).is_ok()
                && t.capturar(&dest.join(format!("ilha-{data}.png"))).is_ok()
            {
                j.aviso("Imagem salva em capturas")
            } else {
                j.aviso("Não foi possível gravar a captura")
            }
        }
        janela.apresentar(&t.px);
        let espera = Duration::from_secs_f64(1. / 60.).saturating_sub(agora.elapsed());
        if !espera.is_zero() {
            std::thread::sleep(espera)
        }
    }
    unsafe {
        windows_sys::Win32::Media::timeEndPeriod(1);
    }
}
