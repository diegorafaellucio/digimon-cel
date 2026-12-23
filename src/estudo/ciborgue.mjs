const aco=[0x2a2935,0x555560,0x8a8e9a,0xc4c6cc,0x777882,0x494653]
const claro=[0x3e414e,0x93959b,0xd3d7d6,0xffffff]
const escuro=[0x202031,0x4d4b5a,0x252539,0x14162c]
const dente=[0x814d42,0xe6bd94,0xfff2c8,0xfffae9]
const crina=[0x541526,0x902539,0xb52c32,0xe1372f,0xff6746]
const couro=[0x18172e,0x292944,0x424771,0x50568b]
const asa=[0x1d1025,0x372041,0x593662,0x936598]
export function ciborgue(pe){
 const capacete=pe(2),boca=pe(3),braco=pe(4),pulso=pe(5),garra=pe(6)
 // Encurtar os cones do disco até as bases de montagem do casco.
 capacete.molde(p=>{
    if(p.z>353&&p.y>320){p.y=319+(p.y-319)*.12;p.z=354+(p.z-354)*.14}
    if(p.y>395&&Math.abs(p.x)>110)p.y=382+(p.y-382)*.16
 })
 capacete.tubo([[0,282,335,18],[0,304,350,34],[0,308,356,34],[0,311,358,26]],aco,{brilho:.62})
 capacete.tubo([[0,304,353,25],[0,313,361,26],[0,334,379,20],[0,366,403,13],[0,401,414,7],[0,451,420,.02]],claro,{brilho:.59})
 for(const s of [-1,1]){
    capacete.tubo([[65,333,195,17],[98,349,199,25],[127,363,197,20],[143,390,193,14],[153,422,188,8],[155,457,182,.05]],aco,{s,eixo:[0,0,1],brilho:.57})
    // Têmporas articuladas com anéis de isolamento, chapa, porca e luz.
    const eixo=[0,1,0]
    for(const [x,y,z,r,tinta] of [[62,309,186,27,escuro],[73,309,186,24,aco],[78,309,186,13,escuro],[82,309,186,9,[0x8c0924,0xf61b2c,0xffb075]]]){
       capacete.tubo([[x-7,y,z,r*.86],[x,y,z,r],[x+3,y,z,r*.88],[x+4,y,z,r*.31]],tinta,{s,eixo,brilho:.43})
    }
    for(const [x,y,z,dx,dy,dz,w] of [[34,367,174,19,112,-61,24],[58,355,163,38,87,-102,25],[52,334,161,60,55,-117,26],[49,318,154,45,28,-116,20],[42,301,150,30,0,-88,15]]){
      capacete.tubo([[x,y,z,11],[x+dx*.28,y+dy*.38,z+dz*.33,w],[x+dx*.74,y+dy*.54,z+dz*.66,w*.73],[x+dx,y+dy,z+dz,.02]],crina,{s,achatado:.62,brilho:.15})
    }
    for(const [x,y,z,r,h] of [[10,217,354,8,15],[26,223,349,9,21],[39,228,339,9,23],[51,237,325,9,24],[62,245,308,10,32],[66,251,291,8,19],[68,255,273,8,20],[69,260,256,7,16]]){
      capacete.tubo([[x,y+8,z,r*.7],[x,y,z,r],[x+1,y-h*.51,z-2,r*.79],[x+1,y-h,z-7,.05]],dente,{s})
    }
    for(const [x,y,z] of [[9,193,315],[24,200,310],[38,211,303],[47,221,295],[54,230,283],[59,238,271]]){
      boca.tubo([[x,y-8,z,5],[x,y,z,6],[x,y+8,z-2,4],[x+1,y+14,z-5,.1]],dente,{s})
    }
    const wing=pe(s>0?10:11)
    for(const [x,y,z,r] of [[213,611,-41,7],[186,514,-92,6],[137,421,-104,5],[89,340,-149,4]]){
      wing.tubo([[65,339,55,r*1.4],[65+(x-65)*.35,339+(y-339)*.35,55+(z-55)*.35,r],[x,y,z,.1]],asa,{s,brilho:.12})
    }
 }
 const eixo=[0,1,0]
 braco.tubo([[127,272,55,45],[151,272,55,60],[175,272,55,55],[182,272,55,48]],escuro,{eixo,brilho:.52})
 braco.tubo([[167,272,55,45],[178,272,55,50],[185,272,55,45],[191,272,55,32],[196,272,55,19],[197,272,55,5]],aco,{eixo,brilho:.61})
 for(let k=0;k<8;k++){
    const a=k*Math.PI/4,y=272+42*Math.sin(a),z=55+42*Math.cos(a)
    braco.tubo([[184,y,z,5],[188,y,z,5],[190,y,z,3]],claro,{eixo,brilho:.48})
 }
 pulso.tubo([[139,191,66,35],[143,185,80,49],[151,174,97,51],[156,166,110,48]],escuro,{brilho:.32})
 pulso.tubo([[147,178,92,49],[150,173,99,51],[152,169,106,49]],aco,{brilho:.56})
 garra.molde(p=>{if(p.z>260)p.z=260+(p.z-260)*.09})
 for(const [x,y,z,dx,dy,dz] of [[176,95,246,4,-87,130],[206,103,250,42,-84,140],[239,114,235,56,-65,126]]){
   garra.tubo([[x-17,y+14,z-26,18],[x,y,z,25],[x+dx*.12,y+dy*.14,z+dz*.15,24]],escuro,{brilho:.4})
   garra.tubo([[x,y,z,19],[x+dx*.12,y+dy*.17,z+dz*.18,22],[x+dx*.23,y+dy*.29,z+dz*.35,18],[x+dx*.6,y+dy*.63,z+dz*.69,10],[x+dx,y+dy,z+dz,.03]],claro,{brilho:.78,lados:6})
 }
 const ponta=pe(15)
 ponta.ix.length=0
 ponta.tubo([[15,159,-228,22],[18,155,-248,26],[28,147,-319,17],[40,134,-403,12],[55,142,-502,.1]],couro,{brilho:.1})
}
