// Render using logical GUI pixels. HD resource artwork is sampled directly
// into the output canvas and the same positions drive template slicing.
const game={world:true,items:true,text:true,animate:true,scale:0,tick:36};
const guiRoot='assets/minecraft/textures/';
const supplies='apple bread carrot cooked_beef golden_apple arrow feather paper map iron_ingot gold_ingot diamond emerald redstone coal stick string leather bone wheat book torch ender_pearl honey_bottle potion gunpowder lapis_lazuli'.split(' ');
const belt='diamond_sword diamond_pickaxe iron_axe bow fishing_rod shears flint_and_steel golden_carrot water_bucket'.split(' ');
const machines=['furnace','smoker','blast_furnace'];
let gameResize;
function gameItem(name,kind,i){
 switch(name){
  case 'Hotbar (9)':return belt[i];
  case 'Input':return kind==='smoker'?'beef':'iron_ore';
  case 'Fuel':return 'coal';
  case 'Output':return kind==='smoker'?'cooked_beef':machines.includes(kind)?'iron_ingot':'stick';
  case 'Armor':return ['diamond_helmet','diamond_chestplate','diamond_leggings','diamond_boots'][i];
  case 'Offhand':return 'torch';
  case 'Crafting grid':return i===0||i===(kind==='inventory'?2:3)?'oak_planks':null;
  default:return supplies[i%supplies.length];
 }
}
function gameFont(img){
 const sheet=document.createElement('canvas');
 let sizes=[];
 if(img){
  sheet.width=img.width;sheet.height=img.height;
  const ctx=sheet.getContext('2d',{willReadFrequently:true});
  ctx.drawImage(img,0,0);
  const data=ctx.getImageData(0,0,img.width,img.height).data,w=img.width/16,h=img.height/16;
  for(let n=32;n<=126;n++){
   let right=0;
   for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    if(data[4*((Math.floor(n/16)*h+y)*img.width+n%16*w+x)+3])right=Math.max(right,x+1);
   }
   sizes[n]=n===32?4:Math.round(8*right/w)+1;
  }
 }
 const colors=new Map();
 return (ctx,str,x,y,color,align='left')=>{
  if(!img){
   ctx.fillStyle=color;ctx.font='8px monospace';ctx.textBaseline='top';ctx.textAlign=align;ctx.fillText(str,x,y);return;
  }
  if(!colors.has(color)){
   const copy=document.createElement('canvas');copy.width=sheet.width;copy.height=sheet.height;
   const c=copy.getContext('2d');c.drawImage(sheet,0,0);c.globalCompositeOperation='source-in';
   c.fillStyle=color;c.fillRect(0,0,copy.width,copy.height);colors.set(color,copy);
  }
  const chars=Array.from(str,c=>c.charCodeAt(0)),width=chars.reduce((s,n)=>s+sizes[n],0)-1;
  if(align==='center')x-=Math.floor(width/2);
  if(align==='right')x-=width;
  const w=sheet.width/16,h=sheet.height/16;
  for(const n of chars){
   ctx.drawImage(colors.get(color),n%16*w,Math.floor(n/16)*h,w,h,x,y,8,8);
   x+=sizes[n];
  }
 };
}
async function inGame(t,img,id){
 const layout=layoutFor(t),kind=layout.kind;
 const scene=machines.includes(kind)?cat.layouts[guiRoot+'gui/container/'+kind+'.png']:layout;
 const menu=kind==='button';
 const [vw,vh]=menu?[212,134]:scene.view,[w,h]=scene.size;
 const art=$('art'),tools=$('previewTools'),stage=$('stage');
 stage.className='inGame';art.style.transform='';panX=panY=0;zoom=1;
 const images=new Map([[t.path,img]]),queue=new Map();
 function request(path){
  const entry=lib.get(guiRoot+path+'.png');
  if(!entry||(!entry.included&&!entry.library)||entry.missingSource)return;
  if(images.has(entry.path)||queue.has(entry.path))return entry.path;
  const image=new Image();
  queue.set(entry.path,new Promise(resolve=>{
   image.onload=()=>{images.set(entry.path,image);resolve()};
   image.onerror=()=>resolve();
   image.src=url(entry,entry.included?'img':'reference');
  }));
  return entry.path;
 }
 const pano=request('gui/title/background/panorama_0'),font=request('font/ascii');
 const skin=kind==='inventory'&&(request('entity/player/wide/steve')||request('entity/steve'));
 const machine=machines.includes(kind);
 const base=machine?request('gui/container/'+kind):t.path;
 const flame=machine&&request('gui/sprites/container/'+kind+'/lit_progress');
 const arrow=machine&&request('gui/sprites/container/'+kind+'/burn_progress');
 const buttons=menu?['button','button_highlighted','button_disabled'].map(name=>request('gui/sprites/widget/'+name)):[];
 const slots=[];
 for(const r of scene.regions){
  let [cols,rows]=r.grid;
  if(r.name==='Output')cols=rows=1;
  const [x,y,rw,rh]=r.rect;
  for(let j=0;j<rows;j++)for(let i=0;i<cols;i++){
   const n=j*cols+i,name=gameItem(r.name,kind,n);
   if(!name)continue;
   const path=request('item/'+name)||request('block/'+name);
   if(!path)continue;
   slots.push({path,x:x+i*rw/cols+(rw/cols-16)/2,y:y+j*rh/rows+(rh/rows-16)/2,
    tool:/_(sword|pickaxe|axe)$|^bow$|^fishing_rod$/.test(name),count:r.name==='Output'?4:r.name==='Fuel'?16:n%3===0?8+n:0});
  }
 }
 await Promise.all(queue.values());
 if(id!==previewId)return;
 const label=gameFont(images.get(font)),canvas=document.createElement('canvas');
 canvas.id='gameCanvas';canvas.setAttribute('aria-label',t.name+' in-game layout');
 const ctx=canvas.getContext('2d');
 const backdrop=document.createElement('div');backdrop.className='gameWorld';
 if(images.has(pano))backdrop.style.backgroundImage='linear-gradient(#09071488,#080514b0),url("'+images.get(pano).src+'")';
 stage.prepend(backdrop);
 art.replaceChildren(canvas);
 function draw(){
  if(id!==previewId)return;
  ctx.setTransform(canvas.width/vw,0,0,canvas.height/vh,0,0);
  ctx.imageSmoothingEnabled=false;ctx.clearRect(0,0,vw,vh);
  const bg=images.get(base);
  if(menu){
   const caption=(text,x,y,color)=>{
    label(ctx,text,x+1,y+1,'#222222','center');
    label(ctx,text,x,y,color,'center');
   };
   if(game.text)caption('Game Menu',106,4,'white');
   const entries=[['Back to Game',6,21,200,0],['Advancements',6,45,98,0],['Statistics',108,45,98,0],['Options...',6,69,98,1],['Open to LAN',108,69,98,2],['Save and Quit to Title',6,101,200,0]];
   for(const [name,x,y,width,variant] of entries){
    const sprite=images.get(buttons[variant])||bg;
    if(!sprite)continue;
    const half=width/2,sw=sprite.width*half/200;
    ctx.drawImage(sprite,0,0,sw,sprite.height,x,y,half,20);
    ctx.drawImage(sprite,sprite.width-sw,0,sw,sprite.height,x+half,y,half,20);
    if(game.text)caption(name,x+half,y+6,variant===2?'#a0a0a0':'white');
   }
   return;
  }
  if(bg)ctx.drawImage(bg,0,0,bg.width*vw/w,bg.height*vh/h,0,0,vw,vh);
  if(images.has(skin)){
   const player=images.get(skin),s=player.width/64;
   for(const [sx,sy,sw,sh,x,y] of [[8,8,8,8,42,11],[20,20,8,12,42,27],[44,20,4,12,34,27],[36,52,4,12,58,27],[4,20,4,12,42,51],[20,52,4,12,50,51]]){
    ctx.drawImage(player,sx*s,sy*s,sw*s,sh*s,x,y,sw*2,sh*2);
   }
  }
  if(machine){
   const f=images.get(flame),a=images.get(arrow);
   const remaining=14-Math.floor(game.tick*14/80),progress=1+Math.floor(game.tick*24/80);
   if(f)ctx.drawImage(f,0,f.height*(14-remaining)/14,f.width,f.height*remaining/14,56,50-remaining,14,remaining);
   if(a)ctx.drawImage(a,0,0,a.width*progress/24,a.height,79,34,progress,16);
  }
  if(game.text)for(const [str,x,y,center] of scene.labels){
   label(ctx,str,x,y,kind==='button'?'#ffffff':'#404040',center?'center':'left');
  }
  if(game.items)for(const {path,x,y,tool,count} of slots){
   const item=images.get(path);if(!item)continue;
   const size=Math.min(item.width,item.height);
   ctx.drawImage(item,0,0,size,size,x,y,16,16);
   if(tool){
    ctx.fillStyle='black';ctx.fillRect(x+2,y+13,13,2);
    ctx.fillStyle='#85ed32';ctx.fillRect(x+2,y+13,9,1);
   }else if(count&&game.text){
    label(ctx,String(count),x+17,y+10,'#3f3f3f','right');label(ctx,String(count),x+16,y+9,'white','right');
   }
  }
 }
 function size(){
  const factor=game.scale||Math.max(.25,Math.min((art.clientWidth-20)/vw,(art.clientHeight-20)/vh));
  canvas.style.width=Math.round(vw*factor)+'px';canvas.style.height=Math.round(vh*factor)+'px';
  const ratio=Math.min(12,factor*devicePixelRatio);
  canvas.width=Math.round(vw*ratio);canvas.height=Math.round(vh*ratio);
  draw();
 }
 function animate(){
  clearInterval(frameTimer);
  if(machine&&game.animate)frameTimer=setInterval(()=>{game.tick=(game.tick+1)%80;draw()},85);
 }
 function controls(){
  backdrop.hidden=!game.world;
  const toggle=(k,on,off)=>btn('game'+k,game[k]?on:off,'bare '+(game[k]?'active':''));
  tools.innerHTML=toggle('world','World','Dark')+
   (slots.length?toggle('items','Populated','Empty'):'')+
   (scene.labels.length||slots.length?toggle('text','Text on','Text off'):'')+
   (machine?toggle('animate','Pause','Play'):'')+
   '<select id="guiScale" aria-label="GUI scale" title="GUI scale">'+[0,1,2,3,4,5,6].map(n=>'<option value="'+n+'" '+(game.scale===n?'selected':'')+'>'+(n?'GUI '+n+'×':'Fit')+'</option>').join('')+'</select>';
  for(const k of ['world','items','text','animate'])if($('game'+k)){
   $('game'+k).onclick=()=>{game[k]=!game[k];controls();draw();animate()};
  }
  $('guiScale').onchange=e=>{game.scale=+e.target.value;panX=panY=0;zoom=1;transform();size()};
 }
 controls();size();animate();
 gameResize=new ResizeObserver(size);gameResize.observe(art);
}
