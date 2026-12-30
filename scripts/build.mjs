import {writeFile,mkdir,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {profile as p,root,assets,loadData} from './data.mjs';
import {palettes,esc} from './draw.mjs';
import {hero} from './delhi.mjs';
import {project} from './projects.mjs';
import {button,brands,scoreboard,city,stack,recent} from './stats.mjs';

const data = await loadData(process.argv.includes('--offline'));
const projectsPublic = p.projects.filter(item=>data.repositories.names.includes(item.repo));
const featuredLast=projectsPublic.length%2 ? projectsPublic.at(-1) : null;
const files = new Map(), titles = new Map();
async function render(name,draw){
  for (const t of Object.values(palettes)){
    const file = name+'-'+t.mode+'.svg', source=draw(t);
    if(/NaN|undefined|Infinity|<script\b/.test(source)) throw Error('Invalid SVG '+file);
    files.set(file,source);
    titles.set(name,source.match(/<title>(.*?)<\/title>/)[1]);
    await writeFile(join(assets,file),source+'\n');
  }
}
await render('delhi',t=>hero(p,t));
const links=Object.keys(brands).filter(id=>id!=='demo'||projectsPublic.some(item=>item.id==='arena'));
for(const id of links)await render('link-'+id,t=>button(id,t));
await render('solves',t=>scoreboard(data,t));
for(const item of projectsPublic){
  await render(item.id,t=>project(item,t,item===featuredLast));
  if(item===featuredLast)await render(item.id+'-narrow',t=>project(item,t));
}
// Only prune generated card variants for configured projects absent from this public build.
for(const {id} of p.projects){
  if(!/^[a-z0-9]+$/.test(id))throw Error('Invalid project id');
  for(const variant of ['','-narrow'])for(const theme of ['dark','light']){
    const name=id+variant+'-'+theme+'.svg';
    if(!files.has(name))await rm(join(assets,name),{force:true});
  }
}
await render('contributions',t=>city(data,t));
await render('tools',t=>stack(p,t));
await render('recent',t=>recent(data,t));
await render('solves-narrow',t=>scoreboard(data,t,true));
await render('tools-narrow',t=>stack(p,t,true));
await render('recent-narrow',t=>recent(data,t,true));

function picture(name,size='width="100%"'){
  const src='assets/'+name;
  const sources = (type,media) => ['dark','light'].map(theme=>`<source media="${media}(prefers-color-scheme: ${theme})" srcset="${src}${type}-${theme}.svg">`).join('');
  const narrow = titles.has(name+'-narrow') ? sources('-narrow','(max-width: 700px) and ') : '';
  return `<picture>${narrow}${sources('','')}<img src="${src}-dark.svg" alt="${titles.get(name)}" ${size}></picture>`;
}
function linked(url,content) {
  if(new URL(url).protocol!=='https:') throw Error('Expected https: '+url);
  return `<a href="${esc(url)}">${content}</a>`;
}
const gh = 'https://github.com/'+p.github;
const buttons = links.map(key=>linked(p.links[key],picture('link-'+key,'height="35"'))).join('\n');
const work = projectsPublic.map(item=>linked(gh+'/'+item.repo,picture(item.id,item===featuredLast?'width="100%"':'width="410"')));
const projects = [];
for(let i=0;i<work.length;i+=2)projects.push('<p align="center">\n'+work.slice(i,i+2).join('\n')+'\n</p>');
const readme=`<!-- Profile generated from profile.json and scripts/ by node scripts/build.mjs -->

${picture('delhi')}

<p align="center">
${buttons}
</p>

${picture('solves')}

## Selected projects

${projects.join('\n\n')}

## GitHub activity

${linked(gh+'?tab=repositories&type=source',picture('contributions'))}

${linked(gh+'?tab=repositories&type=source',picture('recent'))}

## Tools I use

${picture('tools')}
`;
await writeFile(join(root,'README.md'),readme);

// Package a self-contained HTML preview. The README uses plain GitHub-compatible markup.
const page=readme.replace(/^## (.+)$/gm,'<h2>$1</h2>')
  .replace(/<picture>.*?<img src="assets\/(.+?)-dark\.svg" (.*?)><\/picture>/g,(_,name,props)=>{
    const url=mode=>'data:image/svg+xml;base64,'+Buffer.from(files.get(name+'-'+mode+'.svg')).toString('base64');
    const narrow=titles.has(name+'-narrow')?`<source media="(max-width: 700px)" srcset="${url('narrow-dark')}" data-alt="${url('narrow-light')}">`:'';
    return `<picture>${narrow}<img src="${url('dark')}" data-alt="${url('light')}" ${props}></picture>`;
  }).replaceAll('<a href=','<a rel="noopener noreferrer" target="_blank" href=');
const preview=`<!doctype html><html lang="en"><meta charset="utf-8"><title>${esc(p.name)} · GitHub profile</title>
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
*{box-sizing:border-box}body{margin:0;background:#0d1117;color:#f0f6fc;font:16px/1.5 system-ui,sans-serif;--line:#303a47}
body.light{background:white;color:#202c39;--line:#d2dbe4}
main,header{max-width:980px;margin:auto;padding:0 28px}header{padding-top:20px;display:flex;align-items:center;justify-content:space-between;margin-bottom:14px;font:600 14px system-ui}
button{font:inherit;background:transparent;border:1px solid var(--line);border-radius:20px;color:inherit;padding:7px 14px;cursor:pointer}
img{max-width:100%;vertical-align:middle}main{padding-bottom:50px}
a{text-decoration:none}a img{transition:transform .16s}a:hover img{transform:translateY(-2px)}
p{display:flex;gap:10px;justify-content:space-between;flex-wrap:wrap;margin:16px 0}p:has([height]){justify-content:center;gap:6px;padding:2px 0}
p:has([width]) a{width:49.2%}p:has([width]) a:only-child{width:100%}p a img[width]{width:100%}
main>a{display:block;margin-top:14px}
h2{font-size:23px;letter-spacing:-.6px;padding-bottom:9px;border-bottom:1px solid var(--line);margin:28px 0 16px}
@media(max-width:700px){main,header{padding-left:12px;padding-right:12px}p:has([width]) a{width:100%}p{gap:12px;margin:12px 0}h2{font-size:19px}p a img[height]{height:29px}}
</style><header><span>${esc(p.github)} / README.md</span><button id="theme">Light theme</button></header>
<main>${page}</main>
<script>
document.getElementById('theme').onclick=function(){
  const light=document.body.classList.toggle('light');
  this.innerText=light?'Dark theme':'Light theme';
  document.querySelectorAll('[data-alt]').forEach(el=>{
    const prop=el.tagName==='SOURCE'?'srcset':'src';
    const other=el.dataset.alt;el.dataset.alt=el[prop];el[prop]=other;
  });
}
</script></html>`;
await mkdir(join(root,'preview'),{recursive:true});
await writeFile(join(root,'preview','index.html'),preview);
console.log('Wrote '+files.size+' SVGs, README.md and preview/index.html');
