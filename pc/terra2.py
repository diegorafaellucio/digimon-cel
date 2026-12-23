"""DGHA02, cemitério e escadaria da mansão de Overdell.

Gerar com python -B pc/terra2.py. A passagem 51 fica no pé dos degraus.
A cerca de primeiro plano se abre sobre toda a faixa da passagem 111.
"""
import struct
from math import sin,cos,pi,tau,hypot
from random import Random
from loja2 import scene,salvar,mix,tubo,porca,escuro,ferro,aco,estanho,ouro,bronze,mel,aceso
from scene import tri,quad,ball,box,beam,cylinder,ring,shadow,tint
from terra1 import poste,gradil,tapete,retorcida,campa
from canion2 import chao
from savana5 import pedra
from gramado import grass,flowers

rng=Random(35541)
u,pick=rng.uniform,rng.choice
ardosia=0x43455c
cinza=0x69747e
roxo=0x3e3043
zinco=0x817061


def vitral(x,y,h,r,porta=False):
    # Vãos apontados, aduelas, três fileiras de vidro e grade ornamental.
    z=18 if porta else 21
    box(x,y,z+h*.5,r*2,2,h,escuro)
    for j in range(6):
        c=mix(0xff9c41,0xffeb84,j*.19) if porta else mix(0xda6d3f,0xffe977,j*.16)
        box(x,y+1,z+h*(j+.5)/6,1.86*r,1.3,h/6+.01,c)
    v=(x,y+2,z+h+r*1.9)
    tri((x-r,y+2,z+h),(x+r,y+2,z+h),v,0xffe687)
    for d in (-1,1):
        box(x+d*r,y+2,z+h/2,3,4,h,aco)
        beam((x+d*r,y+2,z+h),v,2.4,aco,7)
        beam((x+d*(r+3),y+2,z+h),(x,y+2,z+h+r*1.9+6),2.2,cinza,7)
        if porta:
            box(x+d*r*.87,y+2,z+h*.5,5,3,h,0x6b392f)
            for j in range(3):
                box(x+d*r*.87,y+4,z+h*(j+.5)/3,6,1,2.2,bronze)
                porca(x+d*r*.87,y+4.5,z+h*(j+.5)/3,.8,mel)
    if not porta:
        for j in (-1,0,1):box(x+j*r*.48,y+2.1,z+h*.5,1.13,1,h,ferro)
        for j in range(6):box(x,y+2.1,z+h*j/6,r*2,1.2,1.3,ferro)
        for j in range(3):
            for d in (-1,1):
                beam((x,y+3,z+h*(j+1)/3),(x+d*r*.92,y+3,z+h*(j+.5)/3),.7,bronze)
                beam((x,y+3,z+h*j/3),(x+d*r*.92,y+3,z+h*(j+.5)/3),.7,bronze)
    box(x,y+2,z-2,r*2+11,8,3.5,cinza)


def mansao():
    box(320,24,72,381,72,150,0x23333d)
    for j in range(12):
        for k in range(15):
            x=119+k*28+14*(j%2)
            box(x,58+u(0,1),6+j*12,27.5,6,11.4,tint(0x455966,u(.75,1.16)))
    for d in (-1,1):
        for a in (62,122):
            vitral(320+d*a,63,51,13)
        for a in (40,93,153):
            x=320+d*a
            box(x,61,56,11,17,113,ardosia)
            for z,r in ((4,20),(9,18),(17,15),(63,14),(69,16)):
                box(x,62,z,r,r*.85,5,cinza)
            if a==40:poste(x,73,.61)
        # Torres de alvenaria com frestas e cornijas.
        x=320+184*d
        cylinder(x,51,-1,34,148,ardosia,12)
        for z in range(4,110,11):
            ring(x,51,z,34,1,tint(cinza,.76),12)
        for z,r in [(0,39),(6,37),(14,36),(76,38),(81,38)]:
            cylinder(x,51,z,r,5,cinza,12)
        vitral(x,71.5,17,6)
    vitral(320,63,48,21,True)
    for j in range(6):
        y=91-5*j
        z=3.2*(j+1)
        box(320,y-2,z/2,84,5.2,z,tint(ardosia,1+.025*j))
        box(320,y-2,z,86,5.5,1.07,cinza)
        box(320,y+.13,z-.33,38,.88,.77,ouro)
        box(320,y-2,z+.63,38,5.48,.3,0x8b444a)
    for x in (276,364):
        box(x,78,5,6,29,10,ardosia)
        beam((x,91,8),(x,64,24),4,cinza)
        cylinder(x,91,4,5,11,aco,6)
        ball(x,91,16,4,2.4,4,ouro)
    for x,y in [(113,97),(430,55),(360,67)]:
        shadow(x,y,.77,44,15,.43)


def tomadas():
    # Tomadas de latão e extensão perdida. As duas metades apontam
    # para lados opostos, como no fundo do disco.
    for x,y in [(166,330),(479,407)]:
        shadow(x,y,.62,42,25,.58)
        for z,r,h,c in [(0,31,5,ferro),(5,28,4,zinco),(9,25,13,ferro),
                        (21,26,3,bronze),(24,23,3,ouro),(27,20,2,mel)]:
            cylinder(x,y,z,r,h,c,24)
        for f in (-1,1):
            box(x,y+f*6,29.18,11,2.7,.5,escuro,.24)
        for j in range(10):
            a=tau*j/10
            cylinder(x+28*cos(a),y+16.8*sin(a),4.9,1.15,1,estanho,6)
    cabo=[(232,343,10),(252,342,10),(272,347,7),(295,355,8),(328,347,9),
          (333,336,7),(320,326,7),(291,329,7),(284,343,9),(302,359,21),
          (330,362,14),(350,373,7),(379,384,12)]
    tubo(cabo,6.3,0x36283b)
    for x,y,z in cabo:shadow(x,y,.83,16,9,.6)
    for x,y,s in [(244,342,-1),(368,382,1)]:
        for a,b,r,t,c in [(0,10,8,9,ferro),(10,24,12,18,0x514359),
                          (24,30,19,19,ferro),(30,32,16,16,zinco)]:
            beam((x+s*a,y,14),(x+s*b,y,14),r,c,12,t)
        for j in range(3):
            beam((x+s*(3*j),y,14),(x+s*(3*j+1),y,14),10,zinco,12)
        for d in (-1,1):
            box(x+s*43,y+d*5,14,22,3.5,6,ouro)
            cylinder(x+s*50,y+d*5,17,1.5,.18,ferro)
    for a in [(301,340,.51),(319,376,.53),(254,355,.28)]:retorcida(*a)


def patio():
    def tom(x,y):
        k=.5+.18*sin(x*.046+y*.027)+.17*cos(y*.077-x*.039)+u(-.07,.07)
        return mix(0x233b46,mix(0x33574a,0x82954b,k),.3+.63*y/780)
    tapete(tom,-1.6)
    borda=[(-9,15),(653,15),(654,149),(462,168),(381,176),(423,298),(434,468),
           (425,689),(427,781),(71,781),(136,600),(190,420),(228,301),(266,179),
           (141,158),(9,205),(-9,215)]
    ini=len(scene._faces)
    chao(borda,0x63606a,18.5)
    # Iluminação dourada refletida na pedra em frente às janelas.
    for j in range(ini,len(scene._faces),40):
        a=struct.unpack_from("<9fI",scene._faces,j)
        x=sum(a[k] for k in (0,3,6))/3
        y=sum(a[k] for k in (1,4,7))/3
        k=max(0,1-abs(y-78)/105)*max(0,1-min(abs(x-h) for h in (136,198,258,320,382,442,504))/33)
        c=mix(a[-1],tint(0xffcb6a,((a[-1]>>16)&255)/114),.86*k)
        struct.pack_into("<I",scene._faces,j+36,c)
    for x,y in zip([u(-9,650) for _ in range(2900)],[u(158,770) for _ in range(2900)]):
        if not (x<235-(y-235)*.3 or x>449):continue
        if 219<x<355 and y>632:continue
        grass(x,y,u(.76,1.91),u(.34,.68),-1.45)
        if u(0,1)<.03:flowers(x,y,u(.71,1.46),pick([0xa9c9cb,0xca86ad,0xc3b5d4]),-1.5)
    for x,y,s,cruz in [(24,256,1.3,False),(14,346,1.2,True),(128,191,1,False),
                       (168,256,.83,False),(219,211,.86,True),(423,211,1.07,True),
                       (519,293,1.27,False),(469,366,.62,True),(622,593,1.8,True),
                       (59,515,1.12,True),(167,681,1.42,False),(551,760,1.28,True)]:
        campa(x,y,s,cruz)
        for j in range(3):
            r=u(2,7)*s
            pedra(x+u(-12,12)*s,y+u(2,7)*s,-.93,r,r*.63,r*.74,ardosia)
    for x,y,s in [(13,251,1.05),(635,253,.99),(45,563,1.03),(602,747,.96)]:poste(x,y,s)
    for x,y,s in [(9,541,.95),(21,656,1.23),(73,713,.92),(662,619,.92),
                  (476,812,.96),(657,792,1.06),(226,81,.81),(410,79,.78)]:retorcida(x,y,s)
    gradil([(-13,748),(79,751),(128,760),(178,783)],1.63)
    gradil([(466,791),(534,751),(595,738),(669,716)],1.43)
    gradil([(-13,151),(46,115),(92,73),(126,39)],1.2)
    gradil([(510,21),(573,38),(620,80),(678,114)],1.15)
    for x,y in [(178,783),(466,791)]:
        cylinder(x,y,-2,22,67,ardosia,8,16)
        for z in (5,12,58,65):cylinder(x,y,z,22,5,cinza,8)
        cylinder(x,y,69,17,28,ferro,8,0)
    mansao()
    tomadas()
    salvar("terra2",640,768)


if __name__=="__main__":
    patio()

