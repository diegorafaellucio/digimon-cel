"""Processo OpenGL persistente. Leia o fluxo de giro.mjs pela entrada padrão."""
import json
from pathlib import Path
import struct
import subprocess
import sys
from tempfile import NamedTemporaryFile

import moderngl as gl


def ler(n):
    dados = sys.stdin.buffer.read(n)
    if len(dados) != n:
        raise EOFError(f"Fluxo incompleto de giro.mjs ({len(dados)} de {n} bytes)")
    return dados


m = json.loads(ler(struct.unpack("<I", ler(4))[0]))
size = m["width"], m["height"]
meia = tuple(n // 2 for n in size)
ctx = gl.create_standalone_context(require=330)
vs = """#version 330
in vec3 position, normal;
in vec2 uv;
uniform mat4 projectionMatrix, modelViewMatrix;
uniform mat3 normalMatrix;
""" + m["vertexShader"].replace("attribute ", "in ").replace("varying ", "out ")
fs = """#version 330
out vec4 target;
""" + (m["fragmentShader"].replace("varying ", "in ")
       .replace("texture2D(", "texture(").replace("gl_FragColor", "target"))
modelo = ctx.program(vertex_shader=vs, fragment_shader=fs)

# Projeta a malha atual no chão em direção oposta à luz de estúdio.
# O teste de profundidade prioriza os pontos próximos das patas.
sombra = ctx.program(vertex_shader="""#version 330
in vec3 position;
uniform mat4 projectionMatrix, modelViewMatrix, view;
out float altura;
void main() {
    vec4 p = inverse(view) * modelViewMatrix * vec4(position, 1.);
    altura = max(p.y, 0.);
    p.xz += (vec3(.19,0.,-.14) * mat3(view)).xz * altura;
    p.y = -4.;
    gl_Position = projectionMatrix * view * p;
    gl_Position.z = altura / 400. - .9;
}
""", fragment_shader="""#version 330
in float altura;
out float mask;
void main() { mask = .32 + .68 * exp(-altura * .018); }
""")

# Desfoque gaussiano separável. A última passagem aplica a sombra antes
# do passe com quatro amostras por pixel da figura em resolução completa.
filtro = ctx.program(vertex_shader="""#version 330
out vec2 texcoord;
void main(){
    texcoord=vec2((gl_VertexID<<1)&2, gl_VertexID&2);
    gl_Position=vec4(texcoord*2.-1.,0.,1.);
}
""", fragment_shader="""#version 330
uniform sampler2D imagem;
uniform vec2 passo;
in vec2 texcoord;
out vec4 cor;
void main(){
    float mask=0., soma=0.;
    for(int i=-12;i<=12;++i){
        float peso=exp(-float(i*i)/40.);
        mask+=texture(imagem,texcoord+float(i)*passo).r*peso;
        soma+=peso;
    }
    mask/=soma;
    vec3 fundo=vec3(19.,36.,57.)/255.;
    cor=passo.y==0. ? vec4(mask) : vec4(fundo*(1.-.78*mask),1.);
}
""")
triangulo = ctx.vertex_array(filtro, [])
alvo = ctx.simple_framebuffer(size, components=4, samples=4)
final = ctx.simple_framebuffer(size, components=4)
mascara, suave = [ctx.texture(meia, 1) for _ in range(2)]
for tex in (mascara, suave):
    tex.repeat_x = tex.repeat_y = False
    tex.filter = gl.LINEAR, gl.LINEAR
plano = ctx.framebuffer([mascara], ctx.depth_renderbuffer(meia))
meio = ctx.framebuffer([suave])
projecao = ler(64)
for programa in (modelo, sombra):
    programa["projectionMatrix"].write(projecao)
atlas = ctx.texture((m["w"], m["h"]), 4, ler(m["w"] * m["h"] * 4))
atlas.repeat_x = atlas.repeat_y = False
atlas.filter = gl.LINEAR, gl.LINEAR
modelo["sizeTex"].value = atlas.size
modelo["sculpt"].value = 1.
partes = []
for tamanho, cores, indices in m["partes"]:
    dados = ctx.buffer(ler(tamanho), dynamic=True)
    pigmento = ctx.buffer(ler(cores))
    ids = ctx.buffer(ler(indices))
    vao = ctx.vertex_array(modelo, [(dados, "3f 3f 2f", "position", "normal", "uv"),
                                     (pigmento, "4f", "pigment")], ids, index_element_size=2)
    silhueta = ctx.vertex_array(sombra, [(dados, "3f 20x", "position")], ids, index_element_size=2)
    partes.append((dados, vao, silhueta))


def quadro():
    flags = ler(1 + len(partes))
    sombra["view"].write(ler(64))
    if flags[0]:
        atlas.write(ler(m["w"] * m["h"] * 4))
    matrizes = []
    plano.use()
    plano.clear()
    ctx.enable_only(gl.DEPTH_TEST)
    for flag, (dados, _, silhueta) in zip(flags[1:], partes):
        mv, norm = ler(64), ler(36)
        matrizes.append((mv, norm))
        if flag:
            dados.write(ler(dados.size))
        sombra["modelViewMatrix"].write(mv)
        silhueta.render()
    ctx.enable_only(0)
    meio.use()
    mascara.use()
    filtro["passo"].value = 1 / meia[0], 0
    triangulo.render(vertices=3)
    alvo.use()
    alvo.clear()
    suave.use()
    filtro["passo"].value = 0, 1 / meia[1]
    triangulo.render(vertices=3)
    ctx.enable_only(gl.DEPTH_TEST | gl.CULL_FACE)
    atlas.use()
    for (_, vao, _), (mv, norm) in zip(partes, matrizes):
        modelo["modelViewMatrix"].write(mv)
        modelo["normalMatrix"].write(norm)
        vao.render()
    ctx.copy_framebuffer(final, alvo)
    return final.read(components=3, alignment=1)


destino = Path(sys.argv[1])
with NamedTemporaryFile(dir=destino.parent, suffix=".mp4", delete=False) as arquivo:
    temporario = Path(arquivo.name)
try:
    comando = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo",
               "-pixel_format", "rgb24", "-video_size", f"{size[0]}x{size[1]}",
               "-framerate", str(m["fps"]), "-i", "pipe:0", "-an",
               "-vf", "vflip,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
               "-c:v", "libx264", "-preset", "medium", "-crf", "15", "-pix_fmt", "yuv420p",
               "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709",
               "-movflags", "+faststart", str(temporario)]
    with subprocess.Popen(comando, stdin=subprocess.PIPE) as ffmpeg:
        for i in range(m["total"]):
            ffmpeg.stdin.write(quadro())
            if (i + 1) % m["fps"] == 0:
                print(f'{i+1}/{m["total"]} quadros', flush=True)
    if ffmpeg.returncode:
        raise RuntimeError(f"ffmpeg retornou {ffmpeg.returncode}")
    temporario.replace(destino)
finally:
    temporario.unlink(missing_ok=True)
