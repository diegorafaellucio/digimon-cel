"""TUNN01, área 24. Oficina e despejo de terra. python -B pc/tunel1.py.

Geometria em pixels lógicos do mapa original. A linha de despejo corresponde
às nove células 51 e permanece transitável, assim como o aviso 52 a leste.
"""
from math import sin, cos, tau, hypot, pi, ceil
import struct

from tunel6 import PC, scene, rocha, recorte, ponto, mix, entre, brasa, rng, pick, u
from tunel9 import rocha_alta, veio, curva
from scene import tri, quad, box, cylinder, beam, tint, ring, ball, shadow

W,H=640,512
FERRO,ACO,INOX,COBRE,PRETO=0x283042,0x546176,0xb0bbbd,0xb56731,0x171b2d
FAROL=0xff7025


def salvar(n,w,h):
    f,s=scene._faces,scene._shadows
    nf,ns=len(f)//40,len(s)//24
    assert 0<nf<500000 and ns<30000
    arquivo=PC/"recursos/mapas"/f"tunel{n}.mesh"
    arquivo.write_bytes(struct.pack("<4s4I",b"DWC2",w,h,nf,ns)+f+s)
    print(f"TUNN{n:02} {w}x{h}, {nf} faces, {ns} sombras")


def poeira(w,h,cor,recorte=None):
    # Pequenas ondulações na terra, manchas de argila, lascas de brita.
    anterior=[]
    for y in range(-16,h+22,8):
        atual=[(x+u(-4,4),y+u(-3,3),u(-.68,.15)) for x in range(-24,w+30,13)]
        for a,b,c,d in zip(anterior,anterior[1:],atual[1:],atual):
            if recorte and recorte(a,b,c,d):continue
            base=tint(cor(*d[:2]),u(.95,1.05))
            tri(a,b,c,base)
            tri(a,c,d,tint(base,u(.96,1.05)))
        anterior=atual
    for _ in range(w*h//53):
        x,y=u(-5,w+5),u(-5,h+5)
        if recorte and recorte((x,y),):continue
        c=tint(cor(x,y),u(.79,1.22))
        r=rng.random()**4
        if rng.random()<.91:
            d=(.31+r*3.7)
            tri((x-d*1.4,y,.22),(x+d*.46,y-d*.47,.22),(x+d,y+d*.37,.23),c)
        else:
            r=.59+r*2.21
            rocha(x,y,0,r*1.49,r*.84,r*.74,c,5)
            shadow(x+r*.48,y+.51,.26,r*1.41,r*.76,.42)


def falha(perfil,altura,escuro,claro,frente=False,lateral=False,espaco=14):
    """Escarpa estriada. O perfil define o limite projetado da área útil.
    A elevação muda oclusão e luz, sem avançar a rocha sobre o caminho.
    Lateral inverte os eixos para fendas quase verticais.
    """
    n=ceil((perfil[-1][0]-perfil[0][0])/espaco)
    linhas=[]
    for i in range(n+1):
        x=perfil[0][0]+(perfil[-1][0]-perfil[0][0])*(i+u(-.24,.24))/n
        linhas.append((x,curva(perfil,x),u(.8,1.22),u(-10,10),u(.77,1.1)))
    anterior=[]
    for j in range(ceil(altura/13)+1):
        y=j*13
        pts=[]
        for x,v,k,dx,l in linhas:
            z=1.33*y if frente else y*.99
            z=min(209,z)*l+min(1,j)*u(-3,4)
            if lateral:z*=.71
            s=x+dx*sin(y*.015)+u(-2.3,2.3)
            t=v+(1 if frente else -1)*(y+u(-3,3))
            pts.append(ponto(t,s,z) if lateral else ponto(s,t,z))
        if anterior:
            for i in range(1,n+1):
                a,b,c,d=anterior[i-1],anterior[i],pts[i],pts[i-1]
                luz=(.85-.75*min(1,y/170)) if frente else (.84-.68*min(1,y/244))
                c1=tint(mix(escuro,claro,luz),linhas[i][2]*u(.86,1.09))
                tri(a,b,c,c1)
                tri(a,c,d,tint(c1,u(.82,1.11)))
        anterior=pts


def tubo(pts,r,c=ACO,aneis=True):
    for a,b in zip(pts,pts[1:]):
        beam(a,b,r,c,14)
    for p in pts[1:-1]:
        ball(*p,r,r*.6,r,c,14,7)
    if aneis:
        for a,b in [(pts[0],pts[1]),(pts[-1],pts[-2])]:
            bracadeira(a,b,r,c)


def bracadeira(a,b,r,c=ACO):
    d=max(1,hypot(*(j-i for i,j in zip(a,b))))
    for de,ate,raio,cor in [(0,.49,1.17,FERRO),(.07,.39,1.21,c),(.31,.4,1.23,tint(c,1.47))]:
        beam(entre(a,b,de*r/d),entre(a,b,ate*r/d),raio*r,cor,16)


def tambor(x,y,r,h,c):
    shadow(x,y,1,r*1.7,r,.83)
    cylinder(x,y,.25,r,h,c,18)
    for z in (1,h*.32,h*.67,h-.55):
        cylinder(x,y,z-.63,r+.76,1.58,FERRO,18)
        ring(x,y,z+.47,r+.58,.51,tint(c,1.56),18)
    cylinder(x,y,h,r*.91,.25,tint(c,.64),18)
    ring(x,y,h+.36,r*.88,.54,c,18)
    cylinder(x-r*.48,y,h+.15,r*.18,.78,FERRO)
    cylinder(x-r*.48,y,h+.92,r*.14,.29,ACO)
    box(x,y+.608*r,h*.5,8,.7,5,0xe1b467)
    for j in range(3):
        box(x-2+j*2,y+.61*r+.4,h*.5,.88,.47,3,FERRO)


def grade(x,y,z,w,h):
    for i in (-1,1):
        box(x+i*w*.5,y,z+h*.5,2.2,5,h,FERRO)
        box(x+i*w*.5-1,y+2.6,z+h*.5,1.2,1,h,ACO)
    n=ceil(h/(w*.92))
    for i in range(n):
        for sinal in [-1,1]:
            a=(x+sinal*w*.47,y,z+i*h/n)
            b=(x-sinal*w*.47,y,z+(i+1)*h/n)
            beam(a,b,1.46,ACO,4)
            ball(a[0],y+3,a[2],1.17,.8,1.17,COBRE)
        box(x,y,z+i*h/n,w,4,1.9,FERRO)


def luz(x,y,z,t=1):
    cylinder(x,y,z,5*t,2.5*t,PRETO)
    cylinder(x,y,z+2.5*t,3.9*t,1.5*t,COBRE)
    cylinder(x,y,z+4*t,3*t,7*t,FAROL,14,2.7*t)
    ball(x,y,z+10*t,2.94*t,1.79*t,2.2*t,0xffbe37)
    box(x,y+1.84*t,z+7.55*t,2.62*t,.27*t,5.87*t,0xfff4aa)
    for i in (-1,1):
        box(x+i*2.38*t,y+1.15*t,z+7.71*t,.45*t,.45*t,7.28*t,FERRO)
    cylinder(x,y,z+11.55*t,3.46*t,.71*t,ACO)


def fio(a,b,queda,r,cor,n=24):
    pontos=[]
    for i in range(n+1):
        x,y,z=entre(a,b,i/n)
        pontos.append((x,y,z-queda*4*i*(n-i)/n**2))
    for a,b in zip(pontos,pontos[1:]):beam(a,b,r,cor,6)
    return pontos


def viga(a,b,r):
    beam(a,b,r*1.13,PRETO,4)
    for i in [-1,1]:
        def p(q):return q[0],q[1]+r*.35,q[2]+r*i*.84
        beam(p(a),p(b),r*.23,ACO,4)
    for t in (.23,.49,.8):
        beam(entre(a,b,t),entre(a,b,t+.017),r*1.26,FERRO,4)


# A parede norte afasta-se junto às células de despejo (x=458..468).
fundo=[(-20,299),(81,216),(155,174),(206,139),(284,101),(348,92),
       (432,99),(491,113),(563,134),(609,159),(671,177)]
esquerda=[(-24,208),(102,165),(159,155),(240,106),(322,98),(407,114),(542,150)]
direita=[(1,311),(206,307),(237,337),(275,304),(327,301),(483,300),(556,290)]
sul=[(305,324),(326,276),(366,239),(454,220),(546,232),(600,258),(670,266)]


def piso(x,y):
    d=min(y-curva(fundo,x),x-curva(esquerda,y),max(curva(direita,y)-x,curva(sul,x)-y))
    t=.53+.16*sin(x*.071+y*.036)+.12*sin(y*.053-x*.021)+.12*cos(.036*x+.1*y)
    c=mix(0x845941,0xbb8754,t)
    c=tint(c,.71+.31*min(1,max(0,d/48)))
    k=max(0,1-hypot(x-451,(y-161)*1.6)/149)
    return mix(c,0xffcd75,k*.54)


def mina():
    poeira(W,H,piso)
    falha(fundo,416,0x362735,0x945437)
    falha(esquerda,268,0x171928,0x48343a,lateral=True)
    falha(sul,326,0x211e2d,0x543b37,True)
    falha([(272,319),*direita[3:]],344,0x1c1a24,0x453239,True,True)
    for x in range(170,680,20):
        y=curva(fundo,x)
        rocha_alta(x,y-12,-2,u(12,23),u(7,15),u(95,227),pick([0x673d34,0x764031,0x996043]))
        shadow(x,y,1,32,10,.68)
    for x,y,r in [(382,94,.54),(406,96,.75),(523,113,.45),(119,393,.77)]:
        veio(x,y,1,r)
    for i in range(6):
        for x in range(344,695,35):
            y=curva(sul,x)+i*57+u(61,73)
            c=mix(0x553739,0x241e30,.1+i*.16)
            rocha_alta(x+u(-9,13),y,1,u(30,46),15,u(29,57),tint(c,u(.79,1.12)),5)
        rocha_alta(58,359+i*38,0,48,26,66,0x382a34,6)
    for _ in range(189):
        x=u(170,611)
        y=curva(fundo,x)+u(-1,8)
        r=u(1,5.2)
        rocha(x,y,0,r*1.4,r,r*.86,pick([0x5f352b,0x734630,0x85523d]))
    # Terra descarregada e faixa de segurança da vala.
    for _ in range(69):
        x=u(415,490)
        y=104+u(-9,11)
        h=4+11*max(0,1-abs(x-452)/32)
        rocha(x,y,0,u(5,12),u(3,7),h*u(.65,1.19),pick([0xb76b32,0xc78647,0x8d5231]))
    for i in range(11):
        x=458+i*.98
        y=122+i*7.88
        quad((x-4,y,.44),(x+4,y-2.5,.44),(x+4,y+1.1,.44),(x-4,y+3.6,.44),
             tint(0xe7ad45,u(.82,1.07)))


def oficina():
    grade(297,89,0,20,164)
    grade(623,146,0,22,190)
    grade(117,208,0,19,308)
    for x,y in [(219,130),(534,125),(612,145),(569,133)]:
        viga((x,y,-7),(x+u(-33,37),y-24,232),10)
        box(x,y,2,25,10,7,FERRO)
    # Quadro de força: botões, voltímetro e cabos entrando pela base.
    box(581,143,54,48,17,41,FERRO)
    box(581,152,54,41,1,35,ACO)
    box(576,153,60,24,1,13,PRETO)
    for j in range(7):
        box(567+j*3,154,60,1,1,9,COBRE if j>4 else INOX)
        box(576+j*3,154,44,1.45,1,5,FERRO)
    for i in range(3):
        ball(566+i*7,154,51,2.15,1.4,2.16,[0x6dd1ae,0xffac46,0xf94d2b][i])
        tubo([(575+i*7,146,34),(575+i*7,146,22),(569+i*6,146,14),(569+i*6,146,2)],1.85,PRETO)
    tambor(184,161,15,34,0x815246)
    luz(179,161,35,1.3)
    luz(190,161,35,1.1)
    tambor(313,105,18,41,0x697180)
    luz(312,105,42,1.46)
    luz(535,126,7,1.54)
    for i in range(4):
        x=137+10.5*i
        c=pick([0x5e6979,0x83898d,0x545563])
        tubo([(x,158,205),(x,158,58),(x+4,161,26),(x+13,164,11)],5.46,c)
        bracadeira((x,158,80),(x,158,130),5.46,c)
    for i in range(5):
        x=32+i*16
        y=331-i*24
        r=7 if i%2 else 10
        tubo([(x,y,-7),(x,y,26),(x-4,y-6,57),(x-22,y-13,79),
              (x-40,y-16,97),(x-45,y-16,129),(x-45,y-15,329)],r,FERRO if i%2 else ACO)
        bracadeira((x-45,y-16,156),(x-45,y-16,212),r,INOX)
        bracadeira((x-4,y-6,57),(x-22,y-13,79),r,COBRE)
    grade(47,352,0,18,202)
    # Por cima da passagem. O feixe mantém a curva do fundo do disco,
    # com vão mais alto para não encobrir o personagem no despejo.
    viga((4,301,164),(273,274,395),16)
    viga((585,266,199),(436,205,327),14)
    viga((303,470,214),(659,461,206),16)
    grade(317,488,3,19,221)
    grade(567,479,3,19,213)
    for x in (317,567):luz(x,488 if x==317 else 479,225 if x==317 else 216,1.19)
    fio((311,474,211),(667,465,204),43,2.9,PRETO)
    for i in range(4):
        pontos=fio((66,225+i*4,190),(494-i*16,208,282),67-i*7,1.37+i*.12,PRETO if i!=3 else COBRE)
        if i==0:
            for q in [3,10,14]:
                x,y,z=pontos[q]
                beam((x,y,z-3),(x,y,z+6),2.55,COBRE)
    for i in range(3):
        fio((3,407-i*6,71),(103,213,165-i*5),19+i*11,4,PRETO)

    for x,y,k in [(352,251,.85),(631,272,.8),(352,420,.95),(93,433,.8)]:
        rocha(x,y,0,12,5,7,0x674638)
        veio(x,y,4,k)


if __name__=="__main__":
    rng.seed(240151)
    mina()
    oficina()
    salvar(1,W,H)

