"""YAKA18 • Depósito do elevador. python -B pc/mansao18.py.

As salas usam a câmera de cada .MAP e um referencial local em unidades
de 100 do disco, com altura positiva acima das tábuas. Os eixos do
depósito, por exemplo, seguem Y e -X da grade original de colisão.
"""
from math import sin,cos,sqrt,pi,tau,hypot
from random import Random
from loja2 import scene,salvar,mix
from scene import tri,quad,tint,shadow,ring

rng=Random(60)
u,pick=rng.uniform,rng.choice
preto=0x17162a
noite=0x242138
ferro=0x344156
aco=0x577188
luz=0xb1c1be
nogueira=0x743c32
madeira=0x97502f
mogno=0x482936
ouro=0xd6a75d
mel=0xffc05b
marfim=0xf3dfac
branco=0xfff4d4
vinho=0x912c43
azul=0x46658e
verde=0x237e68


def camera(w,h,eye,alvo,lente,origem,lado,fundo):
    # O mesmo giro da homografia MAP, inclusive para objetos elevados.
    def unit(x,y,z):
        r=sqrt(x*x+y*y+z*z)
        return x/r,y/r,z/r
    a,b,c=unit(*(v-t for v,t in zip(alvo,eye)))
    l,m,n=unit(c,0,-a)
    d,e,f=b*n,c*l-a*n,-b*l
    ex,ey,ez=(v/50 for v in eye)
    def v(x,y,hz=0):
        i=origem[0]+lado[0]*x+fundo[0]*y-50-ex
        j=-hz-ey
        k=50-origem[1]-lado[1]*x-fundo[1]*y-ez
        q=lente/(a*i+b*j+c*k)
        xx=w*.5+(l*i+n*k)*q
        yy=h*.5+(d*i+e*j+f*k)*q
        altura=(d*i-e*ey+f*k)*lente/(a*i-b*ey+c*k)+h*.5-yy
        z=altura*.91
        return (xx,yy+.8*z,z)
    return v


def local(v,x,y,z=0,a=0):
    c,s=cos(a),sin(a)
    return lambda i,j,k=0:v(x+c*i-s*j,y+s*i+c*j,z+k)


def ponto(v,x,y,z,r,c):
    xx,yy,zz=v(x,y,z)
    scene.ball(xx,yy,zz,r,r*.62,r,c,10,6)


def sombra(v,x,y,rx,ry,k=.48):
    xx,yy,z=v(x,y,.03)
    shadow(xx,yy,z,rx,ry,k)


def varao(v,a,b,r,c,n=7,t=None):
    if t is None:t=r
    x,y,h=(i-j for i,j in zip(b,a))
    l=hypot(x,y)
    g=hypot(l,h)
    if g==0:return
    i,j=(y/l,-x/l) if l else (1,0)
    def aro(o,w):
        return [v(o[0]+w*(i*cos(u)-j*h/g*sin(u)),o[1]+w*(j*cos(u)+i*h/g*sin(u)),
                  o[2]-w*l/g*sin(u)) for u in (tau*k/n for k in range(n))]
    p,q=aro(a,r),aro(b,t)
    for k in range(n):
        quad(p[k-1],p[k],q[k],q[k-1],c)
        tri(p[k-1],p[k],v(*a),c)
        tri(q[k-1],q[k],v(*b),c)


def cilindro(v,x,y,z,r,h,c,n=12,t=None):
    varao(v,(x,y,z),(x,y,z+h),r,c,n,t)


def caixa(v,x,y,z,w,d,h,c):
    def nivel(k):
        return [v(x+i*w/2,y+j*d/2,k) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    a,b=nivel(z),nivel(z+h)
    for i in range(4):quad(a[i-1],a[i],b[i],b[i-1],c)
    quad(*b,tint(c,1.08))
    quad(*a,tint(c,.75))


def tacas(v,x,y,z,lista,n=15):
    for (a,r,c),(b,q,_) in zip(lista,lista[1:]):
        cilindro(v,x,y,z+a,r,b-a,c,n,q)


def linha(v,pontos,r,c):
    for a,b in zip(pontos,pontos[1:]):varao(v,a,b,r,c)


def assoalho(v,w,d,brilho=1,vertical=False):
    # Juntas alternadas, nós e filetes de madeira encerada.
    if vertical:
        old=v
        v=lambda x,y,z=0:old(y,x,z)
        w,d=d,w
    quad(v(-.1,-.1,-.12),v(w+.1,-.1,-.12),v(w+.1,d+.1,-.12),v(-.1,d+.1,-.12),mogno)
    n=round(d*1.35)
    for i in range(n):
        y=d*(i+.5)/n
        x=0
        while x<w:
            a=min(w-x,u(3,10) if not x else u(8,16))
            c=tint(mix(0x8b543b,0xc48451,u(.18,.89)),brilho*(.74+.27*sin(pi*y/d)))
            caixa(v,x+a/2,y,-.103,max(.001,a-.022),d/n-.019,.095,c)
            for _ in range(9):
                s=u(.03,.9)
                t=y+u(-.44,.44)*d/n
                tri(v(x+s*a,t,.007),v(x+(s+.1)*a,t+.005,.008),v(x+(s+.03)*a,t+.023,.009),
                    tint(c,u(.72,1.17)))
            if a>1:
                for j in [-1,1]:
                    cilindro(v,x+.12,y+j*.23,0,.029,.021,0x54302d,5)
            x+=a


def viga(v,x,y,z,w,h,c):
    caixa(v,x,y,z,w,.22,h,c)
    caixa(v,x,y+.13,z+.04,w,.073,.051,tint(c,1.33))


def painel(v,w,h,co=0x87705e,baixo=3.8):
    for j in range(8):
        caixa(v,w*(j+.5)/8,-.31,-.06,w/8,.22,h+.06,co)
    if baixo:
        caixa(v,w/2,.03,0,w,.15,baixo,0x744337)
        n=max(1,round(w/2.65))
        for i in range(n):
            x=(i+.5)*w/n
            caixa(v,x,.14,.42,w/n-.23,.18,baixo-.89,0x985f42)
            caixa(v,x,.24,.61,w/n-.5,.07,baixo-1.25,0x603642)
            for k in [-1,1]:
                linha(v,[(x,.3,.8),(x+k*.55,.3,baixo*.48),(x,.3,baixo-.81)],.036,ouro)
                caixa(v,x+k*.45*w/n,.19,.2,.09,.13,baixo-.38,bronze)
        for z,c in [(0,mogno),(.25,madeira),(baixo-.3,mogno),(baixo,ouro)]:
            viga(v,w/2,.22,z,w,.18,c)
    n=round(w/1.15)
    m=round((h-baixo)/1.93)
    for i in range(n):
        x=(i+.5)*w/n
        for j in range(m):
            z=baixo+(j+.5)*(h-baixo)/m
            a,b=v(x,.02,z+.74),v(x,.02,z-.74)
            for d in [-1,1]:
                k=v(x+d*.33,.02,z)
                tri(a,b,k,tint(co,1.05))
                tri(k,v(x+d*.42,.02,z),a,tint(co,.72))
                tri(k,v(x+d*.42,.02,z),b,tint(co,.76))
            tri(v(x,.038,z-.37),v(x+.16,.038,z+.13),v(x-.16,.038,z+.13),tint(co,.75))
    for z,c in [(h-.5,ouro),(h-.4,mogno),(h-.12,nogueira)]:
        viga(v,w/2,.07,z,w,.22,c)


bronze=0xad7440


def portal(v,x,w,h,c=mogno):
    caixa(v,x,.38,0,w,.15,h,0x0c1021)
    for d in [-1,1]:
        caixa(v,x+w*.5*d,.47,0,.48,.48,h,c)
        caixa(v,x+(w*.5+.08)*d,.74,.11,.058,.09,h-.32,tint(c,1.67))
    viga(v,x,.59,h-.13,w+.9,.57,c)
    viga(v,x,.64,h+.38,w+1.2,.12,tint(c,1.38))


def mesa(v,x,y,w,d,h,c):
    caixa(v,x,y,h-.33,w,d,.33,c)
    caixa(v,x,y,h-.46,w-.15,d-.15,.14,bronze)
    for i in (-1,1):
        for j in (-1,1):
            a,b=x+(w*.5-.48)*i,y+(d*.5-.5)*j
            caixa(v,a,b,0,.32,.32,h-.38,nogueira)
            caixa(v,a,b,.14,.41,.41,.24,mogno)
            sombra(v,a,b,6,3)
    sombra(v,x,y,52,22)


def fio(v,pts,r,c):
    ant=None
    for i in range(len(pts)-1):
        a,b,d,e=pts[max(0,i-1)],pts[i],pts[i+1],pts[min(i+2,len(pts)-1)]
        for j in range(11):
            t=j/10
            q=tuple(.5*(2*B+(D-A)*t+(2*A-5*B+4*D-E)*t*t+(-A+3*B-3*D+E)*t**3)
                    for A,B,D,E in zip(a,b,d,e))
            if ant and ant!=q:varao(v,ant,q,r,c)
            ant=q


def deposito():
    v=camera(640,640,(-1700,-900,700),(0,-300,0),686,(57.2,38.8),(0,1),(-1,0))
    assoalho(v,18,20,.94,True)
    # Argamassa velha, com as chapas de manutenção assimétricas.
    w=local(v,18,0,0,pi/2)
    for parede,d in [(v,18),(w,20)]:
        caixa(parede,d/2,-.12,0,d,.22,21,0x989483)
        for j in range(2400):
            x,z=u(.12,d-.12),u(.2,20.9)
            tri(parede(x,.01,z),parede(x+u(.02,.13),.012,z-.087),
                parede(x+.05,.01,z+u(.04,.31)),pick([0x8a827a,0x837971,0xb0ad92]))
        viga(parede,d/2,.03,0,d,.3,0x734231)
    # Batente em diagonal entre as paredes, alinhado ao gatilho 82.
    ang=.41
    port=local(v,10.8,0,0,ang)
    caixa(port,4.4,-.09,0,8.55,.19,21,0xaaa38a)
    portal(port,4.39,5.95,7.29,ferro)
    caixa(port,7.67,.77,2.47,.76,.32,1.37,preto)
    caixa(port,7.67,.96,2.73,.49,.08,.78,0x75ff70)
    cabo=[(7,.4,11),(6,.4,11),(5.95,.4,9.3),(4.24,.54,9.3),(4.24,.77,8.34)]
    linha(port,cabo,.175,ferro)
    tacas(port,4.24,.77,7.39,[(0,.13,ferro),(.16,.29,mel),(.8,.49,preto),(1.04,.11,preto)],8)
    for i in range(3):
        z=5.7+i*1.83
        varao(v,(1,.32,z),(10-i,.32,z),.17,ferro)
        for x in [4,7]:varao(v,(x,.32,z),(x+.24,.32,z),.228,aco)
    for i in range(3):
        z=9.9+i*.58
        varao(w,(3,.34,z),(20,.34,z),.19,ferro)
    for i in (8,11):
        linha(w,[(i,.77,20.4),(i,.77,5.65),(19,.77,5.65)],.23,ferro)
        for z in (7.6,10.8):cilindro(w,i,.77,z,.38,.62,aco)
    caixa(v,2,2,0,4,3.8,10,madeira)
    for x in [1,3]:caixa(v,x,3.94,.33,1.8,.29,9.24,0x76432c)
    for x,y,r in [(7.4,2.1,.32),(6.8,3.5,-.27)]:
        t=local(v,x,y,0,r)
        for k in (-1,1):
            caixa(t,2*k,.14,0,.39,.31,5,bronze)
            caixa(t,0,.14,2.54+2.19*k,4.34,.32,.38,ouro)
    mesa(v,3.17,8.35,5.85,4.91,3.02,nogueira)
    mesa(v,2,4.12,3.5,2.58,4.7,madeira)
    for z in range(7):ring(*v(2,4.02,4.82+z*.17),14+z*.83,1.8,bronze)
    for j in range(3):
        fio(v,[(3+1.45*cos(i*tau/12),8.5+1.1*sin(i*tau/12),3.13+j*.14)
               for i in range(13)],.08,verde)
    fio(v,[(.4,12,.1),(2,15,.1),(6,13,.1),(7,10,.1),(6,8,.1),(8,11,.1),
           (5,13,.1),(7,16,.1),(4,17,.1),(2,14,.1)],.075,azul)
    fio(v,[(1,13,.17),(2,15,.17),(5,15,.17),(9,13,.17),(11,15,.17),(11,19,.17)],.08,vinho)
    # Ossos decorativos e um radiador desmontado no canto direito.
    for y in (11.45,12.7):
        a,b=(16.35,y,.56),(17.9,y-.2,4.48)
        varao(v,a,b,.46,marfim,12)
        for x,t,z in (a,b):
            for d in (-.42,.42):ponto(v,x+d,t,z,9,marfim)
    t=local(v,16,14,0,-.49)
    caixa(t,0,0,.15,3.9,1.1,2.47,ferro)
    for i in range(13):
        caixa(t,-1.8+.28*i,.61,.28,.1,.13,2.25,aco if i%2 else luz)
    caixa(v,5.1,20.33,-.12,5.26,.82,.14,nogueira)
    for j in range(6):
        caixa(v,2.65+j*.98,20.21,.02,.055,.69,.025,ouro)
    salvar("mansao18",640,640)


if __name__=="__main__":
    deposito()
