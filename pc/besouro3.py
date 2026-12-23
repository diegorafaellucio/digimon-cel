"""BETL03, academia de Kabuterimon. Gerar com python -B pc/besouro3.py.

A sala foi esculpida em um tronco. Os anéis de crescimento seguem o
formato da árvore e deixam o piso livre até a saída sudoeste.
"""
from besouro1 import *
from loja2 import escuro,porca,tubo,aco

vinho=0x822d37
rubro=0xbf4830
prata=0xc1d2cf
rosa=0xf24068
azul_petroleo=0x164d53
menta=0x248a86
cinza=0x445061
noite=0x191b30


def interior(q,centro,parede,saida):
    quad((-23,-239,-240),(688,-239,-240),(688,555,-240),(-23,555,-240),noite)
    # Fatias contínuas entre o cerne, o alburno e a borda exterior.
    borda=[]
    for j,(a,b) in enumerate(zip(q,q[1:]+q[:1])):
        n=ceil(hypot(b[0]-a[0],b[1]-a[1])/10)
        for i in range(n):
            t=i/n
            borda.append(tuple(y+.5*t*((z-x)+t*((2*x-5*y+4*z-w)+t*(3*y-3*z+w-x)))
                               for x,y,z,w in zip(q[j-1],a,b,q[(j+2)%len(q)])))
    def v(i,t,z):
        a=tau*i/len(borda)
        x,y=entre(centro,borda[i%len(borda)],t)
        f=t*(1-t)
        return (x+f*(21*sin(6*a+t*3)+29*cos(3*a+2*t)),
                y+f*(26*sin(5*a-.4)+11*cos(7*a+t*10)),z)
    for j in range(32):
        w=j/32
        c=tint(mix(0xf3c077,0xc3763b,.72*w*w),u(.93,1.05))
        for i in range(len(borda)):
            for l,h,k,z1,z2 in [(.0,.16,.69,.16,.18),(.16,.36,.92,.18,.29),
                                  (.36,.91,1.04,.29,.33),(.91,1.,1.19,.33,.16)]:
                a,b=(j+l)/32,(j+h)/32
                quad(v(i,a,z1),v(i+1,a,z1),v(i+1,b,z2),v(i,b,z2),tint(c,k*u(.97,1.03)))
        for k in range(9):
            i=rng.randrange(len(borda))
            tri(v(i,w+.016,.43),v(i+2,w+.018,.42),v(i+1,w+.024,.44),tint(c,u(.71,1.11)))
    for i in range(len(borda)):
        quad(v(i,1,0),v(i+1,1,0),v(i+1,1,-9),v(i,1,-9),0x874730)
        quad(v(i,1,-9),v(i+1,1,-9),v(i+1,1,-56),v(i,1,-56),0x492733)
    for j in range(20):
        def s(i,d):
            a,b,c,e=saida
            return *entre(entre(a,b,d),entre(c,e,d),i/20),.61
        quad(s(j,0),s(j,1),s(j+1,1),s(j+1,0),tint(0xf7cb82,u(.92,1.05)))
        for d in (0,1):
            a,b=s(j,d),s(j+1,d)
            quad(a,b,(*b[:2],-31),(*a[:2],-31),cedro)
    # Alvéolos da parede, com sulcos e estrias cor de mel.
    pts=[]
    for a,b in zip(parede,parede[1:]):
        n=ceil(hypot(b[0]-a[0],b[1]-a[1])/7.6)
        pts.extend(entre(a,b,j/n) for j in range(n))
    pts.append(parede[-1])
    fac=[u(.83,1.17) for _ in pts]
    ant=[]
    for j in range(20):
        linha=[]
        for i,(x,y,h) in enumerate(pts):
            k=j/19
            l=4*sin(5*k+i*.57)+u(-1.6,1.6)
            linha.append((x+l*k,y+l-15*k,h*k-2))
        for i,(a,b,c,d) in enumerate(zip(ant,ant[1:],linha[1:],linha)):
            tom=tint(mix(0x924325,0xe8a75c,j/15),u(.86,1.12)*fac[i])
            quad(a,b,c,d,tom)
            tri(entre(a,b,.17),entre(a,b,.45),entre(d,c,.77),tint(tom,1.22))
        ant=linha
    for x,y,_ in pts[::4]:shadow(x,y,.61,38,18,.39)


def simbolo(x,y,modelo,ang=0):
    # Placas individuais das quatro estações com pictogramas em relevo.
    def v(a,h,d=0):return x+a,y+a*ang+d,h
    for j in range(6):
        h=6+11*j
        a,b=v(-36,h),v(36,h)
        quad(a,b,v(36,h+10.8),v(-36,h+10.8),tint(cedro,u(.78,1.15)))
        beam(a,b,1.17,bronze)
    for d in [-1,1]:
        beam(v(34*d,3),v(34*d,74),3.4,bronze,7)
        for z in (11,67):porca(*v(34*d,z,3),1.46,mel)
    z=40
    if modelo=="coracao":
        def ponto(i,d):
            a=tau*i/40
            b=13*cos(a)-5*cos(2*a)-2*cos(3*a)-cos(4*a)
            return v(20*sin(a)**3,42+1.49*b,d)
        for i in range(40):
            a,b=ponto(i,6),ponto(i+1,6)
            tri(a,b,v(0,40,12),rosa if i<20 else 0xc52b56)
            beam(a,b,1.47,mel,6)
        tri(v(-14,51,10),v(-11,55,10),v(-17,46,10),marfim)
    elif modelo=="setas":
        for j,c in enumerate((rosa,mel,marfim)):
            a=j*13-16
            for d in (-1,1):
                quad(v(a-10,40+d*20,5),v(a-3,40+d*20,5),v(a+13,40,5),v(a+5,40,5),c)
    else:
        def pt(t,r,s=4):return v(r*cos(t),40+r*sin(t),s)
        for j in range(24):
            a,b=tau*j/24,tau*(j+1)/24
            if modelo=="escudo":
                tri(pt(a,16),pt(b,16),pt((a+b)/2,24 if j%2==0 else 19),mel)
                tri(pt(a,15),pt(b,15),v(0,42,14),0x3979c9 if j<12 else 0x254479)
                beam(pt(a,16),pt(b,16),1.44,ouro)
            else:
                beam(pt(a,24),pt(b,24),3.44,rosa,8)
                if j%3==0:tri(v(0,40,6),pt(a-.18,20,5),pt(a+.18,20,5),marfim)
        if modelo=="escudo":
            tri(v(-8,48,10),v(0,53,11),v(-10,42,11),marfim)
        else:ball(*v(0,40,6),6,4,6,bronze)
    shadow(x,y,.6,42,11,.6)


def peso(a,b,r,c):
    for t,s,w,k in [(0,.13,.7,ferro),(.13,.24,.91,c),(.24,.8,1,c),(.8,.92,.95,azul_petroleo),(.92,1,.74,c)]:
        beam(entre(a,b,t),entre(a,b,s),w*r,k,16)


def supino(x,y,s,declive,avanco):
    def v(a,b,z):return (x+s*(a+b*avanco),y+s*(b+a*declive),s*z)
    for d in (-1,1):
        beam(v(d*21,-15,4),v(d*21,24,4),5*s,ferro,6)
        beam(v(d*21,0,2),v(d*21,0,127),5.3*s,cinza,6)
        beam(v(d*21,0,96),v(d*21,6,96),4.8*s,ouro,8)
        beam(v(d*21,0,116),v(d*21,0,127),5.5*s,ferro,6)
        peso(v(d*37,5,107),v(d*48,5,107),26*s,menta)
        peso(v(d*48,5,107),v(d*56,5,107),22*s,azul_petroleo)
        beam(v(d*56,5,107),v(d*61,5,107),8.42*s,vinho,9)
    beam(v(-73,5,107),v(73,5,107),3.7*s,ferro,10)
    for d in (-1,1):beam(v(d*61,5,107),v(d*69,5,107),4.1*s,estanho,9)
    beam(v(-21,0,9),v(21,0,9),5*s,ferro)
    beam(v(0,0,8),v(0,89,8),5*s,ferro)
    for b in (4,83):
        beam(v(0,b,3),v(0,b,27),5.42*s,ferro,7)
        beam(v(-16,b,3),v(16,b,3),5*s,ferro)
    for z,t,c in [(20,27,bronze),(27,37,0x9a4326),(37,39,0xd27338)]:
        for a,b in [(-5,26),(27,88)]:
            quad(v(-16,a,t),v(16,a,t),v(16,b,t),v(-16,b,t),c)
            quad(v(-16,b,z),v(16,b,z),v(16,b,t),v(-16,b,t),tint(c,.75))
            for d in (-1,1):
                quad(v(d*16,a,z),v(d*16,a,t),v(d*16,b,t),v(d*16,b,z),tint(c,.86))
                beam(v(d*14,a,t),v(d*14,b,t),.67,ouro)
    for b in (5,34,65,84):shadow(*v(0,b,.44),27*s,18*s,.43)


def haltere(x,y,ang,s=1):
    def v(t):return x+s*t*cos(ang),y+s*t*.6*sin(ang),7.44*s
    beam(v(-21),v(21),2.2*s,ferro,7)
    for d in (-1,1):
        beam(v(9*d),v(16*d),8*s,estanho,10)
        beam(v(16*d),v(19*d),6*s,prata,10)
        beam(v(11*d),v(13*d),8.3*s,ferro,10)
    shadow(x,y,.6,22*s,8*s,.46)


def banco(x,y,k=.2):
    box(x,y,13,62,21,8,ferro,k)
    box(x,y,20,62,22,10,menta,k)
    for d in (-1,1):
        a,b=x+23*d*cos(k),y+14*d*sin(k)
        box(a,b,6,7,18,12,cinza,k)
    shadow(x,y,.42,38,17,.39)


def kabuterimon():
    inicio(107)
    q=[(-18,21),(349,-24),(635,31),(665,282),(644,327),(566,396),
       (454,462),(348,475),(193,459),(76,405),(42,314),(-16,286)]
    parede=[(-17,282,258),(24,151,229),(95,107,184),(209,89,176),
            (333,64,196),(466,74,188),(578,122,182),(644,234,252)]
    interior(q,(326,171),parede,[(-84,450),(83,360),(133,601),(245,420)])
    simbolo(125,126,"roda",-.25)
    simbolo(209,105,"coracao",-.1)
    supino(393,250,1,-.14,.54)
    # Suporte para os sacos de pancada e estante de halteres.
    for x,y in [(32,175),(59,224)]:
        cylinder(x,y,1,10,19,ferro,8)
        cylinder(x,y,20,5,82,bronze,10)
        for h,r,c in [(24,11,vinho),(32,11,ouro),(35,11,rubro),(45,11,rubro),(55,11,rubro),(65,11,ouro)]:
            cylinder(x,y,h,r,10,c,12)
    beam((32,175,87),(59,224,87),3.31,ferro)
    for j in range(3):
        haltere(379+37*j,81+.15*j*j,.3,.77)
    for j in range(2):
        x=538+j*24
        cylinder(x,111+6*j,1,11,33,ferro,9,8)
        ring(x,111+6*j,32,8.1,1.63,ouro)
    banco(594,183,.65)
    for x,y,r in [(538,325,19),(563,374,17)]:
        cylinder(x,y,1,r,16,bronze,9,r*.87)
        cylinder(x,y,17,r,3,0xde954b,9)
        ring(x,y,20,r*.54,.73,0x9c6131)
    haltere(406,266,-.4,.84)
    for x,y in [(292,68),(367,55),(86,113)]:
        cipo(x,y,127,10,.81)
    salvar("besouro3",640,512)


if __name__=="__main__":
    kabuterimon()

