"""KODA00 (79). Entrada da floresta úmida e cabine. python -B pc/antigo0.py.
Compartilha a flora pré-histórica da baixada com KODA01, 02 e 03.
"""
from mata4a import *
from arvores import _tuft

ardosia=0x465766
arenito=0xd2b778
limo=0x80914d
palha=0xeed7ad
latão=0xb17942
folhas=[0x27715b,0x2a8455,0x458e47,0x74a13a,0x77b642]
madeira=[0x514044,0x55382d,0x61442d,0x765035,0x684335]


def argila(x,y):
    # Clareiras quentes e sombra esverdeada filtrada pelas copas.
    a=sin(.021*x+.015*y+sin(.048*y))*.21+cos(.021*y-.029*x)*.22
    a+=sin(.068*x+.039*y)*.086+cos(.12*y-.053*x)*.067
    return mix(0xa86f47,0xedc581,.48+a)


def sedimentos(pts,pigmento=argila,reserva=None):
    campo(pts,pigmento,pasto=lambda x,y:False,passo=10)
    f=shp.Polygon(pts).buffer(0)
    a,b,c,d=f.bounds
    shp.prepare(f)
    for _ in range(int(f.area/792)):
        x,y=u(a,c),u(b,d)
        if not shp.contains_xy(f,x,y) or reserva and reserva(x,y):continue
        if rng.random()<.26:
            r=u(1.2,4)
            pedra(x,y,.13,r*1.33,r*.91,r*.5,tint(pigmento(x,y),u(.71,.92)))
        else:
            for i in range(6):
                h,k=x+u(-14,14),y+u(-6,6)
                w=u(.8,4.6)
                tri((h-w,k,.22),(h+w,k+.31,.22),(h+w*.4,k+.44*w,.23),
                    tint(pigmento(h,k),pick([.72,.81,1.21,1.34])))
    # Folhas caídas com a nervura e a impressão da matéria vegetal na argila.
    for _ in range(int(f.area/4170)):
        x,y=u(a,c),u(b,d)
        if not shp.contains_xy(f,x,y) or reserva and reserva(x,y):continue
        a0=u(0,tau)
        s=u(.44,1.07)
        cor=pick([0x835536,0xa16537,0xe09d48,0xf5c37c,0x886231,0xc48048])
        def folha(t,k,h=.24):
            return x+s*(t*cos(a0)-k*sin(a0)),y+s*.6*(t*sin(a0)+k*cos(a0)),h
        for lado in (-1,1):
            for j in range(-5,6):
                q=j*2.5
                k=lado*(3.6+3.26*cos(j*.41))
                quad(folha(q,0,.56),folha(q+.73,0,.46),folha(q+6,k*.88),folha(q+2,k),
                     tint(cor,u(.82,1.09)))
        beam(folha(-16,0,.47),folha(15,0,.53),.36*s,tint(cor,1.17),4)


def samambaia(x,y,s,z=0):
    # Folíolos segmentados e nervuras em gancho com cor no ápice.
    for i in range(7):
        a=i*tau/7+u(-.27,.27)
        h=u(.68,1.14)
        c=pick(folhas)
        def q(t,b=0):
            k=t*2.13
            return (x+s*(k*cos(a)-b*sin(a)),y+.6*s*(k*sin(a)+b*cos(a)),
                    z+s*(h*(5.1*t-.38*t*t)-.58*abs(b)))
        for j in range(9):
            tri(q(j,-.37),q(j,.41),q(j+1.33),tint(c,1.31))
            for k in (-1,1):
                t=k*(1.05+3.74*sin(.34*j))
                quad(q(j),q(j+.73),q(j+1.88,t*.88),q(j+.86,t),tint(c,u(.73,1.21)+.018*j))
    shadow(x,y,z+.07,s*15,s*8,.28)


def folhas_largas(x,y,s,z=0):
    for i in range(11):
        a=i*tau/11+u(-.26,.26)
        h=u(12,33)
        c=pick(folhas)
        def v(t,b):
            d=t*t*17+t*6
            return x+s*(cos(a)*d-sin(a)*b),y+s*.6*(sin(a)*d+cos(a)*b),z+s*(h*t+9*sin(pi*t)-abs(b)*.51)
        for j in range(4):
            for k in (-1,1):
                a0,b0=j*.25,(j+1)*.25
                quad(v(a0,0),v(a0,sin(pi*a0)*4.1*k),v(b0,sin(pi*b0)*4.1*k),v(b0,0),
                     tint(c,1.18+.15*k+.042*j))
    shadow(x,y,z+.09,15*s,6*s,.21)


def beirada(pts,s=1):
    for x,y in pts:
        pick([samambaia,folhas_largas])(x,y,u(.56,1.04)*s)
        for j in range(15):
            grass(x+u(-17,17)*s,y+u(-7,7)*s,u(.6,1.83)*s,u(.6,1.02))
        if rng.random()<.49:
            cor=pick([0xe8643f,0xfbaa4c,0xf5ebaa,0xde7677])
            for i in range(6):
                flowers(x+u(-7,7),y+u(-6,6),u(.62,1.21)*s,cor)


def tronco(x,y,r,h,z=0,dx=0,seco=False):
    # Ritidoma em faixas contínuas, base canelada e borda lascada nos tocos.
    n=18
    cor=pick(madeira)
    base=[(i*tau/n,u(.81,1.14),u(.68,1.37),u(.61,1.04)) for i in range(n)]
    def v(i,t,d=1):
        a,k,_,b=base[i]
        r0=r*k*(1.26-.65*min(t*1.69,1))*d
        px=x+dx*t+4*sin(3*t)*r/31
        return px+cos(a+.11*t)*r0,y+sin(a+.11*t)*.6*r0,z+h*t*(b if seco and t>.55 else 1)
    ts=[-.05,.14,.37,.53,.67,.91,1] if not seco else [-.05,.25,.5,1]
    for i in range(n):
        j=i-1
        for a,b in zip(ts,ts[1:]):
            quad(v(j,a),v(i,a),v(i,b),v(j,b),tint(cor,base[i][2]*u(.88,1.12)))
        if seco:
            quad(v(j,1),v(i,1),v(i,1,.64),v(j,1,.64),0xbe8c4b)
            tri(v(j,1,.64),v(i,1,.64),(x+dx,y,z+h*.48),0x322431)
        if i%3==0 and (not seco or h>r):
            a=i*tau/n
            q=(x+cos(a)*r*1.7,y+.6*sin(a)*r*1.7,z+2)
            beam(v(i,.31,.91),q,r*.27,cor,6,r*.14)
            beam(q,(q[0]+cos(a+.4)*r,q[1]+sin(a+.4)*r*.6,z),r*.15,cor,6,.55)
    shadow(x,y,z+.21,r*1.81,r,.55)
    if not seco:
        for i in range(7):
            a=tau*i/7
            q=(x+dx*.75+cos(a)*r*2.7,y+sin(a)*r,z+h*u(.81,1.02))
            beam(v(i*2,.49),q,r*.26,cor,8,r*.16)
            _tuft(*q,2.3*r,1.04*r,r*1.55,pick(folhas),1.3,True)


def cipo(x,y,z,n):
    a=u(0,tau)
    def v(i):return x+3.1*sin(a+.6*i),y+.53*i,z-6.8*i
    for i in range(n):
        beam(v(i),v(i+1),.84,0x59572a,5)
        g,b,h=v(i)
        k=(-1)**i
        tri((g,b,h),(g+8*k,b,h-3),(g+4*k,b+1,h-11),pick(folhas))
        tri((g,b,h),(g-1*k,b,h-5),(g+4*k,b+1,h-11),0x9ac641)


def lagoa(w,h,ini=-16):
    agua(w,h,-9,lambda x,y:mix(0x145a6b,0x459e83,.45+.33*sin(x*.016+y*.021)+.16*cos(.041*y)),ini)


def juncos(x,y,n=11,k=1):
    for i in range(n):
        a=x+u(-22,22)*k
        b=y+u(-8,8)*k
        h=u(7,26)*k
        d=u(-3,3)*k
        beam((a,b,-9),(a+d,b,h),.85*k,0x588144,6,.44*k)
        if i%3:
            beam((a+d*.81,b,h-6*k),(a+d,b,h+1*k),1.69*k,casca,7)
            beam((a+d,b,h),(a+d,b,h+1.7*k),1.08*k,mel,6)
        if i%5==0:ring(a,b,-7.6,5*k,.39,0x88cdac,13)


def vitoria(x,y,s=1):
    for i in range(10):
        a,b=x+u(-21,21)*s,y+u(-9,9)*s
        r=u(3,9)*s
        c=pick([0x51a45c,0x91c952,0x67b03f])
        fase=u(0,tau)
        for j in range(10):
            def q(t):return a+r*cos(t+fase),b+r*.6*sin(t+fase),-5+.47*sin(3*t)
            tri(q(j*.55),q(j*.55+.55),(a,b,-5.37),tint(c,u(.87,1.09)))
    for i in range(11):
        a=i*tau/11
        def v(t,r,z):return x+s*r*cos(a+t),y+.6*s*r*sin(a+t),z
        c=0xfff5ef if i%2 else 0xffaec1
        quad((x,y,-6),v(-.48,4,-3),v(0,8,2),v(.48,4,-3),c)
    ball(x,y,-2,2.51*s,1.5*s,3.1*s,mel,7,3)


def cabine():
    # Banheiro sobre piso elevado. Soleira imediatamente acima da zona 120.
    box(248,145,3,92,51,6,ardosia)
    for i in range(9):
        box(248+(i-4)*9.8,144,6.5,9.2,49,1.36,tint(0x8b795b,u(.84,1.11)))
    box(248,122,64,78,6,116,0x243c40)
    for i in (-1,1):
        x=248+i*37
        box(x,144,65,6,45,121,0x276355)
        box(x,167,63,7,7,118,0x559151)
        for h in (12,109,117):
            box(x,167,h,8,8,4,latão)
            porca(x,172,h,1.84)
        beam((x,167,83),(248+i*21,167,108),3,0x458463,6)
    # Louça, apoios de pedra e dispensador.
    cylinder(248,143,7,14,4,0xbed2c3,17,17)
    cylinder(248,143,11,14,1,0x344e56,17)
    ring(248,143,12,15,2,0xf2e9cd)
    for i in [-1,1]:box(248+i*23,143,8,9,21,2,0xe3dfc7)
    beam((273,148,29),(280,148,29),6,palha,13)
    box(248,144,122,91,58,7,0x527c72)
    for i in range(10):
        box(248+(i-4.5)*8.9,144,127,8.43,52,4,tint(0x86a099,u(.82,1.12)))
        cylinder(248+(i-4.5)*8.9,167,129,1.29,.89,latão,8)
    box(248,174,122,95,4,11,0xb36f40)
    box(248,177,121,65,3,8,0x256155)
    for x in (231,248,265):box(x,179,122,11,1,2.6,0x9af3b7)
    cano([(275,36,120),(280,19,135),(237,17,138),(217,23,135),(187,18,146)],5,latão)
    shadow(248,151,.1,81,32,.38)


def entrada():
    lagoa(640,384)
    norte=[(-32,182),(114,167),(185,154),(272,124),(313,95),(330,47),(361,-24)]
    campo([(-30,-24),(-30,77),(118,81),(240,96),(367,112),(383,-24)],z=-7)
    for i in range(16):
        a=i*22+u(-9,9)
        tronco(a,60+u(-22,11),u(9,16),u(91,182),-15,u(-25,26))
    sedimentos([(-32,411),(670,411),(670,-24)]+norte[::-1])
    borda(norte,11,0x7c603a)
    for x,y,s in [(30,149,.56),(127,138,.81),(180,125,.57)]:vitoria(x,y,s)
    juncos(74,147,19,1.14)
    juncos(138,146)
    tronco(38,151,11,32,-8,4,True)
    for x,y,r,d in [(387,135,28,-22),(451,152,23,17),(364,162,21,-60),(319,149,21,-54)]:
        tronco(x,y,r,266,0,d)
    for x,y,r in [(469,127,26),(496,151,37),(541,135,47),(577,143,31),(625,114,51),
                  (642,173,42),(643,241,37),(637,289,31),(649,379,36)]:
        pedra(x,y,0,r*1.2,r*.63,u(186,285),0xa37b4c)
    for x in (404,429,514,584,604,618):
        cipo(x,165 if x<580 else 243,295,32 if x>565 else 39)
    beirada([(20,172),(62,167),(97,164),(137,158),(175,155),(199,152),
             (333,163),(378,162),(420,167),(450,151),(473,157),(584,302)])
    cabine()
    # A câmera recorta dois velhos tocos no primeiro plano.
    for x,y,r in [(61,399,55),(272,401,54)]:
        tronco(x,y,r,47,0,0,True)
    beirada([(5+i*18,394+u(-9,7)) for i in range(36) if not(26<i*18<97 or 235<i*18<306)],1.17)
    for x,y,s in [(404,48,.81),(462,39,.76),(514,21,1.23),(584,15,1.04),(617,342,.94),(615,305,1.02)]:
        bush(*p(x,y,153)[:2],s,.79,153)
    for x in range(358,561,22):
        folhas_largas(x,157,u(.9,1.23),10)


if __name__=="__main__":
    inicio(79)
    entrada()
    salvar("antigo0",640,384)
