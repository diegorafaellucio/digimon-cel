"""Indexa as pranchas de fundo e os sprites do disco local. A câmera e os eventos continuam no jogo."""
from referencias import ROOT, DISC, Disc, unpack
from collections import defaultdict
from pathlib import Path
from struct import pack
import json
PASTA=ROOT/'local/atlas'
def ler():
    PASTA.mkdir(exist_ok=True,parents=True)
    with DISC.open('rb') as f:
        d=Disc(f)
        exe=d['SLUS_010.32']
        ids=defaultdict(list)
        for i in range(256):
            pos=0x992d4+i*16
            nome=exe[pos:pos+10].split(b'\0')[0].decode('ascii','replace')
            ids[nome].append(i)
        catalogo=[]
        for p in sorted(d.files):
            if not p.endswith('.TFS'):continue
            nome=Path(p).stem
            t=d[p]
            m=d[p[:-4]+'.MAP']
            off=unpack(str(unpack('I',m)[0]//4)+'I',m)
            cols,rows=unpack('38i',m,off[0])[36:]
            nc,nr,pal=unpack('HHI',t)
            placas=range(8+512*pal,len(t),16388)
            pos=[unpack('HH',t,a) for a in placas]
            if len(set(pos))==1:
                assert cols*rows==len(pos)
                pos=[((i%cols)*64,(i//cols)*128) for i in range(len(pos))]
            assert len(set(pos))==len(pos)
            w,h=cols*128,rows*128
            indices=bytearray(w*h)
            for a,(x,y) in zip(placas,pos):
                assert x*2+128<=w and y+128<=h and a+16388<=len(t),nome
                for j in range(128):
                    q=(y+j)*w+x*2
                    indices[q:q+128]=t[a+4+j*128:a+132+j*128]
            folhas=[]
            for i in off:
                if unpack('I',m,i)[0]!=16:continue
                typ,sz,cx,cy,cw,ch=unpack('IIHHHH',m,i+4)
                if typ not in (8,9):continue
                x,y,larg,alt=unpack('4H',m,i+12+sz)
                folhas.append([typ,cx,cy,x,y,larg,alt])
            (PASTA/(nome+'.raw')).write_bytes(pack('<HHI',w,h,pal)+t[8:8+512*pal]+indices)
            catalogo.append(dict(nome=nome,ids=ids[nome],w=w,h=h,pal=pal,folhas=folhas,blocos=len(pos)))
    catalogo.sort(key=lambda e:min(e['ids'] or [256]))
    assert len(catalogo)==242
    (PASTA/'mapas.json').write_text(json.dumps(catalogo,indent=1))
    nomes=['']*256
    for e in catalogo:
        for i in e['ids']:nomes[i]=e['nome']
    (ROOT/'local/engine/crates/dwrc-psx/src/gpu/mapas.txt').write_text(''.join(s+'\n' for s in nomes),encoding='ascii')
    tons=[]
    for nome in nomes:
        if not nome:
            tons.append([0,0,0])
            continue
        pixels=unpack('256H',(PASTA/(nome+'.raw')).read_bytes(),8)
        tons.append([sum((v>>shift)&31 for v in pixels) for shift in (0,5,10)])
    (ROOT/'local/engine/crates/dwrc-psx/src/gpu/paletas.rs').write_text('[\n'+''.join('    '+str(a)+',\n' for a in tons)+']\n',encoding='ascii')
    (PASTA/'lista.txt').write_text(''.join(x['nome']+'\n' for x in catalogo))
    print(len(catalogo),'mapas,',sum(len(x['folhas']) for x in catalogo),'folhas,',sum(x['blocos'] for x in catalogo),'blocos,',sum(x['pal'] for x in catalogo),'paletas')
if __name__=='__main__':ler()

