import {readFileSync} from 'node:fs';
import {anim,circle,center,grad,group,line,many,move,n,path,rect,right,text} from './draw.mjs';
import {camera} from './voxel.mjs';
import {sky,wrap} from './world.mjs';

// The original public avatar is bundled with the card for offline rendering.
// Percent-encode the bytes for the data URL. Base64 can accidentally contain
// the string "NaN", which the profile validator treats as an invalid coordinate.
const png=readFileSync(new URL('../assets/arena-player.png',import.meta.url));
const pfp=Array.from(png,b=>'%'+b.toString(16).padStart(2,'0')).join('');
const ivory='#fff9ed', teal='#54f2dc', gold='#ffca53', ink='#10132c';
const period=10.8;
// Illustrative race times, independent of either player's real submissions.
const phase=owner=>owner?{check:5.24,win:7.05}:{check:5.78,win:8.44};
const keys=times=>'keyTimes="'+times.map(t=>+(t/period).toFixed(6)).join(';')+'"';
const fade=(times,values)=>anim('opacity',values.join(';'),period,keys(times));
const between=(a,b,body)=>`<g opacity="0">${fade([0,a-.08,a,b,b+.08,period],[0,0,1,1,0,0])}${body}</g>`;
const codeMark=c=>path('M-6-6 -12 0 -6 6M6-6 12 0 6 6M2-9 -2 9','none',c,2.6);

// Low, high and intermediate terrain columns use the same water level rule
// as the example challenge. All of the bars and the water are drawn locally.
function puzzle(){
  let s=rect(159,10,266,144,'#303260',14,'stroke="#a09df1" stroke-width="1.4"')+
    rect(162,13,260,136,'url(#screen)',12,'stroke="#111229" stroke-width="2"');
  const logo=path('M5-11 -7 1Q-9 4-5 7L-2 10Q2 13 7 8','none',ivory,3.3)+
    path('M-6 0Q-1-9 6-4','none','#ffad31',3.3)+line(-.5,3,9,3,'#bcc7da',3);
  s+=group(210,34,logo,.92)+text(228,40,'LeetCode',19,ivory,700)+
    rect(324,22,64,24,'#522438',12)+text(356,39.6,'Hard',16,'#ff8a9e',700,center);
  s+=text(292,68,'42. Trapping Rain Water',19,'#f1f4ff',720,center+' letter-spacing="-.35"');
  // At each column the lower of the two outer walls sets the water level.
  const heights=[5,2,1,3,1,4,6,2,1,3,2];
  const floor=137, unit=8, dx=18, x0=192;
  const {box}=camera(21,16);
  s+=line(182,139,402,139,'#444a7c',1.6);
  const rain=many(16,i=>{
    const x=193+(i*37)%198;
    const drop=path(`M${x} 0l-1.6 5`,'none','#8eefff',1.7);
    return move('0 76;0 130',.64+i%3*.12,drop,`begin="-${n((i*.27)%1)}s"`);
  });
  s+=between(.28,5.9,`<g opacity=".64">${rain}</g>`);
  for(const [i,h] of heights.entries()){
    const x=x0+i*dx;
    const surface=Math.min(Math.max(...heights.slice(0,i+1)),Math.max(...heights.slice(i)));
    s+=group(x,floor,box(0,-unit*h,0,16,unit*h,7,['#888acb','#d2d9ff','#555b92']));
    for(let y=h;y<surface;y++){
      const t=1.12+y*.77+(i%5)*.23;
      const block=group(x,floor,box(0,-unit*(y+1),0,16,unit,7,['#1bb7ef','#79f3ff','#1074bd']));
      s+=`<g opacity="0">${fade([0,t,t+.25,10.26,10.67,period],[0,0,1,1,0,0])}${block}</g>`;
    }
  }
  return s;
}

function pirate(){
  const {box:B,decal:F}=camera(-24,16);
  const black='#1b1831';
  // Gold-edged captain's hat, skull, red bandanna and eye patch.
  return B(-13,1,2,9,3,2,'#ef4135')+B(-12,4,1,7,3,3,'#ae2741')+
    B(-8,-2,-4,15,12,10,'#73333d')+B(-7,0,-6,15,10,10,'#ffac65')+
    B(-8,2,-5.5,2,4,2,'#b65440')+B(-7,7,-6.3,15,4,8,'#77333b')+
    B(-5,10,-5.7,10,2,6,'#50253a')+B(0,7.5,-6.7,5,1.65,1,ivory)+
    B(-5,.4,-6.6,5.5,5.5,1,black)+B(4,1.7,-6.7,1.9,3.4,1,black)+
    F(0,0,-7,line(-5,1,5,-1,black,1.3)+rect(4.2,2,.85,.85,'white'))+
    B(1,4.6,-7.3,2.4,2,2,'#f28b50')+B(-9,-3,-6,18,3.6,11,'#ff4636')+
    B(-9,-11,-5,18,8,11,'#574886')+B(-7,-13,-4,14,3,9,'#7866ad')+
    B(-12,-6,-7,24,4,13,'#3e365f')+B(-12,-6.7,-7,24,1.5,13,gold)+
    B(-12,-9,-7,3,3,12,'#584489')+B(9,-9,-7,3,3,12,'#584489')+
    B(-12,-9.6,-7,3,1,12,gold)+B(9,-9.6,-7,3,1,12,gold)+
    B(-6,-12,-7.4,12,8,3,'#493969')+
    F(0,-11,-7.5,path('M-3 0H3L4 1V4H2V6H-2V4H-4V1Z',ivory)+rect(-2.9,1.6,2,2,black)+rect(1,1.6,2,2,black)+rect(-.4,4,.8,1.2,black));
}

// Both friends lean toward their keyboards. Mirror the desk on the right,
// keeping the actual profile picture in its original orientation.
function player(owner){
  const c=owner?gold:teal, cloth=owner?'#d68a22':'#db3c3c';
  const {box:B}=camera(-24,18);
  let desk=rect(0,0,166,12,'#292b53',2)+path('M0 0 0 -9H145L166 0Z','#65598f')+rect(0,1,166,3,c);
  const chair=rect(10,-84,54,91,'#151931',10,'stroke="#333456" stroke-width="3"')+
    rect(13,-72,6,56,c,3);
  let torso=group(55,-46,B(-26,0,-10,52,46,22,cloth)+B(-23,0,-11,44,36,3,owner?'#ffc139':'#c73437'));
  torso+=owner?path('M48-45 58-38 67-45M56-38V-23M61-38V-25','none',ink,2.6):
    path('M47-45 57-30 67-45Z',ivory)+circle(57,-24,2.2,gold);
  // A thin rim picks up the player's color against the night sky.
  let head=group(58,-80,pirate(),3.49);
  if(owner){
    head=circle(58,-86,46,ink)+circle(58,-86,43.4,gold)+
      `<g transform="translate(58 -86) scale(-1 1)" clip-path="url(#face)">
        <use href="#profile-pic"/></g>`;
  }
  const {check,win}=phase(owner);
  const nod=move('0 0;1 2;0 0;1 2;0 0;0 -7;0 1;0 0;0 0',period,head,
    keys([0,1.2,2.45,3.52,win-.16,win+.08,win+.32,win+.55,period]));
  const board=path('M64-13H118L141-5H85Z','#b5bbdd')+rect(82,-6,59,4,'#484772');
  const typing=[0,1].map(i=>{
    const hand=group(61+i*21,-17,B(-17,-13,-5,24,13,9,cloth)+B(4,-10,-6,13,10,10,owner?'#594537':'#ffc080'));
    const cycle=owner ? .32 : .39;
    const times=[0], poses=['0 0'];
    for(let t=.08+i*.14;t<check-.23;t+=cycle){
      times.push(t,t+.11,t+.18);
      poses.push('0 -3','0 1','0 0');
    }
    return move(poses.join(';')+';0 0',period,hand,keys([...times,period]));
  }).join('');
  const laptop=path('M95-5 106-52 163-46 150-2Z','#353b65','#191e3a',3)+
    path('M95-5 106-52 163-46 150-2Z','url(#laptop)')+path('M95-5 106-52 163-46','none','#aab7e4',1.9)+
    group(128,-27,codeMark(c),.88)+rect(82,-5,69,3,'#96a2ce',1);
  const cheers=group(129,-101,rect(-22,-14,45,28,ivory,8)+path('M-13 10 -16 20 -3 12Z',ivory)+
    (owner?path('M0 8 -11-3 -11-7 -6-10 -2-9 0-6 3-9 8-10 11-6 11-2Z','#f34e6b'):
      text(0,5,'GG!',15,ink,900,center)));
  let body=chair+torso+desk+board+typing+laptop+nod+between(owner?8.87:8.51,10.32,cheers);
  return `<g transform="translate(${owner?584:0} 151) scale(${owner?-1:1} 1)">${body}</g>`;
}

function standings(owner){
  const c=owner?gold:teal, {check,win}=phase(owner);
  const x=owner?335:21, w=228;
  const steps=owner?[0,1.24,1.85,2.41,3.44,3.92,4.8,5.47,6.29,win]:
    [0,.78,1.6,2.12,3.76,4.38,5.54,6.22,7.67,win];
  let s=text(x,188,owner?'All-00k':'Pirate',20,c,760);
  const label=(str,color)=>text(x+w,187,str,16.5,color,650,right);
  s+=`<g>${fade([0,check-.1,check,10.42,10.56,period],[1,1,0,0,1,1])}${label('Coding…','#d7dbf9')}</g>`;
  s+=between(check+.06,win-.13,label('Testing…','#d7dbf9'));
  s+=between(win,10.36,label('Accepted','#64f2b5')+path(`M${x+w-92} 181l4 4 8-10`,'none','#64f2b5',2.5));
  for(const [i,t] of steps.entries()){
    const left=x+i*23;
    s+=rect(left,198,20.5,8,'#333854',2);
    const bar=rect(left,198,20.5,8,c,2)+rect(left,198,20.5,2,'#fff',1,'opacity=".36"');
    s+=i?between(t,10.37,bar):bar;
  }
  return s;
}

export function arena(){
  let s=sky('arena')+rect(0,0,584,224,'#161338',0,'opacity=".23"');
  s+=`<defs>${grad('screen',['#202541','#101429'])}${grad('laptop',['#636e9d','#282d4d'])}
    <clipPath id="face">${circle(0,0,41.5,'white')}</clipPath></defs>`;
  s+=puzzle()+player(false)+player(true);
  s+=rect(0,159,584,65,'#10132a')+line(0,159,584,159,'#424973',1.8);
  s+=standings(false)+standings(true);
  const vs=path('M0-28 26-14 26 13 0 28 -26 13 -26-14Z','#282849','#7578a6',1.7)+
    text(0,7,'VS',20,ivory,900,center+' font-style="italic"');
  const trophy=path('M-11-11H-18Q-18 2-8 2M11-11H18Q18 2 8 2','none',gold,3.5)+
    path('M-12-15H12Q12 0 3 5V10H9V14H-9V10H-3V5Q-12 0-12-15Z',gold)+
    path('M-10-12H-6L-3-1Q-9-3-10-12Z','#fff2b7')+path('M23-7 31 0 23 7Z',gold);
  s+=group(292,187,`<g>${fade([0,6.93,7.04,10.36,10.51,period],[1,1,0,0,1,1])}${vs}</g>`+
    between(7.1,10.34,trophy));
  // The still frame uses the same composition and image, without moving parts.
  const still=s.replace(/<animate(?:Transform)?\b[^>]*\/>/g,'').replaceAll('id="','id="rest-').replaceAll('url(#','url(#rest-');
  return wrap(`<defs><image id="profile-pic" href="data:image/png,${pfp}" x="-41.5" y="-41.5" width="83" height="83"/></defs>
    <style>.arenaStill{display:none}@media(prefers-reduced-motion:reduce){.arenaStill{display:inline}}</style>
    <g class="motion">${s}</g><g class="arenaStill">${still}</g>`);
}
