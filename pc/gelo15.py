"""FRZL15 · Caverna de Penguinmon e troca de Mojyamon ao largo."""
from gelo14 import *


def enseada():
    ceu_polar(768,153)
    for j,(c,y) in enumerate([(0x54749a,96),(0x526180,111),(0x354d73,121)]):
        ant=[]
        for x in range(-15,806,9):
            a=max(0,sin(.013*x+.3*j))**3
            b=y-12*a-13*sin(.027*x+.6*j)+u(-4,4)
            z=-204+j*4
            linha=[(x,b+.8*z,z),(x,165+.8*z,z)]
            if ant:quad(*ant,*linha[::-1],c)
            ant=linha
    comprimir_ceu()
    # Linha d'água. O sol baixo deixa um rastro com pequenos saltos.
    for y in range(119,275,4):
        k=(y-119)/160
        c=mix(0x5688ae,0x163558,k)
        z=-22
        quad((-5,y+.8*z,z),(775,y+.8*z,z),(775,y+4+.8*z,z),(-5,y+4+.8*z,z),c)
    for _ in range(1473):
        x,y=u(0,768),u(119,261)
        a=u(.43,14)
        c=pick([0xc0f3f6,0x6eb3ce,0x378ba8,0x184667])
        if abs(x-489)<u(3,54):c=pick([0xf5d4ae,ouro,po])
        tri((x-a,y-16,-20),(x+a,y-16,-20),(x-u(-1,1)*a,y+u(.27,1.1)-16,-20),c)
    for _ in range(166):
        x,y=u(15,760),u(155,244)
        r=u(1,11)*(y-137)/102
        banco([(x+r*cos(i*tau/5),y+r*.47*sin(i*tau/5)) for i in range(5)],-17.2,True)
    for p in [[(54,248),(168,206),(290,218),(322,250),(276,272)],
              [(275,239),(315,215),(472,213),(512,242),(475,269),(293,268)],
              [(414,229),(538,186),(674,193),(767,218),(796,259),(510,291)],
              [(446,191),(507,161),(682,158),(762,210),(689,246),(516,222)]]:
        banco(p,-1.41)


def gruta():
    # Rochas de cada lado, arco pentagonal com bordas de gelo e pingentes.
    for x,y,r,h in [(-18,132,138,211),(36,117,67,148),(148,101,79,111),(235,122,36,73)]:
        farilhao(x,y,r,.46*r,h,.69,0x78554b,-42)
    p=lambda x,y,z:(137+x,143+z,y)
    sil=[(-44,0),(-34,72),(-26,88),(13,88),(38,77),(56,2)]
    def q(a,k=1,d=0):return p(a[0]*k,a[1]*k,d)
    for j,(a,b) in enumerate(zip(sil,sil[1:])):
        tri(q(a,1,7),q(b,1,7),p(0,8,7),0x132448)
        for d,k,s,c in [(0,1,1.14,0x3289ae),(2,1.14,1.28,0x98ddfa),(4,1.28,1.41,0xeaf8ff)]:
            quad(q(a,k,8-d),q(b,k,8-d),q(b,s,6-d),q(a,s,6-d),tint(c,.91+.042*j))
    for x in (-31,-23,-19,0,11,20):
        y=87-abs(x)*.147
        beam(p(x,y,11),p(x,y-u(7,21),11),u(2,3.1),cristal,7,.1)
    for i in (-19,0,19):
        box(142+i,156,.42,16,8,1,0x75b5c7)
    for x in (72,218):agulhas(x,147,9,26,3)


def ilhota():
    w,h=768,256
    enseada()
    lastro(15,w,h)
    def borda(x):return 239-.184*x+5*sin(.015*x)
    calota(w,h,lambda x,y:x<419 and y>126+.042*x and y<borda(x)-5)
    for i in range(22):
        x=20*i
        y=borda(x)+7
        a=20+i*20
        b=borda(a)+7
        v=111+.056*x
        quad((x,y,-.36),(a,b,-.36),(a,v+1,-.36),(x,v,-.36),tint(glaciar,u(.88,1.04)))
        for t in (0,.21,.48,.81):
            m,n=meio((x,y),(a,b),t)
            ball(m,n-2,.17,5.7,2.4,u(1.3,2.2),neve,7,4)
        quad((x,y,-.36),(a,b,-.36),(a,b,-18),(x,y,-18),tint(0x709fbd,u(.87,1.13)))
    quad((418,134,-.36),(434,141,-.5),(433,164,-.5),(418,166,-.36),glaciar)
    gruta()
    # Paredes semiabertas na placa de gelo. A água separa a porta da margem.
    for x,y,d,n,dx in [(521,180,-.6,4,2),(538,175,-.18,6,3),
                       (559,168,-.1,6,6),(584,164,.1,4,5),
                       (609,165,.1,4,5),(634,167,.1,4,4),
                       (659,171,.27,4,1),(684,180,.33,3,0),(709,192,.36,2,-1)]:
        for j in range(n):
            c=pick([0xabdaec,0xb5e3ee,0xc7e4f3,0x97c3e1])
            a=x+dx*j*.3
            box(a,y,j*16+7,25,22,15.6,c,d)
            box(a,y,j*16+15,24,21,1.84,neve,d)
            for k in (0,1):
                x0=a+u(-6,6)
                tri((x0,y+12,16*j+13),(x0+2,y+12,16*j+13),(x0-1,y+12,16*j+6),glaciar)
        ball(x,y,n*16,13,10,2.2,po,8,4)
    jarro(532,190,17)
    tapete(608,193,78,29,.023,amora)
    salvar('gelo15',w,h)


if __name__=='__main__':
    ilhota()

