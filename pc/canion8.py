"""GCAN08_1 e GCAN08_2. Duas etapas do desabamento do Grande Cânion.
Gerar com python -B pc/canion8.py. O TIM do objeto 7 mostra o patamar
inteiro. A placa, a ponte e o acesso leste permanecem nos dois MAP.
"""
from baleia10 import *

W,H=768,512
OESTE=[(0,423),(28,408),(39,212),(45,161),(58,153)]
INTEIRO=[(65,94),(82,81),(97,66),(108,76),(119,88),(140,62),(150,54),(162,82)]
ROMPIDO=[(68,147),(92,151),(106,138),(126,123),(138,108),(154,94),(162,89)]
VOLTA=[(173,96),(187,95),(195,82),(208,43),(222,23),
       (235,6),(244,-15),(284,-18),(288,56),(311,77),(341,85),
       (361,95),(372,174),(386,184),(406,174),(437,182),(469,181),
       (476,243),(490,244),(530,232)]
LESTE=[(-39,654),(51,657),(111,681),(133,695),(160,710),(205,728),
       (224,715),(248,727),(284,734),(316,753),(335,762),(364,749),
       (384,724),(393,643),(410,620),(446,603),(477,625),(530,617)]
PENHA_L=[(-40,266),(64,274),(93,280),(134,318),(160,320),(198,305),
         (228,323),(265,348),(303,366),(335,396),(364,412),(369,431)]
PENHA_R=[(-40,436),(24,450),(59,465),(74,487),(103,495),(138,507),
         (168,502),(212,513),(288,505),(336,483),(355,476),(369,433)]
luz=0xffd79b
areia=0xd68c53
rocha_clara=0xb55c34
telha=0x8e4233
roxo=0x583146


def escarpa(perfil,direcao,escala=1):
    # Camadas sedimentares. A linha de contato no piso fica a z=0.
    # As faixas inferiores se aprofundam em direção ao fundo do cânion.
    ant=[]
    cores=[0xe8944e,0xb16039,0xa65837,0x844032,0xa65b40,0x854032,0x653346,
           0x6d3945,0x874335,0x713538,0x572b3d,0x61323e,0x4a293e,0x603749]
    for i in range(-38,551,8):
        x=altura(i,perfil)
        linha=[]
        f=u(.81,1.11)
        for k,h in enumerate([0,-5,-18,-24,-27,-52,-61,-72,-107,-113,-118,-150,-198,-240,-313]):
            dx=direcao*(-.056*h+2*sin(.054*i)+2.9*sin(.174*i)+u(-2.1,2.1))
            dy=2*cos(.122*i)+u(-1.67,1.67)
            if k in (4,7,10):dx-=direcao*6
            if k==0:dx,dy=-direcao*4,0
            linha.append((x+dx,i+dy,h*escala*f))
        if ant:
            for k,c in enumerate(cores):
                a,b,p,q=ant[k],linha[k],linha[k+1],ant[k+1]
                tri(a,b,p,tint(c,f))
                tri(a,p,q,tint(c,f*u(.77,1.17)))
        ant=linha


def fundo():
    quad((-110,-312,-366),(909,-312,-366),(909,420,-366),(-110,420,-366),0x99534b)
    # Parede distante no poente e torres na face leste.
    for s in (-1,1):
        for y in range(-245,462,47):
            x=(48 if s<0 else 751)+u(-71,51)
            rocha(x,y,-318,u(56,133),u(112,248),pick([0xa76656,0x91504d,0x804246]))
    for x in (98,174,759,817,695):
        rocha(x,-24,-206,u(59,133),u(114,163),0x96504a)


def trilha(esq):
    # Polígonos de areia irregular, lascas no caminho e rocha nua nas bordas.
    def p(x,y,z):
        return min(altura(y,LESTE),max(altura(y,esq),x)),y,z
    ant=[]
    for y in range(-12,538,3):
        a,b=altura(y,esq),altura(y,LESTE)
        if ant:quad(*ant,(b,y,-1),(a,y,-1),0xb66a41)
        ant=[(a,y,-1),(b,y,-1)]
    for x,y,v in placas(31,19,-20,545):
        if x<altura(y,esq)-45 or x>altura(y,LESTE)+35:continue
        t=.45+.14*sin(.023*x+.018*y)+.12*cos(.069*y-.026*x)+u(-.092,.08)
        d=min(abs(altura(y,PENHA_L)-x),abs(altura(y,PENHA_R)-x))
        escuro=max(0,1-(d+max(0,y-360))/65)
        c=mix(0xbd7044,0xffca7e,t)
        c=mix(c,0x98482f,escuro*.61)
        a=[p(x+i,y+j,-.34) for i,j in v]
        b=[p(x+.973*i,y+.968*j,.03) for i,j in v]
        for k in range(len(a)):
            quad(a[k-1],a[k],b[k],b[k-1],tint(c,u(.72,.99)))
            tri(b[k-1],b[k],p(x,y,.14),tint(c,u(.98,1.022)))
    for j in range(4736):
        x,y=u(0,W),u(0,H)
        if x<altura(y,esq)+1 or x>altura(y,LESTE)-1:continue
        r=u(.66,4.41)
        tri((x-r,y,.24),(x+r*1.45,y-.51,.24),(x,y+.39*r,.24),
            pick([0xe3a564,0xf4ba76,0xbb7648,0xd68c59]))
        if rng.random()<.041:
            cinza(x,y,.14,r,pick([rocha_clara,telha,areia]),r*.7)
    for borde,s in [(esq,1),(LESTE,-1)]:
        escarpa(borde,s)
        for i in range(18,527,5):
            x=altura(i,borde)
            r=u(2,7)
            cinza(x+s*u(0,3),i,-2,r,pick([areia,rocha_clara,telha]),r*.94)
        for i in range(27):
            y=u(22,506);x=altura(y,borde)
            a=u(-.7,.68)
            for k in range(rng.randint(3,7)):
                d=s*u(3,11)
                x1=x+d*cos(a);y1=y+sin(a)*d
                tri((x,y-1,.34),(x1,y1,.34),(x,y+1,.34),0x974c34)
                x,y=x1,y1
                a+=u(-.74,.75)


def torre():
    # Maciço entre os dois corredores. Os anéis são recortados no limite
    # projetado do paredão. Isso preserva o piso no rodapé dos Goburimon.
    rng.seed(4312)
    tunel8.rng.seed(4312)
    inicio=len(scene._faces)
    for x,y,r,h in [(376,162,116,272),(358,224,98,262),(399,260,94,276),
                    (433,310,77,232),(476,282,54,183),(425,338,49,114)]:
        rocha(x,y,-13,r,h,0x97513b)
    # Afloramentos horizontais, fratura irregular nos topos dos degraus.
    for x,y,r,h in [(340,241,65,159),(416,281,84,181),(424,326,54,101),
                    (373,287,61,123),(463,271,52,136),(318,205,62,154),
                    (377,230,78,212),(399,149,89,174),(465,190,78,151)]:
        t=u(0,tau)
        xy=[(r*cos(t+tau*j/13)*u(.84,1.17),.61*r*sin(t+tau*j/13)*u(.83,1.11))
            for j in range(13)]
        ant=[]
        for f,k,c in [(0,1,roxo),(.17,1.1,telha),(.27,.93,0x914334),
                      (.33,1.05,rocha_clara),(.47,1.08,0xa0502e),(.51,.9,0x663444),
                      (.56,.94,0xc47037),(.78,.83,0x995334),(.84,.87,0xa04a32),
                      (.89,.84,0xd17a3d),(.96,.77,0xab5334),(1,.59,0xf0aa63)]:
            a=[(x+dx*k,y+dy*k,f*h+u(-3,3)) for dx,dy in xy]
            if ant:
                for i in range(len(a)):
                    tri(ant[i-1],ant[i],a[i],tint(c,u(.75,1.06)))
                    tri(ant[i-1],a[i],a[i-1],tint(c,u(.88,1.15)))
            ant=a
        for i in range(len(a)):
            tri(a[i-1],a[i],(x,y,h+4),tint(areia,u(.86,1.08)))
    # Pilares próximos. Sulcos verticais deixam visíveis as camadas de
    # arenito mais frágeis e uma franja ocre em cada estrato saliente.
    for x,y,r,h in [(335,232,29,157),(354,284,36,223),(398,305,49,273),
                    (454,324,47,232),(501,289,27,217)]:
        t=u(0,tau)
        cont=[(r*cos(t+j*tau/12)*u(.85,1.14),.51*r*sin(t+j*tau/12)*u(.92,1.11)) for j in range(12)]
        ant=[]
        k=0
        while k<h:
            esp=u(17,38)
            for frac,esc,c in [(0,1.04,0x854234),(.22,1.07,0x9f4f2f),
                               (.64,1.03,0xa45735),(.81,1.073,0xbd693e),(1,1.012,0x813e37)]:
                z=k+frac*esp
                f=esc*(.98+.163*cos(.045*z+.012*x))
                v=[(x+dx*f+.037*z+2*sin(.19*z),y+dy*f+.047*z+3*cos(.033*z),z+.19*dx+u(-3.1,3.1)) for dx,dy in cont]
                if ant:
                    for i in range(len(v)):
                        t0=tint(c,u(.83,1.11))
                        tri(ant[i-1],ant[i],v[i],t0)
                        tri(ant[i-1],v[i],v[i-1],tint(t0,u(.88,1.05)))
                ant=v
            k+=esp
        for i in range(len(v)):
            tri(v[i-1],v[i],(x,y+.06*k,k+7),tint(areia,u(.83,1.16)))
    for v in range(inicio,len(scene._faces),40):
        for k in (v,v+12,v+24):
            x,y,z=struct.unpack_from('<3f',scene._faces,k)
            q=min(367,y-.8*z)
            x=max(altura(q,PENHA_L)+max(0,min(12,(328-q)*.45)),min(x,altura(q,PENHA_R)))
            struct.pack_into('<2f',scene._faces,k,x,q+.8*z)
    for p in (PENHA_L,PENHA_R):
        for y in range(2,368,4):
            x=altura(y,p)
            for i in range(3):
                r=u(1,6.6)
                cinza(x+u(-15,16),y,-1,r,pick([telha,rocha_clara,0x8b4f3f]),r*.76)

def ponte():
    # Gatilho 112 a oeste.
    for y in (244,287):
        beam((-24,y+8,-4),(69,y-15,-4),3.41,mogno)
    for i in range(9):
        x=-18+i*9.14
        y=269-i*2.56
        box(x,y,-.67,8.76,45,4.86,tint(nogueira,u(.87,1.32)),-.365)
        for j in (-1,1):
            porca(x+11*j,y+17*j,1.91,1.41)


def seta(x,y,z,s):
    a=(x-25*s,y,z);b=(x+16*s,y,z)
    beam(a,b,4.91,nogueira,6)
    tri((x+15*s,y+1,z+9),(x+30*s,y+1,z),(x+15*s,y+1,z-8),louro)
    for dx in (-8,9):ponto((x+dx,y+3,z),1.04,zinco)


def marcos():
    # Caixa de ninho do disco com duas aberturas e setas para os caminhos.
    x=430;y=365
    cylinder(x,y,0,3.16,92,mogno,7)
    seta(x-8,y+2,32,-1)
    seta(x+8,y+2,44,1)
    box(x,y,78,19,10,28,nogueira)
    for h in (74,84):
        beam((x,y+5,h),(x,y+6,h),3.59,breu,12)
        beam((x,y+5,h-3),(x,y+10,h-3),.86,cobre)
    for s in (-1,1):
        quad((x,y-8,104),(x,y+8,104),(x+13*s,y+8,91),(x+13*s,y-8,91),louro)
    # Placa de cuidado a oeste. Borda quadrada e fenda entre as plataformas.
    cylinder(86,183,0,1.33,12,mogno,7)
    box(83,180,12,19,1.28,6.7,nogueira)
    tri((74,181,18),(74,181,6),(66,181,12),louro)
    for x0,y0 in ((164,184),(255,196)):
        for i in range(3):
            box(x0,y0,.61,38-3*i,19-2*i,.46+i*.26,[tinta,ouro,0x985439][i],.29)
    for x0,y0 in ((164,184),(255,196)):
        for j in (-1,1):
            for k in (-1,1):porca(x0+j*14,y0+k*4,1.18,1.18)
        for j in range(3):box(x0,y0-2+j*2,1.07,17,.73,.32,mogno,.29)
    for dx in range(0,123,7):
        x=124+dx;y=177+.19*dx+4*sin(dx*.019)
        tri((x,y,.79),(x+9,y+2.8,.79),(x+6,y-2,.79),0x5b2a2a)
    # Advertência amarela com símbolo de queda junto ao paredão.
    x,y=326,372
    cylinder(x,y,163,2.21,171,mogno,8)
    for dx in (-1,1):
        beam((x,y,298),(x+11*dx,y,285),1.83,cobre)
    def p(dx,dz,z):return (x+dx,y+z,301+dz)
    for r,z,c in [(17,1,ferro),(15,2,ouro)]:
        quad(p(-r,0,z),p(0,r,z),p(r,0,z),p(0,-r,z),c)
    beam(p(0,7,2.71),p(0,-3,2.71),1.8,breu)
    ponto(p(0,-8,2.71),1.77,tinta)
    box(326,374,257,23,2,17,marfim)
    for z in (29,32,35):box(326,375.51,z+225,14,1.21,.86,mogno)


def cena(queda):
    rng.seed(43128)
    tunel8.rng.seed(43008)
    fundo()
    esq=OESTE+(ROMPIDO if queda else INTEIRO)+VOLTA
    trilha(esq)
    torre()
    for x,y,r,h in [(730,7,78,133),(747,108,59,115),(766,164,54,112)]:
        rocha(x,y,-14,r,h,telha)
    ponte()
    marcos()
    if queda:
        # Fragmentos do patamar desprendido no evento 53, abaixo da borda.
        for x,y,z,r in [(98,85,-75,36),(61,90,-127,19),(87,73,-146,18)]:
            rocha(x,y,z-19,r,18,0xbd6644)
        for i in range(35):
            y=u(64,155)
            x=altura(y,esq)-u(3,63)
            cinza(x,y,u(-81,-21),u(2,8),rocha_clara,u(2,6))
    else:
        for i in range(13):
            x=93+i*6.67
            y=81+4*sin(i*.97)+.46*(x-93)
            tri((x,y,1.15),(x+9,y+3.26,1.15),(x+3,y-2.3,1.16),0x733838)


if __name__=='__main__':
    for queda in [False,True]:
        scene._faces.clear()
        scene._shadows.clear()
        cena(queda)
        salvar('canion8b' if queda else 'canion8',W,H)
