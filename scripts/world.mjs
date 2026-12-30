import {circle,grad,group,many,move,n,path,random,rect} from './draw.mjs';
import {camera,ledge,shade,token} from './voxel.mjs';
import {runner,patrolRoute} from './pirate.mjs';

const skies={
  arena:['#171950','#4a449b','#fc769a','#ffbd84','#ffd284','#794786','#473770','#262257','#60eaff'],
  air:['#020d36','#11379f','#1765bc','#3da4bd','#72c7ff','#1753a3','#103b8c','#0a1451','#ffcb41'],
  voice:['#181045','#592b99','#c964d9','#f7b9f1','#ffe0fc','#873fb5','#65389a','#281962','#d8afff'],
  jump:['#711c41','#d84435','#ff9947','#ffe288','#fff2ad','#cd6357','#894869','#224882','#ffcc83'],
  form:['#063676','#1677bd','#27c2c0','#c3ffdb','#fff5a8','#318f9e','#186484','#083970','#69ffe2']
};

function cloud(x,y,scale,top,front,side){
  const {box}=camera(20,12), paint=[front,top,side];
  let b=box(-38,2,0,72,9,13,paint);
  for(const [a,h,w] of [[-30,6,14],[-16,18,19],[3,11,14],[17,4,11]])b+=box(a,2-h,3,w,h,9,paint);
  return group(x,y,b,scale);
}

export function sky(id) {
  const [a,b,c,d,sun,far,near,sea,shine]=skies[id],rng=random(id.charCodeAt(0)*7);
  const x=id==='jump'?272:id==='form'?122:292, y=id==='jump'?94:105;
  let scene=`<defs>
    ${grad('sky',[a,b,c,d])}${grad('water',[shade(sea,.28),sea,shade(sea,-.46)])}
    ${grad('sun',[sun,d])}
    <radialGradient id="glow"><stop stop-color="${d}" stop-opacity=".8"/><stop offset="1" stop-color="${c}" stop-opacity="0"/></radialGradient>
    <clipPath id="scene">${rect(0,0,584,224,'white')}</clipPath></defs>`;
  scene+=rect(0,0,584,164,'url(#sky)')+circle(x,y,139,'url(#glow)')+circle(x,y,id==='jump'?55:43,'url(#sun)');
  scene+=many(7,i=>rect(x-57,y+4+8*i,114,.8+i*.35,c,0,'opacity=".55"'));
  const stars=many(46,i=>{
    const a=n(rng()*584),b=n(rng()*86);
    return i%8===2?group(a,b,path('M0 -4 1 -1 4 0 1 1 0 4 -1 1 -4 0 -1 -1Z',sun)):
      rect(a,b,1.4,1.4,'white',.4,`opacity="${n(.2+rng()*.65)}"`);
  });
  scene+=stars;
  const clouds=many(8,i=>cloud(-29+i*86,[75,46,75,20,112,68,38,83][i],.36+rng()*.66,sun,shade(c,.52),shade(c,.23)));
  scene+=move('-16 0;11 -2;-16 0',18,'<g opacity=".78">'+clouds+'</g>');
  for(let j=0;j<2;j++){
    const hue=j?near:far;
    let x=-15;
    while(x<594) {
      const w=12+Math.floor(rng()*40),h=Math.floor(16+rng()*(j?29:55));
      const y=165-h,dx=n(w*.27);
      scene+=rect(x,y,w,h,hue)+path(`M${x} ${y}l${dx} -5h${w}l-${dx} 5Z`,shade(hue,.19))+
        path(`M${x+w} ${y}l${dx} -5v${h}l-${dx} 5Z`,shade(hue,-.23));
      if(id!=='jump')for(let u=6;u<w-3;u+=8)for(let v=5;v<h;v+=9)if(rng()>.5)
        scene+=rect(x+u,y+v,3,4,shine,0,'opacity=".6"');
      x+=w+Math.floor(rng()*10);
    }
  }
  if(id==='jump') {
    // Stacked clouds at the ocean horizon, as in the recorded level.
    scene+=move('-6 0;7 0;-6 0',15,many(10,i=>cloud(i*69-15,140+(i%4)*6,1.05+rng()*.55,'#fff4cd','#bbdcff','#73a2db')));
  }
  scene+=rect(0,160,584,64,'url(#water)');
  scene+=move('0 0;9 0;0 0',5,many(65,i=>{
    const X=rng()*634-40,Y=rng()*65;
    return rect(X,161+Y,4+rng()*25,1+rng()*1.5,Math.abs(X-x)<55+Y*.2?sun:shine,1,`opacity="${n(.1+rng()*.44)}"`);
  }));
  return scene;
}

export function course(trim,rock,stops=[ [48,186],[174,166],[292,186],[410,166],[536,186] ],pace=1.14,arc=30){
  let s='';
  const landings=pace<1.1||pace>1.21?[...stops].reverse():stops;
  const route=patrolRoute(landings,arc,pace);
  for(const [i,[x,y]] of stops.entries()){
    const edge=i===0||i===stops.length-1;
    const w=edge?135:i===2?84:66;
    s+=ledge(x-w/2,y,w,edge?51:29,trim,edge,rock);
    if(i===1||i===3)s+=token(x,y-25,.98,i*.26,route);
  }
  return s+runner(landings[0],route,1.35);
}
export const wrap=body=>`<g clip-path="url(#scene)">${body}</g>`;
