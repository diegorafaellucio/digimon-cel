"""ROOM13, área 208 • Recepção da arena e escada das arquibancadas."""
from interior_comum import *
import struct


def luz_piso(x,y):
    # Reflexos sobre a chapa de aço sob os letreiros, spots e vão azul.
    c=mix(0x283341,0x647886,max(0,1-hypot((x-314)/373,(y-304)/415)))
    for a,b,w,h,k in [(328,380,187,126,0x9eaab1),(147,213,64,81,0x7bffff),
                      (380,248,141,79,0xffbd76),(409,254,91,42,0xffde95),
                      (158,558,143,62,0xd49957),(92,473,67,52,0xef9342),(313,548,65,47,0xef9342),(245,88,73,120,0xad7856)]:
        q=max(0,1-hypot((x-a)/w,(y-b)/h))
        if q:c=mix(c,k,q**1.3)
    return c


def piso():
    # Bordas do piso cortadas nas mesmas diagonais da grade do ginásio.
    def p(x,y):
        return x,y+.115*x+y*.00041*x
    limites=(lambda x,y:646-y*.21-x,lambda x,y:x+.894*y-304,
             lambda x,y:472+.34*x-y,lambda x,y:y-54-.163*x)
    def dentro(x,y):
        return all(b(x,y)>=0 for b in limites)
    def recortar(pts):
        for b in limites:
            novo=[]
            for j,(x,y) in enumerate(pts):
                a,c=pts[j-1]
                q,r=b(x,y),b(a,c)
                if (q<0)!=(r<0):
                    t=r/(r-q)
                    novo.append((a+t*(x-a),c+t*(y-c)))
                if q>=0:novo.append((x,y))
            pts=novo
        return pts
    for k in range(4):
        for j in range(-1,5):
            for i in range(31):
                for t in range(29):
                    a=130*j+42+i*4.2-k*46-46*t/29
                    b=k*106+71+t*106/29
                    x,y=p(a,b)
                    if any(b(x,y)<-10 for b in limites):continue
                    pts=[p(a+4.22*s-46*v/29,b+v*106.3/29)for s,v in [(0,0),(1,0),(1,1),(0,1)]]
                    if not all(dentro(*q) for q in pts):pts=recortar(pts)
                    cor=tint(luz_piso(x,y),u(.978,1.027))
                    for k1 in range(2,len(pts)):
                        tri((*pts[0],0),(*pts[k1-1],0),(*pts[k1],0),cor)
    # As chapas continuam por baixo dos trechos laterais e da escada.
    chao=[(-17,457),(-17,341),(247,67),(613,125),(568,362),(506,635)]
    for j in range(6):tri((286,279,-.23),(*chao[j-1],-.23),(*chao[j],-.23),ferro)
    # Juntas contínuas e dupla fileira de rebites de cabeça plana.
    for k in range(5):
        for j in range(-1,6):
            for direcao in (0,1):
                if k==4 and direcao:continue
                def q(d,m=0):
                    a=130*j+42-k*46+(130*d if not direcao else m-46*d)
                    b=k*106+71+(106*d if direcao else m)
                    return p(a,b)
                for n in range(12):
                    a,b=q(n/12),q((n+1)/12)
                    if not (dentro(*a)and dentro(*b)):continue
                    beam((*a,.18),(*b,.18),.51,noite,5)
                    for s in [-1,1]:
                        x,y=q((n+.47)/12,s*2.45)
                        cylinder(x,y,.21,.95,.19,noite,7)
                        cylinder(x,y,.42,.74,.12,prata if s==1 else aco,6)
    # Tatame da entrada, pictograma de combate amarelo e azul.
    pts=[(113,507),(288,564),(266,625),(77,558)]
    tabua(pts,-1.1,1.28,aco)
    p=bilinear([(88,563),(249,619),(186,734),(17,664)])
    placa(p,0,0,1,1,.12,noite)
    placa(p,.012,.016,.976,.97,.21,prata)
    for j in range(65):placa(p,.032,.04+.92*j/65,.935,.92/65+.0006,.25,mix(luz,laca,j/64))
    for d in (1,-1):
        def q(a,b,z):return p(.5+a*d,b,z)
        roda(q,.136,.76,.086,.12,.34,0x1f3bb5)
        for tramo in [[(.104,.62),(.167,.35),(.32,.13)],[(.165,.35),(.09,.09)],
                        [(.106,.56),(.019,.47),(.045,.39)]]:
            for (a,b),(c,d1) in zip(tramo,tramo[1:]):
                r=hypot(a-c,b-d1)
                dx,dy=.049*(b-d1)/r,.062*(c-a)/r
                quad(q(a+dx,b+dy,.42),q(a-dx,b-dy,.42),q(c-dx,d1-dy,.42),q(c+dx,d1+dy,.42),0x1f3bb5)
            roda(q,*tramo[1],.05,.062,.41,0x1f3bb5)
    # Seta para a arquibancada. Faixas achatadas, sem ressalto nos pés.
    q=bilinear([(393,262),(433,307),(471,280),(436,248)])
    for j in range(4):
        x=j/4
        placa(q,x,0,.25,.62,.61,luz)
        placa(q,x,.116,.02,.48,.72,laca)
    tri(q(-.16,.62,.68),q(1.16,.62,.68),q(.5,1.15,.68),luz)
    def placa_seta(a,b,z):return q(a,.61-b,z)
    texto(placa_seta,'GUEST',.058,.11,.884,.44,.91,azul)


def alambrado():
    # Dois panos separados pelo acesso ao minijogo. O ponto 51
    # permanece livre inclusive junto ao pilar no canto da porta.
    for x,y,a,b in [((-9),338,105,226),(163,166,267,63)]:
        p=parede((x,y),(a,b),481,noite)
        for j in range(54):
            for i in range(13):
                for d in (-1,1):
                    xa,xb=(i+(d==1))/13,(i+(d==-1))/13
                    beam(p(xa,j*8,1.45),p(xb,j*8+8,1.45),.41,aco if d==1 else ferro,4)
        for altura in (5,151,348):beam(p(0,altura,2),p(1,altura,2),3.4,ferro,7)
        for t in (0,1):
            beam(p(t,0,2),p(t,441,2),5.7,ferro)
            for h in (2,144,185,286):porca(*p(t,h,6),1.6,prata)
    for i in range(21):
        a=i/21
        x=106+57*a
        cor=mix(0x1166ac,0xa0ffff,1-abs(a-.47)*1.91)
        quad((x,217-.96*(x-106),0),(x+2.72,214.38-.96*(x-106),0),
             (x+2.72,214.38-.96*(x-106),215),(x,217-.96*(x-106),215),cor)
    p=fachada(109,60,53,63,226,-41)
    quadro(p,.034,[preto,0xde31af,0x3564c9])
    texto(p,'ICE',.17,.159,.66,.28,3,0x70fff7)
    texto(p,'GAME',.092,.54,.81,.29,3,branco)
    for j in range(6):
        t=.13+.148*j
        roda(p,t,.925,.013,.013,4,ceano)
    # Caixa vermelha para consulta lateral na célula 82.
    x,y=41,304
    for dx in (-24,24):
        for k in (-1,1):beam((x+dx,y+k*13,0),(x+dx*.87,y+k*12,31),2.1,terra)
    chanfro(x,y,30,58,34,5,3,pinho)
    chanfro(x,y,35,49,25,55,4,vinho)
    chanfro(x,y,36,47,29,53,3.3,laca)
    p=fachada(29,236,31,29,120,-5)
    quadro(p,.055,[vinho,luz,noite,ceano])
    placa(p,.25,.22,.5,.14,2,branco)
    for i in range(3):porca(x-4+i*9,y+15,43,1.91,ouro)
    for i in range(5):placa(p,.19,.53+.05*i,.52-.077*i,.019,2.4,azul)
    shadow(x,y,.71,42,14,.44)


def fundo():
    # Entrada reservada aos competidores. Cortina azul em quatro gomos.
    p=parede((249,75),(346,91),199,0x342d3f)
    for i in range(11):
        placa(p,i/11,2,.091,50,.5,tint(0xd8b99c,1-.071*i))
    for i in range(4):
        x=241+25*i
        q=fachada(x,-12+i*2,24.95,48,148,2)
        placa(q,0,0,1,1,0,tint(0x284397,u(.81,1.23)))
        placa(q,.04,.92,.92,.032,.32,ouro)
    p=fachada(245,5,92,25,138,5)
    # Traços da inscrição ひかえ na cortina de vestiário.
    def letra(i,tracos):
        def q(x,y,z):return p((i+x)*.333,y,z)
        for pts in tracos:percurso(q,pts,1.13,creme,3)
    letra(0,[[(.03,.23),(.32,.19),(.15,.46),(.15,.70),(.28,.87),(.51,.87),(.65,.67),(.7,.2),(.91,.46)]])
    letra(1,[[(.03,.39),(.51,.31),(.59,.42),(.49,.92),(.33,.78)],[(.39,.03),(.09,.97)],[(.72,.21),(.91,.52)]])
    letra(2,[[(.33,.09),(.66,.21)],[(.18,.42),(.72,.35),(.13,.94),(.44,.64),(.58,.65),(.67,.89),(.92,.86)]])
    # Parede do quadro de partidas.
    p=parede((350,113),(655,166),326,0x684735)
    for i in range(11):
        placa(p,i/11,0,.09,310,.35,tint(0x835137,u(.81,1.18)))
        placa(p,i/11,0,.0064,310,.53,cobre)
    for x,y in [(352,115),(511,142)]:
        beam((x,y,0),(x,y,280),6,ferro)
        for z in [4,77,203]:ring(x,y,z,6.3,1,aco)
    p=fachada(370,-33,139,106,207,17)
    quadro(p,.023,[noite,aco,cobre,preto])
    for j in range(15):
        h=.11+j*.053
        for i in range(7):
            a=.087+i*.12
            c=pick([0xf0982f,0xffc44a,0xf5a539])
            placa(p,a,h,.114,.049,1.55,0x7a431e)
            if (j+3*i)%9==4:placa(p,a,h,.114,.049,1.86,luz)
            else:
                for z in range(5):
                    for t in range(3):
                        if rng.random()<.53:placa(p,a+.009+z*.02,h+.007+t*.013,.014,.008,1.87,c)
    # Mangueira enrolada e abrigo pintado, sem invadir a faixa de entrada.
    chanfro(217,120,0,26,18,72,3,laca)
    box(217,130,52,26,1,25,vinho)
    for x in (213,226):
        beam((x,128,55),(x,132,55),5,branco,12)
        beam((x,132,55),(x+1.5,132.3,59),.61,noite)
        cylinder(x,101,72,2.71,145,ferro)
    cylinder(207,131,0,7.5,43,laca,16)
    for z in (1,34,41):ring(207,131,z,7.6,1.12,ferro)
    tubo([(207,131,43),(201,131,52),(195,130,49),(196,128,24)],1.23,preto)


def escada():
    # Escada helicoidal. A borda baixa começa atrás da fileira de
    # células 53. As profundidades de cada degrau acompanham a curva.
    shadow(544,266,.57,49,18,.61)
    for x,y in [(633,177),(643,151)]:
        cylinder(x,y,0,6.4,377,ferro,12)
        for z in range(0,390,40):ring(x,y,z+2,6.51,1,aco)
    for i in range(16):
        t=min(1,i/6)
        a=-.54+t*.65
        x=539+34*t
        y=240-6.5*i
        z=i*14
        def q(dx,dy,h=0):return (x+cos(a)*dx-1.67*sin(a)*dy,y+.6*sin(a)*dx+cos(a)*dy,z+h)
        pts=[q(k,j)[:2]for k,j in [(-57,-9),(56,-9),(56,9),(-57,9)]]
        tabua(pts,z,11.5,ferro)
        tabua(pts,z+11.5,2.6,tint(0xba7842,u(.81,1.11)))
        beam(q(-57,9,13.7),q(56,9,13.7),.89,ouro)
        for i1 in (-49,-46,44,47):cylinder(*q(i1,6,14.1),1.1,.39,aco,7)
        if i%3==0:beam(q(57,0,13),q(67,0,58),1.72,prata,7)
        if i:beam(anterior,q(67,0,58),2.4,aco,8)
        anterior=q(67,0,58)
    cylinder(543,310,0,15,36,terra,18)
    for z in (4,34):ring(543,310,z,15.7,1.51,ouro)
    cylinder(543,310,35,13,1.4,cafe,18)
    cylinder(543,310,36,3.5,10,ferro,12)


def recepcao():
    # Balcão chanfrado, sobre a borda da região de conversa do MAP.
    q=[(347,154),(456,181),(449,214),(340,190)]
    tabua(q,1,37,ferro)
    p=fachada(337,163,110,25,42,24)
    quadro(p,.042,[cobre,ferro,noite])
    for i in range(26):
        for j in range(4):
            roda(p,.067+i*.034,.172+j*.192,.009,.043,1.03,aco,6)
    for a,b in [(338,185),(386,202),(444,208)]:cylinder(a,b,0,4.6,41,terra,8)
    pts=[(349,144),(472,178),(459,217),(336,191)]
    tabua(pts,36,6.32,pinho)
    tabua(pts,42.32,3.2,0xbd8656)
    beam((329,191,44),(459,217,44),1.29,ouro)
    for j in range(4):
        a,b=pts[j]
        x,y=a+(397-a)*.093,b+(181-b)*.22
        cylinder(x,y,45.6,3,1,aco,8)
        cylinder(x,y,46.8,1.34,.1,prata,8)
    # Prancheta e fichas soltas.
    for i in range(4):box(356+i,171+i,46+i*.42,24,13,.43,branco,.24-i*.19)
    box(396,193,46.5,28,21,2,terra,.31)
    box(396,193,47.71,23,18,.44,branco,.31)
    box(401,184,48.6,10,2,1.6,aco,.31)
    for j in range(5):box(397-.5*j,189+2*j,48,13,.44,.36,azul,.31)
    beam((408,201,49),(413,188,49),.86,noite)
    # Telefone de disco, cordão espiralado e assento tubular.
    chanfro(446,174,46,31,19,13,3,prata)
    cylinder(446,174,59,8,1,preto)
    for j in range(10):
        a=j*tau/10
        cylinder(446+5*cos(a),174+3*sin(a),60,.98,.32,branco,7)
    tubo([(432,170,62),(433,170,69),(455,170,69),(456,170,62)],3.3,noite)
    for j in range(31):
        def fio(i):return 458+2*sin(i*1.35),183+.44*i,63+2*cos(i*1.35)
        beam(fio(j),fio(j+1),.79,ferro,6)
    for j in range(4):
        x=424+11*j
        tubo([(x,157,6),(x,148,67),(x+3,146,78),(x+6,146,67),(x+8,157,9)],3.18,ferro)
    # Letreiro de lâmpadas 受付.
    cylinder(466,215,0,11,15,ferro,10,top=7)
    cylinder(466,215,14,3,75,aco)
    p=fachada(435,136,60,31,108,7)
    quadro(p,.042,[ferro,cobre,noite])
    letras_jp=[
        [(0,1),(5,0)],[(1,2),(1,3)],[(3,2),(3,3)],[(5,1),(4,3)],
        [(0,5),(0,4),(5,4),(5,5)],[(1,6),(4,6),(2,8),(0,9)],[(1,6),(5,9)],
        [(8,0),(6,4)],[(7,3),(7,9)],[(8,3),(12,3)],[(11,0),(11,9),(10,9)],[(8,4),(9,6)]]
    for trilho in letras_jp:
        for (a,b),(c,d) in zip(trilho,trilho[1:]):
            n=max(abs(c-a),abs(d-b))*2
            for i in range(n+1):
                x=.144+.06*(a+(c-a)*i/n)
                y=.162+.073*(b+(d-b)*i/n)
                roda(p,x,y,.014,.025,1.62,luz,6)
    for j in range(4):shadow(347+31*j,195+j*6,.49,25,10,.35)
    for i in (0,1):
        for j in (0,1):porca(355+89*i,159+18*i+14*j,46,1.95,ouro)


def espetos():
    # Os dois emblemas de carne repousam nas lacunas que ladeiam a saída
    # 52. O jogador precisa continuar visível sob sua projeção na arena.
    for x,y,g in [(95,493,-.22),(318,563,-.045)]:
        shadow(x+7,y,.84,31,12,.55)
        cylinder(x,y,0,16.2,33,terra,22,top=20.5)
        cylinder(x,y,3,17.5,26,pinho,22,top=20.7)
        for z,r in [(3,16.9),(26,20),(32,20.6)]:
            ring(x,y,z,r,1.94,ouro,22)
            ring(x,y,z-1.92,r,1.26,ferro,22)
        cylinder(x,y,33,19,1.9,cafe,22)
        for t in range(19):
            a=t*tau/19
            ball(x+13*cos(a),y+7.8*sin(a),35,3.1,2.2,2.9,pick([noite,cobre,laca,ouro]),6,4)
        def eixo(z):
            return x+g*(z-32),y,z
        beam(eixo(32),eixo(49),4.45,creme,13)
        ini=len(scene._faces)
        beam(eixo(49),eixo(157),4.45,creme,13)
        for i in (-1,1):
            a,b,z=eixo(158)
            ball(a+4*i,b,z,6.5,4.3,7.3,branco,12,7)
        # Carne assada de contorno irregular e fatias atravessadas pelo osso.
        def q(i,z,r):
            a=i*tau/26
            d=r*(1+.065*cos(3*a+z*.02)+.042*cos(5*a+z*.08))
            return x+g*(z-32)+d*cos(a),y+d*.6*sin(a),z+3.3*cos(a)
        bordas=[(49,5),(52,11),(56,16),(62,18),(70,19),(73,17),(76,20),(86,20),(89,18),
                (92,19.6),(97,20.5),(101,18),(104,20),(113,21.5),(121,22.4),(126,19),(130,12),(131,6)]
        for k,((z,r),(m,l)) in enumerate(zip(bordas,bordas[1:])):
            for i in range(26):
                c=0xdc5826
                if k in [4,7,10]:c=0x8f341c
                if k in [5,8,11,15]:c=0xffaa55
                if k in [0,1,16]:c=0x9b401d
                if i<13 and i%6==1:c=mix(c,0xffc575,.33)
                quad(q(i,z,r),q(i+1,z,r),q(i+1,m,l),q(i,m,l),tint(c,u(.84,1.15)))
        for _ in range(49):
            i=rng.randrange(13)
            j=rng.randrange(3,14)
            z,r=bordas[j]
            a,b,h=q(i,z,r+.46)
            ball(a,b,h,.87,.74,1.22,pick([luz,ouro,cobre,vinho]),6,4)
        # Com a câmera fixa basta reservar uma faixa estreita de profundidade
        # acima do chão. Conserva a perspectiva das faces sem encobrir o ator
        # nas células livres atrás dos pedestais, inclusive a aparição zero.
        for offset in range(ini,len(scene._faces),40):
            for d in (0,12,24):
                a,b,h=struct.unpack_from('<3f',scene._faces,offset+d)
                z=1.46+h*.0208
                struct.pack_into('<3f',scene._faces,offset+d,a,b+.8*(z-h),z)


def montar():
    inicio(208,640,768)
    piso()
    fundo()
    alambrado()
    escada()
    recepcao()
    espetos()
    salvar("interior13",640,768)


if __name__=='__main__':
    montar()
