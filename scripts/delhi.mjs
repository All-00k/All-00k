import {runner,ledge} from './pirate.mjs';
import {svg,random,rect,circle,grad,many,move,anim,group,text,line,path,mono,center} from './draw.mjs';

function gate() {
  const stone='#f6b073', edge='#bc6052', shade='#83455a';
  // The arch, recessed archway, cornices, shallow bowl and central frieze.
  let s=path('M0 178V48H12V29H23V13H103V29H114V48H126V178H91V122A28 28 0 0 0 35 122V178Z',shade);
  s+=path('M0 178V48H12V29H23V13H95V29H106V48H118V178H90V112A31 31 0 0 0 28 112V178Z',stone);
  s+=path('M31 178V113A28 28 0 0 1 87 113V178','none',edge,5);
  s+=path('M19 164V109A40 40 0 0 1 99 109V164','none','#d47b59',2);
  s+=path('M39 1H79Q76 9 66 10V14H52V10Q42 9 39 1','#ffbd83');
  for(const [y,x,w] of [[14,19,80],[28,8,102],[45,-4,126],[56,-2,122],[64,1,116]]) {
    s+=rect(x,y,w+7,5,shade)+rect(x,y-2,w,4,'#ffce87')+rect(x,y+2,w,2,edge);
  }
  for(const x of [0,90]) {
    s+=rect(x,115,28,59,'#f8a96b')+rect(x,115,5,59,'#ffcb7f');
    s+=rect(x+9,128,10,27,'#d57855',1)+rect(x+11,130,6,23,'#ed925d');
    for (const y of [108,164,173]) s+=rect(x-3,y,34,6,edge)+rect(x-3,y,34,2,'#ffd193');
    s+=circle(x+14,84,7,edge)+circle(x+14,84,4,'#f4a36c');
  }
  s+=text(59,43,'INDIA',11,shade,800,center+' letter-spacing="2"');
  return s;
}

function minar() {
  let b=path('M0 174 12 10H19L33 174Z','#995364')+path('M0 174 12 10H15L17 174Z','#e88461');
  for(const [x,y] of [[9,22],[7,47],[5,78],[2,117]]) b+=path(`M${x-2} ${y}H${34-x}l-4 6H${x+2}Z`,'#823f55')+rect(x-2,y,36-x*2,2,'#ffb36b');
  return b+rect(10,6,11,6,'#93485a')+line(15,6,15,0,'#783449',2);
}
export function hero(p,t) {
  const rand=random(), dark=t.mode==='dark';
  const bg=dark?'#0c172a':'#f0f7ff', ink=dark?'#f7f9ff':'#0d2442', muted=dark?'#cad9ef':'#294365';
  const coast=dark?'#10203a':'#426285';
  let b=`<defs><clipPath id="frame">${rect(0,0,1200,380,'white',24)}</clipPath>
  ${grad('sky',dark?['#101d3b','#394076','#c16b79','#ffa16e']:['#8fbff4','#fed1b0','#ff9a72','#ffd59c'])}
  ${grad('sun',['#fff1ac','#ffb252','#ff7165'])}
  <linearGradient id="veil"><stop offset="0" stop-color="${bg}"/><stop offset=".35" stop-color="${bg}" stop-opacity=".98"/><stop offset=".49" stop-color="${bg}" stop-opacity=".90"/><stop offset=".65" stop-color="${bg}" stop-opacity=".18"/><stop offset=".84" stop-color="${bg}" stop-opacity="0"/></linearGradient>
  <radialGradient id="haze"><stop stop-color="#ff9e4e" stop-opacity=".85"/><stop offset="1" stop-color="#fa8870" stop-opacity="0"/></radialGradient>
  </defs><g clip-path="url(#frame)">`;
  b+=rect(0,0,1200,380,'url(#sky)');
  if(dark) b+=many(90,()=>circle(550+rand()*650,rand()*170,(.35+rand()).toFixed(2),'#fff9e4',`opacity="${rand().toFixed(2)}"`));
  b+=circle(954,181,195,'url(#haze)')+circle(954,181,104,'url(#sun)');
  b+=many(7,i=>rect(839,171+i*13,230,i*.8+.9,dark?'#df7776':'#ffa479',2,`opacity=".52"`));
  b+=move('0 0;32 -2;0 0',19,many(17,()=>rect(640+rand()*560,34+rand()*172,20+rand()*106,1+rand()*3,'#ffcfb0',2,'opacity=".28"')));
  const birds= [[733,91,1],[760,82,.64],[786,99,.8],[811,88,.45],[744,112,.44]].map(([x,y,s])=>group(x,y,path('M0 0Q8 -1 11 5Q14 -2 22 -2','none',coast,2.5),s)).join('');
  b+=move('0 0;26 -7;0 0',9,birds);
  function skyline(y,max,color,lights) {
    let out='',x=390;
    while(x<1200){
      const width=12+Math.floor(rand()*40), height=12+Math.floor(rand()*max);
      out+=rect(x,y-height,width,height+110,color);
      if(rand()>.5) out+=rect(x+width/3,y-height-6,width/3,7,color);
      if(rand()>.72) out+=line(x+width/2,y-height,x+width/2,y-height-19,color,1.5);
      if(lights) for(let v=5;v<height;v+=9) for(let z=5;z<width-5;z+=8)
        if(rand()>.53)out+=rect(x+z,y-height+v,3,4,rand()>.5?'#ffd783':'#ff9866',0,`opacity="${(rand()*.65+.2).toFixed(1)}"`);
      x+=width-1;
    }
    return out;
  }
  b+=skyline(271,79,dark?'#805376':'#e08470',false);
  b+=group(740,120,minar(),.9)+skyline(292,57,dark?'#4c4268':'#a65e64',true);
  b+=group(919,103,gate(),1.1);
  // Low domes at the edge of the skyline.
  for(const x of [1098,1152]) b+=path(`M${x-23} 270V236Q${x-24} 218 ${x} 208Q${x+25} 219 ${x+23} 236V270Z`,'#463657')+line(x,212,x,198,'#463657',2);
  b+=skyline(315,37,dark?'#232e4f':'#724862',true);
  for(let i=0;i<46;i++) b+=circle(580+rand()*640,303+rand()*14,Math.round(8+rand()*18),coast);
  b+=rect(0,311,1200,70,coast);
  b+=rect(0,0,1200,380,'url(#veil)');
  // Rooftops and two suspended grass blocks across the Delhi skyline.
  for(const [x,y,w,h] of [[488,335,170,55],[728,273,78,39],[866,325,132,65],[1040,253,72,39],[1131,313,88,77]]){
    b+=ledge(x,y,w,h,'#92dba1',h>40);
  }
  const rooftops=[
    ['wait',.23],['walk',.39,628],['jump',.82,766,273,54],['wait',.13],
    ['jump',.87,889,325,51],['walk',.36,964],['jump',.85,1076,253,48],
    ['jump',.74,1163,313,47],['wait',.48],
    ['jump',.76,1076,253,48],['jump',.88,965,325,50],
    ['walk',.38,886],['jump',.84,767,273,52],['jump',.8,626,335,48],
    ['walk',.4,548],['wait',.21]
  ];
  b+=runner([548,335],rooftops,2.05);
  b+=group(57,288,path('M9 0A9 9 0 0 1 18 9Q18 15 9 25Q0 15 0 9A9 9 0 0 1 9 0Z',t.teal)+circle(9,9,3.6,bg));
  b+=text(88,309,p.location,23,muted,500);
  b+=group(54,68,path('M12 0 1 10 12 20M35 0 46 10 35 20M27-4 19 24','none',t.teal,4));
  b+=text(118,86,'@'+p.github,25,t.teal,700,mono);
  const sz=Math.min(74,Math.floor(1180/p.name.length));
  b+=text(52,181,p.name,sz,ink,800,'letter-spacing="-3"');
  b+=text(56,236,p.tagline,32,muted,500);
  return svg(1200,380,p.name+' (@'+p.github+') · '+p.location+'. '+p.tagline,b+'</g>');
}
