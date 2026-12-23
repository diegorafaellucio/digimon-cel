#[path="../../local/engine/crates/dwrc-psx/src/gpu/terreno.rs"]mod terreno;
mod world{pub struct Surface{pub w:usize,pub h:usize,pub pixels:Vec<u32>}}
use std::{io::Write,fs};
fn lerp(a:u32,b:u32,t:u32)->u32{
    const RB:u32=0xff00ff;
    const G:u32=0xff00;
    ((((a&RB)*(256-t)+(b&RB)*t)>>8)&RB)|((((a&G)*(256-t)+(b&G)*t)>>8)&G)
}
fn pack(r:f32,g:f32,b:f32)->u32{
    ((r.clamp(0.,255.) as u32)<<16)|((g.clamp(0.,255.)as u32)<<8)|(b.clamp(0.,255.)as u32)
}
fn testar(nome:&str){
    let dados=fs::read(format!("mapas/{nome}.cel")).unwrap();
    let inicio=std::time::Instant::now();
    let s=terreno::render(&dados,nome).unwrap();
    assert!(s.pixels.iter().all(|p|p>>24==255));
    println!("{nome} {} x {}  {:?}",s.w,s.h,inicio.elapsed());
    let mut img=fs::File::create(format!("amostras/{nome}-cel.ppm")).unwrap();
    write!(img,"P6\n{} {}\n255\n",s.w,s.h).unwrap();
    let mut row=Vec::with_capacity(s.w*3);
    for l in s.pixels.chunks_exact(s.w){
        row.clear();
        for p in l { row.extend([16,8,0].map(|k| (p>>k)as u8)); }
        img.write_all(&row).unwrap();
    }
}
fn main(){
    let mut v:Vec<_>=std::env::args().skip(1).collect();
    if v.is_empty(){v=fs::read_to_string("lista.txt").unwrap().lines().map(str::to_owned).collect()}
    std::thread::scope(|s|for k in 0..6{
        let lista=&v;
        s.spawn(move||for n in lista.iter().skip(k).step_by(6){testar(n)});
    });
}
