// Layouts use Minecraft's native texture units even on HD packs.
function layoutFor(t){
 return t&&!pack?.modSource&&t.library?cat?.layouts?.[t.k]:null;
}
async function templateDialog(t){
 const key=t.k,layout=layoutFor(t);
 if(!layout)return;
 const state=await wait('Reading template…',()=>rpc('template',{key,mode:'info'}));
 if(!state||lib.get(key)!==t)return;
 const {regions,size:[w,h],view:[vw,vh]}=layout;
 const linked=key.includes('/gui/container/')&&['furnace','smoker','blast_furnace'].includes(layout.kind);
 const variants=linked?['lit_progress','burn_progress'].map(n=>lib.get(key.replace('/container/','/sprites/container/').replace('.png','/'+n+'.png'))).filter(layoutFor):[];
 const existing=state.check.overwrite;
 dialog(t.name+' template',
  '<div class="blueprint"><canvas id="regionMap" aria-label="Select a template region"></canvas><div id="parts">'+regions.map((r,i)=>btn('part'+i,esc(r.name),'bare')).join('')+'</div></div>'+
  '<div class="sub" id="regionDetails"></div>'+
  (variants.length?'<div class="row spriteLinks">Animated sprites '+variants.map((r,i)=>btn('sprite'+i,r.k.includes('lit_progress')?'Flame':'Arrow','bare')).join('')+'</div>':'')+
  '<label>Start with<select id="foundation">'+(state.exists?'<option value="resume">Reopen saved PSD</option>':'')+
  (existing?'<option value="current">Current pack artwork</option>':'')+
  '<option value="vanilla">Vanilla artwork</option><option value="blank">Blank layers with guides</option></select></label>'+
  '<p id="templateSize"></p><div class="path">'+esc(state.path)+'</div>'+
  '<label class="templateCheck"><input type="checkbox" id="autoApply" '+(state.sync||!state.check.conflict?'checked':'')+'>Update the pack PNG when I save this PSD</label>'+
  '<p>Packsmith excludes the two helper layers. Keep their names unchanged. Sync runs while this project is open.</p>'+
  '<div class="path">'+esc(destinationPath(workspaces.get(pack.id),key))+'</div>'+
  '<div class="row actions">'+(state.sync?btn('stopTemplate','Stop sync','bare'):'')+
  (state.exists?btn('applyTemplate','Apply saved PSD'):'')+btn('openTemplate','Open in PhotoCraft','primary','edit')+'</div>');
 const canvas=$('regionMap'),ctx=canvas.getContext('2d');
 const img=new Image(),vanilla=new Image();
 const scale=Math.max(1,Math.floor(960/Math.max(vw,vh)));
 canvas.width=vw*scale;canvas.height=vh*scale;
 ctx.scale(scale,scale);ctx.imageSmoothingEnabled=false;
 let index=0;
 function paint(){
  if(!canvas.isConnected)return;
  const start=$('foundation').value;
  const art=start==='current'||start==='resume'&&existing?img:vanilla;
  const factor=start==='current'&&img.naturalWidth?img.naturalWidth*(t.scale||1)/w:pack.resolution/16;
  $('templateSize').textContent=start==='resume'?'Keep saved layers. The map shows the pack layout.':
   (w*factor)+' × '+(h*factor)+' px · Java '+pack.version.id+(state.exists?' · Previous PSD will be backed up.':'');
  ctx.clearRect(0,0,vw,vh);
  if(start!=='blank'&&art.naturalWidth)ctx.drawImage(art,0,0,w,h);
  for(let i=regions.length-1;i>=0;i--){
   const r=regions[i], [x,y,rw,rh]=r.rect,[cols,rows]=r.grid.map(n=>n||1);
   $('part'+i).classList.toggle('active',i===index);
   if(i===index){ctx.fillStyle='#25d99f60';ctx.fillRect(x,y,rw,rh)}
   ctx.strokeStyle=i===index?'#4effbf':'#86bdbfaa';ctx.lineWidth=i===index?1.2:.45;
   for(let j=0;j<rows;j++)for(let c=0;c<cols;c++)ctx.strokeRect(x+c*rw/cols,y+j*rh/rows,rw/cols,rh/rows);
  }
  ctx.strokeStyle='#ffb458';ctx.lineWidth=.6;
  for(const [label,x,y,center] of layout.labels)ctx.strokeRect(center?x-label.length*3:x,y,label.length*6,9);
  const r=regions[index],[x,y,rw,rh]=r.rect;
  $('regionDetails').textContent=r.name+' · '+rw+' × '+rh+' at ('+x+', '+y+') · native units';
  if($('applyTemplate'))$('applyTemplate').hidden=start!=='resume';
 }
 img.onload=vanilla.onload=paint;
 if(existing)img.src=url(t);
 vanilla.src=url(t,'reference');
 regions.forEach((r,i)=>$('part'+i).onclick=()=>{index=i;paint()});
 variants.forEach((r,i)=>$('sprite'+i).onclick=()=>{modal.close();templateDialog(r)});
 canvas.onclick=e=>{
  const bounds=canvas.getBoundingClientRect(),x=e.offsetX*vw/bounds.width,y=e.offsetY*vh/bounds.height;
  const i=regions.findIndex(({rect:[a,b,c,d]})=>x>=a&&x<a+c&&y>=b&&y<b+d);
  if(i>=0){index=i;paint();$('part'+index).scrollIntoView({block:'nearest'})}
 };
 $('foundation').onchange=paint;paint();
 const run=mode=>{
  const sync=mode!=='stop'&&mode!=='apply'&&$('autoApply').checked;
  const replacing=state.check.conflict&&(sync||mode==='apply');
  const submit=async()=>{
   modal.close();
   await wait('Preparing layered artwork…',async()=>{
    const item=await rpc('template',{key,mode,check:state.check,sync,confirmed:replacing,rebuild:state.exists});
    if(item){Object.assign(t,item);epoch++;filter(false);updateFooter()}
    toast(item?'Saved pack PNG':mode==='stop'?'Template sync stopped':sync?'PSD saves will update this pack':'Editing the private PSD. Use Apply saved PSD when ready.');
   });
  };
  if(replacing)return confirmAction('Replace the existing PNG?',(sync?'Saving this PSD will replace ':'Apply this PSD to ')+destinationPath(workspaces.get(pack.id),key)+'?',submit);
  submit();
 };
 $('openTemplate').onclick=()=>run($('foundation').value);
 if($('applyTemplate'))$('applyTemplate').onclick=()=>run('apply');
 if($('stopTemplate'))$('stopTemplate').onclick=()=>run('stop');
}
