import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {dirname, join} from 'node:path';

export const root = dirname(dirname(fileURLToPath(import.meta.url)));
export const profile = JSON.parse(await readFile(join(root, 'profile.json'), 'utf8'));
export const assets = join(root, 'assets');
const snapshot = join(assets, 'activity.json');

// Public pages only. A signed-in user's private repository names never enter the SVGs.
async function request(url, config={}) {
  const response = await fetch(url, {
    ...config,
    headers: {'user-agent': 'Mozilla/5.0 ('+ profile.github + '-profile)', ...config.headers},
    signal: AbortSignal.timeout(20000)
  });
  if (!response.ok) throw Object.assign(Error(new URL(url).hostname+' returned '+response.status), {status:response.status});
  return response;
}

export function ownedPublic(repo,user) {
  return repo.private === false && repo.visibility === 'public' && repo.fork === false &&
    repo.owner?.login.toLowerCase() === user.toLowerCase() &&
    repo.name.toLowerCase() !== user.toLowerCase();
}

export function authorDays(commits,user,now=new Date()) {
  const byDay=new Map();
  for (let i=364;i>=0;i--) byDay.set(new Date(now.getTime()-86400000*i).toISOString().slice(0,10),0);
  const seen=new Set();
  for (const item of commits) {
    const day=item.commit?.author?.date?.slice(0,10);
    if(!byDay.has(day)||seen.has(item.sha)||item.author?.login?.toLowerCase()!==user.toLowerCase())continue;
    byDay.set(day,byDay.get(day)+1);
    seen.add(item.sha);
  }
  return Array.from(byDay);
}

// No credentials. Build the graph from author-attributed commits on each public
// default branch, excluding forks, the profile repo and contributions elsewhere.
async function githubActivity(user) {
  const api='https://api.github.com';
  const listed=[];
  for(let page=1; ;page++){
    const rows=await (await request(`${api}/users/${user}/repos?type=owner&per_page=100&page=${page}`)).json();
    listed.push(...rows.filter(repo=>ownedPublic(repo,user)));
    if(rows.length<100)break;
  }
  const now=new Date();
  const since=new Date(now.getTime()-365*86400000).toISOString();
  const records=[],commits=[];
  for(const repo of listed){
    const url=`${api}/repos/${user}/${encodeURIComponent(repo.name)}`;
    try {
      // Check again directly, in case the listing is cached after a visibility change.
      const current=await (await request(url)).json();
      if(!ownedPublic(current,user)||current.id!==repo.id)continue;
      const local=[];
      if(current.size>0)for(let page=1; ;page++){
        const params=new URLSearchParams({author:user,since,per_page:100,page});
        const rows=await (await request(url+'/commits?'+params)).json();
        local.push(...rows);
        if(rows.length<100)break;
      }
      commits.push(...local);
      records.push([current.name,current.pushed_at?.slice(0,10)]);
    } catch(error) {
      if(error.status===404) continue;
      throw error;
    }
  }
  if(!records.length)throw Error('No confirmed public originals. Stopping the refresh.');
  records.sort((a,b)=>(b[1]||'').localeCompare(a[1]||''));
  return {
    repositories:{total:records.length,names:records.map(r=>r[0]),latest:records.filter(r=>r[1]).slice(0,4)},
    calendar:authorDays(commits,user,now)
  };
}

async function leetcode(username) {
  const query = 'query($u: String!){ matchedUser(username:$u){submitStatsGlobal{acSubmissionNum{difficulty count}}} }';
  const {data} = await (await request('https://leetcode.com/graphql/', {
    method:'POST', headers:{'content-type':'application/json'},
    body: JSON.stringify({query,variables:{u:username}})
  })).json();
  const stats = Object.fromEntries(data.matchedUser.submitStatsGlobal.acSubmissionNum.map(v => [v.difficulty,v.count]));
  if (!['All','Easy','Medium','Hard'].every(k => Number.isInteger(stats[k]))) throw Error('Incomplete LeetCode data');
  return stats;
}

async function gfg(url) {
  const html = (await (await request(url)).text()).replaceAll('\\"','"');
  const solved = html.match(/"total_problems_solved"\s*:\s*(\d+)/);
  const score = html.match(/"score"\s*:\s*(\d+),\s*"monthly_score"/);
  if (!solved || !score) throw Error('GeeksforGeeks data incomplete');
  return {solved:Number(solved[1]),score:Number(score[1])};
}

async function hackerRank(user) {
  const {models} = await (await request('https://www.hackerrank.com/rest/hackers/'+user+'/badges')).json();
  const problem = models.find(m => m.badge_type === 'problem-solving');
  if (!Number.isFinite(problem?.solved)) throw Error('No problem-solving data');
  return {solved:problem.solved,points:problem.current_points};
}

export async function loadData(offline) {
  await mkdir(assets, {recursive: true});
  const user = profile.github;
  let old;
  try { old = JSON.parse(await readFile(snapshot,'utf8')); } catch (e) { if(e.code !== 'ENOENT') throw e; }
  if (old?.github !== user) old = undefined;
  if (offline) {
    if (!old?.repositories?.names) throw Error('Run node scripts/build.mjs once with network access');
    return old;
  }
  const {links} = profile;
  const handle = link => new URL(link).pathname.split('/').filter(Boolean).at(-1);
  const result = {github:user};
  await Promise.all(Object.entries({
    leetcode: () => leetcode(handle(links.leetcode)),
    gfg: () => gfg(links.gfg),
    hackerrank: () => hackerRank(handle(links.hackerrank)),
    activity: () => githubActivity(user)
  }).map(async ([key,fetchSource]) => {
    try { result[key] = await fetchSource(); }
    catch (e) {
      if(key==='activity') throw e;
      console.warn('::warning::Keeping previous ' + key + ' data. ' + e.message);
      result[key] = old[key];
    }
  }));
  const {activity:{calendar,repositories},leetcode:lc,gfg:gf,hackerrank} = result;
  const data = {github:user,calendar,repositories,leetcode:lc,gfg:gf,hackerrank};
  await writeFile(snapshot,JSON.stringify(data)+'\n');
  return data;
}
