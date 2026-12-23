#[cfg(feature="mi")]
#[global_allocator]
static A: mimalloc::MiMalloc = mimalloc::MiMalloc;
use fxtranslate::{engine::Engine,shortlist::Shortlist};
use std::{time::Instant,sync::{Arc,Mutex,atomic::{AtomicUsize,Ordering::*}}};
fn cargar(p:&str,sl:bool,h:usize)->Engine{
  let e=Engine::load(format!("m/{p}.bin"),format!("m/{p}.spm"),format!("m/{p}.spm")).unwrap();
  let e=if sl{e.with_shortlist(Shortlist::load(format!("m/{p}.lex")).unwrap())}else{e};
  e.with_threads(h)}
fn viejo(e:&Engine,t:&[&str])->Vec<String>{ // lotes de 100 → bloques de 32 por largo
  let mut out=vec![];
  for l in t.chunks(100){let mut u:Vec<&str>=l.to_vec();u.sort_by_key(|t|(t.chars().count(),*t));u.dedup();
    let mut h=std::collections::HashMap::new();
    for b in u.chunks(32){h.extend(b.iter().copied().zip(e.translate_batch(b)));}
    out.extend(l.iter().map(|t|h[t].clone()));} out}
struct P<'a>(&'a Engine);unsafe impl Sync for P<'_>{}
fn nuevo(e:&Engine,t:&[&str],h:usize,lote:usize,b:usize)->Vec<String>{
  let mut out=vec![];
  for l in t.chunks(lote){let mut u:Vec<&str>=l.to_vec();u.sort_by_key(|t|(t.chars().count(),*t));u.dedup();
    let bs:Vec<&[&str]>=u.chunks(b).rev().collect();let n=AtomicUsize::new(0);let res=Mutex::new(std::collections::HashMap::new());let p=P(e);
    std::thread::scope(|s|{for _ in 0..h{let(p,n,bs,res)=(&p,&n,&bs,&res);s.spawn(move||{loop{let i=n.fetch_add(1,SeqCst);if i>=bs.len(){break}
      let r=p.0.translate_batch(bs[i]);res.lock().unwrap().extend(bs[i].iter().copied().zip(r));}});}});
    let m=res.into_inner().unwrap();out.extend(l.iter().map(|t|m[t].clone()));} out}
fn main(){
  let a:Vec<String>=std::env::args().collect();let _:Option<Arc<u8>>=None;
  let (p,c)=(a[1].as_str(),a[2].as_str());
  let s=std::fs::read_to_string(c).unwrap();let t:Vec<&str>=s.lines().collect();let car:usize=t.iter().map(|x|x.chars().count()).sum();
  println!("nucleo: {}  hilos: {:?}",fxtranslate::gemm::backend(),std::thread::available_parallelism());
  let mut base=0.0;let mut ref_:Vec<String>=vec![];
  for m in &a[3..]{
    let v:Vec<&str>=m.split(',').collect(); // modo,sl,hilos,lote,bloque
    let g=|i:usize|v.get(i).and_then(|x|x.parse::<usize>().ok()).unwrap_or(0);
    let i=Instant::now();let e=cargar(p,g(1)==1,if v[0]=="v"{g(2)}else{1});let tc=i.elapsed();
    let i=Instant::now();let r=if v[0]=="v"{viejo(&e,&t)}else{nuevo(&e,&t,g(2),g(3),g(4))};let d=i.elapsed().as_secs_f64();
    if base==0.0{base=d;ref_=r.clone()}
    let ig=r.iter().zip(&ref_).filter(|(a,b)|a==b).count();
    println!("{p} {m}: carga {:.2}s  {d:.1}s  {:.0} frases/s {:.0} car/s  x{:.2}  iguales {ig}/{}",tc.as_secs_f64(),t.len() as f64/d,car as f64/d,base/d,t.len());
    std::fs::write(format!("sal_{p}_{}.txt",m.replace(',',"_")),r.join("\n")).unwrap();
  }}
