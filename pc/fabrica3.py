"""FACT03, praça industrial e acesso subterrâneo. Gerar com python -B pc/fabrica3.py.
Também fornece as peças da fábrica para fabrica4.py e fabrica5.py.
"""
from math import sin, cos, hypot, sqrt, ceil, pi, tau
from random import Random
from loja2 import salvar, mix, scene
import struct
from scene import tri, quad, shadow, box, cylinder, beam, ball, ring, tint

rng=Random(15403)
u,pick=rng.uniform,rng.choice
noite=0x10192d
ferro=0x2e3b52
aco=0x637388
zinco=0xa5b0b5
latao=0xba6a32
cobre=0xbf5f2b
ferrugem=0x8f452b
laranja=0xe77930
amarelo=0xffb72f
creme=0xf7ead4
gelo=0xd6e1df
menta=0x62e7dd
painel=0x3d5967


def interp(a,b,t):
    return tuple(x+(y-x)*t for x,y in zip(a,b))


def curva(pts,r,c=aco,n=14):
    # A seção transversal acompanha a tangente ao longo dos cotovelos,
    # incluindo os reflexos das faces de metal voltadas à luz.
    def vetor(a,b):
        return b[0]-a[0],(b[1]-a[1])/.6,b[2]-a[2]
    def versor(a):
        d=hypot(*a)
        return tuple(x/d for x in a)
    def cruz(a,b):
        return a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]
    amostras=[pts[0]]
    for a,b,d in zip(pts,pts[1:],pts[2:]):
        raio=min(r*1.36,hypot(*vetor(a,b))*.46,hypot(*vetor(b,d))*.46)
        m=interp(b,a,raio/hypot(*vetor(a,b)))
        q=interp(b,d,raio/hypot(*vetor(b,d)))
        for j in range(6):
            t=j/5
            amostras.append(interp(interp(m,b,t),interp(b,q,t),t))
    amostras.append(pts[-1])
    ant=[]
    k=(0,0,1)
    for j,p in enumerate(amostras):
        direcao=versor(vetor(amostras[max(0,j-1)],amostras[min(len(amostras)-1,j+1)]))
        if hypot(*cruz(k,direcao))<.001:
            k=(1,0,0) if abs(direcao[0])<.9 else (0,1,0)
        l=versor(cruz(k,direcao))
        k=versor(cruz(direcao,l))
        atual=[]
        for i in range(n):
            a=tau*i/n
            d=tuple(cos(a)*q+sin(a)*v for q,v in zip(k,l))
            atual.append((p[0]+d[0]*r,p[1]+d[1]*r*.6,p[2]+d[2]*r))
        if ant:
            for i in range(n):
                reflexo=1.28 if i in (0,n//2+2) else (.78 if i==n-2 else 1)
                quad(ant[i-1],ant[i],atual[i],atual[i-1],tint(c,reflexo))
        else:
            for i in range(n):tri(atual[i-1],atual[i],p,tint(c,.69))
        ant=atual
    for i in range(n):tri(ant[i-1],ant[i],amostras[-1],tint(c,.81))


def flange(a,b,r,c=latao):
    d=hypot(b[0]-a[0],(b[1]-a[1])/.6,b[2]-a[2])
    def pos(s):
        return interp(a,b,s*r/d)
    for t,f,raio,cor in [(-.5,-.31,1.17,ferro),(-.31,.08,1.23,c),
                          (.08,.2,1.24,zinco),(.2,.36,1.12,ferro)]:
        beam(pos(t),pos(f),r*raio,cor,14)


def porca(x,y,z,r=1.6):
    cylinder(x,y,z,r*1.2,.51,ferro,8)
    cylinder(x,y,z+.47,r,.74,zinco,6)


def parafuso(x,y,z,r=2):
    beam((x,y-.5,z),(x,y+1,z),r*1.21,ferro,10)
    beam((x,y+.85,z),(x,y+2,z),r,zinco,6)
    beam((x-.56*r,y+2.16,z-.21*r),(x+.56*r,y+2.16,z+.21*r),r*.11,ferro,5)


def base(w,h):
    # Nível inferior real, visto entre os losangos e os vãos das passarelas.
    box(w/2,h/2-98,-176,w+265,h+445,14,noite)
    for x in range(-28,w+51,113):
        box(x,h/2-115,-147,11,h+430,32,ferro)
        for y in range(-110,h+10,94):
            box(x,y,-92,6,6,151,tint(ferrugem,.69))
            beam((x,y,-125),(x+108,y-12,-44),3.25,ferro,5)
            box(x,y,-109,111,5,7,aco)
    for j in range(2):
        for x in range(-40+j*19,w+88,137):
            for y in range(-174,h+66,222):
                r=pick((6,8,12))
                c=pick((0x575670,0x414d5e,0x4b4450,0x675660))
                curva([(x,y,-125),(x,y+74,-106),(x+49,y+74,-96),
                       (x+49,y+153,-114),(x,y+153,-116),(x,y+222,-125)],r,c,8)
                flange((x+49,y+89,-101),(x+49,y+132,-111),r,ferro)
                if j==0:
                    box(x-6,y+40,-81,21,11,5,ferro)
                    for k in (-1,1):
                        box(x-6+k*4,y+40,-77.6,4,7,2,0xeb7031)


def chapa(q,c=0xcdbda3,z=.01,relevo=True):
    # Parametrização pelos quatro cantos do piso do disco. O metal estampado
    # não altera a área de caminhada, inclusive nas chapas em perspectiva.
    a,b,d,e=q
    def p(t,s,h):
        return (*interp(interp(a,b,t),interp(e,d,t),s),z+h)
    quad(p(0,0,0),p(1,0,0),p(1,1,0),p(0,1,0),c)
    for j in range(4):
        x,y=q[j],q[j-1]
        quad((*x,z),(*y,z),(*y,z-6),(*x,z-6),ferro)
    if not relevo:return
    nx=max(1,round((hypot(a[0]-b[0],a[1]-b[1])+hypot(d[0]-e[0],d[1]-e[1]))/16))
    ny=max(1,round((hypot(a[0]-e[0],a[1]-e[1])+hypot(d[0]-b[0],d[1]-b[1]))/11))
    for j in range(ny):
        for i in range(nx):
            x=(i+.5)/nx
            y=(j+.5)/ny
            t=(1 if (i+j)%2 else -1)
            if rng.random()<.072:continue
            v=u(.82,1.15)
            A=p(x-.26/nx,y-.26*t/ny,.16)
            B=p(x+.26/nx,y+.26*t/ny,.16)
            tri(A,B,p(x-.15/nx,y+.125*t/ny,.31),tint(c,.8*v))
            tri(A,B,p(x+.15/nx,y-.125*t/ny,.31),tint(c,1.08*v))
    for x,y in ((.025,.03),(.975,.03),(.975,.97),(.025,.97)):
        porca(*p(x,y,0),1.23)
    for _ in range(nx*ny//6):
        x,y=u(.05,.95),u(.05,.95)
        tri(p(x,y,.1),p(x+.043,y+.008,.11),p(x+.02,y+.012,.13),tint(c,u(.77,1.19)))


def viga(a,b,r=4,c=cobre,z=.43):
    dx,dy=b[0]-a[0],b[1]-a[1]
    d=hypot(dx,dy)
    nx,ny=-dy/d*r,dx/d*r
    def p(t,j,h):
        return a[0]+dx*t+j*nx,a[1]+dy*t+j*ny,z+h
    quad(p(0,-1,0),p(1,-1,0),p(1,1,0),p(0,1,0),c)
    for j in (-1,1):
        quad(p(0,j,0),p(1,j,0),p(1,j,-12),p(0,j,-12),ferrugem)
        quad(p(0,j,.06),p(1,j,.06),p(1,j*.81,.06),p(0,j*.81,.06),
             tint(c,1.3 if j<0 else .68))
    n=max(1,int(d//41))
    for i in range(n):
        porca(*p((i+.5)/n,0,.04),min(1.85,r*.42))


def grade(q,c=0x985339,z=-.4):
    a,b,d,e=q
    def p(t,s,h):
        return (*interp(interp(a,b,t),interp(e,d,t),s),z+h)
    w=hypot(a[0]-b[0],a[1]-b[1])
    h=hypot(a[0]-e[0],a[1]-e[1])
    nx=max(2,round(w/9))
    ny=max(2,round(h/8))
    for i in range(nx):
        for j in range(ny):
            for k in (0,1):
                x=i+.07
                y=j+.14
                v=1 if k==0 else -1
                fx=(x if k==0 else i+.93)
                fy=y
                def ponta(t,m):
                    return p((fx+.86*t*v+.084*m)/nx,(fy+.72*t-.085*m*v)/ny,-.34*k)
                quad(ponta(-.17,-1),ponta(1.17,-1),ponta(1.17,1),ponta(-.17,1),
                     tint(c,u(.78,1.04) if k else u(.99,1.24)))
    for j in range(4):viga(q[j-1],q[j],4.24,c,z+.76)


def veneziana(x,y,z,w,h,n):
    box(x,y,z,w+5,5,h+6,aco)
    box(x,y+3,z,w,3,h,noite)
    for j in range(n):
        a=z-h*.5+(j+.5)*h/n
        box(x,y+4,a,w-.7,4,h*.5/n,painel)
        box(x,y+5,a+h*.18/n,w-.53,5,h*.14/n,zinco)
    for l in (-1,1):
        for k in (-1,1):
            parafuso(x+l*(w*.5+1),y+2,z+k*h*.5,1.21)


def alerta(x,y,z,w,h):
    box(x,y,z,w+3,2,h+3,ferro)
    box(x,y+1.31,z,w,.73,h,amarelo)
    n=ceil(w/(h*1.46))
    for i in range(n-1):
        x0=x-w*.5+w*i/n
        s=w/n*.6
        a=z-h*.5
        quad((x0,y+1.76,a),(x0+s,y+1.76,a),(x0+1.91*s,y+1.76,a+h),(x0+.91*s,y+1.76,a+h),noite)


def medidor(x,y,z,r):
    def eixo(t,f,d,c):
        beam((x,y+t,z),(x,y+f,z),d,c,18)
    eixo(-4,3,r*1.18,ferro)
    eixo(3,5,r*1.1,latao)
    eixo(5,6,r,creme)
    for i in range(11):
        a=(i+1)*pi/12
        def p(r0):
            return x+cos(a)*r*r0,y+6.11,z+sin(a)*r*r0
        beam(p(.69),p(.89),r*.035,ferro if i>1 else 0xdf4529,5)
    beam((x,y+6.43,z),(x+r*.41,y+6.43,z+r*.56),.081*r,0xd43f29,6)
    eixo(6,6.8,r*.16,ferro)


def torre(dx=0,dy=0):
    # O portão do silo arredondado está em (547,231). A curvatura é
    # assimétrica, para coincidir com a vista lateral no segundo mapa.
    def p(x,v,z):
        return dx+x,dy+236-.183*(x-548)-.00124*(x-548)**2+v,z
    def setor(a,b,l,h,v,c):
        n=max(1,ceil((b-a)/18))
        for j in range(n):
            x=a+(b-a)*j/n
            w=a+(b-a)*(j+1)/n
            quad(p(x,v,l),p(w,v,l),p(w,v,h),p(x,v,h),c)
    def chapa_curva(a,b,l,h,v,c):
        setor(a,b,l,h,v,c)
        for x in (a,b):
            quad(p(x,0,l),p(x,v,l),p(x,v,h),p(x,0,h),tint(c,.73))
        for z in (h,l):
            quad(p(a,v,z),p(b,v,z),p(b,0,z),p(a,0,z),tint(c,1.19 if z==h else .63))
    for a,b in [(386,507),(589,675)]:
        setor(a,b,-7,83,0,0x919697)
        chapa_curva(a,b,0,11,4,ferro)
        chapa_curva(a,b,12,14,4,latao)
        for x in range(a+13,b-4,31):
            parafuso(*p(x,2,23),2.69)
    setor(386,675,83,434,0,0x9ea6aa)
    # Vão livre, piso com nervuras e moldura clara.
    setor(506,590,-4,89,-14,noite)
    quad(p(506,0,0),p(590,0,0),p(590,-16,0),p(506,-16,0),ferro)
    for x in (506,590):
        quad(p(x,0,-1),p(x,0,85),p(x,-16,85),p(x,-16,-1),ferro)
        chapa_curva(x-4,x+4,-2,86,2,aco)
        chapa_curva(x-4,x+4,50,59,3,amarelo)
    chapa_curva(504,592,78,84,2,ferro)
    chapa_curva(506,590,81,83,3,menta)
    chapa_curva(387,675,89,101,6,gelo)
    chapa_curva(405,658,102,375,2,painel)
    for j in range(9):
        x=408+j*28
        setor(x,x+26,104,363,2.47,tint(0x3b4659,.77+.29*sin(j*.47)))
        chapa_curva(x-1,x,108,360,3.2,aco)
        if j in (0,8):
            for z in range(115,365,28):
                parafuso(*p(x+12,3,z),2.07)
    for j in range(5):
        chapa_curva(431+j*42,445+j*42,133,136,4,menta if j<2 else aco)
    chapa_curva(403,661,119,122,4,zinco)
    chapa_curva(403,661,232,237,4,zinco)
    for x in (395,668):chapa_curva(x-11,x+12,100,342,7,zinco)
    # Portinhola, manômetro de latão e sensor circular.
    chapa_curva(416,492,58,64,1.34,ferro)
    medidor(*p(458,4,62),13)
    ball(*p(479,3,36),9,5,10,ferro)
    ball(*p(479,7,37),6,3.8,6,menta)
    medidor(*p(641,6,45),14)
    alerta(*p(619,4,72),33,6.61)
    # Parede lateral, com o fundo variando em profundidade até o bueiro.
    pts=[(386,233),(361,178),(334,113),(299,35),(285,-16)]
    def q(j,z):
        return pts[j][0]+dx,pts[j][1]+dy,z
    for j in range(len(pts)-1):
        quad(q(j,0),q(j+1,0),q(j+1,365),q(j,365),tint(aco,.71+.053*j))
        for l in (8,92,221):
            beam(q(j,l),q(j+1,l),3,zinco,7)
    for j in range(3):
        x=327+j*15+dx
        y=209+10*j+dy
        curva([(x,y,0),(x,y,38+j%2*23),(x+26,y,38+j%2*23),
               (x+29,y-17,38+j%2*23)],7.33,cobre)
        flange((x,y,15),(x,y,33),7.33)
        cylinder(x,y,.1,10,3,ferro)
    for j in range(2):
        x=309+j*16+dx
        y=92+j*12+dy
        curva([(x,y,8),(x,y,120+j*13),(x+26,y,123+j*13)],6.31,cobre)
        flange((x,y,56),(x,y,69),6.31)
    # Reverso do silo visível no corredor das sentinelas.
    for a,b in [((675,193),(706,49)),((706,49),(711,-24))]:
        for k,z in enumerate((-4,51,113,234)):
            quad((dx+a[0],dy+a[1],z),(dx+b[0],dy+b[1],z),
                 (dx+b[0],dy+b[1],z+124),(dx+a[0],dy+a[1],z+124),tint(ferro,1+k*.08))


def bueiro():
    # A grade de acesso 54 coincide com a abertura da tampa, e não com a
    # tampa em si. A escada continua até o escuro do poço.
    for h,r,c in [(0,37,ferro),(.47,34,zinco),(.62,30,noite)]:
        cylinder(234,69,h,r,.24,c,32)
    for x in (224,244):
        beam((x,59,1),(x+4,81,1),1.61,cobre,9)
    for i in range(4):
        beam((224+i,60+5*i,1.3),(244+i,60+5*i,1.3),1,tint(laranja,1.16-i*.17),7)
    for k in range(10):
        a=tau*k/10
        porca(234+33*cos(a),69+19.8*sin(a),.95,1.23)
    cylinder(177,81,.73,32.33,2.1,ferro,24)
    ring(177,81,3,30,1.7,zinco,24)
    for j in range(-4,5):
        r=sqrt(28**2-(j*6)**2)
        beam((177-r,81+j*3.6,3),(177+r,81+j*3.6,3),1,aco,5)
        beam((177+j*6,81-r*.6,3.63),(177+j*6,81+r*.6,3.63),.91,painel,5)


def caldeira():
    # A caldeira em primeiro plano é deslocada para a borda da passarela.
    # Assim o caminho à direita e o encontro de (573,373) permanecem visíveis.
    inicio=len(scene._faces)
    for x,y,z,w,d,h,c in [(713,599,22,256,204,58,ferro),
                          (713,598,53,265,209,7,aco),
                          (713,596,59,259,207,8,creme)]:
        box(x,y,z,w,d,h,c,-.27)
    for i in range(4):
        veneziana(618+i*40,653-i*12,37,31,41,8)
    x,y=725,533
    for k in range(8):
        a=tau*k/8
        dx=x+80*cos(a)
        dy=y+48*sin(a)
        cylinder(dx,dy,47,7.25,66,cobre)
        cylinder(dx,dy,62,10,5,latao)
        ring(dx,dy,83,8.5,1.3,ferro,12)
    for z,h,r1,r2,c in [(102,24,76,91,latao),(126,39,91,106,aco),
                          (165,56,106,99,0xc7bba8),(221,37,99,75,creme),
                          (258,13,75,52,0xd0a672),(271,5,52,37,aco)]:
        cylinder(x,y,z,r1,h,c,32,r2)
    for z,r,c in [(123,91,latao),(165,105,ferro),(221,99,zinco),(258,75,latao)]:
        ring(x,y,z,r,3.24,c,32)
    cylinder(x,y,276,27,9,ferro,18)
    cylinder(x,y,285,24,5,zinco,18)
    for j in range(8):
        porca(x+19*cos(j*pi/4),y+11*sin(j*pi/4),290,2)
    curva([(594,542,27),(594,542,105),(612,542,136),(691,542,136)],19,zinco,20)
    flange((627,542,136),(670,542,136),19,ferro)
    for j in range(2):
        curva([(612+j*12,594,34),(612+j*12,594,89),(666,594,89+j*12),
               (674,578,145)],4.13,aco)
    alerta(694,621,34,63,11)
    curva([(640,599,56),(640,599,31),(697,599,31),(697,591,87)],4.35,cobre)
    # Encurtar o vaso vertical e aproximá-lo da câmera sem mover a porta
    # 52 para trás do reservatório em primeiro plano.
    for i in range(inicio,len(scene._faces),40):
        for j in [i,i+12,i+24]:
            x,y,z=struct.unpack_from("<fff",scene._faces,j)
            struct.pack_into("<fff",scene._faces,j,x+2,y+46,z*.51)
    shadow(703,553,.51,155,95,.46)


def fabrica3():
    base(768,640)
    # Piso estampado em torno da torre e tapetes de metal expandido.
    chapa([(106,34),(288,22),(397,291),(191,305)])
    chapa([(-18,154),(54,152),(71,324),(-25,338)],0xc8bba4,.08)
    chapa([(-19,332),(91,314),(89,363),(-11,379)],0xc8bba4,.22)
    chapa([(245,293),(390,265),(436,375),(268,410)],0xc8bba4,.15)
    chapa([(44,320),(263,286),(278,326),(44,373)],0xd9ccb6,.24)
    chapa([(387,234),(515,226),(522,253),(387,271)],0x827774,.07,False)
    chapa([(304,512),(523,464),(624,646),(339,708)],0xc0b798)
    chapa([(625,-21),(849,-21),(847,256),(615,214)])
    chapa([(502,220),(586,203),(632,289),(542,308)],gelo,.56)
    for x in (518,575):
        viga((x,229),(x+37,298),2,aco,.95)
    for q in [
        [(-12,-13),(107,-23),(148,144),(-12,169)],
        [(54,155),(151,140),(192,298),(69,319)],
        [(-12,377),(75,363),(115,648),(-13,682)],
        [(75,363),(246,331),(315,571),(113,619)],
        [(103,618),(315,571),(373,663),(112,700)],
        [(272,409),(441,375),(494,480),(305,523)],
        [(387,263),(503,248),(527,293),(409,318)],
        [(409,318),(529,293),(621,449),(495,480)],
        [(532,295),(823,243),(815,423),(621,452)],
        [(594,238),(687,211),(817,244),(636,287)]]:
        grade(q)
    for x,y,rx,ry in [(177,78,42,25),(320,206,24,9),(363,224,24,11),(392,233,28,18)]:
        shadow(x,y,.32,rx,ry,.48)
    for x in (124,162,201):
        viga((x,366-(x-76)*.2),(x+52,591-(x-124)*.18),2.34,aco,-3.1)
    curva([(-10,577,-25),(87,539,-23),(154,546,-24),(161,573,-14)],8,zinco)
    curva([(210,334,-31),(224,462,-24),(253,524,-12),(198,560,-12)],8.51,zinco)
    for j in range(5):
        x=42*j-27
        curva([(x,352,-112),(x+8,366,-43),(x+37,540,-37),
               (x+98,546,-57),(x+111,544,-155)],7.91,aco)
    for j in range(3):
        y=310+14*j
        curva([(295,y,-116),(330,y,-49),(495,y,-53),(531,y,-109)],6,zinco)
    box(234,7,68,125,33,154,aco)
    veneziana(236,26,54,64,87,11)
    for j in range(3):
        box(184+j*54,24,43,7,5,95,ferro)
    torre()
    bueiro()
    caldeira()
    salvar('fabrica3',768,640)


if __name__=='__main__':
    fabrica3()

