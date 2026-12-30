import {arena} from './arena.mjs';
import {jump} from './platformer.mjs';
import {air} from './air.mjs';
import {svg,group,text,path,line,rect,circle,move,anim,many,grad,panel,arrow,center,mono,n} from './draw.mjs';
import {camera} from './voxel.mjs';
import {form} from './jaff.mjs';

const white='#fff8e3', ink='#1c1c46';
// Discord voice channels. The user and the bot travel on the same clock,
// with the bot staying in the old channel briefly after each switch.
function voice(){
  const bg='#202128',muted='#abafbe',light='#f6f7ff',green='#57e69e';
  const rooms=['General','Gaming','Study'], route=[0,1,2,1,0], step=2.7, duration=step*(route.length-1);
  const centerY=i=>72+i*56;
  const time=sec=>+((sec/duration).toFixed(6));
  const timing=list=>`keyTimes="${list.map(([t])=>time(t)).join(';')}"`;
  const play=(events)=>anim('opacity',events.map(e=>e[1]).join(';'),duration,timing(events));
  const transitions=route.slice(1).map((next,i)=>({at:1.44+i*step,from:route[i],next}));
  function member(id,delay,body) {
    const points=[[0,route[0]]];
    for(const {at,from,next} of transitions)points.push([at+delay,from],[at+delay+.38,next]);
    points.push([duration,route.at(-1)]);
    const keys=points.map(([,room])=>'0 '+centerY(room)).join(';');
    const ease=points.slice(1).map((_,i)=>i%2?'.26 .02 .18 1':'0 0 1 1').join(';');
    return `<g id="${id}">${move(keys,duration,body,timing(points)+` calcMode="spline" keySplines="${ease}"`)}</g>`;
  }
  const discord=path('M-17-11Q-12-15-6-15L-5-12Q0-13 5-12L6-15Q12-15 17-11Q23-1 22 9Q17 13 11 15L8 11Q12 10 14 8L13 7Q0 14-13 7L-14 8Q-12 10-8 11L-11 15Q-17 13-22 9Q-23-1-17-11Z','#fff')+
    circle(-7.4,0,3.8,'#5865f2')+circle(7.4,0,3.8,'#5865f2');
  const speaker=color=>path('M-13-5H-8L-1-11V11L-8 5H-13Z',color)+
    path('M4-5Q9 0 4 5M8-9Q17 0 8 9','none',color,2.4);
  const face=camera(-23,16).box;
  // A close crop of the pirate, with his bandanna, skull and gold-trimmed hat.
  const portrait=face(-9,6,-4,18,7,10,'#c73b40')+face(-9,-4,-4,17,13,10,'#742f3e')+
    face(-7,-3,-6,15,11,10,'#ffab68')+face(-6,6,-6,13,4,8,'#803534')+
    face(-8,-1,-6.4,2,5,2,'#ad413b')+face(-5,-2,-6.5,6,6,1,'#201e35')+
    face(4,-1,-6.5,2,3.5,1,'#241d30')+face(0,6,-6.7,5,1.7,1,'#fff6da')+
    face(-9,-5,-6,18,3.5,11,'#f44636')+face(-9,-12,-5,18,7,10,'#564389')+
    face(-12,-8,-7,24,4,13,'#3f355f')+face(-12,-9,-7,24,1.4,13,'#ffc654')+
    face(-6,-13,-7.5,12,8,3,'#493868')+
    group(2,-11,path('M-3-1H3V3H1.8V4.5H-1.8V3H-3Z',white)+rect(-2.2,.3,1.6,1.6,ink)+rect(.6,.3,1.6,1.6,ink));
  const pirate=circle(0,0,21,'#151622')+circle(0,0,19.3,'url(#sunset)')+
    `<g clip-path="url(#portrait)">${group(0,2.6,portrait,1.22)}</g>`+
    circle(14,14,5.1,green,`stroke="${bg}" stroke-width="2"`);
  const robot=circle(0,0,18.5,'url(#blurple)')+line(0,-8,0,-13,light,2.2)+circle(0,-13,2.1,green)+
    rect(-14,-3,28,9,'#babfff',3)+rect(-11.5,-8,23,19,light,5)+rect(-9,-5,18,12,'#292553',4)+
    group(0,1,`<g><animateTransform attributeName="transform" type="scale" values="1 1;1 1;1 .1;1 1;1 1" keyTimes="0;.72;.75;.78;1" dur="2.7s" repeatCount="indefinite"/>${rect(-5,-2.6,3.4,5.2,green,1.5)}${rect(1.6,-2.6,3.4,5.2,green,1.5)}</g>`);
  let b=`<defs>
    ${grad('sunset',['#ffba4d','#f5794e','#ad4760'])}
    ${grad('blurple',['#929cfe','#5865f2','#4946bc'])}
    ${grad('active',['#474c91','#3a4071','#333756'],'x2="1" y2="0"')}
    <clipPath id="portrait">${circle(0,0,19,'white')}</clipPath>
  </defs>`;
  b+=rect(0,0,584,224,bg)+rect(0,0,584,44,'#191a21')+
    rect(17,7,33,30,'#5865f2',10)+group(33.5,22,discord,.56)+
    text(62,28,'VOICE CHANNELS',15,'#d4d6e2',750,'letter-spacing="1"')+
    path('M218 19l5 5 5-5','none',muted,2.2);
  b+=many(4,i=>rect(399+i*5,26-i*3.5,3.3,4+i*3.5,green,1))+
    text(426,28,'Voice Connected',16.2,green,650);
  for(const [i,room] of rooms.entries()){
    const y=centerY(i);
    const lightUp=[[0,Number(i===0)]];
    for(const {at,from,next} of transitions)lightUp.push([at+.04,Number(i===from)],[at+.27,Number(i===next)]);
    lightUp.push([duration,Number(i===0)]);
    const label=color=>group(36,0,speaker(color),.86)+text(61,7,room,20,color,650);
    b+=group(0,y,label(muted)+`<g class="motion" id="channel-${i}" opacity="${lightUp[0][1]}">${play(lightUp)}
      ${rect(10,-25,564,50,'url(#active)',10)}${rect(10,-14,4,28,'#939cff',2)}
      ${label(light)}</g>`);
  }
  b+=`<g class="still">${rect(10,47,564,50,'url(#active)',10)}${group(36,72,speaker(light),.86)}${text(61,79,rooms[0],20,light,650)}</g>`;
  const speaking=[[0,1]];
  for(const {at} of transitions)speaking.push([at-.4,1],[at-.2,0],[at+1.14,0],[at+1.24,1]);
  speaking.push([duration,1]);
  const wave=many(4,i=>group(534+i*6,0,`<g><animateTransform attributeName="transform" type="scale" values="1 .32;1 1;1 .45;1 .78;1 .32" dur=".62s" begin="-${i*.11}s" repeatCount="indefinite"/>${rect(-1.8,-(i===1||i===2?12:8),3.6,i===1||i===2?24:16,green,1.8)}</g>`));
  const user=group(203,0,pirate)+text(232,6.5,'All-00k',18.5,light,650);
  const bot=group(340,0,robot)+text(370,6.5,'who_joined',18,light,650)+rect(474,-10,43,20,'#5865f2',5)+
    text(495.5,4.6,'BOT',13,'white',750,center);
  const sound=`<g id="speaking">${play(speaking)}${circle(340,0,21,'none',`stroke="${green}" stroke-width="2.75"`)}${wave}</g>`;
  return b+`<style>.still{display:none}@media(prefers-reduced-motion:reduce){.still{display:inline}.moving{display:none}}</style>
    <g class="moving">${member('pirate-user',0,user)}${member('who-joined-bot',.76,bot+sound)}</g>
    <g class="still">${group(0,centerY(0),user+bot.replace(/<animateTransform[^>]+\/>/g,''))}</g>`;
}

const art={arena,air,voice,jump,form};

export function project(p,t,wide=false) {
  const label=p.name+' — '+p.copy.join(' ')+' '+p.tools;
  const w=wide?1200:584,h=wide?264:408;
  const left=wide?637:26,base=wide?82:271;
  let b=panel(w,h,t);
  const frame=wide?rect(20,20,584,224,'white',14):rect(1,1,582,h-2,'white',19);
  b+=`<defs><clipPath id="top">${frame}</clipPath></defs><g clip-path="url(#top)">${group(wide?20:0,wide?20:0,art[p.id]())}</g>`;
  b+=text(left,base,p.name,33,t.ink,750,'letter-spacing="-.8"')+arrow(w-38,base-10,t.muted);
  b+=text(left,base+32,p.tools,wide?20:18.5,t.teal,650,mono);
  b+=p.copy.map((row,i)=>text(left,base+73+29*i,row,24,t.muted,450)).join('');
  return svg(w,h,label,b);
}
