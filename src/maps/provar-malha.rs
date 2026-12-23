#[path="../../local/engine/crates/dwrc-psx/src/gpu/terreno.rs"]mod terreno;
#[path="../../local/engine/crates/dwrc-psx/src/gpu/world.rs"] mod world;
#[path="../../local/engine/crates/dwrc-psx/src/gpu/materials.rs"] mod materials;
const S:usize=4;
static ENABLED: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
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

    let inicio=std::time::Instant::now();
    let s=world::render(Box::leak(nome.to_string().into_boxed_str())).unwrap();
    println!("{} pixels sem cor, {} com alfa zero",s.pixels.iter().filter(|&&p| p & 0xffffff == 0).count(),s.pixels.iter().filter(|&&p|p>>24==0).count());
    println!("{nome} {} x {}  {:?}",s.w,s.h,inicio.elapsed());
    let mut img=fs::File::create(format!("local/atlas/{nome}.ppm")).unwrap();
    write!(img,"P6\n{} {}\n255\n",s.w,s.h).unwrap();
    let mut row=Vec::with_capacity(s.w*3);
    for l in s.pixels.chunks_exact(s.w){
        row.clear();
        for p in l { row.extend([16,8,0].map(|k| (p>>k)as u8)); }
        img.write_all(&row).unwrap();
    }
}
fn main(){ for nome in std::env::args().skip(1){testar(&nome)} }

