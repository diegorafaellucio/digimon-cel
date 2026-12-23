"""GIAS00 · Estrada do litoral. Ferramentas de paisagem para a Grande Savana."""
from fabrica6 import *
from fabrica8 import motor, roldana
from savana1 import macico, brita, barra, arenito
from savana5 import acacia, pedra, relva
from gramado import grass, flowers
from arvores import bush

rng=Random(695962)
u,pick=rng.uniform,rng.choice
ferrugem=0x9f5031
terra=0xae7443
bronze=0xd88a45


def estrada(*vias):
    trechos=[]
    for r,forca,pontos in vias:
        for (x,y),(a,b) in zip(pontos,pontos[1:]):
            dx,dy=a-x,b-y
            trechos.append((x,y,dx,dy,1/(dx*dx+dy*dy),1/r,forca))
    def trilha(x,y):
        d=0
        for a,b,c,h,n,r,f in trechos:
            t=min(1,max(0,((x-a)*c+(y-b)*h)*n))
            d=max(d,f*(1-r*hypot(x-a-c*t,y-b-h*t)))
        return max(0,min(1,d+.08*cos(.054*x+.036*y)+.08*sin(.021*x-.124*y)))
    return trilha


def talude(*pedras):
    for x,y,rx,ry,h in pedras:
        macico(x,y,rx,ry,h)
        for _ in range(6):
            a=u(.22,pi-.18)
            ax=x+cos(a)*rx*1.08
            by=y+sin(a)*ry*1.08
            brita(ax,by,u(.04,.22)*min(48,rx))
            for k in range(4):
                grass(ax+u(-8,8),by+u(-4,4),u(.95,1.81),u(.8,1),.26)


def cano(pts,r,c=0x815548):
    cabo(pts,r,c,15)
    for a,b in zip(pts,pts[1:]):
        if hypot(hypot(a[0]-b[0],a[1]-b[1]),a[2]-b[2])>r*2.3:
            flange(meio(a,b,.18),meio(a,b,.28),r,zinco)
            flange(meio(a,b,.8),meio(a,b,.85),r,cobre)


def boca(a,b,r,c=ferro):
    beam(a,b,r,c,19)
    flange(meio(a,b,.72),b,r,zinco)
    beam(b,meio(a,b,1.015),r*.87,breu,19)


def ceu(w,h,horizonte):
    # O horizonte e as marolas ficam sob o patamar de terra firme.
    def faixa(y,y2,c,z=-8,x=-10,b=None):
        b=b if b is not None else w+10
        quad((x,y+.8*z,z),(b,y+.8*z,z),(b,y2+.8*z,z),(x,y2+.8*z,z),c)
    a=horizonte
    for y in range(-8,h+8,5):
        if y<a:
            c=mix(0x408bd5,0xd7f0f0,max(0,y/a))
        else:
            c=mix(0x168790,0x3383bd,min(1,(y-a)/125))
        faixa(y,y+5,c)
    faixa(a,a+1,0xbff3ed,-7)
    for j in range(max(4,w//92)):
        x,y=u(-12,w),u(6,a*.8)
        for _ in range(11):
            r=u(11,55)
            ball(x+u(-83,83),y-4-u(0,7),-5,r,1+r*u(.051,.15),.59,pick([0xd6f3ff,0xfffbdf,0xfffee9]),11,4)
    for _ in range(w//65):
        x,y=u(0,w),u(0,a)
        for k in (-1,1):
            tri((x,y,-4),(x+4*k,y-u(1.5,3),-4),(x+1*k,y-1.79,-4),0x486077)
    for i in range(w*min(310,h)//104):
        x,y=u(-5,w),u(a+2,a+285)
        faixa(y,y+u(.21,1.21),pick([0x56c4ca,0x68bfde,0x20709a,0xa6e7dc]),-7,x,x+u(2,22))


def morros(w,y,inicio=-20):
    for i,c in enumerate([0x639d90,0x6ca15b,0x94b949]):
        ant=[]
        for x in range(inicio,w+22,11):
            b=y+9*i-9*sin(x*.025+i)-12*cos(x*.011-i)+u(-1.76,1.76)
            atual=[(x,b+d,-4+i*.5) for d in (0,90)]
            if ant:quad(*ant,*atual[::-1],tint(c,u(.98,1.02)))
            ant=atual


def placa_eletronica():
    x,y=750,277
    roldana(x,y,0,18,6,ferro)
    tubo(x,y,7,7,48,zinco)
    box(x,y,94,113,9,121,ferro)
    p=lambda a,b,z:(x-55+a,y+5+z,153-b)
    metal(p,0,0,110,118,0,zinco)
    metal(p,2,2,106,114,1,ferro)
    placa(p,5,6,100,106,breu,2)
    # Tipografia de matriz pontilhada do painel do disco, em três destinos.
    abc={'A':'25755','C':'34443','E':'74647','F':'74644','I':'72227',
         'L':'44447','M':'57755','N':'57555','O':'75557','R':'65765',
         'S':'74217','T':'72222','W':'55575','Y':'55222','H':'55755',
         '.':'00002','U':'55557'}
    def texto(s,b):
        for k,l in enumerate(s):
            if l not in abc:continue
            for j,n in enumerate(abc[l]):
                for i in range(3):
                    if int(n)&(4>>i):placa(p,9+(k*4+i)*1.86,b+j*2.53,1.73,2.29,ouro,2.1)
    for j,(s,b) in enumerate((('FACTORIAL',11),('TOWN',27),('MT.INFINITY',54),('MT.TRASH',87))):
        texto(s,b)
        if not j:continue
        y0=[0,25,60,94][j]
        x0=[0,93,98,92][j]
        dx,dy=[(0,0),(0,-1),(0,1),(1,0)][j]
        def q(t,d):return p(x0+dx*t-dy*d,y0+dy*t+dx*d,2.2)
        tri(q(9,0),q(-1,7),q(-1,-7),menta)
        quad(q(0,2),q(-9,2),q(-9,-2),q(0,-2),menta)
    for b in (45,77):placa(p,8,b,94,1,grafite,2.12)
    for a in (0,110):
        for b in (1,117):ponto(p(a,b,1),1.45,ouro)
        box(x-55+a,y,104,8,10,45,ferro)
        for d in range(6):box(x-55+a,y+6,89+6*d,4,2,3,mel if d==5 else grafite)


def litoral():
    w,h=1152,384
    ceu(w,h,125)
    morros(w,115,269)
    def costa(x,y):
        if y<101+37*(1-x/w)+6*sin(x*.021):return False
        if x>380:return True
        if y<207:return x>228+18*sin(y*.081)+max(0,164-y)*2.1
        return x>max(0,324-2.53*(y-210)+9*sin(y*.12))
    trilha=estrada((49,.73,[(447,165),(453,211),(534,255),(587,320),(652,399)]),
                   (45,.59,[(221,288),(411,268),(570,302),(783,327),(958,320),(1170,335)]))
    # Subsolo sob o gramado irregular, inclusive na margem da grade.
    quad((0,340,-.65),(w,340,-.65),(w,h,-.65),(0,h,-.65),0x91b243)
    relva(w,h,trilha,costa)
    # A costa recua em pequenos contrafortes até o farol da fábrica.
    for i in range(8):
        x=218+i*15
        y=156+i*6
        pedra(x,y+10,-44,23,12,48,terra)
    for x,y,t in [(255,159,.31),(327,158,.47),(373,190,.71),(410,147,.29),
                  (435,145,.25),(811,151,.44),(1094,160,.62),(893,252,1.05),
                  (657,219,.64)]:
        acacia(x,y,t,-4*t,79)
    for i in range(13):
        x=u(458,545)
        alto=u(8,34)
        box(x,125,alto*.5,12,6,alto,0x796d64)
        box(x,125,alto,13,7,1.1,0xe3ba70)
        for k in (0,1):box(x-2+4*k,129,alto*.72,2,1,2,mel)
    for x in (489,507,532):
        cylinder(x,118,0,3,46,grafite,12,2)
        for z in (35,43):cylinder(x,118,z,2.53,3.2,cobre)
    cabo([(545,119,4),(545,119,37),(570,119,50)],1.6,ferro)
    beam((567,119,49),(567,119,33),.47,tinta)
    talude((298,185,25,14,28),(327,183,19,10,9),(574,168,23,13,44),
           (627,170,45,19,50),(690,164,45,23,151),(740,183,44,21,59),
           (577,189,30,15,21),(961,184,41,19,109),(997,187,22,11,28),
           (854,260,32,18,60),(915,266,24,14,46),(973,263,38,16,26),
           (1017,260,26,17,56),(1108,258,74,20,22))
    motor(682,162,163,16,ferro)
    for x,y,z in [(636,172,139),(651,180,151),(933,186,102),(888,273,68),(1071,282,34)]:
        cano([(x,y,0),(x+6,y,z*.64),(x+17,y-2,z*.82),(x+37,y-12,z)],3.4)
    for x in (1044,1049,1107,1116):barra(x,274,-1,x+12,254,36,3.4)
    for x,y in ((201,229),(218,230),(157,276),(307,201)):brita(x,y,12)
    for x in (667,693,715,773,802):brita(x,266,11)
    placa_eletronica()
    for x in (0,51,98,158,219,930,1020,1098,1154):
        macico(x,413,45,16,u(18,31))
        barra(x,413,12,x+u(-11,11),410,u(34,46),2.4)
    for i in range(21):
        bush(pick([u(280,454),u(811,977),u(1102,1163)]),405,u(.6,1.1))
    salvar('savana0',w,h)


if __name__=='__main__':
    litoral()

