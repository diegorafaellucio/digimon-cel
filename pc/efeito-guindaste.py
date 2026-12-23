"""Power Crane (24). Executar python -B efeito-guindaste.py [--verificar].

Confere todos os MMD e os quatro comandos de som do EFE 280 americano.
Gera só a voz de Vademon e os sons SB 42, 43 e 44. DW_GUINDASTE_BASE
pode apontar para o diretório do PC com os recursos e leitores anteriores.
"""
from pathlib import Path
import argparse
import hashlib
import os
import runpy
import json
import re

pc=Path(__file__).resolve().parent
base=Path(os.environ.get('DW_GUINDASTE_BASE',pc)).resolve()
audio=runpy.run_path(str(base/'efeito-estatua.py'))
canion=audio['canion']
unpack=audio['unpack']

def nomes_mixer():
    texto=(pc/'src/som.rs').read_text(encoding='utf8')
    ordem='EFEITOS GINASIO ESTATUA MEGALO ODOR AGUA MAGMA PERFUME TOSS NUVEM GIGA GIGA_EFE INVERNO VENTO GIRO AGULHA MERGULHO FEIXE FURACAO LASER ESTATICA VENENO TEMPESTADE TREMAR LAGRIMA ARREMESSO AURORA MELTDOWN GUINDASTE'
    nomes=[]
    for grupo in ordem.split():
        bloco=texto.split('const '+grupo+': ',1)[1].split('];',1)[0]
        nomes.extend(re.findall(r'"([^"]+)"',bloco))
    assert nomes[352]=='meltdown-efe-22'
    assert nomes[353:357]==['guindaste-voz-4-26-55','guindaste-efe-42',
                            'guindaste-efe-43','guindaste-efe-44']
    return nomes


def conferir_vozes(disco,exe):
    fichas=json.loads((base/'recursos/dados/combate.json').read_bytes())['especies']
    slots={(4,12,55):197, (4,13,54):165, (4,13,55):166, (4,26,55):353,
           (4,36,54):51, (4,36,55):270, (4,37,54):188, (4,37,55):141, (4,48,55):191}
    clipes=[]
    eventos={}
    usados=set()
    for ator,ficha in enumerate(fichas):
        if 24 not in ficha['golpes']:
            continue
        clipe=46+ficha['golpes'].index(24)
        cod=exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(bytes(1)).decode()
        ossos,=unpack('I',exe,0x9ceb4+52*ator+20)
        mmd=disco[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p,=unpack('I',mmd,4)
        n=unpack('H',mmd,p+unpack('I',mmd,p+4*clipe)[0])[0]&0x7fff
        clipes.append([ator,clipe,n])
        eventos[ator]=[]
        for q,som in audio['efeitos'](mmd,ossos,clipe):
            assert 1<=q<=n and som in (1078,1079)
            chave=canion['voz'](exe,ator,som)
            eventos[ator].append((q,slots[chave]))
            usados.add(chave)
    assert clipes==[[12,52,41],[13,54,61],[28,49,59],[40,52,61],[41,51,61],
                    [54,51,61],[64,51,61],[92,48,61],[161,46,61]]
    assert sum(n for _,_,n in clipes)==527
    assert eventos=={
        12:[(11,197)], 13:[(3,165),(21,166)], 28:[(21,353)], 40:[(3,51),(21,270)],
        41:[(2,188),(21,141)], 54:[(21,191)], 64:[(21,191)], 92:[(6,51),(21,270)],
        161:[(2,188),(21,141)]}
    assert usados==set(slots) and sum(map(len,eventos.values()))==14
    for ator,marcas in eventos.items():
        print('ID',ator,'ciclo e slot',marcas)
    return slots


def conferir_efe(efe):
    assert unpack('I',efe,0x30)==(280,)
    assert unpack('I',efe,0)[0]+52==0x598
    for off,sb in [(0x5ba,42),(0x624,43),(0x63e,43),(0x7fc,44)]:
        assert unpack('HiH',efe,off)==(0xcd0a,sb,0x1c0e)
    eventos=runpy.run_path(str(base/'verificar-impactos.py'))['eventos']
    for q in range(1,22):
        chamadas,fim=eventos(efe,0x5c4,q)
        assert fim==(q==21)
        assert chamadas==([(0x5d6,95),(0x5d8,5),(0x5da,0x5f0)] if fim else [])
    # A idade 6 do filho repete SB 43 antes de consultar o estado do impacto.
    assert unpack('Hi5H',efe,0x62e)==(0xcd00,6,0x1407,0,0,0x646-52,0xdaad)
    assert unpack('Hi3H',efe,0x646)==(0xcd00,0,0x1407,44,0)
    assert unpack('Hi3H',efe,0x84c)==(0xcd00,1,0x404,44,0)
    print('EFE 280, SB 42 na raiz, SB 43 na emissão e na idade 6, SB 44 no contato.')


def gerar(verificar):
    conferir={
        353:(9983, '768f100c6d16665fad97c69ec55cd58e2a0755fdc3145af9237e7bd5739c89bf'),
        354:(59815,'b717c36e45bb72346c5b32bc7502a45473cefda66370c86106b4cbdfe5dda679'),
        355:(20806,'4acd2855d2d94e48f32ca6ddc0f60acddfa601e10fe764a71e625af698a4e472'),
        356:(20399,'f3e83e79a3c033338c6d9131c52c29d04389c982fbd90e6c20872dd041c97b70')}
    nomes=nomes_mixer()
    anteriores={hashlib.sha256((base/'recursos/som'/(nome+'.pcm')).read_bytes()).hexdigest()
                for nome in nomes[:353]}
    novos={}
    with audio['DISC'].open('rb') as f:
        disc=audio['Disc'](f)
        exe=disc['SLUS_010.32']
        bancos={4:disc['SOUND/VHB/VBALL.VHB'],8:disc['SOUND/VHB/SB.VHB']}
        conferir_efe(disc['ETCHI/EFEDAT.EFE'][24*20480:25*20480])
        slots=conferir_vozes(disc,exe)
        slots.update({(8,2,70):354,(8,2,71):355,(8,2,72):356})
        g=canion['gauss']()
        for chave,slot in slots.items():
            som=audio['converter'](exe,bancos,g,chave)
            if slot<353:
                assert som==(base/'recursos/som'/(nomes[slot]+'.pcm')).read_bytes(),slot
                continue
            n,sha=conferir[slot]
            assert unpack('4s2I',som,0)==(b'PCM1',32000,0)
            assert len(som)==12+4*n and hashlib.sha256(som).hexdigest()==sha
            assert sha not in anteriores
            novos[slot]=som
    assert novos.keys()==conferir.keys()
    for slot,som in novos.items():
        arq=pc/'recursos/som'/(nomes[slot]+'.pcm')
        if verificar:
            assert som==arq.read_bytes()
        else:
            arq.parent.mkdir(exist_ok=True,parents=True)
            arq.write_bytes(som)
        print(slot,arq.name,len(som),hashlib.sha256(som).hexdigest())
    print('Power Crane, 9 fichas, 14 marcas, 8 timbres reaproveitados, 4 novos.')


if __name__=='__main__':
    arg=argparse.ArgumentParser()
    arg.add_argument('--verificar',action='store_true')
    gerar(arg.parse_args().verificar)
