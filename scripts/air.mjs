import {camera} from './voxel.mjs';
import {sky,course,wrap} from './world.mjs';
import {anim, center, circle, grad, group, line, many, path, rect, text} from './draw.mjs';

// Illustrated Delhi street plan. The dashboard is a demo of the forecast UI.
const arterial = [
  'M245 9 321 43 353 41 402 64 434 68 483 45 537 38 605 19',
  'M312 -8 337 23 363 49 368 85 339 108 309 118 279 175',
  'M250 90 327 74 364 78 410 69 443 67 483 84 513 122 588 137',
  'M267 134 312 120 345 127 373 112 415 146 435 164',
  'M382 -6 393 27 420 64 431 99 452 127 503 162',
  'M344 -5 364 20 390 28 416 22 459 30 483 45 496 68 513 122 535 159',
  'M262 62 300 102 318 136 348 168',
  'M401 -8 423 21 430 42 465 52 500 69 523 81 585 82',
  'M456 -8 455 15 487 17 514 8 564 2 601 5',
  'M477 -8 490 23 483 45 461 73 459 99 452 127 444 172',
  'M511 -8 C513 32 483 46 511 72 S531 94 524 117 Q521 142 555 171',
  'M562 -10 552 44 574 74 567 108 592 127',
  'M385 169 386 130 403 105 431 99 459 99 483 84 496 68 533 59 599 66',
  'M314 173 339 144 373 112 386 83 384 49 399 14',
  'M280 5 302 29 319 74 339 108 345 127',
  'M257 148 317 148 348 151 386 130 452 127 481 145 576 149',
  'M436 -5 430 42 420 64 403 105 373 112',
  'M568 166 553 139 555 108 538 83 548 48 592 56'
];

function map() {
  const secondary = [
    'M272 30 296 20 332 58 360 65 387 58 412 44 448 16',
    'M281 86 318 39 341 34 359 37 384 49 420 64 459 99 479 119 505 134',
    'M286 112 304 64 341 53 377 19 383 -5',
    'M267 103 325 96 350 100 369 85 372 63 397 34 426 21 463 19 489 34',
    'M268 154 293 135 339 108 373 112 403 122 434 117 464 115 498 114 537 108 584 106',
    'M309 3 338 9 369 14 402 7 431 12 451 7',
    'M329 168 369 123 402 105 427 92 434 68 459 30 468 -6',
    'M351 169 386 130 415 146 451 126 483 84 479 60 465 52 455 15',
    'M405 166 402 105 386 83 393 27 416 22 437 46 437 91 470 137 478 162',
    'M461 169 481 145 494 131 512 122 547 87 567 79 607 95',
    'M532 174 504 149 503 116 483 84 493 68 481 45 504 15 501 -8',
    'M599 13 564 30 545 78 555 108 545 127 580 160'
  ];
  const river='M526 -13C544 27 500 27 525 61S535 93 542 114Q563 156 576 169';
  let b=rect(0,0,584,158,'#061129');
  b+=path('M259 85 299 65 345 85 353 125 324 149 289 153Z','#0e2a37');
  b+=path('M464 115 489 93 506 112 490 136 471 129Z','#102939');
  b+=path('M394 10 413 19 434 1 406 -9Z','#0d2731');
  // Cropped grids change bearing between districts.
  const districts = [
    ['M244 0H366L354 53 288 84 245 72Z',28],
    ['M339 0H443L415 43 376 56 364 30Z',-17],
    ['M425 0H539L501 69 464 51 429 37Z',8],
    ['M240 79 340 44 384 65 349 124 295 158H240Z',-24],
    ['M344 62 403 42 453 66 370 118 337 147Z',18],
    ['M272 157 379 102 415 144 416 160H262Z',39],
    ['M401 106 433 65 458 61 479 108 438 160 405 160Z',-7],
    ['M472 54 531 56 559 158H451L490 135Z',23],
    ['M522 -5H594V160H557L534 97Z',-12]
  ];
  for(const [i,[d,rotation]] of districts.entries()){
    b+=`<defs><pattern id="block${i}" width="32" height="24" patternUnits="userSpaceOnUse" patternTransform="rotate(${rotation})">
      <path d="M0 0H32M0 12H32M0 18H32M4 6H26M4 0V24M12 12V24M19 0V12M26 0V24" fill="none" stroke="#ffd260" stroke-width=".7" opacity=".49"/>
      <path d="M4 0H26M0 18H32M26 0V24" fill="none" stroke="#ffc45c" stroke-width=".8" opacity=".43"/>
    </pattern></defs>`+path(d,`url(#block${i})`);
  }
  b+=path(river,'none','#072149',18)+path(river,'none','#124582',10)+path(river,'none','#1579c3',1.4);
  const road = path(arterial.join(' '),'none','url(#roads)',1.75);
  b+=path(secondary.join(' '),'none','url(#roads)',.86,'opacity=".74"');
  b+=`<g filter="url(#halo)" opacity=".65">${road}</g>`+road;
  // Connaught Place, the central roundabout and radial avenues.
  b+=circle(420,66,25,'#0b1932','stroke="#ffe443" stroke-width="1.4"');
  b+=many(12,i=>{
    const a=i*Math.PI/6+.15;
    return line(420,66,420+Math.cos(a)*31,66+Math.sin(a)*31,'#fdea47',1.05);
  });
  b+=circle(420,66,20,'none','stroke="#ffd847" stroke-width="1.1"');
  b+=circle(452,127,6,'#101937','stroke="#ffac37" stroke-width="1.6"');
  // Gold location marker with a wind glyph, plus the user's position.
  b+=circle(420,66,28,'url(#beacon)');
  b+=`<circle class="motion" cx="420" cy="66" r="17" fill="none" stroke="#ffeb37" stroke-width="2.4">
     ${anim('r','17;40',2.9)}${anim('opacity','.95;0',2.9)}</circle>`;
  b+=circle(420,66,15,'#ffe829','stroke="#fff786" stroke-width="1.8"');
  b+=group(420,66,path('M-8-3H0a2.7 2.7 0 1 0-2.7-2.7M-9 1H6a2.5 2.5 0 1 0-2.5-2.5M-6 5H1a2 2 0 1 1-2 2','none','#32271b',2),.96);
  b+=`<circle class="motion" cx="386" cy="130" r="14" fill="#398cff">${anim('opacity','.27;.64;.27',2.4)}</circle>`;
  b+=circle(386,130,6.4,'#327bff','stroke="#e3f2ff" stroke-width="2"');
  const label=(x,y,str)=>text(x,y,str,14,'#f6f8ff',650,center+' paint-order="stroke" stroke="#05112a" stroke-width="4.5" stroke-linejoin="round"');
  b+=label(337,41,'Karol Bagh')+label(484,116,'India Gate');
  return b;
}

function dashboard() {
  const {box,decal}=camera(-17,13);
  let screen=rect(0,0,246,145,'#020e2e',25,'stroke="#538aff" stroke-width="1.4"');
  screen+=rect(6,6,234,133,'url(#screen)',20);
  screen+=text(23,40,'New Delhi',23,'white',750,'letter-spacing="-.55"');
  screen+=text(24,64,'72h forecast',15,'#bbd8ff',550);
  // The gauge and bars depict a sample forecast, not measurements from a live feed.
  const ring = many(5,i=>`<circle cx="191" cy="51" r="32" fill="none" stroke="${['#35debc','#c2e856','#ffdb42','#ff9542','#fe6374'][i]}" stroke-dasharray="28.7 200" stroke-linecap="round" stroke-width="4" transform="rotate(${134+i*55} 191 51)"/>`);
  screen+=ring+circle(202,21,4.5,'#fff','stroke="#fdc844" stroke-width="2"');
  screen+=text(191,53,'128',24,'#fff',760,center)+text(191,68,'AQI',12,'#bbd6fc',620,center);
  const bars=[7,9,8,11,14,20,17,13,11,12,17,21,25,23,27,32,29,22,18,19,15,12,10,13,16,19,23,21,18,24,29,31,36,30,24,21,16,11,10,13,18];
  bars.forEach((h,i)=>{
    const color=h>28?'#ff6b55':h>20?'#ffaf46':h>13?'#fce05c':'#48dacf';
    const height=h*.88;
    screen+=rect(23+i*5,108-height,3,height,color,1.5);
  });
  screen+=line(22,112,227,112,'#5684ce',1.1);
  for(const [x,label] of [[23,'0h'],[87,'24h'],[151,'48h'],[208,'72h']])
    screen+=text(x,129,label,12,'#c5deff',550);
  screen+=`<g class="motion"><animateTransform attributeName="transform" type="translate" values="0 0;202 0;0 0" dur="9s" repeatCount="indefinite" begin="-2.3s"/>${line(23,75,23,111,'#edf6ff',1.4)}${circle(23,112,3.3,'white')}</g>`;
  return group(26,25,box(1,1,0,244,143,15,'#315cb8')+decal(0,0,0,screen),.91);
}

export function air() {
  const defs=`<defs>
    <linearGradient id="dusk" x2="0" y2="1"><stop stop-color="#081532" stop-opacity="0"/><stop offset="1" stop-color="#061941"/></linearGradient>
    ${grad('screen',['#09265e','#0b367f','#061844'])}
    ${grad('roads',['#faff41','#ffdf16','#ff852f'])}
    <linearGradient id="fade"><stop stop-color="#174abc"/><stop offset=".30" stop-color="#0a266b"/><stop offset=".42" stop-color="#051743"/><stop offset=".56" stop-color="#081639" stop-opacity="0"/></linearGradient>
    <radialGradient id="beacon"><stop stop-color="#ffdf21"/><stop offset="1" stop-color="#ffed1e" stop-opacity="0"/></radialGradient>
    <filter id="halo"><feGaussianBlur stdDeviation="2.4"/></filter>
  </defs>`;
  const {box,decal}=camera(16,16);
  const chart=group(278,-4,box(-2,-3,0,352,163,17,'#274e99')+decal(-254,0,0,
    '<g clip-path="url(#districts)">'+map()+'</g>'));
  const crops='<defs><clipPath id="districts">'+rect(254,0,350,158,'white')+'</clipPath></defs>';
  const world=sky('air')+defs+crops+chart+rect(0,0,584,167,'url(#fade)')+dashboard()+
    rect(0,131,584,43,'url(#dusk)')+rect(0,174,584,50,'#061941');
  return wrap(world+course('#5dbeff','#41478a',[[46,191],[177,189],[292,173],[409,193],[538,177]],1.2,19));
}
