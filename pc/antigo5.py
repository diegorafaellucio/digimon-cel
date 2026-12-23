"""KODA05, túnel de ossos. Gerar com python -B pc/antigo5.py.

A câmera original vê o chão de perfil. As três rotas ficam projetadas
entre y=229 e y=245, incluindo a bifurcação escondida à esquerda.
"""
from math import sin,cos,pi,tau
from random import Random
from antigo4 import capim,escarpa,cano,roda,ardosia,musgo,osso,medula,patina
from loja2 import mix,salvar,ferro,bronze,ouro
from canion2 import p,entre
from scene import beam,quad,tri,tint,ball,shadow,cylinder,ring
from savana5 import pedra
from gramado import grass
rng=Random(8405)
u,pick=rng.uniform,rng.choice


def osso_longo(pontos,cor):
    for a,b in zip(pontos,pontos[1:]):
        beam(a[:3],b[:3],a[3],tint(cor,u(.935,1.044)),12,b[3])
        if a!=pontos[0]:
            x,y,z,r=a
            ball(x,y,z,r,r*.6,r,cor,10,5)


def horizonte():
    def faixa(y,y2,z,c):
        quad(p(-17,y,z),p(407,y,z),p(407,y2,z),p(-17,y2,z),c)
    for i in range(-10,178,3):
        faixa(i,i+3,-240,mix(0x4699d7,0xbef7ed,(i/164)**1.4 if i>0 else 0))
    for i in range(14):
        x,y=u(0,384),u(14,124)
        for _ in range(6):
            r=u(13,31)
            ball(*p(x+u(-31,31),y+u(-5,6),-219),r,.27*r,1.3,0xd8f9f1)
    for j in range(3):
        for x in range(-9,420,19):
            z=-172+28*j
            y=131+j*18+u(-9,8)
            pedra(*p(x,y+35,z),u(23,44),14,u(35,79),mix(0x79bfc4,0x597267,j*.37))
    for i in range(154,229,3):
        k=(i-154)/75
        z=-15+9*k
        faixa(i,i+3,z,mix(0xbeda84,0x9bac56,k))
        x=184+12*sin(k*5)
        w=13+63*k
        quad(p(x-w,i,z+.3),p(x+w,i,z+.3),p(x+w+2,i+3,z+.3),p(x-w-2,i+3,z+.3),mix(0xe9df94,0xc7a259,k))


def costelas():
    # Oito pares afunilam em perspectiva. A espinha é segmentada com
    # processos laterais articulados e encaixes mais escuros.
    eixos=[]
    for j in range(8):
        t=j/7
        x=178+20*t**2
        y=2+166*t**.85
        fim=219-26*t
        z=(fim-y)*1.24-4*j
        eixos.append((x,fim,z,17*(1-.6*t)))
    for j in reversed(range(7)):
        x,base,z,r=eixos[j]
        a=(x,base,z)
        b=eixos[j+1][:3]
        c=mix(osso,0x847260,j*.094)
        beam(a,b,r*.86,medula,14,r*.7)
        beam(entre(a,b,.12),entre(a,b,.84),r,c,11,r*.76)
        ball(*a,r*1.03,r*.81,r*.82,tint(c,1.07),11,7)
        beam(a,(x-2,base-9,z+r*1.74),r*.49,c,9,r*.18)
        for d in (-1,1):
            pts=[]
            for k in range(22):
                t=k/21
                dx=r*(.73+5.65*sin(.91*pi*t)**.79)
                dy=base-14*t*t
                zz=z*(1-t**1.43)+t**1.43*(20-j*3.5)
                pts.append((x+dx*d,dy,zz,r*(.37+.22*(1-t)+.35*t**9)))
            osso_longo(pts,c)
            ball(*pts[0][:3],r*.71,r*.45,r*.72,tint(c,1.08))
            ball(*pts[-1][:3],r*.63,r*.5,r*.77,c)
    osso_longo([(198,192,24,7),(204,192,10,6),(210,189,-2,4)],0x746051)


def tunel():
    horizonte()
    costelas()
    for y in range(218,267,3):
        for x in range(-10,421,9):
            c=mix(0x779444,0xe0bd77,min(x-34,347-x)/92)
            quad((x,y,0),(x+9,y,0),(x+9,y+3,0),(x,y+3,0),tint(c,u(.955,1.045)))
    escarpa([(-28,227,262),(57,218,228),(96,205,164),(115,192,106),(145,184,62)],-130,-20)
    escarpa([(231,184,67),(266,198,143),(295,210,200),(347,211,266),(403,218,278)],137,-23)
    for x,y,r,h in [(33,216,22,25),(6,215,33,92),(330,228,27,37),(367,226,37,51),(390,223,35,87)]:
        pedra(x,y,1,r,.51*r,h,ardosia)
        pedra(x,y,h*.72,r*.81,.35*r,h*.27,musgo)
    roda(47,218,85,34,14,patina)
    cano([(25,215,0),(24,215,25),(47,218,44),(81,216,44),(95,209,55),(99,193,78)],5)
    for x,y in [(80,211),(273,209)]:
        for z,r,h,c in [(0,13,5,ferro),(5,11,21,patina),(26,13,3,bronze),(29,14,2,ouro)]:
            cylinder(x,y,z,r,h,c,10)
        ring(x,y,21,10,2,bronze,12)
    for x,y in [(26,223),(61,233),(309,240),(350,236),(374,229),(310,219)]:
        capim(x,y,.74)
    for j in range(540):
        x,y=u(0,385),u(219,260)
        if x<39 or x>309:grass(x,y,u(.7,1.8),.7)
        else:
            r=u(.7,2.7)
            tri((x,y,.1),(x+r*1.8,y,.11),(x+r,y+.44*r,.13),pick((0xf6d69b,0xbd975f,0xe1b67d)))
    salvar("antigo5",384,256)


if __name__=="__main__":
    tunel()

