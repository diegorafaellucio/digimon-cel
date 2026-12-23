"""BETL01, cais dos besouros. Gerar com python -B pc/besouro1.py.

As árvores centenárias e o relvado iluminado são compartilhados com a
entrada do coliseu. A superfície do toco, evento 81, está à altura do piso.
"""
from math import pi,tau,sin,cos,sqrt,hypot,ceil
from mata4a import campo,agua,moitas,inicio,u,rng,pick,entre,p,curva,pedra
from loja2 import salvar,mix,bronze,ferro,ouro,mel,aceso,estanho
from scene import tri,quad,beam,ring,box,ball,cylinder,tint,shadow
from gramado import grass,flowers
from arvores import bush,_tuft,tree

sombra=0x1a3a38
casca=0x653832
cedro=0xa25d2f
musgo=0x548442
erva=0x86be43
marfim=0xffe6a1
azul=0x378d9a


def tapete(x,y):
    # Manchas de luz quentes atravessando as copas. A faixa do caminho
    # é verde mais clara, sem substituir o relvado por uma estrada.
    t=.45+.2*sin(x*.038+.81*sin(y*.064))+.11*cos(.091*y-.016*x)
    t+=.16*sin(.025*y+.029*x)+.09*cos(.15*y+.082*x)
    return mix(mix(0x246b45,0x74aa43,1.76*t),0xc0d85d,(t-.4)*1.86)


def folhagem(x,y,z,s,c):
    # Roseta de folhas lanceoladas, cada uma dobrada pela nervura.
    for j in range(12):
        a=tau*(j+u(-.36,.36))/12
        l=s*u(11,34); b=s*u(3.3,8.5); h=s*u(5,26)
        def v(t,d):
            return (x+l*t*cos(a)-d*sin(a),y+.6*(l*t*sin(a)+d*cos(a)),
                    z+h*t+7*s*sin(t*pi)-.38*abs(d))
        k=u(.67,1.19)
        for d in (-b,b):
            cor=tint(c,k*(.97+.13*d/b))
            tri(v(0,0),v(.49,0),v(.49,d),tint(cor,.69))
            quad(v(.49,0),v(.77,0),v(.77,d*.81),v(.49,d),cor)
            tri(v(.77,0),v(1,0),v(.77,d*.81),tint(cor,1.22))
        tri(v(0,0),v(.8,-s*.6),v(1,0),tint(c,1.38))


def cipo(x,y,z,n,s=1):
    for j in range(n):
        a=(x,y,z)
        x+=s*u(-4,4)
        y+=u(-2,2)
        z-=s*u(6,10)
        beam(a,(x,y,z),1.05*s,0x55542f,5)
        d=(-1)**j
        w=u(6,11)*s
        c=pick([0x6ca934,0x3e9153,0x4a883a,0x89ae3e])
        t=(x+d*w*1.3,y+4,z-.88*w)
        b=(x+d*w*.72,y+4.6,z)
        tri((x,y,z),b,(x+d*w,y,z+w*.61),tint(c,1.2))
        tri((x,y,z),t,b,c)
        tri(t,b,(x+d*w*1.38,y+1,z+w*.21),tint(c,1.18))
        tri((x,y,z),t,(x+d*w*.3,y+3,z-w*.7),tint(c,.76))


def gigante(x,y,r,altura,porta=None,cor=casca):
    # A boca do tronco é um vão abobadado na própria malha. O parâmetro
    # y é a frente da raiz, medido no plano do personagem.
    largura,h=porta if porta else (0,0)
    def ponto(a,z):
        t=a/r
        c=max(0,1-t*t)**.5
        k=min(1,z/altura)
        f=1-.105*k
        v=sin(a*.27+.81*sin(z*.026))+.6*cos(a*.11+z*.006)+.51*sin(.78*a)
        d=(1-k)**7*9
        if porta and abs(a)<=largura:return x+a,y-.1*r*(1-c),z
        return (x+a*f+sin(.019*z)*3,y+c*(v*3+d+4*sin(.051*a+.006*z))-.56*r*(1-c)-k*11,z)
    if porta:
        arcos=[(-r,-largura,0),(-largura,largura,1),(largura,r,0)]
    else:
        arcos=[(-r,r,0)]
    for a,b,arco in arcos:
        n=max(4,ceil((b-a)/6.1))
        if arco:n=max(n,29)
        e=[]
        for i in range(n+1):
            v=a+(b-a)*i/n
            z0=h*(.41+.59*sqrt(max(0,1-(v/largura)**2))) if arco else -4
            e.append((v,z0,u(.65,1.23)))
        ant=[]
        for j in range(22):
            pts=[ponto(v,z0+(altura-z0)*j/21) for v,z0,_ in e]
            if ant:
                for k in range(n):
                    l,d,f,g=ant[k],ant[k+1],pts[k+1],pts[k]
                    c=tint(mix(cor,sombra,max(0,(5-j)*.14)),e[k][2]*u(.93,1.09))
                    quad(l,d,f,g,c)
                    if rng.random()<.73:
                        a1=entre(l,d,.17); b1=entre(l,d,u(.27,.95))
                        if rng.random()<.08:c=mix(c,musgo,.73)
                        tri(a1,b1,entre(g,f,.48),tint(c,u(.68,1.47)))
                    if rng.random()<.09:
                        m=entre(l,g,.5)
                        ball(*m,4.6,1.8,8.6,tint(c,.7),6,3)
            ant=pts
        if arco:
            # Madeira recém-cortada ao longo do túnel.
            centro=[ponto(v,z) for v,z,_ in e]
            for j in range(13):
                def v(i,d):
                    a,g,z=centro[i]
                    return x+(a-x)*(1-.028*d),g-2.4*d,z*(1-.056*d)
                for i in range(n):
                    c=mix(0xd5914b,0xfff1a8,j/9)
                    quad(v(i,j),v(i+1,j),v(i+1,j+1),v(i,j+1),tint(c,u(.86,1.16)))
                    if j==0:
                        beam(centro[i],centro[i+1],2.21,0x50312b)
                    if j in (1,4,6,9):beam(v(i,j),v(i+1,j),.96,0xffcc6c)
                    if j==12:
                        a1,g,h1=v(i,j);a2,g2,h2=v(i+1,j)
                        t=(i+.5)/n
                        quad((a1,g,0),(a2,g2,0),(a2,g2,h2),(a1,g,h1),mix(0xf5b55a,marfim,sin(pi*t)))
                for i,d in ((0,-1),(-1,1)):
                    a,g,z=v(i,j);b,l,w=v(i,j+1)
                    quad((a,g,0),(b,l,0),(b,l,w),(a,g,z),tint(0xd18743,.8+.05*j))
            def q(l,d):return x+d*largura*(1-l*.019),y+21-l*3,.89
            for j in range(18):
                quad(q(j,-1),q(j,1),q(j+1,1),q(j+1,-1),mix(0xf7b65c,0xfff6b9,j*.097))
            for j in (1,3,6,8,11,12,15):
                for k in range(9):
                    a,b=k/4.5-1,(k+1)/4.5-1
                    beam(q(j+a*a,a),q(j+b*b,b),.62,0xd69e56,5)
            for d in (-1,1):
                for j in (0,1,3,4):
                    beam(q(0,d*(1-.042*j)),q(15,d*(1-.042*j)),.55,0xf6ca73)
                for i in range(6):
                    t=y-3*i
                    tri((x+d*(largura+6),t,1.03),(x+d*(largura-9),t-8,1.03),(x+d*(largura+3),t-17,1.05),0xeab869)
    for d in (-1,1):
        for i in range(5):
            a=d*u(.6*r,r)
            if abs(a)<largura+5:continue
            b=ponto(a,93)
            v=ponto(a,24)
            t=(v[0]+d*u(16,44),v[1]+u(9,24),-1)
            beam(b,v,7,cor,8,14)
            beam(v,t,15,tint(cor,.86),8,4)
            shadow(*t[:2],.29,19,9,.48)
            folhagem(v[0]+d*4,v[1]+8,5,.67,0x42874f)
        for j in range(4):
            a=d*u(.65,.91)*r
            b=ponto(a,u(.27,.81)*altura)
            cipo(b[0],b[1]+9,b[2],rng.randint(4,9),u(.67,1.27))
    for j in range(16):
        a=u(-.92,.92)*r
        z=u(max(h+7,altura*.43),altura)
        v=ponto(a,z)
        folhagem(v[0],v[1]+6,v[2],u(.61,1.22),pick([0x4f964c,0x388752,0x608f35]))
    for j in range(15):
        a=u(-.91,.91)*r
        z=u(.74,1.01)*altura
        b=ponto(a,z)
        w=u(.16,.4)*r
        _tuft(b[0],b[1]+11,z,w,w*.65,w*.61,pick([0x376c39,0x3d824c,0x72a63e]),w/13,True)
    shadow(x,y,.41,r*1.44,r*.51,.55)


def margens():
    perfil=[(784,306),(756,314),(678,331),(646,357),(617,414),(583,447),
            (542,479),(536,524),(474,594),(440,660)]
    def lago(x,y):
        k=curva([(b,a) for a,b in perfil],y)
        return mix(0x54dbc6,0x1b739e,(x-k)/229+.07*cos(y*.34+.074*x))
    agua(768,640,-18,lago,276)
    def cor(x,y):
        d=min(abs(x-338-57*sin(y*.025)),hypot(x-493,y-337)*.72)
        return mix(tapete(x,y),0xbbd95b,.64-d/175)
    chao=[(-29,-29),(784,-29)]+perfil+[(-29,660)]
    campo(chao,cor,pasto=lambda x,y: not (y<71 and 250<x<461 or x>463 and y>400))
    for a,b in zip(perfil,perfil[1:]):
        n=ceil(hypot(a[0]-b[0],a[1]-b[1])/9)
        for j in range(n):
            v,w=entre(a,b,j/n),entre(a,b,(j+1)/n)
            for z,d,c in [(0,-4,0x7c9a3d),(-4,-22,0x8e5334)]:
                quad((*v,z),(*w,z),(*w,d),(*v,d),tint(c,u(.85,1.05)))
            x,y=v
            if not (400<y<512):
                grass(x,y,1.32,.83)
                if j%3==1:pedra(x,y,-12,6,6,8,0x72836b)
    for _ in range(78):
        x,y=u(503,779),u(346,653)
        r=u(.9,5)
        if y<519 and x<656:continue
        tri(p(x-r,y,-14),p(x+3*r,y-.38,-14),p(x+r,y+.33*r,-14),0xc1fff4)


def cais():
    # Patamar de desembarque no tronco serrado. A casca mergulha na água
    # e o miolo escuro é raso para preservar a ativação da flauta.
    x,y=566,459
    n=78
    perfil=[u(.959,1.04)+.038*sin(i*.82) for i in range(n)]
    def v(j,r,z):
        a=tau*j/n
        rr=r*perfil[j%n]
        return x+rr*cos(a),y+.63*rr*sin(a),z
    for i in range(n):
        c=tint(cedro,u(.68,1.06))
        for r,q,z,t in [(86,84,-37,-7),(84,80,-7,1.1),(80,72,1.1,1.35)]:
            quad(v(i,r,z),v(i+1,r,z),v(i+1,q,t),v(i,q,t),c)
        if i%6==0:
            tri(v(i,84,-5),v(i+1,80,1.34),v(i,56,1.47),casca)
        tri(v(i,72,1.32),v(i+1,72,1.32),(x,y,1.22),tint(0xe3a05c,u(.96,1.02)))
        for j in range(11):
            r=19+j*5.1
            quad(v(i,r,1.45),v(i+1,r,1.45),v(i+1,r+.83,1.45),v(i,r+.83,1.45),0xb66a35)
        quad(v(i,20,1.51),v(i+1,20,1.51),v(i+1,15,1.54),v(i,15,1.54),0x74402f)
        tri((x,y,1.6),v(i,15,1.55),v(i+1,15,1.55),0x37283a)
    for j in range(14):
        a=tau*j/14
        x1=x+76*cos(a); y1=y+46*sin(a)
        cylinder(x1,y1,1.19,1.46,.86,bronze,7)


def ruina(x,y,z,s):
    # Adutora abandonada, coberta de musgo.
    def v(m,t,h):
        return x+s*(m+15*t),y+s*(-m*.27+32*t),z+s*(h+56*(1-t))
    for j in range(3):
        f,g=j/3,(j+1)/3
        quad(v(-34,f,0),v(34,f,0),v(34,g,0),v(-34,g,0),pick([0xb5bf73,0xafbb76,0xa7b570]))
        for k in range(12):
            def t(i,r,z):return v(10*r*cos(i*pi/6),(f+g)*.5+.129*r*sin(i*pi/6),z)
            quad(t(k,1.1,.34),t(k+1,1.1,.34),t(k+1,.89,1.8),t(k,.89,1.8),0x869151)
            quad(t(k,.89,1.8),t(k+1,.89,1.8),t(k+1,.77,.81),t(k,.77,.81),0x4a5541)
            tri(t(k,.77,.81),t(k+1,.77,.81),t(k,0,.63),0x203344)
        for k in range(42):
            a,b=pick((-1,1))*u(11,29),u(f+.01,g-.05)
            tri(v(a,b,.2),v(a+3,b+.015,.21),v(a+2,b+.076,.22),pick([0x919e62,0xdee08f,0x81935c]))
    for m in [-34,34]:
        tri(v(m,0,0),v(m,1,0),v(m,0,-64),0x576545)
    quad(v(-34,0,-64),v(34,0,-64),v(34,0,0),v(-34,0,0),0x445642)
    bush(x-16*s,y+6*s,.85*s,.84,z+53*s)
    for a in (-28,22):
        for j in range(6):
            b=u(.07,.94)
            folhagem(*v(a+u(-4,4),b,2),u(.21,.46),0x7ca334)
    for a in (-1,1):
        beam(v(31*a,0,0),v(31*a,1,0),2.1,tint(musgo,1.14),7)
    shadow(x,y+12*s,z+.24,59*s,34*s,.6)


def bosque():
    inicio(105)
    margens()
    for x,y,r,h in [(111,80,116,302),(59,295,67,417),(33,538,67,663),
                    (613,231,91,352),(530,61,34,303),(755,166,79,358)]:
        gigante(x,y,r,h)
    for x,y,s in [(214,111,.64),(166,216,.49),(151,352,.77),(704,280,1.31),
                  (565,279,.77),(40,611,1.7),(390,645,1.33),(712,95,1.21)]:
        bush(x,y,s,.77)
        folhagem(x,y,8,s,0x619b3a)
    for j in range(26):
        x=u(18,458)
        y=u(588,684)
        bush(x,y,u(1.09,2.22),u(.6,.98))
    moitas([(171,170),(272,589),(150,235),(536,175),(666,325),(91,399),(102,512)],.69)
    for x,y,s in [(142,252,.58),(560,245,.77),(325,608,.78),(731,292,.87)]:
        folhagem(x,y,0,s,erva)
    for x,y,s in [(81,563,1.2),(82,480,1),(93,524,.7),(503,224,.71),(658,316,.71),
                  (142,384,.71),(125,347,1),(276,563,.59),(453,533,.69),(824,278,1.43)]:
        bush(x,y,1.08*s,.89)
        folhagem(x,y,10*s,s,0x569643)
    for x,y in [(24,558),(52,556),(86,572),(158,582),(190,611),(234,628),
                (361,611),(430,647),(422,573),(733,322),(706,261)]:
        folhagem(x,y,27,1.48,0x5fa340)
    ruina(579,285,.1,1.12)
    ruina(337,587,.1,.91)
    cais()
    salvar("besouro1",768,640)


if __name__=="__main__":
    bosque()

