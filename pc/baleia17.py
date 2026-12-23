"""FRZL17, pista de curling. Gerar com python -B pc/baleia17.py."""
from baleia16 import *


def elipse(x,y,z,a,b,c,espessura=1):
    def p(i,s):
        return (x+a*s*cos(tau*i/48),y+b*s*sin(tau*i/48),z)
    for j in range(48):
        quad(p(j,1-espessura),p(j,1),p(j+1,1),p(j+1,1-espessura),c)


def marca(x,y,s,cor):
    # Disco de arremesso amarelo e raios do sinal de mão original.
    elipse(x,y,1.1,24*s,21*s,0xffd344)
    elipse(x,y,1.2,24*s,21*s,marfim,.08)
    for a in (-2.52,-1.95,-1.18,-.63,.14):
        r=18*s
        tx=x+r*cos(a);ty=y+.9*r*sin(a)
        p=(x+(tx-x)*.42,y+(ty-y)*.42,1.71)
        beam(p,(tx,ty,1.71),2.09*s,cor)
        beam((p[0]+.51,p[1],1.84),(tx+.52,ty,1.84),.77*s,gelo)
    for j in range(3):
        beam((x+s*(j-1)*4,y+s*1.2,1.86),(x+s*(2*j-2)*4,y+s*13,1.86),1.57*s,cor)


def letreiro():
    # Grafismo do limite em que são removidas as peças de curling.
    letras={'D':[(0,0),(3,0),(5,2),(5,8),(3,10),(0,10),(0,0)],
            'E':[(5,0),(0,0),(0,5),(4,5),(0,5),(0,10),(5,10)],
            'L':[(0,0),(0,10),(5,10)],
            'T':[(0,0),(5,0),(2.5,0),(2.5,10)],
            'A':[(0,10),(2.5,0),(5,10),(4,6),(1,6)],
            'R':[(0,10),(0,0),(4,0),(5,2),(4,5),(0,5),(5,10)]}
    quad((80,226,.61),(304,226,.61),(304,241,.61),(80,241,.61),0xfac53e)
    for x in (151,229):
        tri((x-1,225,.67),(x,225,.67),(x+1,241,.67),mel)
    for j,k in enumerate('DELETE AREA'):
        if k!=' ':
            v=[(146+x+8.04*j-.17*y,228+y,1.03) for x,y in letras[k]]
            cabo(v,.97,0x283852,6)
    tri((192,204,.55),(173,218,.55),(211,218,.55),0xfac53e)
    box(192,222,.57,12,10,.28,0xfac53e)
    elipse(192,442,.66,54,43,0x5075be,.064)
    marca(192,442,.94,0x4a77ba)
    marca(119,527,1.11,0x4867a8)
    elipse(263,527,.81,26,22,0xe87569)
    elipse(263,527,.84,25,21,0xeeb39f,.083)
    for i in (-1,1):
        beam((263-13,527-i*12,1.44),(263+13,527+i*12,1.44),2.56,0x6e6286)
    for x,c in ((145,0x667aca),(239,0xe59192)):
        elipse(x,151,.62,18,11,c)
        elipse(x,151,.71,14,8,tint(c,1.17),.083)


def rinque():
    # Paredes facetadas, planos de gelo e marcas de lâminas.
    quad((-32,-8,-8),(398,-8,-8),(398,652,-8),(-32,652,-8),0x3a839b)
    def borda(y):
        return altura(y,[(-30,118),(11,104),(29,47),(82,39),(145,83),
                         (495,37),(574,57),(602,139),(670,176)])
    for j in (-1,1):
        for i in range(66):
            y=u(0,690)
            x=borda(y)-u(24,90)
            if j==1:x=384-x
            rocha(x,y,-30,u(13,31),u(51,118),pick([0x4d7ba4,0x79c1ce,0x4593b5]))
    for i in range(0,len(scene._faces),40):
        for j in (i,i+12,i+24):
            x,y,z=struct.unpack_from("<3f",scene._faces,j)
            l=borda(y-.8*z)-7
            a=min(x,l) if x<192 else max(x,384-l)
            struct.pack_into("<f",scene._faces,j,a)
    ant=[]
    for y in range(-9,613,5):
        x=borda(y)
        a=[(x+(384-2*x)*i/42,y,0) for i in range(43)]
        if ant:
            for k in (0,-1):
                v=ant[k];w=a[k]
                quad(v,w,(w[0],w[1],-24),(v[0],v[1],-24),0x6295a4)
            for i in range(1,len(a)):
                d=min(i,43-i)
                q=.5+.14*sin(.19*y+.52*i)+.09*cos(.031*y-.93*i)+u(-.09,.09)
                c=mix(0x98c7d6,0xe9f1e6,q)
                if d<6:c=mix(c,0x6586bd,.42*(6-d)/5)
                quad(ant[i-1],ant[i],a[i],a[i-1],c)
        ant=a
    for i in range(1840):
        y=u(19,565);x=u(borda(y)+6,378-borda(y))
        l=u(.56,6.1)
        tri((x-l,y,.12),(x+l,y-.37*l,.12),(x-l*.24,y+.44,.12),0xf1f8f1 if i%2 else 0x9dc3d1)
    for j in range(25):
        y=u(25,553)
        x=u(borda(y)+15,366-borda(y))
        trinca(x,y,.16,u(7,16),u(0,tau),0x76abc3)
    for sinal in (-1,1):
        for j in range(18):
            y0=141+19*j
            x=borda(y0)-4
            if sinal==1:x=384-x
            d=2.52*sinal
            a=(x,y0,0);b=(x+d,y0+19,0)
            c=(x+d,y0+19,20);e=(x,y0,20)
            quad(a,b,c,e,tint(0x7fbed7,u(.88,1.18)))
            beam(e,c,1.42,gelo,7)
        for k in range(3):
            x=borda(229)-15-k*19
            if sinal==1:x=384-x
            rocha(x,241+15*k,-15,11,50,0x3f7896)
    for i in range(41):
        x=u(0,382);y=u(586,658)
        banco([(x-13,y),(x-5,y-12),(x+16,y-7),(x+12,y+9),(x-3,y+14)],.08)
    letreiro()


if __name__=='__main__':
    rng.seed(13617)
    rinque()
    salvar('baleia17',384,640)
