//! Poop Spd Toss • EFE 306. Um tiro por ação. A trajetória fornece
//! os pontos do desenho, do rastro e da tentativa de dano.
use super::{arremesso::Arremesso, delta, fumaca_arremesso::Fumaca, origem_arremesso,
    reacao, Corpo, Duelo, EfeitoFisico, Pista};

fn pe(c:Corpo)->[i32;3] {
    let [x,z]=Pista::mundo_praca(c.p);
    [x,0,z]
}

#[derive(Default)]
pub(crate) struct Rastro {
    pub corpo:Option<([i32;3],i32,i32)>,
    pub impacto:Option<([i32;3],i32)>,
    pub fumaca:Vec<Fumaca>,
    emissao:Option<[i32;3]>,
}

impl Rastro {
    fn tique(&mut self) {
        self.corpo=None;
        self.impacto=self.impacto.and_then(|(p,q)|(q<8).then_some((p,q+1)));
    }
}

impl EfeitoFisico {
    pub(super) fn avancar_arremesso(&mut self,corpos:&[Corpo;4],i:usize,vivos:u8,
        rumo:i32,rastro:&mut Rastro)->u8 {
        let q=self.idade;
        let c=corpos[i];
        let origem=if q<=21 && !self.interrompido {
            let [x,_,z]=pe(c);
            let (dx,y,dz)=origem_arremesso::origem(c.especie as usize,q,rumo)
                .expect("Origem de Poop Spd Toss");
            [x+dx,y,z+dz]
        } else {[0;3]};
        let mut ordem=[0,1,2,3];
        ordem.sort_unstable_by_key(|&k|(corpos[k].indice_mapa,k));
        let mut marcas=0;
        for (bit,&k) in ordem.iter().enumerate() {
            if corpos[k].invulneravel>0 || corpos[k].reacao>0 {marcas|=1<<bit;}
        }
        let contato=self.arremesso.passo(q,self.interrompido,origem,rumo,marcas,|p|{
            let mut m=0;
            for (bit,&k) in ordem.iter().enumerate() {
                let o=corpos[k];
                if vivos & (1<<k)!=0 && Arremesso::toca(p,pe(o),o.raio,o.altura) {m|=1<<bit;}
            }
            m
        });
        let a=&self.arremesso;
        rastro.emissao=a.rastro;
        if let Some(p)=a.impacto {rastro.impacto=Some((p,1));}
        if q<21 && !self.interrompido {
            rastro.corpo=a.centro.map(|p|(p,a.rumo,q));
        } else if a.liberado && a.impacto.is_none() && a.fim.is_none() {
            rastro.corpo=Some((a.pos,a.rumo,q));
        }
        let mut novos=0u8;
        self.cobertura=0;
        for (bit,&k) in ordem.iter().enumerate() {
            if a.cobertura & (1<<bit)!=0 {self.cobertura|=1<<k;}
            if contato & (1<<bit)==0 {continue;}
            let [x,_,z]=a.impacto.expect("contato de Poop Spd Toss");
            let [ax,az]=Pista::mundo_praca((0.,0.));
            self.impacto[k]=Some(((x-ax) as f32,(z-az) as f32));
            novos|=1<<k;
        }
        self.contatos_area=novos;
        novos
    }
}
impl Duelo {
    pub(in crate::combate) fn iniciar_arremesso(&mut self) {
        let i=self.atacante();
        let d=self.pista.disparo.unwrap();
        let (dx,dz)=delta(d.origem,d.destino);
        self.pista.efeito.avancar_arremesso(&self.pista.corpos,i,0,reacao::angulo(dx,dz),
            &mut self.pista.rastros_arremesso[i]);
    }
    pub(in crate::combate) fn rastros_arremesso(&mut self) {
        if self.quadro%3==0 {return;}
        for r in &mut self.pista.rastros_arremesso {r.tique();}
    }
    pub(in crate::combate) fn mover_fumaca(&mut self) {
        if self.quadro%3==0 {return;}
        // A rotina CD02 usa dois sorteios ao criar cada partícula, depois
        // mais dois por partícula ativa, incluindo as recém-criadas.
        for r in &mut self.pista.rastros_arremesso {
            Fumaca::atualizar(&mut r.fumaca,r.emissao.take(),&mut self.semente);
        }
    }
    pub(crate) fn rastro_arremesso(&self,i:usize)->&Rastro {
        &self.pista.rastros_arremesso[i]
    }
    pub(crate) fn placa_arremesso(&self,i:usize)->Option<f32> {
        if self.atual!=50 || self.dano(i)<=0 {return None;}
        let t=self.pista.contatos_arremesso[i]?;
        let n=(self.quadro-self.quadro/3).checked_sub(t-t/3)? as i32;
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
