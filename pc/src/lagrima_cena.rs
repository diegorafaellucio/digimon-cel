//! Tear Drop • EFE 279. A colisão e a imagem usam o mesmo corpo.
//! Os sorteios dos respingos não alteram o acerto nem o estado do atingido.
use super::{delta, lagrima::Lagrima, reacao, respingo::Respingo, Corpo, Duelo, EfeitoFisico, Pista};

fn pe(c: Corpo) -> [i32;3] {
    let [x,z] = Pista::mundo_praca(c.p);
    [x,0,z]
}

#[derive(Default)]
pub(crate) struct Gotas {
    pub q:i32,
    pub fonte: Option<([i32;3],i32)>,
    pub anel: Option<([i32;3],i32)>,
    pub gota: Option<([i32;3],i32,i32)>,
    pub respingos:Vec<Respingo>,
    sorte:[u32;2],
}

impl Gotas {
    fn residual(&mut self)->bool {
        self.q+=1;
        if self.q>26 {self.anel=None;}
        self.respingos.retain_mut(Respingo::passo);
        self.anel.is_some() || !self.respingos.is_empty()
    }
}

impl EfeitoFisico {
    pub(super) fn avancar_lagrima(&mut self, corpos:&[Corpo;4], i:usize, alvo:usize, vivos:u8) -> u8 {
        let q=self.idade;
        let c=corpos[alvo];
        let olhar=if alvo==0 {corpos[i].p} else {corpos[0].p};
        let (dx,dz)=delta(c.p,olhar);
        let rumo=c.marcha_mira.map(|(_,r)|r).unwrap_or_else(||reacao::angulo(dx,dz));
        // A primeira ficha elegível na ordem de entidades do mapa recebe a
        // única tentativa de dano, que pode ser bloqueada no ciclo seguinte.
        let mut ordem=[0,1,2,3];
        ordem.sort_unstable_by_key(|&k|(corpos[k].indice_mapa,k));
        let mut marcas=0;
        for (bit,&k) in ordem.iter().enumerate() {
            if corpos[k].invulneravel>0 || corpos[k].reacao>0 {marcas|=1<<bit;}
        }
        let contato=self.lagrima.passo(q,self.interrompido,pe(c),rumo,c.altura,marcas,|p|{
            let mut m=0;
            for (bit,&k) in ordem.iter().enumerate() {
                let o=corpos[k];
                if vivos & (1<<k)!=0 && Lagrima::toca(p,pe(o),o.raio,o.altura) {m|=1<<bit;}
            }
            m
        });
        let a=&self.lagrima;
        let g=&mut self.gotas;
        g.q=q;
        if q==1 {g.sorte=[0xf1e3_ac68,0xf046_eced];}
        if q<=14 && !self.interrompido {
            g.fonte=a.centro.map(|p|(p,g.fonte.map_or(rumo,|(_,r)|r)));
            if q%2==0 {
                let [x,_,z]=pe(corpos[i]);
                g.respingos.push(Respingo::novo([x,-corpos[i].altura,z],&mut g.sorte));
            }
        } else {g.fonte=None;}
        if (5..=11).contains(&q) && !self.interrompido {
            g.anel=a.centro.map(|p|(p,g.anel.map_or(rumo,|(_,r)|r)));
        }
        if q>26 || (self.interrompido && !a.liberado) {g.anel=None;}
        g.gota=a.pos.map(|p|(p,a.idade,a.fase));
        if let Some(p)=a.impacto {
            for _ in 0..30 {g.respingos.push(Respingo::novo(p,&mut g.sorte));}
        }
        g.respingos.retain_mut(Respingo::passo);
        let mut novos=0u8;
        self.cobertura=0;
        for (bit,&k) in ordem.iter().enumerate() {
            if a.cobertura & (1<<bit)!=0 {self.cobertura|=1<<k;}
            if contato & (1<<bit)==0 {continue;}
            let [x,_,z]=a.impacto.expect("contato de Tear Drop");
            let [ax,az]=Pista::mundo_praca((0.,0.));
            self.impacto[k]=Some(((x-ax) as f32,(z-az) as f32));
            novos|=1<<k;
        }
        self.contatos_area=novos;
        novos
    }
}

impl Duelo {
    pub(in crate::combate) fn reacao_restante(&self,i:usize)->u8 {
        self.pista.corpos[i].reacao
    }
    pub(in crate::combate) fn acao_em_curso(&self,i:usize)->bool {
        matches!(self.fase,1|2) && (self.atacante()==i || self.pista.resposta.is_some())
            && !self.projetil_liberado(i)
    }
    pub(in crate::combate) fn iniciar_lagrima(&mut self) {
        let i=self.atacante();
        let alvo=self.pista.disparo.unwrap().alvo;
        self.pista.efeito.avancar_lagrima(&self.pista.corpos,i,alvo,0);
    }
    pub(super) fn cortar_lagrima(&mut self) {
        // A coroa de q5 é cancelável. A partir de q11 é um anel
        // independente que continua desenhado mesmo ao cortar em q12.
        let i=self.atacante();
        let mut g=std::mem::take(&mut self.pista.efeito.gotas);
        g.fonte=None;
        g.gota=None;
        if g.q<11 {g.anel=None;}
        if g.residual() {self.pista.residuos_lagrima[i].push(g);}
    }
    pub(in crate::combate) fn rastros_lagrima(&mut self) {
        if self.quadro%3==0 {return;}
        for lista in &mut self.pista.residuos_lagrima {lista.retain_mut(Gotas::residual);}
    }
    pub(crate) fn desenhos_lagrima(&self,i:usize)->impl Iterator<Item=&Gotas> {
        self.pista.residuos_lagrima[i].iter().chain(self.gotas(i))
    }
    pub(crate) fn gotas(&self,i:usize)->Option<&Gotas> {
        let (23,f)=self.efeito_clipe(i)? else {return None;};
        Some(&f.gotas)
    }
    pub(crate) fn placa_lagrima(&self,i:usize)->Option<f32> {
        if self.atual!=23 || self.dano(i)<=0 {return None;}
        let t=self.pista.contatos_lagrima[i]?;
        let n=(self.quadro-self.quadro/3).checked_sub(t-t/3)? as i32;
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
