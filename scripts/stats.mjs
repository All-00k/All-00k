import {camera,shade} from './voxel.mjs';
import {patrol,ledge} from './pirate.mjs';
import {svg,many,move,anim,group,text,line,path,rect,circle,mono,panel,center,right,n} from './draw.mjs';

export const brands={
  linkedin: ['LinkedIn','#529cff','in'],
  leetcode: ['LeetCode','#ffb441','LC'],
  gfg: ['GeeksforGeeks','#51dc93','G'],
  hackerrank: ['HackerRank','#48da9d','H'],
  codechef: ['CodeChef','#efad84','CC'],
  demo: ['CodeArena','#5fe8df','</>']
};
function logo(id,t) {
  const c=t.mode==='dark'?brands[id][1]:({linkedin:'#106ac2',leetcode:'#c37305',gfg:'#07894a',hackerrank:'#16845a',codechef:'#995040',demo:'#218878'})[id];
  if(id==='linkedin')return rect(-13,-13,26,26,c,4)+text(0,8,'in',22,t.bg,900,center);
  if(id==='leetcode')return path('M5 -13-9 1Q-13 5-8 10L-5 12Q0 16 6 10','none',c,4)+path('M-2 3H11M-6-2Q0-9 7-3','none',t.ink,3);
  if(id==='hackerrank')return path('M0-14 13-7V7L0 14-13 7V-7Z',c)+text(0,7,'H',18,t.bg,900,center);
  if(id==='gfg')return path('M-3-5A7 7 0 1 0-1 0H-9M3-5A7 7 0 1 1 1 0H9M-4 0H5','none',c,3);
  if(id==='codechef')return path('M-9 6V1A5 5 0 0 1-6-9Q0-16 6-9A5 5 0 0 1 9 1V6ZM-9 10H9','none',c,3);
  return path('M-7-6-13 0-7 6M7-6 13 0 7 6M3-11-3 11','none',c,2.6);
}
export function button(id,t){
  const [label]=brands[id],w=Math.round(62+label.length*10.8);
  return svg(w,50,label,panel(w,50,t,13)+group(27,25,logo(id,t),.87)+text(46,32,label,19,t.ink,650));
}

export function scoreboard(data,t,compact=false) {
  const leet=data.leetcode, gf=data.gfg, hr=data.hackerrank;
  function frame(id,w,body) {
    return panel(w,228,t,19)+group(36,40,logo(id,t))+text(63,49,brands[id][0],26,t.ink,700)+body;
  }
  const fallback=text(25,128,'View profile',24,t.muted);
  let b='';
  if(leet) {
    const cx=99,cy=143,r=57,circ=2*Math.PI*r;
    let offset=0;
    b+=circle(cx,cy,r,'none',`stroke="${t.edge}" stroke-width="13"`);
    ['Easy','Medium','Hard'].forEach((key,i)=>{
      const c=[t.teal,t.gold,t.pink][i],length=circ*leet[key]/(leet.All||1);
      if(length>0) b+=`<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="${c}" stroke-width="13" stroke-dasharray="${Math.max(1,length-3)} ${circ}" stroke-dashoffset="${-offset}" transform="rotate(-90 ${cx} ${cy})"><animate attributeName="stroke-dasharray" from="0 ${circ}" to="${Math.max(1,length-3)} ${circ}" dur="1s" fill="freeze"/></circle>`;
      offset+=length;
      const y=109+i*42;
      b+=circle(202,y-7,6,c)+text(220,y,key,22,t.muted,550)+text(373,y,leet[key],24,t.ink,700,right+' '+mono);
    });
    b+=text(cx,145,leet.All,36,t.ink,800,center)+text(cx,166,'solved',17,t.muted,500,center);
  }
  let blocks=group(0,0,frame('leetcode',408,b||fallback),compact?1.22:1);
  function small(id,x,values,a,label,accent) {
    let s='';
    if(values){
      s+=text(27,129,values.solved,60,t.ink,800)+text(27,160,label,21,t.muted,500);
      s+=text(28,202,a,20,accent,650,mono);
      const icon = id==='gfg'? path('M0 0-34 29 0 58M49 0 83 29 49 58M32-11 14 68','none',accent,9):
        path('M0-10 39 11V55L0 77-39 55V11Z','none',accent,6)+path('M-17 34-3 48 21 18','none',accent,6);
      s+=group(id==='gfg'?265:293,106,move('0 0;0 -5;0 0',5,`<g opacity=".62">${icon}</g>`),.8);
    }
    if(compact) return group(0,id==='gfg'?293:472,panel(498,164,t,18)+group(35,38,logo(id,t))+
      text(62,46,brands[id][0],26,t.ink,700)+
      (values?text(24,125,values.solved,54,t.ink,800)+text(117,98,label,23,t.muted)+text(117,130,a,22,accent,650,mono):fallback));
    return group(x,0,frame(id,377,s||fallback));
  }
  blocks+=small('gfg',427,gf,`Score  ${gf?.score}`,'problems solved',t.green);
  blocks+=small('hackerrank',823,hr,`${hr?.points} points`,'challenges solved',t.teal);
  return svg(compact?498:1200,compact?637:228,[leet&&`LeetCode, ${leet.All} solved`,gf&&`GeeksforGeeks, ${gf.solved} solved`,hr&&`HackerRank, ${hr.solved} solved in Problem Solving`].filter(Boolean).join('. ')||'Coding profiles',blocks);
}

export function city(data,t) {
  const days=data.calendar, count=days.reduce((a,d)=>a+d[1],0), active=days.filter(d=>d[1]), max=Math.max(1,...active.map(d=>d[1]));
  const dark=t.mode==='dark', base=dark?'#22354a':'#ccdbe9';
  const offset=new Date(days[0][0]+'T00:00:00Z').getUTCDay();
  const origin=(w,d)=>[142+w*19-d*12,257+w*1.6+d*12];
  const points=list=>list.map(([x,y])=>n(x)+','+n(y)).join(' ');
  const at=(w,d)=>origin(w,d);
  const face=(pts,c)=>path('M'+points(pts)+'Z',c);
  let b=panel(1200,522,t);
  const facts=[[count,'Commits'],[active.length,'Active days'],[active.length?max:0,'Most in a day'],[data.repositories.total,'Public projects']];
  facts.forEach(([value,name],i)=>{
    const x=40+i*295;
    if(i)b+=line(x-22,28,x-22,101,t.edge,2);
    b+=text(x,69,value,47,i?t.ink:t.teal,740)+text(x,101,name,22,t.muted,550);
  });
  b+=line(32,125,1168,125,t.edge,1.5);
  // Keep the real week and weekday of each calendar cell. Roof height encodes count.
  const cells=days.map(([date,num],i)=>({date,num,w:Math.floor((i+offset)/7),d:(i+offset)%7}));
  cells.sort((a,b)=>a.w*1.6+a.d*12-b.w*1.6-b.d*12);
  let tiles='',towers='';
  for(const {w,d,num} of cells) {
    const [x,y]=at(w,d);
    const roof=h=>[[x,y-h],[x+17.3,y+1.5-h],[x+6.8,y+12-h],[x-10.5,y+10.5-h]];
    tiles+=face(roof(0),base);
    if(!num)continue;
    const h=Math.round(12+66*Math.sqrt(num/max)), [a,u,v,z]=roof(h),bottom=roof(0);
    const c=num>=max*.85?t.gold:t.teal;
    let tower=face([v,z,bottom[3],bottom[2]],dark?'#227b87':'#26999b')+face([u,v,bottom[2],bottom[1]],dark?'#155366':'#27667e');
    tower+=many(Math.floor(h/9),i=>line(z[0]+3,z[1]+6+i*9,v[0]-3,v[1]+6+i*9,c,2,'opacity=".85"'));
    tower+=face([a,u,v,z],c);
    towers+=tower;
  }
  // Route over real commit rooftops. Insert ground landings through empty stretches.
  const roofs=cells.filter(c=>c.num).map(({w,d,num})=>{
    const [x,y]=at(w,d);
    return [n(x+3.4),n(y+6.6-Math.round(12+66*Math.sqrt(num/max)))];
  }).sort((a,b)=>a[0]-b[0]);
  const route=[];
  for(const [x,y] of roofs){
    const last=route.at(-1);
    if(!last||x-last[0]>66)route.push([x,y]);
    else if(y<last[1])route[route.length-1]=[x,y];
  }
  const stops=[];
  const ground=x=>[x,n(at((x-142+48)/19,4)[1]+6)];
  if(!route.length||route[0][0]>150)route.unshift(ground(92));
  if(route.at(-1)[0]<1015)route.push(ground(1060));
  for(const next of route) {
    if(stops.length){
      const prev=stops.at(-1),distance=next[0]-prev[0],jumps=Math.ceil(distance/200);
      for(let j=1;j<jumps;j++)stops.push(ground(n(prev[0]+distance*j/jumps)));
    }
    stops.push(next);
  }
  b+=tiles+towers+patrol(stops,1.23,32,1.1);
  let prev=-4;
  for(const {date,w} of [...cells].sort((a,b)=>a.date.localeCompare(b.date))){
    if(!date.endsWith('-01')||w-prev<3)continue;
    const [x,y]=at(w+.4,7.65);
    b+=text(n(x),n(y+19),new Date(date+'T00:00Z').toLocaleString('en-US',{month:'short',timeZone:'UTC'}),17,t.muted,600,mono+' '+center);
    prev=w;
  }
  b+=text(37,493,'My commits  /  past 365 days',22,t.ink,650)+text(1156,493,days.at(-1)[0],19,t.muted,500,right+' '+mono);
  return svg(1200,522,`${count} commits on my public repositories over ${active.length} active days.`,b);
}

const turf=['#89dfa1','#ffc776','#79c9fb','#bfadf8'];

// On narrow screens the character climbs a separate column beside the text.
function climb(rows,t,isStack) {
  const top=isStack?0:54, step=isStack?126:99;
  const stops=rows.map((_,i)=>[i%2?120:49,top+step*i+(isStack?79:66)]);
  const height=top+step*rows.length+14;
  let b=panel(520,height,t);
  if(!isStack)b+=text(22,41,'Recent pushes',26,t.ink,700);
  rows.forEach(([name,...items],i)=>{
    const [x,y]=stops[i], base=top+step*i;
    b+=ledge(x-27,y,54,22,turf[i%4]);
    if(i)b+=line(172,base,496,base,t.edge,1);
    if(isStack){
      b+=text(174,base+35,name,23,[t.teal,t.gold,t.blue,t.purple][i],700);
      b+=text(174,base+70,items.slice(0,2).join(' · '),21,t.ink,550);
      b+=text(174,base+101,items.slice(2).join(' · '),21,t.ink,550);
    }else{
      b+=text(174,base+43,name.length>22?name.slice(0,20)+'…':name,22,t.ink,630,mono);
      b+=text(174,base+75,items[0],19,t.muted,500,mono);
    }
  });
  b+=patrol(stops,1.27,18,1.15);
  return svg(520,height,(isStack?'Tools I use. ':'Recent pushes. ')+rows.map(r=>r.join(' · ')).join('. '),b);
}

export function stack(p,t,compact=false) {
  if(compact)return climb(p.stack,t,true);
  const stops=[];
  let b=panel(1200,503,t);
  const {box,c}=camera(11,14);
  for(const [i,[name,...tools]] of p.stack.entries()){
    const y=76+i*120;
    const color=[t.teal,t.gold,t.blue,t.purple][i],trim=turf[i];
    b+=text(27,y+25,name,22,color,700);
    const row=[];
    tools.forEach((tool,j)=>{
      const x=345+j*224, width=Math.max(141,tool.length*12.2+26);
      row.push([x,y]);
      const color=t.mode==='light'?'#dce7f4':'#22314a';
      const block=box(-width/2/c,0,-16,width/c,38,32,[color,trim,shade(color,-.29)])+
        box(-width/2/c,0,-16,width/c,4,32,[shade(trim,-.32),trim,shade(trim,-.44)]);
      b+=group(x,y,block);
      b+=text(x,y+31,tool,20,t.ink,600,center+' '+mono);
    });
    if(i%2)row.reverse();
    stops.push(...row);
    // Small side ledges let the pirate step around the names instead of crossing them.
    if(i<p.stack.length-1){
      const x=i%2?210:1149;
      b+=ledge(x-21,y+55,42,18,trim);
      stops.push([x,y+55]);
    }
  }
  b+=patrol(stops,1.14,26,.96);
  return svg(1200,503,p.stack.map(s=>s.join(' · ')).join('. '),b);
}

export function recent(data,t,compact=false){
  const rows=data.repositories.latest.slice(0,4);
  if(compact)return climb(rows,t,false);
  const dark=t.mode==='dark', stops=[];
  let b=panel(1200,301,t);
  b+=text(34,47,'Recent pushes',26,t.ink,720)+text(1164,47,'MY PUBLIC REPOSITORIES',17,t.muted,600,mono+' '+right);
  const pitch=1140/Math.max(1,rows.length);
  // Float the project islands at different heights, newest first.
  for(const [i,[name,date]] of rows.entries()){
    const x=30+pitch*(i+.5), y=[172,143,180,151][i], accent=turf[i];
    const label=name.length>19?name.slice(0,17)+'…':name;
    stops.push([x,y]);
    b+=group(x-83,y-41,rect(-2,0,4,36,dark?'#b6c9e0':'#536180')+
      path('M2 0H11V3H20V5H31V18H20V16H11V13H2Z',accent)+rect(-3,-3,6,6,'#fff2b8'));
    b+=ledge(x-101,y,202,25,accent);
    b+=text(x,y+59,label,22,t.ink,700,center+' '+mono)+text(x,y+88,date,19,t.muted,500,center+' '+mono);
  }
  b+=patrol(stops,1.53,42,1.18);
  return svg(1200,301,'Latest project pushes. '+rows.map(([name,date])=>name+' '+date).join(', '),b);
}
