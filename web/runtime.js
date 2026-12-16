// HTML-first runtime; server HTML is trusted.
export function parseAction(raw) {
  if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(raw || '')) throw new Error('Invalid action name');
  return raw;
}
export function readModel(el) {
  return el.type === 'checkbox' ? el.checked : el.value;
}
function rootOf(el) { return el.closest('[data-rustwire]'); }
function restore(root, html) {
  const content = root.querySelector('[data-wire-content]');
  const active = document.activeElement;
  const model = content.contains(active) && (active.getAttribute('wire:model.live') || active.getAttribute('wire:model'));
  const selection = model && typeof active.selectionStart === 'number' ? [active.selectionStart, active.selectionEnd] : null;
  const currentValue = model ? readModel(active) : null;
  const dirty = model && pending.get(root)?.has(model);
  content.innerHTML = html;
  if (model) {
    const next = [...content.querySelectorAll('[wire\\:model], [wire\\:model\\.live]')].find(el => (el.getAttribute('wire:model.live') || el.getAttribute('wire:model')) === model);
    if (next) { if (dirty) { if (next.type === 'checkbox') next.checked = currentValue; else next.value = currentValue; } next.focus(); if (selection && typeof next.setSelectionRange === 'function') { try { next.setSelectionRange(...selection); } catch {} } }
  }
  for (const el of content.querySelectorAll('[wire\\:model], [wire\\:model\\.live]')) {
    const name = el.getAttribute('wire:model.live') || el.getAttribute('wire:model');
    if (pending.get(root)?.has(name)) { const v = pending.get(root).get(name); if (el.type === 'checkbox') el.checked = v; else el.value = v; }
  }
}
const pending = new WeakMap(), queues = new WeakMap(), timers = new WeakMap();
function remember(root, name, value) { if (!pending.has(root)) pending.set(root,new Map()); pending.get(root).set(name,value); }
function loading(root, active) { root.querySelectorAll('[wire\\:loading]').forEach(el=>el.hidden=!active); root.setAttribute('aria-busy',String(active)); }
function showError(root, msg) { const el=root.querySelector('[data-wire-error]'); el.textContent=msg; el.hidden=!msg; }
function dispatch(root, action = null) {
  clearTimeout(timers.get(root));
  const models = Object.fromEntries(pending.get(root) || []); pending.set(root,new Map());
  const task = async () => {
    loading(root,true); showError(root,'');
    try {
      const res=await fetch('/rustwire/update',{method:'POST',credentials:'same-origin',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:root.dataset.rustwire,token:root.dataset.token,revision:Number(root.dataset.revision),models,action,args:null})});
      const data=await res.json();
      if(!res.ok) throw new Error(data.error || ('HTTP '+res.status));
      root.dataset.revision=String(data.revision); restore(root,data.html);
    } catch(err) { for (const [k,v] of Object.entries(models)) if (!pending.get(root)?.has(k)) remember(root,k,v); showError(root,err.message || 'Request failed'); }
    finally { loading(root,false); }
  };
  const chain=(queues.get(root)||Promise.resolve()).then(task); queues.set(root,chain); return chain;
}
export function install(doc=document) {
  doc.addEventListener('click',e=>{ const el=e.target.closest?.('[wire\\:click]'); if(!el) return; const root=rootOf(el); if(!root)return; e.preventDefault(); try {dispatch(root,parseAction(el.getAttribute('wire:click')));} catch(err){showError(root,err.message);} });
  doc.addEventListener('submit',e=>{ const el=e.target.closest?.('[wire\\:submit]'); if(!el)return; const root=rootOf(el); if(!root)return; e.preventDefault(); try{dispatch(root,parseAction(el.getAttribute('wire:submit')));}catch(err){showError(root,err.message);} });
  const onInput=e=>{ const el=e.target; const live=el.getAttribute?.('wire:model.live'); const name=live||el.getAttribute?.('wire:model'); const root=name&&rootOf(el); if(!root)return; remember(root,name,readModel(el)); if(live){clearTimeout(timers.get(root));timers.set(root,setTimeout(()=>dispatch(root),250));} };
  doc.addEventListener('input',onInput);
  doc.addEventListener('change',e=>{if(e.target.matches?.('select,input[type=checkbox],input[type=radio]'))onInput(e);});
}
if (typeof document !== 'undefined') install();
