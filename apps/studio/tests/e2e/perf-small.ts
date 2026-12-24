// Small-only replay of perf.ts's 20×20 keyboard toggle. No build, cold-load,
// network or large-Grid work. Optional Chrome tracing / sampled CPU profile
// are diagnostic runs; keep an uninstrumented run for latency comparisons.
// bun perf-small.ts <public> --runs 9 --json small.json [--trace] [--profile]
// --svg-profile: separate diagnostic run (never --strict). Per-toggle SVG path
// calls include detached initialization, actual attribute changes and object
// retention. Cloned template attributes are not attribute API calls.
import { writeFileSync, readFileSync } from "fs";
import { e2eTmp, Cdp, clickControl, defaultPublicDir, openInspector, resizeGrid, serveStatic, setDisclosure, sleep } from "./lib.ts";
import { deriveMs, stats, sampleErrors } from "./perf-gate.ts";
import { taskWindow } from "./perf-small-tasks.ts";
import { installSvgProfile } from "./perf-svg-profile.ts";

const args = process.argv.slice(2);
const opt = (key: string) => args[args.indexOf(key) + 1];
const runs = args.includes("--runs") ? Number(opt("--runs")) : 9;
const rate = args.includes("--cpu") ? Number(opt("--cpu")) : 4;
const dir = args[0]?.startsWith("--") ? defaultPublicDir() : args[0] ?? defaultPublicDir();
const output = args.includes("--json") ? opt("--json") : `${e2eTmp}/perf-small.json`;
const diagnostic = args.some(a => ['--trace', '--profile', '--dom-profile', '--svg-profile', '--invalidation', '--css-coarse-fix', '--check-coarse'].includes(a) || a.startsWith('--disable-'));
if (diagnostic && args.includes('--strict')) throw new Error('diagnostic probes cannot be combined with --strict; run an uninstrumented timing gate separately');
if (!Number.isInteger(runs) || runs < 1) throw new Error("invalid --runs");
const srv = serveStatic(dir, Number(process.env.E2E_PORT ?? 9695));
if (args.includes("--css-coarse-fix")) {
  for (const path of new Bun.Glob("assets/*.css").scanSync({cwd:dir})) {
    const css=readFileSync(dir+"/"+path,"utf8");
    srv.override.set("/"+path,css.replaceAll("html:has(.shell.coarse)",".shell.coarse"));
  }
}
const c = await Cdp.launch({ port: Number(process.env.E2E_DEVTOOLS_PORT ?? 9696), profile: `${e2eTmp}/perf-small-chrome`, width: 1366, height: 768 });
const trace: any[] = [];
const samples: any[] = [];
try {
  await c.p("Runtime.enable");
  await c.p("Page.enable");
  await c.p("Emulation.setCPUThrottlingRate", { rate });
  await c.navigate(srv.url);
  await c.startDocument();
  await openInspector(c, "Design");
  await setDisclosure(c, "#studio-source-section > summary");
  await resizeGrid(c, 20);
  await c.waitFor(`document.querySelector('#cols').value === '20' && document.querySelector('#rows').value === '20' && !document.querySelector('[data-testid=canvas-wrap].updating')`);
  await sleep(700);
  const build = await c.ev(`document.querySelector('meta[name=knot-build]').content`);
  if (args.includes("--disable-root-has") || args.includes("--disable-all-has") || args.includes("--disable-theme-has") || args.includes("--disable-coarse-has")) {
    const sheets = await c.ev(`(() => {
      const removed=[]; const visit=sheet=> { for(let i=sheet.cssRules.length-1;i>=0;i--) {
        const r=sheet.cssRules[i];
        if(r.selectorText && ${args.includes("--disable-all-has") ? "/:has\\(/" : args.includes("--disable-theme-has") ? "/:has\\(input.theme-controller/" : args.includes("--disable-coarse-has") ? "/html:has\\(.shell.coarse/" : "/(?:html|:root).*:has\\(/"}.test(r.selectorText)) { removed.push(r.selectorText); sheet.deleteRule(i); }
        else if(r.cssRules) visit(r);
      }}; return [...document.styleSheets].map(sheet=> {visit(sheet); return {path:new URL(sheet.href).pathname,text:[...sheet.cssRules].map(r=>r.cssText).join('\\n'),removed};});
    })()`);
    console.log("DIAGNOSTIC removed rules:", sheets.flatMap((s:any)=>s.removed));
    for (const sheet of sheets) srv.override.set(sheet.path,sheet.text);
    await c.p("Network.enable"); await c.p("Network.setBypassServiceWorker",{bypass:true}); await c.p("Network.setCacheDisabled",{cacheDisabled:true});
    await c.navigate(srv.url+"/?css-probe=1"); await sleep(200);
    await c.startDocument(); await openInspector(c,"Design"); await setDisclosure(c,"#studio-source-section > summary");
    await resizeGrid(c, 20); await sleep(700);
  }
  await c.ev(`(() => {
    window.__smallTasks = [];
    const collect = entries => { for (const e of entries) __smallTasks.push({start:e.startTime,dur:e.duration}); };
    const taskObserver = new PerformanceObserver(l => collect(l.getEntries()));
    taskObserver.observe({type:'longtask'});
    const taskWindow = (${taskWindow.toString()});
    window.__smallArm = (id) => new Promise(resolve => {
      let start = null, first = 0, last = 0, paint = 0, muts = 0;
      const mutations = {};
      const key = e => {
        if (start !== null || e.key !== 'Enter') return;
        start = e.timeStamp; performance.mark('small-start-'+id);
      };
      window.addEventListener('keydown',key,true);
      const mo = new MutationObserver(records => {
        if (start === null || records.every(r => r.type==='attributes' && ['title','data-derive-timings'].includes(r.attributeName))) return;
        last = performance.now(); if (!first) { first=last; performance.mark('small-dom-'+id); }
        muts++;
        for (const r of records) {
          const e = r.target instanceof Element ? r.target : r.target.parentElement;
          const group = e?.closest('.strands') ? 'strands' : e?.closest('[data-testid=statusbar]') ? 'status' : 'canvas-other';
          const name = group+':'+r.type+':'+(r.attributeName||''); mutations[name]=(mutations[name]||0)+1;
        }
        requestAnimationFrame(() => setTimeout(() => { paint=performance.now(); performance.mark('small-paint-'+id); },0));
      });
      for (const root of document.querySelectorAll('[data-testid=canvas-wrap],[data-testid=statusbar]')) mo.observe(root,{subtree:true,childList:true,attributes:true,characterData:true});
      const began=performance.now();
      const timer=setInterval(() => {
        const timeout=performance.now()-began>10000;
        if (!timeout && !(start!==null && paint>=last && last && performance.now()-last>300 && !document.querySelector('[data-testid=canvas-wrap].updating'))) return;
        clearInterval(timer); mo.disconnect(); window.removeEventListener('keydown',key,true);
        const completion=performance.now();
        collect(taskObserver.takeRecords());
        performance.mark('small-complete-'+id);
        resolve({id,timeout,latency:paint-start,commit:first-start,last:last-start,muts,mutations,
          completion:completion-start,postPaintQuiet:completion-paint,
          derive:${deriveMs},
          ...taskWindow(__smallTasks,start,paint,completion),eventTiming:0});
      },20);
    });
  })()`);
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  if (args.includes('--svg-profile')) await c.ev(`window.__svgProfile = (${installSvgProfile.toString()})(), true`);
  if (args.includes("--dom-profile")) await c.ev(`(() => {
    window.__domCosts={};
    const wrap=(proto,key)=>{const fn=proto[key]; if(typeof fn!=='function')return; proto[key]=function(...args){const a=performance.now();try{return fn.apply(this,args);}finally{const x=__domCosts[key]??={calls:0,ms:0};x.calls++;x.ms+=performance.now()-a;}}};
    for(const key of ['setAttribute','removeAttribute','replaceWith','remove','append','prepend','insertAdjacentHTML'])wrap(Element.prototype,key);
    for(const key of ['appendChild','insertBefore','removeChild','replaceChild','cloneNode'])wrap(Node.prototype,key);
  })()`);
  if (args.includes("--check-coarse")) {
    const before=await c.ev(`document.documentElement.classList.contains('knot-coarse')`);
    const point=await c.ev(`(() => { const r=document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
    await c.p("Emulation.setTouchEmulationEnabled",{enabled:true,maxTouchPoints:1});
    await c.p("Input.dispatchTouchEvent",{type:"touchStart",touchPoints:[{...point,id:91}]});
    await c.p("Input.dispatchTouchEvent",{type:"touchEnd",touchPoints:[]});
    await c.waitFor(`document.documentElement.classList.contains('knot-coarse')`);
    await setDisclosure(c,'summary[aria-controls="studio-application-menu"]');
    await clickControl(c,'a[href="/settings"]');
    await c.waitFor(`document.querySelector('#set-lang')`);
    const height=await c.ev(`document.querySelector('#set-lang').getBoundingClientRect().height`);
    if(before || height<44)throw new Error('global touch sizing failed: '+height);
    console.log('PASS touch/pen global class persists to Settings; language control height '+height);
    c.close(); srv.stop(); process.exit(0);
  }
  // Match perf.ts: the first measured toggle is deliberately not discarded.
  if (args.includes("--trace")) {
    c.on("Tracing.dataCollected", p => trace.push(...p.value));
    await c.send("Tracing.start", { categories: "devtools.timeline,v8,blink.user_timing,disabled-by-default-devtools.timeline" + (args.includes("--invalidation") ? ",disabled-by-default-devtools.timeline.invalidationTracking" : ""), options: "record-as-much-as-possible" });
  }
  if (args.includes("--profile")) {
    await c.p("Profiler.enable");
    await c.p("Profiler.setSamplingInterval", { interval: 500 });
    await c.p("Profiler.start");
  }
  for (let i = 0; i < runs; i++) {
    if(args.includes('--svg-profile'))await c.ev(`__svgProfile.begin(),true`);
    if(args.includes("--dom-profile"))await c.ev(`window.__domCosts={},true`);
    await c.ev(`window.__smallResult=__smallArm(${i}),true`);
    await c.key("Enter", "Enter", 13, 0, "\r");
    samples.push(await c.ev(`window.__smallResult`));
    if(args.includes('--svg-profile'))samples.at(-1).svgProfile=await c.ev(`__svgProfile.end()`);
    if(args.includes("--dom-profile"))samples.at(-1).domCosts=await c.ev(`__domCosts`);
    await sleep(150);
  }
  if (args.includes("--profile")) {
    const {profile} = await c.p("Profiler.stop");
    writeFileSync(output + ".cpuprofile", JSON.stringify(profile));
  }
  if (args.includes("--trace")) {
    const complete = new Promise<void>(r => c.on("Tracing.tracingComplete", () => r()));
    await c.send("Tracing.end"); await complete;
    writeFileSync(output + ".trace.json", JSON.stringify({traceEvents:trace}));
  }
  const errors = [...sampleErrors(samples, runs), ...c.exceptions];
  const traceStages=trace.filter(e=>e.name?.startsWith('small-start-')).map(start=>{
    const id=start.name.split('-').at(-1);
    const dom=trace.find(e=>e.name==='small-dom-'+id);
    const paint=trace.filter(e=>e.name==='small-paint-'+id).at(-1);
    if(!dom||!paint)return {id,error:'missing trace marks'};
    const post:Record<string,number>={};
    for(const e of trace.filter(e=>e.pid===start.pid&&e.tid===start.tid&&e.ph==='X'&&e.ts<paint.ts&&e.ts+e.dur>dom.ts
      && ['UpdateLayoutTree','Layout','PrePaint','Paint','Layerize','FunctionCall','Commit'].includes(e.name))) {
      post[e.name]=(post[e.name]??0)+(Math.min(e.ts+e.dur,paint.ts)-Math.max(e.ts,dom.ts))/1000;
    }
    return {id,preDom:(dom.ts-start.ts)/1000,postDom:(paint.ts-dom.ts)/1000,post,
      styledElements:trace.filter(e=>e.pid===start.pid&&e.tid===start.tid&&e.name==='UpdateLayoutTree'&&e.ts>=dom.ts&&e.ts<paint.ts).map(e=>e.args.elementCount)};
  });
  const result = { build, dir, cpu: rate, runs, diagnostic, svgProfile: args.includes('--svg-profile'), browser: await c.send('Browser.getVersion'), trace: args.includes("--trace"), profile: args.includes("--profile"),
    probes:args.filter(a=>a.startsWith('--')&&!['--runs','--cpu','--json','--strict','--trace','--profile'].includes(a)),traceStages,
    samples, latency: stats(samples.map(s=>s.latency)), commit: stats(samples.map(s=>s.commit)),
    derive: stats(samples.map(s=>s.derive)), preDomOther: samples.every(s=>s.commit>=s.derive) ? stats(samples.map(s=>s.commit-s.derive)) : null,
    postDom: stats(samples.map(s=>s.latency-s.commit)), longestTask: Math.max(...samples.map(s=>s.longest)),
    postPaintLongestTask: Math.max(...samples.map(s=>s.postPaintLongest)),
    postPaintLongtasks: samples.reduce((n,s)=>n+s.postPaintLongtasks,0),
    postPaintTaskTime: stats(samples.map(s=>s.postPaintTaskTime)),
    dom: await c.p("Memory.getDOMCounters"), errors };
  writeFileSync(output, JSON.stringify(result,null,2));
  console.log(JSON.stringify({...result,samples:undefined},null,2));
  console.log(diagnostic ? 'DIAGNOSTIC ONLY — instrumented/probed timings are not gate results' : `${result.latency.p90<100?'PASS':'FAIL'} small CPU×${rate} p90 < 100 ms; ${result.longestTask<=100?'PASS':'FAIL'} longest task <= 100 ms`);
  if (errors.length || (args.includes("--strict") && (result.latency.p90>=100 || result.longestTask>100))) process.exitCode=1;
} finally { c.close(); srv.stop(); }
