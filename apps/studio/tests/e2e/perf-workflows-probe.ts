// Browser-side instrumentation, installed before the release's Wasm starts.
// Strings deliberately contain plain JS: no transpiler or application test hook.
export const PROBE = String.raw`
(() => {
  const p = window.__workflows = { tasks: [], memories: [], errors: [], active: null };
  p.longtaskSupported = PerformanceObserver.supportedEntryTypes.includes('longtask');
  const recordTasks = entries => p.tasks.push(...entries.map(e => ({start:e.startTime,duration:e.duration})));
  const taskObserver = p.longtaskSupported ? new PerformanceObserver(l => recordTasks(l.getEntries())) : null;
  taskObserver?.observe({type:'longtask',buffered:true});
  addEventListener('error', e => p.errors.push(e.message || 'resource error'), true);
  addEventListener('unhandledrejection', e => p.errors.push(String(e.reason)));
  const homeObserver = new MutationObserver(() => {
    if (!document.querySelector('[data-testid=document-home]')) return;
    homeObserver.disconnect();
    requestAnimationFrame(() => setTimeout(() => { p.coldHomeReadyMs = performance.now(); },0));
  });
  homeObserver.observe(document,{subtree:true,childList:true});
  // WeakRefs observe exported linear memory without keeping retired instances alive.
  const remember = result => {
    const instance = result.instance || result;
    for (const value of Object.values(instance.exports || {})) if (value instanceof WebAssembly.Memory && !p.memories.some(r => r.deref() === value)) p.memories.push(new WeakRef(value));
    return result;
  };
  for (const name of ['instantiate','instantiateStreaming']) {
    const original = WebAssembly[name];
    WebAssembly[name] = async function(...args) { return remember(await original.apply(this,args)); };
  }
  window.showOpenFilePicker = async () => {
    if (!p.pick) throw new Error('missing workflow Document');
    const file = new File([p.pick.text], p.pick.name, {type:'application/vnd.knot+json'});
    return [{kind:'file',name:file.name,getFile:async()=>file,queryPermission:async()=>'granted',requestPermission:async()=>'granted'}];
  };
  delete window.showSaveFilePicker;
  p.memory = () => {
    const bytes = p.memories.map(r => r.deref()).filter(Boolean).map(m => m.buffer.byteLength);
    if (!bytes.length || bytes.some(n => !(n > 0))) throw new Error('missing Wasm memory capacity sample');
    return {instances:bytes.length,capacities:bytes,capacityBytes:bytes.reduce((a,b)=>a+b,0)};
  };
  p.arm = ({name,root,ready,done,events=['keydown','click','change','input'],quiet=400,timeout=60000}) => {
    if (p.active) throw new Error('overlapping workflow samples');
    const readyFn = ready, doneFn = done;
    const s = p.active = { name, t0:null, firstReady:null, lastMutation:0, lastPaint:null, mutations:0, geometryMutations:0, viewBoxMutations:0, frames:[], duplicateFrameCallbacks:0, gestureFrames:[], gestureEnd:null };
    let previous = null, frame, interval, observer, predicateError = null;
    const start = () => { if (s.t0 === null) s.t0 = performance.now(); };
    for (const event of events) addEventListener(event,start,true);
    const paint = () => requestAnimationFrame(() => setTimeout(() => {
      if (s.t0 !== null) s.lastPaint = performance.now();
    },0));
    observer = new MutationObserver(records => {
      if (s.t0 === null || !records.some(r => {
        const e = r.target instanceof Element ? r.target : r.target.parentElement;
        return (e?.closest(root) || [...r.addedNodes].some(n => n instanceof Element && (n.matches(root) || n.querySelector(root))))
          && !(r.type === 'attributes' && r.attributeName === 'title');
      })) return;
      s.mutations++;
      s.viewBoxMutations += records.filter(r => r.type === 'attributes' && r.attributeName === 'viewBox' && r.target.matches('[data-testid=canvas-wrap] svg.canvas')).length;
      if (records.some(r => {
        const e = r.target instanceof Element ? r.target : r.target.parentElement;
        return e?.closest('.strands') || [...r.addedNodes].some(n => n instanceof Element && (n.matches('.strands') || n.querySelector('.strands')));
      })) s.geometryMutations++;
      s.lastMutation = performance.now(); paint();
    });
    observer.observe(document.documentElement,{subtree:true,childList:true,attributes:true,characterData:true});
    const tick = timestamp => {
      if (s.t0 !== null) {
        const now = performance.now();
        if (previous === timestamp) {
          // Chromium can run another callback with the same presentation tick
          // after a blocked frame. It is not a second presented frame: count it
          // diagnostically without inflating cadence with a zero-length interval.
          s.duplicateFrameCallbacks++;
        } else if (previous !== null) {
          s.frames.push(timestamp-previous);
          if (s.gestureEnd === null) s.gestureFrames.push(timestamp-previous);
        } else s.firstFrameDelayMs = now-s.t0;
        previous = timestamp;
        try {
          if (s.firstReady === null && s.mutations && readyFn()) {
            s.firstReady = -1;
            setTimeout(() => { s.firstReady = performance.now(); s.lastPaint = Math.max(s.lastPaint || 0,s.firstReady); },0);
          }
        } catch(e) { predicateError = e; }
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    const armed = performance.now();
    s.result = new Promise((resolve,reject) => {
      const finish = (timedOut,error) => {
        // Predicates may inspect active.geometryMutations: evaluate before cleanup.
        let idle = false;
        try { idle = doneFn(); } catch(e) { error = error || e; }
        clearInterval(interval); cancelAnimationFrame(frame); observer.disconnect();
        for (const event of events) removeEventListener(event,start,true);
        p.active = null;
        if (error) { reject(error); return; }
        const end = performance.now();
        if (taskObserver) recordTasks(taskObserver.takeRecords());
        const tasks = p.tasks.filter(t => s.t0 !== null && t.start + t.duration >= s.t0 && t.start <= end);
        resolve({name,firstReadyMs:s.firstReady > 0 ? s.firstReady-s.t0 : null,finalPaintMs:s.lastPaint === null ? null : s.lastPaint-s.t0,
          completionMs:s.t0 === null ? null : end-s.t0,timeout:timedOut,idle,mutations:s.mutations,geometryMutations:s.geometryMutations,viewBoxMutations:s.viewBoxMutations,
          frames:s.frames,duplicateFrameCallbacks:s.duplicateFrameCallbacks,firstFrameDelayMs:s.firstFrameDelayMs,gestureFrames:s.gestureFrames,longestTaskMs:Math.max(0,...tasks.map(t=>t.duration)),longtasks:tasks.length});
      };
      interval = setInterval(() => {
        try {
          const now = performance.now();
          if (predicateError) finish(false,predicateError);
          else if (now-armed > timeout) finish(true);
          else if (s.firstReady > 0 && s.lastPaint >= s.lastMutation && now-s.lastMutation >= quiet && doneFn()) finish(false);
        } catch(e) { finish(false,e); }
      },20);
    });
    p.result = s.result;
    return true;
  };
})();
`;
