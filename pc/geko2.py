"""GKYO02 · Salão de ShogunGekomon. Gerar com python -B pc/geko2.py."""
from geko1 import *

rng=Random(14181)
u,pick=rng.uniform,rng.choice


def assoalho():
    # A tribuna fica em uma reentrância. O topo da almofada, e não o
    # estrado de baixo, está na altura dos pés de ShogunGekomon.
    quad((-9,-60,-65),(660,-60,-65),(660,520,-65),(-9,520,-65),0x060b17)
    for j in range(22):
        y=105+j*20
        for i in range(-1,9):
            x=i*94+32*(j%3)
            # Geometria em desnível apenas sob o trono, fora da passagem 81.
            z=-56 if y<=225 else -.72
            def p(dx,dy,k=0):return x+dx,y+dy+.8*z,z+k
            cor=mix(0xb78559,0xf3cc8e,.44+.13*cos(j)+u(-.14,.17))
            if y<193:
                cor=0x263453
            quad(p(0,0),p(94,0),p(94,20),p(0,20),cor)
            quad(p(0,.06,.1),p(94,.06,.1),p(94,.64,.1),p(0,.64,.1),tint(cor,.89))
            quad(p(0,0,.1),p(.8,0,.1),p(.8,20,.1),p(0,20,.1),tint(cor,.83))
            for k in range(14):
                x1=u(0,76);y1=u(1,18)
                tri(p(x1,y1,.09),p(x1+u(4,19),y1,.08),
                    p(x1+2,y1+u(.25,1),.11),tint(cor,u(.88,1.11)))
    # Faixa de arremate do tablado e rebites de latão.
    for x in range(0,660,44):
        for y,c,h in [(243,0x65382c,-.42),(244,0xba753b,-.32),(246,0x744128,-.23)]:
            quad((x,y,h),(x+44,y,h),(x+44,y+1.8,h),(x,y+1.8,h),c)
        ponto((x+22,245,.54),1.18,ouro)
    # Cantos técnicos de aço vazado, sem invadir a saída a sudoeste.
    for x,y,s in [(-12,334,-1),(380,454,1)]:
        p=lambda a,b,z:(x+a*s-b*.48,y+a*s*.2+b,z)
        w=322 if s==1 else 141
        if s==-1:p=lambda a,b,z:(-91+a-b*.97,y+a*.2+b,z)
        metal(p,0,0,w,90,.1,ferro,4)
        for i in range(int(w/24)):
            for j in range(4):
                placa(p,3+24*i,3+22*j,20,18,breu,1.86)
                if not j:ponto(p(1+24*i,1,2),1.43,zinco)
    for x,y,w,h in [(191,315,91,76),(371,329,106,78),(451,392,108,81)]:
        tapete(x,y,w,h,.285,0xe6b168)
    shadow(385,226,-49,102,19,.43)
    for x,y,a,b,k in [(81,261,148,92,.44),(31,325,179,101,.26),
                      (586,331,108,163,.36),(364,227,274,82,.32),
                      (199,204,118,91,.51),(555,243,113,75,.52)]:
        shadow(x,y,.4,a,b,k)


def zabuton():
    # Almofadas de seda com galões e borlas de fios dourados.
    def p(i,j,z):
        return 384+i-.43*j,165+j+.135*i,z
    for base,cor in [(-52,0xba2237),(-26,0xed2535)]:
        ant=[]
        for r,z,brilho in [(.12,0,.62),(.85,1,.68),(.97,5,.64),
                           (1,10,.82),(1.002,12,1.02),(.999,13,.8),(.988,17,.99),
                           (.93,21,1.11),(.83,24,1.07),(.57,25,1),(.05,25.6,1)]:
            def ponto0(i):
                t=tau*i/64
                f=lambda q:(1 if q>=0 else -1)*abs(q)**.43
                b=f(cos(t));c=f(sin(t))
                return p(79*b*r,34*c*r,base+z+1.3*r**2*cos(6*t))
            cur=[ponto0(i) for i in range(64)]
            if ant:
                for i in range(64):
                    quad(ant[i-1],ant[i],cur[i],cur[i-1],
                         tint(cor,brilho+.08*cos(i*.5)+.035*sin(i*1.4)))
            if z==12:
                for i in range(64):
                    beam(cur[i-1],cur[i],.81,0xf98a38,5)
            ant=cur
        for i in range(64):
            tri(ant[i-1],ant[i],p(0,0,base+25.7),cor)
        for e in (-1,1):
            for s in (-1,1):
                a,b=e*68,s*27
                cabo([p(a,b,base+10),p(a+9*e,b+6*s,base+11),p(a+11*e,b+6*s,base+5)],1,ouro)
                ponto(p(a+11*e,b+6*s,base+4),2.2,bronze)
                for i in range(7):
                    beam(p(a+11*e,b+6*s,base+3),p(a+11*e+u(-3,3),b+6*s,base-u(3,9)),.59,
                         pick([ouro,marfim,bronze]),5,.16)
    # Ideograma 寿 bordado no topo, acompanhando a costura em perspectiva.
    for x1,y1,x2,y2,r in [(-33,-19,31,-19,2.88),(-27,-11,25,-11,2.63),(-43,-3,44,-3,3),
                          (5,-25,0,-10,4),(0,-10,-12,4,4.2),(-12,4,-36,17,3.6),
                          (-14,6,42,6,3.02),(19,-3,20,21,3.84),(20,21,10,18,3.03),
                          (-6,11,-1,16,3.1)]:
        dx,dy=x2-x1,y2-y1
        l=hypot(dx,dy)
        def q(t,k):
            return p(x1+t*dx-k*r*dy/l,y1+t*dy+k*r*dx/l,1.25)
        quad(q(0,-1),q(1,-.84),q(1,.86),q(0,1),marfim)
        tri(q(1,-.84),q(1.11,-.2),q(1,.86),gelo)


def torre(x,y,h,ang):
    p=frente(x,y,ang)
    for a in (-14,14):
        for d in (-12,12):
            beam(p(a,0,d),p(a,h,d),2.42,ferro,8)
            for k in range(0,h,28):
                beam(p(a,k,d),p(-a,k,d),1.04,zinco,6)
                beam(p(a,k,d),p(a,k,-d),1.04,grafite,6)
                ponto(p(a,k,d),2.86,grafite)
    for k in range(0,h-28,28):
        a=14 if k%56 else -14
        beam(p(a,k,12),p(-a,k+28,12),1.38,ferro,6)


def paredes():
    # Fileiras de treliças e cortinas azul-noite de acústica atrás dos alto-falantes.
    p=frente(378,104,.21)
    for i in range(-15,17):
        placa(p,17*i,0,17,286,pick([0x11182d,0x182439,0x1f2342]),0)
        casco(p,17*i,0,4,286,0,4,0x212d43)
    for k in (-1,1):
        beam(p(94*k,15,9),p(-94*k,191,9),2.8,grafite,8)
        beam(p(94*k,28,9),p(-94*k,204,9),1.66,ferro,8)
    for r,c in [(18,grafite),(12,ouro),(9,tinta)]:
        beam(p(0,103,9),p(0,103,26-r/3),r,c,8)
    for x,y,ang,s in [(207,189,.36,1.06),(550,251,.074,1.23)]:
        caixa(frente(x,y,ang,s))
        shadow(x,y,.1,68*s,13*s,.54)
    for x,y in [(304,133),(480,146),(140,172),(30,260),(616,290)]:
        torre(x,y,205,.31)
    trave((0,254,198),(193,134,198))
    trave((628,221,195),(635,398,196))
    for x,y,h,ang,c in [(16,257,184,-.71,0x94f6fa),(83,208,173,-.93,ouro),
                        (156,169,173,-.83,marfim),(618,266,183,1.17,rubi),
                        (618,332,181,1.02,ouro)]:
        refletor(x,y,h,ang,c,1.31)
    # A caixa direita cabe no recuo da parede. O corredor lateral do MAP
    # estende-se a x=581, incluindo as células ao lado da caixa maior.
    for x,y,ang in [(104,240,-.95),(607,330,.93)]:
        caixa(frente(x,y,ang,.51))
        shadow(x,y,.24,34,14,.52)
    # Cartaz de concerto em papel creme preso à armação na lateral esquerda.
    p=frente(114,168,-.78)
    casco(p,-26,7,52,115,-1,2,0xfadbad)
    for x in (-22,22):
        for j in (11,118):ponto(p(x,j,1.1),1.64,zinco)
    for j in range(4):
        placa(p,-17,18+j*4,32-j*2,1.56,couro,1.31)
    for j in range(5):
        placa(p,-18,72+j*5,38,.65,bronze,1.31)
    for x,y in [(-14,72),(-3,80),(12,85)]:
        ponto(p(x,y,2),4,rubi)
        placa(p,x+2,y,1.91,18,breu,1.93)
        tri(p(x+2,y+18,2),p(x+10,y+10,2),p(x+2,y+12,2),tinta)
    for x in (-14,3):
        placa(p,x,41,2.5,13,tinta,2)
        ponto(p(x,42,3),3.1,ferro)
    beam(p(-14,54,2),p(3,54,2),1.76,tinta)


def mesa():
    p=frente(21,312,-.77)
    casco(p,-31,0,62,87,-26,26,0x763e31)
    for j in range(3):
        metal(p,-29,2+j*28,58,28,0,ferro,2)
        for e in (-26,26):
            for k in (5,26):
                ponto(p(e,j*28+k,1.2),1.19,zinco)
    mostrador(p,-22,61,43,20,menta)
    for i in range(-4,5):
        a=5*i
        b=u(1,15)
        placa(p,a,34,2,18,breu,1.26)
        placa(p,a-.7,34+b,3.4,3.2,pick([fogo,marfim,ouro]),2)
        for j in range(2):
            chave(p,a,11+j*9,1.16)
    for i in range(-12,13):
        placa(p,2*i,86,1,13 if i%2 else 16,breu,-2)
    for pts in [[(42,300,7),(71,289,2),(117,265,1),(93,251,1),(83,264,1),(64,241,1),
                 (50,225,14),(92,212,15)],
                [(115,215,12),(145,223,.74),(159,219,.74),(179,212,.74),(167,201,2),(189,176,8)],
                [(534,241,7),(563,266,.9),(552,271,.78),(576,296,1),(599,284,12)],
                [(588,317,4),(619,366,.6),(599,386,.62),(569,424,.6),(532,453,.6),
                 (515,480,.6),(509,519,1)],
                [(637,296,10),(600,347,.8),(633,371,.8),(596,435,.8),(553,464,.8),
                 (555,490,.8),(582,499,.8),(578,460,.8),(523,480,.8),(530,511,.8)]]:
        # Curvas suaves dos cabos soltos, rente ao piso.
        for _ in range(3):
            pts=[pts[0],*[q for a,b in zip(pts,pts[1:]) for q in (meio(a,b,.25),meio(a,b,.75))],pts[-1]]
        def piso(a):
            x,y,z=a
            d=max(0.,min(1.,(245-y)*.04))*56
            return x,y-.8*d,z-d
        for a,b in zip(pts,pts[1:]):beam(piso(a),piso(b),1.61,tinta,6)


if __name__=="__main__":
    assoalho()
    paredes()
    mesa()
    zabuton()
    salvar("geko2",640,512)
