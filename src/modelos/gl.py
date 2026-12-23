"""Renderizador de teste para os sombreadores e o esqueleto do visor."""
import moderngl as gl, sys, json, base64
from pathlib import Path
m=json.loads(Path(sys.argv[1]).read_text(encoding='utf-8-sig'))
c=gl.create_standalone_context()
decode=base64.b64decode
s=4
w,h=m["width"],m["height"]
size=(w*len(m["quadros"]),h)
vs="""#version 330
in vec3 position,normal;
in vec2 uv;
uniform mat4 projectionMatrix,modelViewMatrix;
uniform mat3 normalMatrix;
"""+m["vertexShader"].replace("attribute ","in ").replace("varying ","out ")
fs="""#version 330
out vec4 target;
"""+m["fragmentShader"].replace("varying ","in ").replace("texture2D(","texture(").replace("gl_FragColor","target")
code=fs.replace('vec3 albedo;', '''if(sculpt< -0.5) {
  vec4 col=texture(skin,atlas);
  if(col.a<.45)discard;
  float a=dot(normalize(norm),normalize(vec3(-.45,.75,.52)));
  target=vec4(col.rgb*(a>0.32?1.04:a>0.?0.94:.79),1.);
  return;
}
vec3 albedo;''')
atual=c.program(vertex_shader=vs,fragment_shader=code)
if m.get('shaderAntes'):
    anterior=c.program(vertex_shader=vs,fragment_shader="#version 330\nout vec4 target;\n"+m['shaderAntes'].replace('varying ','in ').replace('texture2D(','texture(').replace('gl_FragColor','target'))
frame=c.simple_framebuffer(size,4,samples=8)
frame.use()
frame.clear(0.085,0.145,0.205,1.) if len(m['quadros'])>1 else frame.clear(0.,0.,0.,0.)
c.enable(gl.DEPTH_TEST|gl.CULL_FACE)
tex=c.texture((m['w'],m['h']),4,decode(m['tex']))
tex.repeat_x=tex.repeat_y=False
tex.use()
for i,q in enumerate(m['quadros']):
    prog=anterior if i==0 and m.get('shaderAntes') else atual
    prog['sizeTex'].value=m['w'],m['h']
    c.viewport=(i*w,0,w,h)
    tex.filter=(gl.NEAREST,gl.NEAREST) if q['orig'] else (gl.LINEAR,gl.LINEAR)
    prog['projectionMatrix'].write(decode(q['projection']))
    prog['sculpt'].value=1. if q['custom'] else -1. if q['orig'] else 0.
    for part in q['draw']:
        prog['modelViewMatrix'].write(decode(part['mv']))
        prog['normalMatrix'].write(decode(part['norm']))
        v=decode(part['pos'])
        vao=c.vertex_array(prog,[(c.buffer(v),'3f 3f 2f','position','normal','uv'),(c.buffer(decode(part['color']) if part['color'] else bytes(len(v)//2)),'4f','pigment')],c.buffer(decode(part['ind'])),index_element_size=2)
        vao.render()
        vao.release()
f=c.simple_framebuffer(size,4)
c.copy_framebuffer(f,frame)
with open(m['pasta']+'.rgba','wb') as out:
    for j in reversed(range(h)):
        out.write(f.read(viewport=(0,j,size[0],1),components=4))
