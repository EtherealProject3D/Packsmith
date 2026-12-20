const viewer=location.search==='?preview';
let popped=false,latestSelection,pinned=false,viewGeneration=0,readingPanel=false,rerun=false;
function panelMessage(type,body={}){
 window.ipc.postMessage(JSON.stringify({type,...body}));
}
function sendSelection(initial=false){
 if(!popped)return;
 if(!pack)return panelMessage('dock');
 panelMessage('selection',{project:pack.id,key:active?.k,tab,open:[...workspaces.keys()],
  initial:initial?{mode,tile,zoom,rotX,rotY,compare,game}:null});
}
window.panelReady=()=>{
 popped=true;
 document.body.classList.remove('expanded');
 document.body.classList.add('popped');
 $('pop').title='Dock preview';$('pop').innerHTML=icon('dock')+'Dock';
 sendSelection(true);
 gameResize?.disconnect();clearInterval(frameTimer);
};
window.panelDocked=()=>{
 popped=false;document.body.classList.remove('popped');
 $('pop').title='Pop out preview';$('pop').innerHTML=icon('pop');
 if(pack)preview();
};
function markPin(on){
 pinned=on;
 $('pin').classList.toggle('active',pinned);
 $('pin').setAttribute('aria-pressed',String(pinned));
 $('pin').innerHTML=icon('pin')+(pinned?'Pinned':'Follow selection');
 $('pin').title=pinned?'Follow selection':'Pin preview';
}
window.receiveSelection=message=>{
 latestSelection=message;
 if(message.initial){
  ({mode,tile,zoom,rotX,rotY,compare}=message.initial);
  Object.assign(game,message.initial.game);
 }
 if(pinned&&!message.open.includes(pack?.id))markPin(false);
 if(!pinned)refreshPanel();
};
async function refreshPanel(){
 if(!viewer||!latestSelection)return;
 if(readingPanel){rerun=true;return}
 readingPanel=true;
 try{
  const selected=latestSelection;
  const project=pinned?pack.id:selected.project;
  const key=pinned?active.k:selected.key;
  const changed=project!==pack?.id||key!==active?.k;
  const data=await rpc('viewerData',{project,generation:pack?.id===project?viewGeneration:0});
  if(!pinned&&latestSelection!==selected){rerun=true;return}
  if(data?.closed){
   markPin(false);$('art').textContent='Project closed';return;
  }
  if(data){
   pack=data;viewGeneration=data.generation;epoch++;
   modelCache.clear();lib=new Map(data.items.map(t=>[t.k,classify(t)]));
  }
  if(!data&&!changed)return;
  if(!pinned)tab=selected.tab;
  active=lib.get(key);
  selection=new Set(active?[active]:[]);
  $('pin').disabled=!active;
  if(changed&&!selected.initial){compare=false;zoom=1}
  $('viewerName').textContent=pack.name+'  /  '+(active?.name||'Select a texture');
  preview();
 }finally{
  readingPanel=false;
  if(rerun){rerun=false;refreshPanel()}
 }
}
async function startPanel(){
 document.body.className='viewer expanded';
 cat=await rpc('catalog');
 markPin(false);
 $('pin').onclick=()=>{markPin(!pinned);if(!pinned)refreshPanel()};
 $('dock').onclick=()=>panelMessage('dock');
 let resize;
 window.addEventListener('resize',()=>{
  clearTimeout(resize);
  resize=setTimeout(()=>{if(active&&['Tile','3D'].includes(mode))preview()},140);
 });
 setInterval(refreshPanel,1500);
 panelMessage('ready');
}
