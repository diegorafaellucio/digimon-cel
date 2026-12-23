"""Malha inicial do conjunto de áreas sem modelagem individual.
Lê os dados de câmera, piso, textura de materiais e máscaras do disco.
Escreve apenas geometria, cores de material e sombras. A câmera é fixa.
Uso: python -B pc/terrenos.py [MAYO04A TUNN01 ...]
"""
from pathlib import Path
import os, sys, struct, zlib, math, random
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import cv2

raiz=Path(__file__).resolve().parent
dados=raiz/'recursos'
sys.path.insert(0,str(raiz.parent/'src/maps'))
sys.dont_write_bytecode=True
import scene as geo
from scene import tri, quad, beam, ball, cylinder, box, shadow, tint
from math import cos, sin, tau
cv2.setNumThreads(1)

def placas():
    raw=(dados/'ilha/rotas.bin').read_bytes()
    assert raw[:4]==b'DWI1'
    i=6
    for _ in range(struct.unpack_from('<H',raw,4)[0]):
        id,w,h,n=struct.unpack_from('<3H12s',raw,i)
        n=n.rstrip(b'\0').decode()
        i+=18
        inv=np.frombuffer(raw,'<f4',9,i+36).reshape(3,3)
        i+=72+88
        grade=np.frombuffer(raw,np.uint8,10000,i).reshape(100,100)
        i+=10000
        i+=1+19*raw[i]
        yield n,w,h,inv,grade
    assert i==len(raw)

def cor(c):
    r,g,b=map(int,c)
    return r*65536+g*256+b

def terreno(m):
    nome,w,h,inv,grade=m
    cod=nome[:4]
    rand=random.Random(zlib.crc32(nome.encode()))
    U=rand.uniform
    geo._faces.clear()
    geo._shadows.clear()
    tex=cv2.imread(str(dados/'atlas'/(nome+'.png')),cv2.IMREAD_UNCHANGED)
    assert tex.shape==(h,w,4)
    rgb=tex[:,:,2::-1].copy()
    alpha=tex[:,:,3].astype(np.float32)
    pl=dados/'ilha'/(nome+'.png')
    frente=cv2.imread(str(pl),0) if pl.is_file() else np.zeros((h,w),np.uint8)
    neve=cod in ('FRZL','ICSA')
    fabrica=cod in ('FACT','MGEN','SAIB','GOMI','STIC')
    caverna=cod in ('TUNN','DGHA','CHKA','OGRE','ICSA')
    sala=cod in ('ROOM','YAKA','TEND','OMOC')
    mato=cod in ('MAYO','TROP','TWNA','TWNB','GIAS','MIHA','KODA','LEOM','MIST','GCAN','BETL','GKYO')
    y,x=np.ogrid[:h,:w]
    def trans(k):return inv[k,0]*x+inv[k,1]*y+inv[k,2]
    z=trans(2)
    def idx(k):return np.floor(trans(k)/np.where(abs(z)<1e-9,1e-9,z)).astype(np.int32)
    c,l=idx(0),idx(1)
    livre=(c>=0)&(c<100)&(l>=0)&(l<100)&(grade[l.clip(0,99),c.clip(0,99)]!=128)
    # O afastamento das células navegáveis delimita cortes de rocha,
    # margens e paredes. Os valores na superfície aberta são subpixel.
    dist=cv2.distanceTransform((~livre).astype('uint8'),cv2.DIST_L2,5)
    rc,gc,bc=rgb.astype(np.float32).transpose(2,0,1)
    verde=(gc>rc*1.1)&(gc>bc*1.16)&(gc>42)
    agua=(bc>rc*1.32)&(gc>rc*1.18)&(bc>85)&(bc>gc*.92)
    grama=verde&(gc>93)
    def suave(t,s): return cv2.GaussianBlur(t.astype('float32'),(0,0),s)
    d=suave(dist.clip(0,70),4.2)
    volume=suave(alpha,3.8)*.13+suave(verde,9)*13
    declive=(d/22).clip(0,1)
    altura=(d*.43+volume*declive)*(0.50 if sala or fabrica else 1.)
    if not (fabrica or sala or neve):
        altura*=1-.98*suave(agua,5.0)
    altura=np.maximum(altura,suave(frente,2.7)*.68)
    altura+=suave(alpha,4)*.002
    # O terreno inclui relevo não navegável e faces triangulares irregulares.
    # O bit 24 usa a textura do mapa sobre este material. Detalhes usam pigmento sólido.
    passo=7 if w*h>260000 else 6
    xx,yy=np.meshgrid(np.linspace(0,w,math.ceil(w/passo)+1),np.linspace(0,h,math.ceil(h/passo)+1))
    rng=np.random.default_rng(zlib.crc32(nome.encode()))
    for a in (xx,yy):
        a[1:-1,1:-1]+=rng.uniform(-1.45,1.45,a[1:-1,1:-1].shape)
    P=altura[yy.astype(int).clip(0,h-1),xx.astype(int).clip(0,w-1)]
    v=np.stack((xx,yy+.8*P,P),axis=-1).reshape(-1,3)
    f=np.arange(xx.size).reshape(xx.shape)[:-1,:-1].flatten()
    k=xx.shape[1]
    face=np.stack((f,f+1,f+k+1,f,f+k+1,f+k),axis=1).reshape(-1,3)
    face=face.reshape(-1,6)
    alt=rng.random(len(f))>.5
    face[alt]=f[alt,None]+np.array([0,1,k,k,k+1,1])
    face=face.reshape(-1,3)
    xy=np.stack((xx,yy),-1).reshape(-1,2)[face].mean(1).astype(int)
    pal=cv2.blur(rgb,(5,5))[xy[:,1].clip(0,h-1),xy[:,0].clip(0,w-1)].astype(np.uint32)
    buf=np.empty((len(face),10),'<f4')
    buf[:,:9]=v[face].reshape(-1,9)
    buf.view('<u4')[:,9]=(1<<24)|(pal[:,0]<<16)|(pal[:,1]<<8)|pal[:,2]
    geo._faces.extend(buf.tobytes())
    def ponto(x,y,dz=0):
        t=altura[int(y),int(x)]+dz
        return x,y+.8*t,t
    # A silhueta de cada folha tem uma dobra longitudinal e ponta inclinada.
    def folha(p,a,r,za,larg,c):
        x,y,z=p
        u,v=cos(a)*r,sin(a)*r*.61
        l1,l2=sin(a)*larg,-cos(a)*larg*.61
        ponta=(x+u,y+v,z+za)
        meio=(x+u*.51,y+v*.51,z+za*.56+r*.15)
        d=(x+u*.48+l1,y+v*.48+l2,z+za*.47+r*.09)
        e=(x+u*.48-l1,y+v*.48-l2,z+za*.47+r*.09)
        tri(p,d,meio,c);tri(d,ponta,meio,c)
        cor2=tint(c,.77)
        tri(p,e,meio,cor2);tri(e,ponta,meio,cor2)
    def rocha(p,r,c):
        x,y,z=p
        n=rand.randint(5,8)
        a0=U(0,2)
        cima=(x+r*U(-.18,.18),y,z+r*U(.75,1.18))
        def anel(z1,raio):
            pts=[]
            for j in range(n):
                a=tau*j/n+a0
                b=r*raio*U(.82,1.12)
                pts.append((x+b*cos(a),y+.64*b*sin(a),z+z1*r+U(-.13,.13)*r))
            return pts
        base,top=anel(-.27,1.),anel(.48,.79)
        for j in range(n):
            quad(base[j-1],base[j],top[j],top[j-1],c)
            tri(top[j-1],top[j],cima,tint(c,1.12))
        shadow(x,y,z+.2,r*1.4,r*.86,.32)
    def pontos(mask,p):
        rows,cols=np.where(mask)
        if not len(rows):return []
        pick=rng.choice(len(rows),min(int(len(rows)/p+.5),len(rows)),replace=False)
        return list(zip(cols[pick].tolist(),rows[pick].tolist()))
    escuro=(rc+gc+bc)<120
    if mato:
        # Troncos e folhagem ficam nos maciços fora da trilha, nunca nos portais.
        macico=(dist>17)&verde&(suave(verde,7)>.73)&(gc<159)
        for x,y in pontos(macico,370):
            p=ponto(x,y,1)
            size=U(8.,18.)
            corfolha=cor(rgb[y,x])
            corfolha=tint(corfolha,U(1.05,1.34))
            x0,y0,z0=p
            beam((x0,y0,z0-3),(x0,y0,z0+size*.54),size*.17,0x594436,5,size*.1)
            shadow(x0,y0,z0,size,size*.63,.26)
            for j in range(8):
                folha((x0,y0,z0+size*.46),tau*j/8+U(-.3,.3),size*U(.72,1.29),U(-.24,.68)*size,size*.24,tint(corfolha,U(.8,1.15)))
        for x,y in pontos(grama&(dist<4)&(suave(grama,3)>.84),164):
            p=ponto(x,y,.05)
            b=cor(rgb[y,x])
            for j in range(4):
                folha(p,j*1.55+U(-.38,.38),U(1.7,4.7),U(1.3,4.8),.71,tint(b,U(.64,1.09)))
            if rand.random()<.032:
                q=(x,p[1],p[2]+3.8)
                beam(p,q,.26,0x428456,4)
                flor=rand.choice([0xffbfb2,0xffd362,0xb5a2fa,0xfff1c2])
                for j in range(5):folha(q,tau*j/5,1.9,.45,.72,flor)
        for x,y in pontos(agua&(suave(agua,5)>.9),420):
            x0,y0,z0=ponto(x,y,.35)
            tri((x0-3,y0,z0),(x0,y0+.64,z0),(x0+U(3,11),y0,z0+.16),0x95dce1)
    if neve or caverna or mato:
        borda=(dist>9)&(dist<52)&(~escuro)&(np.abs(gc-rc)<48)&(np.abs(bc-gc)<59)&(~verde)&(~agua)
        if mato:
            borda&=(rc>gc)&(gc<160)&(rc<195)
        for x,y in pontos(borda,850 if mato else 370):
            r=min(U(3.7,11.5),dist[y,x]*.6)
            rocha(ponto(x,y),r,cor(rgb[y,x]))
        for x,y in pontos(livre&(~escuro)&(~verde)&(np.abs(gc-bc)<64),1200):
            rocha(ponto(x,y),U(.75,2.1),tint(cor(rgb[y,x]),U(.82,1.01)))
        if caverna:
            for x,y in pontos_cristal(borda,rc,gc,bc,pontos):
                for _ in range(3):
                    p=ponto(x,y)
                    a,b,c=p
                    r=U(2,4)
                    beam(p,(a+U(-6,6),b+U(-3,4),c+r*U(3,6)),r,tint(cor(rgb[y,x]),1.18),5,.3)
    if sala or fabrica or caverna or cod in ('TWNA','TWNB'):
        # Recria trechos retos de vigas, corrimãos, perfis e tubulações.
        lum=cv2.cvtColor(rgb,cv2.COLOR_RGB2GRAY)
        edges=cv2.Canny(lum,85,175)
        lines=cv2.HoughLinesP(edges,1,math.pi/240,35,minLineLength=32,maxLineGap=4)
        ocupado=np.zeros_like(lum)
        if lines is not None:
            for x,y,b,c in lines[:,0,:][:620]:
                i,j=(int(x)+b)//2,(int(y)+c)//2
                if ocupado[j,i] or dist[j,i]<3 or verde[j,i] or escuro[j,i]:continue
                u,v=float(b-x),float(c-y)
                tam=math.hypot(u,v)
                if tam>200 or abs(int(lum[y,x])-int(lum[c,b]))>105:continue
                if abs(float(altura[y,x]-altura[c,b]))>22:continue
                raio=U(.68,1.6)
                corv=tint(cor(rgb[j,i]),1.12)
                beam(ponto(x,y,raio),ponto(b,c,raio),raio,corv,6)
                if fabrica or sala:
                    for a1 in [.05,.95]:
                        xi,yi=x+u*a1,y+v*a1
                        ball(*ponto(xi,yi,raio*2.2),raio*1.24,raio,raio,0x98acc1,5,2)
                cv2.line(ocupado,(int(x),int(y)),(int(b),int(c)),1,6)
    num=len(geo._faces)//40
    extra=num-len(face)
    sombras=len(geo._shadows)//24
    assert 0<num<500000 and sombras<30000
    pasta=dados/'terrenos'
    arquivo=pasta/(nome+'.mesh')
    tmp=arquivo.with_suffix('.temp')
    tmp.write_bytes(struct.pack('<4s4I',b'DWC2',w,h,num,sombras)+geo._faces+geo._shadows)
    tmp.replace(arquivo)
    return nome,w,h,len(face),extra,sombras
def pontos_cristal(borda,r,g,b,pontos):
    return pontos(borda & (b>r+9) & (b>g+3),1800)
if __name__=='__main__':
    (dados/'terrenos').mkdir(exist_ok=True)
    sob_medida=set('ROOM05A ROOM05B ROOM20 ROOM10 ROOM02 ROOM12 ROOM13 ROOM19 TEND01 TEND02 ROOM11 TWNA01 TWNB01 ROOM08 TRAI00 MAYO00 MAYO01 MAYO02 MAYO03 MAYO01_2 MAYO02_2 FRZL01 FRZL02 TROP01 TROP02 TROP03 TROP04 TROP06 ROOM04 TOPN01 TROP00 TROP05 MIHA05 TUNN04 TUNN05 TUNN06 TUNN07 TUNN08 TUNN09 ROOM14 TUNN01 TUNN02 TUNN10 TUNN07_2 TUNN07_3 TUNN08_2 TUNN08_3 TUNN03 TUNN03_2 ROOM06 ROOM07 GIAS05 GIAS06A GIAS06B GIAS01 FACT01 FACT02 FACT03 FACT04 FACT05 FACT06 FACT07 FACT08A FACT08B FACT09 FACT10 FACT11A FACT11B GCAN01 GCAN02 GCAN03 GCAN04 GCAN04_2 GCAN05 GCAN06 GCAN07 GCAN08_1 GCAN08_2 GCAN09 GCAN10 OGRE00 OGRE01 OGRE02 OGRE03 OGRE04 OGRE10 OGRE11 FRZL16 FRZL17 MAYO04A MAYO04B MAYO05 MAYO06 MAYO11 MAYO10 MAYO08A MAYO08B DGHA01 DGHA02 GIAS00 GIAS02 GIAS03 GIAS04 GIAS07 GIAS08 GIAS09 LEOM01 LEOM02 KODA00 KODA01 KODA02 KODA03 KODA04 KODA05 KODA06 KODA07 KODA08 MIHA00 MIHA01 MIHA02 MIHA03 MIHA04A MIHA04B MIHA06 FRZL03 FRZL04 FRZL05 FRZL06 FRZL07 FRZL08 FRZL12 FRZL13 FRZL14 FRZL15 FRZL18 ICSA01 ICSA02 ICSA03 ICSA04 ICSA05 ICSA06 ICSA07 ICSA08 BETL01 BETL02 BETL03 BETL04 GOMI01 GOMI02 GKYO01 GKYO02 OMOC01 OMOC02 OMOC03 OMOC04 OMOC05 OMOC06 OMOC07 OMOC08 GCAN11 MIST01 MIST02 MIST03 MIST04 MIST05 MIST06 MIST07 STIC01 STIC02'.split())
    jobs=[m for m in placas() if m[0] not in sob_medida and (not sys.argv[1:] or m[0] in sys.argv[1:])]
    with ProcessPoolExecutor(max_workers=min(len(jobs),8)) as pool:
        print('codigo largura altura terreno detalhes sombras',flush=True)
        for res in pool.map(terreno,jobs):
            print(*res,flush=True)
