"""ROOM02, área 211 • Banco de itens, cofres e guichê."""
from interior_comum import *


def piso():
    # Pastilhas de louça encerada, com reflexo diagonal das lâmpadas.
    pts=[(-29,252),(225,163),(511,260),(256,386)]
    p=bilinear(pts)
    placa(p,0,0,1,1,-.44,ferro)
    for j in range(12):
        for i in range(11):
            def t(a,b,z):return p((i+a)/11,(j+b)/12,z)
            c=tint(pick([0xefeeb5,0xf5f1bd,0xe5e6b6,0xd8dfaa]),u(.92,1.03))
            placa(t,.016,.016,.968,.968,0,tint(c,.72))
            placa(t,.016,.016,.93,.93,.08,c)
            placa(t,.04,.04,.86,.074,.11,branco)
            tri(t(.18,.16,.12),t(.18,.81,.12),t(.76,.16,.12),tint(c,1.043))
    # Plataforma dianteira preserva o gatilho 51 em toda a extensão.
    pts=[(-21,302),(34,270),(201,344),(144,384)]
    p=bilinear(pts)
    placa(p,0,0,1,1,-.2,aco)
    for i in range(9):
        j=i/9
        placa(p,.04,j+.002,.92,.105,-.15,tint(prata,u(.75,1)))
        roda(p,.12,j+.04,.022,.006,.05,ferro)
    # Capacho original de boas-vindas na diagonal do piso.
    p=bilinear([(128,254),(234,301),(159,334),(50,281)])
    for j,c in enumerate([noite,ouro,0x1d634f,0x2a8368]):
        d=j*.025
        placa(p,d,d,1-2*d,1-2*d,.24+j*.1,c)
    for j in range(19):
        placa(p,.06,.086+j*.046,.88,.008,.56,0x347f64)
    texto(p,"WELCOME",.086,.33,.832,.43,.79,luz)


def cofre():
    a=parede((-8,241),(249,163),280,0xc3d0cb)
    b=parede((249,163),(536,260),348,0x919baa)
    for p,q in [(a,prata),(b,0x899daa)]:
        for j in range(6):
            for i in range(4):
                x,y=i/4,j*58
                placa(p,x,y,.249,57.73,.4,ferro)
                placa(p,x+.002,y+.43,.245,56.8,.7,tint(q,u(.96,1.06)))
                placa(p,x+.002,y+55,.245,1.36,.96,gelo)
                for h in [.023,.23]:ball(*p(x+h,y+4,1.1),1.05,.73,1.14,aco)
        for z,r,c in [(3,3.8,ferro),(9,1.35,ceano),(210,2,prata)]:
            beam(p(0,z,2),p(1,z,2),r,c)
    # Portão blindado com duas vigias oblongas e placa sobre o carril.
    for x,y in [(27,241),(105,218)]:
        for k,(r,c) in enumerate([(15,noite),(13.5,aco),(11.6,prata),(9,ferro),(7,azul)]):
            Y=y+k*1.53
            box(x,Y,162,2*r,2,96,c,-.43)
            for z in (115,209):beam((x,Y,z),(x,Y+1.2,z),r,c,20)
        beam((x-2,y+9,125),(x-2,y+9,201),1,0x61b8be)
    # Escada de serviço e moldura do cofre.
    for x in (263,292):
        y=179+.34*(x-263)
        beam((x,y,0),(x,y,270),2.23,aco)
        for z in (12,102,187,246):beam((x,y-8,z),(x,y,z),2,ferro)
    for j in range(11):beam((263,179,10+22*j),(292,189,10+22*j),1.52,prata)
    p=fachada(309,47,126,121,188,43)
    quadro(p,.021,[ferro,prata,aco,0x9ca7ac])
    for t in (.17,.78):
        placa(p,.81,t,.22,.084,3.7,prata)
        placa(p,.91,t-.031,.062,.15,4.4,aco)
        roda(p,.935,t+.04,.025,.024,5,ferro)
    for j in range(3):placa(p,.06,.16+j*.08,.17,.026,2.36,ferro)
    # Volante de aço polido sobre placa escovada, com quatro raios.
    for r,d,c in [(.277,5,ferro),(.257,6,prata),(.23,7,aco),(.216,8,ferro)]:
        roda(p,.4,.53,r,r*1.1,d,c,44)
    for a in range(4):
        t=tau*a/4+.57
        percurso(p,[(.4,.53),(.4+.217*cos(t),.53+.244*sin(t))],2.1,prata,12)
    for j in range(45):
        def q(i):return p(.4+.215*cos(i*tau/45),.53+.246*sin(i*tau/45),15)
        beam(q(j),q(j+1),3.75,prata if j>24 else aco,8)
    for r,d,c in [(.102,14,prata),(.071,16,ferro),(.041,19,aco)]:
        roda(p,.4,.53,r,r*1.1,d,c)
    # Passagem lateral, calhas e tubulações de alimentação.
    p=fachada(465,143,45,99,122,13)
    quadro(p,.041,[noite,prata,ferro,0x536976])
    placa(p,.17,.49,.063,.146,4,ouro)
    for x in (465,472):
        tubo([(x,249,322),(x,249,220),(484,254,219),(519,266,220)],2.2,aco)


def guiche():
    # Balcão alinhado acima das células 81. O painel permanece atrás da faixa de uso.
    pts=[(181,173),(449,262),(422,280),(153,191)]
    tabua(pts,0,35,ferro)
    tabua(pts,35,5,aco)
    tabua(pts,40,2,prata)
    def p(x,z,d=0):return x,191+(x-153)*.331+d,z
    for a,c in [(4,noite),(31,ouro),(36,ferro)]:
        beam(p(154,a,1),p(421,a,1),1.65,c)
    for k in range(6):
        x=161+k*42
        placa(p,x,8,40,19,1,azul)
        placa(p,x,25,40,2,1.5,menta)
        for j in range(3):placa(p,x+3+12*j,12,10,9,1.5,0x306986)
    for x in (161,415):
        y=190+(x-153)*.33
        chanfro(x,y-5,0,35,24,66,3.3,ferro)
        for d in (-8,8):box(x+d,y-5,70,7,20,9,aco)
        for z in (9,54):box(x,y+6.8,z,28,1.6,2,prata)
    for z in (20,29):
        beam((174,192,z),(230,210,z),2.7,aco)
        beam((174,192,z),(181,194,z),4.7,prata)
    # Placa de atendimento no balcão.
    l=fachada(241,179,40,14,58,13)
    placa(l,0,0,1,1,0,branco)
    texto(l,'BANCO',.075,.22,.84,.56,.71,azul)
    # Terminal da caixa com aparelho de teclas e dois rolos de leitura.
    x,y=427,252
    chanfro(x,y,42,26,21,92,3,ferro)
    for h in (62,125):
        for dx in (-8,8):
            beam((x+dx,y+6,h),(x+dx,y+13,h),7,prata,16)
            beam((x+dx,y+13,h),(x+dx,y+14,h),4.9,aco,12)
    box(x,y+10,92,30,9,33,prata,.35)
    box(x,y+16,92,26,3,27,noite,.35)
    box(x-5,y+18,92,9,1,22,menta,.35)
    for i in range(3):
        for j in range(4):box(x+1+i*3.5,y+19+.65*i,85+j*5,2.62,1.3,3.4,ceano if i==2 else gelo)
    # Flor de mesa.
    cylinder(373,251,42,5.8,19,azul,14,top=7)
    for i in range(6):
        a=i*tau/6
        q=(373+9*cos(a),251+3*sin(a),u(68,82))
        beam((373,251,58),q,.47,menta)
        for k in range(6):
            b=k*tau/6
            ball(q[0]+2*cos(b),q[1],q[2]+2*sin(b),1.58,.97,1.6,ouro if i%2 else laca,7,4)
        ball(q[0],q[1]+1,q[2],1.47,1.11,1.42,branco)
    for j in range(8):shadow(192+31*j,205+10*j,.35,32,9,.26)


def espera():
    # Vaso de dracena, banco de assentos de vinil e cesto.
    x,y=28,240
    shadow(x,y,.18,25,12,.55)
    vaso(x,y,0,18)
    for j in range(3):
        a,b,z=22+j*7,238+3*j,105+j*28
        beam((x,y,17),(a,b,z),1.52,terra,7)
        folhagem(a,b,z,29)
    cylinder(393,295,0,17,47,noite,22,top=19)
    for z in (4,42,46):ring(393,295,z,18.2,1.25,prata)
    cylinder(393,295,47,18.8,1.67,prata,20)
    cylinder(393,295,49,14,.7,aco,20)
    for x,y in [(240,374),(322,338)]:
        for k in (-1,1):
            a,b=x+11*k,y+5.6*k
            cylinder(a,b,0,2.8,1.6,ferro)
            cylinder(a,b,1.6,1.55,14,aco)
    for k in range(6):
        x,y=235+k*17,375-k*7.6
        shadow(x,y,.22,21,8,.33)
        pts=[(x-21,y-2),(x-4,y-9.6),(x+21,y+2),(x+4,y+9.6)]
        tabua(pts,11,8,0x377445)
        tabua(pts,19,2,0x82ba3c)
        p=bilinear(pts)
        placa(p,.1,.05,.80,.9,21.26,0x76b443)
        for j in (.04,.96):beam(p(j,0,21),p(j,1,21),.53,0x316f44)
        for j in (0,1):beam(p(0,j,16),p(1,j,16),.65,luz)


def montar():
    inicio(211,512,384)
    piso()
    cofre()
    guiche()
    espera()
    salvar("interior02",512,384)


if __name__=='__main__':
    montar()
