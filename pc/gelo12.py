"""FRZL12 · Passo dos cristais. O cume conduz ao campo nevado e à costa."""
from gelo_costa import *


def horizonte():
    ceu_polar(768,301)
    comprimir_ceu()
    # Arestas sobrepostas de cristas distantes com veios de neve.
    for j,(y,c) in enumerate([(249,0x668ebc),(302,0x5279a6),(379,0x404f80)]):
        z=-19+j*2
        for i in range(-2,19):
            x=47*i
            h=u(64,129)
            a=(x-118,y+43,z)
            b=(x+u(-30,27),y-h,z)
            d=(x+95,y+42,z)
            p=(x-15,y+42,z)
            tri(a,b,p,tint(c,1.28))
            tri(p,b,d,c)
            f=u(.13,.47)
            tri(meio(b,a,f),b,meio(b,p,f+.12),mix(c,neve,.73))
            tri(meio(b,p,f+.12),b,meio(b,d,f*.73),mix(c,glaciar,.49))
            for k in range(3):
                t=u(.22,.87)
                tri(meio(b,a,t),meio(b,a,t+.06),meio(b,p,t+.116),tint(c,1.47))
        quad((0,y+41,z),(770,y+41,z),(770,672,z),(0,672,z),c)
    # Uma pequena construção na crista oposta, visível entre nuvens.
    for x,y,s in [(69,135,.77),(91,121,1),(113,133,.81)]:
        box(x,y,14*s,27*s,19*s,28*s,0x426394)
        cylinder(x,y,28*s,18*s,19*s,0x427f9a,6,2*s)
        ball(x,y,47*s,3*s,2*s,5*s,ouro,8,4)
        for d in (-1,1):box(x+5*d,y+9*s,15*s,2.24,2,7,ouro)


def sinal():
    x,y=131,142
    shadow(x,y,.36,10,6,.4)
    tubo(x,y,0,2.34,59,tabaco)
    cylinder(x,y,0,5,8,marinho)
    cylinder(x,y,46,7,2,cobre)
    cylinder(x,y,48,6,9,0xffb24b,8)
    cylinder(x,y,57,8,7,marinho,6,1)
    for d in (-1,1):beam((x+4*d,y+2,48),(x+4*d,y+2,57),.55,ferro)
    ponto((x,y+4,53),3,0xfff4bc)
    p=lambda a,b:(x+a,y+3-.26*a,28+b)
    quad(p(-8,-8),p(18,-8),p(18,8),p(-8,8),marinho)
    tri(p(18,-8),p(26,0),p(18,8),marinho)
    for i in range(3):
        a=i*pi/3
        def q(k):return x+4+6*k*cos(a),y+4-.26*(4+6*k*cos(a)),28+6*k*sin(a)
        beam(q(-1),q(1),.68,cristal,6)
    tri((x+13,y+2,23),(x+21,y,28),(x+13,y+2,33),neve)


def passo():
    w,h=768,640
    horizonte()
    lastro(12,w,h)
    def beira(x):
        return interp(x,[(-9,122),(79,134),(144,143),(174,163),(203,184),
                         (271,216),(341,266),(414,323),(502,350),(572,399),(693,456),(793,489)])
    def solo(x,y):return .33*max(0,min(1,(y-225)/284))
    calota(w,h,lambda x,y:y>=beira(x)-5,solo)
    # O pequeno bordo de gelo é contínuo na direção do percurso.
    for i in range(52):
        a=15*i
        b=a+15
        ya=beira(a)
        yb=beira(b)
        quad((a,ya,-.74),(b,yb,-.74),(b,yb,-17),(a,ya,-17),frio)
        ball(a,ya,1,14,7,u(2,4),neve,8,4)
    for x,y,r,h in [(-48,189,63,133),(-44,302,91,157),(63,491,67,103),
                    (138,574,103,92),(236,635,68,96),(237,709,98,113)]:
        farilhao(x,y,r,.69*r,h,.23,0x7786a9)
    # Lado oposto do barranco e grandes prismas verticais azulados.
    for x,y,r,h in [(849,394,101,177),(686,366,104,121),(605,344,62,78)]:
        farilhao(x,y,r,r*.46,h,.77,0x584d61,32)
    for x,y,r,h in [(-4,389,23,102),(54,463,26,128),(225,589,24,107),
                    (237,649,24,127),(502,336,18,139),(25,522,36,156)]:
        agulhas(x,y,r,h)
    for x,y,r,h,d in [(7,502,17,157,101),(8,523,18,140,124),(18,522,16,119,73),
                      (18,473,14,132,38),(233,654,11,122,-36),(547,356,8,84,-26)]:
        cristalizar(x,y,0,r,h,d)
    for _ in range(84):
        x=u(147,764)
        y=beira(x)-11
        floco(x,y,2,u(.4,2.11),po)
    sinal()
    salvar('gelo12',w,640)


if __name__=='__main__':
    passo()

