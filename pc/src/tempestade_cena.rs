//! Confused Storm. Cada uso conserva o próprio rastro depois da saída
//! da ação, inclusive quando outro lutador já está atacando.
use super::{Corpo, Duelo, Pista, P, S, origem_tempestade, temporal::Temporal};

#[derive(Default)]
pub(super) struct Cena {
    pub(super) desenho: Temporal,
    q: i32,
    solta: bool,
    pe: [i32; 3],
    rumo: i32,
    sorte: u32,
}

impl Cena {
    pub(super) fn atualizar(
        rastros: &mut Vec<Self>, q: i32, cortou: bool, fim: bool, recuperou: bool, c: Corpo,
        rumo: i32, sorte: u32,
    ) {
        if q == 1 {
            rastros.push(Self { sorte, ..Self::default() });
        }
        let Some(cena) = rastros.last_mut().filter(|t| !t.solta) else { return };
        let [x,z] = Pista::mundo_praca(c.anterior.unwrap_or(c.p));
        let junta = if (60..=81).contains(&q) {
            // API45 amostra o osso da pose atual depois da passada.
            let [x,z] = Pista::mundo_praca(c.p);
            let anim = c.postura;
            let id = c.especie as usize;
            let em_campo = if recuperou || cortou {
                origem_tempestade::postura(id,anim.clipe,anim.quadro.saturating_sub(1),rumo)
            } else { None };
            em_campo.or_else(|| origem_tempestade::origem(id,q,rumo))
                .map(|(dx,y,dz)| [x+dx,y,z+dz])
        } else { None };
        cena.pe = [x,0,z];
        cena.rumo = rumo;
        cena.q = q;
        cena.desenho.passo(q,cortou,cena.pe,rumo,junta,&mut cena.sorte);
        cena.solta = fim;
    }

    fn residual(&mut self,c:Corpo,destino:P) {
        let [x,z]=Pista::mundo_praca(c.p);
        self.pe=[x,0,z];
        let (dx,dz)=super::delta(c.p,destino);
        self.rumo=super::reacao::angulo(dx,dz);
        self.q += 1;
        self.desenho.passo(self.q,true,self.pe,self.rumo,None,&mut self.sorte);
    }
}

impl Duelo {
    // A luta entra no primeiro ciclo ao confirmar a ação. O movimento
    // comum só avança do segundo ciclo em diante.
    pub(in crate::combate) fn iniciar_tempestade(&mut self) {
        let i=self.atacante();
        let d=self.pista.disparo.unwrap();
        let (dx,dz)=super::delta(d.origem,d.destino);
        let f=&mut self.pista.efeito;
        f.tempestade.passo(1,false,0,[None;4]);
        Cena::atualizar(&mut self.pista.temporais[i],1,false,false,false,
            self.pista.corpos[i],super::reacao::angulo(dx,dz),f.sorte);
    }

    // Ao cortar antes do ciclo 25 não há filho de dano. As faixas de
    // abertura e o aro já emitido continuam até o último desenho.
    pub(super) fn cortar_tempestade(&mut self) {
        let i = self.atacante();
        if self.pista.efeito.tempestade.liberado { return; }
        let destino=self.pista.corpos[if i==0 {self.ativo} else {0}].p;
        if let Some(c) = self.pista.temporais[i].last_mut().filter(|c| !c.solta) {
            c.solta = true;
            c.residual(self.pista.corpos[i],destino);
        }
    }
    pub(in crate::combate) fn rastros_tempestade(&mut self) {
        if self.quadro%3 == 0 {return;}
        for (i,lista) in self.pista.temporais.iter_mut().enumerate() {
            let destino=self.pista.corpos[if i==0 {self.ativo} else {0}].p;
            lista.retain_mut(|c| {
                if !c.solta {return true;}
                if !c.desenho.ativo() {return false;}
                c.residual(self.pista.corpos[i],destino);
                c.desenho.ativo()
            });
        }
    }
    pub(crate) fn temporais(&self, i: usize) -> impl Iterator<Item=&Temporal> {
        self.pista.temporais[i].iter().map(|c| &c.desenho)
    }
    pub(crate) fn projetar_tempestade(&self,[x,y,z]:[i32;3]) -> P {
        let [ax,az] = Pista::mundo_praca((0.,0.));
        let (u,v) = self.pista.apresentar(((x-ax) as f32,(z-az) as f32));
        (u,v+y as f32*S*0.8)
    }
    pub(crate) fn placa_tempestade(&self,i:usize) -> Option<f32> {
        if self.fase != 0 || self.atual != 14 || self.dano(i)<=0 {return None;}
        let autor = if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let t=self.pista.contato_tempestade[autor]?;
        let n=(self.quadro-self.quadro/3).checked_sub(t-t/3)? as i32;
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
