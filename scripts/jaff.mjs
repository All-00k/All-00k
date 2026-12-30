import {anim,center,circle,grad,group,line,many,move,path,rect,text} from './draw.mjs';
import {runner} from './pirate.mjs';
import {ledge} from './voxel.mjs';
import {sky,wrap} from './world.mjs';

// A single clock connects Save Profile, two page loads and the matching fields.
// All data stays in the illustration. No real form is submitted.
const duration=12;
const profile={first:'Alok',last:'Singh Yadav',email:'alok@example.com'};
profile.full=profile.first+' '+profile.last;
const names={first:'First name',last:'Last name',email:'Email',full:'Full name',section:'Section'};
const navy='#101e43', mint='#50ecc6', pale='#eaf4ff', green='#048665';
const bolt=path('M1-24 -15 3H-3L-8 24 16-5H4L10-24Z','#ffce43','#9d5225',1.45)+
  path('M1-24 -15 3H-10L6-24Z','#fffbd2')+path('M-8 24 0 3H-3Z','#fff9bb');
const tick=(x,y,c,w=2.4)=>group(x,y,path('M-6 0 -2 4 6-5','none',c,w));
const keys=times=>'keyTimes="'+times.map(t=>+(t/duration).toFixed(6)).join(';')+'"';
const fade=(times,levels)=>anim('opacity',levels.join(';'),duration,keys(times));
const show=(a,b,body,span=.14)=>`<g opacity="0">${fade([0,a-span,a,b,b+span,duration],[0,0,1,1,0,0])}${body}</g>`;
const box=(x,y,w,h,color,edge)=>rect(x,y,w,h,color,7,`stroke="${edge}" stroke-width="1.6"`);

function saveProfile(){
  let s=rect(0,0,432,194,'url(#popup)',15,'stroke="#a6d2fc" stroke-width="1.6"');
  s+=group(26,24,bolt,.59)+text(47,31,'JAFF Autofill',21,'#fff',720);
  s+=rect(276,9,141,32,mint,7);
  s+=`<g>${fade([0,1.39,1.5,11.66,11.8,duration],[1,1,0,0,1,1])}${text(346.5,31,'Save Profile',17,navy,700,center)}</g>`;
  s+=show(1.55,2.5,tick(311,25,navy)+text(327,31,'Saved',17,navy,700),.08);
  s+=line(15,49,416,49,'#435689',1);
  ['first','last','email'].forEach((id,i)=>{
    const y=57+44*i;
    s+=text(19,y+24,names[id],18,'#d9eaff',550)+box(133,y,280,35,'#101d39','#506990')+
      text(147,y+24,profile[id],18.5,'white',600);
  });
  // A single click saves the example details. No pointer touches the signup forms.
  const cursor=path('M0 0 21 16 12 17 18 28 12 31 7 20 0 26Z','white','#081537',1.9);
  s+=show(.21,1.77,move('407 161;407 161;378 35;378 35;401 61;401 61',duration,cursor,keys([0,.46,1.22,1.53,1.87,12])));
  s+=show(1.42,1.62,`<circle cx="378" cy="35" r="0" fill="none" stroke="#fff" stroke-width="2.1">${anim('r','0;0;19;19',duration,keys([0,1.34,1.71,12]))}</circle>`,.08);
  return `<g id="profile">${fade([0,2.42,2.68,11.63,11.94,12],[1,1,0,0,1,1])}${s}</g>`;
}

function inputRow(id,y,at,existing,still){
  const label=text(18,y+6,names[id],17.5,'#304669',600);
  const field=(color,edge)=>box(128,y-16,286,32,color,edge);
  const value=(str,c)=>text(141,y+6,str,18,c,550);
  // JAFF skips any field that is already populated, even when it recognizes its label.
  if(existing)return label+field('#e5edf6','#cdd9e6')+value(existing,'#546783');
  const done=field('#ecfcf7','#62cbb2')+value(profile[id],navy)+circle(396,y,10,green)+tick(396,y,'white',2.2);
  if(still)return label+done;
  let s=label+field('white','#bacce4');
  const scan=field('#e7f1ff','#3978f4')+rect(140,y-9,2,18,'#3573ec',1)+
    group(396,y,circle(-2,-2,5,'none','stroke="#3262d7" stroke-width="2.2"')+line(2,2,7,7,'#3262d7',2.5));
  s+=show(at,at+.38,scan,.1);
  s+=`<g data-filled="${id}" opacity="0">${fade([0,at+.33,at+.51,11.72,11.89,12],[0,0,1,1,0,0])}${done}</g>`;
  return s;
}

function webpage(page,still=false){
  const {title,start,end,rows}=page;
  const total=rows.filter(r=>!r[1]).length, done=start+1.04+.58*(total-1);
  let s=rect(0,0,432,194,pale,15,'stroke="#e9f5ff" stroke-width="1.8"')+
    rect(0,0,432,42,'#203561',14)+rect(0,23,432,19,'#203561');
  s+=many(3,i=>circle(17+i*13,21,4.1,['#ff858d','#ffcf70',mint][i]));
  s+=text(61,28,title,18.5,'#fff',680);
  const status=(str,bg,fg)=>rect(292,7,128,28,bg,7)+text(356,27,str,16,fg,700,center);
  const success=status(total+' filled','#b4ffe7','#006451')+tick(311,21,'#006451');
  if(still)s+=success;
  else {
    s+=show(start-.07,start+.34,rect(292,7,128,28,'#344e83',7)+group(328,21,bolt,.39)+text(343,27,'JAFF',16,'#fff',760),.1);
    s+=show(start+.55,done-.1,status('Scanning…','#cce3ff','#174788'),.1);
    s+=show(done+.1,end,success,.1);
  }
  let j=0;
  for(const [i,[id,existing]] of rows.entries()){
    const y=rows.length===4?64+i*36:72+i*46;
    s+=inputRow(id,y,start+.48+.58*j,existing,still);
    if(!existing)j++;
  }
  if(still)return s;
  const slide=move('0 8;0 8;0 0;0 0;0 -7;0 -7',duration,s,keys([0,start-.22,start,end,end+.21,12]));
  return show(start,end,slide,.22);
}

const pages=[
  {title:'Workshop signup',start:2.83,end:6.95,rows:[['first'],['last'],['email'],['section','CSE-A']]},
  {title:'Hackathon entry',start:7.32,end:11.48,rows:[['email'],['section','CSE-A'],['full']]}
];

function mascot(){
  let s=ledge(-12,175,135,57,'#6bf2c0',true,'#374779');
  const light=circle(0,0,30,'url(#spark)')+group(0,0,bolt,.94);
  s+=`<g class="motion">${fade([0,1.54,1.74,6.26,6.55,7.12,7.3,11.4,11.9,12],[1,1,0,0,1,1,0,0,1,1])}
    ${move('60 47;60 41;60 47',2,light)}</g>`;
  const pop=group(59,43,path('M0-23 4-6 17-13 9 0 21 5 6 6 0 20 -5 7 -19 14 -10 1 -21-6 -5-5Z','#fff9ab'));
  s+=`<g class="motion">${show(1.72,1.82,pop,.1)}${show(7.25,7.35,pop,.1)}</g>`;
  const actions=[['wait',1.32],['jump',.92,59,175,61],['wait',4.6],['jump',.92,59,175,61],['wait',4.24]];
  return s+runner([59,175],actions,2.12);
}

export function form(){
  // Keep the distant skyline still so the moving highlights stay easy to follow.
  let b=sky('form').replace(/<animateTransform\b[^>]*\/>/g,'');
  b+=`<defs>${grad('popup',['#273f78','#14244b'])}
    <radialGradient id="spark"><stop stop-color="#fff9a1" stop-opacity=".82"/><stop offset="1" stop-color="#fed14f" stop-opacity="0"/></radialGradient></defs>
    <style>.filledForm{display:none}@media(prefers-reduced-motion:reduce){.filledForm{display:inline}}</style>`;
  b+=mascot();
  const body=rect(4,8,432,194,'#082657',15,'opacity=".6"')+rect(2,5,432,194,'#3466a9',15)+
    rect(0,0,432,194,navy,15)+`<g class="motion">${saveProfile()}${pages.map(p=>webpage(p)).join('')}</g>
    <g class="filledForm">${webpage(pages[0],true)}</g>`;
  return wrap(b+group(135,12,body));
}
