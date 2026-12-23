//! Em duelos clássicos os dois atores podem iniciar movimentos ao mesmo
//! tempo. O motor recebe o contato no fim do ciclo e reage no seguinte.
//! O efeito de um projétil já lançado independe da animação de quem disparou.
use super::{Disparo, Duelo, EfeitoFisico, Jogo, P};
use crate::som::Som;
use std::mem::swap;

fn tempo_mmd(idade: i32, ultimo: i32) -> f32 {
    // Tolerância de arredondamento para não deslocar marcas de som inteiras.
    (0.8 * (idade - 1).max(0) as f32 / ultimo as f32 + 0.000001).min(0.799)
}

pub(super) struct Resposta {
    disparo: Disparo,
    efeito: EfeitoFisico,
    sem_alvo: bool,
    acertou: bool,
    tempo: f32,
    alcance: f32,
    tipo: usize,
}

impl Duelo {
    pub(crate) fn ataque_paralelo(&self) -> Option<(usize, usize, f32)> {
        let r = self.pista.resposta.as_ref()?;
        (matches!(self.fase, 1 | 2)
            && (!r.efeito.interrompido
                || !r.efeito.particulas.is_empty()
                || !r.efeito.gelo.is_empty()
                || !r.efeito.nuvens.is_empty()
                || r.efeito.bomba.is_some()
                || r.efeito.feixe_em_voo
                || r.efeito.agulha_em_voo
                || r.efeito.giro_em_voo
                || r.efeito.vento_em_voo
                || r.efeito.veneno.liberado
                || r.efeito.tempestade.liberado
                || r.efeito.tremar.liberado
                || r.efeito.lagrima.liberado
                || r.efeito.guindaste.as_ref().is_some_and(|g|g.idade>0)
                || r.efeito.centro_meltdown.is_some()
                || (r.disparo.tecnica==22 && r.efeito.aurora.fim.is_none())
                || r.efeito.arremesso.liberado
                || r.efeito.laser.idade!=0
                || r.efeito.nevasca.liberada
                || r.efeito.perfume_liberado
                || r.efeito.toss_em_voo
                || r.efeito.nuvem_em_voo
                || r.efeito.primeiro.is_some()))
        .then(|| (1 - self.atacante(), r.disparo.tecnica, r.tempo))
    }
    pub(crate) fn mira_paralela(&self) -> Option<P> {
        let (i, _, _) = self.ataque_paralelo()?;
        let r = self.pista.resposta.as_ref()?;
        let d = r.disparo;
        d.longe
            .then(|| self.pista.apresentar(self.destino_atual(d, &r.efeito, i)))
    }
    // Até o ciclo 10 a luz permanece junto à boca. A partir do 11,
    // exibir o centro físico consultado pela colisão, inclusive se errar.
    pub(crate) fn fogo_agumon(&self, i: usize, destino: P) -> Option<(P, f32)> {
        if !self.camera_da_praca() || self.pista.corpos[i].especie != 3 {
            return None;
        }
        let (golpe, efeito) = if i == self.atacante() {
            (self.atual, &self.pista.efeito)
        } else {
            let r = self.pista.resposta.as_ref()?;
            (r.disparo.tecnica, &r.efeito)
        };
        if golpe != 2 {
            return None;
        }
        if let Some((p, y)) = efeito.centro_chama {
            let (x, z) = self.pista.apresentar(p);
            Some((
                (x, z + y * super::S * 0.8),
                if efeito.encerrado && !efeito.reagir {
                    1.
                } else {
                    0.4
                },
            ))
        } else {
            Some((
                destino,
                if efeito.interrompido {
                    1.
                } else {
                    0.017 * (efeito.idade - 1).max(0) as f32
                },
            ))
        }
    }

    pub(in crate::combate) fn encerrar_resposta(&mut self) {
        self.pista.resposta = None;
    }
    pub(in crate::combate) fn duelo_simultaneo(&self, j: &Jogo) -> bool {
        j.f.original
            && !self.competicao()
            && self.lados.len() == 2
            && super::paralelizavel(self.atual, self.pista.corpos[self.atacante()].especie)
            && self.fisico()
    }
    pub(in crate::combate) fn em_ataque_simultaneo(&self, o: usize) -> bool {
        self.pista
            .resposta
            .as_ref()
            .is_some_and(|r| !r.efeito.interrompido && o != self.atacante())
    }
    // O slot em foco é a interface usada por impacto, defesa, efeitos e HUD.
    // Cada lado conserva seu próprio relógio, mira, trajetória e rolagem.
    fn alternar_acao(&mut self) {
        let r = self.pista.resposta.as_mut().unwrap();
        swap(self.pista.disparo.as_mut().unwrap(), &mut r.disparo);
        swap(&mut self.pista.efeito, &mut r.efeito);
        swap(&mut self.sem_alvo, &mut r.sem_alvo);
        swap(&mut self.tempo, &mut r.tempo);
        swap(&mut self.tipo, &mut r.tipo);
        swap(&mut self.alcance, &mut r.alcance);
        swap(&mut self.acertou, &mut r.acertou);
        self.atual = self.pista.disparo.unwrap().tecnica;
        self.fase = 3 - self.fase;
    }
    pub(in crate::combate) fn tentar_resposta(&mut self, j: &mut Jogo, s: &mut Som) {
        let alvo = self.atacante();
        let i = 1 - alvo;
        let f = &self.pista.efeito;
        if self.pista.resposta.is_some()
            || f.pareado
            || f.encerrado
            || j.f.pv <= 0
            || !self.vivo(1)
            || self.lados[i].espera > 0
            || self.lados[i].pausa_livre
            || self.contra.is_some()
            || i == 0 && self.armado
            || !self.lados[i].golpes.iter().any(|&g|
                super::paralelizavel(g, self.pista.corpos[i].especie))
        {
            return;
        }
        let Some(d) = self.selecionar_disparo(j, i, alvo, true) else {
            return;
        };
        let t = &j.regras.golpes[d.tecnica];
        let sem_alvo = self.lados[i].estado.confuso() && self.aleatorio(10) < 7;
        self.pista.efeito.pareado = true;
        self.pista.resposta = Some(Resposta {
            disparo: d,
            sem_alvo,
            tempo: 0.,
            acertou: false,
            tipo: t.tipo,
            alcance: ((t.distancia2.max(0) as f32).sqrt() / 850.).min(1.),
            efeito: EfeitoFisico {
                idade: 1,
                pareado: true,
                sorte: self.semente ^ self.quadro,
                ..Default::default()
            },
        });
        self.pista.corpos[i].anda = false;
        self.vez = alvo;
        self.alternar_acao();
        self.iniciar_gasto(j);
        if self.atual==16 {s.giga_efeito(1);}
        if matches!(self.atual,1|5|9|12|13|14|15|18|19|7|22|23|24|32|40|47|50) {self.sons_clipe_tecnica(j,s);}
        self.alternar_acao();
    }
    fn receber_impacto(&mut self, j: &mut Jogo, s: &mut Som) -> bool {
        if !std::mem::take(&mut self.pista.efeito.reagir) {
            return false;
        }
        let i = self.atacante();
        let alvo = 1 - i;
        self.impacto(j, s, i, alvo);
        if !self.acertou && !self.sem_alvo && self.contra != Some((alvo, i)) {
            self.reacao_de_campo(alvo, i, self.atual, false);
            if matches!(self.atual,16|49) {self.pista.efeito.defesas |= 1 << alvo;}
            // 9, 47 e 54 podem alcançar o mesmo defensor no
            // ciclo seguinte. A animação de guarda segue normalmente.
            if matches!(self.atual,9|15|47|54) {self.pista.corpos[alvo].invulneravel=0;}
        } else if self.acertou {
            self.pista.corpos[alvo].invulneravel = j.regras.golpes[self.atual].invulnerabilidade;
        }
        let ferido = self.danos[alvo] > 0;
        if ferido && self.acertou && self.carga_no_campo(j) {
            self.reacao_de_campo(alvo, i, self.atual, true);
        }
        ferido
    }
    pub(super) fn reacao_de_campo(
        &mut self,
        alvo: usize,
        autor: usize,
        golpe: usize,
        ferido: bool,
    ) {
        if !ferido {
            // Na entrada pela praça os seis contatos do soco prolongam
            // a defesa de Agumon por mais cinco ciclos que a chama.
            let soco = self.camera_da_praca() && alvo == 0 && golpe == 43;
            // Outra pedra de Tremar pode atingir a guarda no ciclo seguinte.
            self.pista.corpos[alvo].invulneravel = if golpe==40 {0} else {3};
            self.pista.corpos[alvo].bloqueio = if soco { 17 } else { 12 };
            return;
        }
        // O dano cancela a preparação, mas o contador de um espaço vazio
        // continua correndo em paralelo com o recuo.
        self.pista.corpos[alvo].preparo = None;
        if !self.lados[alvo].pausa_livre {
            self.pista.corpos[alvo].mover_na_pausa = false;
            self.lados[alvo].espera = 42;
        }
        self.pista.corpos[alvo].reacao = 42;
        self.pista.iniciar_recuo(alvo, autor);
    }
    // O relógio de dano (tempo) é normalizado em torno de 0,4 para o HUD.
    // A pose e a voz da técnica seguem o clipe do autor a 20 Hz, mesmo no erro.
    pub(super) fn efeito_clipe(&self, i: usize) -> Option<(usize, &EfeitoFisico)> {
        if !matches!(self.fase, 1 | 2) { return None; }
        let (g, f) = if i == self.atacante() {
            (self.pista.disparo?.tecnica, &self.pista.efeito)
        } else {
            let r = self.pista.resposta.as_ref()?;
            (r.disparo.tecnica, &r.efeito)
        };
        matches!(g, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 44 | 46 | 48 | 49).then_some((g, f))
    }
    // Posição no plano da arena. Cada atacante mantém o seu próprio
    // projétil. A interrupção também encerra o desenho do gelo.
    pub(crate) fn gelo_em_luta(&self, i: usize) -> Option<(i32,Option<P>,Option<i32>)> {
        let (17,f) = self.efeito_clipe(i)? else { return None; };
        if f.interrompido && f.centro_chama.is_none() {return None;}
        let centro = f.centro_chama.map(|(p,_)|self.pista.apresentar(p));
        Some((f.idade,centro,f.primeiro.map(|t| f.idade - t - 1)))
    }
    pub(crate) fn poeira_toss(&self,i:usize)->Option<(P,i32)> {
        let ([x,y,z],q)=self.pista.arremessos[i].carga?;
        let p=self.pista.apresentar((x as f32,z as f32));
        (q>=6).then_some(((p.0,p.1+y as f32*super::S*0.8),q))
    }
    pub(crate) fn toss_em_luta(&self,i:usize)
        -> impl Iterator<Item=(P,P,P,i32,i32,i32)> + '_ {
        let r=&self.pista.arremessos[i];
        let projetar=move |[x,y,z]:[i32;3]| {
            let (a,b)=self.pista.apresentar((x as f32,z as f32));
            (a,b+y as f32*super::S*0.8)
        };
        let carga=r.carga.into_iter().flat_map(move |([x,y,z],q)|{
            (0..((q-7)/5).clamp(0,5)).map(move |k|{
                let centro=projetar([x,y-80*k,z]);
                (centro,centro,projetar([x,0,z]),-(q-11-5*k),0,k)
            })
        });
        let voo=r.bolas.iter().filter_map(move |b|{
            let fim=b.fim.map_or(0,|q|((self.quadro-self.quadro/3).saturating_sub(q-q/3)+1) as i32);
            if fim>8 {return None;}
            let antes=std::array::from_fn(|a|b.pos[a]-b.passo[a]);
            Some((projetar(b.pos),projetar(antes),projetar([b.pos[0],0,b.pos[2]]),r.idade,fim,0))
        });
        carga.chain(voo)
    }
    pub(crate) fn calor_laser(&self,i:usize)->Option<(P,i32)> {
        let (t,[x,y,z])=self.pista.flashes[i]?;
        let q=21+((self.quadro-self.quadro/3).checked_sub(t-t/3)?) as i32;
        if q>57 {return None;}
        let [ax,az]=super::Pista::mundo_praca((0.,0.));
        let (u,v)=self.pista.apresentar(((x-ax) as f32,(z-az) as f32));
        Some(((u,v+y as f32*super::S*0.8),q))
    }
    pub(crate) fn placa_laser(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=5 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let (_,q)=self.calor_laser(autor)?;
        (36..48).contains(&q).then_some(0.4+(q-36) as f32*0.035)
    }
    pub(crate) fn placa_inverno(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=18 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let q=self.idade_nevasca(autor)?;
        (48..60).contains(&q).then_some(0.4+(q-48) as f32*0.035)
    }
    pub(crate) fn idade_nevasca(&self,i:usize)->Option<i32> {
        let inicio=self.pista.nevascas[i]?;
        let ciclos=|t:u32| t-t/3;
        let idade=ciclos(self.quadro).checked_sub(ciclos(inicio))?+1;
        (idade<=65).then_some(idade as i32)
    }
    pub(crate) fn nuvem_eletrica(&self,i:usize)->Option<(P,P,P,i32,[usize;6])> {
        let e=self.pista.eletricas[i].as_ref()?;
        let idade=|q:u32| ((self.quadro-self.quadro/3).saturating_sub(q-q/3)+1) as i32;
        let q=e.fim.map_or_else(||idade(e.inicio),|t|39+idade(t));
        if q>48 {return None;}
        let contagens=super::Eletrica::contagens(q,e.cancelado);
        if contagens==[0;6] {return None;}
        let tela=|[x,y,z]:[i32;3]| {
            let (u,v)=self.pista.apresentar((x as f32,z as f32));
            (u,v+y as f32*super::S*0.8)
        };
        Some((tela(e.origem),tela(e.voo.pos),tela(e.voo.anterior),q,contagens))
    }
    pub(crate) fn perfume_em_luta(&self, i:usize)
        -> (impl Iterator<Item=(P,i32)> + '_,Option<(P,i32)>,impl Iterator<Item=(P,i32)> + '_) {
        let v=&self.pista.perfumes[i];
        let idade=move |q:u32| ((self.quadro-self.quadro/3).saturating_sub(q-q/3)+1) as i32;
        let tela=move |[x,y,z]:[i32;3]| {
            let (a,b)=self.pista.apresentar((x as f32,z as f32));
            (a,b+y as f32*super::S*0.8)
        };
        let nevoa=v.nevoa.iter().filter_map(move |&(q,[x,y,z],[dx,dz])|{
            let n=idade(q);
            if n>15 {return None;}
            let h:i32=[28,27,26,26,25,24,23,22,21,19,17,15,14,11,7][..n as usize].iter().sum();
            Some((tela([x+dx*n,y-h,z+dz*n]),n))
        });
        let onda=v.onda.and_then(|(q,pos)| (idade(q)<=20).then(||(tela(pos),idade(q))));
        let contatos=v.contatos.iter().flatten().filter_map(move |&(q,pos)|
            (idade(q)<=9).then(||(tela(pos),idade(q))));
        (nevoa,onda,contatos)
    }
    pub(crate) fn magma_em_luta(&self, i:usize) -> Option<(P,P,i32)> {
        let (4,f)=self.efeito_clipe(i)? else {return None;};
        if f.idade<27 {return None;}
        let b=f.bomba.as_ref()?;
        let tela=|[x,y,z]:[i32;3]| {
            let (a,c)=self.pista.apresentar((x as f32,z as f32));
            (a,c+y as f32*super::S*0.8)
        };
        Some((tela(b.pos),tela(b.anterior),f.idade-26))
    }
    // A cúpula e as brasas sobrevivem ao fim do ataque. Nunca retardam
    // o próximo comando. O combate avança 2 ciclos a cada 3 telas.
    pub(crate) fn explosoes_magma(&self) -> impl Iterator<Item=(P,u32)> + '_ {
        let ciclo=|q:u32| q-q/3;
        self.pista.explosoes.iter().flatten().filter_map(move |&(inicio,p)| {
            let idade=ciclo(self.quadro).saturating_sub(ciclo(inicio));
            (idade<18).then(||(self.pista.apresentar(p),idade))
        })
    }
    // Dois centros consecutivos projetados pela mesma câmera. O rastro
    // mantém a direção original mesmo se o autor já estiver recuando.
    pub(crate) fn agua_em_luta(&self, i:usize) -> Option<(P,P,i32,Option<i32>)> {
        let (20,f)=self.efeito_clipe(i)? else {return None;};
        let (p,y)=f.centro_chama?;
        let tela=|v| {
            let (x,z)=self.pista.apresentar(v);
            (x,z+y*super::S*0.8)
        };
        let atras=(p.0-f.passo_agua.0,p.1-f.passo_agua.1);
        Some((tela(p),tela(atras),f.idade-19,f.primeiro.map(|q| f.idade-q-1)))
    }
    pub(crate) fn megalo_em_luta(&self, i: usize) -> Option<(i32,Option<P>,Option<i32>)> {
        let (11,f) = self.efeito_clipe(i)? else {return None;};
        if f.interrompido && f.centro_chama.is_none() {return None;}
        let centro = f.centro_chama.map(|(p,y)| {
            let (x,z) = self.pista.apresentar(p);
            (x,z+y*super::S*0.8)
        });
        Some((f.idade,centro,f.primeiro.map(|t| f.idade-t-1)))
    }
    pub(crate) fn gelo_giga(&self,i:usize)->impl Iterator<Item=(P,u8,i32,i32,i32,i32)> + '_ {
        self.efeito_clipe(i).into_iter().filter(|(g,_)| *g==16)
            .flat_map(|(_,f)| f.gelo.iter()).map(|n|{
                let [x,y,z]=n.pos;
                let (u,v)=self.pista.apresentar((x as f32,z as f32));
                ((u,v+y as f32*super::S*0.8),n.tipo,n.idade,n.escala,n.giro,n.u)
            })
    }
    pub(crate) fn nuvens_em_luta(&self,i:usize)->impl Iterator<Item=(P,i32)> + '_ {
        self.efeito_clipe(i).into_iter().filter(|(g,_)| *g==49)
            .flat_map(|(_,f)| f.nuvens.iter()).map(|n|{
                let [x,y,z] = n.pos;
                let (u,v) = self.pista.apresentar((x as f32,z as f32));
                ((u,v+y as f32*super::S*0.8),n.idade)
            })
    }
    pub(super) fn projetil_liberado(&self, i: usize) -> bool {
        self.efeito_clipe(i).is_some_and(|(g,f)| matches!(g,1|4|5|9|10|11|12|13|14|15|16|18|19|20|7|22|23|24|32|36|40|47|49|50|54) && (f.recuperou || f.interrompido))
    }
    pub(crate) fn clipe_interrompido(&self, i: usize) -> bool {
        self.efeito_clipe(i).is_some_and(|(_, f)| f.interrompido || f.recuperou)
    }
    pub(crate) fn tempo_clipe_tecnica(&self, i: usize) -> Option<f32> {
        let (g,f) = self.efeito_clipe(i)?;
        if f.interrompido || f.recuperou { return None; }
        let ultimo = super::amostras_tecnica(g, self.pista.corpos[i].especie)? - 1;
        Some(tempo_mmd(f.idade, ultimo))
    }
    pub(in crate::combate) fn sons_clipe_tecnica(&mut self, j: &Jogo, s: &mut Som) {
        if self.atual==9 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.giro(id,f.idade);
                if matches!(f.idade,1|24) {s.giro_efeito(f.idade);}
            }
            let n=std::mem::take(&mut f.sons_giro);
            if !self.sem_alvo {for _ in 0..n {s.giro_contato();}}
            return;
        }
        if self.atual==12 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&self.pista.efeito;
            if !f.interrompido {
                s.estatica(id,f.idade);
                if f.idade==12 {s.estatica_efeito(12);}
            }
            return;
        }
        if self.atual==15 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.furacao(id,f.idade);
                if matches!(f.idade,1|27) {s.furacao_efeito(f.idade);}
            }
            if std::mem::take(&mut f.som_furacao) && !self.sem_alvo {s.furacao_contato();}
            return;
        }
        if self.atual==47 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.mergulho(id,f.idade);
                if matches!(f.idade,1|23) {s.mergulho_efeito(f.idade);}
            }
            if std::mem::take(&mut f.som_mergulho) && !self.sem_alvo {s.mergulho_contato();}
            return;
        }
        if self.atual==1 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.feixe(id,f.idade);
                if matches!(f.idade,1|28) {s.feixe_efeito(f.idade);}
            }
            if std::mem::take(&mut f.som_do_feixe) && !self.sem_alvo {s.feixe_contato();}
            return;
        }
        if self.atual==19 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.agulha(id,f.idade);
                if matches!(f.idade,1|13) {s.agulha_efeito(f.idade);}
            }
            if std::mem::take(&mut f.som_da_agulha) && !self.sem_alvo {s.agulha_contato();}
            return;
        }
        if self.atual==13 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.vento(id,f.idade);
                if matches!(f.idade,1|14) {s.vento_efeito(f.idade);}
            }
            if std::mem::take(&mut f.som_do_vento) && !self.sem_alvo {s.vento_contato();}
            return;
        }
        if self.atual==24 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {
                s.guindaste(id,f.idade);
                if f.idade==1 {s.guindaste_efeito(42);}
            }
            if f.guindaste.is_some() && matches!(f.idade,21|26) {s.guindaste_efeito(43);}
            if std::mem::take(&mut f.som_pinca) && !self.sem_alvo {s.guindaste_efeito(44);}
            return;
        }
        if self.atual==7 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&self.pista.efeito;
            if !f.interrompido {s.meltdown(id,f.idade);}
            if f.centro_meltdown.is_some() {
                match f.idade {
                    7|27 => s.meltdown_efeito(22),
                    23 => s.meltdown_efeito(2),
                    31 => s.meltdown_efeito(6),
                    _ => {}
                }
            }
            return;
        }
        if self.atual==22 {
            let i=self.atacante();
            let id=self.pista.corpos[i].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {s.aurora(id,f.idade);}
            if std::mem::take(&mut f.aurora.parar_voz) {
                s.aurora_efeito(i,0);
            } else if f.aurora.fim_raiz.is_none() {
                s.aurora_efeito(i,f.idade);
            }
            if f.aurora.som.take()==Some(7) && !self.sem_alvo {s.aurora_contato();}
            return;
        }
        if self.atual==50 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {s.arremesso(id,f.idade);}
            for n in std::mem::take(&mut f.arremesso.sons).into_iter().flatten() {
                s.arremesso_efeito(n as i32);
            }
            return;
        }
        if self.atual==23 {
            let id=self.pista.corpos[self.atacante()].especie;
            let f=&mut self.pista.efeito;
            if !f.interrompido {s.lagrima(id,f.idade);}
            if let Some(n)=f.lagrima.som.take() {s.lagrima_efeito(n as i32);}
            return;
        }
        if self.atual==40 {
            let f = &self.pista.efeito;
            if !f.interrompido {
                s.tremar(self.pista.corpos[self.atacante()].especie,f.idade);
                s.tremar_efeito(f.idade);
            }
            return;
        }
        if self.atual==14 {
            let f=&self.pista.efeito;
            if !f.interrompido {
                s.tempestade(self.pista.corpos[self.atacante()].especie,f.idade);
            }
            // SB7 pertence ao efeito lançado, uma vez por uso mesmo sem alvo.
            if !f.interrompido || f.tempestade.liberado {
                s.tempestade_efeito(f.idade);
            }
            return;
        }
        if self.atual==32 {
            let f=&self.pista.efeito;
            if !f.interrompido {
                s.veneno(self.pista.corpos[self.atacante()].especie,f.idade);
                s.veneno_efeito(f.idade);
            }
            if f.idade==60 && !self.sem_alvo {
                for _ in 0..f.contatos_area.count_ones() {s.veneno_contato();}
            }
            return;
        }
        if self.atual==5 {
            let f=&self.pista.efeito;
            if !f.interrompido {
                s.laser(self.pista.corpos[self.atacante()].especie,f.idade);
                if matches!(f.idade,1|21) {s.laser_efeito(f.idade);}
            }
            if f.idade==35 && !self.sem_alvo {
                for _ in 0..f.contatos_area.count_ones() {s.laser_contato();}
            }
            return;
        }
        if self.atual==18 {
            let f=&self.pista.efeito;
            if !f.interrompido {s.inverno(self.pista.corpos[self.atacante()].especie,f.idade);}
            if f.idade==1 || f.nevasca.liberada {s.inverno_efeito(f.idade);}
            if f.idade==56 && !self.sem_alvo {
                for _ in 0..f.nevasca.contatos.count_ones() {s.inverno_contato();}
            }
            return;
        }
        if self.atual==16 {
            if !self.pista.efeito.interrompido {
                let idade=self.pista.efeito.idade;
                s.giga(self.pista.corpos[self.atacante()].especie,idade);
                if idade==27 {s.giga_efeito(idade);}
            }
            return;
        }
        if self.atual==10 {
            if !self.pista.efeito.interrompido {
                s.nuvem(self.pista.corpos[self.atacante()].especie,self.pista.efeito.idade);
            }
            return;
        }
        if self.atual==54 {
            if !self.pista.efeito.interrompido {
                s.toss(self.pista.corpos[self.atacante()].especie,self.pista.efeito.idade);
            }
            return;
        }
        if self.atual==36 {
            if !self.pista.efeito.interrompido {
                s.perfume(self.pista.corpos[self.atacante()].especie,self.pista.efeito.idade);
            }
            return;
        }
        if self.atual == 4 {
            if !self.pista.efeito.interrompido {
                s.magma(self.pista.corpos[self.atacante()].especie, self.pista.efeito.idade);
            }
            return;
        }
        if self.atual == 49 && !self.pista.efeito.interrompido {
            s.odor(self.pista.corpos[self.atacante()].especie, self.pista.efeito.idade);
        }
        if self.atual == 20 && !self.pista.efeito.interrompido {
            s.agua(self.pista.corpos[self.atacante()].especie, self.pista.efeito.idade);
        }
        if self.atual == 11 && !self.pista.efeito.interrompido {
            s.megalo(self.pista.corpos[self.atacante()].especie, self.pista.efeito.idade);
        }
        if self.atual == 17 && !self.pista.efeito.interrompido {
            s.estatua(self.pista.corpos[self.atacante()].especie, self.pista.efeito.idade);
        }
        if !matches!(self.atual, 1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 44 | 46 | 48 | 49) || self.fase != 2 || self.pista.efeito.interrompido { return; }
        let Some(n) = super::amostras_tecnica(self.atual, self.pista.corpos[self.atacante()].especie) else {return;};
        let idade = self.pista.efeito.idade;
        let anterior = tempo_mmd(idade - 1, n - 1);
        let agora = tempo_mmd(idade, n - 1);
        let hud = std::mem::replace(&mut self.tempo, agora);
        self.sons_tecnica_ninjamon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_kokatorimon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_etemon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_garurumon(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_monte(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_guardiao(j, anterior, |slot| s.efeito(slot));
        self.sons_tecnica_raro(j, anterior, |slot| s.efeito(slot));
        self.tempo = hud;
    }
    fn trajetoria_duelo(&mut self, j: &Jogo, s: &mut Som) {
        if self.pista.efeito.encerrado {
            self.avancar_raiz_tecnica();
            self.pista.efeito.idade += 1;
        } else {
            let (mask, fim) = self.passo_do_efeito();
            let f = &mut self.pista.efeito;
            if mask != 0 && !self.sem_alvo {
                f.atingidos = mask;
                f.primeiro = Some(f.idade - 1);
                f.reagir = true;
            }
            f.encerrado = fim;
            if fim && f.atingidos == 0 && self.pista.resposta.is_none() {
                self.msg = if self.sem_alvo {
                    "Confusão   •   O golpe passou longe do alvo."
                } else {
                    "O golpe passou fora do alcance."
                }
                .into();
            }
        }
        let f = &self.pista.efeito;
        let emissao = super::perfil(self.atual).janela[0];
        self.tempo = if f.reagir {
            0.39
        } else if let Some(impacto) = f.primeiro {
            let decorrido = (f.idade - 2 - impacto).max(0);
            (0.4 + 0.05 * decorrido as f32).min(0.81)
        } else if f.encerrado {
            0.62
        } else if f.idade <= emissao {
            0.30 * (f.idade - 1) as f32 / (emissao - 1) as f32
        } else {
            (0.30 + 0.008 * (f.idade - emissao) as f32).min(0.39)
        };
        self.sons_clipe_tecnica(j, s);
    }
    fn interromper_acao(&mut self) {
        if self.atual==23 && !self.pista.efeito.lagrima.liberado {self.cortar_lagrima();}
        if self.atual==14 {self.cortar_tempestade();}
        if self.atual==12 {
            let i=self.atacante();
            if let Some(r)=&mut self.pista.estaticas[i] {
                r.interromper(self.pista.efeito.idade+1);
            }
        }
        if self.atual==15 {
            // A reação encerra a ação antes da próxima chamada de passo.
            // Eliminar só o redemoinho, preservando as partículas já emitidas.
            let i=self.atacante();
            let q=self.pista.efeito.idade+1;
            if let Some(r)=&mut self.pista.furacoes[i] {
                r.golpe.fim.get_or_insert(q);
            }
        }
        if self.atual==9 {
            if let Some(r)=&mut self.pista.giros[self.atacante()] {r.cancelar_carga();}
        }
        if self.atual==13 && self.pista.efeito.idade<14 {
            self.pista.ventos[self.atacante()]=None;
        }
        if self.atual==10 && self.pista.efeito.idade<21 {
            let i=self.atacante();
            if let Some(e)=&mut self.pista.eletricas[i] {
                e.cancelado=Some(self.pista.efeito.idade+1);
            }
        }
        if self.atual==54 {
            let i=self.atacante();
            self.pista.arremessos[i].carga=None;
        }
        let f = &mut self.pista.efeito;
        f.interrompido = true;
        // O disco remove as duas seções de Ice Statue no ciclo da reação.
        // Um contato que já entrou na fila continua válido nesse ciclo.
        if self.atual == 17 {
            f.particulas.clear();
            f.centro_chama = None;
        }
        // Em q26 a junta já foi amostrada, mas ainda não há projétil.
        if f.idade < 27 {f.bomba=None;}
        if self.atual!=22 && f.guindaste.is_none() && f.centro_meltdown.is_none() && f.particulas.is_empty() && f.nuvens.is_empty() && f.gelo.is_empty() && f.bomba.is_none() && !f.perfume_liberado && !f.veneno.liberado && !f.tempestade.liberado && !f.tremar.liberado && !f.lagrima.liberado && !f.arremesso.liberado && f.laser.idade==0 && !f.nevasca.liberada && !f.vento_em_voo && !f.giro_em_voo && !f.agulha_em_voo && !f.feixe_em_voo && !f.toss_em_voo && !f.nuvem_em_voo {
            f.encerrado = true
        }
    }
    fn acabou_acao(&mut self, j: &Jogo) -> bool {
        let f = &self.pista.efeito;
        // 2 e 43 mantêm a referência de Agumon. Os golpes com clipe
        // próprio terminam conforme a técnica e a ficha do autor.
        let duracao = match self.atual {
            1 | 4 | 5 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 7 | 22 | 23 | 24 | 32 | 36 | 40 | 47 | 50 | 54 | 38 | 44 | 46 | 48 | 49 => super::fim_clipe(self.atual, self.pista.corpos[self.atacante()].especie),
            2 => 26,
            _ => 42,
        };
        // Numa troca de danos os dois números continuam visíveis durante a
        // reação. Um ataque interrompido antes do contato sai de imediato.
        let pronto = if f.interrompido {
            f.primeiro.is_none_or(|t| f.idade >= t + 9)
        } else {
            f.idade >= duracao
        };
        let fim = f.encerrado && !f.reagir && pronto;
        // O projétil pode durar mais que a pose do autor. O autor
        // começa a pausa no fim do clipe, mesmo com o tiro em voo.
        let liberar = (fim || (matches!(self.atual,1|4|5|9|10|11|12|13|14|15|16|18|19|20|7|22|23|24|32|36|40|47|49|50|54) && pronto)) && !f.interrompido && !f.recuperou;
        if liberar && self.carga_no_campo(j) {
            // BTL_tickCooldownState inicia na saída do clipe, inclusive
            // para a resposta paralela. Reagir a dano usa outro contador.
            let i = self.atacante();
            self.lados[i].espera = 40;
            self.pista.corpos[i].mover_na_pausa = true;
        }
        if liberar && matches!(self.atual,1|4|5|9|10|11|12|13|14|15|16|18|19|20|7|22|23|24|32|36|40|47|49|50|54) { self.pista.efeito.recuperou = true; }
        fim
    }
    pub(in crate::combate) fn avancar_duelo(&mut self, j: &mut Jogo, s: &mut Som) {
        if self.quadro % 3 == 0 {
            return;
        }
        let inicial = self.atacante();
        // A fila do ciclo anterior prolonga a defesa se o alvo ainda
        // atravessa a mesma nuvem. Não criar nova tentativa de golpe.
        for i in 0..2 {
            if let Some((16|49,f))=self.efeito_clipe(i) {
                let k=1-i;
                if f.cobertura & f.defesas & (1<<k) != 0 {
                    self.pista.corpos[k].bloqueio=12;
                }
            }
        }
        let ambos = self.pista.resposta.is_some();
        let mut ferido = [false; 2];
        // Aplicar os dois contatos que já foram registrados, mesmo que a
        // reação do primeiro lado interrompa o golpe do segundo.
        for alvo in 0..2 {
            if self.atacante() == alvo {
                if !ambos {
                    continue;
                }
                self.alternar_acao();
            }
            ferido[alvo] = self.receber_impacto(j, s);
        }
        if self.atacante() != inicial {
            self.alternar_acao()
        }
        if j.f.pv <= 0 || !self.vivo(1) {
            self.encerrar_resposta();
            self.concluir(j, s);
            return;
        }
        if !ambos && !ferido[1 - inicial] {
            self.tentar_resposta(j,s)
        }
        if ferido[inicial] {
            self.interromper_acao()
        }
        self.trajetoria_duelo(j, s);
        let fim = self.acabou_acao(j);
        if ambos {
            self.alternar_acao();
            if ferido[1 - inicial] {
                self.interromper_acao()
            }
            self.trajetoria_duelo(j, s);
            let fim2 = self.acabou_acao(j);
            if fim && !fim2 {
                self.encerrar_resposta();
                return;
            }
            self.alternar_acao();
            if fim2 {
                self.encerrar_resposta()
            }
        }
        if fim {
            self.tempo = 0.;
            self.fase = 0;
            self.especial = false;
            self.revisar_alvos(j);
        }
    }
}

#[test]
fn meltdown_cancelamento_antes_e_depois_da_emissao() {
    use super::testes_movimento::{partida_meltdown,ciclo_de_luta};
    // Repetir 05fila6..9+ do disco. Antecipar só a entrada de Sonic Jab
    // na fila. O controlador do duelo decide reação, corte e sobrevivência.
    for corte in [6,7,8,9] {
        let (mut j,mut l)=partida_meltdown(5,1);
        let mut s=Som::silencioso();
        l.lados[1].golpes=[43,255,255,255];
        l.lados[1].pesos=[100,0,0,0];
        l.lados[1].ritmo=100;
        l.rivais[0].pm=600;
        j.regras.golpes[43].acerto=100;
        for q in 1..=72 {
            if q==2 {
                l.lados[1].espera=0;l.lados[1].ritmo=100;
                let (x,z)=l.pista.corpos[0].p;
                l.pista.corpos[1].p=(x+l.pista.soma(0,1) as f32,z);
            }
            if q==corte {
                let r=l.pista.resposta.as_mut().expect("Sonic Jab");
                assert_eq!(r.disparo.tecnica,43);
                r.efeito.reagir=true;
                r.efeito.encerrado=true;
                r.efeito.primeiro=Some(q-2);
                r.efeito.atingidos=1;
            }
            ciclo_de_luta(&mut j,&mut l,&mut s);
            for lado in &mut l.lados {lado.espera=9000;}
            assert_eq!(j.f.pv<2400,q>=corte,"corte {corte} q{q}");
            assert_eq!(j.f.pm,282);
            assert_eq!(l.quadro_meltdown(0).is_some(),corte>7 && (7..=54).contains(&q),"corte {corte} q{q}");
            assert_eq!(l.rivais[0].pv<9999,corte>7 && q>=48,"corte {corte} q{q}");
        }
    }
}
