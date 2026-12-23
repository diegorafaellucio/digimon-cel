//! Meltdown, EFE 263. O filho da raiz consulta os pés só no nascimento.
//! A zona de dano e o ponto na lateral da vítima têm origens diferentes.
use super::{aurora_cena::lateral, Corpo, Duelo, EfeitoFisico, Pista};

fn pe(c: Corpo) -> [i32;3] {
    let [x,z] = Pista::mundo_praca(c.p);
    [x,0,z]
}

fn toca(centro:[i32;3], alvo:[i32;3], raio:i32) -> bool {
    let x=i64::from(centro[0])-i64::from(alvo[0]);
    let z=i64::from(centro[2])-i64::from(alvo[2]);
    let r=i64::from(raio);
    x*x+z*z <= 1630*1630+r*r
}

impl EfeitoFisico {
    pub(super) fn avancar_meltdown(&mut self, corpos:&[Corpo;4], i:usize, vivos:u8) -> u8 {
        self.cobertura=0;
        self.contatos_area=0;
        if self.idade==7 && !self.interrompido {
            self.centro_meltdown=Some(pe(corpos[i]));
        }
        if self.idade!=47 {return 0;}
        let Some(centro)=self.centro_meltdown else {return 0;};
        let [ax,az]=Pista::mundo_praca((0.,0.));
        for (k,&o) in corpos.iter().enumerate() {
            let bit=1<<k;
            if k==i || vivos & bit==0 || !toca(centro,pe(o),o.raio) {continue;}
            self.cobertura|=bit;
            if o.invulneravel>0 || o.reacao>0 {continue;}
            let p=lateral(pe(corpos[i]),pe(o),o.raio,o.altura);
            self.impacto[k]=Some(((p[0]-ax) as f32,(p[2]-az) as f32));
            self.contatos_area|=bit;
        }
        self.contatos_area
    }
}

impl Duelo {
    pub(crate) fn quadro_meltdown(&self,i:usize) -> Option<([i32;3],i32)> {
        let (inicio,p)=self.pista.brasas[i]?;
        let ciclos=|t:u32| t-t/3;
        let idade=7+(ciclos(self.quadro)-ciclos(inicio)) as i32;
        (idade<=54).then_some((p,idade))
    }
}

#[test]
fn meltdown_limites_do_raio_no_plano() {
    for (p,esperado) in [([1630,0,120],true), ([1630,0,121],false),
        ([-1634,2500,0],true), ([-1635,0,0],false)] {
        assert_eq!(toca([0;3],p,120),esperado);
    }
}
