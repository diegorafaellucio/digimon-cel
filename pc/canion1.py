"""GCAN01, da mata à passagem invisível. Gerar com python -B pc/canion1.py."""
from canion2 import (p,pedra,borda,chao,mesa,areia,entre,inicio,ferro,aco,
                     grass)
from canion2 import (flowers,mix,curva,rochas,shp,rng,u,pick,salvar)
from arvores import bush,_tuft
from scene import shadow,tri,quad,beam,ball,tint
from math import sin,cos,tau,pi,hypot


def vista(w,h,linha=98):
    # Panorama em camadas. Cada fratura da borda é um plano vertical,
    # as saliências e as mesas distantes têm topo próprio.
    for y in range(-12,h+11,4):
        c=mix(0x66bbe3,0xffedc8,(y+23)/(linha+19))
        if y>linha:c=mix(0xe5ab7b,0x637da1,(y-linha)/(h-linha))
        quad(*[p(x,y1,-900) for x,y1 in ((-9,y),(w+9,y),(w+9,y+4),(-9,y+4))],c)
    for i in range(13):
        x,y=u(-41,w+30),u(-8,linha*.83)
        r=u(7.8,17)
        for j in range(4):
            rx=u(1.1,2.8)*r
            cx=x+j*r
            cy=y-u(0,.74*r)
            for k in range(11):
                def nuvem(t):
                    return p(cx+rx*cos(t),cy+r*.41*sin(t),-840)
                tri(nuvem(k*tau/11),nuvem((k+1)*tau/11),p(cx,cy,-839.9),0xfff7e7)
    for j in range(4):
        fundo=-721+j*110
        x=-30.
        while x<w+84:
            largura=u(44,97)*(1+.24*j)
            y=linha+u(-23,19)+(.73+u(-.44,.98))*j*(h-linha)*.25
            if j==3:y+=u(64,151)
            passo=max(3,int(largura//11))
            tons=[0xc89d93,0xcb8566,0x905659,0x6f4051]
            cor=tint(tons[j],u(.89,1.15))
            for k in range(passo):
                t=k/passo
                s=(k+1)/passo
                x1=x+t*largura
                x2=x+s*largura
                l1=2+sin(t*pi)*8
                l2=2+sin(s*pi)*8
                z=fundo+u(1,4)
                v=(x1,y-l1,z)
                a,b,c,d=p(*v),p(x2,y-l2,z),p(x2+17,h+13,z),p(x1+16,h+16,z)
                quad(a,b,c,d,tint(cor,(1.16-.52*t)*u(.87,1.14)))
                quad(a,b,p(x2-7,y-l2-6,z+2),p(x1-7,y-l1-6,z+2),tint(cor,1.44))
                for h1 in (25,64,78,146):
                    y0=y+h1-l1*.6
                    quad(p(x1,y0,z+1),p(x2,y0,z+1),p(x2+2,y0+u(1,5),z+1),
                         p(x1+2,y0+u(2,6),z+1),tint(cor,.76))
            x+=largura-u(1,18)


def iuca(x,y,s):
    shadow(x,y,.36,s*24,s*11,.45)
    for j in range(17):
        a=j*2.394
        l=u(12,31)*s
        h=(5+j*1.37)*s
        b=u(2,4.07)*s
        c=pick((0x74a032,0x3b773e,0x539339,0x75a146,0x94b33b))
        def v(t,k):
            return (x+cos(a)*l*t+sin(a)*k*b,y+.6*(sin(a)*l*t-cos(a)*k*b),
                    .4+h*(t+.27*sin(t*pi))-abs(k)*1.42*s)
        for k in (-1,1):
            quad(v(0,0),v(.52,0),v(.53,k),v(.08,.54*k),tint(c,.86 if k>0 else 1.13))
            tri(v(.53,0),v(.53,k),v(1,0),tint(c,1.31 if k>0 else 1.06))


def relva(contorno):
    forma=shp.Polygon(contorno).buffer(0)
    shp.prepare(forma)
    def faixa(x,y):
        d=y-454+103*sin(.012*x+.53)+24*sin(.048*x)+.88*max(0,x-335)
        return min(1,max(0,.5+d/64+.14*sin(x*.08+y*.18)))
    anterior=[]
    for y in range(-18,808,6):
        linha=[(x+u(-3.4,3.4),y+u(-2.3,2.3),1.12) for x in range(-29,676,9)]
        for a,b,c,d in zip(anterior,anterior[1:],linha[1:],linha):
            x0,y0=(a[0]+c[0])*.5,(a[1]+c[1])*.5
            if not shp.contains_xy(forma,x0,y0):continue
            q=faixa(x0,y0)
            k=.5+.24*sin(.053*x0+y0*.013)+.17*cos(.082*y0)
            if q<=.04:continue
            base=tint(mix(0xebb76c,mix(0x699945,0xb4c54f,k),q),u(.94,1.03))
            tri(a,b,c,base)
            tri(a,c,d,tint(base,u(.93,1.07)))
        anterior=linha
    for _ in range(15400):
        x,y=u(9,611),u(218,793)
        if not shp.contains_xy(forma,x,y) or rng.random()>faixa(x,y):continue
        grass(x,y,u(.63,1.17) if y<681 else u(.51,.79),u(.84,1.26),1.27)
        if rng.random()<.042:flowers(x,y,u(.65,1.13)*(.62 if y>689 else 1),pick([0xfff4c5,0xffad36,0xffcf46]),1.27)
    for _ in range(1440):
        x,y=u(12,535),u(15,507)
        if not shp.contains_xy(forma,x,y) or faixa(x,y)>.18:continue
        r=u(.61,2.61)
        tri((x-r,y,.83),(x+r,y,.84),(x+r*.34,y+.91,.83),pick((0xb3703b,0xf8cf86,0xd79446)))


def canion1():
    inicio(1)
    vista(640,768,34)
    # O vazio entre as duas margens é intencional. 51, 52 e 53 são as
    # zonas de advertência e a área 111 fica no vazio em (446,65).
    perfil=[(-24,71),(64,80),(168,68),(222,60),(248,71),(249,87),
            (297,102),(327,127),(305,145),(369,163),(388,149),(438,166),
            (469,225),(538,262),(537,296),(570,348),(533,412),(588,515),
            (551,699),(590,799),(-31,799)]
    borda([*perfil,perfil[0]],542,0xaf623c,False,9)
    chao(perfil,0xecba78,24)
    relva(perfil)
    mesa([(527,249),(565,186),(655,151),(686,343),(537,284)],0x9c6b42,17)
    borda([(518,204),(569,213),(625,199),(675,158)],266,0x97583e,False,12)
    borda([(518,204),(569,213),(625,199),(675,158)],291,0x7f4740,True,8)
    for j in range(2):
        for y in range(343,799,37):
            x=4+.149*(y-202)+u(-19,1)-j*43
            r=u(31,48)
            if y>410 and y<565:x+=23
            pedra(x,y,0,r,r*.78,u(33,96),pick(rochas))
            bush(x+14,y+.28*r,u(.93,1.61),u(.68,.98),u(21,44))
        for y in range(219,806,29):
            x=629-9*cos(.012*y-3.85)+j*43
            if y>655:x+=42
            pedra(x,y,0,u(30,61),u(23,38),u(31,83),pick(rochas))
            bush(x-22,y+12,u(1.38,2.13),u(.77,1.12),u(19,48))
    for i in range(55):
        x,y=pick([(36,358),(112,526),(128,701),(606,401),(598,609),(604,317),(83,691)])
        iuca(x+u(-32,33),y+u(-51,53),u(.4,1.17))
    for x,y,s in [(96,218,.42),(114,206,.28),(236,289,.27),(429,399,.31),
                  (290,486,.4),(178,540,.72),(368,606,.36),(497,391,.51)]:
        iuca(x,y,s)
    for x,y in [(35,608),(76,597),(145,580),(604,472),(621,316),(617,429),(593,548)]:
        for j in range(7):
            a=u(0,tau)
            b=u(20,44)
            z=u(23,46)
            w=u(6,13)
            def folha(t,s):
                return (x+b*t*cos(a)+s*w*sin(a),y+.6*(b*t*sin(a)-s*w*cos(a)),
                        36+z*(t+.3*sin(t*pi))-abs(s)*2.94)
            for l in (-1,1):
                quad(folha(0,0),folha(.53,0),folha(.53,l),folha(.16,l*.45),pick([0x358550,0x3f783d]))
                tri(folha(.53,0),folha(.53,l),folha(1,0),pick([0x83b733,0x4da535]))
        bush(x,y,1.4,.96,13)
    for x in range(-24,158,14):
        bush(x,67+u(-11,0),u(.69,1.11))
    # Tronco seco sobre as moitas no extremo do planalto.
    for a,b,r in [((12,65,0),(17,63,40),4.13),((17,63,40),(5,62,68),3.06),
                  ((5,62,68),(24,63,98),2.52),((17,63,40),(43,62,46),2.21),
                  ((43,62,46),(61,62,57),1.35),((4,63,67),(-10,63,83),2.52)]:
        beam(a,b,r,0x4e3530,7,r*.46)
    salvar('canion1',640,768)


if __name__=='__main__':
    canion1()

