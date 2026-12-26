// Prueba de punta a punta de «Partidas con el PC» de PSP y PS1, y de «Partidas al día solas»: REX del PC y REX del celular (los dos para Linux).
// Lo que hay que tener antes está en pc_celular.js. Uso: xvfb-run -a node pc_psp.js <repo>. Firmado: CAZU
const {spawn}=require('child_process'),fs=require('fs');
const R=process.argv[2],S=ms=>new Promise(r=>setTimeout(r,ms));
fs.rmSync('/tmp/e/h',{recursive:true,force:true}); // todo queda en /tmp/e
const hogar=n=>{const h='/tmp/e/h/'+n;for(const d of ['.config','.local/share','.cache','Documents'])fs.mkdirSync(h+'/'+d,{recursive:true});fs.writeFileSync(h+'/.config/user-dirs.dirs','XDG_DOCUMENTS_DIR="$HOME/Documents"\n');return h};
const procs=[];
async function app(n,bin,puerto){const h=hogar(n);
 const p=spawn('dbus-run-session',['--','tauri-driver','--port',puerto,'--native-port',puerto+100],{env:{...process.env,HOME:h,XDG_DATA_HOME:h+'/.local/share',XDG_CONFIG_HOME:h+'/.config',XDG_CACHE_HOME:h+'/.cache',WEBKIT_DISABLE_COMPOSITING_MODE:'1',no_proxy:'*',HTTPS_PROXY:'',HTTP_PROXY:'',https_proxy:'',http_proxy:''},stdio:['ignore',fs.openSync(`/tmp/e/${n}.log`,'w'),fs.openSync(`/tmp/e/${n}.err`,'w')],detached:true});procs.push(p);
 await S(1500);
 const u=`http://127.0.0.1:${puerto}`;
 const pide=async(m,ruta,b)=>{const r=await(await fetch(u+ruta,{method:m,headers:{'content-type':'application/json'},body:b?JSON.stringify(b):undefined})).json();if(r.value?.error)throw Error(r.value.error+': '+r.value.message);return r.value};
 const s=(await pide('POST','/session',{capabilities:{alwaysMatch:{'tauri:options':{application:bin}}}})).sessionId;
 await pide('POST',`/session/${s}/timeouts`,{script:60000});
 const js=async(c,...args)=>{const r=await pide('POST',`/session/${s}/execute/async`,{script:`const fin=arguments[arguments.length-1],a=[...arguments].slice(0,-1);(async()=>{${c}})().then(v=>fin({v}),e=>fin({e:String(e&&e.message||e)}))`,args});if(r?.e)throw Error(r.e);return r?.v};
 const inv=(c,a)=>js('return await window.__TAURI__.core.invoke(a[0],a[1])',c,a||{});
 const foto=async f=>fs.writeFileSync(f,Buffer.from(await pide('GET',`/session/${s}/screenshot`),'base64'));
 const espera=async(c,ms=15000)=>{const t=Date.now();for(;;){const v=await js('return '+c);if(v)return v;if(Date.now()-t>ms)throw Error('no pasó: '+c);await S(200)}};
 return {js,inv,foto,espera,h}}
const ok=(c,t)=>{console.log((c?'✓ ':'✗ ')+t);if(!c)process.exitCode=1};
const SER='ULUS10000',pon=(d,n,t)=>{fs.mkdirSync(d+'/'+n,{recursive:true});fs.writeFileSync(d+'/'+n+'/DATA.BIN',t)},lee=(d,n)=>{try{return fs.readFileSync(d+'/'+n+'/DATA.BIN','utf8')}catch(e){return null}};
const copias=(d,n)=>{try{return fs.readdirSync(d+'/'+n).map(x=>fs.readFileSync(d+'/'+n+'/'+x+'/DATA.BIN','utf8'))}catch(e){return []}};
// Una tarjeta de PS1 con una partida; `marca` la distingue.
const tarjeta=m=>{const t=Buffer.alloc(0x20000);t.write('MC');for(let i=1;i<16;i++){t[i*128]=0xA0;t[i*128+8]=0xFF;t[i*128+9]=0xFF}t[128]=0x51;t.writeUInt32LE(8192,132);t.write('BASLUS-00001',138);t.write('SC',8192);t[12192]=m;return t};
const marca=f=>{try{return fs.readFileSync(f)[12192]}catch(e){return null}},marcas=d=>{try{return fs.readdirSync(d).map(x=>marca(d+'/'+x))}catch(e){return []}};
(async()=>{try{
 // Un juego de PS1 en la biblioteca de emuladores del PC.
 const emu='/tmp/e/h/pc/.local/share/com.cazu.rex/emuladores',disco='/tmp/e/h/pc/fifa.bin',iso='/tmp/e/h/pc/pes.bin';fs.mkdirSync('/tmp/e/h/pc',{recursive:true});fs.writeFileSync(iso,'x');fs.mkdirSync(emu,{recursive:true});fs.writeFileSync(disco,'x');
 const f=(id,consola,nombre,serie)=>({id,consola,nombre,serie,bytes:1,marca:[1,1],propio:true,falta:false,ultima_vez:0,nombre_mio:'',consola_mia:'',oculto:false});
 fs.writeFileSync(emu+'/biblioteca.json',JSON.stringify({carpetas:[],juegos:{[disco]:f('pcfifa','ps1','FIFA','SLUS-00001'),[iso]:f('pcpsp','psp','PSP de prueba',SER)}}));
 const [PC,CEL]=await Promise.all([app('pc',R+'/src-tauri/target/debug/rex',4444),app('cel',R+'/android/rex-movil/src-tauri/target/debug/rex-movil',4454)]);
 await PC.espera('!!window.__TAURI__&&!!window.RexTelefono');await CEL.espera('!!window.REX_ENLACE');
 const dp=PC.h+'/Documents/PPSSPP/PSP',sp=dp+'/SAVEDATA',dc=CEL.h+'/.local/share/com.cazu.rex.movil/psp',sc=dc+'/nucleo/PSP/SAVEDATA';
 pon(sc,SER+'A','cel');pon(sp,SER+'B','pc');pon(sp,'ULES99999X','de otro juego');
 const info=await PC.inv('puente_encender');const pin=info.pin||(await PC.inv('puente_nuevo_pin')).pin||await PC.inv('puente_nuevo_pin');
 await CEL.js(`localStorage.setItem('rex.tutorial','1');document.querySelectorAll('dialog[open]').forEach(d=>d.close());REX.mostrarConectar();document.querySelector('#dir').value='127.0.0.1';document.querySelector('#pin').value=a[0];document.querySelector('#btnEmparejar,#emparejar,#conectar button.primario')?.click()`,String(pin));
 await CEL.espera('REX.hayPC()');
 const con=`const p=REX.pc(),pc={base:p.base,llave:p.llave};`;
 const ver=async()=>Object.fromEntries((await CEL.js(con+`return await window.__TAURI__.core.invoke('consola_comparar',{pc,consola:'psp',serie:a[0],id:''})`,SER)).filas.map(f=>[f.carpeta,f.estado]));
 const pasa=(carpeta,sentido,serie=SER)=>CEL.js(con+`return await window.__TAURI__.core.invoke('consola_pasar',{pc,consola:'psp',serie:a[0],id:'',carpeta:a[1],sentido:a[2]})`,serie,carpeta,sentido);
 const falla=async f=>{try{await f;return ''}catch(e){return e.message}};
 let v=await ver();ok(v[SER+'A']==='llevar'&&v[SER+'B']==='traer'&&Object.keys(v).length===2,'compara y no muestra las de otro juego: '+JSON.stringify(v));
 await pasa(SER+'A','llevar');await pasa(SER+'B','traer');ok(lee(sp,SER+'A')==='cel'&&lee(sc,SER+'B')==='pc','pasan en los dos sentidos');
 v=await ver();ok(Object.values(v).every(x=>x==='igual'),'quedan iguales');
 pon(sp,SER+'A','pc2');v=await ver();ok(v[SER+'A']==='traer','sabe que avanzó en el PC');await pasa(SER+'A','traer');ok(lee(sc,SER+'A')==='pc2'&&copias(dc+'/partidas/copias',SER+'A').includes('cel'),'la trae y deja copia de la del celular');
 pon(sp,SER+'A','pc3');pon(sc,SER+'A','cel3');v=await ver();ok(v[SER+'A']==='choque','avisa si cambió en los dos');await pasa(SER+'A','llevar');ok(lee(sp,SER+'A')==='cel3'&&copias(dp+'/rex_copias',SER+'A').includes('pc3'),'gana la elegida y deja copia de la del PC');
 let m=await falla(pasa('ULES99999X','traer'));ok(m&&lee(sc,'ULES99999X')===null,'otro juego no pasa: '+m);
 m=await falla(pasa('..','llevar'));ok(!!m,'ruta rara no pasa: '+m);
 // Directo al PC, sin los filtros del celular.
 const p=await CEL.js('const p=REX.pc();return {base:p.base,llave:p.llave}');
 const manda=(c,s,l)=>fetch(p.base.replace(/\/$/,'')+'/api/psp/'+encodeURIComponent(c)+'?serie='+s,{method:'POST',headers:l?{authorization:'Bearer '+l}:{},body:'x'}).then(async r=>[r.status,await r.text()]);
 let r=await manda(SER+'A',SER);ok(r[0]===401,'sin llave: '+r[0]);
 for(const [c,t] of [['../../x','ruta'],['ULES99999X','otro juego'],[SER+'A','paquete dañado']]){r=await manda(c,SER,p.llave);ok(/"error"/.test(r[1])||r[0]>=400,t+': '+r)}
 ok(lee(sp,SER+'A')==='cel3','nada cambió');
 // El programa abierto en el PC
 fs.copyFileSync('/bin/sleep','/tmp/e/PPSSPPSDL');fs.chmodSync('/tmp/e/PPSSPPSDL',0o755);const x=spawn('/tmp/e/PPSSPPSDL',['60']);await S(500);
 m=await falla(pasa(SER+'A','llevar'));x.kill();ok(/abierto/.test(m),'con PPSSPP abierto no escribe: '+m);await S(500);

 // ---------- «Partidas al día solas» ----------
 const datos=CEL.h+'/.local/share/com.cazu.rex.movil',cc=datos+'/ps1/partidas/FIFA.mcr',cp=PC.h+'/.local/share/com.cazu.rex/consolas/ps1/partidas/pcfifa.mcr';
 const vuelta=async()=>{for(let i=0;i<40;i++){const r=await CEL.inv('al_dia_ronda',{});if(!r.ocupada)return r;await S(300)}throw Error('siempre ocupada')};
 fs.mkdirSync(datos+'/ps1/partidas',{recursive:true});fs.writeFileSync(cc,tarjeta(1));
 await CEL.inv('al_dia_config',{consolas:[{consola:'psp',serie:SER,id:'psp',nombre:'PSP de prueba'},{consola:'ps1',serie:'SLUS-00001',id:'FIFA',nombre:'FIFA'}]});
 let r2=await vuelta();await S(500);ok(marca(cp)===1&&!r2.error,'PS1: la del celular llega sola al PC '+JSON.stringify(r2));
 r2=await vuelta();ok(r2.traidas+r2.llevadas===0,'sin cambios no pasa nada');
 await S(1100);fs.writeFileSync(cp,tarjeta(2));await vuelta();ok(marca(cc)===2&&marcas(datos+'/ps1/partidas/copias/FIFA').includes(1),'PS1: trae la del PC y deja copia');
 await S(1100);fs.writeFileSync(cc,tarjeta(3));fs.writeFileSync(cp,tarjeta(4));r2=await vuelta();ok(marca(cc)===3&&marca(cp)===4&&r2.pendientes===1,'PS1: cambió en los dos, no toca ninguna y pregunta');
 let est=await CEL.inv('al_dia_estado');await CEL.inv('al_dia_resolver',{clave:est.pendientes[0].clave,que:'pc'});ok(marca(cc)===4&&marcas(datos+'/ps1/partidas/copias/FIFA').includes(3),'PS1: gana la del PC y queda copia de la otra');
 await S(1100);pon(sc,SER+'A','psp-cel');await vuelta();ok(lee(sp,SER+'A')==='psp-cel','PSP: la del celular llega al PC');
 await S(1100);pon(sp,SER+'A','psp-pc');await vuelta();ok(lee(sc,SER+'A')==='psp-pc','PSP: la del PC llega al celular');
 // Con un juego abierto en el celular no se escribe nada.
 await S(1100);fs.writeFileSync(cp,tarjeta(5));fs.writeFileSync(datos+'/juego_abierto','1');await vuelta();ok(marca(cc)===4,'con un juego abierto en el celular no toca nada');
 fs.rmSync(datos+'/juego_abierto');await vuelta();ok(marca(cc)===5,'al cerrarlo, en la vuelta siguiente pasa');
 // Una tarjeta vacía o rota no reemplaza nada.
 await S(1100);fs.writeFileSync(cp,Buffer.alloc(0));r2=await vuelta();ok(marca(cc)===5&&!!r2.error,'tarjeta rota en el PC: no la trae ni la pisa: '+r2.error);
 fs.writeFileSync(cp,tarjeta(5));
 await CEL.js(`REX_AL_DIA.pintar()`);await S(500);await CEL.foto('/tmp/e/al_dia.png');
 await S(1100);fs.writeFileSync(cc,tarjeta(6));fs.writeFileSync(cp,tarjeta(7));await vuelta();await CEL.js(`await REX_AL_DIA.pintar();document.querySelector('#pestanas [data-ir=telefono]').click();document.querySelector('#alDia').scrollIntoView()`);await S(800);await CEL.foto('/tmp/e/choque.png');
 await PC.inv('puente_apagar');r2=await vuelta();ok(!r2.error&&marca(cc)===6,'con el PC apagado no pasa ni avisa');
}catch(e){console.log('✗',e.message);process.exitCode=1}
for(const p of procs)try{process.kill(-p.pid)}catch(e){}
setTimeout(()=>process.exit(),500)})();
