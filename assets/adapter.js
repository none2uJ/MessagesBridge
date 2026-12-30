// Feeds the Messages screen from the local Bluetooth transport service. The screen itself is unchanged.
(()=>{
// tells the window the page started; without this it loads the page again
window.ipc&&window.ipc.postMessage("ready");
const hp=new URLSearchParams(location.hash.slice(1));
if(hp.get("t"))sessionStorage.setItem("t",hp.get("t"));
const TOKEN=sessionStorage.getItem("t")||"";
async function api(path,body,limit){const r=await fetch(path,{signal:limit?AbortSignal.timeout(limit):undefined,method:body?"POST":"GET",headers:{"X-Bridge-Token":TOKEN,"Content-Type":"application/json"},body:body?JSON.stringify(body):undefined});
 const j=await r.json();if(!r.ok){const e=new Error(j.confirm||j.error||r.statusText);e.confirm=r.status===409;throw e}return j}
const norm=n=>{const d=(n||"").replace(/\D/g,"");return (d.length===11&&d[0]==="1"?d.slice(1):d)||n};
const nums=new Map,read=new Map;let contacts=[],busy=null,again=false,online=null;
function stamp(ts){const d=new Date(ts*1000),now=new Date,days=Math.round((new Date(now).setHours(0,0,0,0)-new Date(d).setHours(0,0,0,0))/864e5);
 return days<=0?d.toLocaleTimeString("en-US",{hour:"numeric",minute:"2-digit"}):days===1?"Yesterday":days<7?d.toLocaleDateString("en-US",{weekday:"long"}):d.toLocaleDateString("en-US",{month:"numeric",day:"numeric",year:"2-digit"})}
const contactFor=key=>contacts.find(c=>c.phones.some(p=>norm(p.number)===key));
async function refreshOnce(){
 const threads=(await api("/api/threads")).filter(t=>!t.hidden&&!t.blocked);
 const list=[],used=new Set;
 const add=(name,number,preview,ts,unread)=>{const key=norm(number);if(list.some(c=>c.key===key))return;
  const title=used.has(name)?name+" ("+number+")":name;used.add(title);nums.set(title,{number,key});
  const c=contactFor(key);list.push({title,preview,key,ts,unread,photo:c&&c.photo?"/photo/"+c.photo:undefined})};
 for(const t of threads)add(t.name,t.number,t.last,t.ts,t.unread);
 // searching also finds contacts and typed numbers, so a new conversation can be started
 const q=query.trim().toLowerCase(),qd=q.replace(/\D/g,"");
 if(q){
  if(/^\+?[\d\s().-]{7,}$/.test(q))add(query.trim(),query.trim(),query.trim())}
 if(open&&nums.has(open)&&!list.some(c=>c.title===open)){const n=nums.get(open);if(!list.some(c=>c.key===n.key))add(open,n.number,"")}
 for(const k of Object.keys(cache))if(!list.some(c=>c.title===k)){delete cache[k];localStorage.removeItem("h:"+k)}
 list.forEach((c,i)=>{cache[c.title]={preview:c.preview,img:c.photo,at:Date.now(),i,v:3};times[c.title]={p:c.preview,t:c.ts?stamp(c.ts):""}});
 const d={chats:list.map(c=>({title:c.title,preview:c.preview,unread:c.title===open?0:c.unread||0}))};
 const title=open,n=nums.get(title);
 if(n){const ms=await api("/api/thread?number="+encodeURIComponent(n.number));
  if(title===open){d.open=title;d.msgs=ms.map(m=>({id:m.id,ts:m.ts,mine:m.direction==="out",body:m.body}));
   localStorage.removeItem("h:"+title);   // the bridge's database is the saved copy
   if(!ms.length){msgs=[];log()}
   const last=ms.filter(m=>m.direction==="in").at(-1);
   if(last&&read.get(n.key)!==last.id){read.set(n.key,last.id);api("/api/thread_state",{number:n.number,read:true}).catch(()=>{})}}}
 if(d.chats.length)await window.update(d);else{save("cache",cache);if(chats.length){chats=[];render()}}
}
function refresh(){if(busy){again=true;return busy}
 return busy=(async()=>{do{again=false;try{await refreshOnce()}catch(e){console.error(e)}}while(again);busy=null})()}
async function send(title,text){const n=nums.get(title);if(!n)return window.update({error:"Open the chat again, then send."});
 if(offline)return window.update({error:"Not sent. Your iPhone is not connected."});
 const body={number:n.number,text,id:Date.now()+"-"+Math.random()};
 try{try{await api("/api/send",body)}catch(e){if(!e.confirm||!confirm(e.message))throw e;await api("/api/send",{...body,confirm:true})}
  window.sfx("sent");await window.update({sent:true});await refresh()}
 catch(e){window.update({error:"Not sent. "+e.message})}}
const titleFor=(name,number)=>{const key=norm(number),had=[...nums].find(([,n])=>n.key===key);if(had)return had[0];const t=nums.has(name)?name+" ("+number+")":name;nums.set(t,{number,key});return t};
// window.ipc belongs to the Rust window (read only), so the screen talks to us through window.bridge
// the contact page: saved switches, and calls through the iPhone
async function state(title){const n=nums.get(title),t=n&&(await api("/api/threads")).find(t=>norm(t.number)===n.key);return{muted:t?.muted||0,blocked:t?.blocked||0}}
async function setState(title,changes){const n=nums.get(title);if(!n)throw new Error("Open the chat again.");await api("/api/thread_state",{number:n.number,...changes});refresh()}
let watching=null;
function callBar(list){let bar=$("callbar");const c=list.find(c=>c.status!=="ended"&&c.status!=="lost");
 if(!c){bar?.remove();return false}
 if(!bar){bar=el("");bar.id="callbar";bar.append(document.createElement("span"),document.createElement("button"));$("s").append(bar)}
 bar.firstChild.textContent=(c.status==="talking"?"On call with ":c.status==="incoming"?"Call from ":"Calling ")+(c.name||c.number);
 const end=bar.lastChild;end.textContent=c.status==="incoming"?"Decline":"End";
 end.onclick=()=>api("/api/call_action",{id:c.id,action:c.status==="incoming"?"decline":"end"}).catch(e=>alertBar(e.message));return true}
// polls only while a call is being placed or is running
function watchCall(){clearInterval(watching);let quiet=0;watching=setInterval(async()=>{try{quiet=callBar((await api("/api/call")).calls)?0:quiet+1}catch(e){quiet++}if(quiet>15)clearInterval(watching)},1000)}
async function dial(title,name){if(offline)return alertBar("Your iPhone is not connected.");const n=nums.get(title);if(!n||!confirm("Call "+name+" through the iPhone?"))return;
 const body={number:n.number,name};
 try{try{await api("/api/dial",body)}catch(e){if(!e.confirm)throw e;if(!confirm(e.message))return;await api("/api/dial",{...body,confirm:true})}
  alertBar("Calling "+name+"…",true);watchCall()}
 catch(e){alertBar("Couldn’t call. "+e.message)}}
window.bridge={state,set:setState,dial,number:t=>nums.get(t)?.number,contacts:()=>contacts,title:titleFor,postMessage(s){const m=JSON.parse(s);
 if(["drag","size","close","min","max","bt"].includes(m.t))window.ipc&&window.ipc.postMessage(m.t);else if(m.t==="open")refresh();else if(m.t==="send")send(m.chat,m.text)}};
document.addEventListener("input",e=>{if(e.target.id==="q")refresh()});
// after signing in, the screen only returns if the iPhone stays disconnected; chats keep loading behind it
let gone=0,showing=false,dismissed=false,offline=false;
const linked=s=>s.paired!==false&&!!(s.connected||s.listening);
// without the iPhone the saved chats can be read, but nothing can be typed, sent or called
function setOffline(off){offline=off;const i=$("msg");i.readOnly=off;i.placeholder=off?"Not connected":"iMessage"}
async function status(){if(showing||!localStorage.signedInV8)return;
 try{const s=await api("/api/status");
  setOffline(!linked(s));
  if(!offline){gone=0;dismissed=false;return}
  gone=s.paired===false?3:gone+1;
  if(gone>=3&&!dismissed){showing=true;await window.showSetup(api,true);showing=false;dismissed=true;status()}}catch(e){}}
// once per visit: fetch the contacts from the iPhone afresh, with a bar above the bottom buttons
async function syncContacts(){
 const bar=document.createElement("div");bar.id="sync";bar.innerHTML="<span>Syncing Contacts from iPhone…</span><i><u></u></i>";$("s").append(bar);
 const line=bar.querySelector("u"),began=Date.now();
 // the iPhone reports no progress, so the line slows as it goes and fills when the contacts arrive
 const run=line.animate([{transform:"scaleX(0)"},{transform:"scaleX(.6)",offset:.2},{transform:"scaleX(.92)"}],{duration:30000,easing:"ease-out",fill:"forwards"});
 const wait=ms=>new Promise(r=>setTimeout(r,ms));
 try{contacts=await api("/api/contacts?refresh=1");await refresh();
  await wait(Math.max(0,900-(Date.now()-began)));
  const from=getComputedStyle(line).transform;run.cancel();line.animate([{transform:from},{transform:"scaleX(1)"}],{duration:250,fill:"forwards"});await wait(500)}
 catch(e){console.error(e);run.cancel();bar.querySelector("span").textContent="Couldn’t sync contacts. Check Sync Contacts on your iPhone.";bar.querySelector("i").remove();await wait(4500)}
 bar.remove()}
(async()=>{
 // whatever happens, the screen is shown
 if(localStorage.signedInV8)setTimeout(()=>document.getElementById("boot")?.remove(),9000);
 // the very first time: no messages are loaded until the person has signed in
 const signIn=!localStorage.signedInV8;
 if(signIn)await window.showSetup(api);
 else{ // later: give the iPhone a few seconds to connect, and only if it does not, ask before showing saved chats
  let s={};for(const until=Date.now()+8000;;){try{s=await api("/api/status",null,3000)}catch(e){}
   if(linked(s)||s.paired===false||Date.now()>until)break;await new Promise(r=>setTimeout(r,500))}
  if(!linked(s)){setOffline(true);await window.showSetup(api,true);dismissed=true}
  document.getElementById("boot")?.remove()}
 try{contacts=await api("/api/contacts")}catch(e){}
 await refresh();
 let synced=false;const visit=()=>{if(synced||offline||showing)return;synced=true;syncContacts()};
 if(signIn)window.reveal();
 const to=hp.get("to");
 if(to){let title=[...nums].find(([,n])=>n.key===norm(to))?.[0];
  if(!title){const c=contactFor(norm(to));title=c?c.name:to;nums.set(title,{number:to,key:norm(to)})}
  show(title);if(hp.get("body")){$("msg").value=hp.get("body")}}
 status().then(visit);setInterval(refresh,3000);setInterval(()=>status().then(visit),5000);
 setInterval(async()=>{try{contacts=await api("/api/contacts")}catch(e){}},300000);
})();
})();
