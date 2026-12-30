export const palettes = {
  dark: {mode:'dark',bg:'#0c141f',panel:'#131f2e',edge:'#27374a',ink:'#f3f7ff',muted:'#a8bacf',teal:'#50e2c4',gold:'#ffbb6b',blue:'#86b9ff',purple:'#beabff',pink:'#ff94b2',green:'#a2e883'},
  light:{mode:'light',bg:'#f6f9fc',panel:'#e8eff7',edge:'#d1deea',ink:'#12223c',muted:'#435970',teal:'#00796b',gold:'#a54b06',blue:'#215bb6',purple:'#6847b8',pink:'#b52f53',green:'#3a7419'}
};
export const esc = s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
export const many = (n,fn)=>Array.from({length:n},(_,i)=>fn(i)).join('');
export function random(seed=47) {
  return () => ((seed = Math.imul(1664525,seed)+1013904223 >>> 0) / 4294967296);
}
export const n = x => Math.round(x*10)/10;
export const svg=(w,h,label,body)=>`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-label="${esc(label)}"><title>${esc(label)}</title>
<style>text{font-family:"Segoe UI",Arial,Helvetica,sans-serif}.mono{font-family:Consolas,"Liberation Mono",monospace}@media(prefers-reduced-motion:reduce){.motion{display:none}}</style>
${body}</svg>`;
export const rect=(x,y,w,h,c,r=0,a='')=>`<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" rx="${r}" fill="${c}" ${a}/>`;
export const panel=(w,h,t,r=20)=>rect(1,1,w-2,h-2,t.bg,r,`stroke="${t.edge}" stroke-width="2"`);
export const circle=(x,y,r,c,a='')=>`<circle cx="${n(x)}" cy="${n(y)}" r="${r}" fill="${c}" ${a}/>`;
export const path=(d,c,stroke='none',w=1,a='')=>`<path d="${d}" fill="${c}" stroke="${stroke}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${a}/>`;
export const line=(x,y,X,Y,c,w=1,a='')=>path(`M${n(x)} ${n(y)}L${n(X)} ${n(Y)}`,'none',c,w,a);
export const text=(x,y,s,size,c,weight=500,extra='')=>`<text x="${x}" y="${y}" fill="${c}" font-size="${size}" font-weight="${weight}" ${extra}>${esc(s)}</text>`;
export const center='text-anchor="middle"';
export const mono='class="mono"';
export const right='text-anchor="end"';
export const grad=(id,colors,vector='x2="0" y2="1"')=>`<linearGradient id="${id}" ${vector}>${colors.map((c,i)=>`<stop offset="${i/(colors.length-1)}" stop-color="${c}"/>`).join('')}</linearGradient>`;
export const anim=(key,values,dur,extra='')=>`<animate attributeName="${key}" values="${values}" dur="${dur}s" repeatCount="indefinite" ${extra}/>`;
export const move=(values,dur,body,extra='',still=values.split(';')[0])=>`<g transform="translate(${still})"><animateTransform attributeName="transform" type="translate" values="${values}" dur="${dur}s" repeatCount="indefinite" ${extra}/>${body}</g>`;
export const group=(x,y,body,scale=1)=>`<g transform="translate(${x} ${y}) scale(${scale})">${body}</g>`;
export const arrow=(x,y,c)=>group(x,y,path("M-8 8 8-8M-6-8H8V6","none",c,3));
export function pulse(x,y,c,delay=0) {
  return circle(x,y,4,c)+`<circle class="motion" cx="${x}" cy="${y}" r="5" stroke="${c}" stroke-width="2" fill="none">${anim('r','5;15;15',3,`begin="-${delay}s"`)}${anim('opacity','.85;0;0',3,`begin="-${delay}s"`)}</circle>`;
}
