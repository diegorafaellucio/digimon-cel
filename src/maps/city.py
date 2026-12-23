"""File City, praça da casa de Jijimon. TWNA01 e TOPN01."""
from scene import *
from arvores import tree, bush
from gramado import grass, flowers
from random import Random

rand = Random(845962)
pick, between = rand.choice, rand.uniform
W, H = 768, 640
wood, dark, oak = 0x985531, 0x462D2A, 0xD89049
iron, metal, steel = 0x2C3943, 0x52616A, 0x85969C
jade, mint, sea = 0x208D75, 0xA3DD8A, 0x285F68
red, orange, copper = 0xCC4932, 0xE57934, 0xBD6537
cream, gold, sun = 0xFFE5AF, 0xF9B740, 0xFFF6AE
stone = [0xBCAB91, 0xCCB991, 0xE0CE9D, 0xC3B697]
floral = [0xFFFADB, 0xFFD54D, 0xFFA035, 0xFE7960, 0xE7E4FF]


def patch(x, y, z, rx, ry, color, n=8):
    # Irregular edges break up the bands between grass and worn paths.
    angle = between(0, tau)
    pts = []
    for i in range(n):
        a = angle + tau * i/n
        r = between(.74, 1.22)
        pts.append((x + cos(a)*rx*r, y + sin(a)*ry*r, z))
    for i, p in enumerate(pts):
        tri((x, y, z), pts[i-1], p, color)


def lawn(x, y):
    v = (sin(x*.036 + y*.022 + 1.1*sin(y*.05)) + .77*sin(x*.053-y*.025)
         + .7*cos(y*.08 + sin(x*.07)) + .35*sin(y*.17 + x*.1))
    if x < 120 or (x > 638 and y > 300) or y < 80:
        v -= 1.4
    if v < -1.8: return 0x64A451
    if v < -.55: return 0x79B752
    if v < .65: return 0x8DC456
    if v < 1.6: return 0x9CC953
    return 0xAACF5F


def stepping_stone(x, y, size):
    """Flat paving with a chipped bevel and pale mineral flecks."""
    phase = between(-.6, .6)
    base, edge, center = [], [], []
    for i in range(7):
        a = tau*i/7 + phase
        r = size*between(.82,1.18)
        dx,dy = r*cos(a), r*.53*sin(a)
        base.append((x+dx, y+dy, .17))
        edge.append((x+.97*dx, y+.97*dy, 1.1))
        center.append((x+.82*dx, y+.82*dy, 1.76))
    color=pick([0xD9C39F,0xD8BA83,0xC7B284,0xC7B896])
    for j in range(7):
        quad(base[j-1],base[j],edge[j],edge[j-1],0x97876C)
        quad(edge[j-1],edge[j],center[j],center[j-1],color)
        tri((x,y,1.76),center[j-1],center[j],color)
    # The wear is lighter on the rounded tops and darker in hairline splits.
    detail=Random(int(x*1002+y))
    for j in [2,4,5]:
        a,b=center[j],center[j-1]
        r=detail.uniform(.51,.87)
        tri((a[0],a[1],1.77),(b[0],b[1],1.77),
            (x+(a[0]-x)*r,y+(a[1]-y)*r,1.77),tint(color,1.11))
    if size>7:
        a=center[detail.randint(0,6)]
        u,v=x*.4+a[0]*.6,y*.4+a[1]*.6
        tri((a[0],a[1],1.81),(a[0]+.46,a[1]+.3,1.81),(u,v,1.81),tint(color,.71))
        tri((u,v,1.81),(u-.25,v,1.81),(u-.76,v+.86,1.81),tint(color,.71))
    for j in range(3):
        patch(x+between(-.48,.48)*size,y+between(-.23,.23)*size,1.79,
              between(.62,1.55),.28,tint(color,1.12),4)
    shadow(x,y,.22,size*1.14,size*.7,.32)


def wildflowers(x,y,s):
    """Larger daisies and a few tall seed heads on favoured patches of sun."""
    for i in range(10):
        dx,dy=between(-12,12)*s,between(-6,6)*s
        grass(x+dx,y+dy,between(1.1,2)*s,1.08,.17)
        if i%4==0:
            height = between(6,10)*s
            beam((x+dx,y+dy,0),(x+dx+1.7*s,y+dy,height),.36*s,0x5C923C,n=4)
            ball(x+dx+1.84*s,y+dy,height,.72*s,.51*s,2.2*s,0xFFE693,5,3)
        elif i%3:
            flowers(x+dx,y+dy,between(1.1,1.78)*s,pick([0xFFFCE5,0xFFEE8F]),.22)


def garden():
    # Gently sloping bands of meadow with hand-sized clumps on the light edges.
    rows = [[(x + between(-4,4), y + between(-4,4), 0) for x in range(-14, 799, 14)]
            for y in range(-14, 669, 14)]
    for a, b in zip(rows, rows[1:]):
        for i in range(1, len(a)):
            x, y, _ = a[i]
            tri(a[i-1], a[i], b[i], lawn(x-4, y+4))
            tri(b[i], b[i-1], a[i-1], lawn(x-9, y+8))

    for i in range(390):
        x, y = between(0,W), between(24,H)
        patch(x,y,.025,between(8,30),between(2,7),tint(lawn(x,y),between(.89,1.08)),6)
    # Dry earth near the gates and around the pieces of the old circuit plaza.
    for x,y,w,d in [(385,382,64,24), (270,411,54,19), (160,408,55,20),
                    (451,95,131,51), (630,65,181,59), (559,200,134,34),
                    (411,594,172,54), (342,637,151,37), (542,625,132,48)]:
        patch(x,y,.05,w,d,0xD8C777)
        for j in range(42):
            a,r = between(0,tau),between(.1,1.)
            px,py = x+cos(a)*w*r,y+sin(a)*d*r
            patch(px,py,.06+j*.001,between(4,24),between(2,8),
                  pick([0xE9CB7C,0xE0BB71,0xD9B573,0xEBCD87,0xC3BF65]),6)
    for x,y,rx,ry in [(480,638,132,87),(359,659,71,59),(585,659,84,55)]:
        patch(x,y,.14,rx,ry,0x90A39C,18)
    for i,x in enumerate((337,356,406,424,454,492,512,536,591,610)):
        y = 575 + (x-467)**2/410 + i%3*6
        for w,c,z in [(3.2,0x687E7B,.18),(2,0xE1C988,.22)]:
            box(x, (y+647)/2, z, w, 647-y, .036, c)
        cylinder(x,y,.26,4,.09,0xE1C988,8)
        cylinder(x,y,.36,2.2,.08,sun,8)
    for i in range(3600):
        x, y = between(0,W), between(62,H)
        if (x>455 and y<236) or (x<455 and 228<y<375) or (y>572 and 277<x<634):
            continue
        s = between(.56,1.48)
        if 336<x<504 and 375<y<510:
            s *= .69
        grass(x, y, s, between(.92,1.13), .13)
    for i in range(72):
        x,y = between(44,700),between(75,610)
        if (x>414 and y<268) or (x<450 and 234<y<377) or (342<x<512 and y<523):
            continue
        color=pick(floral)
        for j in range(rand.randint(3,9)):
            flowers(x+between(-15,15), y+between(-7,7), between(.58,1.32), color, .15)
    for x,y,s in [(400,386,8),(418,386,8),(421,396,10),(402,397,6),
                  (409,407,11),(428,414,6),(399,418,6),(415,427,8)]:
        stepping_stone(x,y,s)
    for x,y in [(396,402),(416,418),(432,406),(448,388),(421,440)]:
        for j in range(3):grass(x+between(-4,4),y+between(-3,3),between(.82,1.22),1,.24)
    for x,y in [(347,394),(488,381),(528,431),(359,472),(455,519),(535,517),
                (263,465),(289,439),(322,525),(612,366),(471,335),(168,420)]:
        for j in range(16):
            a,b = x+between(-21,21),y+between(-9,9)
            grass(a,b,between(1.1,2.1),1.07,.15)
            if j%2==0: flowers(a,b,between(.87,1.27), pick(floral[:3]),.16)
    for x,y,s in [(469,375,1.1),(323,395,.9),(322,484,.89),(510,475,.87),
                  (390,527,.92),(523,383,.9),(578,500,.9),(572,307,1.13),
                  (178,430,.88),(138,237,.83),(609,260,.92),(555,539,.84)]:
        wildflowers(x,y,s)
    for i in range(1180):
        x,y=between(110,660),between(356,602)
        if y > 545 or (350<x<450 and y<433): continue
        color=tint(lawn(x,y),pick([.86,1.07,1.16]))
        for j in range(rand.randint(1,4)):
            a,b=x+between(-3,3),y+between(-2,2)
            s=between(.5,1.7)
            tri((a-s,b,.155),(a+s,b-.38,.155),(a+.6,b+.54,.155),color)


def frame(x, y, angle):
    ca,sa = cos(angle),sin(angle)
    def point(dx,dy,z):
        return (x + ca*dx-sa*dy/.6, y + sa*dx*.6+ca*dy, z)
    def block(dx,dy,z,w,d,h,color):
        box(*point(dx,dy,z), w,d,h,color,angle)
    def bar(a,b,r,c,n=6):
        beam(point(*a),point(*b),r,c,n)
    return point,block,bar


def vine(x, y, z, length):
    for j in range(length):
        dx = 2.2*sin(j*.68)
        ball(x+dx,y,z-3.1*j,4-j*.13,2.3,4.2,pick([0x518C3B,0x79AC39,0x568D42]),n=6,rings=3)
        ball(x+dx+4*(-1)**j,y+1,z-3.1*j,2.5,1.3,2.4,0x9CBF3A,n=5,rings=3)
        if j%3 == 0:
            ball(x+dx+2,y+1.8,z-3.1*j,1.35,.92,1.41,pick(floral),n=5,rings=3)


def grain(p, left, width, y0, y1, z0, z1, color, detail):
    """Tapered ribbons following the plane of one painted plank."""
    def at(u,v):
        return p(left+width*u,y0+(y1-y0)*v,z0+(z1-z0)*v+.095)
    for i in range(6):
        a=detail.uniform(.08,.9)
        y=detail.uniform(.05,.68)
        length=detail.uniform(.19,min(.63,.98-y))
        v=a+detail.uniform(-.04,.04)
        w=detail.uniform(.024,.069)
        ink=tint(color,detail.choice((.79,.86,1.13,1.19)))
        quad(at(a,y),at(v+w,y+.48*length),at(a+.035,y+length),at(v,y+.52*length),ink)
    tri(at(.08,.08),at(.156,.04),at(.083,.81),tint(color,1.22))
    if detail.random()<.34:
        u,v=detail.uniform(.3,.7),detail.uniform(.35,.62)
        for i in range(8):
            a,b=tau*i/8,tau*(i+1)/8
            def eye(t,r):
                x,y=cos(t)*r,sin(t)*r
                return at(u+.13*x+.059*y,v+.11*y)
            quad(eye(a,1),eye(a,.59),eye(b,.59),eye(b,1),tint(color,.66))
            tri(eye(a,.48),eye(b,.48),eye(a,0),tint(color,.61))


def leaf(x,y,z,angle,length,tilt,color):
    """Fold the blade on a central vein to pick up two shades of light."""
    def pt(t,d,k):
        dx=t*cos(angle)-d*sin(angle)
        dy=t*sin(angle)+d*cos(angle)
        return (x+length*dx,y+.6*length*dy,z+length*(t*tilt+k))
    root,tip,mid=pt(0,0,0),pt(1,0,0),pt(.43,0,.26)
    for sign in (-1,1):
        lip=pt(.4,sign*.24,.12)
        ink=tint(color,1.06 if sign>0 else .85)
        tri(root,mid,lip,ink)
        tri(mid,tip,lip,tint(ink,1.12))


def blossom(x,y,z,r,color):
    for i in range(5):
        a=tau*i/5+.6*x
        def petal(t,d,k):
            return x+r*d*cos(t),y+r*d*.51*sin(t),z+r*(k-d*.5*sin(t))
        quad((x,y,z),petal(a-.56,.75,.12),petal(a,1,.37),petal(a+.56,.75,.08),
             tint(color,1.07 if i%2 else .92))
    ball(x,y+.16*r,z+.28*r,.39*r,.24*r,.38*r,0xFFBD32,6,3)


def planter(x,y,z,s,glaze):
    detail = Random(int(x*313+y))
    shadow(x,y,z+.2,10*s,6*s,.44)
    for low,h,r,tip,col in [(0,2,5,5.5,0x723C2A),(2,7,5.5,7,glaze),
                             (9,1.2,7,7.4,cream),(10.2,2.2,8,8,glaze)]:
        cylinder(x,y,z+low*s,r*s,h*s,col,10,tip*s)
    cylinder(x,y,z+12.5*s,6.6*s,.4*s,dark,n=10)
    for i in range(19):
        a=tau*i*.618
        shade=detail.choice([0x38703B,0x5E9E49,0x99BB35,0x72B654])
        leaf(x,y,z+13*s,a,detail.uniform(8,12)*s,detail.uniform(-.08,.92),shade)
    for i in range(8):
        a=tau*i/8+.81
        d=detail.uniform(1.5,6.2)*s
        px,py=x+d*cos(a),y+.66*d*sin(a)
        h=detail.uniform(18,25)*s
        beam((x,y,z+13*s),(px,py,z+h),.36*s,0x5A7D30,n=4)
        blossom(px,py,z+h,detail.uniform(1.88,3.02)*s,detail.choice([0xFF8046,0xFFEEAF,0xFF6652]))


def drape(p,side):
    # Short wind-blown split curtains. Leave the doorway open in the middle.
    def point(q,t,lift=0):
        fold=sin(tau*(1.9*q+.11*t))*(.65+1.07*t)
        return p(side*(22+18*q+2.8*t),9.1+fold+1.73*t+lift,60-t*(25.7+2.6*q+sin(9*q)))
    for i in range(16):
        a,b=i/16,(i+1)/16
        for start,end,ink in [(0,.80,0x008C89),(.80,.855,0xFFCC65),(.855,.91,0x067277),
                              (.91,.95,0xF4DFAB),(.95,1,0x12656A)]:
            quad(point(a,start),point(a,end),point(b,end),point(b,start),ink)
    for c in (.31,.71):
        quad(point(c-.116,.65,.16),point(c,.54,.22),point(c+.116,.65,.18),point(c,.762,.16),0xFFF2C6)


def aerial(x,y,z):
    for s in [-1,1]:
        box(x+14*s,y,z+1,9,10,2,iron)
        beam((x+14*s,y,z+2),(x,y,z+36),2.4,metal,6,1.4)
        beam((x+12*s,y,z+4),(x-9*s,y,z+14),1.1,steel)
    cylinder(x,y,z+24,1.44,40,iron,8)
    for k in range(4):
        cylinder(x,y,z+28+k*7,1.7,3,copper,8)
    def p(x0,y0,h):return (x+x0,y+y0,z+h)
    beam(p(-33,-8,62),p(34,8,62),1.42,sea,n=7)
    for i in range(-2,3):
        dx,dy = 12*i, 2.91*i
        beam(p(dx-8,dy+9,62),p(dx+8,dy-9,62),1.27,gold if i%2 else steel,n=7)
        for s in [-1,1]:
            ball(*p(dx-8*s,dy+9*s,62),1.55,1,1.71,copper,6,3)
    ball(x,y,z+64,3,2,3,red,7,4)


def house():
    # Salvaged ochre metal cabin. Large framing straps flank the entrance.
    craft = Random(7305)
    p,b,bar = frame(366,301,-.246)
    shadow(376,343,.22,101,38,.37)
    b(0,0,53,155,82,106,0xD3904E)
    b(0,0,99,158,84,9,0xA6613D)
    b(0,0,106,157,86,4,0xE5AC56)
    for i in range(-3,4):
        plank=pick([0xDFA452,0xE6A658,0xE2A85A])
        b(i*22.1,0,108,21.6,84,1.35,plank)
        grain(p,i*22.1-10.8,21.6,-41,41,108.7,108.7,plank,craft)
    for i in [-1,1]:
        b(i*73,42,48,8,4,97,wood)
        b(i*71,42.6,96,16,5,24,iron)
        b(i*71,35,109.8,16,17,2.2,metal)
        b(i*71,44,95,12,3,15,metal)
        b(i*72,43,14,15,5,22,metal)
        b(i*78,-2,62,4,83,4,0xA46532)
        for h in (12,19,92,99):
            ball(*p(i*71,45.6,h),1.7,1.6,1.7,steel,7,3)
            ball(*p(i*71-.3,46.4,h+.54),.85,.92,.82,0xC3CDC8,6,3)
        for h in [9,23,37,51,65,79,93]:
            b(i*77.9,0,h,1.4,81,2,0x986143)
        b(i*77.9,-23,52,2,3.8,102,0xB97945)
        b(i*78.25,21,51,2,3.8,102,wood)
        for dy in (30,38):
            cylinder(*p(i*71,dy,111),2.2,1.25,iron,7)
    for ix in range(3):
        b(31+ix*5,-7,109.5,3.3,17,1.4,iron)
    for r in (-1,1):
        bar((27,r*10-7,109.7),(47,r*10-7,109.7),1,copper)
    bar((-69,44,80),(69,44,80),2.4,0xB86937)
    for i in (-1,1):
        b(i*64,43,60,11,3,18,0x864226)
        for j in range(3):
            b(i*64,44.85,56+j*4,8,1.0,1.8,dark)
    for dx,dz,n in [(-55,113,8),(-62,110,6),(49,109,10),(57,110,7),(42,108,5)]:
        vine(*p(dx,47,dz),n)
    for dx in range(-62,60,28):
        for i in [-1,1]:
            cylinder(*p(dx,i*38,108.8),1.45,.7,0x87603D,6)
    for i in [-1,1]:
        b(i*59,-23,109.65,8,22,1.45,0xCF7C42)
    aerial(*p(-37,9,109))
    # Left service pipe and capped exhaust.
    x,y,_=p(-54,-17,110)
    for h,w,d,c in [(0,9,5,metal),(5,6,15,iron),(20,9,3,copper),(23,8,7,metal)]:
        cylinder(x,y,109+h,w,d,c,10)
    ring(x,y,139,7,1.4,steel,12)
    cylinder(x,y,139,5.6,.4,iron,10)

    # The curved barrel canopy uses its own frame, matching the original warp.
    p,b,bar = frame(397,367,-.228)
    shadow(397,367,.62,66,18,.5)
    b(0,-14,21,103,4,42,0x2A2026)
    b(0,-11,21,43,1,42,0x101725)
    b(0,-10,44,48,2,3,0x67422B)
    # Amber light leaking into a cool, recessed vestibule.
    for i in range(4):
        b(0,-10.25+.11*i,1.65+i*2.55,41.8-.9*i,.35,2.61,
          [0x9A5D39,0x7D4329,0x633329,0x402636][i])
    for s in [-1,1]:
        b(s*23,-10,22,3.1,3,44,0x6F4329)
        b(s*18,-10.05,18,1.75,.55,34,0x61382E)
        b(s*18,-9.61,5,2,.6,8,0xAB693A)
        drape(p,s)
        for j in range(6):
            b(s*34,-11,3.7+j*7.4,17,2,7,pick([0x56352D,0x553633,0x60382A]))
    b(0,-6,.8,104,29,1.25,0x543634)
    for i in range(-5,6):
        ink=tint(craft.choice([0xAF6E41,0xB07449,0xB17048]),1-.048*abs(i))
        b(i*9.25,.1,1.66,9.05,21,.66,ink)
        grain(p,i*9.25-4.5,9.05,-9.9,10.5,2,2,ink,craft)
        for dx in (-2.8,2.8):
            cylinder(*p(i*9.25+dx,7.6,2.09),.59,.24,0x604038,n=6)
    # Woven terracotta mat with a double edge, overstitch and short fringe.
    b(0,1,2.42,30,12,.46,0xD75332)
    for s in (-1,1):
        b(0,1+s*4.8,2.72,29.8,.77,.12,0xFFD783)
        b(13*s,1,2.72,1.35,9.6,.12,0xFFD783)
        for i in range(12):b(15.45*s,-4.45+i,2.58,1.35,.51,.24,0xF5B065)
    for j in (-1,0,1):
        x=8*j
        quad(p(x,4.5,2.79),p(x+3.8,1,2.79),p(x,-2.5,2.79),p(x-3.8,1,2.79),0xFFAC4F)
        quad(p(x,2.75,2.81),p(x+1.8,1,2.81),p(x,-.75,2.81),p(x-1.8,1,2.81),0x9B4025)
    b(0,10,2.4,106,3.6,1.4,oak)
    b(0,14,1.17,103,5.7,1.9,wood)
    for i in range(-4,5):
        b(11.5*i,14,2.25,11.22,5.4,.34,tint(0xC37841,craft.uniform(.92,1.04)))
        grain(p,11.5*i-5.44,10.88,11.4,16.6,2.44,2.44,0xC87840,craft)
    for s in [-1,1]:
        for i in range(6):
            b(s*51,-2,4.2+8*i,11,22,7.86, pick([0x9B6940,0x805033,0x995B32]))
        b(s*45,-4,27,3,18,52,dark)
        b(s*47,6,25,3,3,48,0xB16D35)
        b(s*54,6,16,5,3,4,iron)
        b(s*48,9,24,4.8,4,47,0xB86A34)
        b(s*47.6,11,25,1.3,.63,45,0xDB9553)
        for dz in (9,30):
            b(s*48,9.3,dz,6.2,5,4,iron)
            ball(*p(s*48,11.9,dz),.98,.53,1.06,gold,7,4)
    # A rounded opening cut into a dark, recessed timber lining.
    for i in range(22):
        def rim(j,r,t):return p(r*cos(pi*j/22),t,18+r*sin(pi*j/22))
        tri(p(0,-12.2,16),rim(i,57,-12.2),rim(i+1,57,-12.2),0x201C29)
        quad(rim(i,53,-15),rim(i,53,5),rim(i+1,53,5),rim(i+1,53,-15),dark)
        for j,(d0,d1,r,col) in enumerate([
            (-47,-30,63,0xBA7443),(-30,-26,64,0x694734),(-26,-23,64,gold),
            (-23,-8,64,0x78BA77),(-8,-5,64,cream),(-5,0,64,jade),(0,5,65,iron),
            (5,7,65,steel),(7,8,64,metal)
        ]):
            quad(rim(i,r,d0),rim(i+1,r,d0),rim(i+1,r,d1),rim(i,r,d1),col)
        quad(rim(i,65,7),rim(i+1,65,7),rim(i+1,53,7),rim(i,53,7),0x815C41)
        quad(rim(i,63.2,7.13),rim(i+1,63.2,7.13),rim(i+1,58.5,7.13),rim(i,58.5,7.13),0xD3A569)
        if i%2==0: ball(*rim(i,61,7.56),1.5,.95,1.5,metal,6,3)
        if i in (8,9,10,11,12):
            quad(rim(i,64.24,-21),rim(i+1,64.24,-21),rim(i+1,64.24,-18),rim(i,64.24,-18),mint)
    # Repeated enamel lozenges painted directly onto the curved fascia.
    for j in (4,7,11,15,18):
        quad(rim(j,64.55,-22),rim(j+.72,64.55,-15),rim(j,64.55,-9),rim(j-.72,64.55,-15),
             0xE76239 if j != 11 else gold)
        quad(rim(j,64.78,-19),rim(j+.38,64.78,-15),rim(j,64.78,-12),rim(j-.38,64.78,-15),cream)
    for i in range(2,21):
        if i%2:
            ball(*rim(i,65.2,2.5),.87,.6,.77,0xB2B6A0,7,3)
        for d in (-23.3,-5.7):
            quad(rim(i-.76,64.19,d),rim(i-.08,64.19,d),
                 rim(i-.08,64.19,d+.52),rim(i-.76,64.19,d+.52),0xFFF3CC)
        if i%3==0:
            quad(rim(i-.04,64.4,-24),rim(i+.04,64.4,-24),
                 rim(i+.04,64.4,-5),rim(i-.04,64.4,-5),0x518562)
            quad(rim(i+.04,64.4,-23.93),rim(i+.083,64.4,-23.93),
                 rim(i+.083,64.4,-5),rim(i+.04,64.4,-5),0xC3E394)
    for a in (8.4,8.96,12.1,14.12,16.23):
        tri(rim(a,64.32,-21),rim(a+.67,64.32,-20),
            rim(a+.54,64.32,-19),0xB2D883)
    # Corrugated porch awning with alternating sun-bleached strips.
    for i in range(18):
        dx = i*6.3-56.7
        lift = 1.6 if i%2 else .05
        z = 69+lift
        col = pick([0x9F5D32,0xBE7544,0xCD8651,0xAC653A,0x92553B])
        quad(p(dx,6.8,75),p(dx+6.4,6.8,75),p(dx+6.4,20,z),p(dx,20,z),col)
        quad(p(dx,20,z),p(dx+6.4,20,z),p(dx+6.4,20,z-3.3),p(dx,20,z-3.3),tint(col,.8))
        grain(p,dx,6.2,6.8,20,75,z,col,craft)
        quad(p(dx+.53,20.05,z),p(dx+6,20.05,z),p(dx+6,20.05,z-.6),
             p(dx+1.2,20.05,z-.49),tint(col,1.25))
        for j in [1.9,5.1]:
            tri(p(dx+j,20.08,z-3.25),p(dx+j+.49,20.08,z-3.25),
                p(dx+j+.3,20.08,z-1.3),tint(col,.63))
        bar((dx,6.8,75.4),(dx,20,z+.5),.55,0x7B4E35)
        if i%2:
            ball(*p(dx+3.2,18,z+.88),.8,.44,.5,0xE5BB83,6,3)
    b(0,14,65,113,10,5,dark)
    b(0,19.5,65,111,1.16,2,oak)
    for s in (-1,1):
        bar((s*48,9,42),(s*48,13,64),1.95,wood)
        bar((s*47,8,46),(s*34,13,64),1.8,oak)
        for dx in [51,55]:
            bar((s*dx,6,75.8),(s*dx,20.4,70.74),.76,iron)
        b(s*53,20.56,67.55,5.7,1.2,6.6,iron)
        ball(*p(s*53,21.5,67.5),1.24,.65,1.37,gold,7,3)
    # Knotted red ties, a bell and yellow charms.
    for i in range(12):
        x1,x2 = -46+i*7.66, -46+(i+1)*7.66
        def line(x): return 51+7*(x/46)**2
        bar((x1,17,line(x1)),(x2,17,line(x2)),.84,0xFFBE6A)
        if i in (2,4,8,10):
            h=line(x1)
            b(x1,17.6,h-3,3.5,1,7,0xEE503A if i%4 else cream)
            b(x1,18.25,h-3,1.66,.66,3,gold)
    for s in (-1,1):
        x,y,_=p(45*s,13,0)
        cylinder(x,y,39,4.1,11,0xFFAB41,8)
        for h in [38,49]:cylinder(x,y,h,5,2,iron,8)
        cylinder(x,y,51,5,3,sea,8,1)
        cylinder(x,y,54,.7,7,dark,6)
        cylinder(x,y,42,4.3,4,sun,8)
        for t in (-1,1):
            cylinder(x+2.58*t,y+2.13,39,.37,10,0x844732,5)
        cylinder(x,y,50.8,4.84,.62,gold,8)
        cylinder(x,y,33.7,.67,4.7,0x754823,n=5)
        cylinder(x,y,31,1.8,4.24,0xE9482F,7,.93)
        ball(x,y,35.1,1.37,.87,1.46,gold,7,4)
    # The warm metal emblem catches the sun above the recessed door.
    b(0,21,62,21,1.8,9,0x623A22)
    b(0,22,62,19,1.2,8,jade)
    quad(p(-5,23,62),p(0,23,66),p(5,23,62),p(0,23,58),gold)
    quad(p(-2.4,23.2,62),p(0,23.2,64),p(2.4,23.2,62),p(0,23.2,60),cream)
    for i in [-1,1]:
        b(i*7.27,22.91,62,2.8,.46,.91,0xC5E18F)
        ball(*p(i*8.24,23,64.8),.46,.28,.47,gold,5,3)
    vine(*p(58,8,57),9)
    vine(*p(-55,9,51),6)
    bush(473,348,.84)
    bush(464,363,.58)
    bush(328,355,.49)
    planter(*p(-40,11,2.23),.92,0xC45E35)
    planter(*p(40,11,2.23),1.02,0x1D9795)
    for x,y in ((325,366),(476,365),(460,372),(288,377)):
        for j in range(12):
            col=craft.choice([0x42884A,0x6AB346,0x9EC536,0x609442])
            leaf(x,y,1,tau*j/12,craft.uniform(5,12),craft.uniform(.25,1.4),col)


def bank():
    p,b,bar = frame(211,335,-.165)
    shadow(222,373,.18,75,22,.46)
    b(0,0,61,117,84,122,0x334357)
    b(0,0,8,122,87,15,iron)
    b(0,0,123,122,86,8,metal)
    b(0,0,128,109,78,2,0x3F4B55)
    for s in (-1,1):
        bar((-51,s*36,130),(51,-s*36,130),3,iron)
        b(s*56,42,61,10,6,121,metal)
        b(s*54,45,68,2,1,102,steel)
        for h in [19,48,78,108]:
            b(s*56,44,h,12,6,6,iron)
            ball(*p(s*56,47,h),1.74,1.4,1.8,steel,6,3)
    b(0,43,39,64,6,77,iron)
    b(0,46,39,55,3,74,steel)
    b(0,48,35,48,2.31,68,0x191C29)
    b(0,49,17,31,2,31,0x292330)
    b(0,50,18,23,1.2,32,0x131728)
    b(0,51,25,1.5,.7,21,0x695840)
    for s in (-1,1):
        b(24.1*s,49.4,35,2.4,2.1,68,0xBC8548)
        b(27.1*s,48.6,35,2.1,2.2,68,0x65808C)
        b(26*s,50,11,6,2.8,16,0x485662)
        b(26*s,50,66,6,2.8,8,0x485662)
        b(25.8*s,50,53,3.2,2.8,5,0xF7BD5C)
        bar((13*s,51,20),(13*s,51,25),.82,0xC49258)
        b(40*s,43.3,43,15,3.8,67,0x495B6A)
        b(40*s,45.3,43,12,1.4,58,0x263B4E)
        for h in (18,20.5,23,63,65.5,68):
            b(40*s,46.1,h,10,1.43,1.35,0x6A8290)
        for h in (5,14,62.5,67):
            ball(*p(26*s,51.6,h),.94,.69,.87,0xBEA574,6,3)
        # Three painted cylinders visible through the guard rails.
        for j in range(3):
            bar(((38+j*2)*s,46,26),((38+j*2)*s,46,60),.72,0x3D837F if j==1 else 0xA27C42)
    b(0,50,71,54,2,2.8,0xBC8548)
    b(0,51.45,73.4,57,2,2.2,0xF6BE63)
    b(0,64,1.3,56,31,2,0x627176)
    for dy in (50,54,58,62,66,70,74,78):
        b(0,dy,2.7,55,1.45,1.38,iron)
    for s in (-1,1):
        b(26*s,65,3.2,3,31,.8,orange)
        for dy in (51,63,78):
            cylinder(*p(26*s,dy,3.7),.84,.42,iron,7)
        for dy in (58,69,80):
            bar((0,dy,3.62),(4*s,dy+2,3.62),.42,0xFFC45F,n=5)
    b(0,48,108,113,4,27,iron)
    b(0,50.2,108,107,.7,23,oak)
    b(0,51,108,103,1,20,0x173544)
    font={'I':[7,2,2,2,7],'T':[7,2,2,2,2],'E':[7,4,6,4,7],
          'M':[17,27,21,17,17], 'B':[6,5,6,5,6], 'A':[2,5,7,5,5],
          'N':[9,13,15,11,9], 'K':[5,5,6,5,5]}
    x=-47
    for ch in 'ITEM BANK':
        n=5 if ch=='M' else 4 if ch=='N' else 3
        for j,row in enumerate(font.get(ch,[])):
            for i in range(n):
                if row&(1<<(n-i-1)): b(x+2.45*i,52,114-j*3,2.55,1,3.12,gold)
        x+=2.45*(n+1)
    bar((0,44,84),(0,51,84),11,0xA65C22,12)
    bar((0,51,84),(0,53,84),9.4,gold,12)
    bar((0,53,84),(0,54,84),7.2,0x794126,12)
    bar((0,54,84),(0,54.4,84),6.2,0xDE8C29,12)
    bar((0,54.4,86),(0,55,86),2.45,dark,10)
    quad(p(-1.09,55,86),p(1.09,55,86),p(2.01,55,80),p(-2.01,55,80),dark)
    for s in (-1,1):
        for h in (78,90):
            b(38*s,43.15,h,45,1.2,.87,0x677982)
            ball(*p(49*s,44.35,h+2.4),.91,.71,.95,steel,6,3)
        b(42*s,43.4,84,25,2.5,4,0x24585D)
        for j in range(4):
            b(s*(34+5*j),45,84,2.4,.8,1.84,0x8BBEA4)
    vine(*p(56,48,105),13)
    vine(*p(50,49,101),8)
    vine(*p(-52,48,120),15)
    vine(*p(-45,48,121),10)
    for s in (-1,1):
        cylinder(*p(s*65,29,1),5,63,metal)
        for h in [12,52,61]:
            cylinder(*p(s*65,29,h),6.5,3,iron)
        bar((s*65,29,65),(s*57,29,65),6,steel)


def washroom():
    p,b,bar=frame(77,361,-.185)
    b(0,0,1,135,98,3,metal)
    for i in range(6):
        for j in range(6):
            b((i-2.5)*22,(j-2.5)*16,3,21.5,15.6,1,pick([0xC2B997,0xACA587,0xD3BB93]))
    b(0,-45,53,132,9,107,0xB5A790)
    for s in (-1,1):
        b(s*58,-4,54,9,90,105,0x9F8D73)
        b(s*58,44,54,13,10,107,cream)
        for z in [8,99]:b(58*s,44,z,15,12,9,copper)
    b(0,0,110,140,108,11,0x973D26)
    for i in range(6):
        b((i-2.5)*21.4,0,116,20,99,3,pick([0xBF512F,0xBD482A,0xCA6238]))
    b(0,50,115,141,5,8,0xF38950)
    b(0,-17,30,43,22,54,0xDDD5B9)
    b(0,-18,59,46,26,6,cream)
    x,y,z=p(0,12,7)
    cylinder(x,y,z,15,24,0xE7DDC1,n=14,top=21)
    cylinder(x,y,z+24,15,1,iron,14)
    ring(x,y,z+25,18,3.2,cream,16)
    b(0,47,92,56,4,19,sea)
    for dx in [-9,9]:
        bar((dx,49,96),(dx,51,96),2.7,cream,7)
        b(dx,51,88,5.2,2,8,cream)
    b(0,51,92,1.5,1,15,mint)


def fittings():
    # Enamel pipe barriers by the two doors.
    rails=[[(292,377),(291,356),(310,366),(318,383),(309,406)],
           [(180,389),(161,396),(154,426)]]
    for path in rails:
        for x,y in path:
            cylinder(x,y,.1,1.8,27,sea,n=8)
            cylinder(x,y,26,2.25,2.2,steel,n=8)
            cylinder(x,y,.1,3.1,3,metal,n=7)
            ring(x,y,3.4,2.24,.58,0x946136,8)
            ring(x,y,25.32,1.85,.48,0xE39A39,8)
            cylinder(x,y,28.2,1.46,.37,0xAFBBAD,n=7)
        for a,b in zip(path,path[1:]):
            for h in (9,22):
                beam((*a,h),(*b,h),1.48,0x32818A,n=6)
                beam((a[0]-.39,a[1]+.14,h+1.23),(b[0]-.39,b[1]+.14,h+1.23),.38,0x74B6AB,n=4)
                for t in (0.,.89):
                    def along(u):
                        return a[0]+(b[0]-a[0])*u,a[1]+(b[1]-a[1])*u,h
                    beam(along(t),along(t+.11),1.91,iron,n=7)
    # Faded post box and sawn log beside the gate.
    cylinder(276,380,0,10,18,wood,9,9)
    cylinder(276,380,18,8,1.2,0xDEAB69,9)
    ring(276,380,19,5,.32,oak,10)
    ring(276.6,380.3,19.4,2.9,.28,0xB8773E,9)
    ring(276.6,380.3,19.4,1.4,.26,0xB8773E,8)
    for a in [.32,2.66,3.45]:
        tri((276+cos(a)*8,380+sin(a)*4.8,19.45),(276+cos(a+.075)*8,380+sin(a+.075)*4.8,19.45),
            (276+cos(a)*3,380+sin(a)*1.8,19.45),0x814329)
    for i in range(13):
        a=tau*i/13
        beam((276+cos(a)*10,380+sin(a)*6,1),(276+cos(a+.07)*8.8,380+sin(a+.07)*5.32,16),
             .79,0x78382A,n=5,top=.48)
    shadow(277,380,.16,12,7,.28)
    for i in range(5):
        a=i*tau/5
        beam((276+cos(a)*12,380+sin(a)*7,1),(276+cos(a)*8,380+sin(a)*5,13),2.2,0x74402B,n=5)
    box(311,389,15,3.8,3.3,29,wood)
    box(311,389,33,15,7,13,red)
    box(311,389,39,18,9,3,0x973F2A)
    box(311,393,35,9,1,1.8,dark)
    box(311,393,30,6,1,3,cream)
    box(311,389,41,15,6,1.5,orange)
    box(319,388,41,1.6,1.8,12,dark)
    box(322,388,46,5.4,1.8,4.3,red)
    ball(311,394,29.8,.9,.61,.92,orange,7,3)
    box(311,393.61,29.86,8.88,.55,5.73,0x854732)
    box(311,394,29.86,7.72,.35,4.57,cream)
    for s in (-1,1):
        beam((311+3.75*s,394.3,32.08),(311,394.3,29.41),.37,0x975C31,n=5)
        box(311+s*6.41,392.63,32,.72,.83,10.4,0xE48359)
        ball(311+s*6.41,393.17,27.65,.56,.53,.62,steel,6,3)
        box(311+s*6.5,389,41.64,1.32,6.5,1.22,0x914027)
    box(311,393.49,35.95,9.63,.81,.69,0xFFAC63)
    box(311,393.38,34.08,9.3,.56,.54,0x9A3929)
    box(311,389.2,25.33,17.4,8,1.9,0x673526)
    box(311,389.2,23.85,7.3,6.6,1.81,0xBF763C)
    for z in [4.2,16,21]:
        box(311,389,z,4.85,4.52,2,0x40565C)
    for j in range(8):
        leaf(314,393,.8,j*tau/8,7+j%4,(4+j%6)/8,0x82B032 if j%2 else 0x4B8F41)
    for x,y,s in [(265,382,1),(271,388,.65),(262,388,.42),(485,354,.71),(480,358,.51)]:
        cylinder(x,y,.28,1.88*s,6*s,cream,n=7,top=1.4*s)
        ball(x,y,6*s,4.4*s,2.8*s,3.2*s,red,9,4)
        for dx,dy,dz in [(1.4,1,8.5),(-2.1,1.4,7.5),(1.6,-1,8.5)]:
            ball(x+dx*s,y+dy*s,dz*s,.93*s,.52*s,.64*s,cream,6,3)
    for x,y in [(280,393),(290,385),(168,421),(333,385),(464,375)]:
        for i in range(8):
            flowers(x+between(-8,8),y+between(-4,4),between(.91,1.48),pick(floral))


def path_edges():
    # Pebble beds and pale meadow flowers along the banks, leaving the
    # usable walking corridor, pickup spots and quest characters unobstructed.
    for x,y in [(253,411),(275,424),(295,398),(313,412),(341,406),
                (385,401),(386,420),(421,399),(431,413),(452,386),(477,382)]:
        for i in range(9):
            dx,dy=between(-11,11),between(-4,4)
            r=between(.68,2.86)
            patch(x+dx+.53,y+dy+.25,.19,r*1.1,r*.74,0xA79861,5)
            cylinder(x+dx,y+dy,.2,r,.19*r,pick([0xD0B36D,0xE4C882,0xCDB679,0xEDDBA1]),n=5,top=r*.89)
    for x,y,s in [(212,427,.78),(268,410,.82),(310,428,.76),(335,386,.77),
                  (329,475,.68),(402,451,.58),(492,389,.95),(464,446,.71)]:
        for j in range(15):
            dx,dy=between(-12,12)*s,between(-6,6)*s
            leaf(x+dx,y+dy,.24,between(0,tau),between(3,8)*s,between(.6,1.8),pick([0x76AF40,0xA6BE4E,0x489751]))
            if j%3==0:
                h=between(5,9)*s
                beam((x+dx,y+dy,.36),(x+dx+s,y+dy,h),.31,0x587C37,4)
                blossom(x+dx+s,y+dy,h,between(1.64,2.84)*s,
                        pick([0xFFF9CD,0xFFF1BA,0xFFAB47]) if x%2 else pick([0x999CFF,0xDBE0FF,0x9366E2]))


def pond():
    # Rock shelf and the drain at the north rim.
    for i in range(20):
        x=355+i*23
        y=between(26,54)
        r=between(18,30)
        cylinder(x,y,.1,r,between(72,154),pick([0xB67E56,0x9A674D,0xA67358]),7,top=r*.75)
        ball(x,y+10,13,r,r*.54,25,pick([0xAC7953,0xBA8859]),7,4)
        if i%3==1:bush(x,y+20,.77,.95)
    box(735,50,36,31,23,73,iron)
    box(731,62,34,18,3,63,0x151927)
    for x in [717,745]:box(x,62,33,5,7,69,steel)
    coast=[(781,100),(709,93),(664,83),(627,84),(605,103),(571,112),(512,123),
           (477,137),(451,157),(468,180),(545,206),(602,221),(632,260),(684,289),
           (694,320),(785,346)]
    for a,b in zip(coast,coast[1:]+coast[:1]):
        def water(q,k):
            return q[0]*(1-k)+716*k, q[1]*(1-k)+173*k, .37
        for j,col in enumerate([0xA4E4C8,0x5AD6C4,0x36B7B7,0x2797A7,0x2984A0]):
            lo,hi=[0,.04,.15,.29,.58,1][j:j+2]
            quad(water(a,lo),water(a,hi),water(b,hi),water(b,lo),col)
        beam((*a,.75),(*b,.75),3.5,0x916653,5)
        for i in range(5):
            s=(i+between(-.4,.4))/5
            x,y=a[0]+s*(b[0]-a[0]),a[1]+s*(b[1]-a[1])
            ball(x,y,2,between(4,10),between(3,6),between(3,8),pick(stone),6,3)
    for x,y in [(572,155),(586,163),(595,154),(716,242),(739,221),(661,106)]:
        for i in range(5):
            r=between(2.6,6.1)
            a=x+between(-9,9)
            b=y+between(-6,6)
            cylinder(a,b,.6,r,.37,0x4D9876,n=8)
            cylinder(a-.5,b-.33,.98,r*.92,.1,0x85B946,n=8)
        ball(x,y,2.2,2.8,1.8,2.5,0xFFE1E4,7,4)
    for i in range(94):
        x,y=between(523,765),between(119,271)
        if y>184+(x-555)*.62:continue
        patch(x,y,.43,between(2,13),between(.38,1.2),pick([0xB8F1D8,0x72D4CA,0x6ABBC4]),4)
    box(641,75,3,47,18,6,iron)
    for x in range(620,664,6):
        box(x,75,6,3,17,2,metal)
    for x,y in [(457,174),(496,193),(538,210)]:
        p,b,bar=frame(x,y,.54)
        b(0,0,6,43,31,11,wood)
        b(0,0,12,38,25,1,0x774332)
        for s in [-1,1]:
            b(22*s,0,12,3.3,33,5,iron)
            b(0,15*s,12,43,3.2,5,iron)
        for j in range(6):grass(*p(between(-14,14),between(-9,9),0)[:2],2.4,1.16,12.6)
    patch(268,184,.21,82,36,0xA26A43)
    for i in range(3):
        for j in range(3):
            x,y=216+29*i+8*j,165+18*j-3*i
            patch(x,y,.28,15,8,0xCE8750)
            ball(x,y,4,6.5,4.7,7,0xD05E31,8,4)
            grass(x,y,2.6,1.18,9)


def woods():
    for x,y in [(21,135),(49,85),(98,64),(138,36),(192,59),(245,34),(301,58),
                (22,229),(66,167),(111,122),(147,100),(5,298),(22,278),
                (712,418),(757,430),(754,379),(782,508),(731,662),(779,623),
                (707,714),(28,699),(4,627),(-25,512)]:
        tree(x,y,between(.91,1.4),between(.84,1.03))
    for i in range(48):
        x,y = pick([(between(12,125),between(126,212)), (between(691,767),between(340,607)),
                    (between(24,331),between(12,64)),(between(1,130),between(584,655))])
        bush(x,y,between(.77,1.45),between(.8,1.18))
    for x,y in [(162,123),(299,65),(639,307),(184,198),(709,419),(84,559)]:
        for j in range(5):
            ball(x+between(-18,18),y+between(-7,7),3,between(5,15),between(4,7),
                 between(6,13),pick(stone),7,3)
        bush(x+13,y+2,.85)


def build(residence=house):
    garden()
    pond()
    woods()
    residence()
    bank()
    washroom()
    fittings()
    path_edges()

if __name__ == '__main__':
    build()
    save('city',W,H)
