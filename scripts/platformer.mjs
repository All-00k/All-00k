import {anim,group,many,path,rect,circle,move} from './draw.mjs';
import {runner} from './pirate.mjs';
import {camera,ledge,token,shadow} from './voxel.mjs';
import {sky,wrap} from './world.mjs';

// Like the recorded level, the cliff rises above two patrolling crabs.
// A second route of three floating stones crosses the stretch of open water.
export const route=[
  ['wait',.2],['walk',.35,84],['jump',.83,128,145,30],['walk',.28,157],
  ['strike',.34],['jump',.72,221,145,39],['jump',.75,319,139,34],
  ['jump',.65,381,112,27],['jump',.66,438,131,26],['jump',.85,517,177,30],
  ['walk',.33,550],['wait',.34],['walk',.43,499],
  ['jump',.82,438,131,26],['jump',.68,381,112,26],['jump',.68,319,139,26],
  ['jump',.86,216,145,35],['jump',.81,125,145,44],['jump',.82,68,177,28],
  ['walk',.26,44]
];
export const duration=Number(route.reduce((sum,a)=>sum+a[1],0).toFixed(3));

function crab(second=false){
  const {box}=camera(24,19);
  const c='#fb6435',d='#c53533';
  let s=shadow(0,0,17,3,.42);
  for(const dir of [-1,1]) {
    const claw=box(8,-14,0,5,6,4,d)+box(11,-20,-2,7,7,6,c)+
      box(11,-23,-2,2,4,6,'#ff9137')+box(16,-23,-2,2,4,6,'#ff9137');
    const feet=box(4,-4,-4,6,4,5,d);
    s+=`<g transform="scale(${dir} 1)">${move('0 0;0 -2;0 0',.34,feet,dir===1?'begin="-.17s"':'')}
      <g><animateTransform attributeName="transform" type="rotate" values="-8 8 -9;14 8 -9;-8 8 -9" dur=".75s" repeatCount="indefinite"/>${claw}</g></g>`;
  }
  const shell=box(-10,-15,-5,20,12,10,c)+box(-9,-8,-5.4,18,5,9,'#444477')+
    box(-3,-8,-6,5,4,1,'#ffcd57')+box(-6,-11,-5.3,12,2,1,'#a8302c');
  const eyes=many(2,i=>{
    const x=-6+8*i;
    return box(x,-20,-3,4,6,4,'#ffbd6e')+box(x,-21,-4,4,5,3,'#fff9df')+box(x,-20,-4.7,2.4,3,1,'#231d42');
  });
  s+=move('0 0;0 1;0 0',.68,shell+eyes);
  if(second)return move('258 177;305 177;258 177',2.3,group(0,0,s,.93));
  // The sword strike and knockback share the route clock.
  const stops=[[0,189,145],[.85,211,145],[1.77,194,145],[1.89,216,130],[2.04,215,145],[2.55,182,145],[4,138,145],[5.7,206,145],[7.15,130,145],[8.55,181,145],[9.4,169,145],[10.1,188,145],[duration,189,145]];
  return move(stops.map(a=>a.slice(1).join(' ')).join(';'),duration,s,`keyTimes="${stops.map(a=>a[0]/duration).join(';')}"`);
}

export function jump(){
  let b=sky('jump');
  for(const [x,y,w,depth,solid] of [[-9,177,132,58,true],[103,145,134,94,true],[228,177,103,59,true],
      [297,139,44,27,false],[359,112,44,27,false],[416,131,44,27,false],[473,177,131,61,true]])
    b+=ledge(x,y,w,depth,'#a0e35f',solid,'#555279');
  b+=token(319,116,1,.2,route)+token(381,89,1,.55,route)+token(438,108,1,.9,route);
  b+=crab(true)+crab();
  b+=runner([44,177],route,1.32);
  const flash=path('M0 -15 3 -4 15 -7 6 0 13 8 2 4-3 15-4 4-15 7-7 -1-11 -9-2 -4Z','#fff3a9');
  b+=group(187,130,`<g opacity="0" class="motion">${anim('opacity','0;0;1;0;0',duration,`keyTimes="0;${1.77/duration};${1.8/duration};${1.93/duration};1"`)}${flash}</g>`);
  // Health and power meters in the upper left corner of the game.
  b+=rect(11,10,107,11,'#311b32',2,'stroke="#d89667" stroke-width="1.5"')+rect(21,13,94,5,'#fc4141');
  b+=rect(20,25,72,6,'#352239',1,'stroke="#b87a58" stroke-width="1.3"');
  b+=circle(18,16,10,'#693741','stroke="#dd9266" stroke-width="2"')+circle(18,16,6.5,'#e74d49')+rect(18,11,4,3,'#ffb55e');
  b+=path('M24 23H30L28 27H33L26 35V30H22Z','#ffeb8b','#392334',1.1);
  return wrap(b);
}
