; (async()=>{
 const until=async(fn,label)=>{
  for(let i=0;i<260;i++){
   if(fn())return;
   await new Promise(done=>setTimeout(done,40));
  }
  throw Error(label+' '+modal.innerText.slice(0,120));
 };
 const assert=(ok,label)=>{if(!ok)throw Error(label)};
 if(!viewer){
  await until(()=>pack&&!busy,'main load');
  restoreCategory('UI & HUD');
  $('gameMode').click();
  await until(()=>$('gameCanvas'),'main game');
  $('pop').click();
  await until(()=>popped,'pop');
  assert(!$('stage').offsetHeight&&$('info').offsetHeight,'Editor stays docked');
  await until(()=>!popped,'dock');
  assert($('stage').offsetHeight>0,'Stage back in main');
  window.ipc.postMessage('result ok');
 }else{
  await until(()=>$('gameCanvas')&&active,'popped game');
  assert(!$('info').offsetHeight&&$('stage').offsetHeight>0,'Viewer-only controls');
  $('pin').click();
  const key=active.k,project=pack.id;
  const iron='assets/minecraft/textures/block/iron_ore.png';
  window.receiveSelection({project,key:iron,tab:'Blocks',open:[project]});
  assert(pinned&&active.k===key,'Pin survives selection');
  const before=$('gameCanvas');
  await rpc('prepare',{keys:[iron],mode:'pixel',res:32});
  await refreshPanel();
  await until(()=>$('gameCanvas')&&$('gameCanvas')!==before,'Pinned redraw');
  assert(active.k===key&&lib.get(iron).included,'Pinned panel sees a saved item');
  $('pin').click();
  await until(()=>active?.k===iron,'Follow selection');
  $('modes').querySelector('[data-mode="3D"]').click();
  await until(()=>$('art').querySelector('.object'),'Floating model');
  $('modes').querySelector('[data-mode="Tile"]').click();
  await until(()=>$('art').querySelector('.tiles'),'Floating tiles');
  $('dock').click();
 }
})().catch(e=>window.ipc.postMessage('result '+e.message+' '+e.stack));
