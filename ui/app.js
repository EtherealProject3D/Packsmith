'use strict';
const $=id=>document.getElementById(id);
const paths={
 pop:'M13 4h7v7 M20 4L10 14 M10 5H4v15h15v-6',
 dock:'M3 4h18v16H3z M15 4v16 M6 12h6 M9 9l3 3-3 3',
 pin:'M14 3l7 7-3 1-4 5 1 3-10-10 3 1 5-4z M9 15l-6 6',
 screen:'M2 4h20v14H2z M8 21h8 M12 18v3',
 tools:'M3 3l4 1 12 12-3 3L4 7z M13 20l7-7 M16 16l5 5 M3 21l6-6 M14 8l5-5 M14 3q6 0 7 7',
 update:'M20 10A8 8 0 0 0 6 6L3 9M3 4V9H8M4 14A8 8 0 0 0 18 18L21 15M21 20V15H16',
 cube:'M12 2 22 7.5V17L12 22 2 17V7.5ZM2 7.5 12 13 22 7.5M12 13V22',
 grid:'M3 3H10V10H3ZM14 3H21V10H14ZM3 14H10V21H3ZM14 14H21V21H14Z',
 image:'M3 3H21V21H3ZM3 16L9 10 14 15 17 12 21 16M16 7h.5v.5H16Z',
 folder:'M2 6Q2 4 4 4H9L11 7H20Q22 7 22 9V18Q22 20 20 20H4Q2 20 2 18ZM2 10H22',
 down:'M6 9 12 15 18 9',plus:'M4 12H20M12 4V20',minus:'M4 12H20',
 export:'M4 14V20H20V14M12 15V3M7 8L12 3 17 8',import:'M4 14V20H20V14M12 3V15M7 10L12 15 17 10',
 search:'M18 10.5A7.5 7.5 0 1 1 3 10.5 7.5 7.5 0 0 1 18 10.5ZM16 16 21 21',
 expand:'M3 9V3H9M15 3H21V9M3 15V21H9M15 21H21V15',
 star:'M12 2 15 8.5 22 9.3 17 14.3 18.3 21.5 12 18.2 5.7 21.5 7 14.3 2 9.3 9 8.5Z',
 items:'M3 9 8 3H16L21 9 12 21ZM3 9H21M8 3L9 9 12 21 15 9 16 3',
 mobs:'M6 9Q2 5 6 3L10 6H14L18 3Q22 5 18 9V16Q18 21 12 21T6 16ZM9 12V13M15 12V13M10 17H14',
 armor:'M8 3 3 6 1 12 6 14V21H18V14L23 12 21 6 16 3Q12 10 8 3Z',
 ui:'M2 4H22V20H2ZM2 9H22M9 9V20',
 sun:'M17 12A5 5 0 1 1 7 12 5 5 0 1 1 17 12M12 1V3M12 21V23M1 12H3M21 12H23M4 4 6 6M18 18 20 20M4 20 6 18M18 6 20 4',
 effect:'M9 3Q9 11 2 12 9 13 9 21 10 13 17 12 10 11 9 3ZM18 2V8M15 5H21M19 16V20M17 18H21',
 mods:'M3 4H9A3 3 0 1 1 15 4H21V10A3 3 0 1 0 21 16V21H15A3 3 0 1 0 9 21H3V16A3 3 0 1 0 3 10Z',
 more:'M4 12h1M11.5 12h1M19 12h1',check:'M4 12 9 17 20 6',x:'M5 5 19 19M5 19 19 5',
 edit:'M4 16 16 4 20 8 8 20 3 21ZM13 7 17 11',layers:'M2 7 12 2 22 7 12 12ZM2 12 12 17 22 12M2 17 12 22 22 17'
};
const icon=i=>'<i><svg viewBox="0 0 24 24"><path d="'+paths[i]+'"/></svg></i>';
document.querySelectorAll('[data-i]').forEach(el=>el.outerHTML=icon(el.dataset.i));
const esc=s=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const human=s=>s.replaceAll('_',' ').replace(/\b\w/g,a=>a.toUpperCase());
const num=n=>n.toLocaleString('en-US');
const modal=$('modal');
let pack,cat,tab='Blocks',group='All',mod='',active,items=[],lib=new Map(),selection=new Set(),epoch=0,busy=false;
let mode='2D',tile=3,zoom=1,compare=false,rotX=-23,rotY=-35,cardSize=146,timer,previewId=0,anchor=0;
const tabs={'All':'grid','Blocks':'cube','Items':'items','Weapons & Tools':'tools','Mobs':'mobs','Armor & Gear':'armor','Objects':'layers','UI & HUD':'ui','World & Maps':'sun','Effects':'effect','Paintings':'image','Mods':'mods'};
const featured=('block/diamond_ore block/oak_planks block/moss_block block/bricks block/amethyst_block block/bookshelf block/crafting_table_top block/stone_bricks block/melon_side block/gold_block block/cherry_leaves block/oxidized_copper block/glowstone block/grass_block_side block/lapis_block block/cobblestone block/carved_pumpkin block/dirt block/diamond_block block/birch_log block/bamboo_planks block/redstone_ore block/emerald_block block/sand block/bee_nest_front block/obsidian block/azalea_leaves block/iron_ore block/sea_lantern block/hay_block_side entity/zombie/zombie entity/skeleton/skeleton entity/player/wide/alex item/apple item/diamond item/golden_carrot item/ender_pearl item/book item/emerald item/bucket item/honey_bottle gui/sprites/hud/heart/full gui/sprites/hud/food_full gui/sprites/hud/armor_full gui/sprites/hud/crosshair gui/sprites/hud/hotbar gui/sprites/widget/button gui/container/inventory gui/container/crafting_table gui/sprites/hud/experience_bar_progress gui/sprites/hud/air gui/sprites/widget/checkbox_selected').split(' ');
function classify(t){
 const bits=t.k.split('/');t.ns=bits[1];t.path=bits.slice(3).join('/');t.type=bits[3];
 t.name=human(bits.at(-1).slice(0,-4));if(t.path.includes('/heart/'))t.name='Heart '+t.name;
 t.search=(t.ns+' '+t.path+' '+t.name).toLowerCase().replace(/[_/]/g,' ');
 t.rank=featured.indexOf(t.path.slice(0,-4));if(t.rank<0)t.rank=999;
 t.refs=pack.references?.[t.k]||{};
 t.users=Object.keys(t.refs);
 t.mod=t.ns!=='minecraft'||t.modded;
 t.sourceType=!t.library?'Unknown':t.mod?'Mod-specific':'Shared';
 if(t.mod&&!t.users.includes(t.ns))t.users.push(t.ns);
 [t.section,t.group]=categoryFor(t.path,t.mod&&!pack.modSource);
 t.search+=' '+t.section.toLowerCase()+' '+t.group.toLowerCase();
 return t;
}
async function rpc(op,body={}){
 const r=await fetch('/api',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({op,project:pack?.id,...body})});
 if(!r.ok)throw Error(await r.text());return r.json();
}
function toast(s,undo){
 const box=$('toast');box.textContent=s;box.hidden=false;clearTimeout(timer);
 if(undo){
  const action=document.createElement('button');action.id='undoRemove';action.textContent='Undo';
  action.onclick=()=>{if(!busy){box.hidden=true;undo()}};
  box.append(action);
 }
 timer=setTimeout(()=>box.hidden=true,undo?12000:3400);
}
async function wait(label,fn){
 if(busy)return;busy=true;$('busy').lastElementChild.textContent=label;
 const indicator=setTimeout(()=>$('busy').hidden=false,160);
 try{return await fn()}catch(e){failure(e)}finally{clearTimeout(indicator);busy=false;$('busy').hidden=true}
}
function failure(e){
 if(modal.open){$('error').textContent=e.message;return}
 dialog('Something needs attention','<p class="error">'+esc(e.message)+'</p>');
}
window.onunhandledrejection=e=>failure(e.reason);
// Keep lightweight view state here. The Rust worker owns each tab's pack files.
const workspaces=new Map();
// The private pack id survives a move or rename. Category preferences never
// enter the resource pack. Save on scroll so closing Windows needs no unload RPC.
function browseKey(){return 'packsmith.browse.'+pack.id}
function saveCategory(){
 if(!pack||document.body.classList.contains('noProject'))return;
 const id=browseKey();
 localStorage.setItem(id,tab);
 localStorage.setItem(id+'|'+tab,JSON.stringify({group,mod,source:$('sourceFilter').value,cardSize,
  scroll:$('viewport').scrollTop,strip:$('groups').scrollLeft,
  query:$('search').value,status:$('filter').value,sort:$('sort').selectedIndex}));
}
function restoreCategory(next){
 tab=Object.hasOwn(tabs,next)?next:'Blocks';
 let view={};
 try{view=JSON.parse(localStorage.getItem(browseKey()+'|'+tab))||{}}catch{}
 $('sourceFilter').value=view.source||'';
 group=view.group||'All';mod=view.mod||'';cardSize=view.cardSize||146;
 $('search').value=view.query||'';$('filter').value=view.status||'';$('sort').selectedIndex=view.sort||0;
 selectedTab(false);
 $('groups').scrollLeft=view.strip||0;
 $('viewport').scrollTop=view.scroll||0;
 draw(true);
 saveCategory();
}
function rememberView(){
 saveCategory();
 if(!pack)return;
 const entry=workspaces.get(pack.id);if(!entry)return;
 entry.view={source:$('sourceFilter').value,tab,group,mod,mode,tile,zoom,compare,rotX,rotY,cardSize,anchor,
  query:$('search').value,status:$('filter').value,sort:$('sort').selectedIndex,
  strip:$('groups').scrollLeft,active:active?.k,selected:[...selection].map(t=>t.k),scroll:$('viewport').scrollTop,
  side:document.querySelector('aside').scrollTop,prep:$('method')?.value,scaling:$('scaling')?.value,res:$('res')?.value};
}
function renderProjects(){
 $('projects').innerHTML=[...workspaces].map(([id,p],i)=>
  '<div class="projectTab '+(p.modSource?'modProject ':'packProject ')+(pack?.id===id?'active':'')+'" data-idx="'+i+'">'+
  '<button role="tab" aria-selected="'+(pack?.id===id)+'" class="tabName" title="'+esc(p.folder)+'">'+
  '<span class="projectType">'+(p.modSource?'Mod Source':'Resource Pack')+'</span><span class="cut">'+esc(p.name)+'</span>'+(p.modSource?'':'<span class="tabRes">'+p.res+'×</span>')+'</button>'+
  (pack?.id===id?'<button id="project" title="Pack settings and actions" aria-label="Pack settings and actions" aria-haspopup="menu">'+icon('down')+'</button>':'')+
  '<button class="closeTab" aria-label="Close '+esc(p.name)+'" title="Close tab">'+icon('x')+'</button></div>'
 ).join('');
 if($('project'))$('project').onclick=projectMenu;
 $('projects').querySelector('.active')?.scrollIntoView({inline:'nearest',block:'nearest'});
}
function clearProject(){
 dismissMenu();$('toast').hidden=true;
 pack=null;sendSelection();active=null;items=[];lib.clear();selection.clear();modelCache.clear();previewId++;
 clearInterval(frameTimer);epoch++;document.body.classList.remove('expanded');document.body.classList.add('noProject');
 $('welcome').hidden=false;$('grid').replaceChildren();$('art').replaceChildren();$('info').replaceChildren();
 $('footerMsg').textContent='No open projects';$('saved').textContent='';renderProjects();
}
async function projectAction(id,close=false,detach=false){
 if(busy||modal.open||!workspaces.has(id)||(!close&&pack?.id===id))return;
 saveCategory();
 const ids=[...workspaces.keys()],idx=ids.indexOf(id);
 const next=pack?.id===id?ids[idx+1]||ids[idx-1]:pack?.id;
 if(detach){rememberView();localStorage.setItem('detach|'+id,JSON.stringify(workspaces.get(id).view||null))}
 await wait(detach?'Moving project…':close?'Closing project…':'Switching project…',async()=>{
  const data=await rpc(detach?'detach':close?'closeTab':'switchTab',close?{close:id,to:next}:{to:id});
  if(close)workspaces.delete(id);
  if(!data)clearProject();
  else if(pack.id===data.id)renderProjects();
  else load(data);
 });
}
$('newWindow').onclick=()=>wait('Opening window…',()=>rpc('newWindow'));
let draggingTab;
$('projects').onpointerdown=e=>{
 const button=e.target.closest('.tabName');
 if(!button||e.button||busy)return;
 const row=button.closest('.projectTab');
 draggingTab={id:[...workspaces.keys()][+row.dataset.idx],pointer:e.pointerId,button};
 button.setPointerCapture(e.pointerId);
};
const outside=e=>e.clientX<0||e.clientX>=innerWidth||e.clientY<0||e.clientY>=innerHeight;
function resetTabDrag(){draggingTab?.button.classList.remove('detaching');draggingTab=null}
$('projects').onpointermove=e=>{
 if(draggingTab?.pointer===e.pointerId)draggingTab.button.classList.toggle('detaching',outside(e));
};
$('projects').onpointercancel=resetTabDrag;
$('projects').onpointerup=e=>{
 if(draggingTab?.pointer!==e.pointerId)return;
 const id=draggingTab.id;
 resetTabDrag();
 if(outside(e))projectAction(id,true,true);
};
$('projects').onclick=e=>{
 if(e.target.closest('#project'))return;
 const row=e.target.closest('.projectTab');if(!row)return;
 projectAction([...workspaces.keys()][+row.dataset.idx],!!e.target.closest('.closeTab'));
};
$('projects').onwheel=e=>{e.preventDefault();$('projects').scrollLeft+=e.deltaY};
$('pop').onclick=()=>panelMessage(popped?'dock':'pop');
$('addTab').onclick=$('welcomeOpen').onclick=openPack;
function modelDetails(t){
 const refs=Object.entries(t.refs);
 if(!refs.length&&!t.mod)return '';
 const hint=pack.modSource?'Choose the original asset to change the next mod build, or a resource pack to make an override.':t.sourceType==='Shared'?'Editing this shared texture affects Minecraft and every model using it.':
   t.sourceType==='Mod-specific'?'Edits go to this pack. The mod file stays unchanged.':'Original texture unavailable. The source could not be verified.';
 const entries=refs.map(([ns,list])=>'<details><summary>'+esc(ns)+' · '+num(list.length)+' models</summary>'+
   '<div class="refList">'+list.map(([model,mixed])=>'<div>'+esc(model)+(mixed?' <strong>Mixed</strong>':'')+'</div>').join('')+'</div></details>').join('');
 return '<div class="sourceInfo"><strong>'+esc(t.sourceType)+'</strong> · '+esc(t.ns)+'<p>'+hint+'</p>'+entries+'</div>';
}
function load(p){
 if(!p)return;
 dismissMenu();$('toast').hidden=true;
 rememberView();
 const view=workspaces.get(p.id)?.view;
 document.body.classList.toggle('editingMod',!!p.modSource);
 workspaces.set(p.id,{modSource:!!p.modSource,archive:p.archive,name:p.name,res:p.resolution,folder:p.folder,view});
 document.body.classList.remove('noProject');$('welcome').hidden=true;
 document.body.classList.remove('expanded');modelCache.clear();pack=p;epoch++;lib=new Map(pack.items.map(t=>[t.k,classify(t)]));
 for(const k of Object.keys(p.references||{})){
  if(!lib.has(k))lib.set(k,classify({k,missingSource:true,modded:true,included:false}));
 }
 pack.modItems=[...lib.values()].filter(t=>t.users.length);
 pack.modNames=[...new Set(pack.modItems.flatMap(t=>t.users))].sort();
 modal.close();
 renderProjects();
 $('openLive').hidden=!p.live||!!p.archive;
 $('saveArchive').hidden=!p.archive;
 $('export').classList.toggle('primary',!p.live);
 $('openLive').title=p.folder;
 $('openLive').innerHTML=icon('folder')+(p.modSource?'Source folder':'Pack folder');
 $('export').hidden=$('moreTools').hidden=!!p.modSource;
 if(view){
  ({tab,group,mod,mode,tile,zoom,compare,rotX,rotY,cardSize,anchor}=view);
  $('sourceFilter').value=view.source||'';
  $('search').value=view.query;$('filter').value=view.status;$('sort').selectedIndex=view.sort;
  active=lib.get(view.active);selection=new Set(view.selected.map(k=>lib.get(k)).filter(Boolean));
  selectedTab(false);
  $('groups').scrollLeft=view.strip;$('viewport').scrollTop=view.scroll;draw(true);saveCategory();
  document.querySelector('aside').scrollTop=view.side;
  if($('method')&&view.prep){
   $('method').value=view.prep;$('res').value=view.res;$('scaling').value=view.scaling||'pixel';
   $('method').onchange();
  }
 }else{
  mode='2D';tile=3;rotX=-23;rotY=-35;restoreCategory(localStorage.getItem(browseKey())||(p.modSource?'All':'Blocks'));
  document.querySelector('aside').scrollTop=0;
 }
 if(!view&&p.warnings.length)dialog('Library notes','<p class="error">'+esc(p.warnings.join('\n'))+'</p>');
}
function clearFilters(sort=0){
 group='All';mod='';$('sourceFilter').value='';$('search').value='';$('filter').value='';$('sort').selectedIndex=sort;selectedTab();
}
function updateFooter(){
 const n=pack.items.filter(t=>t.included).length,c=pack.items.filter(t=>t.included&&t.done).length;
 $('footerMsg').textContent=num(pack.items.length)+' textures  ·  '+(pack.mods?pack.mods.split('\\').at(-2):'Vanilla')+'  ·  Java '+pack.version.id;
 $('progress').innerHTML=icon('layers')+num(n)+(pack.modSource?' in source':' in pack')+' &nbsp; · &nbsp; '+num(c)+' completed';
 if(pack.modSource)$('footerMsg').textContent=num(pack.items.length)+' textures · Mod source';
 $('saved').textContent=pack.modSource?'Mod Source':pack.archive?'ZIP working copy':pack.live?'Live folder':'Local project';
 $('saved').title=pack.archive||pack.folder;
}
function preferenceKey(){return 'packsmith.slots.'+pack.id+'|'+tab}
function setSlots(value){
 $('placeholders').value=value;
 localStorage.setItem(preferenceKey(),value);
}
function selectedTab(reset=true){
 const mods=tab==='Mods';
 $('placeholders').hidden=mods||pack.modSource;$('inclusion').hidden=!mods;
 if(mods){
  $('inclusion').value=localStorage.getItem(browseKey()+'|modInclusion')||'';
  if(['included','unused'].includes($('filter').value)){
   setInclusion($('filter').value);$('filter').value='';
  }
 }else $('placeholders').value=localStorage.getItem(preferenceKey())||'blank';
 for(const opt of $('filter').options)if(['included','unused'].includes(opt.value))opt.hidden=mods;
 $('tabs').innerHTML=Object.entries(tabs).map(([k,i])=>'<button class="'+(tab===k?'active':'')+'" data-tab="'+k+'">'+icon(i)+k+'</button>').join('');
 $('category').textContent=tab==='All'?'All textures':tab;
 $('tabs').querySelector('.active').scrollIntoView({inline:'nearest',block:'nearest'});
 updateFooter();filter(reset);
}
$('tabs').onclick=e=>{const b=e.target.closest('button');if(b&&b.dataset.tab!==tab){saveCategory();restoreCategory(b.dataset.tab)}};
for(const el of [$('tabs'),$('groups')])el.onwheel=e=>{if(el.scrollWidth>el.clientWidth){e.preventDefault();el.scrollLeft+=e.deltaY}};
const options=(a,current)=>a.map(x=>'<option '+(x===current?'selected':'')+'>'+esc(x)+'</option>').join('');
function setInclusion(value){
 $('inclusion').value=value;
 localStorage.setItem(browseKey()+'|modInclusion',value);
}
function stock(t){return tab==='Mods'&&!t.included&&t.library}
function showSlots(){
 if(tab==='Mods')return true;
 return ['unused','pruned'].includes($('filter').value)||$('placeholders').value!=='hide';
}
function matchesStatus(t,f){
 if(f==='unused')return !t.included;
 if(f==='unfinished')return t.included&&!t.done;
 return !f||t[f];
}
function compareTextures(a,b,sort){
 let order=0;
 if(sort===0)order=a.rank-b.rank;
 if(sort===3)order=b.rev-a.rev;
 if(sort===4||sort===5){
  order=Number(b.included)-Number(a.included)||(sort===4?1:-1)*(Number(b.done)-Number(a.done));
 }
 return order||(sort===2?-1:1)*a.name.localeCompare(b.name);
}
function filter(reset){
 if(!pack)return;
 const slots=showSlots();
 let subset=tab==='Mods'?pack.modItems:pack.items.filter(t=>tab==='All'||t.section===tab);
 $('modTools').hidden=tab!=='Mods';
 if(tab==='Mods'){
  const names=pack.modNames;
  if(!names.includes(mod))mod='';
  $('mod').innerHTML='<option value="">All mods ('+names.length+')</option>'+options(names,mod);
  if(mod)subset=subset.filter(t=>t.users.includes(mod));
  const inclusion=$('inclusion').value;
  if(inclusion)subset=subset.filter(t=>matchesStatus(t,inclusion));
  const source=$('sourceFilter').value;
  if(source)subset=subset.filter(t=>t.sourceType===source);
 }
 const sub=t=>tab==='All'?t.section:tab==='Mods'?modGroup(t.path.slice(0,-4)):t.group;
 const groups=tab==='Weapons & Tools'?['All','Weapons','Tools']:['All',...[...new Set(subset.map(sub))].sort((a,b)=>tab==='All'?Object.keys(tabs).indexOf(a)-Object.keys(tabs).indexOf(b):a.localeCompare(b))];
 if(!groups.includes(group))group='All';
 $('groups').innerHTML=(groups.length>2?groups.map(g=>'<button class="'+(g===group?'active':'')+'">'+esc(g)+'</button>').join(''):'');
 const chips=$('groups');
 if(reset)chips.querySelector('.active')?.scrollIntoView({inline:'nearest',block:'nearest'});

 let q=$('search').value.toLowerCase().replace(/[_/]/g,' ').trim().split(/ +/);
 const f=$('filter').value,sort=$('sort').selectedIndex;
 items=subset.filter(t=>(t.included||slots)&&(group==='All'||sub(t)===group)&&q.every(s=>t.search.includes(s))&&matchesStatus(t,f));
 items.sort((a,b)=>compareTextures(a,b,sort));
 $('count').textContent=num(items.length);
 if(reset||!items.includes(active)){selection.clear();active=items[0];anchor=0;if(active)selection.add(active);$('viewport').scrollTop=0;zoom=1;compare=false}
 const visible=new Set(items);selection=new Set([...selection].filter(t=>visible.has(t)));
 anchor=Math.max(0,items.indexOf(active));
 draw(true);preview();
 if(reset)saveCategory();
}
$('inclusion').onchange=e=>{setInclusion(e.target.value);filter(true)};
$('mod').onchange=e=>{mod=e.target.value;group='All';filter(true)};
$('sourceFilter').onchange=()=>{group='All';filter(true)};
$('groups').onclick=e=>{if(e.target.tagName==='BUTTON'){group=e.target.textContent;filter(true)}};
$('search').oninput=$('sort').onchange=()=>filter(true);
$('filter').onchange=()=>{
 if(tab!=='Mods'&&['unused','pruned'].includes($('filter').value)&&$('placeholders').value==='hide')setSlots('blank');
 filter(true);
};
$('placeholders').onchange=()=>{
 setSlots($('placeholders').value);
 if(['unused','pruned'].includes($('filter').value))$('filter').value='';
 filter(true);
};
$('size').onclick=()=>{cardSize=cardSize===146?178:cardSize===178?110:146;draw(true);saveCategory()};
const url=(t,kind='img')=>'/'+(stock(t)?'reference':kind)+'?'+encodeURIComponent(t.k)+'&'+epoch+'-'+t.rev+'&'+encodeURIComponent(pack.id);
let cols=5,rowHeight=160,drawKey='';
function sourceAction(t){return t.canVanilla?'loadVanilla':'loadMod'}
function placeholder(t){
 if(!t.canVanilla&&!t.canMod)return '<div class="slot">'+icon('image')+'</div>';
 const label='Texture options · '+t.name;
 return '<div class="slot"><button class="loadSlot" aria-label="'+esc(label)+'" title="'+esc(label)+'">'+icon('plus')+'<span>Options</span></button></div>';
}
function draw(force=false){
 const box=$('viewport'),grid=$('grid'),w=grid.clientWidth,gap=13;
 cols=Math.max(1,Math.floor((w+gap)/(cardSize+gap)));const width=(w+gap)/cols-gap;
 const art=Math.min(cardSize-48,Math.floor(width*.62));rowHeight=art+(tab==='Mods'?93:81);
 const start=Math.max(0,Math.floor(box.scrollTop/rowHeight)-1)*cols,end=Math.min(items.length,start+(Math.ceil(box.clientHeight/rowHeight)+3)*cols);
 const signature=[w,start,end,rowHeight].join(',');
 if(force!==true&&drawKey===signature)return;drawKey=signature;
 grid.style.height=Math.ceil(items.length/cols)*rowHeight+'px';grid.style.setProperty('--art',art+'px');
 let html='';const slots=showSlots();
 for(let i=start;i<end;i++){
  const t=items[i],slot=slots&&!t.included&&!stock(t);
  const reference=slot&&$('placeholders').value==='reference'&&(t.canVanilla||t.canMod);
  const state=pack.modSource?(t.done?'Done':t.modified?'Edited':'Source'):tab==='Mods'?(t.included?(t.done?'Completed':'In Pack'):''):reference?(t.canMod?'Mod reference':'Vanilla reference'):slot?(t.excluded||t.pruned?'Saved':'Missing'):t.done?'Done':t.modified?'Edited':t.included?'In pack':'';
  html+='<div draggable="'+!!(!t.missingSource&&(t.included||stock(t)||reference))+'" data-index="'+i+'" title="'+esc(t.k)+'" class="card '+(tab==='Mods'?'modCard ':'')+(slot?'placeholder ':'')+(selection.has(t)?'sel':'')+'" style="width:'+width+'px;height:'+(rowHeight-gap)+'px;left:'+i%cols*(width+gap)+'px;top:'+Math.floor(i/cols)*rowHeight+'px">'+
  (slot&&!reference?placeholder(t):'<img draggable="false" src="'+esc(url(t,reference?'reference':'thumb'))+'">')+'<div class="cut">'+esc(t.name)+'</div>'+
  (tab==='Mods'?'<span class="origin '+t.sourceType+'">'+t.sourceType+'</span>':'')+
  (t.missingSource?'':'<button class="star '+(t.fav?'on':'')+'" title="Toggle favorite">'+icon('star')+'</button>')+
  (state?'<span class="status '+(reference?'reference':slot?'missing':t.done?'finished':tab==='Mods'?'included':t.modified?'changed':'')+'">'+state+'</span>':'')+'</div>';
 }
 const noMods=tab==='Mods'&&!pack.mods&&!pack.modItems.length;
 const hint=noMods?'Choose a mods folder when creating a pack.':tab==='Mods'?'Change the filters to see more textures.':'Change the filter or show placeholders to add textures.';
 grid.innerHTML=items.length?html:'<div class="empty"><h2>'+(noMods?'No mods folder selected':'No matching textures')+'</h2><p>'+hint+'</p>'+
  (noMods?'':btn('browseAll',tab==='Mods'?'Show all textures':'Show all slots'))+'</div>';
 if($('browseAll'))$('browseAll').onclick=()=>{if(tab==='Mods')setInclusion('');else setSlots('blank');clearFilters()};
}
$('groups').onscroll=saveCategory;
$('viewport').onscroll=()=>{draw();saveCategory()};new ResizeObserver(()=>draw()).observe($('viewport'));
// Explorer files stay on the single-tile path. Packsmith drags carry only
// a random ID, even when WebView2 strips custom formats across processes.
$('grid').ondragstart=e=>{
 const card=e.target.closest('.card[draggable=true]');
 if(!card||busy||modal.open){e.preventDefault();return}
 const i=+card.dataset.index;
 if(!selection.has(items[i]))choose(i,false,false);
 const keys=[...selection].filter(t=>!t.missingSource&&(t.included||stock(t)||($('placeholders').value==='reference'&&t.library))).map(t=>t.k);
 if(!keys.length){e.preventDefault();return}
 const token=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('');
 e.dataTransfer.effectAllowed='copy';
 e.dataTransfer.setData('text/plain','packsmith-textures:'+token);
 rpc('beginDrag',{keys,token});
};
function copyTarget(e){
 if(viewer||!pack||busy||modal.open)return null;
 return e.target.closest?.('.projectTab')||(e.target.closest?.('.card')?dropCard(e):e.target.closest?.('#viewport'));
}
async function copyTextures(token,to,key){
 const dest=workspaces.get(to);
 if(!dest)return;
 const files=await wait('Checking textures…',async()=>{
  for(let n=0;n<100;n++){
   const data=await rpc('planDrop',{token,to,key});
   if(data)return data;
   await new Promise(resolve=>setTimeout(resolve,100));
  }
  throw Error('The selection is unavailable. Try dragging it again.');
 });
 if(!files)return;
 const conflicts=files.filter(f=>f.conflict).length;
 const resize=files.some(f=>f.width!==f.target);
 const save=mode=>{
  modal.oncancel=null;modal.close();
  wait('Copying textures…',async()=>{
   const changed=await rpc('copyDrop',{token,mode,overwrite:conflicts>0});
   if(changed)load(changed);
   toast('Copied '+files.length+(files.length===1?' texture':' textures')+' to '+dest.name+(dest.archive?'. Choose Save ZIP when ready.':'.'));
  });
 };
 if(!conflicts&&!resize)return save('keep');
 const action=conflicts?'Replace':'Copy';
 dialog(action+' '+files.length+(files.length===1?' texture':' textures')+' in '+dest.name+'?',
  '<p>'+(dest.modSource?'Original Mod Asset':'Resource Pack PNG')+(conflicts?' · '+conflicts+' existing file(s) will be replaced.':'')+'</p>'+
  '<div class="dropList">'+files.map(f=>'<div class="path">'+esc(f.from.split('/').pop())+' → '+esc(f.path)+(f.conflict?' · Replace':'')+(f.width!==f.target?' · '+f.width+' → '+f.target+' px wide':'')+'</div>').join('')+'</div>'+
  (resize?btn('dropKeep',action+' · Keep Original Resolution','full','image')+
   btn('dropResize',action+' · Resize to Match '+(dest.modSource?'Source':dest.res+'× Pack'),'full','grid'):btn('dropKeep',action,'primary full','check'))+
   '<div class="row actions">'+btn('dropCancel','Cancel')+'</div>');
 const cancel=()=>{modal.oncancel=null;modal.close();rpc('cancelDrop')};
 $('close').onclick=$('dropCancel').onclick=cancel;
 modal.oncancel=e=>{e.preventDefault();cancel()};
 $('dropKeep').onclick=()=>save('keep');
 if(resize)$('dropResize').onclick=()=>save('resize');
}
function handleTextureDrop(e,token){
 const target=copyTarget(e);if(!target)return;
 const id=target.matches('.projectTab')?[...workspaces.keys()][+target.dataset.idx]:pack.id;
 const key=target.matches('.card')?items[+target.dataset.index].k:'';
 const copy=to=>copyTextures(token,to,key);
 if(workspaces.get(id).modSource)chooseDestination(id,key||'assets/',copy);
 else copy(id);
}
let dropTarget=null;
function highlightDrop(card){
 if(dropTarget===card)return;
 dropTarget?.classList.remove('dropTarget');
 dropTarget=card;
 card?.classList.add('dropTarget');
}
function dropCard(e){
 if(viewer||busy||modal.open||!pack)return null;
 const card=e.target.closest?.('#grid .card');
 const t=card&&items[+card.dataset.index];
 return t&&!t.missingSource?card:null;
}
document.addEventListener('dragover',e=>{
 e.preventDefault();
 const types=Array.from(e.dataTransfer.types);
 const card=types.includes('Files')?dropCard(e):types.includes('text/plain')?copyTarget(e):null;
 highlightDrop(card);e.dataTransfer.dropEffect=card?'copy':'none';
});
document.addEventListener('dragleave',e=>{
 if(!e.relatedTarget||!dropTarget?.contains(e.relatedTarget))highlightDrop(null);
});
document.addEventListener('dragend',()=>highlightDrop(null));
document.addEventListener('drop',e=>{
 e.preventDefault();
 highlightDrop(null);
 const token=/^packsmith-textures:([a-f0-9]{32})$/.exec(e.dataTransfer.getData('text/plain'));
 if(token)return handleTextureDrop(e,token[1]);
 const card=dropCard(e);
 if(!card)return;
 const files=e.dataTransfer.files;
 if(files.length!==1)return failure(Error('Drop one PNG on a texture at a time.'));
 const index=+card.dataset.index;
 choose(index,false,false);
 replacePng(items[index],files[0]);
});
function destinationPath(p,key){
 return p.folder+'\\'+key.replaceAll('/','\\');
}
function destinations(origin){
 return [origin,...[...workspaces.keys()].filter(id=>!workspaces.get(id).modSource)];
}
function chooseDestination(origin,key,run){
 const ids=destinations(origin);
 dialog('Choose editing destination',ids.map((id,i)=>{
  const p=workspaces.get(id);
  return btn('dest'+i,(i?'Resource Pack PNG':'Original Mod Asset')+' · '+esc(p.name),'full','folder')+
   '<div class="path">'+esc(destinationPath(p,key))+'</div>';
 }).join('')+(ids.length===1?'<p>Open a resource pack in this window to edit an override.</p>':'')+
 '<div class="row actions">'+btn('cancelDest','Cancel')+'</div>');
 $('cancelDest').onclick=()=>modal.close();
 ids.forEach((id,i)=>$('dest'+i).onclick=()=>{modal.close();run(id)});
}
function editTexture(t){
 if(!pack.modSource)return rpc('openEditor',{key:t.k});
 chooseDestination(pack.id,t.k,to=>wait('Opening PNG…',async()=>{
  await rpc('modEditor',{key:t.k,to});
  const dest=workspaces.get(to);
  toast('Editing in '+dest.name+(dest.archive?'. Choose Save ZIP when ready.':''));
 }));
}
async function packPngMenu(card,t,point){
 const targets=await rpc('transferTargets',{key:t.k});
 if(lib.get(t.k)!==t)return;
 popup(card,targets.map((p,i)=>['packPng'+i,(p.check.conflict?'Replace Pack PNG':'Add to Resource Pack')+' · '+p.name,'folder',()=>pickPng(t,p.id),p.check.unavailable]),point);
 targets.forEach((p,i)=>{
  const button=$('packPng'+i);
  if(button)button.title=destinationPath(workspaces.get(p.id),t.k);
 });
}
function pickPng(t,to){
 if(pack?.modSource&&!to)return chooseDestination(pack.id,t.k,id=>pickPng(t,id));
 if(!pack||busy||t.missingSource)return;
 const picker=document.createElement('input');
 picker.type='file';picker.accept='.png,image/png';
 picker.onchange=()=>{if(picker.files[0])replacePng(t,picker.files[0],to)};
 picker.click();
}
async function replacePng(t,file,to){
 if(!pack||busy||modal.open||lib.get(t.k)!==t||t.missingSource)return;
 if(!/\.png$/i.test(file.name)||file.size>64*1024*1024)return failure(Error('Choose one PNG file up to 64 MB.'));
 if(pack.modSource&&!to)return chooseDestination(pack.id,t.k,id=>replacePng(t,file,id));
 const key=t.k,id=pack.id,dest=workspaces.get(to||id);
 if(!dest)return;
 const result=await wait('Checking PNG…',async()=>{
  const r=await fetch('/replacement?'+encodeURIComponent(id)+'&'+encodeURIComponent(key)+'&'+encodeURIComponent(to||id),
   {method:'POST',headers:{'Content-Type':'image/png'},body:await file.arrayBuffer()});
  if(!r.ok)throw Error(await r.text());
  return r.json();
 });
 if(!result)return;
 const write=mode=>{
  modal.oncancel=null;modal.close();
  return wait('Saving PNG…',async()=>{
   const item=await rpc('writePng',{key,mode,scaling:$('pngScaling')?.value,overwrite:result.overwrite,project:id});
   if(to&&to!==id)return toast('Saved to '+dest.name+(dest.archive?'. Choose Save ZIP when ready.':''));
   Object.assign(t,item);epoch++;updateFooter();filter(false);
   toast(t.name+' saved'+(pack.archive?' to the working copy. Choose Save ZIP when ready.':'.'));
  });
 };
 const cancel=()=>{modal.oncancel=null;modal.close();rpc('cancelPng')};
 const actions=()=>{
  $('cancelPng').onclick=$('close').onclick=cancel;
  modal.oncancel=e=>{e.preventDefault();cancel()};
 };
 const dims=a=>a.join(' × ')+' px';
 const chooseSize=()=>{
  if(!result.mismatch)return write('keep');
  dialog('Choose PNG resolution','<p>'+esc(file.name)+' → '+esc(t.name)+'</p>'+
   '<div class="data">Original PNG<strong>'+dims(result.original)+'</strong></div>'+
   '<div class="data">Match '+(dest.modSource?'source':dest.res+'× pack')+'<strong>'+dims(result.target)+'</strong></div>'+
   (result.canResize?'':'<p>Target exceeds the resize limit. You can keep the original resolution.</p>')+
   (pack.modSource?'<label>Scaling method for resize<select id="pngScaling"><option value="pixel">Pixel perfect</option><option value="smooth">Smooth</option></select></label>':'')+
   btn('keepSize','Keep Original Resolution','full','image')+
   btn('resizePng',dest.modSource?'Resize to Match Source':'Resize to Match Pack','full','grid')+
   '<div class="row actions">'+btn('cancelPng','Cancel')+'</div>');
  actions();$('keepSize').onclick=()=>write('keep');$('resizePng').disabled=!result.canResize;
  $('resizePng').onclick=()=>write('resize');
 };
 if(!result.overwrite)return chooseSize();
 dialog('Replace '+t.name+'?','<p>Replace the '+(result.done?'completed ':'')+'texture in '+esc(dest.name)+' with '+esc(file.name)+'? The replacement will be marked unfinished.</p>'+
  '<div class="path">'+esc(destinationPath(dest,key))+'</div><div class="row actions">'+btn('cancelPng','Cancel')+btn('acceptPng','Replace','primary')+'</div>');
 actions();$('acceptPng').onclick=chooseSize;
}
function choose(i,ctrl,shift){
 const t=items[i];if(!t)return;
 if(shift)selection=new Set(items.slice(Math.min(anchor,i),Math.max(anchor,i)+1));
 else if(ctrl){if(selection.has(t)&&selection.size>1)selection.delete(t);else selection.add(t);anchor=i}
 else{selection=new Set([t]);anchor=i}
 active=selection.has(t)?t:[...selection][0];zoom=1;compare=false;
 $('info').parentElement.scrollTop=0;document.querySelectorAll('.card').forEach(c=>c.classList.toggle('sel',selection.has(items[+c.dataset.index])));
 preview();
}
// The same non-modal menu serves tiles and toolbar buttons. Keep it outside
// the scrolling grid so edge tiles can open their menus in either direction.
const menu=$('menu');
let menuAnchor;
function dismissMenu(restoreFocus=false){
 menu.hidden=true;menu.replaceChildren();
 if(restoreFocus&&menuAnchor?.isConnected)menuAnchor.focus({preventScroll:true});
 menuAnchor=null;
}
function popup(anchor,entries,point){
 if(busy||modal.open)return;
 dismissMenu();
 menuAnchor=anchor;
 const rect=anchor.getBoundingClientRect();
 const x=point?.x??rect.left,y=point?.y??rect.bottom+4;
 for(const entry of entries){
  if(!entry){menu.append(document.createElement('hr'));continue}
  const [id,label,symbol,action,disabled=false]=entry;
  const b=document.createElement('button');
  b.type='button';b.id=id;b.setAttribute('role','menuitem');
  b.innerHTML=icon(symbol)+esc(label);
  b.disabled=disabled;
  b.onclick=()=>{dismissMenu();action({x,y})};
  menu.append(b);
 }
 menu.hidden=false;
 menu.style.left=Math.max(6,Math.min(x,innerWidth-menu.offsetWidth-6))+'px';
 menu.style.top=Math.max(6,Math.min(y,innerHeight-menu.offsetHeight-6))+'px';
 menu.querySelector('button:enabled')?.focus({preventScroll:true});
}
document.addEventListener('pointerdown',e=>{if(!menu.hidden&&!menu.contains(e.target))dismissMenu()},true);
$('viewport').addEventListener('wheel',()=>dismissMenu(),{passive:true});
document.addEventListener('focusin',e=>{if(!menu.hidden&&!menu.contains(e.target))dismissMenu()});
window.addEventListener('blur',()=>dismissMenu());
window.addEventListener('resize',()=>dismissMenu());
menu.oncontextmenu=e=>e.preventDefault();
function textureMenu(card,t,point,fromPlus=false){
 if(!t||t.missingSource)return;
 const act=op=>()=>change(op,[t]);
 const copy=['copyTexture','Use in…','layers',()=>useIn(t)];
 const pick=['pickPng',t.included||stock(t)?'Replace with PNG…':'Choose PNG…','import',()=>pickPng(t)];
 if(!t.included){
  const options=[];
  if(t.canVanilla||t.canMod)options.push(['addStock',stock(t)?'Add to pack':t.canMod?'Load mod texture':'Load vanilla texture','plus',act(sourceAction(t))]);
  if(!fromPlus&&stock(t))options.push(['startBlank','Start with blank canvas','image',act('blankCanvas')]);
  options.push(pick);
  if(!fromPlus&&t.canReinclude)options.push(['reinclude','Reinclude saved PNG','update',act('reinclude')]);
  if(!fromPlus&&(t.library||t.excluded||t.pruned||t.rev))options.push(null,copy);
  return popup(card,options,point);
 }
 popup(card,[
  ['editTexture','Open in editor','edit',()=>editTexture(t),!t.rev],
  ['showTexture','Show in folder','folder',()=>rpc('folder',{key:t.k}),!t.rev],
  null,...(pack.modSource?[
   ['replaceAsset','Replace Original Asset…','import',()=>pickPng(t,pack.id)],
   ['replacePack','Add to Resource Pack / Replace Pack PNG ›','folder',p=>packPngMenu(card,t,p),destinations(pack.id).length===1]
  ]:[pick]),
  ['originalTexture',pack.modSource?'Restore Original':'Replace with original','update',p=>popup(card,[
    ['confirmOriginal','Confirm replacement','check',act('replaceOriginal')],
    ['cancelOriginal','Cancel','x',()=>{}]
  ],p),!t.library],
  copy,...(pack.modSource?[]:[null,['removeTexture','Remove','minus',act('remove')]])
 ],point);
}
$('grid').onclick=e=>{
 const card=e.target.closest('.card');if(!card||busy||modal.open)return;const i=+card.dataset.index;
 if(e.target.closest('.star'))return change('favorite',[items[i]]);
 choose(i,e.ctrlKey,e.shiftKey);
 if(!e.ctrlKey&&!e.shiftKey&&e.target.closest('.loadSlot'))textureMenu(card,items[i],e.detail?{x:e.clientX,y:e.clientY}:null,true);
};
$('grid').oncontextmenu=e=>{
 const card=e.target.closest('.card');if(!card||busy||modal.open)return;
 e.preventDefault();const i=+card.dataset.index;
 choose(i,false,false);
 textureMenu(card,items[i],{x:e.clientX,y:e.clientY});
};
document.onkeydown=e=>{
 if(viewer)return;
 if(e.key==='Escape')resetTabDrag();
 if(!modal.open&&e.ctrlKey&&e.key.toLowerCase()==='n'){e.preventDefault();$('newWindow').click();return}
 if(!menu.hidden){
  if(e.key==='Escape'||e.key==='Tab'){e.preventDefault();dismissMenu(true)}
  if(['ArrowDown','ArrowUp'].includes(e.key)){
   e.preventDefault();const choices=[...menu.querySelectorAll('button:enabled')];
   choices[(choices.indexOf(document.activeElement)+(e.key==='ArrowDown'?1:-1)+choices.length)%choices.length]?.focus();
  }
  return;
 }
 if(modal.open||busy||!pack)return;
 if(e.ctrlKey&&e.key==='Tab'){
  e.preventDefault();const ids=[...workspaces.keys()];
  projectAction(ids[(ids.indexOf(pack.id)+(e.shiftKey?-1:1)+ids.length)%ids.length]);return;
 }
 if(e.ctrlKey&&e.key.toLowerCase()==='w'){e.preventDefault();projectAction(pack.id,true);return}
 if(e.key==='Escape'){if(document.body.classList.contains('expanded'))expand();else if($('search').value){$('search').value='';filter(true)}return}
 if(['INPUT','SELECT','TEXTAREA'].includes(e.target.tagName))return;
 if(e.key==='/'){e.preventDefault();$('search').focus()}
 if(e.ctrlKey&&e.key==='a'&&items.length){e.preventDefault();selection=new Set(items);draw(true);preview()}
 const d={ArrowLeft:-1,ArrowRight:1,ArrowUp:-cols,ArrowDown:cols}[e.key];
 if(d){e.preventDefault();const i=items.indexOf(active)+d;if(!items[i])return;choose(i,false,e.shiftKey);let y=Math.floor(i/cols)*rowHeight,box=$('viewport');if(y<box.scrollTop)box.scrollTop=y;else if(y+rowHeight>box.scrollTop+box.clientHeight)box.scrollTop=y+rowHeight-box.clientHeight}
};
const resolutions=[16,32,64,128,256,512];
const resolution=r=>resolutions.map(n=>'<option value="'+n+'" '+(n===r?'selected':'')+'>'+n+'×</option>').join('');
const btn=(id,text,cls='',sym='')=>'<button type="button" class="'+cls+'" id="'+id+'">'+(sym?icon(sym):'')+text+'</button>';
let frameTimer,dimensions,method='pixel',target=16;
function expand(){document.body.classList.toggle('expanded');preview()}
$('expand').onclick=expand;
 $('fullscreen').onclick=async()=>{
  if(document.fullscreenElement)return document.exitFullscreen();
  try{await document.querySelector('aside').requestFullscreen()}catch{expand()}
 };
 document.addEventListener('fullscreenchange',()=>{
  panelMessage('fullscreen',{enabled:!!document.fullscreenElement});
  if(mode!=='Game')preview();
 });
$('modes').onclick=e=>{const b=e.target.closest('button');if(b&&active){mode=b.dataset.mode;zoom=1;preview()}};
function preview(){
 sendSelection();
 gameResize?.disconnect();$('stage').querySelector('.gameWorld')?.remove();
 $('gameMode').hidden=!layoutFor(active);
 if(mode==='Game'&&$('gameMode').hidden)mode='2D';
 const id=++previewId,t=active;clearInterval(frameTimer);
 $('art').replaceChildren();$('info').replaceChildren();$('previewTools').replaceChildren();
 $('stage').className=mode==='3D'?'model':'';$('art').style.transform='';
 for(const b of $('modes').children)b.classList.toggle('active',b.dataset.mode===mode);
 if(!t){$('art').textContent='Select a texture';return}
 const multi=selection.size>1;
 if(t.missingSource&&!multi){
  $('art').textContent='Source unavailable';
  $('info').innerHTML='<h2>'+esc(t.name)+'</h2><div class="path">'+esc(t.k)+'</div>'+modelDetails(t);
  return;
 }
 if(viewer){
  const src=new Image();src.draggable=false;
  src.onload=()=>{if(id!==previewId)return;if(mode==='Game')inGame(t,src,id);else render(t,src,id)};
  src.onerror=()=>{if(id===previewId)$('art').textContent='PNG unavailable'};
  src.src=url(t,!t.included&&t.library?'reference':compare&&mode!=='Game'?'original':'img');
  return;
 }
 const pending=[...selection].filter(x=>x.included&&!x.done);
 const prepare=[...selection].filter(x=>!x.included||!x.rev);
 const saved=t.canReinclude;
 const fromSource=!t.included&&(t.canVanilla||t.canMod);
 const needsSettings=multi?prepare.some(x=>!x.rev&&!x.canReinclude):fromSource||(!t.rev&&!saved);
 const originalLabel=multi?'Original textures':t.canMod?'Mod texture':t.canVanilla?'Vanilla texture':'Original texture';
 target=pack.resolution;method='pixel';
 $('info').innerHTML='<div class="textureTitle"><h2>'+esc(multi?num(selection.size)+' textures selected':t.name)+'</h2>'+
 (!multi&&layoutFor(t)?btn('template','Template','','layers'):'')+
 (!multi?btn('useIn','Use in…','','layers'):'')+'</div><div class="path">'+esc(multi?'Ctrl + click to adjust your selection':'')+'</div>'+
 (!multi?'<div class="destinationPath"><strong>'+(pack.modSource?'Mod Source':'Resource Pack')+' · '+esc(pack.name)+'</strong><div>'+esc(destinationPath(workspaces.get(pack.id),t.k))+'</div></div>'+modelDetails(t):'')+
 (!multi&&!t.included?'<div class="slotNote">'+(stock(t)?'Original artwork · not in pack':saved?'Saved copy · outside this pack':'Reference only · missing from this pack')+'</div>':'')+
 '<div class="data"><span>'+(multi?'Active texture':'Dimensions')+'</span><strong id="dims">'+(multi?esc(t.name):'…')+'</strong></div>'+
 (needsSettings?'<label class="data">Preparation<select id="method"><option value="source">'+originalLabel+'</option><option value="blank">Blank canvas</option></select></label>'+
 '<label class="data">Resolution<select id="res">'+resolution(target)+'</select></label>'+
 '<label class="data" id="scaleRow">Scaling method<select id="scaling"><option value="pixel">Pixel perfect</option><option value="smooth">Smooth</option></select></label>'+
 '<div id="output" class="sub"></div>':'')+
 (multi?(pending.length?btn('markDone','Mark '+num(pending.length)+' done','primary full','check'):'')+
  (prepare.length?btn('prepare',(needsSettings?'Prepare ':'Reinclude ')+num(prepare.length)+' PNGs',pending.length?'full':'primary full','plus'):''):
  (t.included&&t.rev?btn('openEditor','Open in Editor','primary full','edit')+btn('folder','Show PNG in Folder','full','folder'):
   needsSettings?btn('prepareOpen','Prepare &amp; Open in Editor','primary full','edit')+btn('prepare','Prepare PNG','full','plus'):'')+
  '<div class="data editorChoice"><span>Default editor</span>'+btn('editorChoice','<span class="cut">'+esc(cat.editor.label)+'</span>'+icon('down'),'bare')+'</div>')+
 '<div class="row">'+(multi?btn('folder','Project folder','','folder'):btn('replace','Replace with PNG…','','import'))+
 (t.included&&!multi?btn('done',t.done?'Reopen':'Mark done','','check'):btn('favorite',t.fav?'Unfavorite':'Favorite','','star'))+'</div>'+
 '<div class="row small">'+(t.rev&&!multi?btn('resize','Resize','bare')+(pack.modSource?btn('restoreSource','Restore Original','bare'):btn('restore','Restore','bare'))+btn('undo','Undo','bare'):'')+
 (!pack.modSource&&[...selection].some(x=>x.included)?btn('remove','Remove','bare'):'')+
 '</div>'+
 (!multi&&t.beforeSource?btn('restoreSaved','Restore saved PNG','full','image'):'')+
 '<p>'+(multi?'Mark done applies only to unfinished textures already in the pack.':saved?'Right-click the tile to bring back your saved PNG.':pack.modSource?'Editing original source files changes the next mod build.':t.rev?(pack.archive?'Save your PNG here, then use Save ZIP to update the archive.':pack.live?'This file is in your game pack. Save edits over this PNG and reload resources in Minecraft.':'Export your edits over this working PNG. The preview refreshes automatically.'):'Choose the original artwork or a transparent blank canvas. Preparing a PNG adds it to this pack.')+'</p>';
 dimensions=null;
 if($('method')){
  const configure=()=>{
   const blank=$('method').value==='blank';
   $('scaleRow').hidden=blank;
   method=blank?'blank':$('scaling').value;
   target=+$('res').value;output();
  };
  $('method').onchange=$('scaling').onchange=$('res').onchange=configure;
  configure();
 }
 function output(){
  if(!dimensions||!$('output')||multi)return;
  const [w,h]=dimensions;const out=(t.base||w)*target/16;
  $('output').textContent='Output  '+out+' × '+Math.ceil(h*out/w)+' px';
 }
 const img=new Image();img.draggable=false;
 img.onload=()=>{
  if(id!==previewId)return;
  const factor=compare||fromSource?1:t.scale||1;
  dimensions=[img.naturalWidth*factor,img.naturalHeight*factor];
  if(!multi)$('dims').textContent=dimensions.join(' × ')+' px';output();
  if(popped)return;
  if(mode==='Game')inGame(t,img,id);
  else render(t,img,id);
 };
 img.onerror=()=>{if(id===previewId)$('art').textContent='PNG unavailable'};
 img.src=url(t,fromSource?'reference':compare&&mode!=='Game'?'original':'img');
}
function transform(){
 const el=$('art');el.style.transform='translate('+panX+'px,'+panY+'px) scale('+zoom+')';
 const o=el.querySelector('.object');
 if(o)o.style.transform='rotateX('+rotX+'deg) rotateY('+rotY+'deg)';
 if($('zoom'))$('zoom').textContent=Math.round(zoom*100)+'%';
}
let panX=0,panY=0,drag;
$('stage').onpointerdown=e=>{drag=[e.clientX,e.clientY];$('stage').setPointerCapture(e.pointerId)};
$('stage').onpointermove=e=>{if(!drag)return;const dx=e.clientX-drag[0],dy=e.clientY-drag[1];drag=[e.clientX,e.clientY];
 if(mode==='3D'){rotX-=dy*.6;rotY+=dx*.6}else{panX+=dx;panY+=dy}transform()};
$('stage').onlostpointercapture=()=>drag=null;
function zoomBy(n){zoom=Math.min(10,Math.max(.25,zoom*n));transform()}
$('stage').onwheel=e=>{e.preventDefault();zoomBy(e.deltaY>0?.8:1.25)};
function render(t,img,id){
 let art=$('art'),tools=$('previewTools');panX=panY=0;
 tools.innerHTML=(mode==='Tile'?[2,3,5,8].map(n=>btn('tile'+n,n+'×'+n,'bare '+(tile===n?'active':''))).join(''):
 btn('less','−','bare')+btn('zoom','100%','bare')+btn('plusZoom','+','bare'))+
 (t.rev?'<div class="space"></div>'+btn('original',compare?'Working':'Original','bare'):'');
 if($('original'))$('original').onclick=()=>{compare=!compare;preview()};
 if(mode==='Tile'){
  for(const n of [2,3,5,8])$('tile'+n).onclick=()=>{tile=n;zoom=1;preview()};
 }else{
  $('less').onclick=()=>zoomBy(.8);$('plusZoom').onclick=()=>zoomBy(1.25);
  $('zoom').onclick=()=>{zoom=1;panX=panY=0;rotX=-23;rotY=-35;transform()};
 }
 if(mode==='2D'&&t.path.startsWith('gui/sprites/hud/')){
  tools.insertAdjacentHTML('afterbegin',btn('hud','HUD layout','bare'));
  $('hud').onclick=()=>{clearInterval(frameTimer);if($('hud').classList.toggle('active'))hudPreview(t);else preview()};
 }
 const animated=(stock(t)?t.stockAnimated:t.animated)&&img.naturalHeight>img.naturalWidth&&img.naturalHeight%img.naturalWidth===0;
 let display=img;
 if(animated){
  const c=document.createElement('canvas');c.width=c.height=img.naturalWidth;
  let n=0;const step=()=>{const ctx=c.getContext('2d');ctx.clearRect(0,0,c.width,c.height);ctx.drawImage(img,0,(n++%(img.naturalHeight/c.width))*c.width,c.width,c.width,0,0,c.width,c.width)};
  step();display=new Image();display.src=c.toDataURL();
  if(mode==='2D')frameTimer=setInterval(()=>{step();display.src=c.toDataURL()},120);
 }
 if(mode==='3D')model(t,display,id);
 else if(mode==='Tile'){
  const tiles=document.createElement('div');tiles.className='tiles';
  const aspect=animated?1:img.naturalWidth/img.naturalHeight;
  const s=Math.max(1,Math.floor(.95*Math.min(art.clientWidth,art.clientHeight*aspect)/tile));
  tiles.style.gridTemplateColumns='repeat('+tile+','+s+'px)';tiles.style.gridAutoRows=Math.max(1,Math.round(s/aspect))+'px';
  for(let i=0;i<tile*tile;i++)tiles.append(display.cloneNode());art.append(tiles);
  tools.insertAdjacentHTML('beforeend',btn('floor','Floor','bare'));
  $('floor').onclick=()=>{
   const on=$('floor').classList.toggle('active');
   tiles.style.transform=on?'perspective(600px) rotateX(56deg) rotateZ(-18deg) scale(1.16)':'';
  };
 }else art.append(display);
 transform();
}
const modelCache=new Map();
// Face coordinates in the standard Java entity UV layout, normalized to a 16-unit sprite.
function mobParts(t){
 const skeleton=/^entity\/skeleton\/(skeleton|wither_skeleton|stray|bogged)\.png$/.test(t.path);
 const player=/^entity\/player\/wide\//.test(t.path);
 const zombie=/^entity\/zombie\/(zombie|husk|drowned)\.png$/.test(t.path);
 if(!(player||zombie||skeleton))return;
 const parts=[],rows=skeleton?32:64,scale=.5;
 function box(x,y,z,w,h,d,u,v){
  const uv=(a,b,c,e)=>({uv:[a/4,b*16/rows,(a+c)/4,(b+e)*16/rows]});
  const faces={west:uv(u,v+d,d,h),south:uv(u+d,v+d,w,h),east:uv(u+d+w,v+d,d,h),north:uv(u+2*d+w,v+d,w,h),up:uv(u+d,v,w,d),down:uv(u+d+w,v,w,d)};
  parts.push({from:[8+(x-w/2)*scale,y*scale,8+(z-d/2)*scale],to:[8+(x+w/2)*scale,(y+h)*scale,8+(z+d/2)*scale],faces});
 }
 box(0,24,0,8,8,8,0,0);box(0,12,0,8,12,4,16,16);
 const limb=skeleton?2:4;
 box(-4-limb/2,12,0,limb,12,limb,40,16);box(4+limb/2,12,0,limb,12,limb,player?32:40,player?48:16);
 box(-2,0,0,limb,12,limb,0,16);box(2,0,0,limb,12,limb,player?16:0,player?48:16);
 return parts;
}
function hudPreview(t){
 const canvas=document.createElement('canvas');canvas.width=182;canvas.height=60;
 const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;
 const add=(k,x,y,w,h)=>{
  const tex=lib.get('assets/minecraft/textures/gui/sprites/hud/'+k+'.png');if(!tex)return;
  const i=new Image();i.onload=()=>ctx.drawImage(i,x,y,w,h);i.src=url(tex,compare?'original':'img');
 };
 add('hotbar',0,38,182,22);
 for(let i=0;i<10;i++){
  add('heart/full',i*8,14,9,9);add('food_full',173-i*8,14,9,9);add('armor_full',i*8,3,9,9);
 }
 add('experience_bar_progress',0,28,182,5);
 $('art').replaceChildren(canvas);canvas.style.width='94%';
}

async function model(t,img,id){
 const art=$('art'),unit=Math.min(art.clientWidth,art.clientHeight)*.62/16;
 const mob=mobParts(t);
 let textures={},parts=mob,actual=false;
 const base=t.path.slice(0,-4),flat=t.type!=='block';
 if(!flat){
  for(const candidate of new Set([base,base.replace(/_(top|bottom|side|front|end|back|on)$/,'')])){
   let ref=t.ns+':'+candidate;const chain=[];
   for(let n=0;n<9&&ref;n++){
    const [ns,name]=ref.includes(':')?ref.split(':'):['minecraft',ref];
    const key='assets/'+ns+'/models/'+name+'.json';
    if(!modelCache.has(epoch+key)){
     const loaded=await rpc(viewer?'viewerModel':'model',{key});
     if(id!==previewId)return;
     modelCache.set(epoch+key,loaded);
    }
    const m=modelCache.get(epoch+key);if(!m)break;
    chain.unshift(m);ref=typeof m.parent==='string'?m.parent:null;
   }
   for(const m of chain){Object.assign(textures,m.textures);if(Array.isArray(m.elements))parts=m.elements}
   if(parts)break;
  }
 }
 if(id!==previewId)return;
 const dirs=['north','south','east','west','up','down'];
 if(parts&&parts.length<=100&&parts.every(p=>p?.from?.length===3&&p?.to?.length===3&&p.faces)){actual=true}
 else parts=[{from:[0,0,flat?7.6:0],to:[16,16,flat?8.4:16],faces:Object.fromEntries(dirs.map(d=>[d,{}]))}];
 const object=document.createElement('div');object.className='object';art.append(object);
 const tr=(x,y,z)=>'translate3d('+x*unit+'px,'+y*unit+'px,'+z*unit+'px)';
 for(const p of parts){
  const [x,y,z]=p.from.map(Number),[X,Y,Z]=p.to.map(Number);
  const a=X-x,b=Y-y,c=Z-z,cx=(X+x)/2-8,cy=8-(Y+y)/2,cz=(Z+z)/2-8;
  const faces={south:[cx,cy,Z-8,a,b,'',1],north:[cx,cy,z-8,a,b,'rotateY(180deg)',.82],east:[X-8,cy,cz,c,b,'rotateY(90deg)',.76],west:[x-8,cy,cz,c,b,'rotateY(-90deg)',.72],up:[cx,8-Y,cz,a,c,'rotateX(90deg)',1.12],down:[cx,8-y,cz,a,c,'rotateX(-90deg)',.6]};
  for(const d of dirs){
   const face=p.faces[d];if(!face)continue;
   let [xx,yy,zz,w,h,r,light]=faces[d];if(!w||!h)continue;
   let ref=String(face.texture||'');for(let i=0;i<8&&ref.startsWith('#');i++)ref=String(textures[ref.slice(1)]||'');
   const [ns,name]=ref.includes(':')?ref.split(':'):['minecraft',ref];
   const other=lib.get('assets/'+ns+'/textures/'+name+'.png');
   const src=other&&other!==t?url(other):img.src;
   const el=document.createElement('div');el.className='face';
   el.style.width=w*unit+.2+'px';el.style.height=h*unit+.2+'px';
   el.style.transform=tr(xx,yy,zz)+' translate(-50%,-50%) '+r+' rotate('+Number(face.rotation||0)+'deg)';
   el.style.backgroundImage='url("'+src.replaceAll('"','%22')+'")';
   el.style.backgroundSize='100% 100%';
   if(Array.isArray(face.uv)){
    const [u,v,U,V]=face.uv.map(Number);
    el.style.backgroundSize=1600/Math.abs(U-u)+'% '+1600/Math.abs(V-v)+'%';
    el.style.backgroundPosition=(-Math.min(u,U)*w*unit/Math.abs(U-u))+'px '+(-Math.min(v,V)*h*unit/Math.abs(V-v))+'px';
   }
   el.style.filter='brightness('+light+')';object.append(el);
  }
 }
 const label=document.createElement('span');label.textContent=mob?'Mob base':actual?'Block model':flat?'Flat sample':'Cube sample';$('previewTools').prepend(label);
 transform();
}
async function change(op,list=[...selection],openAfter=false){
 if(!list.length)return;
 list=list.filter(t=>!t.missingSource);if(!list.length)return;
 const args={keys:list.map(t=>t.k),mode:method,res:target};
 const cleanup=op==='prune'||op==='recover';
 await wait(op==='prune'?'Saving unfinished textures outside the pack…':op==='recover'?'Restoring saved textures…':op==='loadVanilla'?'Loading vanilla texture…':'Updating working copies…',async()=>{
  const result=await rpc(op,args);if(!result)return;
  for(const t of result.changes)Object.assign(lib.get(t.k),t);
  if(op==='prune'&&result.changes.length){
   if(tab==='Mods')setInclusion('');else setSlots('blank');clearFilters(4);
  }else{updateFooter();filter(false)}
  if(op==='remove'&&result.changes.length){
   const removed=result.changes.map(t=>lib.get(t.k)),current=pack;
   const label=(removed.length===1?removed[0].name:num(removed.length)+' textures')+' removed';
   return toast(label+(result.errors.length?' · '+result.errors.length+' skipped':''),()=>{
    if(current===pack)change('undoRemove',removed.filter(t=>!t.included));
   });
  }
  if(result.errors.length)throw Error(num(result.changes.length)+' updated, '+num(result.errors.length)+' skipped.\n'+result.errors.slice(0,5).join('\n'));
  if(openAfter)return rpc('openEditor',{key:args.keys[0]});
  if(op==='loadVanilla'||op==='loadMod')return toast('Loaded '+list[0].name+' at '+pack.resolution+'×.'+(list[0].beforeSource?' Your saved PNG is still available.':''));
  if(op==='restoreSaved')return toast('Saved PNG restored.');
  if(cleanup)return toast(num(result.changes.length)+(op==='prune'?' moved to saved copies.':' restored to the pack.'));
  if(op==='markDone')return toast(num(result.changes.length)+' marked complete.');
  toast(({prepareSource:'PNG ready',prepare:'Working copies ready',favorite:'Favorites updated',restore:'Source restored',replace:'Replacement saved',blankCanvas:'Blank canvas added',replaceOriginal:pack.modSource?'Original mod asset restored':'Original texture added to pack',reinclude:'Saved PNG restored',undoRemove:'Removal undone',done:'Progress saved',undo:'Previous copy restored',resize:'Working copy resized'})[op]);
 });
}
$('info').onclick=async e=>{
 const op=e.target.closest('button')?.id;if(!op)return;
 if(op==='editorChoice')return editorChoice();
 if(op==='template')return templateDialog(active);
 if(op==='useIn')return useIn(active);
 if(op==='replace')return pickPng(active);
 if(op==='restoreSource')return confirmAction('Restore Original?', 'Restore the backed-up original artwork and metadata for '+active.name+' in the mod source?',()=>change('replaceOriginal',[active]));
 if(op==='restoreSaved')return confirmAction('Restore saved PNG?','Replace the working PNG and its metadata with the saved copy. This discards changes made to this working PNG.',()=>change(op,[active]));
 if(op==='markDone')return change(op,[...selection].filter(t=>t.included&&!t.done));
 if(op==='remove')return change('remove',[...selection].filter(t=>t.included));
 if((op==='prepareOpen'||op==='prepare')&&selection.size===1){
  const fromSource=!active.included&&(active.canVanilla||active.canMod);
  return change(fromSource?'prepareSource':'prepare',[active],op==='prepareOpen');
 }
 if(op==='openEditor')return editTexture(active);
 if(op==='folder')return rpc('folder',{key:selection.size===1?active.k:''});
 if(op==='resize'){
  dialog('Resize working PNG','<p>Resize your current artwork and keep one backup of the previous PNG.</p><label>Target resolution<select id="resizeTarget">'+resolution(pack.resolution)+'</select></label><label>Scaling method<select id="resizeMethod"><option value="pixel">Pixel perfect</option><option value="smooth">Smooth</option></select></label>'+btn('scale','Resize PNG','primary full'));
  $('scale').onclick=()=>{method=$('resizeMethod').value;target=+$('resizeTarget').value;modal.close();change('resize')};return;
 }
 if(['restore','undo'].includes(op)&&active.rev){
  confirmAction('Replace this working PNG?','Packsmith will keep one backup of the existing file. Unsaved changes in an external editor are separate.',()=>change(op));return;
 }
 if(op==='prepare'&&selection.size>1){
  const list=[...selection].filter(x=>!x.included||!x.rev);
  if(list.length>20)return confirmAction('Prepare '+num(list.length)+' textures?','Saved copies will be restored. Existing working PNGs will be kept.',()=>change(op,list));
  return change(op,list);
 }
 change(op);
};
function dialog(title,content){
 modal.classList.remove('wizard');
 modal.innerHTML='<div class="row"><h2>'+esc(title)+'</h2><div class="space"></div>'+btn('close','', 'bare square','x')+'</div>'+content+'<div id="error" class="error"></div>';
 $('close').onclick=()=>modal.close();
 if(!modal.open)modal.showModal();
}
async function checkUpdates(){
 if(busy)return;
 const development=localStorage.getItem('packsmith.developmentUpdates')==='true';
 const preference='<label class="updatePreference"><input id="developmentUpdates" type="checkbox" '+(development?'checked':'')+'>Receive development updates</label>'+
  '<p class="sub">Include GitHub prereleases alongside full releases. Changing this setting checks again.</p>';
 function bindPreference(){
  $('developmentUpdates').onchange=e=>{
   localStorage.setItem('packsmith.developmentUpdates',String(e.target.checked));
   checkUpdates();
  };
 }
 const pending=(message)=>{
  dialog('Packsmith updates','<div class="checking" role="status"><div class="spinner"></div>'+message+'</div>');
  $('close').disabled=true;
  modal.oncancel=e=>e.preventDefault();
 };
 const failed=e=>{
  modal.oncancel=null;
  dialog('Update unavailable','<p>'+esc(e.message)+'</p>'+preference+'<div class="row actions">'+btn('dismissUpdate','Close')+btn('retryUpdate','Check again','primary','update')+'</div>');
  $('dismissUpdate').onclick=()=>modal.close();
  bindPreference();$('retryUpdate').onclick=checkUpdates;
 };
 pending('Checking GitHub for releases…');
 try{
  const r=await rpc('checkUpdates',{development});
  modal.oncancel=null;
  const versions='<div class="data">Installed<strong>v'+esc(r.current)+'</strong></div>'+
   (r.latest?'<div class="data">Latest on GitHub<strong>v'+esc(r.latest)+'</strong></div>':'<p>No matching release has been published yet.</p>')+preference;
  if(!r.available){
   dialog('Packsmith is up to date','<p>No newer release is available for this installation.</p>'+versions+
    '<div class="row actions">'+btn('dismissUpdate','Done','primary','check')+'</div>');
  }else{
   dialog(r.development?'Development update available':'Packsmith update available','<p>From EtherealProject3D/Packsmith on GitHub · '+(r.size/1048576).toFixed(1)+' MB</p>'+versions+
    (r.notes?'<h3>Release notes</h3><div class="releaseNotes">'+esc(r.notes)+'</div>':'')+
    '<p>Packsmith will verify the download, keep a backup of this version and restart. Only the most recent project will reopen. Your pack files and settings stay in place.</p>'+
    '<div class="row actions">'+btn('dismissUpdate','Later')+btn('installUpdate','Update and restart','primary','import')+'</div>');
   $('installUpdate').onclick=async()=>{
    pending('Downloading and verifying Packsmith v'+esc(r.latest)+'…');
    try{await rpc('installUpdate',{version:r.latest})}catch(e){failed(e)}
   };
  }
  bindPreference();$('dismissUpdate').onclick=()=>modal.close();
 }catch(e){failed(e)}
}
$('checkUpdates').onclick=checkUpdates;
function editorChoice(){
 const editor=cat.editor;
 dialog('Default editor',
  '<p>Choose what opens working PNGs across all Packsmith projects. Your Windows file associations stay unchanged.</p>'+
  '<h3>'+esc(editor.label)+'</h3><div class="path">'+esc(editor.path||'Uses your current Windows PNG app')+'</div>'+
  btn('browseEditor','Choose another editor (.exe)…','primary full','folder')+
  (editor.photocraft?btn('photoEditor','Use PhotoCraft','full','edit'):'')+
  btn('systemEditor','Use Windows default','full','image'));
 for(const [id,mode] of [['browseEditor','browse'],['photoEditor','photocraft'],['systemEditor','windows']]){
  if(!$(id))continue;
  $(id).onclick=async()=>{
   const choice=await rpc('chooseEditor',{mode});
   if(!choice)return;
   cat.editor=choice;
   if($('editorChoice'))$('editorChoice').querySelector('span').textContent=choice.label;
   modal.close();toast('Default editor set to '+choice.label);
  };
 }
}
function confirmAction(title,text,ok){
 dialog(title,'<p>'+esc(text)+'</p><div class="row actions">'+btn('cancel','Cancel')+btn('confirm','Continue','primary')+'</div>');
 $('cancel').onclick=()=>modal.close();$('confirm').onclick=()=>{modal.close();ok()};
}
const shortPath=s=>s.split('\\').at(-1);
async function useIn(t){
 if(!t||!pack||busy)return;
 const key=t.k,targets=await wait('Checking open projects…',()=>rpc('transferTargets',{key}));
 if(!targets)return;
 if(!targets.length){
  dialog('Use in another project','<p>Open a second pack in a tab, then return here and choose Use in…</p>'+btn('another','Open pack','primary full','folder'));
  $('another').onclick=openPack;return;
 }
 const reference=stock(t);
 const kind=reference?'Original PNG':t.included?'Working PNG':t.excluded||t.pruned?'Saved PNG':'Reference PNG';
 dialog('Use '+t.name+' in…','<p>'+kind+' from <strong>'+esc(pack.name)+'</strong>. The source stays unchanged. Copies keep their dimensions and animation metadata.</p>'+
  '<div class="path">'+esc(key)+'</div><div class="destinations">'+targets.map((p,i)=>
    '<label class="destination"><input type="checkbox" value="'+i+'" '+(p.check.unavailable?'disabled':'')+'><span><strong>'+esc(p.name)+'</strong> · Java '+esc(p.version)+
    '<small>'+esc(p.folder)+'</small>'+(p.key!==key?'<small>New path · '+esc(p.key)+'</small>':'')+
    '<small class="'+(p.check.conflict||p.check.unavailable?'cleanupNote':'available')+'">'+(p.check.unavailable?'Destination unavailable':p.check.conflict?p.check.done?'Replace completed texture':'Replace existing texture or metadata':'Add texture')+
    (p.archive?' · Save ZIP afterward':'')+'</small></span></label>').join('')+'</div>'+
  '<label id="overwriteRow" class="destination" hidden><input id="overwrite" type="checkbox"><span>Replace existing files in the selected projects. Replaced textures become unfinished.</span></label>'+
  '<div class="row actions">'+btn('cancel','Cancel')+btn('sendTexture','Copy texture','primary')+'</div>');
 const checked=()=>[...modal.querySelectorAll('.destinations input:checked')].map(c=>targets[+c.value]);
 function update(){
  const list=checked(),existing=list.some(p=>p.check.conflict);
  $('overwriteRow').hidden=!existing;
  $('sendTexture').disabled=!list.length||existing&&!$('overwrite').checked;
  $('sendTexture').textContent=list.length?'Copy to '+list.length+' project'+(list.length===1?'':'s'):'Copy texture';
 }
 modal.querySelector('.destinations').onchange=()=>{$('overwrite').checked=false;update()};
 $('overwrite').onchange=update;update();
 $('cancel').onclick=()=>modal.close();
 $('sendTexture').onclick=async()=>{
  const chosen=checked().map(({id,key,check})=>({id,key,check,replace:check.conflict&&$('overwrite').checked}));
  modal.close();
  await wait('Copying texture…',async()=>{
   const r=await rpc('transfer',{key,reference,targets:chosen});
   if(r.errors.length)throw Error(num(r.copied.length)+' copied. '+r.errors.join('\n'));
   toast(t.name+' copied to '+r.copied.join(', ')+'.');
  });
 };
}
async function openPack(){
 cat=await rpc('catalog');
 dialog('Open Pack','<p>Open an existing resource pack for editing.</p>'+
  '<div class="row">'+btn('openFolderNow','Open Folder','primary','folder')+btn('openZipNow','Open ZIP','','import')+'</div>'+
  '<div class="row"><label>Java reference<select id="reference"></select></label>'+btn('browseClient','Browse JAR')+'</div>'+
  '<h3>Recent Projects</h3><div class="recentList">'+(cat.recent.map((p,i)=>btn('recent'+i,
  '<span>'+(p.modSource?'Mod Source · ':'')+esc(p.name)+'<small>'+esc(p.available?p.path:'Moved or missing · Select the new location above')+'</small></span>','full recentPack','folder')).join('')||'<p>No recent packs yet.</p>')+'</div>');
 function clients(){
  $('reference').innerHTML='<option value="-1">Auto · match pack format</option>'+cat.versions.map((v,i)=>'<option value="'+i+'">Java '+esc(v.id)+'</option>').join('');
  $('openFolderNow').disabled=$('openZipNow').disabled=!cat.versions.length;
 }
 clients();
 $('browseClient').onclick=async()=>{const r=await rpc('pick',{mode:'jar'});if(r){cat=r.catalog;clients();$('reference').value=cat.versions.length-1}};
 async function open(mode,version,idx){
  const controls=[...modal.querySelectorAll('button,select')].filter(b=>!b.disabled);
  controls.forEach(b=>b.disabled=true);modal.oncancel=e=>e.preventDefault();
  try{
   if(['folder','zip'].includes(mode)&&!(await rpc('pick',{mode})))return;
   const r=await rpc(mode==='recent'?'open':'openPack',{idx,version,confirmed:mode==='confirmed'});
   if(r.unfamiliar){
    dialog('Edit original resource pack?','<h3>'+esc(r.name)+'</h3><div class="path">'+esc(r.path)+'</div>'+
     '<p>This is your first time opening this pack. '+(r.zip?'Edits stay in a working copy until you choose Save ZIP, which replaces the original archive.':'Edits will change files in this folder immediately.')+' Choose Create a Copy to keep the original untouched.</p>'+
     '<div class="row actions">'+btn('cancelOpen','Cancel')+btn('editOriginal','Edit Original')+btn('makeCopy','Create a Copy','primary')+'</div>');
    $('cancelOpen').onclick=openPack;
    $('editOriginal').onclick=()=>open('confirmed',version);
    $('makeCopy').onclick=()=>wizard('copy',r.path,version);
   }else if(r){load(r);toast('Opened '+r.name+(r.modSource?' · Mod Source':' · Java '+r.version.id))}
  }finally{controls.forEach(b=>b.disabled=false);modal.oncancel=null}
 }
 $('openFolderNow').onclick=()=>open('folder',+$('reference').value);
 $('openZipNow').onclick=()=>open('zip',+$('reference').value);
 cat.recent.forEach((p,i)=>{$('recent'+i).onclick=()=>open('recent',-1,i)});
}
function conversionReport(r){
 const moved=Object.entries(r.moved),fmt=f=>f?f.join('.'):'Unknown';
 dialog('Conversion report','<p>Java '+esc(r.version)+' · Format '+esc(fmt(r.from))+' → '+esc(fmt(r.to))+'</p>'+
  '<div class="data">Texture paths updated<strong>'+num(moved.length)+'</strong></div><div class="data">Model files updated<strong>'+num(r.models)+'</strong></div>'+
  '<p>Converted a separate copy. Test it in Minecraft, especially custom models, UI sheets and mod assets.</p>'+
  (r.review.length?'<h3>Review ('+num(r.review.length)+')</h3><div class="reportList">'+r.review.map(s=>'<div>'+esc(s)+'</div>').join('')+'</div>':'')+
  (moved.length?'<details><summary>Updated paths</summary><div class="reportList">'+moved.map(([a,b])=>'<div>'+esc(a)+' → '+esc(b)+'</div>').join('')+'</div></details>':'')+
  '<div class="row actions">'+btn('reportDone','Done','primary')+'</div>');
 $('reportDone').onclick=()=>modal.close();
}
function sourceFields(version,profile){
 $('versions').innerHTML=cat.versions.map((v,i)=>'<option value="'+i+'">Java '+esc(v.id)+' · Format '+v.major+(v.minor?'.'+v.minor:'')+'</option>').join('');
 $('versions').value=version;
 $('profile').innerHTML='<option value="-1">Minecraft Launcher</option>'+cat.mods.map((m,i)=>'<option value="'+i+'">'+esc(shortPath(m)==='mods'?m.split('\\').at(-2):shortPath(m))+'</option>').join('');
 $('profile').value=profile;
}
async function wizard(type,initial='',reference=-1){
 cat=await rpc('catalog');
 const edit=type==='settings',current=type==='current';
 let source=current?pack.folder:initial,custom='',iconSet=false,kind=edit?'settings':current?'convert':type==='copy'?'copy':'blank';
 let suggested='';
 const option=(value,label,symbol)=>'<button type="button" data-kind="'+value+'">'+icon(symbol)+label+'</button>';
 const choices=option('blank','Blank Pack','image')+option('vanilla','Vanilla Pack','cube')+
    option('copy','From Existing Pack','layers')+option('convert','Convert Older Pack','update');
 dialog(edit?'Pack settings':current?'Convert current pack':'New Pack',
 (edit?'<p>Changes apply to future preparations. Existing PNGs keep their dimensions.</p>':
 '<div id="choices" class="choices" '+(current?'hidden':'')+'>'+choices+'</div><p id="explanation"></p>')+
 (current?'<div class="path">'+esc(pack.name)+' · '+esc(pack.archive||source)+'</div>':!edit?'<div id="sourcePicker"><div class="row">'+btn('zip','Choose ZIP','','import')+btn('folderPicker','Choose folder','','folder')+'</div><div id="source" class="path"></div></div>':'')+
 '<div id="packDetails"><label>'+(edit?'Pack name':'Pack folder name')+'<input id="name" maxlength="80" placeholder="My Resource Pack" value="'+esc(edit?pack.name:'')+'"></label>'+
 '<label>Description<input id="desc" maxlength="256" placeholder="'+'Shown in Minecraft'+'" value="'+esc(edit?pack.description:'')+'"></label></div>'+
 (!edit?'<div class="row"><label><span id="versionTitle">Minecraft version</span><select id="versions"></select></label>'+btn('jar','Browse JAR')+'</div>'+
 '<div class="row"><label id="profileLabel">Game profile<select id="profile"></select></label>'+btn('browseMods','Browse mods')+'</div>'+
 '<label class="check"><input type="checkbox" checked id="withMods">Show this profile’s mod textures in the Mods tab</label>':'')+
 '<div class="row"><label id="resLabel"><span>Base resolution</span><select id="target">'+resolution(edit||current?pack.resolution:16)+'</select></label>'+btn('icon','<span>Choose pack icon</span>','','image')+'</div>'+
 '<p id="scaleHelp" hidden></p>'+
 (edit?'<div class="path">'+esc(pack.archive||pack.folder)+'</div>':
 '<div id="where"><div class="row"><strong id="locationTitle">Resource pack folder</strong><div class="space"></div>'+btn('resetLocation','Use profile','bare')+btn('location','Change…','bare','folder')+'</div><div id="destination" class="path"></div></div>')+
 '<div id="batch" hidden><progress id="batchBar"></progress><p id="batchLabel" role="status">Reading textures…</p></div>'+
 '<div class="row actions">'+btn('cancel','Cancel')+btn('create',edit?'Save changes':'Create pack','primary')+'</div>');
 modal.classList.add('wizard');
 if(edit&&pack.live)$('name').parentElement.hidden=true;
 $('cancel').onclick=()=>modal.close();
 const action=()=>edit?'Save changes':kind==='convert'?'Convert a copy':kind==='copy'?'Create copy':'Create pack';
 function destination(){
  const parent=custom||cat.destinations[+$('profile').value]||cat.defaultFolder;
  return parent+'\\'+($('name').value.trim()||'Your pack name');
 }
 function update(){
  if(edit)return;
  const imp=kind==='copy'||kind==='convert',blank=kind==='blank';
  if($('sourcePicker')){$('sourcePicker').hidden=!imp;$('source').textContent=source}
  $('desc').placeholder=imp?'Keep original description':'Shown in Minecraft';
  $('versionTitle').textContent=kind==='convert'?'Target Minecraft version':'Minecraft version';
  if(imp&&source&&(!$('name').value||$('name').value===suggested)){
   const suffix=kind==='convert'?' - Java '+(cat.versions[+$('versions').value]?.id||'Converted'):' Copy';
   suggested=(current?pack.name:shortPath(source)).replace(/\.zip$/i,'').slice(0,80-suffix.length)+suffix;
   $('name').value=suggested;
  }
  for(const b of $('choices').children)b.setAttribute('aria-pressed',b.dataset.kind===kind);
  $('explanation').textContent=blank?'Start empty. Pick a base resolution, then prepare only the transparent textures you want to draw.':
   kind==='vanilla'?'Start with every vanilla texture. Nearest-neighbor scaling keeps the pixel edges sharp. Mod textures stay in the library until you add them.':
   kind==='convert'?'Create a separate folder for the target version. Update pack format, known texture paths and matching model references. Unmatched files stay in the copy for review.':
   'Copy all pack files into a new folder. Your original folder or ZIP stays unchanged.';
  $('withMods').parentElement.hidden=+$('profile').value<0;
  $('scaleHelp').hidden=kind!=='vanilla';
  if(kind==='vanilla'){
   const n=+$('target').value;
   $('scaleHelp').textContent=n===16?'Keep the original dimensions of all vanilla PNGs.':
    'Scale all vanilla PNGs by '+n/16+'×. A block becomes '+n+' × '+n+' px and a 64 × 32 sheet becomes '+n*4+' × '+n*2+' px.'+
    (n>=256?' Very large sheets may exceed game or GPU limits.':'');
  }
  $('resLabel').querySelector('span').textContent=imp?'Base resolution for new PNGs':'Base resolution · required';
  $('resetLocation').hidden=!custom;
  $('destination').textContent=destination();
  $('create').textContent=action();
  $('create').disabled=(!$('target').value)||(imp&&!source)||!$('name').value.trim()||$('versions').selectedIndex<0;
 }
 if(!edit){
  if(!current)$('target').innerHTML='<option value="" selected disabled>Choose resolution…</option>'+resolution(0);
  const match=()=>cat.mods.findIndex(m=>m.includes(cat.versions[+$('versions').value]?.id||'---'));
  sourceFields(reference>=0?reference:0,-1);$('profile').value=match();
  $('versions').onchange=()=>{$('profile').value=match();update()};
  $('profile').onchange=()=>{custom='';update()};
  $('name').oninput=update;$('target').onchange=update;
  const scales={blank:'',vanilla:'16',copy:'16',convert:'16'};
  if(!current)$('target').value=scales[kind];
  $('choices').onclick=e=>{
   const b=e.target.closest('[data-kind]');if(!b)return;
   scales[kind]=$('target').value;
   kind=b.dataset.kind;
   $('target').value=scales[kind];
   if(['blank','vanilla'].includes(kind)&&$('name').value===suggested)$('name').value='';
   update();
  };
  $('resetLocation').onclick=()=>{custom='';update()};
  update();
 }
 for(const [id,m]of Object.entries({zip:'zip',folderPicker:'folder',icon:'icon',browseMods:'mods',jar:'jar',location:'location'})){
  if(!$(id))continue;
  $(id).onclick=async()=>{
   const r=await rpc('pick',{mode:m});if(!r)return;
   cat=r.catalog;
   if(m==='jar'||m==='mods'){
    sourceFields(m==='jar'?cat.versions.length-1:$('versions').value,m==='mods'?cat.mods.length-1:$('profile').value);
    if(m==='mods')$('withMods').checked=true;
   }else if(m==='icon'){iconSet=true;$(id).querySelector('span').textContent=shortPath(r.path)}
   else if(m==='location')custom=r.path;
   else{
    source=r.path;$('source').textContent=source;
    $('name').value='';
   }
   update();
  };
 }
 $('create').onclick=async()=>{
  const profile=edit?-1:+$('profile').value;
  const body={kind,current,name:$('name').value.trim(),desc:$('desc').value,version:$('versions')?.selectedIndex,
   profile,mods:!edit&&$('withMods').checked?profile:-1,res:+$('target').value,custom:!!custom,icon:iconSet};
  if(!body.name)throw Error('Enter a pack name.');
  if(!body.res)throw Error('Choose a base resolution.');
  const controls=[...modal.querySelectorAll('button,input,select')].filter(el=>!el.disabled);
  controls.forEach(el=>el.disabled=true);
  $('create').textContent=kind==='vanilla'?(body.res===16?'Copying textures…':'Upscaling textures…'):kind==='convert'?'Converting…':edit?'Saving…':'Reading pack files…';
  const batch=$('batch'),cancel=$('cancel'),bar=$('batchBar'),label=$('batchLabel');
  const dismiss=cancel.onclick;
  let polling;
  if(kind==='vanilla'){
   batch.hidden=false;bar.removeAttribute('value');label.textContent='Reading textures…';
   cancel.disabled=false;cancel.onclick=async()=>{
    cancel.disabled=true;label.textContent='Canceling…';
    await fetch('/progress',{method:'POST'});
   };
   polling=setInterval(async()=>{
    const p=await (await fetch('/progress')).json();
    if(!p.total||!batch.isConnected||cancel.disabled)return;
    bar.max=p.total;bar.value=p.done;label.textContent=num(p.done)+' of '+num(p.total)+' textures at '+body.res+'×';
   },180);
   cancel.scrollIntoView({block:'nearest'});
  }
  modal.oncancel=e=>e.preventDefault();
  try{
   const result=await rpc(edit?'settings':'create',body);
   load(result);
   if(result.report)conversionReport(result.report);
   else if(!edit)toast(kind==='vanilla'?num(result.items.filter(t=>t.included).length)+' vanilla textures at '+body.res+'×.':'Pack folder ready.');
  }finally{
   clearInterval(polling);batch.hidden=true;cancel.onclick=dismiss;
   modal.oncancel=null;
   controls.forEach(el=>el.disabled=false);
   if($('create'))$('create').textContent=action();
  }
 };
}
$('openLive').onclick=()=>rpc('folder');
$('saveArchive').onclick=()=>confirmAction('Update the original ZIP?',
 'Replace '+pack.archive+' with the current pack files? Packsmith will keep a backup of the original ZIP.',async()=>{
  await wait('Saving the pack archive…',async()=>{
   const r=await rpc('saveArchive');
   dialog('ZIP saved','<p>Updated '+num(r.count)+' textures.</p><h3>Original backup</h3><div class="path">'+esc(r.backup)+'</div>');
  });
 });
$('new').onclick=()=>wizard('new');
$('openPack').onclick=openPack;
$('openMod').onclick=()=>wait('Opening mod source…',async()=>{const project=await rpc('openMod');if(project)load(project)});
async function defaultEditor(){
 cat=await rpc('catalog');editorChoice();
}
$('welcomeEditor').onclick=defaultEditor;
function projectMenu(){
 const entries=[
  ['prefs','Pack settings…','edit',()=>wizard('settings')],
  ['show','Project folder','folder',()=>rpc('folder')],
  ['projectEditor','Default editor…','image',defaultEditor],
  ['detach','Move tab to new window','layers',()=>projectAction(pack.id,true,true)]
 ];
 if(pack.modSource)return popup($('project'),entries.slice(1));
 if(pack.live)entries.push(['renamePack','Rename Pack…','edit',renamePack]);
 entries.push(null,['convertCurrent','Convert current pack…','layers',()=>wizard('current')]);
 if(pack.converted)entries.push(['showReport','Conversion report','check',async()=>conversionReport(await rpc('conversionReport'))]);
 popup($('project'),entries);
}
function renamePack(){
  const path=pack.archive||pack.folder;
  dialog('Rename Pack','<p>Rename the '+(pack.archive?'ZIP file':'folder')+' on disk. Your progress and settings stay with the pack.</p>'+
   '<div class="path">'+esc(path)+'</div><label>New name<input id="newName" maxlength="160" value="'+esc(pack.archive?shortPath(path).replace(/\.zip$/i,''):shortPath(path))+'"></label>'+
   '<div class="row actions">'+btn('cancel','Cancel')+btn('renameNow','Rename','primary')+'</div>');
  $('newName').select();
  $('cancel').onclick=()=>modal.close();
  $('renameNow').onclick=async()=>{
   const b=$('renameNow');b.disabled=true;
   try{const result=await rpc('renamePack',{name:$('newName').value});load(result);toast('Renamed to '+result.name)}
   finally{b.disabled=false}
  };
  $('newName').onkeydown=e=>{if(e.key==='Enter')$('renameNow').click()};
}
$('progress').onclick=()=>{if(pack){saveCategory();tab='All';clearFilters();$('filter').value='included';filter(true)}};
$('moreTools').onclick=()=>{
 const removed=pack.items.filter(t=>t.pruned).length;
 popup($('moreTools'),[
  ['prune','Keep completed only…','check',prune,!pack.items.some(t=>t.included&&!t.done)],
  ['restoreGroup','Restore removed'+(removed?' ('+num(removed)+')':''),'update',restoreGroup,!removed]
 ]);
};
function prune(){
 const included=pack.items.filter(t=>t.included);
 const pending=included.filter(t=>!t.done);
 if(!pending.length)return;
 const keep=included.length-pending.length,edited=pending.filter(t=>t.modified).length;
 const where=pack.archive?'This changes the ZIP working copy. Use Save ZIP to update the archive.':
  pack.live?'This changes the folder below immediately. Packsmith saves the removed PNGs and their metadata outside the pack.':
  'This changes the export list. Working files stay in your project.';
 dialog('Keep completed only?',
  '<h3>'+esc(pack.name)+'</h3><p>This applies to the entire project, including textures hidden by search and filters.</p>'+
  '<div class="data">Completed textures to keep<strong>'+num(keep)+'</strong></div>'+
  '<div class="data">Unfinished textures to remove<strong>'+num(pending.length)+'</strong></div>'+
  (edited?'<p class="cleanupNote">This includes '+num(edited)+' edited PNGs that are still unfinished.</p>':'')+
  (!keep?'<p class="cleanupNote">Nothing is marked done. This will remove every texture from this pack.</p>':'')+
  '<p>'+where+'</p><div class="path">'+esc(pack.archive||pack.folder)+'</div>'+
  '<p>Models and other files stay in place. Blank tiles appear only in Packsmith. Use Restore removed to bring back saved textures.</p>'+
  '<div class="row actions">'+btn('cancel','Cancel')+btn('confirm','Remove '+num(pending.length)+(pending.length===1?' texture':' textures'),'primary')+'</div>');
 $('cancel').onclick=()=>modal.close();
 $('confirm').onclick=()=>{modal.close();change('prune',pending)};
};
function restoreGroup(){
 const list=pack.items.filter(t=>t.pruned);
 confirmAction('Restore '+num(list.length)+' textures?',
  'Bring back all textures removed by cleanup in “'+pack.name+'”, including any hidden by filters. Existing files will be kept.',
  ()=>change('recover',list));
};
$('export').onclick=()=>{
 if(!pack)return;
 const selected=pack.items.filter(t=>t.included);
 const modified=selected.filter(t=>t.modified).length;
 const v=pack.version;
 dialog('Export resource pack','<p>'+(pack.live?'This optional ZIP includes every file in the pack folder, including any extra files saved there. The folder stays editable.':'Packsmith will check the selected PNGs and metadata before writing your ZIP.')+'</p><h3>'+esc(pack.name)+'</h3><p>Java '+esc(v.id)+(pack.live?' · Folder metadata retained':' · Format '+v.major+(v.minor?'.'+v.minor:''))+'</p>'+
 '<div class="data">Included textures<strong>'+num(selected.length)+'</strong></div><div class="data">Modified PNGs<strong>'+num(modified)+'</strong></div>'+
 '<p>Prepared and imported textures are included unless you remove them. Check that you have permission to share any assets you distribute.</p>'+
 '<div class="row actions">'+btn('review','Review textures')+btn('saveZip','Save ZIP','primary','export')+'</div>');
 $('review').onclick=()=>{modal.close();$('progress').onclick()};
 $('saveZip').onclick=async()=>{
  $('saveZip').disabled=true;$('saveZip').textContent='Checking pack…';
  try{
   const r=await rpc('export');if(!r)return;
   dialog('Pack exported','<p>'+num(r.count)+' textures saved. Select the ZIP in Minecraft’s Resource Packs menu after placing it in the profile’s resourcepacks folder.</p><div class="path">'+esc(r.path)+'</div>');
  }finally{if($('saveZip')){$('saveZip').disabled=false;$('saveZip').textContent='Save ZIP'}}
 };
};
if(viewer)startPanel();
else {
let updating=false;
setInterval(async()=>{
 if(updating||busy||modal.open||!pack)return;
 updating=true;
 try{
 const current=pack;
 const synced=await rpc('syncTemplates');
 if(current!==pack)return;
 const changes=[...synced.filter(r=>r.project===current.id).map(r=>r.item),...await rpc('refresh')];
 if(changes.length&&current===pack){
  for(const t of changes)Object.assign(lib.get(t.k),t);
  filter(false);updateFooter();toast('Working PNGs refreshed');
 }
 }finally{updating=false}
},1800);
wait('Reading Minecraft textures…',async()=>{
 const r=await rpc('init');cat=r.catalog;
 if(r.detached&&r.pack){
  const key='detach|'+r.pack.id;
  try{workspaces.set(r.pack.id,{view:JSON.parse(localStorage.getItem(key))})}catch{}
  localStorage.removeItem(key);
 }
 if(r.pack)load(r.pack);else clearProject();
 if(r.error)toast(r.error);
});
}
