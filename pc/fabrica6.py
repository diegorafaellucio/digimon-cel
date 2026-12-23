"""FACT06, painel de Andromon. Gerar com python -B pc/fabrica6.py.
As ferramentas de chapa e instrumentação também servem a FACT08A e B.
"""
from pathlib import Path
from random import Random
from math import sin,cos,tau,pi,hypot,sqrt
import struct
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import quad,tri,beam,box,cylinder,ball,ring,tint,shadow

rng=Random(15706)
u,pick=rng.uniform,rng.choice
breu=0x0a121f
tinta=0x192437
ferro=0x303e52
grafite=0x46596b
zinco=0x8296a6
cromo=0xc7d6d3
gelo=0xedfbef
cobre=0xc77946
mel=0xffba52
ouro=0xffd867
lima=0xbefb70
turquesa=0x18867f
menta=0x63fcca
verde=0x46f192
fogo=0xf94a27


def salvar(nome,w,h):
    f,s=scene._faces,scene._shadows
    assert len(f)%40==len(s)%24==0 and len(f)//40<=500000 and len(s)//24<=30000
    cab=struct.pack('<4s4I',b'DWC2',w,h,len(f)//40,len(s)//24)
    (PC/'recursos'/'mapas'/(nome+'.mesh')).write_bytes(cab+f+s)
    print(f'{nome} {w}x{h} {len(f)//40} faces {len(s)//24} sombras')


def meio(a,b,t=.5):
    return tuple(x+(y-x)*t for x,y in zip(a,b))


def mix(a,b,t):
    return sum(round((a>>k&255)*(1-t)+(b>>k&255)*t)<<k for k in (0,8,16))


def placa(p,x,y,w,h,c,z=0):
    quad(p(x,y,z),p(x+w,y,z),p(x+w,y+h,z),p(x,y+h,z),c)


def casco(p,x,y,w,h,z,d,c):
    a=[p(i,j,z) for i,j in ((x,y),(x+w,y),(x+w,y+h),(x,y+h))]
    b=[p(i,j,z+d) for i,j in ((x,y),(x+w,y),(x+w,y+h),(x,y+h))]
    quad(*a,c)
    quad(*b,c)
    for i in range(4):quad(a[i-1],a[i],b[i],b[i-1],c)


def metal(p,x,y,w,h,z,c,b=2):
    # Aba dobrada a frio, com dois planos claros e uma face sombreada.
    a=[p(i,j,z) for i,j in ((x,y),(x+w,y),(x+w,y+h),(x,y+h))]
    d=[p(i,j,z+b*.42) for i,j in ((x+b,y+b),(x+w-b,y+b),
                                  (x+w-b,y+h-b),(x+b,y+h-b))]
    quad(*d,c)
    for j,f in enumerate((1.08,1.2,.75,.61)):
        quad(a[j-1],a[j],d[j],d[j-1],tint(c,f))


def ponto(p,r,c):
    ball(*p,r,.6*r,r,c,7,4)


def cabo(pts,r,c,n=9):
    for a,b in zip(pts,pts[1:]):
        beam(a,b,r,c,n)
    for p in pts[1:-1]:ball(*p,r,.6*r,r,c,n,5)


def flange(a,b,r,c):
    beam(a,b,r*1.09,tinta,18)
    beam(meio(a,b,.12),meio(a,b,.84),r*1.17,c,18)
    beam(meio(a,b,.53),meio(a,b,.63),r*1.2,tint(c,1.28),18)


def porca(x,y,z,r):
    cylinder(x,y,z,r,.57*r,ferro,6)
    cylinder(x,y,z+.58*r,.79*r,.19*r,zinco,6)
    box(x,y,z+.78*r,r*1.32,r*.19,r*.08,tinta,.54)


def tubo(x,y,z,r,h,c):
    # Retífica. Reflexos verticais pintados em faixas ao longo do cilindro.
    n=28
    def p(a,h):
        return x+r*cos(a),y+.6*r*sin(a),z+h
    for j in range(n):
        a=tau*j/n; b=tau*(j+1)/n
        f=.65+.85*max(0,cos(a-2.1))**22+.26*max(0,cos(a-.4))**3
        quad(p(a,0),p(b,0),p(b,h),p(a,h),tint(c,f))
        tri((x,y,z+h),p(a,h),p(b,h),c)


def mostrador(p,x,y,w,h,c=verde):
    # Traço de fósforo, retícula e varredura do osciloscópio.
    metal(p,x,y,w,h,0,grafite,1.8)
    placa(p,x+2,y+2,w-4,h-4,breu,1.1)
    for j in range(4):
        placa(p,x+2,y+3+(h-7)*j/3,w-4,.26,turquesa,1.3)
    for i in range(6):
        placa(p,x+3+(w-7)*i/5,y+2,.23,h-4,turquesa,1.3)
    a=None
    for i in range(22):
        f=i/21
        k=(.68*sin(6*f)+.29*sin(21*f)+.07*sin(79*f))
        b=p(x+3+f*(w-6),y+h*.51+k*(h-6)*.44,1.7)
        if a:beam(a,b,.46,c,5)
        a=b


def chave(p,x,y,r=2.32):
    beam(p(x,y,.16),p(x,y,1.41),r*1.34,breu,10)
    beam(p(x,y,1.5),p(x,y,4.7),r,zinco,10,r*.94)
    beam(p(x,y,4.7),p(x,y,4.99),r*.82,ferro,9)
    beam(p(x,y,5.1),p(x-r*.33,y+r*.47,5.1),.37,cromo)


def teclas(p,x,y,n,m,b=3):
    metal(p,x-1,y-1,b*n+1,b*m+1,0,tinta,.66)
    for i in range(n):
        for j in range(m):
            c=pick([verde,menta,mel,fogo]) if rng.random()<.34 else pick([zinco,ferro,zinco])
            casco(p,x+b*i,y+b*j,b*.71,b*.72,.46,1.36,c)


def grelha(p,x,y,w,h,n):
    placa(p,x,y,w,h,breu,.51)
    for i in range(n):
        casco(p,x+1,y+i*h/n+.2,w-2,h/n*.52,.66,1.1,ferro)
        placa(p,x+1,y+i*h/n+.2,w-2,h/n*.16,zinco,1.84)


def chao():
    # Chapa expandida em perspectiva e faixas de reflexo dos indicadores.
    quad((-25,-25,-4),(551,-25,-4),(551,572,-4),(-25,572,-4),breu)
    def m(x,y,z):
        return x+101+.013*y,-.097*x+y+145,z
    placa(m,-60,-19,512,440,ferro,-2.1)
    for i in range(6):
        for j in range(4):
            x,y=i*82,j*81
            c=tint(0x556574,u(.87,1.06))
            metal(m,x,y,81.66,80.57,-1.3,c,1.5)
            for a in (3,79):
                for b in (3,78):
                    porca(*m(x+a,y+b,-.47),1.32)
            # Nervuras alternadas da chapa antiderrapante.
            for k in range(11):
                for l in range(14):
                    xx=x+4.47+k*7.19
                    yy=y+5.49+l*5.32
                    if abs(xx-41-x)>33 and abs(yy-40-y)>31:continue
                    r=1 if (k+l)%2==0 else -1
                    d=hypot(xx-151,yy-121)
                    cor=mix(c,0x99b3b8,.57*max(0,1-d/184))
                    f=max(0,1-hypot(xx*.53,yy-99)/86)
                    cor=mix(cor,0x87c9ad,.77*f)
                    a=m(xx-2.61,yy-1.54*r,.05)
                    b=m(xx+2.61,yy+1.54*r,.05)
                    tri(a,m(xx-r*.79,yy+.81,.36),b,tint(cor,.71))
                    tri(a,b,m(xx+r*.79,yy-.81,.37),tint(cor,1.43))
    for k in range(4):
        x=22+82*k
        for i in range(6):
            w=22+u(-10,12)
            y=u(20,48)
            tri(m(x-w,y,.48),m(x+w,y,.48),m(x+.6,y+.64,.48),0x9ae2b6)
    for x in (80,91):
        casco(m,x-100,0,6,331,-.47,2.6,zinco)
        for y in range(8,325,14):
            placa(m,x-99,y,4,8,0x43b585,2.16)
    # Degraus rasos preservam o plano da passagem 51, no extremo direito.
    for j in range(14):
        def p(x,y,z):
            return x,y+471+j*8-.148*(x-92),z
        casco(p,82,0,460,7.91,-2,2.8,tinta)
        metal(p,84,.21,456,4.76,.92,zinco,.84)
        for x in (114,329,486):
            placa(p,x,0,6,7.6,ferro,1.42)
            placa(p,x+1,.43,4,3.77,mel,1.54)
    for i in range(13):
        x=98+33*i
        box(x,466-.148*(x-92),1.61,32.8,4.1,2.3,ferro,-.243)
        porca(x,466-.148*(x-92),2.76,1.41)


def ilha(x,w,h):
    # Contorno do holograma verde, em linhas de vídeo como os quadros do MAP.
    def p(a,b,z):return (x+a*w,129+z,(129-b*h)/.8)
    placa(p,0,0,1,1,0x072d30,0)
    cont=[(.07,.74),(.19,.44),(.34,.36),(.43,.16),(.54,.25),(.63,.11),
          (.71,.3),(.83,.44),(.93,.72),(.74,.86),(.54,.92),(.31,.86)]
    for i,(a,b) in enumerate(cont):
        c,d=cont[i-1]
        tri(p(a,b,.28),p(c,d,.28),p(.56,.55,.28),pick([0x2c8c63,0x28a374,0x258269]))
        beam(p(a,b,.43),p(c,d,.43),.59,verde,6)
    for j in range(37):
        t=j/37
        placa(p,.01,t,.98,.006,0x186358,.47)
        if j%7==0:
            placa(p,.032,t,.066,.011,menta,.5)
            placa(p,.94,t,.02,.012,verde,.5)
    for a,b in [(.32,.54),(.69,.72),(.84,.55),(.56,.34),(.36,.79)]:
        ponto(p(a,b,.71),1.34,lima)
        placa(p,a+.021,b-.005,.055,.009,menta,.92)
    placa(p,.48,.67,.08,.014,gelo,.85)
    placa(p,.515,.618,.009,.116,gelo,.86)
    for a in (.06,.11,.16):
        placa(p,a,.91,.033,.034,ouro,.77)


def comando():
    # A face frontal do painel acompanha a curva y mínima da grade.
    def p(x,y,z):
        return x,117.5-.077*(x-52)+y,z
    casco(p,47,-71,331,76,-3,185,tinta)
    for i in range(6):
        x=51+54*i
        casco(p,x,-2,53,7,24,129,0x1b343f)
        for a in (x+3,x+49):
            for z in [42,64,85,113]:ponto(p(a,5,z),1.27,zinco)
        casco(p,x+3,5,47,1,43,3.6,turquesa)
    ilha(202,115,71)
    def d(x,y,z):
        return x,137-.08*x+z,148-y/.8
    placa(d,5,-25,128,83,0x123334)
    for j in range(19):placa(d,8,-21+j*4,121,.41,0x25866a,.3)
    for i in range(30):placa(d,8+i*4,-21,.41,75,0x25866a,.33)
    for i in range(12):
        placa(d,9,32+i*1.76,u(15,67),.72,menta,.42)
    for h in (11,16,24):
        for j in range(20):
            a=tau*j/20
            beam(d(99+h*cos(a),8+.8*h*sin(a),.56),
                 d(99+h*cos(a+.24),8+.8*h*sin(a+.24),.56),.43,verde,4)
    beam(d(99,8,.61),d(115,-5,.61),.74,lima)
    placa(d,11,9,67,17,fogo,.55)
    for i in range(6):
        placa(d,14,11+i*2.13,u(14,60),.86,0x841e19,.74)
    for i in range(4):
        for j in range(3):
            placa(d,145+i*11.72,4+j*10.5,6,2.92,pick([mel,tinta,verde]),1.)
    # Bancada transversal de comandos.
    casco(p,48,1,332,32,-2.61,23.21,ferro)
    casco(p,47,31,334,2.31,20,3.72,zinco)
    for x in (90,170,250,330):
        casco(p,x,33,42,.88,3,5,verde)
        for j in (0,1):ponto(p(x+12+j*6,33.83,14),1.33,mel)
    def q(x,y,z):
        return p(x,6+y,34.7-.44*y+z)
    for x,w in [(48,93),(142,40),(183,46),(230,27),(258,48),(307,72)]:
        casco(q,x,-1,w,27,-10,10,ferro)
        metal(q,x,-1,w,27,0,zinco,1.41)
    grelha(q,72,7,54,13,5)
    for x in range(145,176,6):
        placa(q,x,4,2.65,17,tinta,1.13)
        casco(q,x-1,u(6,17),4.45,3,1.3,1.19,mel)
    mostrador(q,186,1,40,22)
    teclas(q,233,4,6,6,3.11)
    for j in range(6):
        x=263+6.42*j
        placa(q,x,5,2.26,16,tinta,1.12)
        casco(q,x-.55,u(7,17),3.31,3,1.22,1.74,cromo)
    for j in range(6):
        chave(q,315+20*(j%3),6+12*(j//3),4.17)
    for i in (0,1,2):
        cabo([(359+i*6,101,54),(359+i*6,89,98),(388+i*5,80,116)],2.91,cobre)
    # Consoles em L na lateral esquerda.
    def l(x,y,z):return 78-.127*(x-135)-y,x,z
    casco(l,114,0,344,96,-3,32,tinta)
    def r(x,y,z):return l(x,y,z+33)
    for i in range(5):
        x=116+i*67
        metal(l,x,1,65,76,32,grafite,2.16)
        grelha(r,x+4,36,54,26,8)
        if i in (0,2):
            mostrador(r,x+3,5,44,23,menta)
            for j in range(3):ponto(l(x+55,8+j*7,34),2.7,ouro)
        else:
            for j in range(8):chave(r,x+8+(j%4)*14,9+12*(j//4),3.1)
        casco(l,x+9,-2,39,2,26,3.75,verde)


def reator():
    # Caldeira com encaixe aparafusado e dois tubos azuis de alimentação.
    x,y=528,113
    tubo(x,y,-14,144,244,0x34544f)
    for h in [3,13,154,166]:
        ring(x,y,h,145,4.1,grafite,48)
    for i in range(11):
        a=pi*(.26+.074*i)
        dx=x+144*cos(a); dy=y+.6*144*sin(a)
        beam((dx,dy,18),(dx,dy,156),1.04,0x27414a,6)
        for z in (25,148):ponto((dx,dy,z),2.07,zinco)
    a=(349,110,97);b=(432,110,97)
    beam(a,b,29,tinta,28)
    for i,c in [(0,ferro),(.27,cromo),(.44,ferro),(.63,zinco),(.78,ferro)]:
        flange(meio(a,b,i),meio(a,b,i+.14),30,c)
    for j in range(16):
        t=tau*j/16
        yy=110+19*cos(t); z=97+31*sin(t)
        beam((366,yy,z),(374,yy,z),2.41,zinco,6)
    for j in (0,1):
        y0=110+9*j
        z0=90+j*18
        cabo([(315-j*17,84,179),(315-j*17,104,121),
              (323-j*11,y0,z0+6),(335,y0,z0),(351,y0,z0)],5.48,0x2f5078,13)
        flange((339,y0,z0),(350,y0,z0),6.15,zinco)


if __name__=='__main__':
    chao()
    comando()
    reator()
    salvar('fabrica6',512,512)
