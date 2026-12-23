"""Praça de circuitos de File City, mapa TWNB01. Coordenadas dos ladrilhos
em pixels do mapa e volumes em elevação. A malha não utiliza texturas."""
from random import Random

from scene import *
from arvores import tree, bush
from gramado import grass, flowers


rng = Random(180)
rand, pick = rng.uniform, rng.choice
ink, jade, mint, honey = 0x294855, 0x168A8B, 0x66ECD1, 0xF2BD57
brass, bronze, cedar = 0xB97B3D, 0x754236, 0x503633

# Northern, western, eastern and southern approaches to the plaza. Shorelines
# slope gradually into the grass, except around the cutouts for the trees.
edge = [
    (-8,366,479), (22,343,495), (45,301,575), (70,286,594),
    (93,278,605), (120,274,641), (148,269,656), (162,97,665),
    (171,-14,667), (194,-14,687), (220,-14,698), (234,-14,784),
    (263,-14,784), (282,63,724), (311,98,708), (341,139,708),
    (365,145,717), (396,167,717), (424,163,734), (449,160,683),
    (467,149,652), (487,138,573), (508,135,479), (534,134,484),
    (552,166,457), (573,178,427), (594,206,398), (620,271,358),
    (650,268,350),
]


def limits(y):
    for (y0,a,b), (y1,c,d) in zip(edge,edge[1:]):
        if y <= y1:
            t = (y-y0)/(y1-y0)
            return a+(c-a)*t, b+(d-b)*t
    return edge[-1][1:]


def margin(x, y):
    a,b = limits(y)
    return max(a-x,x-b)


def disk(x, y, z, r, color, n=8, depth=.6, phase=0.):
    pts = [(x+r*cos(i*tau/n+phase),y+r*depth*sin(i*tau/n+phase),z) for i in range(n)]
    for i in range(2,n):
        tri(pts[0],pts[i-1],pts[i],color)


def terrain():
    # Irregular facets at the margin, and warm worn patches at the exits.
    prev = None
    for y in range(-14, 674, 14):
        row = [(x+rand(-5,5),y+rand(-4,4),0) for x in range(-20,820,20)]
        if prev:
            for j in range(1,len(row)):
                a,b,c,d = prev[j-1],prev[j],row[j],row[j-1]
                for u,v,w in ((a,b,c),(a,c,d)):
                    x,yc = ((u[k]+v[k]+w[k])/3 for k in range(2))
                    t = margin(x,yc) + sin(x*.09+yc*.13)*7 + cos(x*.14-yc*.12)*9
                    if t < 18 or (x>480 and x<660 and 475<yc<520):
                        color = pick([0xE4BD7F,0xE2B870,0xE4C885])
                    elif t < 33:
                        color = pick([0xC3CA67,0xBBCC63,0xD8C676])
                    else:
                        color = pick([0x94C655,0xA2CA58,0x88BB4C,0x81B64F])
                    tri(u,v,w,color)
        prev = row

    # Large irregular and slightly beveled stone pavers. Their joints are
    # intentionally quieter than the metal tracks crossing them.
    for row, ((y,a,b), (v,c,d)) in enumerate(zip(edge,edge[1:])):
        quad((a,y,.04),(b,y,.04),(d,v,.04),(c,v,.04),0x617978)
        lo,hi = max(a,c),min(b,d)
        n = max(2,round((hi-lo)/52))
        cuts = [(a,c)] + [(x,x+rand(-2,2)) for x in
                (lo+(i+rand(-.26,.26))*(hi-lo)/n for i in range(1,n))] + [(b,d)]
        for (p0,q0),(p1,q1) in zip(cuts,cuts[1:]):
            top = [
                (p0+.25,y+.2,.45),(p1-.25,y+.2,.45),
                (q1-.25,v-.2,.45),(q0+.25,v-.2,.45),
            ]
            col = tint(pick([0x879F9D,0x8BA29E,0x90A49C]),rand(.936,1.04))
            quad(*top,col)
            p,q = top[0],top[1]
            quad(p,q,(q[0],y+.68,.48),(p[0],y+.68,.48),tint(col,1.15))
    for _ in range(2050):
        x,y = rand(0,768),rand(0,640)
        if margin(x,y)<0:
            disk(x,y,.48,rand(.55,1.85),pick([0x7A9390,0xA5B49F,0xAFBFAF]),5,.42)
        else:
            disk(x,y,.05,rand(1.1,4.),pick([0xD3C478,0xAFBC58,0xBEC974]),5,.45)


def via(x,y,live=False):
    disk(x,y,.89,4.95,0x536D67)
    disk(x,y,.98,3.93,honey if live else 0xDEBD7A)
    disk(x,y,1.06,2.42,0x2B7D79 if live else 0x778F7F)
    if live:
        disk(x,y,1.11,1.65,0x7CFFE2)
        disk(x-.7,y-.3,1.15,.72,0xFFFFCC,5)
    elif rng.random()<.19:
        grass(x,y,.69,.86,1.1)


def track(*points,live=False,endcaps=True):
    """Parallel copper channels with dark recesses, a bright lip and contact pads."""
    normals = []
    for (x,y),(u,v) in zip(points,points[1:]):
        dx,dy = u-x,(v-y)/.6
        length = sqrt(dx*dx+dy*dy)
        normals.append((-dy/length, .6*dx/length))
    normals = [normals[0], *normals, normals[-1]]
    # Miter the corners instead of leaving gaps at changes of direction.
    prev = None
    colors = (0x53696B,0xCBA557,0x7CF2D2 if live else 0xFBE7A6,0xE2BD74,0x73857B)
    for (x,y),(a,b),(c,d) in zip(points,normals,normals[1:]):
        scale = max(.5,1+a*c+b*d/.36)
        nx,ny = (a+c)/scale,(b+d)/scale
        rim = [(x+w*nx,y+w*ny,z) for w,z in ((-2.68,.55),(-1.8,.58),(-.9,.77),
                                              (.9,.77),(1.8,.58),(2.68,.55))]
        if prev:
            for i,color in enumerate(colors):
                quad(prev[i],rim[i],rim[i+1],prev[i+1],color)
        prev = rim
    if endcaps:
        via(*points[0],live)
        via(*points[-1],live)


def engraving():
    # North gate. Mirrored branches spread out from the little compass.
    for i,x in enumerate((366,382,398,414,434,451,470,487)):
        d = -1 if i<4 else 1
        y = 43 + (i if i<4 else 7-i)*8
        track((x,21+i%3*3),(x,y),(x+10*d,y+6),(x+21*d,y+6),live=i in (2,5))
    for i in range(4):
        y = 83+i*9
        track((308,y+9),(323,y),(370-i*3,y),(384-i*3,y+8),(426-i*3,y+8), live=i==2)
        track((446+i*4,y+8),(484+i*4,y+8),(500+i*4,y+17),(551-i*3,y+17),
              (562-i*3,y+23),(591-i*3,y+23),live=i==2)
        track((525+15*i,54),(525+15*i,66),(536+15*i,73),(536+15*i,84))
    for i in range(4):
        y=129+10*i
        track((302,y),(352-i*6,y),(379-i*6,y+15),(419,y+15),live=i==2)
        track((451,y+15),(482+i*5,y+15),(496+i*5,y+7),(559-i*5,y+7),
              (574-i*5,y+16),(632,y+16),live=i==2)
    disk(435,134,1.12,15,ink,16)
    cylinder(435,134,1.21,13,1.1,honey,16,12)
    cylinder(435,134,2.32,10,.5,jade,16)
    cylinder(435,134,2.82,8,1.2,mint,4,4)
    disk(435,134,4.05,4,0xD4FFEA,4)
    for t in (0,pi/2,pi,3*pi/2):
        box(435+12*cos(t),134+7.2*sin(t),2.9,5,1.55,1.4,0xFFF1A5,t)
    for i in range(4):
        y = 183+i*8
        track((284,y),(307,y),(323,y+8),(461,y+8),(474,y),(550,y),(562,y+7),(642,y+7),
              live=i in (0,3))
    # West and east drives turn at the four shoulders of the roundabout.
    for i in range(6):
        x=153+i*19
        track((x,180),(x,213-3*i),(x+25,227-3*i),(x+25,239),live=i==1)
        track((691,222+10*i),(596-6*i,222+10*i),(577-6*i,234+10*i),
              (567-6*i,234+10*i),live=i==3)
    for i in range(4):
        track((1,183+10*i),(53-5*i,183+10*i),(69-5*i,193+10*i),(91,193+10*i),
              (111,205+10*i),(128,205+10*i))
        track((17+17*i,231),(17+17*i,248),(32+17*i,257),(32+17*i,266),live=i==2)
        track((694,279+11*i),(661-9*i,279+11*i),(647-9*i,287+11*i),
              (598-10*i,287+11*i),live=i==2)
    for i in range(10):
        x=99+i*16+(44 if i>=5 else 0)
        d=1 if i<5 else -1
        track((x,253),(x+13*d,261),(x+13*d,271),(x+21*d,276),(x+21*d,284),live=i in (2,7))
    for i in range(4):
        x=135+i*18
        track((x,298),(x,315),(x+27,331),(x+27,347),live=i==2)
        track((248+i*18,298),(248+i*18,319),(270+i*18,332),(270+i*18,348))
        track((458+i*17,230),(458+i*17,253),(475+i*17,264),(475+i*17,289))
        track((465+i*18,306),(465+i*18,326),(484+i*18,337))
    for i in range(3):
        track((296+i*16,245),(296+i*16,235),(313+i*16,225),live=i==1)
    for i in range(4):
        x=355+i*21
        track((x,225),(x,255),live=i in (1,2))
        track((x,334),(x,357),live=i in (1,2))
    for i in range(5):
        y=351+i*11
        track((444,y),(482-6*i,y),(505-6*i,y+14),(596,y+14),(621,y-1),(683,y-1),live=i==1)
        track((195,y+17),(224,y+17),(244,y+4),(295,y+4),(308,y+12),(332,y+12),live=i==1)
    # Southern run to the industrial pipes.
    for i in range(4):
        track((357+i*17,373),(357+i*17,446),(340+i*17,456),(340+i*17,472),live=i==2)
        track((181+i*31,416),(181+i*31,446+i*5),(211+i*31,464+i*5),(211+i*31,483))
        track((469,420+i*10),(516-6*i,420+i*10),(534-6*i,431+i*10),
              (633-14*i,431+i*10),live=i==2)
    for i in range(5):
        y=491+i*12
        track((181+5*i,y),(242+5*i,y),(261+5*i,y+11),(324+5*i,y+11),
              (343+5*i,y+22),(417-i*4,y+22),live=i==2)


def compass():
    x,y = 386,296
    shadow(x,y,1.1,63,39,.42)
    for radius,z,h,col in [(59,1,1,ink),(56,2,.5,brass),(53,2.5,.4,0x354F56),
                           (41,2.9,.4,0x92704D),(38,3.3,.4,0x23555C),(25,3.7,.4,ink)]:
        cylinder(x,y,z,radius,h,col,40)
    for a in range(32):
        t = tau*a/32
        box(x+47*cos(t),y+28.2*sin(t),3.4,7,1.6,.9,honey if a%4==0 else 0xAD915C,t)
    ring(x,y,3.5,39.5,1.2,honey,32)
    ring(x,y,4.2,25.7,.95,mint,28)
    for i in range(8):
        t = tau*i/8
        def pt(r,angle,z):
            return (x+r*cos(angle),y+.6*r*sin(angle),z)
        apex = pt(36 if i%2==0 else 27,t,4.6)
        center = pt(11,t,7)
        tri(pt(13,t-.36,4.4),apex,center,0xFFE49A)
        tri(pt(13,t+.36,4.4),apex,center,brass)
    cylinder(x,y,4.6,13,2.3,honey)
    cylinder(x,y,6.9,10,2.4,jade,8,7)
    cylinder(x,y,9.3,7,1.4,mint,8,1)


def socket(x,y,r):
    shadow(x,y,.35,r*1.4,r*.79,.4)
    cylinder(x,y,.1,r,2.4,0xAF422B,20)
    cylinder(x,y,2.5,r*.84,.8,0xDBAA57,20)
    cylinder(x,y,3.3,r*.69,.5,0xF1D8A4,20)
    for s in [-1,1]:
        box(x+s*r*.075,y+s*r*.18,3.9,r*.50,r*.100,.26,0x60453D,-.35)


def beacon(x,y,side):
    """Copper towers flanking the north exit. A crystal and a folded pennant."""
    shadow(x,y,.3,19,10,.5)
    for z,r,h,color,top in [
        (0,15,4,ink,15),(4,15,3,brass,12),(7,11,3,honey,10),
        (10,9,12,0x4F6262,6),(22,6,47,cedar,4),(23,7,3,honey,6),
        (64,6,6,bronze,7),(70,8,3,honey,8),(73,9,3,jade,11),
        (76,9,10,0x3FBFAD,8),(86,8,6,0x99FFF0,3),(92,6,3,honey,2)
    ]:
        cylinder(x,y,z,r,h,color,8,top)
    for i in range(4):
        t=tau*i/4+pi/4
        beam((x+10*cos(t),y+6*sin(t),74),(x+6*cos(t),y+3.6*sin(t),90),1.15,brass,5)
    beam((x-side*3,y,60),(x+side*38,y,60),2.3,bronze)
    ball(x+side*38,y,60,3,2,3,honey,6,3)
    for i in range(5):
        x0,x1=x+(10+i*5)*side,x+(15+i*5)*side
        d0,d1=abs(i-2.5)*2.9,abs(i-1.5)*2.9
        t0,t1=y+sin(i*1.4)*1.4,y+sin((i+1)*1.4)*1.4
        quad((x0,t0,58),(x1,t1,58),(x1+2,t1,22+d1),(x0+2,t0,22+d0),0xE55633)
        quad((x0+2,t0+.3,24+d0),(x1+2,t1+.3,24+d1),(x1+2,t1+.3,26+d1),
             (x0+2,t0+.3,26+d0),honey)
    box(x+side*22+1,y+2,42,11,1,10,honey)
    box(x+side*22+1,y+2.6,42,6,.8,5,jade)


def pump(x,y):
    """Small copper cisterns and their rain shields on the edge of the square."""
    shadow(x,y,.3,48,24,.5)
    for z,r,h,c,r2 in [
        (0,38,6,ink,39),(6,39,4,brass,36),(10,34,50,0xD29254,34),
        (17,35,4,bronze,35),(52,35,4,bronze,35),(56,38,5,cedar,42),
        (61,43,4,honey,43),(65,44,11,0x269791,35),(76,37,13,0x217D80,26),
        (89,28,14,0x319D98,14),(103,15,4,brass,12),(107,11,7,honey,7)
    ]:
        cylinder(x,y,z,r,h,c,16,r2)
    for i in range(10):
        a = tau*i/10
        box(x+33*cos(a),y+19.8*sin(a),35,4,4,46,cedar)
    for a in (-.55,.55):
        xx=x+sin(a)*33
        box(xx,y+18,36,19,5,24,bronze,a)
        box(xx,y+20,36,15,4,19,0xFFE08E,a)
        box(xx,y+22,36,1.5,4,19,bronze,a)
        box(xx,y+22,36,15,3,2,bronze,a)
    for dx,h in [(-22,92),(20,106)]:
        cylinder(x+dx,y,67,5,h-67,bronze)
        cylinder(x+dx,y,h,7,4,brass)
        cylinder(x+dx,y,h+4,4,.6,ink)


def surroundings():
    # Keep navigation and the broad east/west exits free of tall objects.
    for x,y in [(2,94),(59,87),(92,60),(129,51),(163,34),(27,138),(79,133),
                (645,49),(709,84),(768,49),(699,121),(759,153),
                (11,383),(51,354),(96,390),(15,445),(121,469),
                (2,568),(127,611),(34,642),(96,666),(147,632),(193,672),
                (762,364),(751,409),(799,550),(756,675),(691,677),(767,685)]:
        tree(x,y,rand(.82,1.2),rand(.9,1.05))
    pump(60,487)
    pump(752,523)
    for x,y in [(148,163),(219,94),(706,189),(570,570)]:
        socket(x,y,rand(15,19))
    beacon(158,130,1)
    beacon(626,119,-1)
    # The foreground wall and the bent coolant pipes at the south gate.
    box(287,636,11,148,51,22,0x627379,.19)
    box(287,630,23,142,37,3,0x87908C,.19)
    for x in (276,296):
        beam((x,625,24),(x,625,52),5,ink)
        beam((x,625,52),(x+7,617,59),5.2,0x495363)
        beam((x+7,617,59),(x+12,610,59),5.2,bronze)
        ring(x,625,28,6,1.3,brass,12)
    for _ in range(48):
        x,y = rand(-5,773),rand(0,665)
        for __ in range(60):
            if margin(x,y)>75 and (y<149 or y>337):
                break
            x,y = rand(-5,773),rand(0,665)
        bush(x,y,rand(.55,1.3),rand(.85,1.15))
    for _ in range(170):
        x,y=rand(0,768),rand(0,640)
        if margin(x,y)<12:
            continue
        size=rand(3,9)
        for n in range(3):
            r = size/(n+1)
            ox,oy=x+rand(-1,1)*size,y+rand(-.38,.38)*size
            shadow(ox,oy,.11,r*1.6,r*.7,.33)
            ball(ox,oy,.2,r,r*.55,r*.75,pick([0x819588,0x9DA996,0xB5B696]),6,3)
    for _ in range(19200):
        x,y=rand(-1,769),rand(0,644)
        m=margin(x,y)
        if m< -7 or (m<15 and rng.random()<.40):
            continue
        grass(x,y,rand(.55,1.6),rand(.87,1.13),.52 if m<0 else .07)
    for _ in range(360):
        x,y=rand(0,768),rand(0,640)
        if margin(x,y)<10:
            continue
        col = pick([0xFFE774,0xFAFADE,0xFFA54A,0xFFF5CA,0xE6714B])
        for _ in range(rng.randint(2,6)):
            flowers(x+rand(-9,9),y+rand(-5,5),rand(.8,1.4),col)


terrain()
engraving()
compass()
surroundings()
save('hub',768,640)
