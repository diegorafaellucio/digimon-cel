//! Spinning Shot 9 (EFE 265). O alvo de cada tiro é fixado ao nascer.
//! Todas as posições e ângulos são os inteiros do campo antes da projeção.
use super::reacao::{angulo, girar};

type Ponto = [i32; 3];

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bola {
    pub pos: Ponto,
    pub rumo: i32,
    pub idade: i32,
    pub fim: Option<i32>,
    /// Bit único no instante do contato. Continua zero ao expirar sem alvo.
    pub vitima: u8,
    mira: Ponto,
    curva: i32,
}

impl Bola {
    /// O SLUS usa metade das dimensões brutas do alvo. A caixa do tiro
    /// mede 100, 700 e 100 por lado a partir do centro (EFE +13A6..+13CA).
    pub(super) fn toca(pos: Ponto, pe: Ponto, raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 100 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 700 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 100 + (raio >> 1)
    }

    fn mover(&mut self) {
        // API 0D, BTL_REL +1A2AC. Primeiro expressa o alvo na base do
        // tiro. A inversão dos eixos na chamada de angulo é intencional.
        if self.curva != 0 {
            let dx = i32::from((self.mira[0] - self.pos[0]) as i16);
            let dz = i32::from((self.mira[2] - self.pos[2]) as i16);
            let [x, z] = girar(dx, dz, -self.rumo);
            let mut delta = (1024 - angulo((z >> 12) as f32, (x >> 12) as f32)) & 4095;
            if delta > 2048 {
                delta -= 4096;
            }
            // A RAM guarda o acumulado, reduzido a uma volta só no seno.
            self.rumo += delta.clamp(-self.curva, self.curva);
        }
        let [x, z] = girar(0, -85 * 8, self.rumo);
        self.pos[0] += x >> 15;
        self.pos[2] += z >> 15;
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Rajada {
    /// Índices 0 e 1 são as laterais, índice 2 é o tiro central.
    pub bolas: [Bola; 3],
    // O filho central ocupa o primeiro registro livre do EFE, mesmo
    // quando uma lateral desapareceu antes do q27 (87-cruza).
    ordem: [Option<usize>; 3],
    fila: [u8;3],
}

impl Rajada {
    /// Nunca indica que o lançador foi interrompido. O chamador ainda
    /// deve aguardar q27 se outra emissão continua prevista.
    pub(super) fn fim(&self) -> bool {
        self.ordem.iter().all(Option::is_none)
    }

    /// Chamar uma vez por ciclo, incluindo q24 e q27. Apenas para essas
    /// emissões, passar Some((junta mundial, rumo inicial, pé da mira)).
    /// Se o lançamento foi interrompido, passar None e seguir movendo.
    /// A máscara de caixas inclui aliados, excluindo apenas o próprio autor.
    /// Os bits seguem a ordem dos slots de entidade.
    pub(super) fn passo(
        &mut self,
        q: i32,
        origem: Option<(Ponto, i32, Ponto)>,
        marcados: u8,
        mut caixas: impl FnMut(Ponto) -> u8,
    ) -> u8 {
        if let Some((pos, rumo, mira)) = origem {
            let emitir = match q {
                24 => 0..2,
                27 => 2..3,
                _ => 0..0,
            };
            for i in emitir {
                if self.bolas[i].idade != 0 {
                    continue;
                }
                if let Some(slot) = self.ordem.iter_mut().find(|p| p.is_none()) {
                    *slot = Some(i);
                    self.bolas[i] = Bola {
                        pos,
                        rumo: rumo + [730, -730, 0][i],
                        mira,
                        curva: if i == 2 { 0 } else { 60 },
                        ..Bola::default()
                    };
                }
            }
        }
        let mut novos = 0;
        self.fila=[0;3];
        for (ordem,slot) in self.ordem.iter_mut().enumerate() {
            let Some(i) = *slot else { continue };
            let b = &mut self.bolas[i];
            b.idade += 1;
            // Ambos os prazos terminam em q47, antes do novo passo.
            if b.idade < (if i == 2 { 21 } else { 24 }) {
                b.mover();
                // API 06 pula os já marcados. Se não sobrou ninguém,
                // a bola prossegue, podendo acertar em outro ciclo.
                let livres = caixas(b.pos) & !(marcados | novos);
                if livres == 0 {
                    continue;
                }
                b.vitima = livres & livres.wrapping_neg();
                self.fila[ordem]=b.vitima;
                novos |= b.vitima;
            }
            b.fim = Some(q);
            *slot = None;
        }
        novos
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn primeiras_laterais_de_greymon() {
        let mut r = Rajada::default();
        let o = ([1460, -160, 1298], 1025, [700, 0, 1300]);
        assert_eq!(r.passo(24, Some(o), 0, |_| 0), 0);
        assert_eq!(r.bolas[0].pos, [1416, -160, 1370]);
        assert_eq!(r.bolas[1].pos, [1415, -160, 1225]);
        assert_eq!((r.bolas[0].rumo, r.bolas[1].rumo), (1695, 355));
        for q in 25..=46 {
            r.passo(q, None, 0, |_| 0);
        }
        assert_eq!(r.bolas[0].pos, [-161, -160, 1313]);
        assert_eq!(r.bolas[1].pos, [-161, -160, 1266]);
        assert_eq!(r.passo(47, None, 0, |_| panic!()), 0);
        assert!(r.fim());
    }
    #[test]
    fn ordem_e_consumo_de_marcas() {
        let o = Some(([1460, -160, 1298], 1025, [700, 0, 1300]));
        let mut r = Rajada::default();
        assert_eq!(r.passo(24, o, 4, |_| 12), 8);
        assert_eq!(r.bolas[0].vitima, 8);
        assert_eq!(r.bolas[1].vitima, 0);
        assert_eq!(r.passo(25, None, 0, |_| 12), 4);
        assert!(r.fim());
        r.passo(26, None, 0, |_| 0);
        r.passo(27, o, 2, |_| 2);
        assert_eq!(r.bolas[2].pos, [1375, -160, 1298]);
        assert!(!r.fim());
        assert_eq!(r.passo(28, None, 0, |_| 2), 2);
        assert!(r.fim());
    }
}

use super::{Corpo,Duelo,EfeitoFisico,Pista,P,S,delta,origem_giro};

type Rastro=(u32,Ponto,i32);
pub(super) struct Disparos {
    pub(super) rajada: Rajada,
    rumo: i32,
    carga: Option<(Ponto,Ponto,i32)>,
    rastros: Vec<Rastro>,
    contatos: [Option<u32>;4],
}

fn decorrido(agora:u32,q:u32)->i32 {
    ((agora-agora/3).saturating_sub(q-q/3)) as i32
}
fn pe(p:P)->Ponto {
    let [x,z]=Pista::mundo_praca(p);
    [x,0,z]
}
fn tela(pista:&Pista,[x,y,z]:Ponto)->P {
    let [x0,z0]=Pista::mundo_praca((0.,0.));
    let (a,b)=pista.apresentar(((x-x0) as f32,(z-z0) as f32));
    (a,b+y as f32*S*0.8)
}

impl Disparos {
    pub(super) fn cancelar_carga(&mut self) {self.carga=None;}

    fn preparar(&mut self, q:i32, autor:Corpo, alvo:Corpo) -> (Ponto,i32,Ponto) {
        // API 05 mede a junta antes da rotação de 58. Só o brilho de
        // 20(1) usa a nova direção. Na emissão a mira é a última matriz
        // pronta dos pés do alvo, que fica fixa na bola.
        let antigo=self.rumo;
        let [ax,_,az]=pe(autor.p);
        let id=autor.especie as usize;
        let (x,y,z)=origem_giro::origem(id,q,antigo).unwrap();
        let (dx,dz)=delta(autor.p,alvo.p);
        self.rumo=angulo(dx,dz);
        let (u,v,w)=origem_giro::brilho(id,q,self.rumo).unwrap_or((x,y,z));
        self.carga=Some(([ax+x,0,az+z],[ax+u,v,az+w],q));
        ([ax+x,y,az+z],antigo,pe(alvo.anterior.unwrap_or(alvo.p)))
    }

    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, alvo:usize, vivos:u8) -> (u8,bool) {
        let q=f.idade;
        let origem=if q<=38 && !f.interrompido {
            let raiz=self.preparar(q,corpos[autor],corpos[alvo]);
            matches!(q,24|27).then_some(raiz)
        } else {
            self.carga=None;
            None
        };
        if q<24 {return (0,f.interrompido);}
        let mut ids=[0,1,2,3];
        ids.sort_unstable_by_key(|&k|(vivos&(1<<k)==0,corpos[k].indice_mapa,k));
        let ordem=&ids[..vivos.count_ones() as usize];
        let mut marcas=0;
        for (bit,&k) in ordem.iter().enumerate() {
            let c=corpos[k];
            if c.invulneravel>0 || c.reacao>0 {marcas|=1<<bit;}
        }
        let fila=self.rajada.passo(q,origem,marcas,|p|{
            let mut mask=0;
            for (n,&k) in ordem.iter().enumerate() {
                let c=corpos[k];
                if Bola::toca(p,pe(c.p),c.raio,c.altura) {mask|=1<<n;}
            }
            mask
        });
        let para_lado=|bit:u8| ordem[bit.trailing_zeros() as usize];
        f.sons_giro=fila.count_ones() as u8;
        f.fila_giro=self.rajada.fila.map(|bit|(bit!=0).then(||para_lado(bit)));
        let mut resultado=0;
        let [x0,z0]=Pista::mundo_praca((0.,0.));
        self.rastros.retain(|&(t,_,_)|decorrido(quadro,t)<5);
        for b in &self.rajada.bolas {
            if b.fim==Some(q) && b.vitima!=0 {
                let k=para_lado(b.vitima);
                resultado|=1<<k;
                self.contatos[k]=Some(quadro);
                f.impacto[k]=Some(((b.pos[0]-x0) as f32,(b.pos[2]-z0) as f32));
            } else if b.idade>0 && b.fim.is_none() {
                self.rastros.push((quadro,b.pos,b.rumo));
            }
        }
        f.giro_em_voo=!self.rajada.fim();
        // O último quadro da carga ainda é visível no ciclo 38.
        (resultado,!f.giro_em_voo && (q>=38 || f.interrompido))
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_giro(&mut self) {
        let i=self.atacante();
        let alvo=self.pista.disparo.unwrap().alvo;
        let a=self.pista.corpos[i];
        let c=self.pista.corpos[alvo];
        let (dx,dz)=delta(a.p,c.p);
        let mut r=Disparos{rajada:Rajada::default(),rumo:angulo(dx,dz),
            carga:None,rastros:Vec::with_capacity(15),contatos:[None;4]};
        r.preparar(1,a,c);
        self.pista.giros[i]=Some(r);
    }
    pub(crate) fn carga_giro(&self,i:usize)->Option<(P,P,i32,i32)> {
        let r=self.pista.giros[i].as_ref()?;
        let (p,o,q)=r.carga?;
        let (golpe,f)=self.efeito_clipe(i)?;
        if golpe!=9 || f.idade!=q || f.interrompido {return None;}
        Some((tela(&self.pista,p),tela(&self.pista,o),q,self.pista.corpos[i].raio))
    }
    pub(crate) fn rastros_giro(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        self.pista.giros[i].iter().flat_map(|r|r.rastros.iter())
            .filter_map(move |&(t,p,rumo)|{
                let n=decorrido(self.quadro,t)+1;
                (n<=5).then(||(tela(&self.pista,p),rumo,n))
            })
    }
    pub(crate) fn placa_giro(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=9 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let t=self.pista.giros[autor].as_ref()?.contatos[i]?;
        let n=decorrido(self.quadro,t);
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
