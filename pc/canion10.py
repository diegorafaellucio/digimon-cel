"""Ninho de Birdramon, GCAN10, área 129. Gerar com python -B pc/canion10.py."""
from math import sin,cos,pi,tau
from canion1 import vista
from canion2 import (p,mesa,borda,chao,rochas,inicio,elevador,u,pick,
                     ferro,aco,estanho,bronze,ouro,aceso,mel,menta,
                     porca,escuro,pedra,salvar)
from fabrica3 import curva,flange
import struct
from loja2 import scene
from scene import box,quad,tri,cylinder,beam,ring,ball,tint,shadow

tabua=0xb56f39
nogueira=0x69321d
telha=0xc44623
palha=0xf3bc4d
marfim=0xffedc3


def relogio():
    # Chalé em balanço. Os caibros ficam acima dos trilhos da porta 51,
    # mas para trás do ninho, preservando o encontro de Birdramon.
    def v(x,y,z):
        return 244+x+.36*y,186+.27*x-.35*y,z
    a=[(-48,5),(48,5),(48,142),(0,177),(-48,142)]
    for j in range(len(a)):
        x,z=a[j-1]
        dx,h=a[j]
        quad(v(x,0,z),v(dx,0,h),v(dx,55,h),v(x,55,z),nogueira)
        tri(v(0,0,96),v(x,0,z),v(dx,0,h),tabua)
    for x in range(-42,45,11):
        beam(v(x,-1.8,6),v(x,-1.8,138),.71,0x8f5427,6)
    for lado in (-1,1):
        for i in range(6):
            x1=lado*(i*9.7)
            x2=x1+lado*11.5
            z=180-i*7.6
            for j in range(5):
                y=j*14.4-11
                quad(v(x1,y,z),v(x2,y,z-7.3),v(x2,y+14.4,z-7.3),
                     v(x1,y+14.4,z),tint(telha,u(.96,1.24)))
                beam(v(x1,y,z+.7),v(x2,y,z-6.6),1.02,0xe86b27,7)
        beam(v(0,-11,180),v(lado*58,-11,135),2.81,0xeb7534,7)
        for i in range(4):
            y=2+15*i
            beam(v(52*lado,y,17),v(56*lado,y,-22),4.82,nogueira,6)
        for z in (12,126):
            beam(v(lado*44,-1,z),v(lado*44,52,z),3,bronze,6)
    beam(v(0,-14,181),v(0,67,181),3.37,0xf2923e,8)
    # Campainha do cuco e moldura circular de cobre escovado.
    for r,c,t in [(14,ferro,-2),(11,escuro,-4)]:
        beam(v(0,t,144),v(0,t-1,144),r,c,16)
    beam(v(-16,-6,132),v(16,-6,132),2.28,tabua,6)
    def q(t,r,y):
        return v(r*sin(t),y,69+r*cos(t))
    for i in range(48):
        t=i*tau/48
        k=(i+1)*tau/48
        quad(q(t,43,-4),q(t,38,-9),q(k,38,-9),q(k,43,-4),bronze)
        tri(v(0,-9,69),q(t,38,-9),q(k,38,-9),0x803425)
        beam(q(t,38,-9),q(k,38,-9),1.32,ouro,7)
        if i%4==0:
            beam(q(t,30 if i%12==0 else 32,-10),q(t,35,-10),1.33,marfim,5)
    for t,r in ((0,32),(2.34,23)):
        beam(v(0,-11,69),q(t,r,-11),1.74,marfim,6)
    ball(*v(0,-14,69),3.6,2,3.6,ouro,9,4)
    # Travessas e escada curta de acesso ao relógio.
    for x in (-41,-24,-7,10,27,44):
        beam(v(x,-8,5),v(x,-46,3),3.32,nogueira,6)
    for j in range(3):
        y=-8-j*13
        beam(v(-48,y,6),v(48,y,6),2.73,tabua,7)


def ninho():
    # Talos flexionados em arcos, ramos partidos e base de metal vazada.
    # A região de gatilho 51 fica na parte rasa do lado direito.
    x,y=150,278
    for j in range(33):
        a=j*tau/33
        b=(j+1)*tau/33
        def q(t,k,z):
            return x+k*97*cos(t),y+k*56*sin(t),z
        quad(q(a,.6,-1),q(b,.6,-1),q(b,1.04,-1),q(a,1.04,-1),0x613923)
        beam(q(a,.6,.22),q(a,1.19,.22),1.44,ferro,6)
    for j in range(342):
        a=u(0,tau)
        r=u(.5,1.07)
        amp=u(.27,.85)
        cor=pick((0x834222,0xb96922,0xb5843a,0xdd9d4a,0x9a6132,0xefa942))
        h=u(.43,3.11)
        if cos(a)<-.42:h+=u(0,5)
        def b(t):
            rr=r*(1+.06*sin(t*9))
            return x+rr*99*cos(a+t),y+rr*53*sin(a+t),h+.72*sin(31*t)
        v=[b(amp*(k*.25-.5)) for k in range(5)]
        for i in range(4):
            beam(v[i],v[i+1],u(.54,1.68),tint(cor,u(.88,1.07)),5)
        if j%3==0:
            x0,y0,z0=v[1]
            beam(v[1],(x0+u(-11,11),y0+u(-8,8),z0+1.28),.87,nogueira,6)
    cylinder(x,y,.85,42,.61,0x81502e,18)
    for j in range(8):
        a=j*tau/8+.26
        beam((x+39*cos(a),y+20*sin(a),1.85),
             (x+12*cos(a),y+9*sin(a),2.04),1.39,tabua)
    # Cápsulas nos flancos do ninho.
    for x,y in [(39,291),(70,222),(359,239)]:
        cylinder(x,y,.31,12,31,estanho,14,17)
        cylinder(x,y,31,16,4,ferro,14)
        ring(x,y,35,14.72,2.16,marfim,16)
        cylinder(x,y,35,10,4,bronze,12)
        cylinder(x,y,39,8.2,.73,escuro,12)
        shadow(x,y,.41,21,13,.66)
    # Tábuas da travessia de volta ao elevador.
    for j in range(8):
        x=253+11*j
        y=292+sin(j)*4
        box(x,y,.56,11.24,51,1.6,tint(tabua,u(.69,1.13)),u(-.19,.19))
        for dy in (-18,19):cylinder(x,y+dy,1.2,1.36,1.25,ferro,7)
    box(294,296,2.04,85,7,1.07,nogueira,.63)
    box(308,279,2.22,83,5,1.04,tabua,.19)


def canion10():
    inicio(10)
    vista(640,768,167)
    # Tesouras visíveis na lateral da rocha, sob as duas plataformas.
    perfil=[(19,276),(60,211),(130,203),(190,200),(227,218),(290,250),
            (318,243),(390,263),(436,246),(536,237),(565,264),(603,289),
            (623,327),(589,373),(509,392),(561,422),(534,474),(454,519),
            (347,532),(300,524),(246,431),(292,393),(311,357),(279,335),
            (221,352),(105,351),(39,313)]
    borda([*perfil,perfil[0]],595,0x995437,False,9)
    chao(perfil,0xe6a35e,21)
    borda([(178,144),(235,157),(266,158),(322,179),(368,216),(417,237),
           (523,219),(554,236),(602,110)],402,0x914536,True,10)
    # A faixa inferior é outra meseta, 62 unidades abaixo do piso do ninho.
    inicio_laje=len(scene._faces)
    mesa([(424,422),(567,415),(601,516),(594,612),(420,679),(360,570)],0xba7245,20)
    for i in range(inicio_laje,len(scene._faces),40):
        for q in (i,i+12,i+24):
            x,y,z=struct.unpack_from("<fff",scene._faces,q)
            struct.pack_into("<fff",scene._faces,q,x,y-49.6,z-62)
    base=[(178,203),(179,144),(280,145),(371,208),(537,201),(552,256),(406,271),(321,259),(256,233)]
    chao(base,0xb97c4a,23)
    # Elétrica no lado da parede e botoeira na posição da célula 81.
    elevador(474,249,1.24,-.21)
    curva([(421,207,51),(417,207,136),(410,213,192),(416,211,357)],5.1,ferro)
    curva([(524,201,0),(537,193,56),(557,194,76),(558,194,192)],4.67,aco)
    flange((558,194,132),(558,194,158),4.68)
    for h in (5,45,118,180):
        beam((405,214,h),(438,213,h),2,ferro,5)
    # O cabo continua para o fundo do cânion.
    box(*p(158,423,-88),37,16,62,ferro)
    for j in range(4):
        beam(p(144,403+6*j,-75),p(174,403+6*j,-75),2,escuro)
    curva([p(158,431,-76),p(158,460,-86),p(145,479,-115),
           p(172,644,-187),p(206,812,-234)],3.33,ferro)
    relogio()
    ninho()
    salvar("canion10",640,768)


if __name__=='__main__':
    canion10()

