"""YAKA23 • Escritório. Gerar com python -B pc/mansao23.py."""
from mansao22 import *


def fundo(v,fator=.135):
    # No MAP é possível andar atrás deste móvel. Comprimir apenas a
    # profundidade sem deslocar sua projeção, como na máscara original.
    def desenhar(x,y,z):
        a,b,c=v(x,y,z)
        d=c*fator+.5
        return a,b+.8*(d-c),d
    return desenhar


def livro(v,x,y,z,a):
    t=local(v,x,y,z,a)
    c=pick([0x244f52,0x5c3342,vinho,0x365269,0x9e5631])
    caixa(t,0,0,0,1.38,1.04,.24,c)
    caixa(t,0,.04,.048,1.34,1.05,.145,marfim)
    caixa(t,0,0,.205,1.4,1.07,.05,c)
    for i in [-1,1]:
        caixa(t,i*.52,0,.26,.042,1.04,.011,bronze)


def estante(v,x,w,h=11.9):
    t=local(v,x,0)
    caixa(t,0,.44,0,w,1,h,mogno)
    caixa(t,0,1.03,0,w,1.62,1.2,nogueira)
    n=max(1,round(w/4.3))
    m=max(3,round(h/1.93))
    dh=(h-1.4)/m
    for j in range(m+1):
        z=1.26+j*dh
        caixa(t,0,.99,z,w+.13,1.81,.14,madeira)
        viga(t,0,1.84,z,w+.05,.12,bronze)
        if j==m:break
        for i in range(n):
            k=-w/2+w*i/n+.23
            while k<-w/2+w*(i+1)/n-.44:
                cor=pick([0x24434b,0x6f283e,0x855539,0x463456,0x794139,0x73634c,0x325466,0x3b6157])
                a,b=u(.17,.36),u(.62,.92)*dh
                caixa(t,k+a/2,1.41,z+.14,a,.72,b,cor)
                for f in [.18,.83]:
                    caixa(t,k+a/2,1.78,z+.14+b*f,a,.046,.034,ouro)
                if rng.random()<.48:caixa(t,k+a/2,1.78,z+.14+b*.42,a*.63,.04,b*.28,bronze)
                k+=a+u(.01,.099)
    for i in range(n+1):
        a=-w/2+i*w/n
        caixa(t,a,1.75,.07,.29,.61,h,nogueira)
        caixa(t,a,2.08,.35,.1,.09,h-.62,bronze)
    for z,d,c in [(0,.29,mogno),(.23,.16,bronze),(h,.36,mogno),(h+.39,.14,bronze)]:
        caixa(t,0,1.01,z,w+.43,2.28,d,c)


def abajur(v,x,y,z):
    tacas(v,x,y,z,[(0,.52,bronze),(.11,.43,ouro),(.36,.15,nogueira),(1.35,.09,mel),
        (1.47,.82,marfim),(1.6,.81,branco),(2.53,.47,ouro),(2.58,.48,ouro)],10)
    ponto(v,x,y,z+2.62,1.55,mel)


def escritorio():
    rng.seed(63)
    v=camera(768,640,(2200,-1850,-1030),(0,-130,-200),823,(37,74.6),(0,-1),(1,0))
    der=local(v,36,0,0,pi/2)
    esq=local(v,0,29,0,-pi/2)
    assoalho(v,36,29,.93)
    painel(v,36,20,0x988375,4.12)
    painel(der,29,20,0x968674,4.12)
    painel(esq,29,20,0x74616d,4.12)
    for a in [6.2,19.2,31.12]:
        janela(v,a,4.71,12.81)
    for a in [11.2,26.55]:luminaria(v,a,2,0)
    for b in (3.6,25.3):
        jv=fundo(v,.14) if b>20 else v
        caixa(jv,2.68,b,0,1.78,1.78,1.58,nogueira)
        jarra(jv,2.68,b,1.58)
    portal(der,15.12,5.48,7.48)
    luminaria(der,15.13,1.05,8.5,True)
    estante(der,6.47,8.1)
    estante(local(der,0,-.39),24.63,7.33)
    caixa(v,17.55,3.4,.74,8.17,2.01,.53,mogno)
    caixa(v,17.55,3.4,1.25,8,1.99,.37,0xbd7760)
    for a in (13.6,21.5):
        varao(v,(a,2.47,1.84),(a,4.48,1.84),.48,madeira)
        for b in (2.68,4.2):cilindro(v,a,b,0,.13,.91,mogno)
    # Tapete geométrico sob a mesa. A extremidade fica livre para a
    # interação com o baú de DG.SCN (item 14, flag 656).
    for i,c in enumerate([mogno,bronze,vinho,0x47273b]):
        caixa(v,15.15,15.7,.023+i*.012,19.29-i*.8,15.7-i*.83,.008,c)
    t=local(v,0,0,.089)
    tapete(t,15,15.7,6.3,0x763145)
    for a in [7.8,22.6]:
        for b in [10.45,21.1]:tapete(t,a,b,1.38,azul)
    v=fundo(v,.108)
    cadeira(local(v,7,14.5,0,-pi/2),0,0,1.46,0xae684c)
    mesa(v,11.55,15.56,5.87,11.61,3.42,madeira)
    caixa(v,11.55,15.56,3.45,5.57,11.34,.08,ouro)
    caixa(v,11.55,15.56,3.55,5.22,11,.04,0xa95d32)
    for y in [12.83,19.65]:abajur(v,12.6,y,3.62)
    for x,y,n in [(9.8,19.62,5),(11.1,20.12,6),(11.9,16.3,1),(10.7,12.25,4),(13,14.7,3)]:
        for i in range(n):livro(v,x,y,3.61+i*.27,u(-.64,.71))
    caixa(v,27.62,29.42,0,5.44,.92,.04,nogueira)
    salvar("mansao23",768,640)


if __name__=="__main__":
    escritorio()
