import {group,n,path,rect,circle} from './draw.mjs';
import {camera,shadow} from './voxel.mjs';
export {ledge} from './voxel.mjs';

// Separate solid parts keep the hat, boots and sword legible even at avatar size.
const {box:B,decal:F}=camera(-25,15);
const black='#191730', plum='#40365f',violet='#67559e', red='#ec4235', gold='#ffbf42',skin='#ffae68';
const head=(
  // Scarf tails, hair, face and eye patch.
  B(-12,11,1,7,2,2,red)+B(-13,14,1,5,2,2,'#b62a3b')+
  B(-7,7,-3,13,10,8,'#803844')+B(-6,9,-5,13,8,8,skin)+
  B(-7,11,-4,2,3,3,'#ef8151')+B(-6,15,-5.25,13,3,7,'#7c3634')+
  B(-4,16.6,-5.6,9,2,4,'#512839')+B(0,15,-5.8,5,1.5,1,'#fff3d8')+
  B(-6,10,-5.1,2,4,1,'#aa4538')+B(-4,10,-5.6,5,4.9,1,black)+
  F(0,0,-5.9,path('M-5 11L1 11 5 8','none',black,1.4)+rect(3.7,10.7,1.65,3.2,black)+rect(4,10.9,.85,.85,'#fff'))+
  B(.7,13,-6.5,2.3,1.8,2,'#f58a53')+
  B(-7,7,-5.8,15,3,10,red)+B(-8,9,-4,3,3,2,'#db3031')+
  // The curled brim wraps around a two-tier captain's hat.
  B(-8,0,-5,16,8,10,plum)+B(-6,-1,-4,12,3,8,violet)+
  B(-11,4,-6,22,4,12,plum)+B(-11,4,-6.2,22,1,12,gold)+
  B(-11,2,-6,3,4,11,violet)+B(8,2,-6,3,4,11,violet)+
  B(-11.2,1,-6,3.4,1.4,11,gold)+B(7.8,1,-6,3.4,1.4,11,gold)+
  B(-6,-1,-6.4,12,8,1.8,'#45396e')+B(-4,-2,-6.4,8,1.2,1.8,violet)+
  F(0,0,-6.6,path('M-3 0H3L4 1V4H2V6H-2V4H-4V1Z','#fff8de')+rect(-2.9,1.6,2,2,black)+rect(1,1.6,2,2,black)+rect(-.4,4,.8,1.2,black))
);
const coat=B(-5,4,-3,10,4,6,'#303758')+B(-6,0,-4,12,6,8,'#be2639')+
  B(-3,0,-4.4,6,4,1,'#fff2ca')+B(-6,3.8,-4.7,12,1.9,8,black)+B(-1.6,3.6,-5.2,3,2.4,1,gold)+
  B(-7,0,-3,2.6,4,6,red)+B(5.5,0,-3,2.5,4,6,red);
const boot=B(.3,-.3,0,4,3,4,black)+B(0,1.8,-1,6.2,2.9,5,'#753636')+B(0,4,-1,6.3,1.1,5,black)+B(0,.8,-.5,4.4,1,4,'#ec883a');
const fist=B(-.6,-.7,.5,4,3.4,4,'#be2639')+B(0,0,-1,4,3.6,4,skin);
const blade=B(0,1,0,4.4,4.2,4,skin)+B(3.2,-1,-1,2,8,3,gold)+
  path('M5 2H13L18-1L16 3L13 5H5Z','#8dbee3','#313054',.8)+
  path('M5 2H13L18-1L15 3H5Z','#fffde8')+circle(4.4,5.3,1.6,'#ffad21');

function definitions() {
  const parts={head,coat,blade,boot,fist};
  return '<defs>'+Object.entries(parts).map(([key,body])=>`<g id="p-${key}">${body}</g>`).join('')+'</defs>';
}
const use=(id,x,y,angle=0)=>`<use href="#p-${id}" transform="translate(${x} ${y}) rotate(${angle})"/>`;

function pose(state) {
  // Distinct leg, hand and cutlass positions for the ascent, apex and landing.
  const poses={
    stand:[0,-7,-5,2,-5,-1], breathe:[1,-7,-5,2,-5,-3],
    ready:[3,-9,-5,4,-5,-14], run:[-1,-10,-7,3,-5,-8],
    step:[0,-4,-5,0,-8,2], rise:[-2,-10,-8,2,-5,-66],
    float:[-1,-10,-5,4,-8,-12], fall:[0,-7,-8,3,-5,13],
    land:[3,-9,-5,4,-5,10], swing:[0,-8,-5,3,-5,-52],
    slash:[1,-9,-5,4,-5,0], recover:[2,-9,-5,4,-5,23]
  };
  const [dy,lx,ly,rx,ry,angle]=poses[state];
  const thrust=state==='slash'?5:state==='recover'?2:0;
  const up=state==='rise'||state==='swing';
  const lean=thrust||state==='run'?2:0;
  let s=['rise','float','fall'].includes(state)?'':shadow(0,0,11,2.85,.36);
  s+=use('boot',lx,ly)+use('boot',rx,ry);
  s+=use('coat',lean,-12+dy)+use('head',lean,-29+dy);
  s+=use('fist',state==='rise'?-13:-10,-11+dy);
  s+=use('blade',up?9:6+thrust,up?-10:-13+dy,angle);
  if(state==='slash')s+=path('M20 -28Q32 -17 29 -6L27 -12Q28 -20 20 -28','#fff9c3');
  if(state==='land')s+=path('M-18 -2h5v2h-5ZM-14 -5h2v2h-2ZM13 -3h4v2h-4ZM19 -5h2v2h-2Z','#ffe9c1');
  return s;
}

// Equal gravity on both sides of the apex, even when ledges differ in height.
export function sampleJump(x,y,tx,ty,clearance,u) {
  const peak=Math.min(y,ty)-clearance;
  const a=Math.sqrt(y-peak), b=Math.sqrt(ty-peak);
  return [n(x+(tx-x)*u), n(peak+((a+b)*u-a)**2)];
}

const time=t=>Number(t.toFixed(6));
function discrete(key,events,period,transform=false){
  const keys=events.map(([t])=>time(t/period)).join(';');
  const values=events.map(([,v])=>v).join(';');
  const tag=transform?'animateTransform attributeName="transform" type="scale"':`animate attributeName="${key}"`;
  return `<${tag} values="${values}" keyTimes="${keys}" dur="${period}s" calcMode="discrete" repeatCount="indefinite"/>`;
}

// One shared route clock drives position, facing, and sprite frames.
export function runner(start,actions,size=1) {
  const first=actions.find(([action])=>action==='jump'||action==='walk');
  let [x,y]=start, clock=0, facing=first?Math.sign(first[2]-x)||1:1;
  const points=[[0,x+' '+y]], poses=[], directions=[];
  function state(name,duration) {
    if(poses.at(-1)?.[1]!==name)poses.push([clock,name]);
    clock+=duration;
  }
  function point(t,px,py){
    const val=n(px)+' '+n(py);
    if(Math.abs(t-points.at(-1)[0])<1e-6)points[points.length-1]=[t,val];
    else points.push([t,val]);
  }
  for(const [action,dur,tx,ty,h] of actions){
    const dir=action==='wait'||action==='strike'?facing:Math.sign(tx-x)||facing;
    if(dir!==facing||!directions.length)directions.push([clock,dir+' 1']);
    facing=dir;
    point(clock,x,y);
    if(action==='wait'){
      state('stand',dur*.55);state('breathe',dur*.45);
    }else if(action==='strike'){
      state('swing',dur*.35);state('slash',dur*.34);state('recover',dur*.31);
    }else if(action==='walk'){
      const frames=Math.max(2,Math.round(dur/.098));
      for(let j=0;j<frames;j++)state(j%2?'step':'run',dur/frames);
      x=tx;
    }else if(action==='jump'){
      state('ready',.073);
      point(clock,x,y);
      const flight=dur-.155, steps=24;
      for(let j=1;j<=steps;j++)point(clock+flight*j/steps,...sampleJump(x,y,tx,ty,h,j/steps));
      state('rise',flight*.34);state('float',flight*.32);state('fall',flight*.34);
      state('land',.082);
      x=tx;y=ty;
    }else throw Error('Unknown movement '+action);
    point(clock,x,y);
  }
  if(x!==start[0]||y!==start[1])throw Error('The last landing must close the loop.');
  const period=time(clock);
  const frames=[...new Set(poses.map(e=>e[1]))].map(id=>{
    const visible=poses.map(([ts,k])=>[ts,Number(k===id)]).filter(([,v],i,all)=>!i||v!==all[i-1][1]);
    return `<g opacity="${visible[0][1]}">${discrete('opacity',visible,period)}${pose(id)}</g>`;
  }).join('');
  const glide=`<animateTransform attributeName="transform" type="translate" values="${points.map(p=>p[1]).join(';')}" keyTimes="${points.map(p=>time(p[0]/clock)).join(';')}" dur="${period}s" repeatCount="indefinite"/>`;
  const turn=directions.length>1?discrete('',directions,period,true):'';
  return `<g data-model="voxel" data-actor="pirate">${definitions()}
    <style>.resting{display:none}@media(prefers-reduced-motion:reduce){.resting{display:inline}.running{display:none}}</style>
    <g class="resting">${group(...start,pose('stand'),size)}</g>
    <g class="running" transform="translate(${start.join(' ')})">${glide}<g transform="scale(${size})"><g transform="scale(${directions[0][1]})">${turn}${frames}</g></g></g>
  </g>`;
}

// A patrol turns at each end, with a brief stop on every landing.
export function patrolRoute(stops,height,pace=1) {
  const steps=[['wait',.32]];
  for(const [x,y] of [...stops.slice(1),...stops.slice(0,-1).reverse()]){
    steps.push(['jump',.76*pace,x,y,height],['wait',.26*pace]);
  }
  return steps;
}
export function patrol(stops,size,height,pace=1) {
  return stops.length?runner(stops[0],patrolRoute(stops,height,pace),size):'';
}
