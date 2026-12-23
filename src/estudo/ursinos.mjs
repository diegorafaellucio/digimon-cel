import {peca} from './escultura.mjs'
import {repouso} from '../modelos/acabamento.mjs'
import {Matrix4} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const {sin,cos,PI}=Math
const creme=[0xdab8ae,0xffeed9,0xfff6e2], mel=[0xe99821,0xffca3b,0xffdf55], tinta=[0x261629,0x382238]
const vermelho=[0x731d26,0xd42135,0xff5345]
const neve=[0x91afd5,0xe1f2ff,0xfffaff],terra=[0x704239,0xb1794e,0xda9d62]
const metal=[0x353747,0x838193,0xd2d7e9,0xfffbea]
function bojo(p,x,y,z,w,h,d,pal,s=1,brilho=.12){
 const pts=Array.from({length:11},(_,i)=>{
    const a=(i/10-.5)*PI
    return [x,y+h*sin(a),z,w*cos(a),d*cos(a)]
 })
 p.tubo(pts,pal,{s,andares:10,lados:16,brilho})
}
function pintar(p,pal,base,h){
 p.molde(({y},k)=>{
   const t=Math.min(1.9999,Math.max(0,(y-base)*2/h)),i=t|0
   const rgb=[16,8,0].map(n=>((pal[i]>>n&255)*(1+i-t)+(pal[i+1]>>n&255)*(t-i))/255)
   p.c.splice(k*4,4,...rgb,-.075)
 })
}
function boneco(ob,mud){
 const cor=mud?terra:neve
 const [b,h]=ob
 pintar(b,cor,82,172)
 pintar(h,cor,231,140)
 for(const s of [1,-1]){
    const a=s===1?2:5, f=s===1?8:10
    for(let j=0;j<3;j++)pintar(ob[a+j],cor,[185,139,64][j],[65,91,107][j])
    pintar(ob[f],cor,31,89)
    pintar(ob[f+1],cor,-5,75)
    // Orelhas baixas, lóbulos dos punhos e almofada do polegar.
    bojo(h,58,371,-4,22,23,21,cor,s)
    bojo(h,58,372,10,13,14,8,mud?[0x562a28,0x97543b]:[0x788fba,0xc1d4fa],s)
    bojo(ob[a+2],103,122,21,18,24,18,cor,s)
    for(let j=-1;j<=1;j++){
       bojo(ob[a+2],136+j*18,107-j*4,26-Math.abs(j)*4,19,24,18,cor,s)
       bojo(ob[f+1],53+23*j,24,65-Math.abs(j)*9,24,25,27,cor,s)
    }
    if(mud){
       // Torrões que acompanham cada junta.
       for(const [x,y,z,r] of [[56,158,69,13],[68,178,61,7],[50,135,76,5],[35,230,60,6]])
          bojo(b,x,y,z,r,r*.93,r*.86,[0x724232,0xab714a,0xd99d64],s)
    }
 }
 bojo(h,0,295,84,13,7,7,tinta,1,.36)
 bojo(h,-3,298,90,4,1.5,1.8,creme)
 if(!mud){
    for(const [y,z,r] of [[209,82,18],[162,96,20]]){
       bojo(b,0,y,z,r+1,r+1,12,[0x421b35,0x761735])
       bojo(b,0,y+1,z+5,r,r,13,vermelho,1,.3)
       bojo(b,-5,y+8,z+16,4,2.7,2,creme)
    }
 }
}
// Os dois registros usam as mesmas coordenadas locais em poses iniciais diferentes.
function referencia(){
 return [
  [0,1,0,0,0,0,1,0,1,0,0,0,0,125,15,1],
  [0,1,0,0,0,0,1,0,1,0,0,0,0,230,15,1],
  ...[1,-1].map(s=>[.41503*s,-.90981,0,0,0,0,1,0,-.90981,-.41503*s,0,0,s*48,212,15,1]),
  ...[1,-1].map(s=>[.0873*s,-.99618,0,0,0,0,-1,0,.99618,.0873*s,0,0,s*27,93,15,1])
 ].map(a=>new Matrix4().fromArray(a))
}
function pelucia(ob){
 const [b,h]=ob
 pintar(b,mel,60,174)
 pintar(h,mel,195,141)
 bojo(b,0,140,63,63,72,33,creme)
 bojo(h,0,248,79,35,27,27,creme)
 h.tubo([[0,251,105,.4],[0,263,105,9,6],[0,270,103,12,6],[0,271,102,.1]],tinta,{brilho:.28,lados:16})
 bojo(h,-4,267,110,3,1.6,1.2,creme)
 for(const s of [1,-1]){
   const a=ob[s===1?2:3],f=ob[s===1?4:5]
   pintar(a,mel,91,124)
   pintar(f,mel,-6,106)
   bojo(h,50,320,8,28,29,16,mel,s)
   bojo(h,50,320,19,19,21,8,creme,s)
   bojo(h,50,320,23,15,16,6,[0xcc8581,0xf6b68d],s)
   // A boca é uma costura em Y que percorre o focinho.
   h.tubo([[0,253,106,1],[0,245,106,1.6],[6,241,105,1.6],[13,240,102,.3]],tinta,{s})
   h.tubo([[11,279,75,.4],[21,285,71,4.2],[31,287,67,5],[40,284,63,4],[48,279,58,.3]],vermelho,{s,andares:9})
   bojo(a,93,124,17,24,24,34,mel,s)
   for(const j of [-1,1]){
     a.tubo([[87+j*10,136,48,1],[92+j*9,123,47,2.1],[96+j*8,112,43,1.8],[97+j*7,106,36,.5]],[0x825324,0x603531],{s})
     f.tubo([[35+j*11,28,53,.6],[35+j*11,16,54,2],[35+j*11,7,53,2],[35+j*11,3,50,.6]],[0x804423,0x603531],{s})
   }
   const z=s>0?0:4
   b.tubo([[-22,139,95+z,2,1],[-18,135,96+z,7,2],[0,117,96+z,7,2],[18,99,90+z,7,2],[22,95,86+z,2,1]],
      [0xcb985d,0xefcb94,0xf9dbac],{s,eixo:[1,s,0],andares:11})
   for(const k of [10,14,18])bojo(b,k,117-k,98-(k-10)*.51+z,.98,1,.97,[0xb97758,0x996144],s)
 }
 // Fecho traseiro e dentes alternados sobre a fita.
 b.tubo([[0,116,-43,5,3],[0,134,-46,7,3],[0,182,-45,7,3],[0,205,-35,6,3]],[0x854025,0xb06a31])
 for(let j=0;j<18;j++){
   const y=121+j*4.15, z=-49+Math.max(0,y-180)*.32
   bojo(b,j%2?-2:2,y,z,4,1.9,1.6,[0x794734,0xffbf52],1,.24)
 }
 bojo(b,0,187,-46,8,10,5,metal)
 b.tubo([[-4,189,-48,3],[-5,177,-55,2],[0,172,-57,2],[5,177,-55,2],[4,189,-48,3]],metal)
}
function remendo(ob){
 const [b,h,,,a,f,g]=ob
 // As lâminas paralelas acompanham o pulso e a argola fica no peito.
 for(const [x,y,z] of [[7,274,141],[19,219,179],[42,261,146]]){
    g.tubo([[x+35,y-58,z-47,9],[x+24,y-42,z-24,11],[x+10,y-20,z-6,8],[x-3,y+3,z+1,3],[x-11,y+8,z,.1]],metal,{eixo:[1,0,0],brilho:.36})
 }
 bojo(b,-51,188,46,19,28,20,[0x392234,0x534052])
 bojo(b,-56,189,51,16,20,16,[0xa65a20,0xffb623,0xffef8d],1,.41)
 bojo(b,-68,196,62,5,8,2,creme)
 for(const s of [-1,1]){
    h.tubo([[s*26-9,291,140,2],[s*19-9,285,143,2],[s*10-9,279,145,2],[-9,278,141,1]],tinta)
    for(let j=1;j<4;j++){
       const x=-9+s*j*6,y=278+j*2.2
       h.tubo([[x-2,y+4,144,1],[x+2,y-4,145,1]],tinta)
    }
 }
 bojo(h,-10,304,146,16,12,9,tinta,1,.3)
 bojo(h,-15,308,154,5,1.85,1.2,[0x957e74,0xf6e9d9])
 // Costura sobre a testa
 for(let j=0;j<5;j++){
   const y=346+j*6
   h.tubo([[-67,y-3,93-j*2,1.1],[-59,y,98-j*2,1.4],[-49,y+2,99-j*2,1.2]],tinta)
 }

}
export function ursinos(id,m,nivel,objetos){
 const amarelo=id===14||id===138
 const pose=amarelo?referencia():repouso(m)
 const ob=objetos.map((o,i)=>peca(o,pose[i],nivel))
 if(amarelo)pelucia(ob)
 else if(id===70)remendo(ob)
 else boneco(ob,id===81)
 ob.forEach(o=>o.finalizar())
}

