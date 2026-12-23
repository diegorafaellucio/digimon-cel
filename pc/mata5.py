"""MAYO05, a enseada da palmeira. python -B pc/mata5.py."""
from mata4a import *


def coqueiro(x,y,s):
    for i in range(15):
        def rumo(t):return x-.181*t*t*s,y,8.5*s*t
        beam(rumo(i),rumo(i+1),s*(6.4-.23*i),tint(casca,u(.81,1.44)),9,s*(5.6-.23*i))
    for i in range(12):
        a=tau*i/12
        def folha(j,b):
            t=j/10
            d=t*64
            return (x+s*(-41+d*cos(a)-b*sin(a)),y+s*.6*(d*sin(a)+b*cos(a)),
                    s*(127+53*t-82*t*t+.6*(i%4)*j-abs(b)*.62))
        for j in range(10):
            beam(folha(j,0),folha(j+1,0),.93*s,0x80a833,4)
            for d in (-1,1):
                w=d*(9*sin(.30*j)+2)
                a1,b1=folha(j,0),folha(j+1,0)
                quad(a1,b1,folha(j+1.8,w),folha(j+1.2,w),tint(0x4c9e41,u(.7,1.53)))
        ball(*folha(0,0),5*s,3*s,4*s,bronze,7,3)
    shadow(x,y,.06,32,16,.56)


def mar(linha,h,w,media=False):
    def cor(x,y):
        d=y-curva(linha,x) if media else min(hypot(x-a,y-b) for a,b in linha)
        if media:return mix(mix(0x6fdbc2,0x1a9dad,d/86),0x155287,(d-73)/129)
        return mix(mix(0x74ddd3,0x1fadaf,d/54),0x156786,(d-72)/191)
    agua(w,h,-9,cor)
    for a,b in zip(linha,linha[1:]):
        for j in range(4):
            def pos(t,i):return p(*[entre(a,b,t)[0],entre(a,b,t)[1]+i],-1.9)
            quad(pos(j/4,0),pos((j+1)/4,0),pos((j+1)/4,3),pos(j/4,3),0xfff6e1)
            for i in range(8):
                x,y=entre(a,b,u(j*.25,j*.25+.25))
                r=u(1.6,8)
                y+=u(3,13)
                tri(p(x-r,y,-2),p(x+r,y,-2),p(x,y+u(1,2.3),-2),0xc9fffa)


def praia():
    beira=[(92,333),(145,298),(191,268),(236,259),(305,269),(423,262),(507,253),
           (543,226),(566,196),(568,168),(556,151),(501,133),(464,117),(443,94),
           (428,58),(386,28),(349,20),(337,-21)]
    mar(beira,384,640)
    def areia(x,y):
        margem=211+25*cos(y*.024)+4*sin(y*.61)
        return mix(quintal(x,y),mix(0xf9e2a9,0xeebc78,max(0,y-164)/180),(x-margem+13)/22)
    campo([(68,-21),(68,344)]+beira,areia,pasto=lambda x,y:x<209+25*cos(y*.024))
    for i in range(3):
        x,y=[(444,38),(509,54),(487,68)][i]
        cano([(x,y,-6),(x+5*i-1,y-12,8),(x+12*i-4,y-17,13)],2.41)
        ring(x,y,-6.8,9,1,0xb3ffff,14)
    # O areal curva para norte. A ressaca acompanha a margem quase vertical.
    for i in range(5,16):
        a,b=beira[i],beira[i+1]
        for j in range(18):
            x,y=entre(a,b,j/18)
            ball(x+u(1,5),y+.5,-3,u(1,4),u(.6,2.1),.61,0xfaffec,5,2)
    perfil=[(-22,187),(51,167),(76,152),(113,119),(131,42),(135,-16)]
    borda(perfil,321,0x86604a)
    campo([(-31,-25)]+perfil)
    for y in range(192,429,32):
        for x in range(-16,144-int(.0024*(y-191)**2),32):
            pedra(x,y,-3,34,22,u(44,83),pick(pedras))
    for x,y in [(126,92),(111,125),(82,153),(49,172),(6,188)]:
        pedra(x,y,-9,35,22,u(54,98),pick(pedras))
    mata([(23,155,1.2),(81,101,1.13),(105,49,.91)])
    moitas([(12,173),(68,142),(122,92),(155,54)])
    cano([(152,293,-21),(169,321,2),(193,338,-7)],7)
    cano([(114,176,8),(143,197,13),(122,248,-4)],3.5,0xad4632)
    coqueiro(153,111,.77)
    pedra(241,209,0,15,9,14,0xaa7753)
    shadow(241,210,.04,23,9,.25)
    for j in range(2):box(353,126+3*j,.86,24,2.1,1.4,casca,-.36+j*.2)


if __name__=="__main__":
    inicio(5)
    praia()
    salvar("mata5",640,384)
