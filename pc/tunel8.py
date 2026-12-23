"""TUNN08, a câmara de Meramon. Gerar com python -B pc/tunel8.py.
O corredor TUNN07 usa as mesmas ferramentas de rocha e magma em tunel7.py.
As coordenadas são as dos dois MAP. O caminho permanece em z=0.
"""
from pathlib import Path
from random import Random
from math import cos, sin, hypot, tau, pi
import struct
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import tri, quad, shadow, tint

W,H=896,512
LAVA=-110
rng=Random(310803)
u,pick=rng.uniform,rng.choice


def mix(a,b,t):
    t=min(1,max(0,t))
    return sum(round((a>>k&255)*(1-t)+(b>>k&255)*t)<<k for k in (0,8,16))


def lerp(a,b,t):
    return tuple(x+(y-x)*t for x,y in zip(a,b))


def altura(x,perfil):
    for (a,b),(c,d) in zip(perfil,perfil[1:]):
        if x<=c:return b+(d-b)*max(0,(x-a)/(c-a))
    return perfil[-1][1]


def cortar(vertices,a,b,c):
    # Semiplano a*x+b*y <= c. Recortar os blocos antes de chanfrar as
    # arestas evita repetição de ladrilhos ou juntas de largura constante.
    novo=[]
    for p,q in zip(vertices,vertices[1:]+vertices[:1]):
        x=a*p[0]+b*p[1]-c
        y=a*q[0]+b*q[1]-c
        if x<=0:novo.append(p)
        if (x<=0)!=(y<=0):novo.append(lerp(p,q,x/(x-y)))
    return novo


def placas(dx,dy,ymin,ymax):
    """Diagrama de Voronoi no plano do chão, com y já em perspectiva."""
    nx,ny=int(W/dx)+2,int((ymax-ymin)/dy)+2
    sementes={(i,j):(i+u(-.43,.43),j+u(-.43,.43))
              for i in range(-3,nx+3) for j in range(-3,ny+3)}
    for i in range(-1,nx):
        for j in range(-1,ny):
            x,y=sementes[i,j]
            v=[(-2,-2),(2,-2),(2,2),(-2,2)]
            for a in range(i-2,i+3):
                for b in range(j-2,j+3):
                    if i==a and j==b:continue
                    s,t=sementes[a,b]
                    l,r=s-x,t-y
                    v=cortar(v,l,r,(l*l+r*r)*.5)
            yield x*dx,y*dy+ymin,[(a*dx,b*dy) for a,b in v]


def faixa(a,b,c):
    for i in range(len(a)):
        quad(a[i-1],a[i],b[i],b[i-1],c)


def cinza(x,y,z,r,c,h):
    """Seixos com uma aba iluminada pelo lago de lava."""
    n=rng.randint(5,8)
    fase=u(-pi,pi)
    a=[];b=[];d=[]
    for i in range(n):
        t=fase+tau*i/n
        dx,dy=r*cos(t)*u(.78,1.19),.60*r*sin(t)*u(.8,1.18)
        a.append((x+dx,y+dy,z-r*.18))
        b.append((x+dx*.86,y+dy*.93,z+h*u(.35,.62)))
        d.append((x+dx*.51-.12*r,y+dy*.58,z+h*u(.72,.9)))
    for i in range(n):
        quad(a[i-1],a[i],b[i],b[i-1],tint(c,u(.56,.91)))
        quad(b[i-1],b[i],d[i],d[i-1],tint(c,u(.82,1.18)))
        tri(d[i-1],d[i],(x-r*.1,y,z+h),tint(c,1.18))
    if r>2.9:shadow(x,y,z+.13,1.32*r,.78*r,.43)


def brilho(x,y,z,r,c):
    quad((x-r,y,z),(x-.18*r,y-.19*r,z),(x+r,y+.06*r,z),(x+.13*r,y+.18*r,z),c)


def magma(borda):
    # Fundo contínuo e veios quentes entre as jangadas de crosta. A cor
    # muda em faixas largas de corrente e na vizinhança das paredes.
    y0=min(y for x,y in borda)-63
    z=LAVA
    quad((-40,-130,z-2),(955,-130,z-2),(955,550,z-2),(-40,550,z-2),0xffc54e)
    for x,y,placa in placas(24,10,y0,455):
        d=y-altura(x,borda)
        if d<-45:continue
        k=.54+.21*sin(x*.046+y*.071)+.16*cos(y*.104-x*.008)+.17*cos(.16*x-.097*y)+u(-.17,.17)
        k+=min(0,(d-25)/158)+.20*cos(.119*y+.032*x)+.13*sin(.139*y+.056*x)
        quente=mix(0xff4712,0xffe664,k+.04)
        meio=mix(0xe8340f,0xffb512,k)
        frio=mix(0x962029,0xff8914,k)
        h=u(.07,1.1)
        def cont(f,zz):
            return [(x+a*f,y+b*f,zz) for a,b in placa]
        a=cont(1,z)
        b=cont(u(.78,.96),z+.16)
        c=cont(u(.49,.73),z+.41)
        faixa(a,b,quente)
        faixa(b,c,meio)
        for i in range(len(c)):
            tri(c[i-1],c[i],(x,y,z+h),tint(frio,u(.95,1.18)))
        if k<.55 and rng.random()<.38:
            e=cont(u(.41,.83),z+1.28)
            f=cont(u(.19,.4),z+u(1.39,2.8))
            faixa(e,f,pick([0xc2251d,0x942031,0xc02c17]))
            for i in range(len(f)):
                tri(f[i-1],f[i],(x,y,z+2.98),pick([0x672135,0x89232c,0x892137]))
    for _ in range(7143):
        x,y=u(-3,899),u(y0,445)
        if y<altura(x,borda)-3:continue
        brilho(x,y,z+3.7,u(.65,5.92),pick([0xffb829,0xffd033,0xffee68,0xff7940]))


def caminho(borda,fundo):
    # Calçada de basalto antigo. No centro, cinza fina e pedra de cor mais
    # clara, com pequenas lascas na linha de erosão.
    ant=[]
    for y in range(-22,457,9):
        fila=[(x+u(-4,4),y+u(-2.91,2.91),-.24) for x in range(-24,937,15)]
        for a,b,c,d in zip(ant,ant[1:],fila[1:],fila):
            if (a[1]+d[1])*.5<altura(.5*(a[0]+b[0]),borda)-5:
                quad(a,b,c,d,0x60333b)
        ant=fila
    for x,y,placa in placas(43,27,0,430):
        d=altura(x,borda)-y
        if d<-4 or y<altura(x,fundo)-51:continue
        cor=mix(0x744043,0xb46f58,.69+.24*sin(.039*x+.038*y)+u(-.21,.19))
        cor=mix(0xac6044,cor,d/53)
        cor=mix(0x65353e,cor,(y-altura(x,fundo)+5)/45)
        def p(q,k,z):
            a,b=placa[q]
            xx=x+k*a
            return xx,min(y+k*b,altura(xx,borda)-5),z
        for i in range(len(placa)):
            a,b=p(i-1,1,-.13),p(i,1,-.13)
            c,e=p(i,.955,.19),p(i-1,.955,.19)
            quad(a,b,c,e,tint(cor,u(.68,1.22)))
            tri(c,e,(x,y,.23),tint(cor,u(.944,1.067)))
    for _ in range(3178):
        x,y=u(-2,W+2),u(-3,396)
        d=altura(x,borda)-y
        r=y-altura(x,fundo)
        if min(r,d)<-12:continue
        c=pick([0xffb060,0xdda272,0x864e46,0xa26154,0x704149])
        if rng.random()<.085 or (min(d,r)<24 and rng.random()<.3):
            w=u(.52,2.67)
            cinza(x,y,.18,w,tint(c,.8),w*u(.33,.98))
        else:brilho(x,y,.38,u(.84,4.57),tint(c,u(.76,.99)))

def rocha(x,y,z,r,h,c,lean=0,frente=False):
    # Prismas de basalto quebrados em lâminas irregulares. Reflexos do
    # magma na parte inferior e uma borda de cobre na fratura da pedra.
    n=rng.randint(6,9)
    fase=u(0,tau)
    def pontos():
        for j in range(n):
            a=fase+tau*j/n
            yield cos(a)*u(.86,1.14),sin(a)*u(.88,1.16),u(.72,1.13),u(-.07,.065)
    v=list(pontos())
    ant=[]
    for t,k,tom in [(-.17,1.08,.72),(.08,1,.78),(.34,.88,.92),
                    (.51,.92,.74),(.59,.83,.87),(.84,.82,.91),(.95,.62,1.04)]:
        linha=[]
        for dx,dy,_,dv in v:
            a=t+dv+.06*dx
            s=k*u(.92,1.07)
            linha.append((x+dx*r*s+a*lean,y+dy*r*s*.60,z+h*a))
        if ant:
            for j in range(n):
                a,b,p,q=ant[j-1],ant[j],linha[j],linha[j-1]
                luz=max(0,(v[j-1][1]+v[j][1])*.5)
                cor=tint(c,tom*v[j][2])
                cor=mix(cor,0xe55a29,luz*max(.04,.79-t))
                if frente:cor=mix(cor,0xff510d,max(0,.98-1.3*t))
                tri(a,b,p,cor)
                tri(p,q,a,tint(cor,u(.84,1.09)))
                def risco(t,f):
                    x,y,z=lerp(lerp(a,b,t),p,f)
                    return x,y+.32,z+.4
                if h>29:
                    f=u(.09,.5)
                    tri(risco(f,.21),risco(f+.27,.31),risco(f+.11,.37),tint(cor,u(.67,1.52)))
                    if rng.random()<.34:
                        tri(risco(.05,.04),risco(.16,.67),risco(.12,.23),tint(cor,.41))
        ant=linha
    for i in range(n):
        tri(ant[i-1],ant[i],(x+lean-r*.13,y,z+h),tint(c,u(.87,1.33)))
    if z>-.5:shadow(x,y,z+.31,r*1.34,.84*r,.57)


def barranco(perfil):
    # Borda do caminho e paredão que mergulha na lava, com nervuras
    # verticais e arestas incandescentes no contato com a corrente.
    ant=[]
    for x in range(-29,949,10):
        y=altura(x,perfil)+u(-3,3)
        d=u(-4,7)
        fila=[(x,y-43,.33),(x,y-12,.57),(x,y,1),(x,y+5+d,-12),
              (x,y+d+7,-36),(x,y+d+14,-72),(x,y+d+9,-91),
              (x,y+d+12,-105),(x,y+d+15,-119)]
        if ant:
            tons=[0x995445,0x783737,0x462134,0x341f2f,0x3e1d30,0x862330,0xc73618,0xff7110]
            for i,c in enumerate(tons):
                a,b,r,q=ant[i],fila[i],fila[i+1],ant[i+1]
                if i==0:
                    # A junta fica sob o calçamento da trilha.
                    a=(a[0],a[1],-.41)
                    b=(b[0],b[1],-.41)
                quad(a,b,r,q,tint(c,u(.82,1.11)))
        ant=fila
    for x in range(-20,943,12):
        y=altura(x,perfil)
        h=u(71,113)
        c=pick([0x642d33,0x402634,0x4d2938,0x542b2f,0x57273a])
        rocha(x,y+u(7,19),LAVA,u(11,24),h,c,u(-11,6),True)
        for _ in range(3):
            a=x+u(-6,6)
            b=y+u(-7,8)
            r=u(3,12)
            cinza(a,b,.1,r,c,u(.45,.97)*r)


def parede(perfil):
    # Fundo fechado contínuo, mesmo por trás das grandes rochas.
    ant=[]
    for x in range(-47,972,19):
        y=altura(x,perfil)
        linha=[(x,y,-6),(x+u(-9,9),y-21,95),(x+u(-19,19),y-31,232),
               (x+u(-19,19),y-38,400)]
        if ant:
            for i,c in enumerate([0x562438,0x381b2f,0x29182d]):
                quad(ant[i],linha[i],linha[i+1],ant[i+1],tint(c,u(.78,1.1)))
        ant=linha
    for x in range(-29,957,26):
        y=altura(x,perfil)
        c=pick([0x593747,0x563449,0x74393b,0x64303c,0x733c39])
        rocha(x,y-40,0,u(42,64),u(210,382),tint(c,.74),u(-34,15))
        rocha(x,y-15,0,u(23,43),u(32,152),c,u(-12,12))
        for i in range(5):
            q=x+u(-16,16)
            r=u(3,16)
            z=altura(q,perfil)+u(-3,8)
            cinza(q,z,.05,r,tint(c,u(.77,1.19)),u(.55,1.31)*r)


def fagulhas(x,y,z,r,n):
    for i in range(n):
        a=x+u(-r,r)
        b=y+u(-.51,.51)*r
        h=z+u(-.64,1.04)*r
        s=u(.47,1.41)
        c=pick([0xffc740,0xff5622,0xfff6a2,0xffa518])
        quad((a-s,b,h),(a,b,h-s*.92),(a+s,b,h),(a+.41*s,b,h+u(1.22,4)*s),c)


def jato(x,y,r):
    # Coluna de magma de TUNN08. A base nasce no lago e abre num leque de
    # fitas com a borda laranja, o centro amarelo e gotas separadas no ar.
    for i in range(3):
        ant=None
        for k in range(55):
            a=tau*k/54
            cos0=cos(a)
            sin0=sin(a)
            s=r*(.44+i*.33+.05*sin(6*a)+.028*cos(11*a))
            t=s+u(1.,6.1)
            pts=(x+s*cos0,y+.53*s*sin0,LAVA+4.1),(x+t*cos0,y+.53*t*sin0,LAVA+4.3)
            if ant and (i==0 or rng.random()<.79):
                quad(*ant,pts[1],pts[0],pick([0xfffca7,0xffb833,0xffd148]))
            ant=pts
    for i in range(28):
        a=2.4*i
        dx,dy=cos(a),sin(a)
        l=r*u(.17,1.13)
        h=r*u(.86,2.3)*(1.05-.42*(l/r))
        if i%8==0:h*=1.37
        largura=r*u(.23,.65)
        base=pick([0xff4212,0xf53c14,0xff6712,0xff8320])
        def p(t,k):
            v=l*(.14+t+.22*t*t)+sin(i*1.26+9*t)*r*.114*t
            w=largura*k*(1-t**1.88)
            return x+v*dx+w,y+.30*v*dy-.29*h*t+.26*abs(k),LAVA+.72*h*t+1
        for j in range(7):
            t=j/7
            v=(j+1)/7
            for q,b,c in [(-1,-.75,base),(-.75,-.41,0xffc826),
                          (-.41,.46,0xfffec4),(.46,.78,0xffdc3c),(.78,1,base)]:
                quad(p(t,q),p(t,b),p(v,b),p(v,q),c)
        a,b,c=p(1,0)
        if i%2==0:
            h0=u(6,23)
            r0=u(1.1,3.4)
            tri((a-r0,b,c+h0),(a+r0,b,c+h0),(a+.75*r0,b,c+h0+2.7*r0),0xffbd26)
    fagulhas(x,y,LAVA+1.11*r,r*1.42,98)


def salvar(nome):
    f,s=scene._faces,scene._shadows
    assert len(f)//40<=500000 and len(s)//24<=30000
    cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
    (PC/'recursos'/'mapas'/(nome+'.mesh')).write_bytes(cab+f+s)
    print(f'{nome} {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')


if __name__=='__main__':
    # A passagem 52 é a trilha ocidental. A faixa 51 atravessa a sala
    # entre x=415..586. Meramon repousa na grande laje em (627.94,120.25).
    fundo=[(-48,244),(104,230),(171,223),(253,222),(312,211),(335,170),
           (364,166),(391,128),(434,96),(477,73),(564,54),(655,50),
           (769,68),(856,62),(938,77)]
    borda=[(-30,404),(91,385),(184,370),(276,355),(364,329),(435,327),
           (489,318),(553,274),(601,255),(659,248),(701,220),(798,209),
           (846,238),(910,251)]
    magma(borda)
    caminho(borda,fundo)
    barranco(borda)
    parede(fundo)
    jato(788,270,44)
    for x in range(32,814,97):
        fagulhas(x,altura(x,borda)+29,-53,34,9)
    salvar('tunel8')
