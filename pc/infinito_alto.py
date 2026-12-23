"""Circuitos do Monte Infinito: placas, filetes de luz e contatos de cobre.
As linhas são partes da geometria. Não dependem de uma textura sobre a cena.
"""
from pathlib import Path
import sys

_pasta=str(Path(__file__).resolve().parents[1]/'src'/'maps')
if _pasta not in sys.path:
    sys.path.insert(0,_pasta)
from scene import quad,tint


def mesclar(a,b,t):
    return sum(round((a>>k&255)*(1-t)+(b>>k&255)*t)<<k for k in (0,8,16))


# Trilhas em malha de 14 passos. Os loops se fecham ao girar as tampas.
_linhas=[
    [(0,1),(0,0),(2,0),(2,1),(1,1),(1,2),(3,2),(3,0),(4,0),(4,3),(0,3),(0,5),(1,5),(1,4),(3,4)],
    [(0,7),(0,6),(2,6),(2,5),(3,5),(3,7),(2,7),(2,8),(0,8)],
    [(4,4),(4,9),(0,9),(0,13),(3,13),(3,12),(1,12),(1,10),(2,10),(2,11),(4,11),(4,13)],
    [(5,13),(5,10),(4,10),(4,9)],
    [(5,0),(5,8),(6,8),(6,1),(7,1),(7,10),(6,10),(6,13),(8,13)],
    [(9,1),(9,0),(12,0),(12,1),(11,1),(11,2),(8,2),(8,0)],
    [(10,1),(10,0)],
    [(8,3),(12,3),(12,2),(13,2),(13,13),(12,13),(12,10),(10,10),(10,11),(11,11)],
    [(8,4),(12,4),(12,5),(9,5),(9,8),(8,8),(8,6)],
    [(10,6),(12,6),(12,7),(11,7),(11,8),(12,8),(12,9),(10,9),(10,7)],
    [(10,12),(8,12),(8,11),(9,11),(9,9),(8,9),(8,10)],
    [(9,13),(11,13),(11,12)],
]


def circuito(a,b,c,d,face=0,rot=0):
    """Cada face usa quatro vértices 3D em sentido horário vistos pela câmera."""
    ponta=face in (0,3)
    longe=face==4
    escuro=face==3
    def p(x,y,z):
        if z>.4 and not ponta:
            z+=1.5
        i,j=x/16.,y/16.
        f=(1-i)*(1-j);g=i*(1-j);h=i*j;k=j*(1-i)
        return (a[0]*f+b[0]*g+c[0]*h+d[0]*k,
                a[1]*f+b[1]*g+c[1]*h+d[1]*k+.8*z,
                a[2]*f+b[2]*g+c[2]*h+d[2]*k+z)
    def faixa(t,z):
        return (p(t,t,z),p(16-t,t,z),p(16-t,16-t,z),p(t,16-t,z))
    def placa(x,y,w,h,t,z):
        quad(p(x,y,z),p(x+w,y,z),p(x+w,y+h,z),p(x,y+h,z),t)
    def borda(t,e,z,cor):
        a,b=faixa(t,z),faixa(t+e,z+.09)
        for k in range(4):
            quad(a[k-1],a[k],b[k],b[k-1],tint(cor,(1.08,1.19,.8,.73)[k]))
    def painel(t,z,cor):
        # A câmera em perspectiva torna a profundidade das laterais não
        # linear. Subdividir o suporte evita cortar trilhas pela diagonal.
        n=1 if ponta else 3 if longe else 5
        k=(16.-2*t)/n
        for i in range(n):
            for j in range(n):
                placa(t+k*i,t+k*j,k,k,cor,z)
    painel(0,0,0x071224)
    borda(.15,.34,.10,0x285964 if ponta else 0x415162)
    borda(.47,.12,.22,0x65f9c8 if ponta else 0xc18d53)
    resina=0x10303c if ponta else 0x192b3c
    if escuro:resina=0x162036
    painel(.62,.25,resina)
    if longe:
        for linea in _linhas[::4]:
            for (x,y),(v,t) in zip(linea,linea[1:]):
                placa(1.3+min(x,v),1.3+min(y,t),abs(x-v)+.38,abs(t-y)+.38,0x829657,.48)
        return
    def giro(x,y):
        for _ in range(rot%4):
            x,y=13-y,x
        return x+1.5,y+1.5
    for n,linea in enumerate(_linhas):
        linha=[giro(x,y) for x,y in linea]
        for (x,y),(v,t) in zip(linha,linha[1:]):
            if ponta:
                cor=(0x59ff93,0x3de9a9,0x80ffa0,0x42f08c)[(n+rot)%4]
                if escuro:cor=0x237975
            else:
                cor=mesclar(0x33b7a0,0xffbb44,min(1,.023*(x+v)+.014*(y+t)))
                if face==1:cor=tint(cor,.84)
            xx,yy=min(x,v),min(y,t)
            w,h=abs(x-v),abs(y-t)
            if ponta:
                placa(xx-.34,yy-.34,w+.68,h+.68,mesclar(resina,cor,.20),.43)
            placa(xx-.182,yy-.182,w+.364,h+.364,cor,.66)
            if ponta and w+h>2:
                placa(xx-.084,yy-.084,w+.168,h+.168,mesclar(cor,0xddffd5,.31),.78)
        if n in (1,4,8,10):
            x,y=linha[-1]
            placa(x-.32,y-.32,.64,.64,0xa5e69d if ponta else 0xffc85c,.88)
            placa(x-.145,y-.145,.29,.29,0x183850,.98)
    for x in (.72,15.28):
        for y in (.72,15.28):
            placa(x-.16,y-.16,.32,.32,0xe9dc91 if ponta else 0xd2935e,1.)

def cidade(n,p,w,h):
    """Colmeia exterior do cume. Cada prisma segue a câmera da sala.
    Comprimir a profundidade mantém as torres abaixo do piso translúcido.
    """
    from random import Random
    from infinito_salas import projetar,fio
    from infinito_base import tela
    rng=Random(13600+n)
    u=rng.uniform
    for j in range(48):
        a,b=j*h/48,(j+1)*h/48
        co=mesclar(0x033a3c,0x010620,min(1.,j/37))
        quad(projetar(-3,a,-930),projetar(w+3,a,-930),
             projetar(w+3,b,-930),projetar(-3,b,-930),co)
    def corpo(x,y,topo,base,t,matiz,brilho):
        def v(i,j,k,d=0):
            a,b=tela(p(x+i*t,y+j*t,k))
            return projetar(a,b,-210+k*29+y*.47+d)
        alto=[v(i,j,topo) for i,j in [(0,0),(1,0),(1,1),(0,1)]]
        baixo=[v(i,j,base) for i,j in [(0,0),(1,0),(1,1),(0,1)]]
        s=[tela(k) for k in alto+baixo]
        if min(j for i,j in s)>h+2 or max(j for i,j in s)<-1:return
        if min(i for i,j in s)>w+2 or max(i for i,j in s)<-2:return
        cor=mesclar(0x038f6b,0x3bfe40,matiz)
        fio_topo=mesclar(0x41fda3,0x94fe45,matiz)
        tom=tint(cor,brilho)
        luz=tint(fio_topo,brilho)
        # Nervuras compartilham o eixo do prisma. Acessos binários alternam
        # entre as arestas para dar escala ao panorama nos recortes próximos.
        for i in range(4):
            a,b=alto[i-1],alto[i]
            c,d=baixo[i],baixo[i-1]
            x0,y0=tela(a)
            x1,y1=tela(b)
            x2,y2=tela(d)
            if (x1-x0)*(y2-y0)-(y1-y0)*(x2-x0)<=.5:continue
            def f(q,k,dist=0):
                l,r=(1-q)*k,q*k
                m,e=(1-q)*(1-k),q*(1-k)
                return tuple(A*m+B*e+C*r+D*l+u for A,B,C,D,u in zip(a,b,c,d,(0,.8*dist,dist)))
            c0=mesclar(0x03142a,tom,.41 if i%2 else .64)
            c1=mesclar(0x041329,tom,.47)
            for j in range(5):
                k=j*.2
                quad(f(0,k),f(1,k),f(1,k+.2),f(0,k+.2),mesclar(c0,c1,k))
            for q in (.025,.975):
                fio(f(q,0,2),f(q,1,2),1.04,luz)
            for j in range(12):
                k=(j+.2)/12
                fio(f(.033,k,3.2),f(.975,k,3.2),.50,tint(luz,.85))
                if (i+j)%6==2:
                    fio(f(.15,k+.03,3.2),f(.83,k+.03,3.2),.79,tint(luz,1.47))
                    fio(f(.15,k+.03,3.2),f(.15,k+.068,3.2),.76,luz)
            if i%2==0 and u(0,1)<.75:
                fio(f(.22,0,2.6),f(.22,.97,2.6),.44,luz)
            for j in range(5):
                k=.05+j*.18
                fio(f(.05,k,2.19),f(.95,k,2.19),.61 if j%2 else .86,tint(luz,.76))
                if u(0,1)>.30:continue
                for q in (.38,.61,.82):
                    if u(0,1)<.47:
                        fio(f(q,k+.04,3),f(q,k+.086,3),1.08,luz)
                if u(0,1)<.26:
                    fio(f(.05,k+.11,3),f(.95,k+.11,3),1.41,mesclar(luz,0xd4ffc5,.3))
        # Tampas texturizadas e aro de emissão.
        quad(*alto,mesclar(0x011931,tom,.56))
        for k in range(4):
            def alto_z(a):return a[0],a[1]+.56,a[2]+.7
            fio(alto_z(alto[k-1]),alto_z(alto[k]),1.04,luz)
        if u(0,1)<.63:
            r=tint(luz,.74)
            fio(v(.15,.13,topo,1),v(.15,.85,topo,1),.52,r)
            fio(v(.15,.85,topo,1),v(.82,.85,topo,1),.52,r)
            fio(v(.82,.85,topo,1),v(.82,.34,topo,1),.52,r)
            fio(v(.82,.34,topo,1),v(.43,.34,topo,1),.52,r)
    escala=2.42 if n==98 else 1.86
    for k in range(1280 if n==98 else 1650):
        x,y=u(-19,110),u(-34,114)
        if n==99 and 30<x<69 and 30<y<84:continue
        if n==98 and y>38 and abs(x-46)<8:continue
        topo=u(-6.1,.51)
        if y<28:topo+=.9
        base=topo-u(1.12,4.4)
        c=u(.04,.99)
        brilho=(1.08+topo*.093)*u(.73,1.19)
        corpo(x,y,topo,base,u(.61,1.23)*escala,c,brilho)
    for _ in range(693):
        x,y=u(0,w),u(0,h)
        z=-115.
        fio(projetar(x,y,z),projetar(x,y+u(.5,4),z),
            u(.48,1.66),rng.choice((0x91f591,0x59e5c1,0xa9c859)))
        if u(0,1)<.06:
            fio(projetar(x-3,y+1,z),projetar(x+3,y+1,z),.58,0xa1ffa2)
            fio(projetar(x,y-3,z),projetar(x,y+5,z),.62,0xc2ffd9)


def cristal(p,x,y,borda=0,cor=0x11253a):
    """Um módulo do tabuleiro holográfico ocupa quatro células por lado."""
    from math import sin
    from infinito_salas import fio
    from random import Random
    rng=Random((x+73)*997+y*3)
    u=rng.uniform
    def t(i,j,z):
        a,b,_=p(x+i*4,y+j*4)
        return a,b+.8*z,z
    cast=sin(y*.26+x*.31)*.03
    fundo=mesclar(cor,0x29ba83,u(.02,.095)+cast)
    # Halo dourado em camadas concêntricas e emendas finas de luz.
    anterior=None
    for k,c in [(0,0xfffc63),(.019,0xcdff24),(.029,0xabc732),(.049,0x818f22),
                (.078,0x56762e),(.117,0x345638),(.16,0x29433e),(.224,fundo)]:
        v=[t(i,j,k) for i,j in [(k,k),(1-k,k),(1-k,1-k),(k,1-k)]]
        if anterior:
            for j in range(4):
                quad(anterior[j-1],anterior[j],v[j],v[j-1],mesclar(c,fundo,.03))
        anterior=v
    quad(*v,fundo)
    for i in range(3):
        # Reflexos em degraus dos painéis do abismo.
        a,b=u(.17,.56),u(.12,.49)
        c,d=a+u(.04,.24),b+u(.15,.34)
        mat=mesclar(fundo,0x21b789,u(.015,.117))
        quad(t(a,b,.37),t(c,b,.37),t(c+.03,d,.37),t(a+.03,d,.37),mat)
    for i,j in [(0,0),(1,0),(0,1),(1,1)]:
        a,b=.052*(1-2*i),.052*(1-2*j)
        quad(t(i,j,.76),t(i+a,j,.76),t(i+a,j+b,.76),t(i,j+b,.76),0xfffd95)
    for i,(a,b,c,d) in enumerate([(0,0,1,0),(1,0,1,1),(1,1,0,1),(0,1,0,0)]):
        if borda&(1<<i):
            def q(f,z):
                X,Y,_=t(a+f*(c-a),b+f*(d-b),0)
                return X,Y,z
            quad(q(0,-1),q(1,-1),q(1,-8),q(0,-8),0x0e453f)
            fio(q(0,-.5),q(1,-.5),1.13,0xf3fb39)
            fio(q(0,-7),q(1,-7),1.18,0x64e7a7)
            for f in (.14,.8):
                fio(q(f,-3.5),q(f+.07,-3.5),1.12,0xaffffc)
