"""Elementos compartilhados da costa congelada. Unidades das plantas FRZL."""
from baleia16 import *
from baleia17 import elipse
from savana0 import cano, boca
from panorama0 import interp
from gramado import grass

marinho=0x233957
glaciar=0x90cded
frio=0x4d8ebd
cristal=0x72e1ee
neve=0xecf9ff
po=0xfffeef
ceu=0x4378ac
sombra=0x517eae
vinho=0xad3942
carmim=0xe45544
amora=0x794364
tabaco=0x723827
rng=Random(153523)
u,pick=rng.uniform,rng.choice


def lastro(n,w,h):
    # Um leito contínuo de gelo sob as placas soltas. Reaproveita a
    # homografia da grade de navegação para nunca estender o piso até o mar.
    arq=(PC/'recursos'/'ilha'/'rotas.bin').read_bytes()
    p=arq.index(f'FRZL{n:02}'.encode())+12
    a,b,c,d,e,f,g,k,s=struct.unpack_from('<9f',arq,p+36)
    cel=arq[p+160:p+10160]
    def vertice(i,j):
        u,v=i*g-a,i*k-b
        l,r=j*g-d,j*k-e
        m,n=c-i*s,f-j*s
        q=u*r-v*l
        return (m*r-v*n)/q,(u*n-m*l)/q
    cor=0x71b3c9
    for j in range(100):
        for i in range(100):
            if cel[i+100*j]==128:continue
            pontos=[vertice(i+x,j+y) for x,y in ((0,0),(1,0),(1,1),(0,1))]
            def ponto(a,t,z):
                x,y=meio(pontos[a],pontos[(a+1)%4],t)
                return x,y+.8*z,z
            c0=tint(cor,1+.08*sin(i*.48+j*1.11))
            quad(*(ponto(a,0,-2.8) for a in range(4)),c0)
            if (i+2*j)%3==1:
                tri(ponto(0,.17,-2.77),ponto(3,.9,-2.77),ponto(1,.55,-2.77),0x83c1d5)
            for face,di,dj in ((0,0,-1),(1,1,0),(2,0,1),(3,-1,0)):
                if 0<=i+di<100 and 0<=j+dj<100 and cel[i+di+100*(j+dj)]!=128:continue
                x,y=ponto(face,0,-2.8)[:2]
                xx,yy=ponto(face,1,-2.8)[:2]
                quad((x,y,-2.8),(xx,yy,-2.8),(xx,yy,-12),(x,y,-12),0x3985a7)
                if n not in (13,14):continue
                # Lascas abaixo dos blocos maiores. As quinas alternadas
                # quebram a silhueta regular das células de colisão.
                ang=sin(i*51+j*8+face*79)
                mx,my=meio((x,y),(xx,yy),.53+.15*ang)
                r=min(hypot(xx-x,yy-y)*.75,11.2)
                sil=[(mx+r*cos(tau*l/6+ang),my+r*.67*sin(tau*l/6+ang))
                     for l in range(6)]
                topo=[(a0,b0,-2.17) for a0,b0 in sil]
                for k0 in range(6):
                    tri(topo[k0-1],topo[k0],(mx,my,-1.72),tint(0x91ccdf,1+.08*sin(k0+ang)))
                    quad(topo[k0-1],topo[k0],(*sil[k0],-9),(*sil[k0-1],-9),0x468cab)


def estrela(x,y,z,r,c=po):
    for a in (0,pi/2):
        def p(b,d):return (x+cos(a)*b*r-sin(a)*d*r,y+sin(a)*b*r+cos(a)*d*r,z)
        quad(p(1,0),p(0,.18),p(-1,0),p(0,-.18),c)


def calota(w,h,dentro=lambda x,y:True,terra=lambda x,y:0.):
    """Hummocks rasos, linhas de neve soprada e filamentos de geada."""
    def tom(x,y):
        k=.53+.15*sin(.039*x+.017*y)+.16*sin(.048*y-.02*x)+.09*cos(.061*x+.087*y)
        a=mix(0x83bddd,0xe8f8ff,k)
        t=max(0,min(1,terra(x,y)))
        return mix(a,mix(0x8b624a,0xe0bb84,k),t)
    ant=[]
    for y in range(-14,h+22,5):
        linha=[(x+u(-3,3),y+u(-1.5,1.5),u(-.12,.01)) for x in range(-18,w+20,8)]
        for a,b,c,d in zip(ant,ant[1:],linha[1:],linha):
            xx,yy,_=meio(a,c)
            if dentro(xx,yy):
                v=tom(xx,yy)
                tri(a,b,c,tint(v,u(.97,1.02)))
                tri(c,d,a,tint(v,u(.97,1.02)))
        ant=linha
    for j in range(w*h//48):
        x,y=u(0,w),u(0,h)
        if not dentro(x,y):continue
        r=u(.68,6.38)
        z=.12
        c=tint(tom(x,y),u(.86,1.15))
        quad((x-r,y,z),(x-r*.6,y-.22*r,z),(x+r,y+.18*r,z),(x+.07*r,y+.21*r,z),c)
        if j%6==0:
            a=u(-1.2,.4)
            l=u(1.8,15)
            t=u(.2,.7)
            tri((x,y,z),(x+l,y+a*l,z),(x+l*.6,y+a*l*.6+t,z),pick([gelo,0xbbdded,0xeaffff]))
        if j%49==0:estrela(x,y,.31,u(1.21,2.49))
        if j%35==0:trinca(x,y,.18,u(9,29),u(-pi,pi),0x75aac3)
    for j in range(w*h//980):
        x,y=u(0,w),u(0,h)
        if dentro(x,y):
            v=tom(x,y)
            shadow(x+1,y,.14,4,1.8,.21)
            ball(x,y,.25,u(1.8,3.1),1.33,u(.52,1.52),tint(v,1.11),6,3)


def pack(w,h,q=590):
    agua(w+18,h+18,-14,True)
    for _ in range(q):
        x,y=u(-3,w+5),u(-17,h)
        r=u(1.14,9.21)
        forma=[(x+r*cos(tau*i/6)*u(.73,1.24),y+.69*r*sin(tau*i/6)) for i in range(6)]
        banco(forma,-12.62,True)
        if r>7:ondulacao(x,y,-13,r*1.25,r*.81)
    for _ in range(q):
        x,y=u(0,w),u(-13,h)
        estrela(x,y,-11,u(.81,2.62),pick([glaciar,cristal,gelo]))


def ceu_polar(w,h):
    # Luz suave entre dois bancos de nuvens e uma aurora sobre o horizonte.
    for y in range(-8,h+16,3):
        k=min(1,max(0,y/h))
        c=mix(0x344577,0x81d3e1,min(1,k*1.53))
        c=mix(c,0xffcd9d,max(0,(k-.48)*1.9))
        quad((-9,y-480,-600),(w+8,y-480,-600),(w+8,y-477,-600),(-9,y-477,-600),c)
    for i in range(5):
        ant=[]
        for x in range(-9,w+20,9):
            y=h*(.22+.12*sin(.008*x)+.063*cos(.017*x)+.013*i)
            k=.45+.24*sin(.017*x)+.28*cos(.061*x)
            a=(x,y-472,-590)
            b=(x,y-472-(.05+k*.16)*h,-590)
            if ant:
                col=mix(0x568bb3,0x68f7d0,max(0,k)*(.26+.12*i))
                tri(*ant,a,col)
                tri(ant[1],b,a,tint(col,.86))
            ant=[a,b]
    for j in range(29):
        x,y=u(-7,w),u(1,h*.83)
        s=u(.29,1.38)
        for _ in range(7):
            k=u(9,68)*s
            c=pick([0xa5c7e3,0x89b5cf,0xd8e1ee]) if y<h*.5 else pick([0xe5d1df,0xffebd5,0xc5d8ed])
            ball(x+u(-45,45)*s,y+u(-4,4)*s-456,-570,k,k*u(.051,.181),.38,c,11,3)
    for i in range(122):estrela(u(0,w),u(0,h*.67)-432,-540,u(.31,1.64))


def farilhao(x,y,rx,ry,h,t=.56,cor=0x84645b,dx=0,z=0):
    """Gnaisse facetado sob capa de neve com uma borda de gelo azul."""
    n=rng.randint(11,16)
    pts=[]
    for j in range(n):
        a=tau*(j+u(-.19,.21))/n
        k=u(.88,1.08)
        pts.append((rx*k*cos(a),ry*k*sin(a),u(-.072,.061)))
    ant=[]
    for b,r,c in [(-.07,1,tint(cor,.53)),(.17,1,tint(cor,.74)),(.58*t,.94,cor),
                  (.84*t,.91,tint(cor,.89)),(.91*t,.93,cor),(t,.87,tint(cor,1.03)),
                  (t+.027,.89,0x5284b3),(t+.066,.88,0x9acbe6),
                  (t+(1-t)*.54,.749,0xc7e8fa),(.94,.49,0xe1f3f8),(.99,.3,neve)]:
        linha=[(x+a*r+b*dx,y+d*r,z+h*(b+k*(1-.46*b))) for a,d,k in pts]
        if ant:
            for i in range(n):
                v=tint(c,u(.91,1.07))
                tri(ant[i-1],ant[i],linha[i],v)
                tri(ant[i-1],linha[i],linha[i-1],tint(v,u(.93,1.06)))
        ant=linha
    for i in range(n):tri(ant[i-1],ant[i],(x+dx,y,z+h*1.03),po)
    shadow(x+4,y,z+.17,rx*1.12,ry*1.09,.45)


def cristalizar(x,y,z,r,h,dx,dy=0):
    n=6
    fase=u(0,pi)
    def p(i,k,a):
        t=fase+tau*i/n
        return x+k*dx+r*a*cos(t),y+k*dy+r*.61*a*sin(t),z+k*h
    for i,c in enumerate((0x6ddceb,0xcaf4fb,0x81eeff,0x4499d6,0x556cb6,0x5083bc)):
        quad(p(i,0,1.22),p(i+1,0,1.22),p(i+1,.93,.94),p(i,.93,.94),c)
        tri(p(i,.93,.94),p(i+1,.93,.94),p(0,1.09,0),tint(c,1.29))
        def q(k,f):
            a=1.22-.28*k/.93
            return meio(p(i,k,a*1.02),p(i+1,k,a*1.02),f)
        tri(q(.14,.04),q(.69,.23),q(.94,.01),tint(c,1.33))
        tri(q(.35,.2),q(.41,.96),q(.29,.82),tint(c,1.16))
    estrela(x+dx,y+dy,z+h*1.09,r*.51)


def agulhas(x,y,r,h,n=7):
    for j in range(n):
        a=j*2.4
        cristalizar(x+cos(a)*r,y+.63*r*sin(a),-.52,r*u(.18,.45),h*u(.36,.94),cos(a)*r*u(.64,2.38))
    cristalizar(x,y,0,r*.49,h,r*.49)
    shadow(x,y,.16,r*1.86,r,.44)
    for i in range(9):
        a=i*2.4
        ball(x+cos(a)*r,y+sin(a)*r*.6,1,r*.47,r*.31,r*.45,neve,8,4)


def jarro(x,y,r,c=tabaco):
    shadow(x+3,y,.18,r*1.43,r*.69,.52)
    ant=None
    for b,s,t in [(0,.51,c),(.31,.95,c),(.59,1,c),(.99,.86,c),(1.36,.53,tint(c,1.14)),
                  (1.52,.49,c),(1.61,.62,ouro)]:
        if ant:
            d,a=ant
            cylinder(x,y,d*r,r*a,r*(b-d),t,21,r*s)
        ant=(b,s)
    cylinder(x,y,1.62*r,.51*r,.038*r,tinta,22)
    for z,d,t in [(.53,1,cobre),(.72,.97,ouro),(1.56,.6,mel)]:
        ring(x,y,r*z,r*d,.054*r,t,25)
    for j in range(7):
        a=pi*(.14+.105*j)
        tri((x+cos(a)*r,y+.615*r*sin(a),.61*r),
            (x+cos(a+.17)*r,y+.615*r*sin(a+.17),.61*r),
            (x+cos(a+.09)*r,y+.615*r*sin(a+.09),.71*r),menta)


def comprimir_ceu():
    # Reduz a profundidade das faixas distantes depois de concluir a paisagem
    # do horizonte. Assim a projeção solar acompanha a fileira de nuvens.
    for pos in range(0,len(scene._faces),40):
        for off in (4,16,28):
            y,z=struct.unpack_from('<ff',scene._faces,pos+off)
            h=-26+z*.005
            struct.pack_into('<ff',scene._faces,pos+off,y+.8*(h-z),h)

