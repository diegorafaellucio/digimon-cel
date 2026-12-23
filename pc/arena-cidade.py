"""Arena da Cidade Arquivo • gerar com python -B pc/arena-cidade.py.

STDDAT/T_TOGI.TMD, objeto zero: vinte setores de chapa em três patamares
concêntricos, raios 640, 1280 e 2000. Segundo objeto: doze refletores.
O alambrado e a plateia são recuados para a câmera fixa do PC. Os três
painéis de espectadores de T_TOGI.TIM inspiram a disposição dos ATCs locais.
"""
from math import pi, tau, sin, cos, hypot
from random import Random
from struct import unpack

import numpy as np

from loja2 import PC, scene, salvar, mix
from scene import tri, quad, box, cylinder, beam, shadow, tint


CX, CY, K = 256, 165, .437
preto, noite, ferro, aco = 0x0b1426, 0x192337, 0x374859, 0x647f94
prata, gelo, branco = 0xa8c9d2, 0xdaf8ed, 0xfff6da
azul, ciano, vermelho, rubi = 0x1f59a0, 0x48e1f3, 0xe73f35, 0x972a34
ouro, luz, cobre = 0xf1a236, 0xffe281, 0xa35024
rng = Random(0)


def arco(a, r, z=0):
    return CX+r*cos(a), CY+K*r*sin(a), z


def faixa(a, b, r, s, z, cor, h=None):
    h = z if h is None else h
    quad(arco(a,r,z),arco(b,r,z),arco(b,s,h),arco(a,s,h),cor)


def anel(r, s, z, cor, n=160):
    for i in range(n):
        faixa(i*tau/n,(i+1)*tau/n,r,s,z,cor)


def chao(x,y):
    # Reflexo dos refletores dos dois times na superfície escovada.
    t = max(0,1-hypot((x-CX)/250,(y-CY)/100))
    c = mix(0x4c647d,0xb8c4c8,t**.65)
    for a,b,r,d,cor,m in [(111,149,71,60,0x69cdf5,.52),
                         (387,147,74,57,0xf8a773,.54),
                         (270,107,102,35,0xdce8e6,.56),
                         (210,214,91,32,0x9ad0dc,.51)]:
        c = mix(c,cor,max(0,1-hypot((x-a)/r,(y-b)/d))**1.7*m)
    f = .99+.018*sin(.09*x-.38*y)+.014*sin(.22*x+.047*y)
    return tint(c,f+rng.uniform(-.018,.018))


def brasa(p, fundo, meio, topo):
    """Brasão em forma de chama com os três chifres de Greymon."""
    for d in (-1,1):
        def pol(pts, cor, z):
            q = [p(a*d,b,z) for a,b in pts]
            for i in range(2,len(q)):
                tri(q[0],q[i-1],q[i],cor)
        pol([(0,-10),(14,-10),(20,-6),(15,7),(9,13),(0,17)],fundo,0)
        pol([(5,-8),(27,-21),(20,-5),(13,1)],fundo,0)
        pol([(0,-27),(7,-8),(0,3)],fundo,0)
        pol([(0,-8),(8,-6),(15,-9),(11,1),(0,6)],meio,.055)
        pol([(0,-24),(5,-7),(0,1)],meio,.055)
        pol([(10,-7),(24,-18),(18,-7),(14,-3)],meio,.055)
        pol([(1,6),(10,1),(7,8),(1,12)],meio,.055)
        pol([(3,-1),(13,-6),(9,-1),(6,1)],fundo,.11)
        pol([(1,5),(9,1),(7,5),(1,9)],topo,.16)
        pol([(1,14),(9,10),(6,15),(1,17)],topo,.16)


def pista():
    quad((-4,-26,-22),(516,-26,-22),(516,324,-22),(-4,324,-22),preto)
    for i in range(20):
        a = (i-.5)*tau/20
        b = a+tau/20
        cor = azul if cos((a+b)/2)<0 else rubi
        # As emendas radiais são chapas de aço, com duas arestas de alturas
        # diferentes para que mesmo as juntas mais finas segurem o brilho.
        for r,s in ((0,64),(64,128),(128,200)):
            m = round(s/8)
            for k in range(m):
                u = a+(b-a)*k/m
                v = a+(b-a)*(k+1)/m
                for j in range(r,s,4):
                    x,y,_=arco((u+v)*.5,j+2)
                    c=chao(x,y)
                    if j:
                        faixa(u,v,j,j+4,0,c)
                    else:
                        tri((CX,CY,0),arco(u,4),arco(v,4),c)
            if r:
                faixa(a,b,r-.5,r+.5,.04,0x39465c)
                faixa(a,b,r+.48,r+.9,.05,prata)
            if r==0:continue
            for des,c in ((0,0x344656),(.55,prata)):
                quad(arco(a+des/r,r,.061),arco(a+(des+.55)/r,r,.061),
                     arco(a+(des+.55)/s,s,.061),arco(a+des/s,s,.061),c)
            for q in (r+4,s-5):
                if q>179:continue
                for d in (-1,1):
                    x,y,z=arco(a+d*3.9/q,q,.078)
                    cylinder(x,y,z,1.18,.1,ferro,7)
                    cylinder(x-.13,y-.09,z+.1,.76,.09,prata,6)
        # Chapas de retenção, placas lacadas e iluminação no fosso.
        faixa(a,b,200,200,-9,ferro,0)
        faixa(a,b,200,226,-9,0x232e40)
        faixa(a,b,227,299,-9,0x121d30)
        faixa(a,b,199,201,.08,noite)
        faixa(a+.004,b-.004,190,199,.08,cor)
        faixa(a+.014,b-.014,192,194,.13,ciano if cor==azul else 0xff9457)
        faixa(a+.045,b-.045,196,197,.14,branco)
        for k in range(7):
            q=a+(k+.5)*(b-a)/7
            faixa(q-.009,q+.009,201,211,-8.5,aco)
            faixa(q-.007,q+.009,201,211,-8.3,ferro)
        for d in (a+.021,b-.021):
            x,y,z=arco(d,195,.18)
            cylinder(x,y,z,1.75,.26,noite,8)
            cylinder(x,y,z+.26,1.04,.37,prata,6)
    anel(187.8,189.5,.11,prata)
    anel(183,187.8,.11,noite)
    anel(181,183,.11,0xffbe46)
    anel(177.5,178.5,.11,0xf5efcb)
    for j in range(100):
        q=j*tau/100
        faixa(q,q+.033,184.3,186.6,.14,luz if j%5==0 else aco)
    for j in range(12):
        q=(j+.5)*tau/12
        for i in range(3):
            a=q+.037*(i-1)
            quad(arco(a-.015,165,.12),arco(a+.015,165,.12),
                 arco(a+.004,174,.12),arco(a-.024,174,.12),0xe5e8cc)
    # Marca do centro, com divisória pintada até a borda externa.
    for d in (-1,1):
        for i in range(8):
            y=CY+d*(21.5+i*7.07)
            box(CX,y,.18,1.37,4.3,.09,0xdfebe2)
        x=CX+83*d
        for j in range(3):
            c=(azul if d<0 else rubi) if j==0 else gelo
            for q in (-1,1):
                a=x+j*5*d
                quad((a,CY,.21),(a+2*d,CY,.21),(a+9*d,CY+13*q,.21),(a+7*d,CY+13*q,.21),c)
    anel(42.3,44,.22,gelo,100)
    anel(38.2,42.3,.22,0x44596e,100)
    anel(36,38.2,.22,0xe9bb58,100)
    brasa(lambda x,y,z:(CX+x*1.18,CY+(y+4)*K*1.27,.24+z),0x2a4763,0xc57639,0xffe198)


def visiveis(faces):
    # O mapa do PC é rasterizado a 4x. Conservar a geometria da silhueta,
    # as faces grandes e as amostras realmente visíveis. Isso evita gravar
    # milhares de triângulos internos de pele/roupa por personagem.
    n=len(faces)
    a,b,c=faces.transpose(1,0,2)
    u,v=b-a,c-a
    area=u[:,0]*v[:,1]-u[:,1]*v[:,0]
    lo=np.ceil(faces[:,:,:2].min(axis=1)*4-.502).astype(int)
    hi=np.floor(faces[:,:,:2].max(axis=1)*4-.498).astype(int)
    largura,altura=np.maximum(hi-lo+1,0).T
    totais=largura*altura
    f=np.repeat(np.arange(n),totais)
    k=np.arange(len(f))-(totais.cumsum()-totais)[f]
    x=lo[f,0]+k%largura[f]
    y=lo[f,1]+k//largura[f]
    dx=(x+.5)*.25-a[f,0]
    dy=(y+.5)*.25-a[f,1]
    s=(dx*v[f,1]-dy*v[f,0])/area[f]
    t=(dy*u[f,0]-dx*u[f,1])/area[f]
    dentro=(s>=-.001)&(t>=-.001)&(s+t<=1.001)
    p=(x-x.min()+(x.max()-x.min()+1)*(y-y.min()))[dentro]
    z=(a[f,2]+u[f,2]*s+v[f,2]*t)[dentro]
    maximo=np.full(1+p.max(initial=0),-np.inf)
    np.maximum.at(maximo,p,z)
    usar=area<-.17
    usar[f[dentro][z>=maximo[p]-.012]]=True
    return usar


def espectador(id,x,y,largura,altura,angulo,brilho,frente):
    """Um quadro de repouso dos ATCs do disco na escala da arquibancada.

    Só são necessárias as faces voltadas para a câmera, com os materiais
    originais amostrados no centro dos triângulos da textura do ATC.
    """
    with (PC/'recursos/atores'/f'{id}.atc').open('rb') as f:
        tag,numero,w,h,nt,na,n,parado,andar,ataque=unpack('<4s9I',f.read(40))
        assert tag==b'ATC1' and numero==id
        total=parado+andar+ataque
        pal=np.frombuffer(f.read(nt*4),np.uint8).reshape(-1,4)
        atlas=np.frombuffer(f.read(w*h*na),np.uint8).reshape(na,h,w)
        expressao=f.read(total)[0]
        mapa=atlas[expressao] if na else None
        partes=[]
        for _ in range(n):
            nv,ni,nf=unpack('<3I',f.read(12))
            buf=f.read(nv*40)
            pts=np.frombuffer(buf,dtype='<f4').reshape(-1,10)
            mat=np.frombuffer(buf,dtype=np.uint8).reshape(-1,40)
            ids=np.frombuffer(f.read(ni*2),'<u2').reshape(-1,3)
            flex=np.frombuffer(f.read(nf*2),'<u2')
            pose=np.frombuffer(f.read(48),'<f4').reshape(3,4)
            xyz=pts[:,:3].copy()
            if nf:
                xyz[flex]=np.frombuffer(f.read(nf*12),'<i2').reshape(-1,6)[:,:3]/32
            f.seek((total-1)*(48+12*nf),1)
            u,v,g=(pose[:,:3]@xyz.T+pose[:,3:4])
            lado=u*cos(angulo)+g*sin(angulo)
            prof=g*cos(angulo)-u*sin(angulo)
            vert=np.stack((lado,.29*prof-.957*v,.957*prof+.29*v),axis=1)
            partes.append((vert,ids,mat,pts))
    base=np.concatenate([v for v,*_ in partes])
    xmin,ymin,_=base.min(axis=0)
    xmax,ymax,_=base.max(axis=0)
    fator=min(largura/(xmax-xmin),altura/(ymax-ymin))
    shadow(x,y+.8,1,.47*(xmax-xmin)*fator,2.7,.72)
    formas=[]
    cores_partes=[]
    for vert,idx,mat,pts in partes:
        vert=vert*fator
        vert[:,0]+=x-(xmax+xmin)*.5*fator
        vert[:,1]+=y-ymax*fator
        vert[:,2]=(8.6 if frente else 3.3)+vert[:,2]*.129
        tri3=vert[idx]
        a,b,c=tri3.transpose(1,0,2)
        proj=(b[:,0]-a[:,0])*(c[:,1]-a[:,1])-(b[:,1]-a[:,1])*(c[:,0]-a[:,0])
        visivel=proj<-.001
        tri3=tri3[visivel]
        idx=idx[visivel]
        if len(idx)==0:continue
        u,v=np.rint(pts[idx,6:8].mean(axis=1)).astype(int).T
        solido=mat[idx[:,0],36]==255
        if mapa is not None:
            tex=pal[mapa[v.clip(0,h-1),u.clip(0,w-1)]]
        else:
            assert np.all(solido)
            tex=np.zeros((len(idx),4),dtype=np.uint8)
        cores=np.where(solido[:,None],mat[idx,32:35].mean(axis=1),tex[:,:3])
        cores=cores*brilho+np.array([12,20,35])*(1-brilho)
        cores=np.rint(cores).clip(0,255).astype(int)
        rgb=cores[:,0]*65536+cores[:,1]*256+cores[:,2]
        opaca=solido|(tex[:,3]>0)
        formas.append(tri3[opaca])
        cores_partes.append(rgb[opaca])
    faces=np.concatenate(formas)
    pigmento=np.concatenate(cores_partes)
    usar=visiveis(faces)
    faces[:,:,1]+=.8*faces[:,:,2]
    for f3,cor in zip(faces[usar],pigmento[usar]):
        tri(*f3,int(cor))


def torcida():
    # Duas galerias com assentos entre as vigas. Como a câmera é fixa,
    # os espectadores são ordenados pela profundidade da fileira.
    def fundo(a,b,r,z,h,c):
        # A câmera vê esta parede através da arquibancada. Recuar em Z
        # conservando as arestas na sua posição projetada.
        def p(t,v):
            x,y,_=arco(t,r)
            d=-7+v*.052
            return x,y+.8*(d-v),d
        quad(p(a,z),p(b,z),p(b,h),p(a,h),c)
    for j in range(24):
        a=pi+j*pi/24; b=a+pi/24
        fundo(a,b,261,-10,104,noite)
        fundo(a,b,246,-9,9,ferro)
        fundo(a,b,247,9,15,0x2a4051)
        faixa(a,b,228,228,-9,ferro,1)
        faixa(a,b,228,247,1,0x203447)
        for z in [7,29,52]:
            fundo(a,b,259,z,z+2,0x274964)
            fundo(a,b,258,z,z+.49,aco)
    fileira=(34,45,17,19,31,48,21,11,46,22,32,14,18,27,8,2,33,23)
    for i,id in enumerate(fileira):
        x=CX+(i-8.5)*22.7
        y=CY-K*(231**2-(x-CX)**2)**.5+1.3
        if id in (31,2):y-=3.5
        espectador(id,x,y,23.2,21 if id in (45,31,11,18,2) else 29,
                   (CX-x)*.005+rng.uniform(-.24,.24),.87,True)
    for i,id in enumerate((40,12,26,51,20,54,7,6,47,10,49,27)):
        x=CX+(i-5.5)*35
        y=CY-K*(253**2-(x-CX)**2)**.5-8
        espectador(id,x,y,35.5,32,(CX-x)*.005,.64,False)


def rede():
    # Malha losangular nas laterais, com a frente rebaixada para ver a luta.
    for i in range(20):
        a=pi+i*pi/20; b=a+pi/20
        cor=azul if i<10 else rubi
        led=ciano if i<10 else 0xff995a
        faixa(a,b,221,221,-9,ferro,1)
        faixa(a,b,220,220,-6,preto,-.5)
        faixa(a+.008,b-.008,219,219,-4.7,led,-2.2)
        faixa(a,b,219,225,.8,aco)
        def p(u,z):
            return arco(a+(b-a)*u,222,z)
        for j in range(8):
            for k in range(2):
                for d in (0,1):
                    beam(p((j+d)/8,1+4*k),p((j+1-d)/8,5+4*k),.28,aco if d else ferro,4)
        beam(p(0,9),p(1,9),1.02,prata,7)
        beam(p(0,8),p(1,8),1.39,cor,7)
        x,y,_=p(0,0)
        cylinder(x,y,-8,2.25,19,noite,7)
        cylinder(x,y,3,2.57,6,cor,7)
        cylinder(x,y,9.5,2.72,1.45,prata,7)
        cylinder(x,y,11,1.76,.69,led,7)


def refletor(x,y,z,d):
    # Três canhões encaixados numa única carcaça. O aro chanfrado destaca
    # o disco luminoso mesmo com a iluminação fria da recepção.
    box(x,y,z,26,6,11,preto)
    box(x,y+.86,z,25,5.5,10,aco)
    box(x,y+1.61,z,24.26,5.2,9,noite)
    for a in (-7.8,0,7.8):
        for r,b,c in [(3.58,4.1,ferro),(3.01,5.2,ouro),(2.43,6.3,branco)]:
            beam((x+a,y+b,z),(x+a,y+b+.94,z+.1),r,c,9)
    for s in (-1,1):
        box(x+s*12,y-1,z-6,2,4,7,ferro)
    beam((x-12,y-1,z-9),(x+12,y-1,z-9),1.23,aco)
    beam((x,y-1,z-9),(x+d*8,y-5,z-27),2.1,ferro)


def tribuna():
    for d in (-1,1):
        cor=rubi if d>0 else azul
        led=0xff8b4a if d>0 else ciano
        for i in (73,146,206):
            x=CX+d*i
            y=CY-K*(248**2-i**2)**.5
            box(x,y-9,46,13,5,94,noite)
            for j in (-5,5):
                box(x+j,y-5,44,1.74,3,89,aco)
                box(x+j,y-3,44,.65,1,88,prata)
            for j in range(8):
                beam((x-5,y-4,j*12),(x+5,y-4,j*12+12),1.2,ferro)
                beam((x+5,y-4,j*12),(x-5,y-4,j*12+12),1.2,ferro)
            refletor(x,y+4,51,d)
            box(x,y-2,17,7,5,15,cor)
            box(x,y+.62,16,1.44,.6,9,led)
        for i in (19,119,192):
            x=CX+i*d
            y=CY-K*(241**2-i**2)**.5
            refletor(x,y,64 if i>19 else 53,d)
        for i in range(5):
            a=pi*1.5+d*(.42+i*.128)
            b=a+d*.118
            for z,c in [(36,preto),(40,cor),(45,led)]:
                faixa(a,b,254,254,z,c,z+(1.83 if z==45 else 4.96))
    # Painel triangular com o mesmo motivo do piso, aço e plexiglas âmbar.
    x,y=CX,66
    for d in (-1,1):
        for k in range(3):
            a=x+d*17
            z=29+k*4
            beam((a,y,z),(a+d*(8+7*k),y,z+4),1.98,ouro,5,.91)
    for r,j,c in [(17,0,preto),(15.4,1,aco),(14.5,2,ouro),(13.3,3,noite)]:
        beam((x,y+j,39),(x,y+j+1,39),r,c,12)
    brasa(lambda a,b,v:(x+a*.44,y+5+v,38-b*.44),luz,vermelho,gelo)


def gerar():
    rng.seed(208223)
    scene._faces.clear()
    scene._shadows.clear()
    pista()
    torcida()
    rede()
    tribuna()
    salvar('arena-cidade',512,320)


if __name__=='__main__':
    gerar()
