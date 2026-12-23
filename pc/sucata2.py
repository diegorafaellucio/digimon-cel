"""GOMI02 • Pátio da Sucata. Gerar com python -B pc/sucata2.py.

O centro da célula 51 fica à luz da lâmpada baixa. A vara é um prêmio
do evento, não um objeto permanente da malha. 81 e 82 ficam ao norte.
"""
from sucata1 import (scene, salvar, p, retalho, maquina, chapa, cabo, luz, tacha,
    ferro, aco, estanho, oleo, azul, opala, ouro, bronze, mel, aceso, ferroso,
    duto, roda, grade, mix, rng, u, escolha, lampada, interp)
from math import sin, cos, tau, hypot
from scene import quad, tri, ball, box, beam, cylinder, ring, tint, shadow


def terra():
    # Escória e pó de ferrugem. A luminária baixa ilumina o ponto de
    # busca, e o brilho dourado no topo vem do poço de treinamento.
    def cor(x,y):
        f=.56+.17*sin(x*.034-y*.037)+.09*sin(x*.083+y*.052)+.12*cos(y*.012)
        c=mix(0x55565b,0x927863,f)
        for a,b,r,t,l in [(267,520,137,0xbfe2c5,.88),(249,93,124,0x9be5e2,.9),
                        (559,119,178,0xffbd64,.92),(372,730,156,0xfacc8c,.83),
                        (150,238,126,0xd79d64,.67),(438,382,168,0xd4ae70,.34)]:
            c=mix(c,t,l*max(0.,1-hypot(x-a,(y-b)*1.21)/r)**1.2)
        borda=max(abs(x-375)-180,abs(y-353)-308)/102
        return mix(c,0x283547,borda*.65)
    anterior=[]
    for y in range(-12,794,5):
        atual=[(x+u(-2.2,2.2),y+u(-2,2),u(-1.3,-.43)) for x in range(-15,662,6)]
        for a,b,c,d in zip(anterior,anterior[1:],atual[1:],atual):
            co=cor(a[0],a[1])
            tri(a,b,c,tint(co,u(.91,1.12)))
            tri(c,d,a,tint(co,u(.9,1.1)))
        anterior=atual
    for i in range(4200):
        x,y=u(39,641),u(2,773)
        w=u(.27,2.7)
        c=mix(cor(x,y),escolha([0x363746,0xe8d79a,0x493737,0x745038]),.54)
        tri((x-w,y,-.1),(x+w*1.6,y-.1,.22),(x+w*.73,y+w*.82,.1),c)
        if i%9==0:
            tri((x-w,y,-.1),(x+w*1.6,y-.1,.22),(x,y-w*.5,.66),tint(c,1.17))


def limite(y):
    # O corredor de entulho segue a curva original. Deixar abertas as
    # duas bocas, a placa azul e o desvio que leva à arena do norte.
    secoes=[(-80,50,430),(70,10,444),(126,30,638),(192,48,635),
          (277,54,618),(320,161,626),(359,272,645),(425,298,659),
          (464,284,638),(525,132,617),(600,115,610),(661,164,553),
          (721,186,526),(840,140,560)]
    for a,b in zip(secoes,secoes[1:]):
        if y<=b[0]:return interp(a[1:],b[1:],(y-a[0])/(b[0]-a[0]))
    return secoes[-1][1:]


def entulho():
    for i in range(1640):
        y,x=u(-5,798),u(-24,673)
        a,b=limite(y)
        f=max(a-x,x-b)
        if f<13:continue
        retalho(x,y,u(6,17)+min(32,f*.42),min(f*.51,u(9,36)))
    for x,y,z,w,h,c in [(33,78,45,88,131,azul),(73,359,28,121,105,ferroso),
               (405,23,21,101,116,bronze),(604,34,49,133,85,azul),
               (108,677,36,126,90,azul),(612,640,19,123,82,bronze),
               (654,300,31,77,142,ferroso),(32,516,48,90,118,aco)]:
        maquina(x,y,z,w,h,c,c!=azul)
    for x,y,r in [(38,193,29),(92,460,46),(16,586,42),(118,749,58),
                (235,417,46),(624,709,59),(636,577,33),(634,220,41),
                (333,26,42),(468,48,24),(137,529,23),(209,368,23)]:
        roda(x,y,94,r,escolha([azul,ferroso,bronze,aco]))
    for i in range(3):
        duto([(19+i*19,215,69),(31+i*22,286,63),(92+i*20,328,70),(124+i*24,423,55)],
            11,bronze if i==1 else azul)
        duto([(660,406+i*18,83),(616+i*13,510,76),(634+i*14,554,71)],10,aco if i==0 else ferroso)
    for x,y,z in [(121,427,111),(104,511,69),(86,676,63),(504,12,65),(639,142,77)]:
        cabo((x-95,y-129,z),(x+59,y-105,z+8),144,2.8,oleo)
    # Pneus empilados, empilhadeira abandonada e holofote de serviço.
    for x,y,n in [(148,463,4),(197,439,3),(183,468,2),(42,274,3),(593,756,2)]:
        for i in range(n):
            a,b,h=p(x+i*.87,y-i*14,60)
            ring(a,b,h,22,8,oleo,22)
            ring(a,b,h+5,20,2,aco,22)
        cylinder(a,b,h,16,4,ferro)
    for j in range(6):
        beam(p(186+j*13,454-j*3,72),p(216+j*13,453-j*2,97),3,ouro)
    luz((205,514,103),(272,483,106),6,opala)
    for x,y,w in [(253,491,90),(130,686,61),(511,699,69),(164,342,102)]:
        shadow(x,y,2,w,w*.41,.41)


def alvo():
    # Alvo azul da célula 82. As faces circulares ficam inclinadas à
    # direita, na mesma direção do alvo no TFS.
    box(*p(601,169,1),92,28,4,ferro,-.11)
    for x in (527,566):
        beam((x,215,0),(x+13,181,2),3.5,bronze,8)
    def v(i,r,z):
        a=tau*i/36
        return p(548+.82*r*cos(a)+.22*r*sin(a),190-.28*r*cos(a)+.87*r*sin(a),z)
    for r,z,c in [(38,4,oleo),(35,5,aco),(32,6,0x175194),(27,7,0x3ca5db),
                   (23,7.5,0xddfff3),(10,8,0x2868a5),(6,9,oleo)]:
        for i in range(36):
            tri(v(0,0,z),v(i,r,z),v(i+1,r,z),c)
            quad(v(i,r,z-3),v(i+1,r,z-3),v(i+1,r,z),v(i,r,z),tint(c,.65))
    for i in range(0,36,6):
        ball(*v(i,34,6),2,1.6,2,estanho,7,4)
    shadow(542,222,3,50,20,.43)
    # Três alvos de detritos ficam dentro do tanque dourado.
    for x,y,s in [(499,108,.62),(550,95,1.05),(622,137,.9)]:
        shadow(x,y,2,32*s,18*s,.6)
        for i in range(4):
            ball(x+i*1.14,y,i*s*8,(24-i*4)*s,(13-i*2)*s,8*s,tint(0x995f33,1+i*.085),16,6)
        ball(x+6*s,y,31*s,5*s,4*s,8*s,0xc28943)


def placas():
    # Plataforma onde ocorre o evento 81 e barras de luz em cada lado.
    a,b,c,d=(4,49),(219,-18),(278,92),(76,163)
    chapa(a,b,c,d,1.4,0x698791)
    for i in range(16):
        for j in range(13):
            def f(x,y):
                return (*interp(interp(a,b,x/16),interp(d,c,x/16),y/13),2.1)
            a1,b1=f(i+.21,j+.5),f(i+.79,j+.5)
            beam(a1,b1,1.2,ferro,5)
            beam(f(i+.21,j+.58),f(i+.79,j+.58),.81,estanho,5)
    tacha((*d,2),(*c,2),6,mel)
    for x,y,d in [(20,4,38),(270,16,-21)]:
        beam(p(x+d,y+70,11),p(x,y,60),8,ferro)
        cabo((x-18,y-11,39),(x+d+19,y+48,38),32,1.75,bronze)
        luz((x,y,90),(x+d,y+70,92),6.4,opala)
    for i,pts in enumerate([
        ((470,137),(509,129),(538,164),(497,180)),
        ((480,359),(568,324),(617,424),(541,466)),
        ((164,573),(233,552),(280,667),(204,689)),
        ((263,698),(338,627),(451,720),(375,785)),
        ((178,765),(261,704),(343,778),(232,828)),
    ]):
        chapa(*pts,.46,0x877963 if i==2 else 0x737c7a,7 if i in (1,3) else 0)
    for y in range(575,688,20):
        x=165+(y-575)*.35
        beam(p(x,y,1),p(x+65,y-19,1),2,bronze,5)
    # Dois tubos e a lanterna baixa enquadram a busca pela vara antiga.
    for a,b in [((145,501,21),(194,539,13)),((181,505,19),(229,521,10))]:
        duto([a,b],8,aco)
    for i in range(4):
        x,y=242+i*14,523-7*i
        beam((x,y,0),(x+5,y+9,2),1.6,escolha([ferroso,aco,bronze]))
    lampada(500,672,0,9,mel)
    lampada(513,677,0,5,opala)


if __name__=="__main__":
    rng.seed(165)
    terra()
    entulho()
    placas()
    alvo()
    salvar("sucata2",640,768)
