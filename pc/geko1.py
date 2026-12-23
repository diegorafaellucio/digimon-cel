"""GKYO01 · Palco dos Gekomon, à beira do lago. python -B pc/geko1.py"""
from fabrica6 import *
from gramado import grass, flowers


def interp(pts,x):
    for (a,b),(c,d) in zip(pts,pts[1:]):
        if x<=c:return b+max(0.,(x-a)/(c-a))*(d-b)
    return pts[-1][1]

rng=Random(14081)
u,pick=rng.uniform,rng.choice
palha=0xe9ae52
couro=0x9a552c
bronze=0xc57a25
marfim=0xffefbd
tela=0x213457
seda=0x803490
rubi=0xde343a


def recuo(inicio,base,limite):
    """O MAP permite andar sob os refletores e atrás dos monitores.

    A câmera é fixa. Conservar o contorno de cada peça e o seu relevo
    relativo na faixa anterior ao plano do ator (alturas 0 a 5). Antes de
    mudar a profundidade, conservar os tons da iluminação de cada face.
    """
    def luz(p):
        a,b,c,d,e,f,g,h,i=p
        x=(e-b)*(i-c)-(f-c)*(h-b)
        y=.6*((f-c)*(g-a)-(d-a)*(i-c))
        z=(d-a)*(h-b)-(e-b)*(g-a)
        sol=(-.5*x+.35*y+.79*z)/max(1e-6,sqrt(x*x+y*y+z*z))
        if .8*y+.6*z<0:sol=-sol
        return 1.15 if sol>.90 else 1.02 if sol>.68 else .91 if sol>.28 else .8 if sol>0 else .65
    for off in range(inicio,len(scene._faces),40):
        *p,cor=struct.unpack_from('<9fI',scene._faces,off)
        original=luz(p)
        for i in range(2,9,3):
            z=base+p[i]*(5.83-base)/limite
            p[i-1]+=.8*(z-p[i])
            p[i]=z
        k=original/luz(p)
        struct.pack_into('<9fI',scene._faces,off,*p,tint(cor,k))


def frente(x,y,angulo,s=1,z=0):
    """Base local de um gabinete. Coordenadas laterais, altura e relevo."""
    a,b=cos(angulo),sin(angulo)
    return lambda i,h,d=0:(x+s*(i*a-d*b),y+.6*s*(i*b+d*a),z+h*s)


def falante(p,a,h,r,c):
    # Suspensão de borracha ao redor do cone de papel. O centro é abaulado.
    ant=[]
    for k,z,cor in [(1,.65,breu),(.99,2,breu),(.91,4,c),(.87,4.1,zinco),
                    (.81,4,breu),(.79,4.86,grafite),(.73,4,ferro),
                    (.69,3.1,breu),(.49,2,0x455776),(.34,1.5,0x314460),
                    (.3,1.8,breu),(.26,3.7,tinta),(.15,5.1,ferro),(.001,5.5,ferro)]:
        ring0=[p(a+k*r*cos(tau*i/32),h+k*r*sin(tau*i/32),z) for i in range(32)]
        if ant:
            for j in range(32):
                f=sin(j*tau/32-.63)
                quad(ant[j-1],ant[j],ring0[j],ring0[j-1],tint(cor,1+.29*f))
        ant=ring0
    for i in range(8):
        t=tau*(i+.5)/8
        ponto(p(a+.94*r*cos(t),h+.94*r*sin(t),3.95),r*.023,cromo)


def caixa(p,clara=False):
    # O mesmo par de caixas aparece na fachada e de cada lado do trono.
    case=0xc36526 if clara else 0x7a3529
    casco(p,-58,0,116,172,-56,54,case)
    metal(p,-58,0,116,172,-2,0x32283b,3)
    metal(p,-55,4,110,164,-.65,0xa34c20 if clara else 0x293854,3)
    for x in (-52,52):
        for h in (10,162):
            ponto(p(x,h,1),2.2,zinco)
            ponto(p(x-.4,h+.6,2.5),.82,gelo)
    falante(p,0,68,46,bronze if clara else zinco)
    falante(p,-26,135,20,ouro if clara else cromo)
    for i in range(6):
        placa(p,3,126+3*i,37,1.4,breu,1)
        placa(p,3,127+3*i,37,.65,grafite,1.18)
    for i in range(-3,4):
        placa(p,i*7-2.6,7,5.2,5,breu,1.63)
        placa(p,i*7-2.2,8,3.2,2.9,[ouro,menta,cromo][i%3],1.9)
    for x in (-58,56):
        casco(p,x,0,3,172,-2,4,ferro)
    for h in (1,167):
        casco(p,-58,h,116,4,-57,58,tinta)
        placa(p,-56,h+2,112,.7,zinco,1.6)


def tapete(x,y,w,d,ang,c=palha,franja=True):
    # Tatame trançado com orla dupla e pontas de junco desfiadas.
    a,b=cos(ang),sin(ang)
    def p(i,j,z):
        return x+i*a-j*b,y+i*b+j*a,z
    for j in range(18):
        e=-d*.5+d*j/18
        v=e+d/18
        quad(p(-w*.5,e,.22),p(w*.5,e,.22),p(w*.5,v,.22),p(-w*.5,v,.22),tint(c,1-.067*(j%2)))
        for i in range(-5,5):
            tx=(i+(j%2)*.5)*w/10
            if u(0,1)<.72:
                quad(p(tx,e,.25),p(tx+2,e,.25),p(tx+2,v,.25),p(tx,v,.25),tint(c,u(.84,1.11)))
    for k in [-1,1]:
        for f,cor,r in [(0,couro,2.1),(3,ouro,1.6),(5,couro,.53)]:
            a0=k*(w*.5-f)
            a1=a0-r*k
            quad(p(a0,-d*.5,.29),p(a1,-d*.5,.29),p(a1,d*.5,.29),p(a0,d*.5,.29),cor)
        if franja:
            for j in range(26):
                v=-d*.5+j*d/26
                tri(p(k*w*.5,v,.26),p(k*w*.5,v+1.7,.26),
                    p(k*(w*.5+u(2,7.1)),v+u(-1,2),.17),pick([palha,bronze,marfim]))
            # Bainha pespontada e viés junto aos cordões dos cantos.
            for j in range(8):
                v=d*((j+.5)/8-.5)
                l=k*(w*.5-1.04)
                quad(p(l-.7,v,.34),p(l,v-1.66,.34),p(l+.7,v,.34),p(l,v+1.66,.34),marfim)


def trave(a,b,w=8):
    # Treliça com dois cordões de aço e diagonais soldadas.
    def p(t,k):
        x,y,z=meio(a,b,t)
        return x,y,z+k*w
    for k in (-1,1):beam(p(0,k),p(1,k),2.22,tinta)
    n=max(2,int(hypot(b[0]-a[0],b[1]-a[1])/16))
    for i in range(n):
        s=1 if i%2 else -1
        beam(p(i/n,s),p((i+1)/n,-s),1.11,ferro,6)
        ponto(p(i/n,s),1.7,zinco)


def refletor(x,y,z,dir,luz=marfim,s=1):
    # Garfo articulado na haste do projetor e lente com três aros.
    p=frente(x,y,dir,s,z)
    for k in (-13,13):
        beam(p(k,-22),p(k,0),1.63,ferro,6)
        ponto(p(k,-22),1.91,zinco)
    beam(p(-13,0),p(13,0),1.87,ferro,6)
    for a,b,r,t,c in [(-14,-10,7,10,ferro),(-10,5,10,10,tinta),
                      (-7,-5,11,11,grafite),(-1,1,11,11,grafite),(5,11,10,13,breu),
                      (11,12,12,12,zinco),(12,13,10,9,luz),(13,13.5,6,6,gelo)]:
        beam(p(0,-22,a),p(0,-22,b),r*s,c,14,t*s)


def tambor(x,y,z,r,h,c):
    cylinder(x,y,z,r,h,c,18,r*.96)
    cylinder(x,y,z+h,r,1.03,marfim,18,r)
    for altura in (z+3,z+h-.6):ring(x,y,altura,r,1.13,ouro,16)
    for j in range(9):
        a=tau*j/9
        b=a+pi/9
        beam((x+r*cos(a),y+.6*r*sin(a),z+3),
             (x+r*cos(b),y+.6*r*sin(b),z+h),.59,cromo,5)
        ponto((x+r*cos(b),y+.6*r*sin(b),z+h),1.14,breu)


def trompa(x,y,s,dir):
    p=frente(x,y,dir,s)
    # O tubo se abre em sino e a borda arredondada reflete o céu.
    tubo(x,y,0,6*s,51*s,bronze)
    ant=[]
    for r,d,h,c in [(6,0,48,bronze),(7,4,55,ouro),(8,10,59,bronze),
                    (13,17,63,mel),(24,24,67,ouro),(23,25,67,marfim),
                    (21,24,67,ouro),(11,17,63,bronze),(6,11,59,couro),(.02,8,56,breu)]:
        cur=[p(r*cos(a),h+r*sin(a),d-r*.46*sin(a)) for a in (tau*i/28 for i in range(28))]
        if ant:
            for j in range(28):
                k=sin(j*tau/28+1.1)
                quad(ant[j-1],ant[j],cur[j],cur[j-1],tint(c,.88+.32*k**8+.13*k))
        ant=cur
    ring(x,y,11*s,7*s,1.5*s,ouro)
    shadow(x,y,.1,13*s,6*s,.52)


def feixe(x,y,s):
    # Feixes de folhas de taboa amarrados no alto, como os do disco.
    shadow(x,y,.07,64*s,31*s,.45)
    cylinder(x,y,1,59*s,132*s,0x296740,24,19*s)
    for i in range(74):
        a=tau*i/74
        c=pick([0x97c744,0x34774a,0x57aa38,0x558830,0xc4d845,0x307445])
        ant=[]
        k=u(.82,1.17)
        for r,z,w in [(71,0,2),(68,22,7),(54,74,5),(19,132,3),(23,150,3),(u(18,41),u(154,187),.04)]:
            def p(l,f=0):
                return x+s*((r*k+f)*cos(a)-l*sin(a)),y+.6*s*((r*k+f)*sin(a)+l*cos(a)),s*z
            cur=[p(-w),p(0,3*k),p(w)]
            if ant:
                for j in (0,1):
                    quad(ant[j],ant[j+1],cur[j+1],cur[j],tint(c,(.8+.37*j)*min(1.1,.7+z/220)))
            ant=cur
    for i in range(4):ring(x,y,(128+3.4*i)*s,26*s,2.4*s,[0x555829,0xbcd35a][i%2],24)


def moita(x,y,s):
    c=pick([0x2a8852,0x84ae30,0x237657,0x6e9531])
    for i in range(14):
        a=u(0,tau)
        l=u(3,29)*s
        h=u(12,46)*s
        r=u(2,5.7)*s
        def p(j,t,k):
            return (x+j*l*cos(a)-t*r*sin(a),y+.6*(j*l*sin(a)+t*r*cos(a)),k*h)
        for j in (-1,1):
            quad(p(.28,0,.49),p(.5,j,.49),p(.6,j*.56,.72),p(.65,0,.7),tint(c,1+.22*j))
            tri(p(.5,j,.49),p(.28,0,.49),p(.03,0,0),tint(c,.62))
            tri(p(.6,j*.56,.72),p(.65,0,.7),p(1,0,1),tint(c,1.11+.26*j))


def paisagem():
    # Linha d'água baixa sob o céu e as nuvens da margem oposta.
    quad((-9,6,-21),(905,6,-21),(905,125,-21),(-9,125,-21),0x2687ac)
    for j in range(8):
        x=-12;y=-34+j*5.5
        quad((x,y,-23),(912,y,-23),(912,y+5.5,-23),(x,y+5.5,-23),mix(0x3a9abe,0x98edee,j/8))
    for x in range(-8,918,108):
        for i in range(8):
            a=x+u(-49,48);b=u(-13,5)
            ball(a,b,-18,u(7,26),2,u(1,3),0xbee8ff,8,4)
    for j in range(460):
        x=u(0,900); y=u(20,81); l=u(4,33)
        tri((x,y,-20.8),(x+l,y,-20.8),(x+l*.37,y+u(.3,1.3),-20.8),
            pick([0x16829c,0x5bd5db,0x418aaa]))
    costa=[(-24,99),(81,101),(151,74),(179,65),(231,61),(258,73),(411,84),(720,112),(912,128)]
    ant=[]
    for j in range(80):
        cur=[]
        for x in range(-12,921,9):
            a=x+u(-2.67,2.67)
            y=interp(costa,a)+6*j+u(-1.75,1.75)
            cur.append((a,y,u(-.13,.02)))
        for i in range(1,len(ant)):
            x,y,_=cur[i]
            f=.54+.19*sin(.046*x+.029*y)+.11*cos(.076*y-.039*x)+u(-.13,.13)
            k=abs(y-interp([(0,165),(169,178),(366,220),(462,308),(635,441),(905,443)],x))
            tom=mix(0x589238,0xbed254,f)
            tom=mix(tom,mix(0xae9149,0xf3ce72,f),max(0,.58-k*.005))
            # Círculos de luz na área livre sob os projetores.
            for a,b,c in [(87,223,0xb7e2ab),(162,239,0xffdb84),(222,241,0xffbd76),
                          (318,270,0xa2e7af),(431,166,0xffdf86)]:
                t=max(0,1-hypot((x-a)/45,(y-b)/24))
                tom=mix(tom,c,.56*t*t)
            quad(ant[i-1],ant[i],cur[i],cur[i-1],tom)
        ant=cur
    for i in range(6100):
        x,y=u(0,900),u(94,524)
        r=u(.6,5.7)
        if x<78 or x>867 or y>interp([(290,404),(420,516)],x) or (x>539 and y<270):continue
        if 164<x<475 and 202<y<338:continue
        if u(0,1)<.21:
            grass(x,y,u(.34,1.04),u(.8,1.13),.08)
        else:
            tri((x,y,.04),(x+r,y+u(-1,1),.04),(x+r*.4,y+u(.64,2.6),.04),
                pick([0x98ab45,0xc6d15b,0x80a943,0xe7c261]))
    for x,y,s in [(892,253,1.47),(728,210,1.1),(792,233,1.09),
                  (700,300,1.32),(886,286,1.65),(-20,155,.93),(275,586,.96)]:
        feixe(x,y,s)
    for a,b in [([(-16,253),(31,158),(123,92),(181,63),(224,64)],33),
                ([(674,128),(674,223),(584,269),(617,279),(715,319),(900,353)],37),
                ([(245,570),(285,470),(404,519),(481,570)],35)]:
        for (x,y),(xx,yy) in zip(a,a[1:]):
            for j in range(int(hypot(xx-x,yy-y)/4)):
                t=u(0,1)
                i=x+t*(xx-x)+u(-17,19)
                k=y+t*(yy-y)+u(-8,10)
                moita(i,k,u(.55,1.58))
                if j%2:
                    for _ in range(4):
                        flowers(i+u(-8,8),k+u(1,10),u(1.05,1.79),pick([0xffab34,0xffea9b,0xff6770]))
    for j in range(61):
        x=u(563,885)
        y=min(339,266+(x-563)*.273+16*sin((x-545)*.017)**2+u(-5,14))
        moita(x,y,u(.46,.9))
        for i in range(5):
            flowers(x+u(-7,7),y+u(5,15),u(1.15,2.05),pick([0xffbb34,0xffda9b,0xff6570]))
    for x,y in [(161,83),(579,273),(218,72)]:
        trompa(x,y,u(.79,1.17),.91 if x>295 else -.69)
    for x,y,r in [(646,289,19),(44,145,16),(20,145,17),(80,129,12),(13,208,12)]:
        tambor(x,y,0,r,r*3,couro)


def palco():
    # Praticável em chapa xadrez, fora do percurso de 110 a 111.
    quad((-4,297,.19),(340,388,.19),(242,540,.19),(-4,540,.19),grafite)
    for j in range(31):
        for i in range(46):
            x=i*7; y=305+j*7
            if y<300+.27*x or x>337-.74*(y-390):continue
            d=1 if (i+j)%2 else -1
            quad((x-2.6,y-2*d,.29),(x-1,y+.71*d,.49),
                 (x+2.6,y+2*d,.29),(x+1,y-.71*d,.49),0x74828c)
    inicio=len(scene._faces)
    for x,y in [(279,417),(11,329)]:
        p=frente(x,y,.37,.56)
        caixa(p)
        shadow(x,y,.31,35,13,.47)
    recuo(inicio,.89,98)
    # Tarol, pratos e caixa de bumbo no canto sul.
    for x,y,r,h in [(31,492,41,57),(102,469,21,36),(27,440,19,42)]:
        tambor(x,y,0,r,h,0xaf4d25)
    for x,y,h in [(89,513,84),(158,471,61),(16,455,76)]:
        cylinder(x,y,.1,1.7,h,cromo,8)
        cylinder(x,y,h,26,3,ouro,24,11)
        cylinder(x,y,h+3,11,3,bronze,18,5)
        ponto((x,y,h+7),3,ferro)
        for j in range(3):
            beam((x,y,26),(x+14*cos(tau*j/3),y+9*sin(tau*j/3),0),1.2,ferro)
    # O jogador pode percorrer toda a faixa sob a treliça suspensa.
    inicio=len(scene._faces)
    a=(-15,221,148)
    b=(321,271,148)
    trave(a,b)
    for x in (0,1):
        p=meio(a,b,x)
        cabo([(p[0],p[1],p[2]),(p[0],p[1]-13,248),(p[0]+7,p[1]-12,401)],2,tinta)
    for i in range(10):
        t=(i+.42)/10
        x,y,z=meio(a,b,t)
        refletor(x,y,z-6,.45*sin(i*2.1),pick([ouro,menta,marfim,0xff947c]),1.15)
        if i>0:
            x0,y0,z0=meio(a,b,t-.1)
            cabo([(x0,y0,z0),((x+x0)*.5,(y+y0)*.5,z-17),(x,y,z)],.77,breu,6)
        shadow(x+5,y-44,.13,16,8,.29)
    recuo(inicio,3.75,410)
    for x,y,w,d,a in [(232,253,103,50,-.09),(328,249,96,53,-.39),
                       (429,231,83,37,-.25),(367,316,127,45,-.24)]:
        tapete(x,y,w,d,a)


def fachada():
    p=frente(417,97,.19)
    casco(p,-168,0,358,229,-101,95,tinta)
    for i in range(-11,14):
        casco(p,i*15,0,12,216,-6,2,ferro)
    placa(p,-55,0,107,111,breu,-.5)
    for e in [-1,1]:
        x=54*e
        casco(p,x-4,0,8,180,-8,12,couro)
        for z in (5,17,88,96):
            casco(p,x-6,z,12,4,-3,11,ouro)
    for x,y in ((300,89),(574,132)):
        caixa(frente(x,y,.19,.92,6),True)
        box(x,y-11,3,122,34,6,tinta,.19)
    # Passadeira bordada no gatilho 111 e aparelho de som na lateral.
    tapete(390,127,90,36,.131,seda,False)
    for i in range(6):
        x,y=390+27*cos(tau*i/6),127+10*sin(tau*i/6)
        quad((x-5,y,.6),(x,y-4,.6),(x+5,y,.6),(x,y+4,.6),ouro)
    inicio=len(scene._faces)
    trompa(448,261,.78,-.73)
    recuo(inicio,.72,76)
    p=frente(491,132,.42,.77)
    casco(p,-23,0,46,66,-36,34,couro)
    metal(p,-25,0,50,66,-2,grafite,2)
    mostrador(p,-21,38,41,23)
    falante(p,0,19,17,bronze)


if __name__=="__main__":
    paisagem()
    palco()
    fachada()
    salvar("geko1",896,512)
