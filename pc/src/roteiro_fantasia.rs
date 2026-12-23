// OMOC02 / 81. A posição inicial continua fixa durante a animação.
// A evolução é a do jogo. O texto 3 só aparece depois de trocar a espécie.
#[derive(Copy, Clone)]
pub(crate) struct CenaFantasia {
    pub(crate) i:u8,
    pub(crate) id:u32,
    pub(crate) origem:Option<(Pe,Pe)>,
    pub(crate) reexame:bool,
    pub(crate) entrada:bool,
    pub(crate) q:f32,
    pub(crate) movimento:bool,
}
impl CenaFantasia {
    fn nova(id:u32,reexame:bool)->Self{
        Self{i:0,id,reexame,origem:None,entrada:true,q:0.,movimento:true}
    }
    fn duracao(&self)->f32 {
        let (t,p)=self.origem.unwrap_or(((433.,273.),(415.,300.)));
        duracao_fantasia(self.i,self.entrada,t,p,self.id)
    }
    fn armar(&mut self,i:u8,entrada:bool) {
        self.i=i;
        self.entrada=entrada;
        self.q=0.;
        self.movimento=self.duracao()>0.;
    }
}

pub(crate) fn pausa_fantasia(j:&crate::jogo::Jogo)->bool {
    j.pc.fantasia.is_some_and(|f| f.movimento)
}

pub(crate) fn quadro_fantasia(j:&mut crate::jogo::Jogo,area:usize,t:Pe,p:Pe)->Option<PlanoCanion> {
    if area!=145 || !j.f.original || j.modo!=crate::jogo::Modo::Conversa {return None;}
    let f=j.pc.fantasia.as_mut()?;
    let (t,p)=*f.origem.get_or_insert((t,p));
    let mut plano=plano_fantasia(f.i,f.entrada,f.q,j.pc.tempo_fala*20.,t,p,f.id);
    if f.reexame {
        let pe=tela_emon(queda_emon(24.));
        plano.atores[2]=AtorCanion::novo(138,pe,-0.30706).pose(28,24.);
        plano.atores[0].angulo=olhar_gc(t,pe);
    }
    Some(plano)
}

fn fala_fantasia(j:&mut crate::jogo::Jogo,mut f:CenaFantasia,i:u8){
    f.armar(i,true);
    j.pc.fantasia=Some(f);
    let exibiu=crate::original::continuacao(j);
    debug_assert!(exibiu,"fala {i} da fantasia");
}

pub(crate) fn depois_da_fantasia(j:&mut crate::jogo::Jogo){
    if let Some(f)=j.pc.fantasia {
        if f.i==2 && f.id==11 && j.f.amigo==14 {
            fala_fantasia(j,f,3);
        }
    }
}

fn fechar_fala_fantasia(j:&mut crate::jogo::Jogo,mut f:CenaFantasia){
    use crate::jogo::Modo;
    match f.i {
        0 if !f.reexame=>fala_fantasia(j,f,1),
        1=>fala_fantasia(j,f,if f.id==11 {2}else{4}),
        2=>{
            // DG.SCN / 145. Remover a fantasia, evoluir o parceiro e
            // reusar o mesmo relógio para a pausa de dez ciclos da volta.
            j.f.campanha.flags.retain(|&v|v!=116);
            j.pc.brinquedo=EventoBrinquedo::Fora;
            j.anterior=11;
            j.formas=vec![14];
            j.escolha=0;
            j.efeito=2.4;
            j.dura=0.;
            j.modo=Modo::Evoluir;
            j.f.campanha.falas.push_back((0,"Você virou outro Digimon, {parceiro}? Ficou ótimo!".into()));
            f.movimento=false;
            j.pc.fantasia=Some(f);
        }
        4=>fala_fantasia(j,f,5),
        _=>{
            if let Some((t,p))=f.origem.filter(|_|!f.reexame) {
                let plano=plano_fantasia(f.i,true,f.q,j.pc.tempo_fala*20.,t,p,f.id);
                j.pc.retomada_canion=Some((145,plano.atores[0].pe,Some(plano.atores[1].pe)));
            }
            j.pc.fantasia=None;
            j.pc.brinquedo=EventoBrinquedo::Fora;
            j.pc.tempo_fala=0.;
            j.escolha=0;
            j.modo=Modo::Atlas;
        }
    }
}

pub(crate) fn animar_fantasia(j:&mut crate::jogo::Jogo,k:crate::janela::Teclas,dt:f32,s:&mut crate::som::Som)->bool {
    use crate::janela::{OK,VOLTAR,CLICK,COMPARAR};
    let Some(mut f)=j.pc.fantasia else{return false};
    let delta=dt.max(0.)*20.;
    if f.movimento {
        let fim=f.duracao();
        let ate=(f.q+delta).min(fim);
        let (t,p)=f.origem.unwrap_or(((433.,273.),(415.,300.)));
        if ate>f.q {sons_fantasia(f.i,f.entrada,f.q,ate,t,p,f.id,&mut |v|s.efeito(v));}
        f.q=ate;
        f.movimento=ate<fim;
        if !f.movimento && !f.entrada {fechar_fala_fantasia(j,f);}
        else {j.pc.fantasia=Some(f);}
        return true;
    }
    let de=j.pc.tempo_fala*20.;
    j.pc.tempo_fala+=dt.max(0.);
    if delta>0. {sons_fala_fantasia(f.i,de,j.pc.tempo_fala*20.,&mut |v|s.efeito(v));}
    if k.nova(OK|VOLTAR|CLICK|COMPARAR) {
        s.efeito(1);
        if f.i==0 {
            if f.reexame { fechar_fala_fantasia(j,f); return true; }
            j.f.campanha.marcar(116);
        }
        f.armar(f.i,false);
        j.pc.tempo_fala=0.;
        if f.movimento {j.pc.fantasia=Some(f);}
        else {fechar_fala_fantasia(j,f);}
    }
    true
}