// Prueba de punta a punta: REX del PC y REX del celular (los dos compilados para Linux) hablando de verdad.
// Antes: apt install webkit2gtk-driver xvfb zip; cargo install tauri-driver; npm i lz-string (en la carpeta de trabajo);
// compilar los dos con «cargo build --features tauri/custom-protocol».
// Uso: xvfb-run -a node pc_celular.js <repo> <carpeta de un juego RPG Maker 2000/2003>
// Firmado: CAZU
const {spawn,execSync}=require('child_process'),fs=require('fs'),path=require('path'),LZ=require('lz-string');
const R=process.argv[2],G2K=path.resolve(process.argv[3]),S=ms=>new Promise(r=>setTimeout(r,ms));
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
const cod=o=>LZ.compressToBase64(JSON.stringify(o)),dec=f=>JSON.parse(LZ.decompressFromBase64(fs.readFileSync(f,'utf8')));
const part=(oro,n)=>cod({party:{_gold:oro,_items:{},_weapons:{},_armors:{}},actors:{_data:{'@a':[null]}},n});
(async()=>{try{
 const g='/tmp/e/h/juegos/Aventura MV';fs.mkdirSync(g+'/www/js',{recursive:true});for(const d of ['data','save','img','audio'])fs.mkdirSync(g+'/www/'+d,{recursive:true});
 fs.writeFileSync(g+'/www/js/rpg_core.js','//');fs.writeFileSync(g+'/www/index.html','<html>');fs.writeFileSync(g+'/Game.exe','MZ falso');
 fs.writeFileSync(g+'/www/data/System.json','{"gameTitle":"Aventura MV"}');for(const f of ['Actors','Items','MapInfos','Weapons','Armors'])fs.writeFileSync(g+`/www/data/${f}.json`,'[null]');
 fs.writeFileSync(g+'/www/data/Enemies.json',JSON.stringify([null,{id:1,exp:10,gold:5,params:[100,0]}]));
 fs.writeFileSync(g+'/www/audio/música ñ.ogg',Buffer.alloc(80e6,7));for(let i=0;i<300;i++)fs.writeFileSync(g+`/www/img/c${i}.png`,'x'+i);
 const pcS=g+'/www/save/';fs.writeFileSync(pcS+'file1.rpgsave',part(100,1));fs.writeFileSync(pcS+'file2.rpgsave',part(200,2));
 fs.writeFileSync(pcS+'global.rpgsave',cod([null,{globalId:'x',title:'uno'},{globalId:'x',title:'dos'}]));
 const [PC,CEL]=await Promise.all([app('pc',R+'/src-tauri/target/debug/rex',4444),app('cel',R+'/android/rex-movil/src-tauri/target/debug/rex-movil',4454)]);
 await PC.espera('!!window.__TAURI__&&!!window.RexTelefono');await CEL.espera('!!window.REX_ENLACE');
 const J=await PC.inv('biblioteca_agregar',{carpeta:g});const info=await PC.inv('puente_encender');console.log('puente',JSON.stringify(info).slice(0,160));
 const pin=info.pin||(await PC.inv('puente_nuevo_pin')).pin||await PC.inv('puente_nuevo_pin');
 await CEL.js(`localStorage.setItem('rex.tutorial','1');document.querySelectorAll('dialog[open]').forEach(d=>d.close());REX.mostrarConectar();document.querySelector('#dir').value='127.0.0.1';document.querySelector('#pin').value=a[0];document.querySelector('#btnEmparejar,#emparejar,#conectar button.primario')?.click()`,String(pin));
 await CEL.espera('REX.hayPC()');await CEL.espera(`document.querySelector('#pcNombre').classList.contains('ok')`);ok(true,'emparejado y avisos en vivo');
 const toca=(q)=>CEL.js(`const b=document.querySelector('dialog[open] '+a[0]);if(!b)throw 'no hay '+a[0]+': '+(document.querySelector('dialog[open]')?.innerText||document.querySelector('#aviso').textContent);b.click()`,q);
 // lo que el celular le va contando al PC (tarjeta de rex-pase-pc.js)
 await PC.js(`window.__pase=[];await window.__TAURI__.event.listen('puente-pase',e=>window.__pase.push(e.payload))`);
 const pase=async(sentido,fin,t)=>{await S(1200);const v=await PC.js('return window.__pase.splice(0)');ok(v.length>=2&&v[0].fase==='pasando'&&v.at(-1).fase===fin&&v.every(x=>x.sentido===sentido&&x.id===v[0].id),t+': '+v.map(x=>x.fase+' '+x.hechos).join(', '))};
 // PC → celular desde el botón del PC
 await PC.js('window.alert=()=>{}');PC.inv('puente_ofrecer_juego',{id:J.id}).catch(e=>console.log('ofrecer',e.message));
 await CEL.espera(`!!document.querySelector('dialog[open] [data-a=si]')`);await toca('[data-a=si]');await CEL.espera(`!!document.querySelector('dialog[open] [data-a=todo]')`);const t0=Date.now();await toca('[data-a=todo]');
 await CEL.espera(`!!document.querySelector('dialog[open] [data-a=jugar]')`,60000);console.log('   80 MB + 300 archivos en',Date.now()-t0,'ms');await toca('[data-a=cerrar]');
 await pase('al-celular','listo','el PC ve el envío PC → celular');
 let L=await CEL.inv('juegos_lista');const j=L[0];const cS=j.web+'/save/';ok(j.motor==='rpgmaker-mv'&&j.pc?.id===J.id&&j.pc.auto,'juego en el celular, unido');
 ok(fs.existsSync(j.web+'/audio/música ñ.ogg')&&fs.statSync(j.web+'/audio/música ñ.ogg').size===80e6&&fs.readdirSync(j.web+'/img').length===300,'archivos completos');ok(!fs.existsSync(j.carpeta+'/Game.exe'),'el .exe no viaja');
 ok(dec(cS+'file1.rpgsave').party._gold===100&&dec(cS+'global.rpgsave')[2].title==='dos','partidas del PC en el celular');
 // trucos en el celular
 const t=await CEL.inv('trucos_listar',{id:j.id});ok(t.guardados.length>=2,'trucos ve las partidas: '+t.guardados.map(x=>x.archivo));
 // cambia 1 en el celular, 2 en el PC, 3 nueva en el celular
 await S(1100);fs.writeFileSync(cS+'file1.rpgsave',part(111,1));fs.writeFileSync(cS+'file3.rpgsave',part(333,3));const gl=dec(cS+'global.rpgsave');gl[3]={globalId:'x',title:'tres'};fs.writeFileSync(cS+'global.rpgsave',cod(gl));fs.writeFileSync(pcS+'file2.rpgsave',part(222,2));
 const par=()=>CEL.js(`REX_ENLACE.partidas(REX.locales()[0])`);
 await par();await CEL.espera(`!!document.querySelector('dialog[open] [data-a=todo]')`);await CEL.foto('/tmp/e/partidas.png');await toca('[data-a=todo]');await S(1500);
 ok(dec(pcS+'file1.rpgsave').party._gold===111,'1 pasó al PC');ok(dec(cS+'file2.rpgsave').party._gold===222,'2 pasó al celular');ok(fs.existsSync(pcS+'file3.rpgsave')&&dec(pcS+'global.rpgsave')[3]?.title==='tres','3 nueva en el PC y en su índice');
 // choque
 await S(1100);fs.writeFileSync(cS+'file1.rpgsave',part(1,1));fs.writeFileSync(pcS+'file1.rpgsave',part(2,1));await CEL.js(`REX_ENLACE.despues(a[0])`,j.id);
 await CEL.espera(`!!document.querySelector('dialog[open] [data-a=pc]')`);await toca('[data-a=pc]');await S(1200);ok(dec(cS+'file1.rpgsave').party._gold===2,'choque: gana la del PC');
 console.log('   copias en el celular:',execSync(`find '${j.carpeta}' -path '*rex_copias*' -type f | wc -l`).toString().trim());
 // «Partidas al día solas»
 const vuelta=async()=>{for(let i=0;i<40;i++){const r=await CEL.inv('al_dia_ronda',{});if(!r.ocupada)return r;await S(300)}throw Error('siempre ocupada')};
 await vuelta();await S(1100);fs.writeFileSync(cS+'file2.rpgsave',part(2222,2));let r2=await vuelta();ok(dec(pcS+'file2.rpgsave').party._gold===2222,'al día sola: celular → PC '+JSON.stringify(r2));
 await S(1100);fs.writeFileSync(pcS+'file2.rpgsave',part(2223,2));await vuelta();ok(dec(cS+'file2.rpgsave').party._gold===2223,'al día sola: PC → celular');
 await S(1100);fs.writeFileSync(cS+'file2.rpgsave',part(5,2));fs.writeFileSync(pcS+'file2.rpgsave',part(6,2));r2=await vuelta();ok(dec(cS+'file2.rpgsave').party._gold===5&&dec(pcS+'file2.rpgsave').party._gold===6&&r2.pendientes===1,'al día sola: choque, no toca ninguna');
 let est=await CEL.inv('al_dia_estado');await CEL.inv('al_dia_resolver',{clave:est.pendientes[0].clave,que:'celular'});ok(dec(pcS+'file2.rpgsave').party._gold===6-1,'choque resuelto con la del celular');
 const meta=path.join(CEL.h,'.local/share/com.cazu.rex.movil/juegos',j.id+'.json'),sinPC=()=>{const m=JSON.parse(fs.readFileSync(meta));delete m.pc;delete m.no_unir;fs.writeFileSync(meta,JSON.stringify(m))};
 await CEL.inv('juego_enlazar',{id:j.id,pcId:'',nombre:null,auto:null});await vuelta();ok(!(await CEL.inv('juegos_lista'))[0].pc,'separado a mano: no lo vuelve a unir');
 sinPC();await vuelta();ok((await CEL.inv('juegos_lista'))[0].pc?.id===J.id,'mismo nombre, motor y versión: se une solo');
 // carpeta y ajustes
 const c=await CEL.inv('carpeta_analizar',{id:j.id});console.log('   notas:',c.notas.map(n=>n.t).join(' | '));
 await CEL.inv('ajustes_poner',{id:j.id,ajustes:{exp:5,oro:2,tiendas_gratis:false,enemigos_debiles:true}});let en=JSON.parse(fs.readFileSync(j.web+'/data/Enemies.json'))[1];ok(en.exp===50&&en.gold===10&&en.params[0]===50,'ajustes puestos');
 await CEL.inv('ajustes_poner',{id:j.id,ajustes:{exp:1,oro:1,tiendas_gratis:false,enemigos_debiles:false}});en=JSON.parse(fs.readFileSync(j.web+'/data/Enemies.json'))[1];ok(en.exp===10&&en.gold===5&&en.params[0]===100,'ajustes quitados');
 // celular → PC: un juego 2000 agregado como .zip
 execSync(`cd '${path.dirname(G2K)}' && zip -qr /tmp/e/h/Yume.zip '${path.basename(G2K)}'`);const y=await CEL.inv('juego_importar',{ruta:'/tmp/e/h/Yume.zip'});await CEL.js('await REX.recargar()');
 CEL.js(`REX_ENLACE.llevar(REX.locales().find(x=>x.id===a[0]))`,y.id);await CEL.espera(`!!document.querySelector('dialog[open] [data-a=todo]')`);await toca('[data-a=todo]');
 await PC.espera(`!!document.querySelector('.rxd-fondo .si')`);await PC.foto('/tmp/e/pide.png');await PC.js(`[...document.querySelectorAll('.rxd-fondo .si')].at(-1).click()`);
 await CEL.espera(`/ya está en el PC/.test(document.querySelector('dialog[open]')?.innerText||'')`,30000);await CEL.foto('/tmp/e/llego.png');await toca('[data-a=cerrar]');
 await pase('al-pc','listo','el PC ve el envío celular → PC');
 // cancelado a medias: el PC se entera
 CEL.inv('juego_traer',{pc:await CEL.js('return {base:REX.pc().base,llave:REX.pc().llave}'),id:J.id,local:null}).catch(()=>{});await CEL.js(`await new Promise(r=>setTimeout(r,60));await window.__TAURI__.core.invoke('transferencia_cancelar')`);await pase('al-celular','error','cancelar → el PC ve «error»');
 const bib=await PC.inv('biblioteca_listar');const nuevo=bib.find(x=>x.id!==J.id);ok(!!nuevo,'en la biblioteca del PC: '+nuevo?.nombre+' → '+nuevo?.carpeta);
 if(nuevo)console.log('   diferencias:',execSync(`diff -rq '${nuevo.carpeta}' '${y.carpeta}' | grep -v rex | head -5; true`).toString()||'ninguna');
 // copias bajadas por separado: otra versión (más variables) → avisa y no toca nada hasta aceptar
 const g2='/tmp/e/h/juegos/Heroe';fs.cpSync(g,g2,{recursive:true,filter:f=>!f.endsWith('.ogg')});
 fs.writeFileSync(g2+'/www/data/System.json',JSON.stringify({gameTitle:'Héroe',variables:Array(30).fill('')}));
 const J2=await PC.inv('biblioteca_agregar',{carpeta:g2});fs.writeFileSync(g2+'/www/save/file1.rpgsave',part(555,1));
 fs.mkdirSync('/tmp/e/h/zip/Heroe',{recursive:true});fs.cpSync(g2+'/www','/tmp/e/h/zip/Heroe/www',{recursive:true});fs.rmSync('/tmp/e/h/zip/Heroe/www/save',{recursive:true});
 fs.writeFileSync('/tmp/e/h/zip/Heroe/www/data/System.json',JSON.stringify({gameTitle:'Hero',variables:Array(20).fill('')}));
 execSync('cd /tmp/e/h/zip && zip -qr ../Heroe.zip Heroe');const h2=await CEL.inv('juego_importar',{ruta:'/tmp/e/h/Heroe.zip'});await CEL.js('await REX.recargar()');
 CEL.js(`REX_ENLACE.traer(a[0],'Heroe')`,J2.id);await CEL.espera(`!!document.querySelector('dialog[open] [data-a=partidas]')`);await CEL.foto('/tmp/e/elige.png');await toca('[data-a=partidas]');
 await CEL.espera(`!!document.querySelector('dialog[open] [data-a^="u:"]')`);await toca(`[data-a="u:${h2.id}"]`);
 await CEL.espera(`!!document.querySelector('dialog[open] [data-a=todo]')`);await toca('[data-a=todo]');await CEL.espera(`!!document.querySelector('dialog[open] [data-a=si]')`);await CEL.foto('/tmp/e/version.png');
 ok(!fs.existsSync(h2.web+'/save/file1.rpgsave'),'versión distinta: no pasa nada sin permiso');await toca('[data-a=si]');await S(1500);ok(fs.existsSync(h2.web+'/save/file1.rpgsave')&&dec(h2.web+'/save/file1.rpgsave').party._gold===555,'al aceptar, la partida pasa');
 const otra=await CEL.js(`return await window.__TAURI__.core.invoke('partidas_comparar',{pc:{base:REX.pc().base,llave:REX.pc().llave},id:a[0]})`,h2.id);ok(otra.distinto.length===0,'y no vuelve a preguntar');
 // jugar aquí y comprobar (sin Sunshine en esta máquina)
 await CEL.js('document.querySelectorAll("dialog[open]").forEach(d=>d.close());REX_VER.jugar()');await CEL.espera(`!!document.querySelector('dialog[open] [data-a=preparar]')`,20000);await toca('[data-a=preparar]');
 await PC.espera(`!!document.querySelector('.rextPl li')`);await S(400);await PC.foto('/tmp/e/preparar.png');await CEL.foto('/tmp/e/asistente.png');ok(true,'el celular abre «dejar listo» en el PC');await PC.js(`[...document.querySelectorAll('.rxd-fondo .no')].at(-1).click()`);
 await CEL.js('document.querySelectorAll("dialog[open]").forEach(d=>d.close());REX_VER.comprobar()');await CEL.espera(`!!document.querySelector('dialog[open] [data-a=otra]')`,30000);await CEL.foto('/tmp/e/comprobar.png');console.log('   '+(await CEL.js(`return [...document.querySelectorAll('.revisa')].map(x=>x.innerText.replace(/\\n+/g,' ')).join(' | ')`)));
 await PC.inv('puente_apagar');await CEL.js(`document.querySelector('dialog[open] [data-a=otra]').click()`);await CEL.espera(`/REX no contesta/.test(document.querySelector('dialog[open]')?.innerText||'')`,30000);ok(true,'dice que el PC está encendido pero REX no contesta');await CEL.js('document.querySelectorAll("dialog[open]").forEach(d=>d.close())');await PC.inv('puente_encender');await CEL.espera(`document.querySelector('#pcNombre').classList.contains('ok')`,40000);
 // corte: se apaga el puente y vuelve
 await PC.inv('puente_apagar');await CEL.espera(`document.querySelector('#pcNombre').classList.contains('mal')`,30000);await PC.inv('puente_encender');const t1=Date.now();await CEL.espera(`document.querySelector('#pcNombre').classList.contains('ok')`,40000);ok(true,'reconectó solo en '+(Date.now()-t1)+' ms');
}catch(e){console.log('FALLO',e.message);process.exitCode=1}
for(const p of procs)try{process.kill(-p.pid,'SIGTERM')}catch{}
setTimeout(()=>process.exit(),500)})();
