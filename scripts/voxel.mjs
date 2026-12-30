
import {group,n,path,many,rect,random} from './draw.mjs';

// Orthographic camera. X goes right, Y down and Z away from the viewer.
// Generate only the visible faces so GitHub can display the scene as ordinary SVG.
export function shade(hex,factor) {
  const rgb=hex.slice(1).match(/../g).map(v=>parseInt(v,16));
  return '#'+rgb.map((v,i)=>Math.round(factor<0?v*(1+factor)+[16,18,52][i]*-factor:
    v+(255-v)*factor).toString(16).padStart(2,'0')).join('');
}
export function camera(yaw=23,pitch=20) {
  const radians=Math.PI/180, a=yaw*radians, b=pitch*radians;
  const c=Math.cos(a),s=Math.sin(a),rise=Math.sin(b),dy=Math.cos(b);
  const project=(x,y,z)=>[n(c*x+s*z),n(rise*(s*x-c*z)+dy*y)];
  const face=(points,color)=>path('M'+points.map(p=>p.join(' ')).join('L')+'Z',color,color,.32);
  function box(x,y,z,w,h,d,paint) {
    const [front,top,side]=Array.isArray(paint)?paint:[paint,shade(paint,.35),shade(paint,-.4)];
    const A=project(x,y,z),B=project(x+w,y,z),C=project(x+w,y+h,z),D=project(x,y+h,z);
    const E=project(x,y,z+d),F=project(x+w,y,z+d);
    return face([A,B,C,D],front)+
      (s>0?face([B,F,project(x+w,y+h,z+d),C],side):face([E,A,D,project(x,y+h,z+d)],side))+
      face([A,E,F,B],top);
  }
  const decal=(x,y,z,body)=>`<g transform="matrix(${c.toFixed(4)} ${(s*rise).toFixed(4)} 0 ${dy.toFixed(4)} ${project(x,y,z).join(' ')})">${body}</g>`;
  const surface=(x,y,z,body)=>`<g transform="matrix(${c.toFixed(4)} ${(s*rise).toFixed(4)} ${(-s).toFixed(4)} ${(c*rise).toFixed(4)} ${project(x,y,z).join(' ')})">${body}</g>`;
  return {box,project,decal,surface,c};
}
export const shadow=(x,y,w,h,opacity=.35)=>`<ellipse cx="${x}" cy="${y}" rx="${w}" ry="${h}" fill="#090e2c" opacity="${opacity}"/>`;

// Each landing is anchored at the center of the upper face.
export function ledge(x,y,width,height=24,trim='#80d587',solid=false,stone='#4e557d'){
  const small=width<60, depth=Math.min(58,width*.58,Math.max(24,height*1.62));
  const {box,decal,surface,c}=camera(small?29:width>112?12:21,23);
  const w=width/c, r=w/2, z=-depth/2, cap=small?4:6;
  const rng=random(Math.round(width*7+height*3));
  let b='';
  const h=solid?height:height*.65;
  if(!solid) {
    b+=box(-r*.73,h,z*.71,w*.73,height*.27,depth*.71,shade(stone,-.19));
    b+=box(-r*.42,height*.86,z*.43,w*.42,height*.3,depth*.43,shade(stone,-.41));
  }
  b+=box(-r+1,cap,z+1,w-2,h-cap+1,depth-2,[stone,shade(stone,.1),shade(stone,-.43)]);
  let rock='';
  for(let row=0;row<Math.ceil((h-cap)/9);row++){
    const pos=cap+row*9, rh=Math.min(8,h-pos);
    if(rh<1)continue;
    for(let j=1;j<w-6;){
      const tw=Math.min(w-3-j,6+Math.floor(rng()*16));
      rock+=rect(j,pos,tw,rh,shade(stone,rng()*.28-.18),.6);
      if(rng()>.68)rock+=rect(j+1,pos+1,tw*.5,1,shade(stone,.33));
      j+=tw+1.5;
    }
  }
  b+=decal(-r,0,z+1,rock);
  b+=box(-r,0,z,w,cap,depth,[shade(trim,-.32),trim,shade(trim,-.55)]);
  b+=surface(-r,0,depth/2,many(Math.floor(w/10),()=>rect(1+rng()*(w-10),1+rng()*(depth-7),4+rng()*5,3+rng()*2,rng()>.5?shade(trim,.29):shade(trim,-.12))));
  let fringe=rect(0,0,w,1.4,shade(trim,.6));
  for(let j=0;j<w-7;j+=8){
    const l=2+rng()*4;
    fringe+=rect(j+1,cap-1,4,l,shade(trim,-.32));
    fringe+=rect(j+1,1,4,l*.8,trim);
  }
  return group(n(x+width/2),y,b+decal(-r,0,z,fringe));
}

// Miniature gold coins with a cut rim and a rotating, embossed center.
export function token(x,y,scale=1,delay=0,route=[]) {
  const disc=(dx,r,paint)=>path(`M${dx-r} -4L${dx-r*.6} -8H${dx+r*.6}L${dx+r} -4V4L${dx+r*.6} 8H${dx-r*.6}L${dx-r} 4Z`,paint);
  const body=disc(2,6.7,'#a44a29')+disc(0,6,'#ffdc58')+path('M-4-3 -2-6H2L4-3V3L2 6H-2L-4 3Z','#f59a27')+
    path('M-1-4H2V4H-1Z','#fffdb8')+path('M-6 0V-4L-3-8H2','none','#fff6ac',1.4);
  // Coins disappear on contact and respawn once the character is clear.
  let clock=0;
  const picks=[];
  for(const [action,dt,end] of route) {
    clock+=dt;
    if(action==='jump'&&end===x)picks.push(clock-.16);
  }
  const ease=events=>`<animate attributeName="opacity" dur="${n6(clock)}s" repeatCount="indefinite" values="${events.map(e=>e[1]).join(';')}" keyTimes="${events.map(([t])=>n6(t/clock)).join(';')}"/>`;
  const n6=num=>Number(num.toFixed(6));
  const visibility=picks.length?ease([[0,1],...picks.flatMap(t=>[[t-.07,1],[t,0],[t+.62,0],[t+.79,1]]),[clock,1]]):'';
  const spark=picks.length?`<g opacity="0">${ease([[0,0],...picks.flatMap(t=>[[t-.05,0],[t,1],[t+.18,0]]),[clock,0]])}${path('M0 -18L2 -3 12 -7 5 1 11 7 2 4 0 15 -2 4 -11 7 -4 1 -12 -6 -2 -3Z','#fffbc6')}</g>`:'';
  return group(x,y,`${spark}<g>${visibility}<g><animateTransform attributeName="transform" type="translate" values="0 0;0 -4;0 0" begin="-${delay}s" dur="2s" repeatCount="indefinite"/><g><animateTransform attributeName="transform" type="scale" values="1 1;.8 1;.29 1;.8 1;1 1" begin="-${delay}s" dur="2s" repeatCount="indefinite"/>${body}</g></g></g>`,scale);
}
