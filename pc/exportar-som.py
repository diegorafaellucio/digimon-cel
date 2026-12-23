"""Pré-renderização offline dos instrumentos VAB e das partituras SEQ do disco USA.
Executar uma vez com Python 3, numpy e scipy. O aplicativo lê só os PCM finais.
"""
from pathlib import Path
import struct
import numpy as np
from scipy import signal

BASE = Path(__file__).resolve().parent
SAIDA = BASE/'recursos/som'
HZ = 32000


def disco():
    with (BASE.parent/'local/disc/Digimon World (USA).bin').open('rb') as f:
        def ler(lba, tamanho):
            a = bytearray()
            for i in range(0, tamanho, 2048):
                f.seek(2352*(lba+i//2048)+24)
                a += f.read(min(2048, tamanho-i))
            return bytes(a)

        def registro(b, i):
            return struct.unpack_from('<I4xI', b, i+2)

        def arquivo(info, nome):
            b, i = ler(*info), 0
            while i < len(b):
                if not b[i]:
                    i += 2048-i%2048
                    continue
                if b[i+33:i+33+b[i+32]].split(b';')[0] == nome:
                    return registro(b, i)
                i += b[i]
            raise ValueError(nome)

        info = registro(ler(16, 2048), 156)
        for nome in [b'SOUND', b'VHB', b'FAALL.VHB']:
            info = arquivo(info, nome)
        banco = ler(*info)
        assert len(banco) == 33*79872
        return banco


def amostra(blob):
    # ADPCM do banco. A repetição do instrumento é independente da da música.
    x = y = 0
    pcm = []
    loop = None
    for j in range(0, len(blob), 16):
        byte, flag = blob[j:j+2]
        a, b = [(0, 0), (60, 0), (115, -52), (98, -55), (122, -60)][byte >> 4]
        if flag == 6:
            loop = len(pcm)
        for v in blob[j+2:j+16]:
            for q in (v&15, v>>4):
                base = (((q ^ 8)-8) << 12) >> (byte&15)
                x, y = max(-32768, min(32767, base + ((x*a + y*b + 32) >> 6))), x
                pcm.append(x/32768)
        if flag & 1:
            break
    return np.array(pcm + [0 if loop is None else pcm[loop]]), loop


def instrumentos(bloco):
    h, dados, fim, _ = struct.unpack_from('<4I', bloco)
    assert bloco[h:h+4] == b'pBAV'
    tab = dados-512
    sons = {}
    for i in range(1, bloco[h+22]+1):
        tam = struct.unpack_from('<H', bloco, tab+2*i)[0]*8
        sons[i] = amostra(bloco[dados:dados+tam])
        dados += tam
    assert dados == fim
    vozes = {}
    for i in range(bloco[h+18]):
        reg = h+32+16*i
        qtd, vol, _, _, pan = bloco[reg:reg+5]
        vozes[i] = []
        for j in range(qtd):
            k = h+2080+512*i+32*j
            v = bloco[k:k+32]
            vozes[i].append((v, vol*v[2]/127**2, pan+v[3]-128, sons[v[22]]))
    return vozes


# Status corrente e deltas de tempo em ticks de uma sequência PS1.
def eventos(d):
    resolucao = int.from_bytes(d[8:10], 'big')
    micros = int.from_bytes(d[10:13], 'big')
    p = 15
    t = 0.
    while True:
        delta = 0
        while True:
            val = d[p]
            p += 1
            delta = delta*128 + (val&127)
            if val<128:
                break
        t += delta*micros/(1e6*resolucao)
        if d[p] >= 128:
            op = d[p]
            p += 1
        a = d[p]
        p += 1
        if op == 255:
            if a==47:
                yield (t,15,0,47,0)
                break
            assert a==81
            micros = int.from_bytes(d[p:p+3], 'big')
            p += 3
            continue
        b = None
        if op>>4 not in (12,13):
            b = d[p]
            p += 1
        yield (t,op>>4,op&15,a,b)


def tocar(mix, voz, nota, vel, volume, pan, inicio, fim, bends):
    v, ganho, panorama, (pcm, loop) = voz
    if not v[6] <= nota <= v[7]:
        return
    # Aproxima o envelope ADSR do SPU em tempo contínuo.
    a1, a2 = struct.unpack_from('<HH', v, 16)
    ataque = (a1>>8)&127
    subida = max(.00045, 32768/(7-ataque%4)*2.**(ataque//4-11)/44100)
    descida = (a1>>4)&15
    nivel = ((a1&15)+1)/16
    solta = np.clip(4096*2.**((a2&31)-11)/44100, .012, .85)
    tem_exp = bool(a2&32)
    pos = round(inicio*HZ)
    tam = min(len(mix)-pos, round((fim-inicio+solta)*HZ))
    if tam < 1:
        return
    tempo = np.arange(tam)/HZ
    altura = nota-v[4]+v[5]/128
    altura += np.interp(inicio+tempo, *zip(*bends)) * max(2, v[12])
    cursor = np.cumsum(44100/HZ * np.exp2(altura/12))
    if loop is not None:
        cursor = np.where(cursor < loop, cursor, loop+(cursor-loop)%(len(pcm)-1-loop))
    sinal = np.interp(cursor, np.arange(len(pcm)), pcm, right=0.)
    env = np.minimum(1., tempo/subida)
    if nivel < 1:
        env *= np.maximum(nivel, np.exp(-np.maximum(0.,tempo-subida)/(0.093*2.**(descida-11))))
    cauda = np.clip((tempo-fim+inicio)/solta,0,1)
    env *= (1-cauda)**(2 if tem_exp else 1)
    fase = np.clip((pan+panorama)/127,0.,1.)*np.pi/2
    sinal *= env * (ganho*vel*volume/127**2)**1.65
    mix[pos:pos+tam,0] += sinal*np.cos(fase)
    mix[pos:pos+tam,1] += sinal*np.sin(fase)


def faixa(banco, bloco_id, seq_id):
    b = banco[bloco_id*79872:(bloco_id+1)*79872]
    vozes = instrumentos(b)
    off = struct.unpack_from('<I', b, 8)[0]
    off += struct.unpack_from('<I', b, off+seq_id*4)[0]
    assert b[off:off+4] == b'pQES'
    eventos_midi = list(eventos(b[off:]))
    ini, fim = [t for t,op,ch,k,v in eventos_midi if op==11 and k==99 and v in (20,30)]
    inicio, final = round(ini*HZ), round(fim*HZ)
    mix = np.zeros((final+HZ*2,2))
    bends = [[(0,0)] for _ in range(16)]
    for t, op, ch, k, v in eventos_midi:
        if op == 14:
            bends[ch].append((t,(v*128+k-8192)/8192))
    canais = [[0,127,64] for _ in range(16)]
    ativas = {}
    for t,op,ch,k,v in eventos_midi:
        if op == 12:
            canais[ch][0] = k
        elif op == 11 and k in (7,10):
            canais[ch][1 if k==7 else 2] = v
        elif op == 9:
            if (ch,k) in ativas:
                t0, vel, prog, vol, pan = ativas.pop((ch,k))
                for voz in vozes[prog]:
                    tocar(mix,voz,k,vel,vol,pan,t0,t,bends[ch])
            if v:
                ativas[ch,k] = (t,v,*canais[ch])
    assert not ativas
    # Reflexões estéreo curtas. A cauda final continua sobre o primeiro
    # compasso da repetição, preservando a introdução apenas na primeira vez.
    mix = signal.sosfilt(signal.butter(2,34,'high',fs=HZ,output='sos'),mix,axis=0)
    for dt,ganho in [(0.037,.14),(.061,.105),(.099,.08),(.172,.062),(.24,.037)]:
        n = round(HZ*dt)
        mix[n:] += ganho*mix[:-n,::-1]
    mix[inicio:inicio+HZ*2] += mix[final:]
    return mix[:final], inicio


def salvar(nome, mix, loop=0, alvo=.135):
    rms = np.sqrt(np.mean(mix**2))
    assert rms > .00001
    mix = np.tanh(mix * min(alvo/rms, 1.48/np.max(np.abs(mix))))
    pcm = np.rint(mix*32767).astype('<i2')
    buf = struct.pack('<4sII',b'PCM1',HZ,loop) + pcm.tobytes()
    (SAIDA/(nome+'.pcm')).write_bytes(buf)
    print(nome, f'{len(mix)/HZ:.3f}s, retorno {loop/HZ:.3f}s, RMS {np.mean(mix**2)**.5:.3f}, salto {np.max(np.abs(mix[loop]-mix[-1])):.5f}')


def musicas():
    banco = disco()
    for nome,bloco,seq in [('menu',27,1),('cidade',27,0),('floresta',0,0),('batalha',32,0)]:
        salvar(nome, *faixa(banco,bloco,seq), alvo=.081 if nome=='floresta' else .13)


def efeitos():
    # Pequenas vinhetas próprias. Ruído determinístico, sem depender do jogo.
    rng = np.random.default_rng(1017)

    def novo(seg):
        return np.zeros((round(HZ*seg),2))

    def voz(buf, pos, dur, nota, ganho, lado=0, fim=None, ruido=0, cauda=4, ataque=.002):
        i = round(HZ*pos)
        trecho = buf[i:i+round(dur*HZ)]
        t = np.arange(len(trecho))/HZ
        x = t/dur
        freq = nota + ((nota if fim is None else fim)-nota)*(1-(1-x)**3)
        fase = np.cumsum(freq*2*np.pi/HZ)
        tom = np.sin(fase) + .28*np.sin(2*fase)*np.exp(-13*x) + .11*np.sin(3.01*fase)
        if ruido:
            n = rng.normal(size=len(x))
            n = signal.sosfilt(signal.butter(2,(nota,fim),'bandpass',fs=HZ,output='sos'),n)
            tom = n/np.std(n)
        som = ganho*tom*np.exp(-cauda*x)*np.minimum(1,t/ataque)*np.minimum(1,(1-x)*12)
        trecho[:,0] += som*(1-lado)
        trecho[:,1] += som*(1+lado)

    a = novo(.115)
    voz(a,0,.108,954,.65,fim=1210)
    voz(a,0,.052,1790,.20,fim=1865)
    salvar('cursor',a,alvo=.125)
    a = novo(.36)
    for j,h in enumerate([783.99,1174.66,1567.98]):
        voz(a,.043*j,.255,h,1-j*.15,(j-1)*.18)
    salvar('confirmar',a,alvo=.18)
    a = novo(.58)
    for j,x in enumerate([0,.157,.293]):
        voz(a,x,.135,460-j*39,.62,fim=116)
        voz(a,x,.115,920,.23,fim=5700,ruido=True)
        for k in range(6):
            voz(a,x+.012*k,.025,rng.uniform(410,950),.14,fim=2200,ruido=True)
    voz(a,.39,.173,181,.44,fim=550)
    salvar('comer',a,alvo=.172)
    a = novo(.49)
    voz(a,0,.146,383,.23,fim=2420,ruido=True,ataque=.075,cauda=2)
    voz(a,.069,.38,162,1,fim=34,cauda=5)
    voz(a,.067,.208,93,.57,fim=1750,ruido=True,cauda=6)
    voz(a,.071,.119,1930,.23,fim=8890,ruido=True,cauda=7)
    salvar('golpe',a,alvo=.193)
    a = novo(2.12)
    for j,(x,n) in enumerate([(0,62),(.145,66),(.29,69),(.45,74),(.728,71),(.89,76),(1.05,78)]):
        h = 440*2**((n-69)/12)
        for mult,amp,pan in [(1,.51,-.2),(.5,.42,.23),(2.006,.13,.3)]:
            voz(a,x,.42 if j<6 else 1,h*mult,amp,pan,cauda=3)
        if j in (0,3,6):
            voz(a,x,.55,2390,.12,fim=12500,ruido=True)
            voz(a,x,.29,137,.67,fim=58)
    salvar('vitoria',a,alvo=.161)
    a = novo(1.08)
    voz(a,0,1,362,.16,fim=2350,ruido=True,ataque=.39,cauda=2.2)
    for j,n in enumerate([69,74,78,81,86,90,93]):
        h = 440*2**((n-69)/12)
        voz(a,.078*j,.575,h,.45-j*.049,(j-3)*.125,fim=h*1.03)
    salvar('viagem',a,alvo=.139)


if __name__ == '__main__':
    SAIDA.mkdir(parents=True, exist_ok=True)
    musicas()
    efeitos()
