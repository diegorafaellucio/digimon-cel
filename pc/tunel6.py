"""Túnel da broca, TUNN06, mapa 29. Gerar com python -B pc/tunel6.py.

O piso e a galeria usam a projeção do jogo de PC. Na galeria fechada,
a posição e o contorno de IWA.TMD vêm da câmera do mapa no disco USA.
O jogo de PC carrega as malhas prontas, sem acesso ao disco.
"""
from math import sin, cos, pi, tau, hypot, sqrt
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / "src" / "maps"))
import scene
from scene import tri, quad, beam, tint, shadow
from referencias import Disc, DISC, unpack

W,H = 384,256
rng = Random(2906120)
u,pick = rng.uniform,rng.choice


def mix(a,b,k):
    k=min(1.,max(0.,k))
    return sum(round((a>>i&255)*(1-k)+(b>>i&255)*k)<<i for i in (0,8,16))


def entre(a,b,k):
    return tuple(x+(y-x)*k for x,y in zip(a,b))


def ponto(x,y,z):
    return x,y+.8*z,z


def limite(y):
    # Margem do patamar a partir da grade projetada. O alargamento no
    # primeiro plano é o acesso pelo sul. A célula 51 ocupa o outro extremo.
    perfil=[(108,256,300),(115,237,301),(120,201,299),(126,187,297),
            (131,163,293),(139,142,287),(146,157,278),(153,146,274),
            (159,108,270),(166,73,269),(176,28,265),(182,5,264),
            (187,-7,263),(200,-13,261),(216,-14,258),(234,-15,254),
            (262,-23,248),(310,-30,235)]
    for a,b in zip(perfil,perfil[1:]):
        if y<=b[0]:
            return entre(a[1:],b[1:],max(0.,(y-a[0])/(b[0]-a[0])))
    return perfil[-1][1:]


def rocha(x,y,z,w,d,h,cor,n=7):
    fase=u(0,1)
    base=[]
    for i in range(n):
        a=tau*(i+fase+u(-.12,.12))/n
        base.append((w*cos(a)*u(.88,1.11),d*sin(a)*u(.86,1.12)))
    topo=(x-u(-.23,.23)*w,y+u(-.2,.2)*d,z+h)
    ult=[]
    for t,q,br in ((-.18,.92,.64),(.25,1,.79),(.71,.81,1.),(.94,.42,1.06)):
        nova=[(x+dx*q,y+dy*q,z+h*(t+u(-.089,.089))) for dx,dy in base]
        if ult:
            for i in range(n):
                quad(ult[i-1],ult[i],nova[i],nova[i-1],tint(cor,br*u(.88,1.1)))
        ult=nova
    for i in range(n):
        tri(ult[i-1],ult[i],topo,tint(cor,u(1.08,1.23)))


def brasa(x,y,z,s,c):
    quad(ponto(x-s,y,z),ponto(x+.26*s,y-2.14*s,z),ponto(x+s,y,z),
         ponto(x-.21*s,y+1.26*s,z),c)


def galeria():
    # Ao fundo, luz do rio de lava. A luminosidade cresce na base da
    # chaminé. As faixas torcidas se perdem no ar quente acima da entrada.
    ant=[]
    for j in range(30):
        linha=[]
        for i in range(29):
            x=174+i*7+u(-2,2)+5*sin(j*.47+i)
            y=12+j*4.2+u(-1.1,1.1)
            linha.append(ponto(x,y,-116+u(-.8,.8)))
        for a,b,c,d in zip(ant,ant[1:],linha[1:],linha):
            x=c[0]-275
            r=hypot(x,(y-95)*.66)
            k=.75-.67*r/33+.074*sin(.16*x-.22*y)+.054*cos(.16*y+.41*x)
            cor=mix(0xff6324,0xffed76,k)
            quad(a,b,c,d,cor)
        ant=linha

    # Anéis de basalto de diâmetro crescente. As coordenadas da seção
    # marcam as bordas e a abóbada que enquadram a trilha do fundo.
    aneis=[
        (278,85,24,27,-105,0xf57231),(278,83,30,31,-95,0xee5826),
        (278,82,35,37,-89,0xc65a32),(278,84,38,40,-77,0xbd6b3d),
        (277,83,42,45,-76,0xab5530),(274,84,50,51,-69,0x84442f),
        (270,86,56,57,-61,0x895038),(270,86,59,62,-58,0xb67844),
        (266,85,64,70,-58,0x845035),(262,90,76,79,-52,0x5b3c36),
        (253,90,82,94,-44,0x543637),(248,94,94,108,-37,0x83563f),
        (246,94,101,119,-36,0x684132),(236,94,119,137,-29,0x583332),
        (228,104,128,144,-23,0x402e38),(228,104,144,163,-21,0x4e3736),
        (217,109,159,177,-17,0x372934),(201,116,162,194,-10,0x302335),
        (194,121,176,208,-8,0x58423c),(181,121,209,226,-5,0x473438),
        (194,130,320,310,-4,0x322737),
    ]
    n=56
    ultimo=[]
    for j,(cx,cy,rx,ry,z,cor) in enumerate(aneis):
        pontos=[]
        for i in range(n):
            a=tau*(i+u(-.26,.26))/n
            k=1+.06*cos(6*a+.12*j)+.046*sin(3*a+.39*j)+u(-.045,.045)
            x=cx+cos(a)*rx*k
            y=cy+sin(a)*ry*k
            pontos.append(ponto(x,y,z+u(-1.5,1.5)))
        if ultimo:
            for i in range(n):
                a,b,c,d=ultimo[i-1],ultimo[i],pontos[i],pontos[i-1]
                tom=tint(cor,u(.76,1.22))
                if j>5 and i%5==1: tom=tint(tom,.72)
                centro=entre(entre(a,c,.45),entre(b,d,.5),.5)
                centro=(centro[0]+u(-2,2),centro[1],centro[2]+u(.1,3.8))
                for k,(p,q) in enumerate(((a,b),(b,c),(c,d),(d,a))):
                    tri(p,q,centro,tint(tom,(1.15,.97,.83,.94)[k]))
        ultimo=pontos


def barranco():
    # Fenda ao lado da trilha, iluminada de baixo. A escarpa direita
    # fica em primeiro plano, quase negra nas bordas do enquadramento.
    prev=[]
    for y in range(121,285,5):
        a,b=limite(y)
        perfil=[(a-85,-26),(a-37,-19),(a-4,-14),(b+1,-18),
                (b+12,-14),(b+26,-18),(b+58,-13),(b+88,-10),(435,-8)]
        nova=[ponto(x+u(-3,3),y+u(-1.2,1.2)-max(0,136-y)*(.84+.52*sin(x*.078)),
                    z+u(-.62,.62)) for x,z in perfil]
        for k,(p,q,v,w) in enumerate(zip(prev,prev[1:],nova[1:],nova)):
            t=.27+.37*sin(.07*y+.018*p[0])
            cor=mix(0x63312c,0xcf5932,t)
            if k in (0,6,7):cor=tint(cor,.63)
            a=tint(cor,u(.7,1.06))
            b=tint(cor,u(.71,1.09))
            if k>=3:
                tri(p,q,v,a)
                tri(v,w,p,b)
        prev=nova
    for i in range(63):
        y=u(122,281)
        x=limite(y)[1]+u(21,98)
        r=u(5,20)
        rocha(x,y,-15,r,r*.54,r*1.12,tint(0x83412e,u(.81,1.17)))
    for i in range(20):
        y=22+i*15
        x=362+31*sin(i*.26+.47)
        rocha(x,y,1,u(25,46),u(16,32),u(26,51),pick([0x553736,0x744838,0x402e33]))
    for i in range(18):
        x=u(-12,46)
        y=u(46,165)
        rocha(x,y,-1,u(14,33),u(9,25),u(24,61),pick([0x3c3038,0x583a38,0x4a3437]))


def recorte(pontos,dist):
    novo=[]
    if not pontos:return novo
    a=pontos[-1]
    da=dist(*a)
    for b in pontos:
        db=dist(*b)
        if (da<0)!=(db<0):
            novo.append(entre(a,b,da/(da-db)))
        if db<=0:novo.append(b)
        da,a=db,b
    return novo


def estrato():
    # Fraturas interligadas de tamanhos irregulares em perspectiva.
    # As células são recortadas pela borda do caminho, inclusive no
    # estreitamento imediatamente abaixo do escavador.
    centros=[]
    y=104
    while y<299:
        esq,dir=limite(y)
        inc=6+(y-100)*.119
        x=esq-16
        while x<dir+15:
            centros.append((x,y+u(-.44,.44)*inc))
            x+=inc*u(.82,2.14)
        y+=inc*u(.83,1.06)
    for x,y in centros:
        viz=[(hypot(i-x,1.25*(j-y)),i,j) for i,j in centros if (i,j)!=(x,y)]
        pts=[(-12,108),(330,108),(330,300),(-12,300)]
        for _,a,b in sorted(viz)[:30]:
            pts=recorte(pts,lambda i,j:(i-(x+a)/2)*(a-x)+1.56*(j-(y+b)/2)*(b-y))
        pts=recorte(pts,lambda i,j:limite(j)[0]-i)
        pts=recorte(pts,lambda i,j:i-limite(j)[1])
        if len(pts)<3:continue
        x0,y0=[sum(v)/len(v) for v in zip(*pts)]
        cor=tint(mix(0xe1a958,0xaa8059,(y-110)/110),u(.83,1.16))
        h=u(.44,1.44)*max(.49,(y-80)/93)
        k=u(.08,.16)
        topo=[]; baixo=[]
        for a,b in pts:
            i,j=entre((a,b),(x0,y0),u(.01,.026))
            baixo.append((i,j,u(-.56,-.1)))
            i,j=entre((a,b),(x0,y0),k*u(.54,1.45))
            topo.append((i,j,h*u(.29,1.13)))
        for i in range(len(topo)):
            a,b=topo[i-1],topo[i]
            quad(baixo[i-1],baixo[i],b,a,tint(cor,u(.56,.96)))
            tri(a,b,(x0,y0,h),tint(cor,u(.91,1.09)))
        if y>160 and rng.random()<.42:
            a,b=pick(topo),pick(topo)
            q=entre(a,(x0,y0,h),.69)
            tri(a,q,(q[0]-.52,q[1]+.36,q[2]+.1),tint(cor,.47))


def piso():
    # O perfil inferior mantém a superfície contínua entre as fraturas.
    anterior=[]
    faixas=[108,112,116,120,122,125,129,134,139,145,152,158,166,176,190,207,232,262,300]
    for j,y in enumerate(faixas):
        a,b=limite(y)
        nova=[]
        for i in range(9):
            t=(i+u(-.23,.23))/8 if 0<i<8 else i/8
            x=a+(b-a)*t
            k=max(.34,(y-100)*.037)
            nova.append((x,y+u(-k,k)*.75,-.8))
        if anterior:
            for i,(p,q,r,s) in enumerate(zip(anterior,anterior[1:],nova[1:],nova)):
                quad(p,q,r,s,tint(0x8b543e,u(.75,1.09)))
            for i in (0,-1):
                x0,y0,_=anterior[i]
                x1,y1,_=nova[i]
                quad(anterior[i],nova[i],(x1,y1,-48),(x0,y0,-48),pick([0x663d32,0x47292d,0x7f4d39]))
        anterior=nova
    estrato()


def cristais(x,y,z,t):
    for i in range(6):
        dx=x+u(-5,5)*t
        dy=y+u(-2,2)*t
        altura=t*u(6,14)
        raio=t*u(1.4,2.6)
        a=u(-.78,.78)
        base=[]; miolo=[]
        for k in range(5):
            r=tau*k/5
            base.append((dx+cos(r)*raio,dy+.6*sin(r)*raio,z))
            miolo.append((dx+cos(r)*raio*.75+altura*a,dy+.45*sin(r)*raio,z+altura*.73))
        p=dx+altura*a*1.23,dy-.2*raio,z+altura
        for j in range(5):
            c=pick([0xf87a30,0xffb02d,0xff6022,0xff9e23])
            quad(base[j-1],base[j],miolo[j],miolo[j-1],c)
            tri(miolo[j-1],miolo[j],p,tint(c,1.48))


def detalhe():
    for i in range(230):
        y=u(122,273)
        x0,x1=limite(y)
        t=u(.38,1.3)*min(1.6,.005+(y-81)*.0095)
        lado=pick((-1,1))
        x=(x0 if lado==-1 else x1)+lado*u(1,9)*t
        r=t*u(1,8)
        rocha(x,y,-1.7,r,r*.72,r*.99,pick([0x7a4835,0x916144,0xc5894e,0xaf724d]))
    for i in range(920):
        y=u(124,263)
        a,b=limite(y)
        x=u(a,b)
        d=min(x-a,b-x)
        r=max(.33,(y-105)/78)*u(.24,1.11)
        if d<15 or rng.random()<.22:
            z=max(.35,(y-105)/90)*.68
            rocha(x,y,z,r*1.5,r*.79,r*.9,pick([0x704839,0xd59c5f,0xe4b46a,0x945b45]),5)
    for x,y,z,s in [(138,149,-2,.85),(53,161,-2,1.31),(272,182,-2,1.09),
                    (262,248,-1,1.63),(336,138,-2,.63)]:
        rocha(x,y+2,z-2,11*s,5*s,4*s,0x49303a)
        cristais(x,y,z,s)
    # Cinzas suspensas nas laterais da passagem e pontos de luz.
    for i in range(128):
        x,y=u(8,376),u(6,253)
        if x>131 and x<297 and y>108: continue
        z=u(6,20)
        c=pick([0xe55d29,0xef8e2a,0xffd477,0xff9d44])
        brasa(x,y,z,u(.12,.71),c)
    # Basalto quebrado no limite das escarpas. Lascas marcam a
    # transição entre as paredes e os blocos mais chatos do piso.
    for x,y in [(87,149),(313,124),(329,114),(68,156),(130,127),(105,143)]:
        for j in range(9):
            r=u(2,10)
            rocha(x+u(-16,16),y+u(-4,6),-8,r,r*.64,r*1.6,
                  tint(0x64413a if x<200 else 0x954832,u(.65,1.12)))


def camera(p):
    def unit(v):
        m=sqrt(sum(j*j for j in v))
        return tuple(j/m for j in v)
    olho=tuple(2*v for v in p[:3])
    frente=unit(tuple(p[i+3]-p[i] for i in range(3)))
    direita=unit((frente[2],0,-frente[0]))
    baixo=(frente[1]*direita[2],frente[2]*direita[0]-frente[0]*direita[2],-frente[1]*direita[0])
    def projetar(x,y,z):
        d=[x-olho[0],y-olho[1],z-olho[2]]
        vx,vy,vz=(sum(i*j for i,j in zip(e,d)) for e in (direita,baixo,frente))
        return W*.5+p[27]*vx/vz,H*.5+p[27]*vy/vz,vz
    return projetar


def pedreira():
    # O evento 29/254 chama spawnBoulder com uma translação fixa.
    # https://github.com/jype0/dw_decomp/blob/main/src/main/map_object.c#L616-L637
    with DISC.open("rb") as disco:
        arquivos=Disc(disco)
        modelo=arquivos["ETCNA/IWA.TMD"]
        mapa=arquivos[next(n for n in arquivos.files if n.endswith("/TUNN06.MAP"))]
    p=unpack("38i",mapa,unpack("I",mapa)[0])
    assert (p[36]*128,p[37]*128)==(W,H)
    proj=camera(p)
    _,_,n,pos,nv,_,_,pr,nf,_=unpack("10I",modelo)
    assert (n,nv,nf)==(1,44,84)
    _,_,centro=proj(-300,-500,2000)
    pts=[]
    for i in range(nv):
        x,y,z=unpack("3h",modelo,pos+12+i*8)
        a,b,d=proj(x-300,y-500,z+2000)
        # Preserva o enquadramento e a ordem das faces na câmera de PC.
        elev=23+(centro-d)*.041+(93-b)*.31
        pts.append((a,b,elev))
    assert min(x for x,y,z in pts)>218 and max(x for x,y,z in pts)<311
    shadow(254,129,2.6,43,8,.82)
    shadow(252,128,2.6,51,11,.41)
    for i in range(nf):
        k=pr+12+i*24
        assert modelo[k:k+4]==bytes([7,5,0,36])
        v=[pts[j] for j in unpack("3H",modelo,k+18)]
        x,y,z=[sum(q)/3 for q in zip(*v)]
        quente=min(1.,max(0.,1.16-z/38+(92-y)/55+(x-260)/145))
        cor=mix(0x554034,0xed743a,quente)
        cor=tint(cor,u(.8,1.24))
        elevado=(x,y,z+u(.4,2.4))
        for a,b in zip(v,v[1:]+v[:1]):
            miolo=entre(a,elevado,.069)
            fim=entre(b,elevado,.069)
            quad(ponto(*a),ponto(*b),ponto(*fim),ponto(*miolo),tint(cor,u(.72,.93)))
            tri(ponto(*miolo),ponto(*fim),ponto(*elevado),tint(cor,u(.88,1.15)))
            if rng.random()<.59:
                p=entre(miolo,fim,u(.28,.69))
                q=entre(p,elevado,u(.32,.97))
                tri(ponto(*p),ponto(*q),ponto(p[0]+.72,p[1]+.78,p[2]+1.26),tint(cor,.5))
    for i in range(19):
        x=u(225,277)
        r=u(1.1,4.25)
        rocha(x,u(129.5,133.5),.34,r,r*.67,r*.88,pick([0x69503a,0x80533d,0x935337]))


def salvar(nome):
    f,s=scene._faces,scene._shadows
    nf,ns=len(f)//40,len(s)//24
    assert nf<500000 and ns<30000
    (PC/"recursos"/"mapas"/f"{nome}.mesh").write_bytes(struct.pack("<4s4I",b"DWC2",W,H,nf,ns)+f+s)
    print(f"{nome} {W}x{H}, {nf} faces, {ns} sombras")


if __name__=="__main__":
    galeria()
    barranco()
    piso()
    detalhe()
    salvar("tunel6")
    pedreira()
    salvar("tunel6-fechado")
