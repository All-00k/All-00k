import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import {loadData,authorDays,ownedPublic,profile,root} from './data.mjs';
import {city,scoreboard} from './stats.mjs';
import {palettes,esc} from './draw.mjs';

const data = await loadData(true);
const featured=profile.projects.filter(p=>data.repositories.names.includes(p.repo));
const links=Object.entries(profile.links).filter(([id])=>id!=='demo'||featured.some(p=>p.id==='arena')).map(([,url])=>url);
const readme=await readFile(join(root,'README.md'),'utf8');

test('All configured links and projects are clickable',()=>{
  for(const url of [...links, ...featured.map(p=>'https://github.com/'+profile.github+'/'+p.repo)]){
    assert.ok(readme.includes('href="'+esc(url)+'"'),url);
  }
  assert.equal(new Set(profile.projects.map(p=>p.id)).size,profile.projects.length);
});

test('Every image has alt text and local dark and light files',async ()=>{
  const pictures=[...readme.matchAll(/<picture>(.*?)<\/picture>/g)];
  assert.ok(pictures.length>=featured.length+links.length);
  for(const [,picture] of pictures){
    assert.match(picture,/alt="[^"]+"/);
    const themes=new Set();
    for(const [,src,theme] of picture.matchAll(/srcset="(assets\/[\w-]+-(light|dark)\.svg)"/g)){
      const svg=await readFile(join(root,src),'utf8');
      assert.ok(svg.startsWith('<svg ') && svg.trim().endsWith('</svg>'));
      assert.doesNotMatch(svg,/undefined|NaN|Infinity|<script|<foreignObject|href="https?:/i);
      themes.add(theme);
    }
    assert.equal(themes.size,2);
  }
});

test('The calendar contains daily public records in date order',()=>{
  assert.ok(data.calendar.length>=350);
  for(const [i,[date,n]] of data.calendar.entries()){
    assert.ok(Number.isInteger(n) && n>=0);
    if(i)assert.equal(Date.parse(date)-Date.parse(data.calendar[i-1][0]),86400000);
  }
  assert.match(city(data,palettes.dark),new RegExp(data.calendar.reduce((sum,d)=>sum+d[1],0)+' commits on my public repositories'));
});

test('Rendering handles missing contest data and an empty year',()=>{
  for(const t of Object.values(palettes)){
    const empty={...data,calendar:data.calendar.map(([date])=>[date,0])};
    assert.match(city(empty,t),/0 commits on my public repositories over 0 active days/);
    for(const compact of [true,false]){
      assert.doesNotMatch(scoreboard({},t,compact),/undefined|NaN|Infinity/);
    }
  }
});

test('Local preview embeds all artwork',async()=>{
  const html=await readFile(join(root,'preview/index.html'),'utf8');
  assert.equal((html.match(/<img src="data:image\/svg\+xml;base64,/g)||[]).length,(readme.match(/<picture>/g)||[]).length);
  assert.doesNotMatch(html,/<img src="https?:|<script src=/i);
});
test('Only verified public originals can be linked',()=>{
  const repo={name:'example',owner:{login:profile.github},fork:false,private:false,visibility:'public'};
  assert.equal(ownedPublic(repo,profile.github),true);
  for(const change of [{fork:true},{private:true},{visibility:'private'},{visibility:undefined},{owner:{login:'someone-else'}},{name:profile.github}]){
    assert.equal(ownedPublic({...repo,...change},profile.github),false);
  }
  for(const [name] of data.repositories.latest)assert.ok(data.repositories.names.includes(name));
  for(const [,name] of readme.matchAll(/href="https:\/\/github\.com\/All-00k\/([^"]+)"/g))assert.ok(data.repositories.names.includes(name));
});

test('Commit chart counts an author once per SHA and ignores other accounts',()=>{
  const now=new Date('2026-06-09T00:00:00Z');
  const commit={author:{login:profile.github},sha:'a',commit:{author:{date:now.toISOString()}}};
  const days=authorDays([commit,commit,{...commit,sha:'b',author:{login:'other'}}],profile.github,now);
  assert.equal(days.length,365);
  assert.deepEqual(days.at(-1),['2026-06-09',1]);
});
