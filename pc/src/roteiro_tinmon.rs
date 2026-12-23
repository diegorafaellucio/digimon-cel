// OMOC03. Não abrir o menu do bis durante a marcha dos Tinmon.
// As flags são aplicadas apenas ao entrar nas respectivas páginas.
#[derive(Copy,Clone)]
pub(crate) struct CenaTinmon {
    pub(crate) i:u8,
    id:u32,
    origem:Option<(Pe,Pe)>,
    entrada:bool,
    pub(crate) q:f32,
    pub(crate) movimento:bool,
    pub(crate) musica:bool,
    bis:bool,
    formados:bool,
}
impl CenaTinmon {
    fn pos(&self)->(Pe,Pe){self.origem.unwrap_or(((439.,304.),(402.,348.)))}
    fn duracao(&self)->f32{
        let (t,p)=self.pos();
        duracao_tinmon(self.i,self.bis,self.formados,self.entrada,t,p,self.id)
    }
    fn armar(&mut self,i:u8,entrada:bool){
        self.i=i;
        self.entrada=entrada;
        self.q=0.;
        self.movimento=self.duracao()>0.;
    }
}
pub(crate) fn pausa_tinmon(j:&crate::jogo::Jogo)->bool{
    j.pc.tinmon.is_some_and(|f|f.movimento)
}
pub(crate) fn quadro_tinmon(j:&mut crate::jogo::Jogo,area:usize,t:Pe,p:Pe)->Option<PlanoCanion>{
    if area!=146 || !j.f.original || j.modo!=crate::jogo::Modo::Conversa{return None;}
    let f=j.pc.tinmon.as_mut()?;
    let (t,p)=*f.origem.get_or_insert((t,p));
    Some(plano_tinmon(f.i,f.bis,f.formados,f.entrada,f.q,j.pc.tempo_fala*20.,t,p,f.id))
}
fn abrir_tinmon(j:&mut crate::jogo::Jogo,i:u8)->bool{
    let f=CenaTinmon{i,id:j.f.amigo,origem:None,entrada:true,q:0.,movimento:false,
        musica:false,bis:false,formados:j.f.campanha.coral_formado};
    pagina_tinmon(j,f,i)
}
fn pagina_tinmon(j:&mut crate::jogo::Jogo,mut f:CenaTinmon,i:u8)->bool{
    let e=encontro(146,123).unwrap();
    let c=&mut j.f.campanha;
    if !f.bis {
        match i {
            10=>{c.marcar(350);}
            15=>{c.marcar(e.flag); c.mudar(e.flag,0);}
            31=>{c.marcar(349);}
            _=>{}
        }
    }
    if i>=33 {
        c.falas.push_back((if i==33{122}else{123},"Obrigado!".into()));
    }else{
        c.trecho(&e.falas[i as usize..=i as usize]);
    }
    j.pc.brinquedo=if i==20 {EventoBrinquedo::Coral} else {EventoBrinquedo::Fora};
    j.escolha=0;
    j.pc.tempo_fala=0.;
    f.armar(i,true);
    j.pc.tinmon=Some(f);
    conversar_gelo(j)
}
fn fechar_tinmon(j:&mut crate::jogo::Jogo,f:CenaTinmon){
    if let Some((_,p))=f.origem.filter(|_|!f.bis && matches!(f.i,15|16)){
        j.pc.retomada_canion=Some((146,FD_TIN,Some(p)));
    }
    j.pc.tinmon=None;
    j.pc.brinquedo=EventoBrinquedo::Fora;
    j.pc.tempo_fala=0.;
    j.escolha=0;
    j.modo=crate::jogo::Modo::Atlas;
}
fn avancar_tinmon(j:&mut crate::jogo::Jogo,mut f:CenaTinmon,s:&mut crate::som::Som){
    let i=match f.i{
        9 if f.bis=>return fechar_tinmon(j,f),
        0..=14|19|21..=31=>f.i+1,
        20 if j.escolha==0=>{f.bis=true;4}
        _=>return fechar_tinmon(j,f),
    };
    if i==4 {f.musica=s.disco(27,true);}
    if i==10 {f.musica=false;}
    f.formados=j.f.campanha.coral_formado;
    let passou=pagina_tinmon(j,f,i);
    debug_assert!(passou);
}
pub(crate) fn animar_tinmon(j:&mut crate::jogo::Jogo,k:crate::janela::Teclas,dt:f32,s:&mut crate::som::Som)->bool{
    use crate::janela::*;
    let Some(mut f)=j.pc.tinmon else{return false;};
    if f.movimento {
        let (t,p)=f.pos();
        let fim=f.duracao();
        let ate=(f.q+20.*dt.max(0.)).min(fim);
        sons_tinmon(f.i,f.bis,f.formados,f.entrada,f.q,ate,t,p,f.id,&mut |v|s.efeito(v));
        f.q=ate;
        f.movimento=ate<fim;
        if !f.movimento && f.i==4 {j.f.campanha.coral_formado=true;}
        if !f.movimento && !f.entrada {avancar_tinmon(j,f,s);}
        else {j.pc.tinmon=Some(f);}
        return true;
    }
    let de=j.pc.tempo_fala*20.;
    j.pc.tempo_fala+=dt.max(0.);
    sons_fala_tinmon(f.i,f.bis,f.formados,de,j.pc.tempo_fala*20.,&mut |v|s.efeito(v));
    if f.i==20 {
        if k.nova(CIMA|BAIXO|DIR|ESQ){
            j.escolha=1-usize::from(j.escolha==1);
            s.efeito(0);
            return true;
        }
        if k.nova(CLICK) {
            if !(726..1135).contains(&k.mouse.0)||!(363..471).contains(&k.mouse.1){return true;}
            j.escolha=((k.mouse.1-363)/54) as usize;
        }
        if k.nova(VOLTAR|COMPARAR){j.escolha=1;}
    }
    if k.nova(OK|VOLTAR|CLICK|COMPARAR) {
        s.efeito(1);
        f.armar(f.i,false);
        j.pc.tempo_fala=0.;
        if f.movimento {j.pc.tinmon=Some(f);}
        else {avancar_tinmon(j,f,s);}
    }
    true
}
