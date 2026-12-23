"""FACT01, cais da Cidade Fatorial, área 152. Gerar com python -B pc/fabrica1.py."""
from math import sin, cos, tau, hypot
from random import Random
from fabrica3 import (chapa,grade,curva,flange,veneziana,porca,parafuso,
                      medidor,alerta,viga,ferro,aco,zinco,menta,interp,ferrugem,
                      painel,latao,cobre,laranja,noite,amarelo,creme,gelo)
from scene import shadow,quad,tri,beam,box,cylinder,ring,tint
from loja2 import salvar, mix

rng=Random(152)
u=rng.uniform


def porto():
    # O espelho d'água está abaixo do passeio, a 109 unidades da chapa.
    # Reflexos curtos dos pilares acompanham as ondas na direção do canal.
    def cor(x,y):
        f=.52+.18*sin(y*.073)+.11*cos(y*.13+x*.02)+.08*sin(.052*x+y*.31)
        c=mix(0x2c5269,0x578794,f)
        for dx,dy in [(183,90),(518,42),(661,249),(322,420),(455,164)]:
            if y<dy:continue
            dist=abs(dx-x+sin(y*.49)*7+sin(y*.16)*4)
            v=max(0,1-dist/42)*max(0,1-(y-dy)/170)
            c=mix(c,0x948055 if cos(y*.24)>.28 else 0x2e4055,.74*v)
        return c
    anterior=[]
    for y in range(-121,447,6):
        linha=[(x+u(-6.1,6.1),y+u(-1.9,1.9),-109+u(-.79,.79))
               for x in range(-36,963,18)]
        for a,b,d,e in zip(anterior,anterior[1:],linha[1:],linha):
            x=(a[0]+d[0])*.5
            c=cor(x,y)
            tri(a,b,d,tint(c,u(.93,1.06)))
            tri(a,d,e,tint(c,u(.98,1.08)))
        anterior=linha
    for i in range(3200):
        x,y=u(-17,917),u(-99,432)
        s=u(2,17)*(1+.3*sin(y*.1))
        c=tint(cor(x,y),u(.75,1.47))
        if i%9==0:c=0x93c9cc
        tri((x-s,y,-108),(x+.3*s,y+u(.21,1.23),-107.87),(x+s,y-.7,-108),c)
    for x,y in [(185,119),(166,169),(241,106),(649,292),(569,236),(559,244)]:
        for j in range(6):
            t=u(0,tau)
            r=11+3*j
            for k in range(14):
                def p(a,d):
                    return x+cos(a)*d,y+sin(a)*d*.42,-107.93
                a=t+k*.16
                quad(p(a,r),p(a+.16,r),p(a+.16,r+.79),p(a,r+.79),0x84b9c4)


def pilar(x,y,r):
    # Estacas com faixas helicoidais amarelas e pretas.
    cylinder(x,y,-139,r,137,ferro,16)
    for n in range(4):
        for j in range(32):
            def p(a,z):
                return x+(r+.12)*cos(a),y+(r+.12)*.6*sin(a),z
            a=j*tau/32
            b=(j+1)*tau/32
            z=-106+26*n-sin(a)*3+cos(a)*14
            t=-106+26*n-sin(b)*3+cos(b)*14
            quad(p(a,z),p(b,t),p(b,t+13),p(a,z+13),amarelo)
    for z in (-106,-22):
        ring(x,y,z,r,2.7,ferro)
        ring(x,y,z+4,r,1.6,zinco)
    box(x,y,-6,2*r+10,1.2*r+10,15,cobre,-.18)
    for i in (-1,1):
        for j in (-1,1):porca(x+i*r*.83,y+j*.49*r,1.53,2.2)


def plataforma(q,c=0xd0c0aa,z=0):
    chapa(q,c,z)
    for j in range(4):
        a,b=q[j-1],q[j]
        d=hypot(b[0]-a[0],b[1]-a[1])
        # Painéis de suporte, montantes em X e rebites.
        n=max(1,round(d/97))
        for k in range(n):
            def p(t,v):
                return (*interp(a,b,(k+t)/n),v+z)
            quad(p(0,-118),p(1,-118),p(1,-1),p(0,-1),ferro)
            beam(p(0,-119),p(0,-9),4.13,aco,6)
            beam(p(.05,-108),p(.97,-12),3.81,painel,5)
            beam(p(.05,-12),p(.97,-108),3.34,painel,5)
            beam(p(0,-62),p(1,-62),2.75,aco,6)
            for m in (.11,.87):
                beam(p(m,-39),p(m,-19),2.35,latao,6)
        viga(a,b,2.57,ferro,z+.48)


def barreira(a,b):
    for j in range(2):
        p,q=interp(a,b,j*.52),interp(a,b,j*.52+.48)
        curva([(*p,0),(*p,33),(*q,33),(*q,0)],1.61,zinco,8)
        beam((*p,17.3),(*q,17.3),1.16,aco)
        for x,y in (p,q):
            cylinder(x,y,0,3.1,4,ferro,7)
            porca(x,y,4.1)


def fabrica1():
    porto()
    # Doca do transporte. A borda norte contém o evento 81, sem corrimão.
    plataforma([(42,374),(498,306),(553,391),(41,484)])
    plataforma([(224,153),(373,133),(500,305),(315,333)])
    plataforma([(373,133),(495,120),(548,164),(408,181)])
    plataforma([(479,107),(725,82),(818,144),(584,188)])
    plataforma([(584,188),(818,144),(921,202),(649,241)])
    plataforma([(649,241),(921,202),(955,477),(831,400)],0xb8ad9b)
    plataforma([(711,85),(793,74),(896,125),(816,147)])
    # Cais ao fundo. A faixa de grades separa os dois metais do piso.
    for j in range(6):
        x=j*162-19
        y=111-x*.087
        plataforma([(x-57,y-68),(x+102,y-82),(x+162,y-14),(x,y)],
                   0x908c83 if j in (0,3,5) else 0xc2b299)
    grade([(385,20),(428,15),(478,65),(438,73)],z=.82)
    for x,y,r in [(187,92,23),(510,62,18),(651,242,27),(313,433,32),(275,330,22)]:
        pilar(x,y,r)
    for i in range(2):
        x=577+i*52
        viga((x,99-i*3),(x+115,167-i*9),2.39,ferrugem,.6)
        viga((x+115,167-i*9),(x+188,220-i*6),1.63,ferrugem,.6)
    for x,y in [(246,166),(387,183),(264,240),(411,230),(521,378),(59,468),
                (371,409),(56,382),(578,120),(667,223),(800,184)]:
        cylinder(x,y,.25,5,2.7,ferro,8)
        porca(x,y,2.86,2.93)
    # Tubo de retorno submerso, abraçadeiras e isolamento claro.
    curva([(-34,119,-21),(150,101,-21),(161,139,-47),(164,139,-145)],9,zinco,18)
    curva([(380,116,-22),(440,201,-22),(524,334,-33)],8.41,aco,16)
    curva([(367,182,-29),(539,159,-29),(547,162,-109)],8,zinco,16)
    flange((455,170,-29),(520,162,-29),8)
    beam((450,217,-24),(480,264,-28),10.11,creme,16)
    flange((450,217,-24),(480,264,-28),8.9,amarelo)
    flange((479,263,-28),(492,285,-29),8.9,amarelo)
    curva([(562,228,-119),(562,203,-61),(567,203,-46),(590,206,-41)],5,aco)
    # Estruturas do lado oposto e passagem escura na saída 110.
    box(819,21,101,188,104,219,aco,.24)
    box(818,59,64,61,54,137,noite,.24)
    for x,y in [(763,66),(860,89)]:
        box(x,y,68,19,7,146,ferro)
        curva([(x+42,y,43),(x,y+2,43),(x,y+4,89)],14.12,zinco,18)
        flange((x+11,y+3,43),(x+32,y+3,43),14.12,ferro)
    alerta(817,105,67,42,6.31)
    box(819,100,58,46,5,4,menta)
    for x,y,z in [(912,304,39),(885,381,42)]:
        box(x,y,z,88,57,2*z,painel,-.14)
        box(x,y,2*z,89,59,5,aco,-.14)
        for i in range(6):
            box(x,y-20+7*i,2*z+3.1,72,3,2.1,ferro,-.14)
        veneziana(x,y+29,z,60,39,7)
        shadow(x,y,.21,62,38,.47)
    barreira((745,334),(822,322))
    salvar('fabrica1',896,512)


if __name__=='__main__':
    fabrica1()

