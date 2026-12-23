"""FRZL07 (94), o iglu de Frigimon junto ao mar congelado."""
from gelo6 import *


def pinheiro(x,y,s,z=0):
    # Os ramos mais antigos e escuros aparecem sob cada saia de neve.
    shadow(x,y,z+.04,48*s,19*s,.52)
    cylinder(x,y,z,8*s,92*s,0x563f3c,9,3*s)
    for j in range(6):
        raio=(48-6.25*j)*s
        altura=z+(45+22*j)*s
        n=12-j
        for i in range(n):
            a=tau*(i+u(-.19,.19))/n+j*.618
            d=raio*u(.79,1.15)
            def q(t,b,h):
                return (x+d*t*cos(a)-d*b*sin(a),y+.6*d*(t*sin(a)+b*cos(a)),
                        altura-27*t*s+h*s)
            for k in [-1,1]:
                tri(q(0,0,11),q(1.14,0,-1),q(.77,k*.45,0),pick([0x164450,0x1b4a55,0x23564e]))
                for m in range(6):
                    t=.26+.125*m
                    tri(q(t,0,3),q(t+.23,0,-2),q(t+.22,k*(.52-.27*t),-5),
                        pick([0x3d7385,0x255761,0x35767c]))
                cor=pick([0xa7cbea,0xd2e6fa,0xe5effc,0x8db9dc])
                quad(q(0,0,16),q(.68,.38*k,7),q(1.03,0,2),q(.64,0,14),cor)
                tri(q(.68,.38*k,7),q(1.03,0,2),q(.85,.2*k,-2),gelo)
            if i%4==0:cristal(*q(.84,.11,2),u(7,18)*s,1.61*s)
    tufo(x,y,z+5*s,29*s,15*s,7*s)
    tufo(x,y,z+157*s,12*s,7*s,14*s)


def iglu():
    # Domo com blocos intercalados. O arco de entrada avança para sul,
    # antes das células 52. A sombra fria é mais intensa no vão interno.
    def domo(t,w,r=1):
        return (335+114*r*cos(w)*cos(t),55+69*r*cos(w)*sin(t),14+126*r*sin(w))
    for j in range(7):
        n=23-2*j
        for i in range(n):
            t=tau*(i+.5*(j%2))/n
            a,b=tau*(j/28),tau*((j+1)/28)
            v=t+tau/n
            cor=pick([0xb4daf0,0xd8eff9,0xa2cde6,0xcbe7f0])
            for k in range(3):
                l,m=t+k*tau/n/3,t+(k+1)*tau/n/3
                quad(domo(l,a),domo(m,a),domo(m,b),domo(l,b),0x7299bc)
            base=[domo(t,a),domo(v,a),domo(v,b),domo(t,b)]
            tampa=[domo(t+.008,a+.006,1.014),domo(v-.008,a+.006,1.014),
                   domo(v-.008,b-.006,1.014),domo(t+.008,b-.006,1.014)]
            faixa(base,tampa,0x95c5e6)
            quad(*tampa,cor)
    for i in range(16):
        t=tau*i/16
        tufo(335+110*cos(t),55+70*sin(t),13,u(13,33),u(11,26),u(12,23))
    def aro(t,r,frente):
        return 317+r*cos(t),164-frente,40+r*sin(t)
    for i in range(21):
        t,v=i*pi/21,(i+1)*pi/21
        cor=pick([0xc8deed,0xdbeffc,0xbadef1])
        quad(aro(t,55,0),aro(v,55,0),aro(v,55,93),aro(t,55,93),cor)
        quad(aro(t,55,0),aro(v,55,0),aro(v,39,0),aro(t,39,0),0xb8d8ed)
        quad(aro(t,39,0),aro(v,39,0),aro(v,39,35),aro(t,39,35),0x487595)
        tri(aro(t,39,1),aro(v,39,1),(317,163,40),0x193a58)
        if i%3==1:cristal(*aro(v,40,-.41),u(4,12),1.76)
    box(317,162,21,79,1,39,0x224768)
    for lado in [-1,1]:
        box(317+lado*47,141,24,16,46,36,0xbad9e9)
        for i in range(2):
            box(317+lado*47,164,14+i*18,17,1.7,17,neve)
    for j in range(5):
        box(317,147+j*3,1.8,81-2*j,4,2.1,mix(0x294862,0x659cb1,j/4))
    # Poste com cesto invertido e alça de ferro coberta de geada.
    x,y=414,150
    cylinder(x,y,2,4,61,0x5c3e38,10)
    cylinder(x,y,53,22,38,0x80503a,16,15)
    for j in range(16):
        t=j*tau/16
        beam((x+21*cos(t),y+13*sin(t),55),(x+15*cos(t),y+9*sin(t),90),2.1,
             tint(cobre,u(.79,1.23)),6)
    for h,r in [(53,23),(60,21),(83,17),(90,16)]:ring(x,y,h,r,1.43,ferro)
    for i in range(16):
        def alca(t):return x+22*cos(t),y+4+11*sin(t),62-27*sin(t)
        beam(alca(i*pi/16),alca((i+1)*pi/16),1.27,ferro,6)
    tufo(x,y,90,15,9,7)
    tufo(x,y,3,12,6,7)
    for i in range(6):tufo(173+i*16,96+u(-6,6),2,18,11,15)


def enseada():
    oceano(896,195)
    costa=[(332,23),(437,44),(492,62),(565,86),(627,74),(660,52),(709,57),(771,56),
           (799,65),(844,51),(914,54)]
    placas([(-54,-47),(310,-47)]+costa+[(944,554),(-54,554)],
           lambda x,y:mix(0x6086a4,0xd3e7ed,.5+.3*frio(x,y)+.12*sin(.016*x-.012*y)),16,.3)
    litoral(costa)
    agrupamento(614,61,.97,-7,.15)
    agrupamento(501,49,.91,-9,.49)
    banco([(-35,-33),(409,-33),(452,34),(419,90),(378,129),(341,133),(259,134),
           (207,152),(154,175),(94,211),(11,235),(-35,251)],11)
    banco([(-46,324),(31,347),(70,392),(137,425),(185,448),(233,460),(298,531),(-36,536)],17)
    banco([(934,208),(863,238),(777,262),(719,300),(654,362),(634,398),
           (676,469),(711,549),(958,579)],25)
    iglu()
    for x,y,s in [(3,142,1.16),(85,104,1.07),(188,36,1.13),(64,186,.96),
                  (141,147,.77),(15,217,1.03),(30,479,1.17),(103,509,.86),
                  (145,579,.77),(55,561,1.24),(818,388,.86),(765,412,1.15),
                  (728,452,.96)]:
        pinheiro(*p(x,y,22)[:2],s,22)
    for x,y,s in [(206,119,.4),(845,454,1.16),(865,376,.72)]:
        arvore(*p(x,y,23)[:2],s,.1,23)
    for x,y,s in [(204,112,.83),(846,430,1.28)]:
        for i in range(6):
            a=.92*i
            tufo(x+s*23*cos(a),y+13*s*sin(a),56,11*s,7*s,12*s)
    rastro([(448,524),(417,406),(332,305),(299,216),(318,161)])
    rastro([(801,159),(684,181),(560,241),(429,357)],.72)


if __name__=="__main__":
    iniciar(7)
    enseada()
    salvar('gelo7',896,512)
