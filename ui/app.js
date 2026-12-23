// Compass arayuzu. Cerceve yok: acilis hizi icin tek modul.
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const el = h => { const t = document.createElement('template'); t.innerHTML = h.trim(); return t.content.firstElementChild; };
const P = {
  wifi: 'M3.500 9.500a12.500 12.500 0 0 1 17 0M6.500 13a8 8 0 0 1 11 0M9.500 16.500a3.600 3.600 0 0 1 5 0M12 19.500h.01',
  back: 'm15 5-7 7 7 7', fwd: 'm9 5 7 7-7 7', chev: 'm9 6 6 6-6 6', up: 'M12 19V5m-6 6 6-6 6 6', plus: 'M12 5v14M5 12h14', x: 'm6 6 12 12M18 6 6 18', check: 'm5 12.500 4.500 4.500L19 7.500',
  search: 'M10.500 17a6.500 6.500 0 1 0 0-13 6.500 6.500 0 0 0 0 13zM20 20l-4.800-4.800', list: 'M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01', grid: 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z', cols: 'M3 5h18v14H3zM9 5v14M15 5v14',
  side: 'M3 5h18v14H3zM9 5v14', split: 'M3 5h18v14H3zM12 5v14', more: 'M5 12h.01M12 12h.01M19 12h.01', info: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 8h.01',
  home: 'M4 11 12 4l8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z', desktop: 'M3 5h18v11H3zM9 20h6M12 16v4', doc: 'M6 3h8l5 5v13H6zM14 3v5h5', download: 'M12 4v11m-5-5 5 5 5-5M5 20h14', image: 'M4 5h16v14H4zM8.500 11a1.500 1.500 0 1 0 0-3 1.500 1.500 0 0 0 0 3zM4 17l5-4 3 2 4-5 4 5', music: 'M9 18V6l10-2v12M9 18a2.500 2.500 0 1 1-5 0 2.500 2.500 0 0 1 5 0zM19 16a2.500 2.500 0 1 1-5 0 2.500 2.500 0 0 1 5 0z', video: 'M3 6h12v12H3zM15 10l6-3v10l-6-3',
  drive: 'M4 14 6.500 5h11L20 14v5H4zM4 14h16M16 16.500h.01', usb: 'M8 3h8v7H8zM6 10h12v11H6zM11 6v1M13 6v1', folder: 'M3 6h6l2 2h10v11H3z', star: 'm12 4 2.500 5.200 5.700.8-4.100 4 1 5.700-5.100-2.700-5.100 2.700 1-5.700-4.100-4 5.700-.8z',
  trash: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5', copy: 'M9 9h11v11H9zM5 15H4V4h11v1', cut: 'M8 8l12 10M8 16 20 6M6 9a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM6 20a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z', paste: 'M8 5H5v16h14V5h-3M9 3h6v4H9z', edit: 'M4 20h4L19 9l-4-4L4 16zM13 7l4 4', eye: 'M2 12s3.500-6 10-6 10 6 10 6-3.500 6-10 6S2 12 2 12zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z',
  zip: 'M5 3h14v18H5zM12 3v2M12 7v2M12 11v2M10.500 16h3v3h-3z', open: 'M14 4h6v6M20 4l-9 9M18 14v6H4V6h6', pie: 'M12 3v9h9a9 9 0 1 1-9-9zM15 3.500A9 9 0 0 1 20.500 9H15z', dup: 'M8 8h12v12H8zM4 16V4h12M12 14l1.500 1.500L17 12', backup: 'M4 12a8 8 0 1 0 2.500-5.800L4 8.500M4 4v4.500h4.500M12 8v4l3 2', share: 'M12 15V3m-4 4 4-4 4 4M6 11H5v10h14V11h-1', sync: 'M4 9h13l-3-4M20 15H7l3 4', gear: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM12 3v3M12 18v3M3 12h3M18 12h3M5.600 5.600l2.100 2.100M16.300 16.300l2.100 2.100M18.400 5.600l-2.100 2.100M7.700 16.300l-2.100 2.100', tools: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 9a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM9 19a2 2 0 1 0 0-4 2 2 0 0 0 0 4z',
  hash: 'M9 4 7 20M17 4l-2 16M4 9h16M4 15h16', upload: 'M12 16V5m-5 5 5-5 5 5M5 20h14', send: 'M21 3 3 10l7 3 3 7zM10 13 21 3', undo: 'M9 7H15a5 5 0 0 1 0 10H8M9 7l3-3M9 7l3 3', pause: 'M8 5v14M16 5v14', play: 'M7 5v14l11-7z', clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2', select: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 12l3 3 5-6',
};
const I = n => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true"><path d="${P[n] || P.doc}"/></svg>`;
const store = { get: (k, d) => { try { return JSON.parse(localStorage['p.' + k]) ?? d } catch { return d } }, set: (k, v) => { try { localStorage['p.' + k] = JSON.stringify(v) } catch { } } };
const nf = new Intl.NumberFormat('tr'), n1 = new Intl.NumberFormat('tr', { maximumFractionDigits: 1 });
const size = b => { if (b < 0 || b == null) return '—'; if (b < 1024) return b + ' B'; let u = -1; do { b /= 1024; u++ } while (b >= 1000 && u < 4); return n1.format(b) + ' ' + ['KB', 'MB', 'GB', 'TB', 'PB'][u] };
const df = new Intl.DateTimeFormat('tr', { day: 'numeric', month: 'short', year: 'numeric' }), tf = new Intl.DateTimeFormat('tr', { hour: '2-digit', minute: '2-digit' });
let today = new Date().setHours(0, 0, 0, 0) / 1000;
const date = t => { if (!t) return '—'; const d = new Date(t * 1000); if (t >= today && t < today + 86400) return 'Bugün ' + tf.format(d); if (t >= today - 86400 && t < today) return 'Dün ' + tf.format(d); return df.format(d) };
const mac = /Mac|iPhone|iPad/.test(navigator.platform), K = s => mac ? s.replace('Ctrl+', '⌘').replace('Shift+', '⇧').replace('Alt+', '⌥') : s;
const phone = matchMedia('(max-width:760px)'), touch = matchMedia('(pointer:coarse)');

// ---- Sunucu ----
class Err extends Error { constructor(m, s) { super(m); this.status = s } }
async function api(url, body, method) {
  let r;
  try { r = await fetch('/api/' + url, body === undefined ? {} : { method: method || 'POST', headers: { 'content-type': 'application/json', 'x-compass': '1' }, body: JSON.stringify(body) }) }
  catch { throw new Err('Sunucuya ulaşılamıyor', 0) }
  const d = await r.json().catch(() => ({}));
  if (r.status === 401 && url !== 'login') { login(); throw new Err('Oturum gerekli', 401) }
  if (!r.ok) throw new Err(d.error || 'İşlem başarısız', r.status);
  return d;
}
const q = encodeURIComponent;
const run = async f => { try { return await f() } catch (e) { if (e.status !== 401) toast(e.message, { err: true }) } };

let me, sep = '/', jobs = [], index = {}, undoN = 0, clip = null, uploads = [];
const pref = { view: 'grid', sort: 'n', desc: false, hidden: false, theme: 'auto', acc: 'mavi', side: true, insp: true, gs: 84, motion: 'auto', ...store.get('pref', {}) };
const save = () => store.set('pref', pref);
const paint = () => { const d = document.documentElement.dataset; pref.theme === 'auto' ? delete d.theme : d.theme = pref.theme; d.acc = pref.acc; document.documentElement.classList.toggle('still', still()); document.documentElement.style.setProperty('--gs', pref.gs + 'px') };
// ---- Hareket: yalnizca transform/opacity canlanir, girdi hicbir zaman beklemez ----
const calm = matchMedia('(prefers-reduced-motion:reduce)'), still = () => pref.motion === 'off' || pref.motion !== 'on' && calm.matches;
const OUT = 'cubic-bezier(.22,.9,.24,1)', SPRING = CSS.supports('transition-timing-function', 'linear(0,1)') ? 'linear(0,.011,.043,.092 5.2%,.306 10.8%,.65 18.6%,.79 22.4%,.895 26.300%,.97 30.600%,1.018 35.500%,1.039 41%,1.039 47%,1.008 65%,.999 80%,1)' : OUT;
const fx = (e, k, o) => e?.animate && !still() ? e.animate(k, { duration: 240, easing: OUT, fill: 'backwards', ...o }) : null;
const leave = (e, k, ms = 140) => { if (!e || e.classList.contains('bye')) return; e.classList.add('bye'); const a = fx(e, k, { duration: ms, easing: 'ease-in', fill: 'forwards' }); a ? a.finished.catch(() => { }).then(() => e.remove()) : e.remove() };
paint();

// ---- Yol ve tur ----
const join = (d, n) => d.endsWith(sep) ? d + n : d + sep + n;
const base = p => { const t = p.replace(/[\\/]+$/, ''); return t.slice(Math.max(t.lastIndexOf('/'), t.lastIndexOf('\\')) + 1) || p };
const dirOf = p => { const t = p.replace(/[\\/]+$/, ''), i = Math.max(t.lastIndexOf('/'), t.lastIndexOf('\\')); return i <= 0 ? sep === '/' ? '/' : t : /^[A-Za-z]:$/.test(t.slice(0, i)) ? t.slice(0, i) + sep : t.slice(0, i) };
const ext = n => { const i = n.lastIndexOf('.'); return i > 0 ? n.slice(i + 1).toLowerCase() : '' };
const KINDS = { image: ['Resim', '#248a3d', 'jpg jpeg png gif webp bmp svg heic avif tif tiff raw psd ico'], video: ['Video', '#8944ab', 'mp4 mkv mov avi webm m4v wmv 3gp'], audio: ['Ses', '#c9235a', 'mp3 flac wav m4a ogg aac opus wma'], pdf: ['PDF', '#d1271e', 'pdf'], doc: ['Belge', '#0a63c9', 'doc docx odt txt md rtf epub log'], sheet: ['Tablo', '#1b7a3d', 'xls xlsx ods csv tsv'], slide: ['Sunu', '#b8500b', 'ppt pptx odp key'], zip: ['Arşiv', '#a05a00', 'zip rar 7z tar gz tgz bz2 xz zst iso'], code: ['Kod', '#4b49b8', 'rs js ts tsx jsx py java kt c cpp h cs go rb php html css json xml yml yaml toml sh ps1 sql ini conf'], app: ['Uygulama', '#55555c', 'exe msi apk dmg appimage deb rpm bat dll'] };
const EK = {}; for (const k in KINDS) for (const e of KINDS[k][2].split(' ')) EK[e] = k;
const kind = n => EK[ext(n)];
const X = t => new Set(t.split(' ')), IMG = X('jpg jpeg png gif webp bmp'), RAWIMG = X('svg avif ico'), CLIP = X('mp4 m4v webm mov mkv'), TEXT = k => k === 'code' || k === 'doc' || k === 'sheet';
const THUMB = X('jpg jpeg png gif webp bmp mp4 mkv mov avi webm m4v wmv 3gp pdf mp3 flac m4a wma docx pptx xlsx odt odp ods epub heic tif tiff psd raw'), APPX = X('exe msi lnk' + (window.CompassAndroid ? ' apk' : ''));
const PEEK = X('txt md log csv tsv docx odt rs js ts tsx jsx py java kt c cpp h cs go rb php html css json xml yml yaml toml sh ps1 sql ini conf bat');
const kindName = (n, d) => d ? 'Klasör' : KINDS[kind(n)]?.[0] || (ext(n) ? ext(n).toUpperCase() + ' dosyası' : 'Dosya');
const thumbUrl = (path, m, s = 320) => `/api/thumb?s=${s}&v=${m || 0}&path=${q(path)}`;
const FOLDER = '<svg class="fb"><use href="#fback"/></svg>', FLAP = '<svg class="ff"><use href="#ffront"/></svg>';
// rich: buyuk simgelerde metnin basi ve klasordeki resimler de gorunur.
function icon(n, dir, path, link, m, rich) {
  const l = link ? `<span class="ln">${I('open')}</span>` : '', pk = path + '|' + m;
  if (dir) { const c = rich && path && peeks.get(pk); return `<span class="ic dir"${rich && path && !c ? ` data-pk="${esc(pk)}"` : ''}>${FOLDER}${c ? inFolder(path, c) : ''}${FLAP}${l}</span>` }
  const e = ext(n), c = KINDS[EK[e]]?.[1] || '#7b7b82', app = APPX.has(e) && (me?.os === 'windows' || !!window.CompassAndroid); let t = '', tx = '', pe = '';
  if (path && (THUMB.has(e) || app || RAWIMG.has(e))) { const u = RAWIMG.has(e) ? '/api/file?v=' + (m || 0) + '&path=' + q(path) : thumbUrl(path, m), g = shots.good.get(u); if (!shots.bad.has(u)) t = `<img decoding="async" draggable="false" alt="" ${g ? `class="ok" src="${esc(g)}"` : `data-t="${esc(u)}"`}>` }
  if (rich && path && PEEK.has(e)) { const c = peeks.get(pk); if (c?.t) tx = `<span class="tx">${esc(c.t)}</span>`; else if (!c) pe = ` data-pk="${esc(pk)}"` }
  return `<span class="ic ${CLIP.has(e) || EK[e] === 'video' ? 'vd' : ''} ${app ? 'ap' : ''} ${tx ? 'pg' : ''}"${pe}><svg><use href="#file"/></svg>${tx}${e ? `<b style="background:${c}">${esc(e.slice(0, 4).toUpperCase())}</b><i style="background:${c}"></i>` : ''}${t}${l}</span>`;
}
const inFolder = (path, c) => (c.i || []).map((n, k) => { const u = thumbUrl(join(path, n), 0), g = shots.good.get(u); return `<img class="p${k} ${g ? 'ok' : ''}" decoding="async" draggable="false" alt="" ${g ? `src="${esc(g)}"` : `data-t="${esc(u)}"`}>` }).join('');
// Tarayici ayni anda 6 baglanti acar. En cok 3'u on izlemeye ayrilir ki klasor gecisi hic sira beklemesin; son gorunen once yuklenir.
const peeks = new Map(), shots = {
  good: new Map(), bad: new Set(), q: [], n: 0,
  add(root) { for (const e of root.querySelectorAll('img[data-t],.ic[data-pk]')) this.q.push(e); if (root.matches?.('.ic[data-pk]')) this.q.push(root); if (this.q.length > 600) this.q.splice(0, 300); this.t ||= requestAnimationFrame(() => { this.t = 0; this.pump() }) },
  drop(root) { for (const i of root.querySelectorAll('img')) if (i.stop) { i.stop(); i.removeAttribute('src') } },
  pump() { while (this.n < 3 && this.q.length) { const e = this.q.pop(); if (e.isConnected) { this.n++; (e.dataset.t ? this.img(e) : this.peek(e)).catch(() => { }).then(() => { this.n--; this.pump() }) } } },
  img(e) {
    const u = e.dataset.t; delete e.dataset.t;
    return new Promise(done => {
      e.stop = () => { e.stop = e.onload = e.onerror = null; done() };
      e.onload = () => { this.good.set(u, e.src.startsWith('blob:') ? e.src : u); e.classList.add('ok'); fx(e, [{ opacity: 0, scale: .94 }, { opacity: 1, scale: 1 }], { duration: 200 }); e.stop() };
      e.onerror = async () => { e.onerror = null; const n = decodeURIComponent(u.split('path=')[1]); const b = CLIP.has(ext(n)) && await frame('/api/file?path=' + q(n)); if (b && e.isConnected && e.stop) { e.onerror = () => { e.remove(); e.stop?.() }; e.src = b } else { if (!b) this.bad.add(u); e.remove(); e.stop?.() } };
      e.src = u;
    });
  },
  async peek(e) {
    const k = e.dataset.pk; delete e.dataset.pk; const path = k.slice(0, k.lastIndexOf('|')); let c = peeks.get(k); if (!c) { c = await api('peek?path=' + q(path)).catch(() => ({})); peeks.set(k, c); if (peeks.size > 4000) peeks.delete(peeks.keys().next().value) }
    if (!e.isConnected) return;
    if (c.i?.length) { const h = document.createElement('template'); h.innerHTML = inFolder(path, c); $('.ff', e).before(h.content); this.add(e) }
    else if (c.t) { const t = el(`<span class="tx">${esc(c.t)}</span>`); $('svg', e).after(t); e.classList.add('pg'); fx(t, [{ opacity: 0 }, { opacity: 1 }]) }
  }
};
// Sunucu video karesi uretemiyorsa (or. ffmpeg yoksa) kareyi tarayici yakalar.
const frame = u => new Promise(res => {
  const v = document.createElement('video'); let end = b => { end = () => { }; clearTimeout(t); v.removeAttribute('src'); v.load(); res(b) }; const t = setTimeout(() => end(null), 6000);
  v.muted = true; v.preload = 'auto'; v.onerror = () => end(null); v.onloadeddata = () => { v.currentTime = Math.min(1, (isFinite(v.duration) ? v.duration : 1) * .1) || .01 };
  v.onseeked = () => { const k = Math.min(1, 320 / Math.max(v.videoWidth, v.videoHeight)), c = document.createElement('canvas'); if (!v.videoWidth) return end(null); c.width = v.videoWidth * k; c.height = v.videoHeight * k; c.getContext('2d').drawImage(v, 0, 0, c.width, c.height); c.toBlob(b => end(b && URL.createObjectURL(b)), 'image/jpeg', .82) }; v.src = u;
});

// ---- Katmanlar: bildirim, pencere, menu ----
function toast(m, o = {}) {
  const bye = () => leave(t, [{ opacity: 1 }, { opacity: 0, transform: 'translateY(14px) scale(.96)' }], 180), t = el(`<div class="toast ${o.err ? 'err' : ''}"><span>${esc(m)}</span>${o.act ? `<button>${esc(o.act)}</button>` : ''}</div>`);
  if (o.act) $('button', t).onclick = () => { bye(); o.on() };
  $('#toasts').append(t); while ($('#toasts').children.length > 3) $('#toasts').firstChild.remove();
  fx(t, [{ opacity: 0, transform: 'translateY(26px) scale(.9)' }, { opacity: 1, transform: 'none' }], { duration: 480, easing: SPRING });
  setTimeout(bye, o.err ? 7000 : o.act ? 6000 : 3000);
}
function dialog({ title, text, body = '', ok = 'Tamam', cancel = 'Vazgeç', red, wide, init, value, extra }) {
  return new Promise(res => {
    const back = document.activeElement;
    const v = el(`<div class="veil"><form class="dlg ${wide ? 'wide' : ''}" role="dialog" aria-modal="true" aria-label="${esc(title)}"><header><h2>${esc(title)}</h2>${text ? `<p>${esc(text)}</p>` : ''}</header><div class="body">${body}</div><footer>${extra || ''}${cancel ? `<button type="button" class="btn" data-c>${cancel}</button>` : ''}${ok ? `<button class="btn ${red ? 'red' : 'pri'}">${ok}</button>` : ''}</footer></form></div>`);
    const f = $('form', v), end = r => { if (v.classList.contains('bye')) return; fx($('.dlg', v), [{ transform: 'none' }, { transform: phone.matches ? 'translateY(50%)' : 'scale(.96)' }], { duration: 140, easing: 'ease-in', fill: 'forwards' }); leave(v, [{ opacity: 1 }, { opacity: 0 }]); back?.focus?.({ preventScroll: true }); res(r) };
    v.end = end;
    v.onpointerdown = e => { if (e.target === v) end(null) };
    v.onkeydown = e => { e.stopPropagation(); if (e.key === 'Escape') end(null) };
    f.onsubmit = e => { e.preventDefault(); const r = value ? value(f) : true; if (r !== undefined) end(r) };
    $('[data-c]', v)?.addEventListener('click', () => end(null));
    $('#layer').append(v); fx(v, [{ opacity: 0 }, { opacity: 1 }], { duration: 160 }); fx(f, [{ transform: phone.matches ? 'translateY(60%)' : 'scale(.9) translateY(10px)' }, { transform: 'none' }], phone.matches ? { duration: 300 } : { duration: 420, easing: SPRING }); init?.(f, end);
    ($('[autofocus]', v) || $('footer .btn:last-child', v))?.focus();
  });
}
const ask = (title, val = '', o = {}) => dialog({ title, body: `<input class="in" autofocus autocapitalize="off" autocomplete="off" spellcheck="false" value="${esc(val)}" type="${o.type || 'text'}">`, value: f => $('input', f).value || undefined, init: f => { const i = $('input', f); setTimeout(() => { const d = o.stem ? val.lastIndexOf('.') : -1; i.setSelectionRange?.(0, d > 0 ? d : val.length) }) }, ...o });
function menu(x, y, items) {
  closeMenu();
  const m = el(`<div class="menu" role="menu">${items.filter(Boolean).map((it, i) => it === '-' ? '<hr>' : `<button role="menuitem" class="${it.red ? 'red' : ''}" data-i="${i}">${I(it.i)}<span class="el">${esc(it.t)}</span>${it.k ? `<kbd>${K(it.k)}</kbd>` : ''}</button>`).join('')}</div>`);
  const list = items.filter(Boolean);
  m.onclick = e => { const b = e.target.closest('button'); if (b) { closeMenu(); list[b.dataset.i].f() } };
  m.onkeydown = e => { const b = $$('button', m), i = b.indexOf(document.activeElement); if (e.key === 'ArrowDown') b[(i + 1) % b.length].focus(); else if (e.key === 'ArrowUp') b[(i - 1 + b.length) % b.length].focus(); else if (e.key === 'Escape') closeMenu(); else if (e.key !== 'Enter') return; e.stopPropagation(); if (e.key !== 'Enter') e.preventDefault() };
  const veil = el(`<div style="position:fixed;inset:0;z-index:49;${phone.matches ? 'background:rgba(0,0,0,.28)' : ''}"></div>`);
  veil.onpointerdown = e => { e.preventDefault(); closeMenu() }; veil.oncontextmenu = e => { e.preventDefault(); closeMenu() };
  menu.back = document.activeElement; $('#layer').append(veil, m); menu.open = [veil, m];
  const r = m.getBoundingClientRect();
  m.style.left = Math.max(8, Math.min(x, innerWidth - r.width - 8)) + 'px'; m.style.top = Math.max(8, Math.min(y, innerHeight - r.height - 8)) + 'px';
  if (phone.matches) fx(m, [{ transform: 'translateY(60%)' }, { transform: 'none' }], { duration: 280 }); else { const b = m.getBoundingClientRect(); m.style.transformOrigin = `${x - b.left}px ${y - b.top}px`; fx(m, [{ opacity: 0, transform: 'scale(.86)' }, { opacity: 1, transform: 'none' }], { duration: 300, easing: SPRING }) }
  $('button', m)?.focus({ preventScroll: true });
}
function closeMenu() { if (menu.open) { menu.open[0].remove(); leave(menu.open[1], [{ opacity: 1 }, { opacity: 0, ...phone.matches && { transform: 'translateY(40%)' } }], 110) } if (menu.open) menu.back?.focus?.({ preventScroll: true }); menu.open = null }

function pickFolder(title, start, ok = 'Seç') {
  return dialog({
    title, ok, body: `<div class="flexw" style="margin-bottom:8px"><button type="button" class="tb" data-up aria-label="Üst klasör">${I('up')}</button><span class="el sp" data-p></span><button type="button" class="tb" data-new aria-label="Yeni klasör">${I('plus')}</button></div><div class="pick"></div>`,
    value: f => f.cur || undefined,
    init: f => {
      const box = $('.pick', f);
      const top = () => { f.cur = null; $('[data-p]', f).textContent = 'Konumlar'; box.innerHTML = [...me.places.fav, ...me.places.vol].map(p => `<button type="button" class="nav" data-p="${esc(p.p)}">${I(p.i)}<span class="el">${esc(p.n)}</span></button>`).join('') };
      const go = p => run(async () => { const d = await api('list?path=' + q(p)); f.cur = p; f.par = d.parent; $('[data-p]', f).textContent = p; box.innerHTML = d.n.map((n, i) => d.f[i] & 1 && (pref.hidden || !(d.f[i] & 4)) ? `<button type="button" class="nav" data-p="${esc(join(p, n))}">${I('folder')}<span class="el">${esc(n)}</span></button>` : '').join('') || '<div style="padding:16px" class="dim">Alt klasör yok</div>'; box.scrollTop = 0 });
      box.onclick = e => { const b = e.target.closest('[data-p]'); if (b) go(b.dataset.p) };
      $('[data-up]', f).onclick = () => f.par ? go(f.par) : top();
      $('[data-new]', f).onclick = async () => { if (!f.cur) return; const n = await ask('Yeni klasör', 'Adsız klasör'); if (n) run(async () => go((await api('mkdir', { dir: f.cur, name: n })).path)) };
      start ? go(start) : top();
    }
  });
}

// ---- Sanal liste: yalnizca gorunen ogeler DOM'da ----
class VList {
  constructor(box, o) { this.box = box; this.o = o; this.pool = new Map(); this.inner = el('<div class="inner"></div>'); box.replaceChildren(this.inner); box.addEventListener('scroll', () => { this.raf ||= requestAnimationFrame(() => { this.raf = 0; this.draw() }) }, { passive: true }); this.ro = new ResizeObserver(() => this.layout()); this.ro.observe(box) }
  layout(force) {
    const w = this.box.clientWidth; if (!w) return; const [cw, rh] = this.o.dims(w), cols = cw ? Math.max(1, Math.floor(w / cw)) : 1, old = this.cols, size = this.rh === rh;
    if (size && cols === old && !force && this.pool.size) { this.cw = cw ? w / cols : 0; for (const [i, e] of this.pool) this.place(e, i); return this.draw() } // boyut degisirken satirlar yeniden kurulmaz
    const snap = this.pool.size && !force ? this.snap() : null; this.cols = cols; this.cw = cw ? w / cols : 0; this.rh = rh; this.reset(snap);
  }
  pos(i) { return [this.cw * (i % this.cols), (this.cw ? 8 : 3) + Math.floor(i / this.cols) * this.rh] }
  place(e, i) { const [x, y] = this.pos(i); e.style.transform = `translate(${x}px,${y}px)`; if (this.cw) { e.style.width = this.cw + 'px'; e.style.height = this.rh - 4 + 'px' } }
  // Degisiklikten once neyin nerede oldugunu tutar; sonra ogeler yeni yerine kayar (FLIP).
  snap() { const m = new Map(); if (this.o.key && !still()) for (const [i, e] of this.pool) m.set(e.dataset.k, [this.pos(i), e]); return m }
  reset(snap) {
    this.pool.forEach(n => { shots.drop(n); n.remove() }); this.pool.clear(); this.inner.style.height = Math.ceil(this.o.count() / this.cols) * this.rh + (this.cw ? 16 : 6) + 'px'; this.draw(); if (!snap?.size) return;
    let k = 0; const now = new Set();
    for (const [i, e] of this.pool) { const o = snap.get(e.dataset.k), [x, y] = this.pos(i); now.add(e.dataset.k); if (!o) fx(e, [{ opacity: 0, scale: .8 }, { opacity: 1, scale: 1 }], { duration: 420, easing: SPRING }); else if (o[0][0] !== x || o[0][1] !== y) fx(e, [{ translate: `${o[0][0] - x}px ${o[0][1] - y}px` }, { translate: '0 0' }], { duration: 340, delay: Math.min(k++ * 4, 60) }) }
    for (const [n, [, e]] of snap) if (!now.has(n) && this.o.has && !this.o.has(n)) { delete e.dataset.v; e.style.pointerEvents = 'none'; this.inner.append(e); leave(e, [{ opacity: 1, scale: 1 }, { opacity: 0, scale: .6 }], 200) }
  }
  draw() {
    if (!this.rh) return;
    const n = this.o.count(), t = this.box.scrollTop, a = Math.max(0, Math.floor(t / this.rh) - 4) * this.cols, b = Math.min(n, (Math.ceil((t + this.box.clientHeight) / this.rh) + 4) * this.cols);
    for (const [i, e] of this.pool) if (i < a || i >= b) { shots.drop(e); e.remove(); this.pool.delete(i) }
    const ix = []; let h = ''; for (let i = a; i < b; i++) if (!this.pool.has(i)) { ix.push(i); h += this.o.row(i) } if (!ix.length) return;
    const f = document.createElement('template'); f.innerHTML = h; [...f.content.children].forEach((e, k) => { const i = ix[k]; e.dataset.v = i; if (this.o.key) e.dataset.k = this.o.key(i); this.place(e, i); this.pool.set(i, e) });
    this.inner.append(f.content); shots.add(this.inner);
  }
  update() { for (const [i, e] of this.pool) this.o.state(e, i) }
  show(i) { const y = Math.floor(i / this.cols) * this.rh, t = this.box.scrollTop, h = this.box.clientHeight; if (y < t) this.box.scrollTop = y; else if (y + this.rh + 10 > t + h) this.box.scrollTop = y + this.rh + 10 - h }
  // Acilis: ogeler sirayla yerine oturur.
  enter(kind) { let k = 0; const g = !!this.cw, t = this.box.scrollTop, h = this.box.clientHeight; for (const [i, e] of [...this.pool].sort((a, b) => a[0] - b[0])) { const y = this.pos(i)[1]; if (y + this.rh < t || y > t + h) continue; const d = Math.min(k++ * (g ? 11 : 8), 190); fx(e, g ? [{ opacity: 0, scale: kind === 'out' ? 1.12 : .82 }, { opacity: 1, scale: 1 }] : [{ opacity: 0, translate: `${kind === 'out' ? -14 : 14}px 0` }, { opacity: 1, translate: '0 0' }], { duration: g ? 380 : 240, delay: d, easing: g ? SPRING : OUT }) } }
}

// ---- Panel: bir konumun gorunumu ----
const cache = new Map(); // gezinirken onceki icerik aninda cizilir, arkada tazelenir
const load = async p => { const d = await api('list?path=' + q(p)); cache.delete(p); cache.set(p, d); if (cache.size > 60) cache.delete(cache.keys().next().value); return d };
const TOOL = { 'tool:usage': ['Disk analizi', 'pie'], 'tool:dups': ['Kopya bulucu', 'dup'], 'tool:backup': ['Yedekleme', 'backup'], 'tool:share': ['Cihazlar arası aktarım', 'share'], 'tool:ftp': ['FTP sunucusu', 'wifi'], 'tool:sync': ['Klasör eşitleme', 'sync'], 'tool:trash': ['Çöp kutusu', 'trash'], 'tool:settings': ['Ayarlar', 'gear'], 'tool:home': ['Konumlar', 'folder'], 'tool:tools': ['Araçlar', 'tools'], 'tool:jobs': ['İşlemler', 'clock'] };
class Pane {
  constructor() { this.hist = []; this.hi = -1; this.sel = new Set(); this.foc = -1; this.view = pref.view; this.sort = pref.sort; this.desc = pref.desc; this.ix = []; this.data = { n: [], s: [], m: [], f: [] }; this.el = el(`<section class="pane"></section>`); this.el.addEventListener('pointerdown', () => setAct(this), true); this.wire() }
  get tool() { return this.path?.startsWith('tool:') }
  get title() { return this.q != null ? 'Arama' : TOOL[this.path || this.pend]?.[0] || me.places.vol.concat(me.places.fav).find(p => p.p === (this.path || this.pend))?.n || base(this.path || this.pend || '') }
  full(i) { return this.data.p ? this.data.p[i] : join(this.path, this.data.n[i]) }
  isDir(i) { return !!(this.data.f[i] & 1) }
  picked() { return this.order().filter(i => this.sel.has(i)).map(i => this.full(i)) }
  order() { return this.ix }
  async go(path, o = {}) {
    if (this.q != null && !o.keepq) { this.q = null; const i = $('.find input'); if (i) i.value = '' }
    const seq = this.seq = (this.seq || 0) + 1, prev = this.hist[this.hi];
    if (prev) prev.top = this.scrollTop();
    const old = this.path;
    if (!o.nohist && path !== old) { this.hist.splice(this.hi + 1); this.hist.push({ path }); this.hi = this.hist.length - 1 }
    if (path.startsWith('tool:')) { this.path = path; this.sel.clear(); this.mode = false; this.mv = 'page'; this.render(); shell(); listen(); return }
    const c = cache.get(path), wait = setTimeout(() => this.el.classList.add('wait'), 130), deep = old && path.length > old.length && path.startsWith(old);
    const put = d => { if (path !== old) this.mv = o.mv || (this.hist[this.hi + 1] && o.nohist || old?.startsWith(path) ? 'out' : deep || !old ? 'in' : 'side'); this.path = path; this.data = d; if (path !== old || o.fresh) { this.sel.clear(); this.foc = -1; this.mode = false } this.arrange(); const n = o.select && d.n.indexOf(o.select); if (n >= 0 && o.select) { this.sel = new Set([n]); this.foc = this.ix.indexOf(n) } this.render(); shell(); if (o.top) this.vl.box.scrollTop = o.top; if (this.foc >= 0) this.vl?.show(this.foc) };
    if (c) put(c);
    try { const d = await load(path); if (seq !== this.seq) return; if (c) { this.path = path; this.swap(d); if (o.select) this.pickName(o.select) } else put(d); if (path !== old) listen(); store.set('last', path) }
    catch (e) { if (seq !== this.seq || e.status === 401) return; if (!o.nohist && path !== old) { this.hist.pop(); this.hi-- } toast(`${base(path)}: ${e.message}`, { err: true }); if (!this.path) this.go(me.home) }
    finally { clearTimeout(wait); if (seq === this.seq) this.el.classList.remove('wait') }
  }
  pickName(n) { const i = this.data.n.indexOf(n); if (i >= 0) { this.sel = new Set([i]); this.foc = this.ix.indexOf(i); this.vl?.update(); this.vl?.show(this.foc); status() } }
  step(d) { const h = this.hist[this.hi + d]; if (h) { this.hi += d; this.go(h.path, { nohist: true, top: h.top, fresh: true, mv: d < 0 ? 'out' : 'in', select: d < 0 ? base(this.path || '') : null }) } }
  scrollTop() { return this.vl?.box.scrollTop || 0 }
  async refresh() { if (this.q != null) return this.search(this.q, true); if (this.tool) return this.render(); const p = this.path; try { const d = await load(p); if (this.path === p && this.q == null) this.swap(d) } catch (e) { if (e.status === 404 && this.path === p) this.go(dirOf(p)) } }
  swap(d) { // secimi ada gore koruyarak veriyi degistirir
    const o = this.data; if (o !== d && o.n.length === d.n.length && !d.p && o.n.every((n, i) => n === d.n[i] && o.s[i] === d.s[i] && o.m[i] === d.m[i])) { this.data = d; return }
    const snap = this.vl?.snap(), names = new Set([...this.sel].map(i => o.n[i])), fn = this.ix[this.foc] != null && o.n[this.ix[this.foc]];
    this.data = d; this.sel = new Set(); d.n.forEach((n, i) => names.has(n) && this.sel.add(i)); this.arrange(); this.foc = fn ? this.ix.findIndex(i => d.n[i] === fn) : -1;
    if ($('.ren', this.el)) return; const t = this.scrollTop(); if (this.vl && this.ix.length && !$('.empty', this.el)) { this.vl.reset(snap); } else this.render(); if (this.vl) this.vl.box.scrollTop = t; status();
  }
  arrange() {
    const d = this.data, s = this.sort; let a = [];
    for (let i = 0; i < d.n.length; i++) if (pref.hidden || !(d.f[i] & 4)) a.push(i);
    this.set = null; if (d.p && !this.sorted) { this.ix = a; return } // arama sonuclari ilgililik sirasinda
    if (s === 's' || s === 'm') a.sort((x, y) => (d.f[y] & 1) - (d.f[x] & 1) || d[s][x] - d[s][y] || x - y);
    else if (s === 'k') { const k = d.n.map((n, i) => d.f[i] & 1 ? '' : ext(n)); a.sort((x, y) => (d.f[y] & 1) - (d.f[x] & 1) || (k[x] < k[y] ? -1 : k[x] > k[y] ? 1 : x - y)) }
    if (this.desc) { const c = a.findIndex(i => !(d.f[i] & 1)), k = c < 0 ? a.length : c; a = a.slice(0, k).reverse().concat(a.slice(k).reverse()) }
    this.ix = a; this.set = null;
  }
  setSort(s) { if (this.sort === s) this.desc = !this.desc; else { this.sort = s; this.desc = s === 's' || s === 'm' } this.sorted = true; Object.assign(pref, { sort: this.sort, desc: this.desc }); save(); const m = this.vl?.snap(); this.arrange(); this.foc = -1; this.render(); this.vl?.reset(m) }
  setView(v) { if (this.view === v) return; this.view = pref.view = v; save(); this.mv = 'in'; this.render(); shell() }
  async search(s, quiet) {
    if (!s.trim()) { if (this.q != null) { this.q = null; this.data = { n: [], s: [], m: [], f: [] }; this.go(this.back || me.home, { nohist: true, fresh: true }) } return }
    if (this.q == null) { this.back = this.tool ? me.home : this.path; if (this.tool) this.path = me.home }
    this.q = s; const seq = this.seq = (this.seq || 0) + 1;
    try {
      const r = await api(`search?q=${q(s)}&tz=${-new Date().getTimezoneOffset() * 60}&hidden=${pref.hidden ? 1 : 0}`); if (seq !== this.seq) return; const h = r.hits;
      this.res = r; const d = { p: h.map(x => x.path), n: h.map(x => x.name), s: h.map(x => x.dir ? -1 : x.size), m: h.map(x => x.mtime), f: h.map(x => x.dir ? 1 : 0) };
      if (quiet) return this.swap(d); this.data = d; this.sel.clear(); this.sorted = false; this.arrange(); this.foc = h.length ? 0 : -1; this.render(); status();
    } catch (e) { if (e.status !== 401) toast(e.message, { err: true }) }
  }
  render() {
    const mvs = this.mv, was = $('.scroll', this.el), wt = was?.scrollTop; this.mv = null; this.vl?.ro.disconnect(); this.vl = null; const e = this.el;
    if (this.tool) { e.innerHTML = ''; const pg = el(`<div class="page ${mvs === 'page' ? 'enter' : ''}"><div class="w"></div></div>`); e.append(pg); PAGES[this.path]?.(pg.firstChild, this); return }
    const v = this.q != null ? 'list' : phone.matches && this.view === 'cols' ? 'list' : this.view;
    const chips = this.q != null ? `<div class="chips">${[['tür:resim', 'Resimler'], ['tür:video', 'Videolar'], ['tür:belge', 'Belgeler'], ['tür:klasör', 'Klasörler'], ['tarih:7d', 'Son 7 gün'], ['boyut:>100mb', '100 MB üstü']].map(([k, t]) => `<button data-chip="${k}" class="${this.q.includes(k) ? 'on' : ''}">${t}</button>`).join('')}</div>` : '';
    const hd = v === 'list' ? `<div class="cols" role="row">${[['n', 'Ad'], ['m', 'Değiştirilme'], ['s', 'Boyut'], ['k', 'Tür']].map(([k, t]) => { const on = this.sort === k && (this.q == null || this.sorted); return `<button data-s="${k}" class="${on ? 'on' : ''}">${t}${on ? this.desc ? ' ↓' : ' ↑' : ''}</button>` }).join('')}</div>` : '';
    e.innerHTML = `<div class="phead el">${esc(this.title)}</div>${chips}${hd}${v === 'cols' ? '<div class="miller"></div>' : `<div class="scroll ${v}" tabindex="0" role="listbox" aria-multiselectable="true" aria-label="Dosyalar"></div>`}`;
    let box = $('.scroll', e);
    if (v === 'cols') box = this.miller($('.miller', e));
    const mb = phone.matches;
    this.vl = new VList(box, {
      count: () => this.ix.length, dims: w => v === 'grid' ? mb ? [w / 3 - .1, 144] : [pref.gs + 40, pref.gs + 58] : [0, mb ? 62 : 28], key: i => this.full(this.ix[i]), has: k => { this.set ??= new Set(this.ix.map(i => this.full(i))); return this.set.has(k) },
      row: i => this.row(i, v), state: (n, i) => this.state(n, i)
    });
    this.vl.layout();
    if (mvs && phone.matches && v !== 'cols' && was) { // iOS gecisi: eski sayfa geride kalir, yenisi ustune kayar
      const bk = mvs === 'out'; was.classList.add('ghost'); was.style.top = box.offsetTop + 'px'; e.append(was); was.scrollTop = wt; fx(box, [{ transform: `translateX(${bk ? -28 : 100}%)` }, { transform: 'none' }], { duration: 340 }); leave(was, [{ transform: 'none', opacity: 1 }, { transform: `translateX(${bk ? 100 : -28}%)`, opacity: bk ? 1 : .4 }], 300)
    } else if (mvs) this.vl.enter(mvs);
    if (!this.ix.length) e.append(el(this.q != null ? `<div class="empty">${I('search')}<h2>Sonuç yok</h2><p>${this.res?.scanning ? 'İndeks hâlâ hazırlanıyor, birazdan yeniden deneyin.' : 'Yalnızca indekslenen konumlar aranır. Ayarlar’dan konum ekleyebilirsiniz.'}</p></div>` : `<div class="empty" style="top:${v === 'list' ? 28 : 0}px">${I('folder')}<h2>Klasör boş</h2><p>Dosyaları buraya sürükleyebilirsiniz.</p></div>`));
    status();
  }
  row(v, view) {
    const i = this.ix[v], d = this.data, n = d.n[i], dir = this.isDir(i), p = this.full(i), hid = d.f[i] & 4 ? 'hid' : '';
    const ic = icon(n, dir, p, d.f[i] & 8, d.m[i], view === 'grid');
    const c = `class="row ${hid} ${this.cls(v)}" role="option" aria-selected="${this.sel.has(i)}" draggable="${!touch.matches}"`;
    if (view === 'grid') return `<div ${c} title="${esc(n)}">${ic}<div class="nm"><span>${esc(n)}</span></div></div>`;
    if (view === 'cols') return `<div ${c}><div class="nm">${ic}<span class="el">${esc(n)}</span></div>${dir ? I('chev') : ''}</div>`;
    const sub = phone.matches ? `<small class="el">${d.p ? esc(dirOf(p)) : `${date(d.m[i])}${d.s[i] >= 0 ? ' · ' + size(d.s[i]) : ''}`}</small>` : '';
    return `<div ${c}><div class="nm">${ic}<span class="el">${phone.matches ? `<span class="el">${esc(n)}</span>${sub}` : esc(n)}</span>${d.p && !phone.matches ? `<small class="el">${esc(dirOf(p))}</small>` : ''}</div><span class="dt dim el">${date(d.m[i])}</span><span class="sz dim num">${size(d.s[i])}</span><span class="kd dim el">${esc(kindName(n, dir))}</span></div>`;
  }
  cls(v) { const i = this.ix[v]; return `${this.sel.has(i) ? 'sel ' : ''}${v === this.foc ? 'foc ' : ''}${v % 2 ? 'alt ' : ''}${clip?.mv && clip.items.includes(this.full(i)) ? 'cut' : ''}` }
  state(n, v) { n.className = `row ${this.data.f[this.ix[v]] & 4 ? 'hid' : ''} ${this.cls(v)}`; n.setAttribute('aria-selected', this.sel.has(this.ix[v])) }
  miller(m) { // ust klasorler solda, onbellekten
    const up = []; let p = this.path; for (let k = 0; k < 2; k++) { const c = dirOf(p); if (!c || c === p) break; up.unshift([c, base(p)]); p = c }
    for (const [dir, on] of up) {
      const s = el('<div class="scroll"></div>'); m.append(s);
      (async () => { const d = cache.get(dir) || await load(dir).catch(() => null); if (!d || !s.isConnected) return s.remove(); const ix = d.n.map((_, i) => i).filter(i => pref.hidden || !(d.f[i] & 4)), vl = new VList(s, { count: () => ix.length, dims: () => [0, 28], state() { }, row: v => { const i = ix[v], n = d.n[i]; return `<div class="row ${n === on ? 'sel' : ''}" data-go="${d.f[i] & 1 ? esc(join(dir, n)) : ''}"><div class="nm">${icon(n, d.f[i] & 1, null)}<span class="el">${esc(n)}</span></div>${d.f[i] & 1 ? I('chev') : ''}</div>` } }); vl.layout(); const k = ix.findIndex(i => d.n[i] === on); if (k >= 0) vl.show(k); s.onclick = e => { e.stopPropagation(); const g = e.target.closest('[data-go]')?.dataset.go; g ? this.go(g) : this.go(dir) } })();
    }
    const s = el('<div class="scroll cur" tabindex="0" role="listbox" aria-multiselectable="true" aria-label="Dosyalar"></div>'); m.append(s); setTimeout(() => m.scrollLeft = 9999); return s;
  }
  select(v, e = {}) {
    const i = this.ix[v]; if (i == null) return;
    if (e.shift && this.anchor != null) { if (!e.ctrl) this.sel.clear(); const [a, b] = [Math.min(this.anchor, v), Math.max(this.anchor, v)]; for (let k = a; k <= b; k++) this.sel.add(this.ix[k]) }
    else if (e.ctrl) { this.sel.has(i) ? this.sel.delete(i) : this.sel.add(i); this.anchor = v }
    else { this.sel = new Set([i]); this.anchor = v }
    this.foc = v; this.vl.update(); status();
  }
  open(v) { const i = this.ix[v]; if (i == null) return; if (this.isDir(i)) this.go(this.full(i)); else openFile(this, i) }
  wire() {
    const e = this.el, at = ev => { const r = ev.target.closest('.row[data-v]'); return r && this.vl?.box.contains(r) ? +r.dataset.v : -1 };
    let press, moved, long;
    e.addEventListener('click', ev => {
      const s = ev.target.closest('[data-s]'); if (s) return this.setSort(s.dataset.s);
      const c = ev.target.closest('[data-chip]'); if (c) { const k = c.dataset.chip, i = $$('.find input').find(x => x.offsetParent) || $('.find input'); i.value = this.q.includes(k) ? this.q.replace(k, '').trim() : (this.q + ' ' + k).trim(); return i.value ? this.search(i.value) : this.search('') }
      if (this.tool || ev.target.closest('.ren')) return; const v = at(ev);
      if (long) { long = false; return }
      if (phone.matches || (ev.pointerType === 'touch')) { if (v < 0) return; if (this.mode) { this.select(v, { ctrl: true }); if (!this.sel.size) this.mode = false; shell(); return } return this.open(v) }
      if (v < 0) { if (!ev.ctrlKey && !ev.metaKey && !ev.shiftKey && ev.target.closest('.scroll') && !this.banded) { this.sel.clear(); this.vl.update(); status() } this.banded = false; return }
      this.select(v, { ctrl: ev.ctrlKey || ev.metaKey, shift: ev.shiftKey }); if (this.view === 'cols' && this.q == null && this.isDir(this.ix[v]) && !ev.ctrlKey && !ev.shiftKey && !ev.metaKey) this.open(v);
    });
    e.addEventListener('auxclick', ev => { const v = at(ev); if (ev.button === 1 && v >= 0 && this.isDir(this.ix[v])) { ev.preventDefault(); newTab(this.full(this.ix[v])) } });
    e.addEventListener('mousedown', ev => { if (ev.button === 1 && at(ev) >= 0) ev.preventDefault(); const v = at(ev), i = this.ix[v]; if (!ev.button && v >= 0 && this.isDir(i) && !cache.has(this.full(i))) load(this.full(i)).catch(() => { }) });
    e.addEventListener('dblclick', ev => { if (phone.matches || this.tool || ev.target.closest('.ren')) return; const v = at(ev); if (v >= 0) this.open(v) });
    e.addEventListener('contextmenu', ev => { if (this.tool || ev.target.closest('.ren')) return; ev.preventDefault(); if (ev.pointerType === 'touch' || touch.matches && phone.matches) return; const v = at(ev); if (v >= 0) { if (!this.sel.has(this.ix[v])) this.select(v) } else { this.sel.clear(); this.vl?.update(); status() } menu(ev.clientX, ev.clientY, v >= 0 ? itemMenu(this) : bgMenu(this)) });
    e.addEventListener('pointerdown', ev => { // uzun basis: secim kipi
      if (ev.pointerType !== 'touch' || this.tool) return; const v = at(ev), x = ev.clientX, y = ev.clientY; if (v < 0) return; clearTimeout(press); moved = false;
      press = setTimeout(() => { if (moved) return; long = true; navigator.vibrate?.(12); this.mode = true; if (!this.sel.has(this.ix[v])) this.select(v, { ctrl: true }); shell() }, 420);
      const mv = m => { if (Math.hypot(m.clientX - x, m.clientY - y) > 9) { moved = true; clearTimeout(press) } }, up = () => { clearTimeout(press); removeEventListener('pointermove', mv); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); setTimeout(() => long = false, 60) };
      addEventListener('pointermove', mv); addEventListener('pointerup', up); addEventListener('pointercancel', up);
    });
    e.addEventListener('pointerdown', ev => { // bos alandan kement secimi
      if (ev.button || ev.pointerType === 'touch' || this.tool || !this.vl || at(ev) >= 0 || !this.vl.box.contains(ev.target) || ev.offsetX > this.vl.box.clientWidth && ev.target === this.vl.box) return;
      const bx = this.vl.box, r = bx.getBoundingClientRect(), x0 = ev.clientX - r.left, y0 = ev.clientY - r.top + bx.scrollTop, keep = ev.ctrlKey || ev.metaKey ? new Set(this.sel) : new Set(); let b;
      const mv = m => {
        const x = m.clientX - r.left, y = m.clientY - r.top + bx.scrollTop; if (!b && Math.hypot(x - x0, y - y0) < 5) return; if (!b) { b = el('<div class="band"></div>'); this.vl.inner.append(b) }
        const [l, t, w, h] = [Math.min(x, x0), Math.min(y, y0), Math.abs(x - x0), Math.abs(y - y0)]; Object.assign(b.style, { left: l + 'px', top: t + 'px', width: w + 'px', height: h + 'px' });
        const L = this.vl, s = new Set(keep), r0 = Math.max(0, Math.floor((t - 3) / L.rh)), r1 = Math.floor((t + h - 3) / L.rh), c0 = L.cw ? Math.floor(l / L.cw) : 0, c1 = L.cw ? Math.min(L.cols - 1, Math.floor((l + w) / L.cw)) : 0;
        for (let R = r0; R <= r1; R++) for (let C = c0; C <= c1; C++) { const i = this.ix[R * L.cols + C]; if (i != null) s.add(i) } this.sel = s; L.update(); status();
        if (m.clientY > r.bottom - 24) bx.scrollTop += 14; else if (m.clientY < r.top + 24) bx.scrollTop -= 14;
      }, up = () => { this.banded = !!b; b?.remove(); removeEventListener('pointermove', mv); removeEventListener('pointerup', up) };
      addEventListener('pointermove', mv); addEventListener('pointerup', up);
    });
    let pre; e.addEventListener('mouseover', ev => { if (this.tool) return; clearTimeout(pre); const v = at(ev), i = this.ix[v]; if (v >= 0 && this.isDir(i) && !cache.has(this.full(i))) pre = setTimeout(() => load(this.full(i)).catch(() => { }), 45) }); // ustunde durunca on yukleme
    // surukle-birak
    e.addEventListener('dragstart', ev => { const v = at(ev); if (v < 0) return ev.preventDefault(); if (!this.sel.has(this.ix[v])) this.select(v); drag = this.picked(); if (osDrag()) { ev.preventDefault(); ipc('drag:' + JSON.stringify(drag)); return } // dosyalar baska programlara da birakilabilsin
      ev.dataTransfer.setData('text/plain', drag.join('\n')); if (drag.length === 1 && !this.isDir(this.ix[v])) ev.dataTransfer.setData('DownloadURL', `application/octet-stream:${base(drag[0])}:${location.origin}/api/file?path=${q(drag[0])}`); ev.dataTransfer.effectAllowed = 'copyMove';
      const g = el(`<div class="dragimg">${[...this.sel].slice(0, 3).map(i => icon(this.data.n[i], this.isDir(i), this.full(i), 0, this.data.m[i])).join('')}<em>${this.sel.size}</em></div>`); document.body.append(g); ev.dataTransfer.setDragImage(g, 34, 34); setTimeout(() => g.remove()) });
    const tgt = ev => { const v = at(ev); return v >= 0 && this.isDir(this.ix[v]) && !(drag && this.sel.has(this.ix[v])) ? v : -1 };
    let hot; const cool = () => { hot?.classList.remove('drop'); hot = null; e.classList.remove('over') };
    e.addEventListener('dragover', ev => { if (this.tool || this.q != null) return; ev.preventDefault(); ev.dataTransfer.dropEffect = drag && !ev.ctrlKey && !ev.altKey ? 'move' : 'copy'; cool(); const v = tgt(ev); if (v >= 0) { hot = this.vl.pool.get(v); hot?.classList.add('drop') } else e.classList.add('over') });
    e.addEventListener('dragleave', ev => { if (!e.contains(ev.relatedTarget)) cool() });
    e.addEventListener('drop', ev => { if (this.tool || this.q != null) return; ev.preventDefault(); cool(); const v = tgt(ev); dropTo(v >= 0 ? this.full(this.ix[v]) : this.path, ev) });
  }
}
let drag = null; const osDrag = () => window.ipc && document.documentElement.classList.contains('win');
window.compassDragEnd = err => { setTimeout(() => { drag = null }, 400); $$('.drop,.over').forEach(x => x.classList.remove('drop', 'over')); if (err) toast(err, { err: true }) };
addEventListener('dragend', () => drag = null); addEventListener('dragover', e => e.preventDefault()); addEventListener('drop', e => e.preventDefault());
async function dropTo(dest, ev) {
  if (drag) { const it = drag; drag = null; return transfer(it, dest, !(ev.ctrlKey || ev.altKey)) }
  const ents = [...ev.dataTransfer.items].map(i => i.webkitGetAsEntry?.()).filter(Boolean), out = [];
  const walk = async (en, pre) => { if (en.isFile) out.push([await new Promise((a, b) => en.file(a, b)), pre + en.name]); else { const r = en.createReader(); for (; ;) { const l = await new Promise((a, b) => r.readEntries(a, b)); if (!l.length) break; for (const x of l) await walk(x, pre + en.name + '/') } } };
  await run(async () => { for (const en of ents) await walk(en, ''); if (out.length) upload(out, dest) });
}

// ---- Islemler ----
async function transfer(items, dest, mv) {
  if (mv && items.every(p => dirOf(p) === dest)) return;
  await run(async () => {
    const { names } = await api('conflicts', { items, dest }); let policy = 'keep';
    if (names.length) {
      policy = await dialog({ title: names.length === 1 ? `“${names[0]}” zaten var` : `${names.length} öğe zaten var`, text: names.length > 1 ? names.slice(0, 5).join(', ') + (names.length > 5 ? '…' : '') : `Hedef: ${dest}`, ok: 'Devam', body: [['keep', 'İkisini de tut', 'Yeni öğe “(2)” ekiyle kaydedilir'], ['replace', 'Değiştir', 'Klasörler birleşir, aynı adlı dosyaların üzerine yazılır'], ['newer', 'Yalnızca daha yeniyse değiştir', 'Klasörler birleşir'], ['skip', 'Atla', 'Var olan dosyalara dokunulmaz']].map(([k, t, s], i) => `<label class="chk"><input type="radio" name="p" value="${k}" ${i ? '' : 'checked autofocus'}><span>${t}<br><small class="dim">${s}</small></span></label>`).join(''), value: f => f.p.value });
      if (!policy) return;
    }
    await api('transfer', { items, dest, mv, policy, verify: !!pref.verify }); if (mv && clip?.mv) { clip = null }
  });
}
async function del(items, permanent) {
  if (!items.length) return;
  const w = items.length === 1 ? `“${base(items[0])}”` : `${items.length} öğe`;
  if (permanent && !await dialog({ title: `${w} kalıcı olarak silinsin mi?`, text: 'Bu işlem geri alınamaz.', ok: 'Kalıcı olarak sil', red: true })) return;
  run(async () => { const { job } = await api('delete', { items, permanent }); if (!permanent) onDone(job, j => { if (j.state === 1 && !j.nerr) toast(`${w} çöpe taşındı`, { act: 'Geri al', on: undo }) }) });
}
const undo = () => run(async () => { toast((await api('undo', {})).msg); refreshAll() });
const paste = p => { if (clip && !p.tool && p.q == null) transfer(clip.items, p.path, clip.mv) };
const setClip = (items, mv) => { if (!items.length) return; clip = { items, mv }; panes().forEach(p => p.vl?.update()); toast(`${items.length} öğe ${mv ? 'kesildi' : 'kopyalandı'}`); act.mode = false; if (phone.matches) act.sel.clear(); shell(); act.vl?.update() };
async function create(p, file) { if (p.tool || p.q != null) return; const n = await ask(file ? 'Yeni dosya' : 'Yeni klasör', file ? 'yeni.txt' : 'Adsız klasör', { ok: 'Oluştur', stem: file }); if (n) run(async () => { await api('mkdir', { dir: p.path, name: n, file: !!file }); await p.go(p.path, { select: n }) }) }
async function rename(p) {
  const s = p.order().filter(i => p.sel.has(i)); if (!s.length) return; if (s.length > 1) return bulk(p, s);
  const v = p.ix.indexOf(s[0]), n = p.data.n[s[0]], path = p.full(s[0]);
  const done = async x => { if (x && x !== n) await run(async () => { await api('rename', { pairs: [[path, x]] }); cache.delete(p.path); p.q != null ? p.refresh() : p.go(p.path, { select: x }) }) };
  if (phone.matches) return done(await ask('Yeniden adlandır', n, { stem: !p.isDir(s[0]) }));
  p.vl.show(v); const t = $('.nm>span:not(.ic)', p.vl.pool.get(v)); if (!t) return; const h = t.innerHTML, i = el('<input class="ren" spellcheck="false">'); i.value = n; t.classList.remove('el'); t.style.flex = '1'; t.replaceChildren(i); i.focus(); const d = p.isDir(s[0]) ? -1 : n.lastIndexOf('.'); i.setSelectionRange(0, d > 0 ? d : n.length);
  let end = false; const fin = ok => { if (end) return; end = true; t.innerHTML = h; t.classList.add('el'); t.style.flex = ''; p.vl.box.focus({ preventScroll: true }); if (ok) done(i.value.trim()) };
  i.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter') fin(true); if (e.key === 'Escape') fin(false) }; i.onblur = () => fin(true); i.ondragstart = e => e.preventDefault();
}
function bulk(p, s) {
  const items = s.map(i => ({ path: p.full(i), n: p.data.n[i], m: p.data.m[i], d: p.isDir(i) }));
  const calc = f => items.map((x, k) => {
    const c = x.d ? -1 : x.n.lastIndexOf('.'); let st = c > 0 ? x.n.slice(0, c) : x.n, e = c > 0 ? x.n.slice(c) : '';
    if (f.find.value) { let r; try { r = f.rx.checked ? new RegExp(f.find.value, 'gu') : f.find.value } catch { return x.n } st = st.replaceAll(r, f.rx.checked ? f.rep.value : () => f.rep.value) }
    if (f.pat.value) { const d = new Date(x.m * 1000), z = v => String(v).padStart(2, '0'); st = f.pat.value.replace(/\{(ad|sıra|sira|tarih)(?::(\d))?\}/g, (_, t, w) => t === 'ad' ? st : t === 'tarih' ? `${d.getFullYear()}-${z(d.getMonth() + 1)}-${z(d.getDate())}` : String(k + (+f.st.value || 0)).padStart(+w || 1, '0')) }
    if (f.cs.value === 'l') st = st.toLocaleLowerCase('tr'); if (f.cs.value === 'u') st = st.toLocaleUpperCase('tr'); return st + e;
  });
  dialog({
    title: `${items.length} öğeyi yeniden adlandır`, wide: true, ok: 'Yeniden adlandır', body: `<div style="display:grid;grid-template-columns:1fr 1fr;gap:0 12px"><label class="f"><span>Bul</span><input class="in" name="find" autofocus></label><label class="f"><span>Değiştir</span><input class="in" name="rep"></label><label class="f"><span>Kalıp</span><input class="in" name="pat" placeholder="{tarih} {ad} {sıra:3}"></label><label class="f"><span>Sıra başlangıcı</span><input class="in" name="st" type="number" value="1"></label></div><div class="flexw"><select class="in" name="cs" style="width:auto"><option value="">Harfler aynı kalsın</option><option value="l">küçük harf</option><option value="u">BÜYÜK HARF</option></select><label class="chk"><input type="checkbox" name="rx">Düzenli ifade</label></div><div data-o style="margin-top:10px;max-height:240px;overflow:auto"></div>`,
    init: f => { const u = () => { const r = calc(f); $('[data-o]', f).innerHTML = r.slice(0, 200).map((n, i) => `<div class="line" style="min-height:26px"><span class="el dim" style="flex:1">${esc(items[i].n)}</span>→<span class="el" style="flex:1;${n !== items[i].n ? 'color:var(--acc)' : ''}">${esc(n)}</span></div>`).join('') }; f.oninput = u; u() }, value: calc
  }).then(r => r && run(async () => { await api('rename', { pairs: items.map((x, i) => [x.path, r[i]]) }); toast(`${items.length} öğe yeniden adlandırıldı`, { act: 'Geri al', on: undo }); p.refresh() }));
}
const dl = u => { const a = el(`<a href="${esc(u)}" download style="display:none"></a>`); document.body.append(a); a.click(); a.remove() };
const download = (p) => run(async () => { const s = p.order().filter(i => p.sel.has(i)); if (s.length === 1 && !p.isDir(s[0])) return dl('/api/file?dl=1&path=' + q(p.full(s[0]))); dl('/api/zip?t=' + (await api('zip-ticket', { items: p.picked() })).t) });
const done = new Map(), onDone = (id, f) => { const j = seen.has(id) && jobs.find(x => x.id === id && x.state); j ? f(j) : done.set(id, f) }; // kisa is, istek yaniti gelmeden bitmis olabilir
const result = (id) => new Promise((res, rej) => onDone(id, async j => { const r = await api('job?id=' + id).catch(rej); if (!r) return; r.state === 1 ? res(r) : rej(new Err(r.state === 2 ? 'İptal edildi' : r.errors.at(-1)?.replace(/^Hata: /, '') || 'Başarısız')) }));

function pick(dir, dest) { const i = el(`<input type="file" multiple ${dir ? 'webkitdirectory' : ''} style="display:none">`); i.onchange = () => { upload([...i.files].map(f => [f, f.webkitRelativePath || f.name]), dest); i.remove() }; document.body.append(i); i.click() }
const fid = s => { let o = ''; for (let k = 0; k < 4; k++) { let a = 0xdeadbeef ^ k * 7919, b = 0x41c6ce57 ^ k; for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i); a = Math.imul(a ^ c, 2654435761); b = Math.imul(b ^ c, 1597334677) } o += ((a ^ b >>> 15) >>> 0).toString(16).padStart(8, '0') } return o };
async function upload(files, dest) { // parcali ve kaldigi yerden suren yukleme
  const j = { up: true, title: `${files.length} dosya yükleniyor`, total: files.reduce((a, f) => a + f[0].size, 0), done: 0, state: 0, nerr: 0, errors: [], cur: '', t: Date.now() }; uploads.push(j); drawJobs();
  const queue = [...files], N = 8 << 20;
  const one = async () => {
    for (let x; !j.cancel && (x = queue.shift());) {
      const [f, name] = x, mt = Math.floor(f.lastModified / 1000), u = `upload?dir=${q(dest)}&name=${q(name)}&size=${f.size}&mtime=${mt}&id=${fid(name + '|' + f.size + '|' + mt)}`; j.cur = name; let off = 0, tries = 0, counted = 0;
      const sync = o => { j.done += o - counted; counted = o; off = o };
      for (; ;) try {
        sync(Math.min((await api(u)).offset, f.size));
        do { if (j.cancel) return; const r = await fetch(`/api/${u}&offset=${off}`, { method: 'POST', headers: { 'x-compass': '1' }, body: f.slice(off, off + N) }); const d = await r.json().catch(() => ({})); if (!r.ok) throw new Err(d.error || 'Yükleme hatası', r.status); sync(d.offset); tries = 0; drawJobs() } while (off < f.size); break;
      } catch (e) { if (e.status && e.status !== 409 || ++tries > 5) { j.nerr++; j.errors.push(`${name}: ${e.message}`); break } await new Promise(r => setTimeout(r, 600 * tries)) }
    }
  };
  await Promise.all([one(), one(), one()]); j.state = j.cancel ? 2 : j.nerr ? 3 : 1; j.secs = (Date.now() - j.t) / 1000; toast(j.cancel ? 'Yükleme iptal edildi' : j.nerr ? `${j.nerr} dosya yüklenemedi` : `${files.length} dosya yüklendi`, { err: !!j.nerr }); drawJobs(); refreshAll();
}
const droid = window.CompassAndroid, canOpen = () => (me.mode === 'desktop' || droid) && !me.guest;
const native = (path, reveal) => droid ? droid.open(path) || toast('Bu dosyayı açabilecek uygulama yok', { err: true }) : run(() => api('open', { path, reveal }));
function openFile(p, i) { const k = kind(p.data.n[i]); if (canOpen() && !droid) return native(p.full(i)); if (k === 'zip' && !me.guest) return extract(p.full(i), dirOf(p.full(i))); quick(p, i) }
const extract = (path, dest) => run(async () => { const { job } = await api('extract', { path, dest }); onDone(job, j => j.state === 1 && toast('Arşiv açıldı')) });
const archive = async p => { const it = p.picked(), n = await ask('Arşiv adı', (it.length === 1 ? base(it[0]) : base(p.path)) + '.zip', { ok: 'Sıkıştır', stem: true }); if (n) run(() => api('archive', { items: it, dest: p.q != null ? dirOf(it[0]) : p.path, name: n })) };
const hash = path => run(async () => { const { job } = await api('hash', { path }); toast('Sağlama hesaplanıyor…'); const r = (await result(job)).result; dialog({ title: 'Sağlama değerleri', text: base(path), wide: true, cancel: '', body: Object.entries(r).map(([k, v]) => `<label class="f"><span>${k.toUpperCase()}</span><input class="in" readonly value="${v}" data-sel></label>`).join('') + '<label class="f"><span>Karşılaştır</span><input class="in" data-c placeholder="Beklenen değeri yapıştırın"><small data-r></small></label>', init: f => $('[data-c]', f).oninput = e => { const x = e.target.value.trim().toLowerCase(), k = Object.keys(r).find(k => r[k] === x); $('[data-r]', f).textContent = !x ? '' : k ? `✓ ${k.toUpperCase()} ile eşleşiyor` : '✗ Eşleşmiyor' } }) });
async function sendTo(items) {
  const r = await dialog({ title: 'Cihaza gönder', text: `${items.length} öğe. Karşı cihazda Compass’ın “Cihazlar arası aktarım” sayfası açık olmalı.`, ok: 'Gönder', body: `<div data-l class="dim" style="margin-bottom:10px">Cihazlar aranıyor…</div><label class="f"><span>Adres</span><input class="in" name="addr" placeholder="192.168.1.20:7870" required></label><label class="f"><span>PIN</span><input class="in" name="pin" inputmode="numeric" autocomplete="off" required></label>`, value: f => ({ addr: f.addr.value, pin: f.pin.value }), init: f => api('peers').then(l => { const b = $('[data-l]', f); b.innerHTML = l.length ? l.map(x => `<button type="button" class="nav" data-a="${esc(x.addr)}">${I('desktop')}<span class="sp">${esc(x.name)}</span><small>${esc(x.addr)}</small></button>`).join('') : 'Cihaz bulunamadı, adresi elle yazın.'; b.onclick = e => { const a = e.target.closest('[data-a]'); if (a) { f.addr.value = a.dataset.a; f.pin.focus() } } }).catch(() => { }) });
  if (r) run(() => api('send', { ...r, items }));
}
const fav = path => run(async () => { const u = me.user.includes(path) ? me.user.filter(x => x !== path) : [...me.user, path]; await api('config', { favorites: u }); me.user = u; side() });

const itemMenu = p => {
  const it = p.picked(), one = it.length === 1, i = one ? [...p.sel][0] : -1, dir = one && p.isDir(i), g = me.guest;
  return [one && { t: 'Aç', i: 'open', f: () => p.open(p.ix.indexOf(i)), k: 'Enter' }, dir && { t: 'Yeni sekmede aç', i: 'plus', f: () => newTab(it[0]) }, one && !dir && { t: 'Hızlı bakış', i: 'eye', f: () => quick(p, i), k: 'Space' }, one && !dir && droid && { t: 'Başka uygulamada aç', i: 'open', f: () => native(it[0]) }, one && canOpen() && !droid && { t: 'Sistem gezgininde göster', i: 'folder', f: () => native(it[0], true) }, p.q != null && one && { t: 'Klasörünü aç', i: 'folder', f: () => p.go(dirOf(it[0]), { select: base(it[0]) }) }, '-',
  !droid && { t: it.length > 1 || dir ? 'Zip olarak indir' : 'İndir', i: 'download', f: () => download(p) },
  ...g ? [] : [{ t: 'Cihaza gönder…', i: 'send', f: () => sendTo(it) }, '-', { t: 'Kopyala', i: 'copy', f: () => setClip(it, false), k: 'Ctrl+C' }, { t: 'Kes', i: 'cut', f: () => setClip(it, true), k: 'Ctrl+X' }, { t: 'Şuraya kopyala…', i: 'copy', f: async () => { const d = await pickFolder('Şuraya kopyala', dirOf(it[0]), 'Buraya kopyala'); d && transfer(it, d, false) } }, { t: 'Şuraya taşı…', i: 'fwd', f: async () => { const d = await pickFolder('Şuraya taşı', dirOf(it[0]), 'Buraya taşı'); d && transfer(it, d, true) } }, { t: one ? 'Yeniden adlandır' : 'Toplu yeniden adlandır…', i: 'edit', f: () => rename(p), k: 'F2' }, '-',
  { t: 'Sıkıştır…', i: 'zip', f: () => archive(p) }, one && kind(it[0]) === 'zip' && { t: 'Burada aç', i: 'zip', f: () => extract(it[0], dirOf(it[0])) }, one && !dir && { t: 'Sağlama değeri', i: 'hash', f: () => hash(it[0]) }, dir && { t: 'Boyutunu analiz et', i: 'pie', f: () => { usageAt = it[0]; openTool('tool:usage') } }, dir && { t: me.user.includes(it[0]) ? 'Favorilerden çıkar' : 'Favorilere ekle', i: 'star', f: () => fav(it[0]) }, { t: one ? dir ? 'Klasör yolunu kopyala' : 'Dosya yolunu kopyala' : 'Yolları kopyala', i: 'copy', f: () => copyPaths(p), k: 'Ctrl+Shift+C' }, { t: 'Yenile', i: 'sync', f: refreshAll, k: 'F5' }, one && { t: 'Bilgi', i: 'info', f: () => infoDlg(it[0]) }, '-', { t: 'Çöpe taşı', i: 'trash', red: true, f: () => del(it), k: 'Delete' }, { t: 'Kalıcı olarak sil…', i: 'trash', red: true, f: () => del(it, true) }]];
};
const copyPaths = p => { const v = p.picked(); copyText((v.length ? v : [p.path]).join('\n'), v.length > 1 ? `${v.length} yol kopyalandı` : 'Yol kopyalandı') };
const bgMenu = p => [{ t: 'Yenile', i: 'sync', f: refreshAll, k: 'F5' }, phone.matches && { t: 'Yeni sekme', i: 'plus', f: () => newTab() }, { t: 'Yeni klasör', i: 'folder', f: () => create(p), k: 'Ctrl+Shift+N' }, !me.guest && { t: 'Yeni dosya', i: 'doc', f: () => create(p, true) }, clip && { t: `${clip.items.length} öğeyi yapıştır`, i: 'paste', f: () => paste(p), k: 'Ctrl+V' }, p.q == null && { t: 'Klasör yolunu kopyala', i: 'copy', f: () => copyText(p.path), k: 'Ctrl+Shift+C' }, '-', { t: 'Dosya yükle…', i: 'upload', f: () => pick(false, p.path) }, !touch.matches && { t: 'Klasör yükle…', i: 'upload', f: () => pick(true, p.path) }, '-', phone.matches && { t: 'Seç', i: 'select', f: () => { p.mode = true; shell() } }, phone.matches && { t: p.view === 'grid' ? 'Liste görünümü' : 'Simge görünümü', i: p.view === 'grid' ? 'list' : 'grid', f: () => p.setView(p.view === 'grid' ? 'list' : 'grid') }, { t: 'Sırala…', i: 'sync', f: () => sortMenu(p) }, { t: pref.hidden ? 'Gizli dosyaları sakla' : 'Gizli dosyaları göster', i: 'eye', f: toggleHidden, k: 'Ctrl+H' }, !me.guest && { t: 'Boyutunu analiz et', i: 'pie', f: () => { usageAt = p.path; openTool('tool:usage') } }, undoN > 0 && { t: 'Geri al', i: 'undo', f: undo, k: 'Ctrl+Z' }];
const sortMenu = p => menu(innerWidth / 2 - 100, 120, [['n', 'Ad'], ['m', 'Değiştirilme tarihi'], ['s', 'Boyut'], ['k', 'Tür']].map(([k, t]) => ({ t: t + (p.sort === k ? p.desc ? ' ↓' : ' ↑' : ''), i: p.sort === k ? 'check' : 'sync', f: () => p.setSort(k) })));
const toggleHidden = () => { pref.hidden = !pref.hidden; save(); panes().forEach(p => { if (!p.tool) { p.arrange(); p.sel.clear(); p.foc = -1; p.render() } }) };
const copyText = (t, msg = 'Yol kopyalandı') => { const a = el('<textarea style="position:fixed;opacity:0"></textarea>'); a.value = t; document.body.append(a); a.select(); document.execCommand('copy'); a.remove(); toast(msg) };
function preview(n, d) { // yan panelde gercek icerik
  const e = ext(n), k = EK[e], u = '/api/file?path=' + q(d.path), th = `<img class="big" alt="" data-t="${esc(thumbUrl(d.path, d.mtime, 800))}">`, ic = icon(n, d.dir, d.path, d.link, d.mtime, true); if (d.dir) return ic;
  if (CLIP.has(e)) return `<div class="pv"><video src="${esc(u)}" muted loop autoplay playsinline controls></video></div>`; if (k === 'audio') return `${ic}<audio controls preload="none" src="${esc(u)}"></audio>`;
  if (RAWIMG.has(e)) return `<div class="pv"><img class="big ok" alt="" src="${esc(u)}"></div>`; return THUMB.has(e) && k !== 'audio' ? `<div class="pv">${ic}${th}</div>` : PEEK.has(e) ? `<div class="pv txt" data-peek="${esc(d.path)}">${ic}</div>` : ic;
}
function wirePreview(n) {
  const b = $('.pv img.big[data-t]', n), t = $('.pv.txt', n), v = $('.pv video', n); shots.add(n); if (b) b.addEventListener('load', () => $('.pv .ic', n)?.remove());
  if (v) v.onerror = () => { const p = v.closest('.pv'); p.outerHTML = icon(base(n.dataset.p), false, n.dataset.p, 0, n.dataset.m); shots.add(n) };
  if (t) api('peek?path=' + q(t.dataset.peek)).then(c => { if (c.t && t.isConnected) t.innerHTML = `<pre>${esc(c.t)}</pre>` }).catch(() => { });
}
const infoHtml = (n, d) => `${preview(n, d)}<h2>${esc(n)}</h2><dl><dt>Tür</dt><dd>${esc(kindName(n, d.dir))}</dd><dt>Boyut</dt><dd>${size(d.size)}${d.size > 1023 ? ` (${nf.format(d.size)} B)` : ''}</dd>${d.count != null ? `<dt>Öğe</dt><dd>${nf.format(d.count)}</dd>` : ''}${d.dim ? `<dt>Boyutlar</dt><dd>${d.dim[0]} × ${d.dim[1]}</dd>` : ''}<dt>Değiştirilme</dt><dd>${date(d.mtime)}</dd>${d.ctime ? `<dt>Oluşturulma</dt><dd>${date(d.ctime)}</dd>` : ''}${d.mode ? `<dt>İzinler</dt><dd>${d.mode}</dd>` : ''}${d.link ? `<dt>Bağlantı</dt><dd>${esc(d.link)}</dd>` : ''}<dt>Konum</dt><dd>${esc(dirOf(d.path))}</dd></dl>`;
const infoDlg = p => run(async () => { const d = await api('info?path=' + q(p)); dialog({ title: 'Bilgi', cancel: '', body: `<div class="insp" style="width:auto;border:0;background:none;padding:0;display:block" data-p="${esc(p)}" data-m="${d.mtime}">${infoHtml(base(p), d)}</div>`, init: f => wirePreview($('.insp', f)) }) });

// ---- Hizli bakis ----
function quick(p, i) {
  const list = p.ix.filter(k => !p.isDir(k)); let at = list.indexOf(i); if (at < 0) return; const back = document.activeElement;
  const v = el(`<div class="ql" role="dialog" aria-modal="true" aria-label="Hızlı bakış" tabindex="-1"><header data-drag><button class="tb" data-x aria-label="Kapat">${I('x')}</button><span class="el sp" style="font-weight:600"></span><span data-a class="flexw"></span><button class="tb" data-p aria-label="Önceki">${I('back')}</button><button class="tb" data-n aria-label="Sonraki">${I('fwd')}</button></header><div class="stage"></div></div>`);
  // Pencere, dosyanin simgesinden buyuyerek acilir ve oraya kuculerek kapanir.
  const from = k => { const r = $('.ic', p.vl?.pool.get(p.ix.indexOf(k)))?.getBoundingClientRect(), s = $('.stage', v).getBoundingClientRect(); return r && r.top > 0 && r.bottom < innerHeight ? `translate(${r.left + r.width / 2 - s.left - s.width / 2}px,${r.top + r.height / 2 - s.top - s.height / 2}px) scale(${Math.max(.04, r.height / s.height)})` : null };
  let dirty = false, saving = null; const close = async () => { await saving; if (dirty && !await dialog({ title: 'Değişiklikler kaydedilmedi', text: 'Kapatırsanız düzenlemeleriniz kaybolur.', ok: 'Kaydetmeden kapat', red: true })) return; $$('video,audio', v).forEach(m => m.pause()); fx($('.stage', v), [{ transform: 'none' }, { transform: from(list[at]) || 'scale(.92)' }], { duration: 220, fill: 'forwards' }); leave(v, [{ opacity: 1 }, { opacity: 0 }], 220); back?.focus?.({ preventScroll: true }); p.sel = new Set([list[at]]); p.foc = p.ix.indexOf(list[at]); p.vl?.update(); p.vl?.show(p.foc); status() };
  const move = d => { if (dirty || !list[at + d] && list[at + d] !== 0) return; at += d; show(); fx($('.stage', v), [{ opacity: 0, transform: `translateX(${d * 60}px)` }, { opacity: 1, transform: 'none' }], { duration: 260 }) };
  const show = async () => {
    const k = list[at], n = p.data.n[k], path = p.full(k), u = '/api/file?path=' + q(path), kd = kind(n), st = $('.stage', v), me_ = at; $('header .sp', v).textContent = n; $('[data-p]', v).disabled = !at; $('[data-n]', v).disabled = at === list.length - 1;
    $('[data-a]', v).innerHTML = `<button class="tb" data-d aria-label="İndir">${I('download')}</button>${canOpen() ? `<button class="tb" data-o aria-label="Varsayılan uygulamada aç">${I('open')}</button>` : ''}`; $('[data-d]', v).onclick = () => dl(u + '&dl=1'); if (canOpen()) $('[data-o]', v).onclick = () => native(path);
    const card = m => st.innerHTML = `<div style="text-align:center">${icon(n, false)}<h2>${esc(n)}</h2><p>${size(p.data.s[k])} · ${date(p.data.m[k])}</p>${m ? `<p style="opacity:.7;margin-top:8px">${esc(m)}</p>` : ''}</div>`;
    if (kd === 'image') { const big = IMG.has(ext(n)) && p.data.s[k] > 4e6 || !IMG.has(ext(n)) && !RAWIMG.has(ext(n)); st.innerHTML = `<img alt="${esc(n)}" src="${esc(big ? thumbUrl(path, p.data.m[k], 1600) : u)}">`; for (const o of [at + 1, at - 1]) if (IMG.has(ext(p.data.n[list[o]] || ''))) new Image().src = p.data.s[list[o]] > 4e6 ? thumbUrl(p.full(list[o]), p.data.m[list[o]], 1600) : '/api/file?path=' + q(p.full(list[o])); $('img', st).onerror = () => card('Bu resim biçimi önizlenemiyor') }
    else if (kd === 'video') st.innerHTML = `<video controls autoplay playsinline src="${esc(u)}"></video>`; else if (kd === 'audio') st.innerHTML = `<audio controls autoplay src="${esc(u)}"></audio>`; else if (kd === 'pdf' && !touch.matches) st.innerHTML = `<iframe title="${esc(n)}" src="${esc(u)}"></iframe>`;
    else if ((TEXT(kd) || !kd) && p.data.s[k] < 5 << 20 && !me.guest) try {
      const d = await api('text?path=' + q(path)); if (me_ !== at) return; const t = el('<textarea spellcheck="false" aria-label="İçerik"></textarea>'); t.value = d.text; t.readOnly = !d.editable; st.replaceChildren(t);
      if (d.editable) { const b = el('<button class="btn pri" disabled>Kaydet</button>'), crlf = d.text.includes('\r\n'); $('[data-a]', v).prepend(b); const sv = () => saving = run(async () => { b.disabled = true; const sent = t.value; try { Object.assign(d, await api('text', { path, text: crlf ? sent.replace(/\r?\n/g, '\r\n') : sent, mtime: d.mtime, size: d.size }, 'PUT')); dirty = t.value !== sent; b.disabled = !dirty; toast('Kaydedildi') } catch (e) { b.disabled = false; throw e } }); b.onclick = sv; t.oninput = () => { dirty = true; b.disabled = false }; t.onkeydown = e => { if ((e.ctrlKey || e.metaKey) && e.key === 's') { e.preventDefault(); if (dirty && !b.disabled) sv() } if (e.key !== 'Escape') e.stopPropagation() } }
    } catch (e) { card(e.message) } else card();
  };
  $('[data-x]', v).onclick = close; $('[data-p]', v).onclick = () => move(-1); $('[data-n]', v).onclick = () => move(1);
  let x0; v.ontouchstart = e => x0 = e.touches[0].clientX; v.ontouchend = e => { const d = e.changedTouches[0].clientX - x0; if (Math.abs(d) > 70 && !e.target.closest('textarea,video,audio')) move(d < 0 ? 1 : -1) };
  v.onkeydown = e => { e.stopPropagation(); if (e.key === 'Escape' || e.key === ' ' && !e.target.closest('button')) { e.preventDefault(); close() } else if (e.key === 'ArrowRight') move(1); else if (e.key === 'ArrowLeft') move(-1) };
  $('#layer').append(v); v.focus(); fx(v, [{ opacity: 0 }, { opacity: 1 }], { duration: 180 }); fx($('.stage', v), [{ transform: from(i) || 'scale(.9)' }, { transform: 'none' }], { duration: 460, easing: SPRING }); show();
}

// ---- Arac sayfalari ----
// Erisilebilen en ust klasor; masaustunde sinir yok.
const rootOf = p => me.guest ? me.home : me.mode === 'desktop' ? null : me.places.vol.map(v => v.p).filter(v => p === v || p.startsWith(v.endsWith(sep) ? v : v + sep)).sort((a, b) => b.length - a.length)[0];
let usageAt = null;
const pathField = (k, label, v = '') => `<label class="f"><span>${label}</span><span class="pathf"><input class="in" name="${k}" value="${esc(v)}" spellcheck="false"><button type="button" class="btn" data-pick="${k}">Seç…</button></span></label>`;
const bindPick = r => r.addEventListener('click', async e => { const b = e.target.closest('[data-pick]'); if (!b) return; const i = $(`[name=${b.dataset.pick}]`, r), p = await pickFolder('Klasör seç', i.value || me.home); if (p) { i.value = p; i.dispatchEvent(new Event('change', { bubbles: true })) } });
const PAGES = {
  'tool:home'(w) { w.innerHTML = navHtml(); w.onclick = navClick },
  'tool:tools'(w) { w.innerHTML = ['usage', 'dups', 'backup', 'share', 'ftp', 'sync', 'trash', 'settings'].map(k => nav('tool:' + k)).join(''); w.onclick = navClick },
  'tool:jobs'(w) { w.dataset.jobs = 1; drawJobs() },
  async 'tool:usage'(w, pane) {
    const at = usageAt ||= me.home; w.innerHTML = `<h1>Disk analizi</h1><p class="lead">Alanı neyin doldurduğunu görün. Klasöre tıklayarak içine girin.</p>`; const f = el(`<div>${pathField('p', 'Klasör', at)}</div>`); bindPick(f); f.onchange = e => { usageAt = e.target.value; pane.render() }; w.append(f); const o = el('<div><p class="dim">Hesaplanıyor…</p></div>'); w.append(o);
    try {
      const d = await api('usage?path=' + q(at)); if (!o.isConnected) return; const COL = ['#0a63c9', '#4b49b8', '#8944ab', '#c9235a', '#b8500b', '#8a6500', '#24803a', '#0f7a83'];
      o.innerHTML = `<div class="flexw" style="margin-bottom:10px"><strong>${size(d.s)}</strong><span class="dim">${nf.format(d.c)} öğe</span><span class="sp"></span>${dirOf(at) !== at && rootOf(at) !== at ? `<button class="btn" data-go="${esc(dirOf(at))}">${I('up')}Üst klasör</button>` : ''}<button class="btn" data-open>Klasörü aç</button></div><div class="tm" role="group" aria-label="Boyut haritası"></div><div class="card" style="margin-top:14px">${d.k.slice(0, 40).map(k => `<div class="line">${icon(k.n, k.d)}<span class="el sp">${esc(k.n)}</span><div class="prog" style="width:120px"><i style="width:${100 * k.s / d.s}%"></i></div><span class="num" style="width:80px;text-align:right">${size(k.s)}</span></div>`).join('') || 'Bu klasör boş.'}</div>`;
      const tm = $('.tm', o), W = tm.clientWidth, H = tm.clientHeight, out = [];
      const lay = (ks, x, y, w, h, dep, path, col) => { // squarified treemap
        ks = ks.filter(k => k.s > 0); let tot = ks.reduce((a, k) => a + k.s, 0); let i = 0; while (i < ks.length && w > 3 && h > 3) {
          const sh = Math.min(w, h), sc = w * h / tot; let row = [], sum = 0, best = Infinity; while (i < ks.length) { const s2 = sum + ks[i].s, t = s2 * sc / sh, mx = Math.max(...row.concat(ks[i]).map(k => { const l = k.s * sc / t; return Math.max(l / t, t / l) })); if (mx > best) break; best = mx; sum = s2; row.push(ks[i++]) }
          const t = sum * sc / sh; let o2 = 0; for (const k of row) { const l = k.s * sc / t, r = w >= h ? [x, y + o2, t, l] : [x + o2, y, l, t]; o2 += l; const c = col ?? COL[out.length % 8], full = join(path, k.n); if (r[2] > 4 && r[3] > 4) { out.push(`<button style="left:${r[0]}px;top:${r[1]}px;width:${r[2]}px;height:${r[3]}px;background:${c}${dep ? 'd0' : ''}" title="${esc(k.n)} — ${size(k.s)}" data-${k.d ? 'go' : 'file'}="${esc(full)}">${r[2] > 46 && r[3] > 20 ? `${esc(k.n)}<small>${size(k.s)}</small>` : ''}</button>`); if (dep < 1 && k.k?.length && r[2] > 90 && r[3] > 80) lay(k.k, r[0] + 3, r[1] + 36, r[2] - 6, r[3] - 39, dep + 1, full, c) } }
          if (w >= h) { x += t; w -= t } else { y += t; h -= t } tot -= sum
        }
      }; lay(d.k, 0, 0, W, H, 0, at); tm.innerHTML = out.join('');
      o.onclick = e => { const g = e.target.closest('[data-go]'), fl = e.target.closest('[data-file]'); if (g) { usageAt = g.dataset.go; pane.render() } else if (fl) pane.go(dirOf(fl.dataset.file), { select: base(fl.dataset.file) }); else if (e.target.closest('[data-open]')) pane.go(at) };
    } catch (e) { o.innerHTML = `<p style="color:var(--red)">${esc(e.message)}</p>` }
  },
  'tool:dups'(w) {
    w.innerHTML = `<h1>Kopya bulucu</h1><p class="lead">İçeriği bire bir aynı dosyaları bulur. Karşılaştırma ada değil içeriğe göre yapılır.</p><form>${pathField('p', 'Klasör', me.home)}<div class="flexw"><label>En küçük boyut <select class="in" name="min" style="width:auto"><option value="1">Tümü</option><option value="102400">100 KB</option><option value="1048576" selected>1 MB</option><option value="104857600">100 MB</option></select></label><button class="btn pri">Tara</button></div></form><div data-o style="margin-top:16px"></div>`; const f = $('form', w), o = $('[data-o]', w); bindPick(f);
    f.onsubmit = e => { e.preventDefault(); o.innerHTML = '<p class="dim">Taranıyor… İlerlemeyi işlemler listesinde görebilirsiniz.</p>'; run(async () => { try { const r = (await result((await api('dups', { path: f.p.value, min: +f.min.value })).job)).result; show(r) } catch (x) { o.innerHTML = ''; throw x } }) };
    const show = r => {
      if (!r.groups.length) return o.innerHTML = '<p>Kopya dosya yok.</p>'; o.innerHTML = `<div class="card"><div class="flexw"><strong>${size(r.waste)} kazanılabilir</strong><span class="dim">${nf.format(r.count)} grup${r.count > 1000 ? ', en büyük 1000 tanesi gösteriliyor' : ''}</span><span class="sp"></span><button class="btn" data-k="old">En eskiyi tut</button><button class="btn" data-k="new">En yeniyi tut</button><button class="btn red" data-del disabled>Seçilenleri çöpe taşı</button></div></div>` + r.groups.map((g, i) => `<div class="card"><h2>${size(g.size)} × ${g.files.length}</h2>${g.files.map(x => `<label class="chk"><input type="checkbox" data-g="${i}" data-p="${esc(x.p)}" data-z="${g.size}"><span style="overflow-wrap:anywhere">${esc(x.p)} <small class="dim">${date(x.m)}</small></span></label>`).join('')}</div>`).join('');
      const all = () => $$('[data-g]', o), upd = () => { const c = all().filter(x => x.checked), b = $('[data-del]', o); b.disabled = !c.length; b.textContent = c.length ? `${c.length} dosyayı çöpe taşı (${size(c.reduce((a, x) => a + +x.dataset.z, 0))})` : 'Seçilenleri çöpe taşı' };
      o.onchange = e => { const b = e.target, g = all().filter(x => x.dataset.g === b.dataset.g); if (g.every(x => x.checked)) { b.checked = false; toast('Her gruptan en az bir dosya kalmalı') } upd() }; // son kopya silinemez
      o.onclick = e => { const k = e.target.dataset?.k; if (k) { r.groups.forEach((g, i) => { const c = all().filter(x => +x.dataset.g === i); c.forEach((x, j) => x.checked = k === 'old' ? j > 0 : j < c.length - 1) }); upd() } if (e.target.matches?.('[data-del]')) { const c = all().filter(x => x.checked); del(c.map(x => x.dataset.p)); c.forEach(x => x.closest('label').remove()); upd() } };
    };
  },
  async 'tool:backup'(w, pane) {
    w.innerHTML = `<h1>Yedekleme</h1><p class="lead">Yalnızca değişen parçalar kaydedilir, her yedek tam bir görüntü gibi geri yüklenir. Yedekler şifrelenmez.</p><div data-o></div><button class="btn pri" data-new>${I('plus')}Yeni yedek görevi</button>`; const o = $('[data-o]', w);
    const l = await run(() => api('backups')) || []; if (!o.isConnected) return;
    o.innerHTML = l.map(b => `<div class="card" data-id="${b.id}"><div class="flexw"><h2 class="sp">${esc(b.name)}</h2><span class="tag">${b.every_hours ? b.every_hours % 24 ? `${b.every_hours} saatte bir` : b.every_hours === 24 ? 'Her gün' : `${b.every_hours / 24} günde bir` : 'Elle'}</span></div><p class="dim" style="margin:4px 0 12px;overflow-wrap:anywhere">${esc(b.sources.join(', '))} → ${esc(b.dest)}<br>${b.last ? 'Son çalışma: ' + date(b.last) : 'Henüz çalışmadı'}</p><div class="flexw"><button class="btn pri" data-a="run">Şimdi yedekle</button><button class="btn" data-a="snaps">Geri yükle…</button><button class="btn" data-a="verify">Doğrula</button><button class="btn" data-a="edit">Düzenle</button><button class="btn" data-a="del">Kaldır</button></div></div>`).join('') || '<div class="card">Henüz yedek görevi yok.</div>';
    const edit = b => dialog({ title: b.id ? 'Yedek görevini düzenle' : 'Yeni yedek görevi', wide: true, ok: 'Kaydet', body: `<label class="f"><span>Ad</span><input class="in" name="name" value="${esc(b.name || 'Belgelerim')}" required autofocus></label>${pathField('src', 'Yedeklenecek klasör', b.sources?.[0] || '')}${pathField('dest', 'Hedef (boş ya da yeni klasör)', b.dest || '')}<div style="display:grid;grid-template-columns:1fr 1fr;gap:12px"><label class="f"><span>Sıklık</span><select class="in" name="ev">${[[0, 'Elle'], [1, 'Saatte bir'], [6, '6 saatte bir'], [24, 'Her gün'], [168, 'Haftada bir']].map(([v, t]) => `<option value="${v}" ${v === (b.every_hours ?? 24) ? 'selected' : ''}>${t}</option>`).join('')}</select></label><label class="f"><span>Saklanacak yedek</span><input class="in" name="keep" type="number" min="0" value="${b.keep ?? 30}"><small>0: hiçbiri silinmez</small></label></div><label class="f"><span>Hariç tut (virgülle)</span><input class="in" name="ex" value="${esc((b.excludes || ['node_modules', '.git']).join(', '))}"></label><p class="dim">Zamanlanmış yedekler Compass açıkken çalışır.</p>`, init: bindPick, value: f => ({ id: b.id || '', name: f.name.value ?? f.elements.name.value, sources: [f.src.value.trim(), ...(b.sources || []).slice(1)], dest: f.dest.value.trim(), every_hours: +f.ev.value, keep: +f.keep.value || 0, excludes: f.ex.value.split(',').map(x => x.trim()).filter(Boolean) }) }).then(r => { if (r) run(async () => { await api('backups', r); pane.render() }) });
    $('[data-new]', w).onclick = () => edit({});
    o.onclick = async e => {
      const a = e.target.closest('[data-a]')?.dataset.a, id = e.target.closest('[data-id]')?.dataset.id, b = l.find(x => x.id === id); if (!a) return;
      if (a === 'run') run(async () => { onDone((await api('backups/run', { id })).job, j => { if (j.state === 1) { toast(`Yedek tamam: ${size(j.result.added)} eklendi${j.nerr ? `, ${j.nerr} dosya okunamadı` : ''}`, { err: !!j.nerr }); if (pane.path === 'tool:backup') pane.render() } }) });
      if (a === 'verify') run(async () => { onDone((await api('backups/verify', { id })).job, j => j.state === 1 && toast(j.nerr ? `${j.nerr} parça bozuk` : 'Yedek sağlam, tüm parçalar doğrulandı', { err: !!j.nerr })) });
      if (a === 'edit') edit(b); if (a === 'del' && await dialog({ title: `“${b.name}” görevi kaldırılsın mı?`, text: 'Alınmış yedekler hedef klasörde kalır.', ok: 'Kaldır', red: true })) run(async () => { await api('backups/delete', { id }); pane.render() });
      if (a === 'snaps') run(async () => { const s = await api('backups/snaps?id=' + id); if (!s.length) return toast('Henüz yedek yok'); restore(id, s) });
    };
    const restore = (id, s) => dialog({
      title: 'Geri yükle', wide: true, ok: 'Seçileni geri yükle…', body: `<label class="f"><span>Yedek</span><select class="in" name="sn">${s.map(x => `<option value="${x.id}">${date(x.at)} — ${nf.format(x.files)} dosya, ${size(x.bytes)}${x.errors ? ` (${x.errors} hata)` : ''}</option>`).join('')}</select></label><div class="flexw" style="margin-bottom:6px"><button type="button" class="tb" data-up aria-label="Üst">${I('up')}</button><span class="el sp dim" data-c></span></div><div class="pick"></div>`,
      init: f => { const go = pre => run(async () => { f.pre = pre; const r = await api(`backups/browse?id=${id}&snap=${f.sn.value}&prefix=${q(pre)}`); $('[data-c]', f).textContent = pre ? 'Geri yüklenecek: ' + pre.replace(/^\d+\/?/, '…/') : 'Geri yüklenecek: tüm yedek'; $('.pick', f).innerHTML = r.sort((a, b) => b.d - a.d).map(x => `<button type="button" class="nav" data-p="${esc(x.p)}">${I(x.d ? 'folder' : 'doc')}<span class="el sp">${esc(x.n)}</span><small>${x.d ? '' : size(x.s)}</small></button>`).join('') }); f.sn.onchange = () => go(''); $('.pick', f).onclick = e => { const b = e.target.closest('[data-p]'); if (b) go(b.dataset.p) }; $('[data-up]', f).onclick = () => go(f.pre.includes('/') ? f.pre.slice(0, f.pre.lastIndexOf('/')) : ''); go('') }, value: f => ({ snap: f.sn.value, prefix: f.pre })
    }).then(async r => { if (!r) return; const to = await pickFolder('Nereye geri yüklensin?', me.home, 'Buraya geri yükle'); if (to) run(async () => { onDone((await api('backups/restore', { id, ...r, to, policy: 'keep' })).job, j => j.state === 1 && toast(j.nerr ? `${j.nerr} öğe geri yüklenemedi` : 'Geri yükleme tamam', { err: !!j.nerr, act: 'Göster', on: () => pane.go(to) })) }) });
  },
  async 'tool:share'(w, pane) {
    w.innerHTML = `<h1>Cihazlar arası aktarım</h1><p class="lead">Aynı ağdaki telefon ya da bilgisayar, seçtiğiniz klasöre tarayıcıdan bağlanır. Uygulama kurmak gerekmez.</p><div data-o></div>`; const o = $('[data-o]', w), s = await run(() => api('share')); if (!s || !o.isConnected) return;
    if (s.on) o.innerHTML = `<div class="card flexw" style="gap:22px"><div class="qr">${s.qr}</div><div class="sp" style="min-width:220px"><h2>Kamerayla okutun</h2><p class="dim">ya da tarayıcıda açın:</p><p style="font-weight:600;user-select:text;margin:4px 0 12px">http://${esc(s.addr)}</p><p class="dim">PIN</p><p class="pin">${s.pin.slice(0, 4)} ${s.pin.slice(4)}</p><p class="dim" style="margin:12px 0;overflow-wrap:anywhere">Yalnızca bu klasör görünür: ${esc(s.dir)}</p><button class="btn red" data-off>Paylaşımı durdur</button></div></div><p class="dim">Bağlanan kişi bu klasördeki dosyaları indirebilir ve yeni dosya ekleyebilir; silemez. Aktarım yerel ağda şifresizdir, güvenmediğiniz ağlarda açmayın.</p>`;
    else o.innerHTML = `<form class="card">${pathField('d', 'Paylaşılacak klasör', store.get('share', me.places.fav.find(p => p.i === 'download')?.p || me.home))}<button class="btn pri">Paylaşımı başlat</button></form><p class="dim">Başka bir Compass’a göndermek için dosyaya sağ tıklayıp “Cihaza gönder”i seçin.</p>`;
    const f = $('form', o); if (f) { bindPick(f); f.onsubmit = e => { e.preventDefault(); store.set('share', f.d.value); run(async () => { await api('share', { dir: f.d.value }); pane.render() }) } } $('[data-off]', o)?.addEventListener('click', () => run(async () => { await api('share', {}); pane.render() }));
  },
  async 'tool:ftp'(w, pane) {
    w.innerHTML = `<h1>FTP sunucusu</h1><p class="lead">Aynı Wi-Fi’deki telefon, televizyon, kamera ya da bilgisayar seçtiğiniz klasöre bir FTP uygulamasıyla bağlanır.</p><div data-o></div>`; const o = $('[data-o]', w), s = await run(() => api('ftp')); if (!s || !o.isConnected) return;
    const fact = (t, v) => `<div class="line"><span class="dim" style="width:110px">${t}</span><strong class="sp" style="user-select:text;overflow-wrap:anywhere">${esc(v)}</strong><button class="btn" data-cp="${esc(v)}">Kopyala</button></div>`;
    if (s.on) {
      o.innerHTML = `<div class="card flexw" style="gap:22px;align-items:flex-start"><div class="qr">${s.qr}</div><div class="sp" style="min-width:250px"><h2><span class="live"></span>Sunucu çalışıyor <span class="tag" data-n></span></h2>${fact('Adres', s.url)}${s.anon ? '<p class="dim" style="margin:10px 0">Parola istenmez, dosyalar yalnızca okunur.</p>' : fact('Kullanıcı', s.user) + fact('Parola', s.pass)}<p class="dim" style="margin:10px 0;overflow-wrap:anywhere">${s.write ? 'Okuma ve yazma' : 'Yalnızca okuma'}: ${esc(s.dir)}</p><button class="btn red" data-off>Sunucuyu durdur</button></div></div><p class="dim">Bağlanmak için FileZilla, WinSCP ya da telefonunuzun dosya yöneticisinde “ağ/FTP” bölümünü kullanın. FTP şifresizdir: yalnızca güvendiğiniz ağda açın. Yerel ağ dışından gelen bağlantılar reddedilir.</p>`;
      const n = c => { const t = $('[data-n]', o); if (t) t.textContent = c ? c + ' bağlı' : 'Bağlantı bekleniyor' }; n(s.clients); const iv = setInterval(async () => { if (!o.isConnected) return clearInterval(iv); const x = await api('ftp').catch(() => null); if (x?.on) n(x.clients) }, 2500);
      o.onclick = e => { const b = e.target.closest('[data-cp]'); if (b) copyText(b.dataset.cp, 'Kopyalandı') }; $('[data-off]', o).onclick = () => run(async () => { await api('ftp', {}); pane.render() }); return;
    }
    const c = store.get('ftp', {}), rnd = () => [...crypto.getRandomValues(new Uint8Array(8))].map(x => 'abcdefghjkmnpqrstuvwxyz23456789'[x % 31]).join('');
    o.innerHTML = `<form class="card">${pathField('d', 'Paylaşılacak klasör', c.dir || me.places.fav.find(p => p.i === 'download')?.p || me.home)}<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:0 12px"><label class="f"><span>Kullanıcı adı</span><input class="in" name="u" value="${esc(c.user || 'compass')}" autocomplete="off" spellcheck="false"></label><label class="f"><span>Parola (en az 6 karakter)</span><input class="in" name="p" value="${esc(c.pass || rnd())}" autocomplete="off" spellcheck="false"></label><label class="f"><span>Bağlantı noktası</span><input class="in" name="port" type="number" min="1" max="65535" value="${c.port || 2121}"></label></div><label class="chk"><input type="checkbox" name="wr" ${c.write ? 'checked' : ''}><span>Dosya eklemeye, değiştirmeye ve silmeye izin ver<br><small class="dim">Silinenler çöp kutusuna gider</small></span></label><label class="chk"><input type="checkbox" name="an" ${c.anon ? 'checked' : ''}><span>Parolasız erişim (yalnızca okuma)<br><small class="dim">Ağdaki herkes bu klasörü görebilir</small></span></label><button class="btn pri" style="margin-top:10px">Sunucuyu başlat</button></form>`;
    const f = $('form', o), sync = () => { const a = f.an.checked; f.u.disabled = f.p.disabled = f.wr.disabled = a }; bindPick(f); f.an.onchange = sync; sync();
    f.onsubmit = e => { e.preventDefault(); const b = { dir: f.d.value.trim(), user: f.u.value.trim(), pass: f.p.value, port: +f.port.value || 2121, write: f.wr.checked, anon: f.an.checked }; run(async () => { await api('ftp', b); store.set('ftp', b); pane.mv = 'page'; pane.render() }) };
  },
  'tool:sync'(w) {
    w.innerHTML = `<h1>Klasör eşitleme</h1><p class="lead">Hedefi kaynağa benzetir. Önce ne değişeceğini gösterir, siz onaylamadan hiçbir şey yazmaz.</p><form class="card">${pathField('a', 'Kaynak', store.get('sa', ''))}${pathField('b', 'Hedef', store.get('sb', ''))}<label class="chk"><input type="checkbox" name="rm">Kaynakta olmayan dosyaları hedefte çöpe taşı</label><div style="margin-top:10px"><button class="btn pri">Karşılaştır</button></div></form><div data-o></div>`; const f = $('form', w), o = $('[data-o]', w); bindPick(f);
    f.onsubmit = e => { e.preventDefault(); const b = { a: f.a.value.trim(), b: f.b.value.trim(), remove: f.rm.checked }; store.set('sa', b.a); store.set('sb', b.b); o.innerHTML = '<p class="dim">Karşılaştırılıyor…</p>'; run(async () => { try { const r = (await result((await api('sync', { ...b, dry: true })).job)).result, n = r.new.n + r.changed.n + (b.remove ? r.extra.n : 0); const sec = (t, x) => x.n ? `<div class="card"><h2>${t}: ${nf.format(x.n)} <span class="dim">${size(x.bytes)}</span></h2><div style="max-height:180px;overflow:auto">${x.list.map(y => `<div class="flexw"><span class="el sp">${esc(y[0])}</span><span class="dim num">${size(y[1])}</span></div>`).join('')}</div></div>` : ''; o.innerHTML = `${sec('Yeni', r.new)}${sec('Değişen', r.changed)}${sec(b.remove ? 'Çöpe taşınacak' : 'Yalnızca hedefte (dokunulmaz)', r.extra)}<div class="flexw"><span class="sp">${nf.format(r.same)} dosya zaten aynı.</span><button class="btn pri" ${n ? '' : 'disabled'}>${n ? `${nf.format(n)} dosyayı eşitle` : 'Eşitlenecek bir şey yok'}</button></div>`; $('.btn', o).onclick = () => run(async () => { onDone((await api('sync', b)).job, j => j.state === 1 && toast(j.nerr ? `Eşitlendi, ${j.nerr} hata var` : 'Klasörler eşitlendi', { err: !!j.nerr })); o.innerHTML = '' }) } catch (x) { o.innerHTML = ''; throw x } }) };
  },
  async 'tool:trash'(w, pane) {
    w.innerHTML = '<h1>Çöp kutusu</h1><div data-o style="margin-top:14px"><p class="dim">Yükleniyor…</p></div>'; const o = $('[data-o]', w); let l; try { l = await api('trash') } catch (e) { return o.innerHTML = `<p>${esc(e.message)}</p>` } if (!l.length) return o.innerHTML = '<p>Çöp kutusu boş.</p>';
    o.innerHTML = `<div class="flexw" style="margin-bottom:12px"><label class="chk"><input type="checkbox" data-all>Tümünü seç</label><span class="sp"></span><button class="btn" data-r disabled>Geri yükle</button><button class="btn red" data-d disabled>Kalıcı olarak sil…</button></div><div class="card">${l.slice(0, 1000).map((t, i) => `<label class="line"><input type="checkbox" data-i="${i}">${icon(t.name, false)}<span class="sp el">${esc(t.name)}<br><small class="dim">${esc(dirOf(t.from))}</small></span><small class="dim">${date(t.at)}</small></label>`).join('')}</div>`;
    const c = () => $$('[data-i]:checked', o).map(x => l[x.dataset.i].id), u = () => $$('[data-r],[data-d]', o).forEach(b => b.disabled = !c().length); o.onchange = e => { if (e.target.matches('[data-all]')) $$('[data-i]', o).forEach(x => x.checked = e.target.checked); u() };
    $('[data-r]', o).onclick = () => run(async () => { await api('trash/restore', { ids: c() }); toast('Geri yüklendi'); pane.render() }); $('[data-d]', o).onclick = async () => { const ids = c(); if (await dialog({ title: `${ids.length} öğe kalıcı olarak silinsin mi?`, text: 'Bu işlem geri alınamaz.', ok: 'Kalıcı olarak sil', red: true })) run(async () => { await api('trash/purge', { ids }); pane.render() }) };
  },
  'tool:settings'(w, pane) {
    const seg = (k, o) => `<span class="seg" data-k="${k}">${o.map(([v, t]) => `<button data-v="${v}" class="${pref[k] === v ? 'on' : ''}">${t}</button>`).join('')}</span>`, tg = (k, t) => `<label class="line"><span class="sp">${t}</span><input type="checkbox" data-t="${k}" ${pref[k] ? 'checked' : ''} style="width:18px;height:18px;accent-color:var(--acc)"></label>`;
    w.innerHTML = `<h1 style="margin-bottom:16px">Ayarlar</h1><div class="card"><h2>Görünüm</h2><div class="line"><span class="sp">Tema</span>${seg('theme', [['auto', 'Otomatik'], ['light', 'Açık'], ['dark', 'Koyu']])}</div><div class="line"><span class="sp">Animasyonlar</span>${seg('motion', [['auto', 'Sisteme uy'], ['on', 'Açık'], ['off', 'Kapalı']])}</div><div class="line"><span class="sp">Vurgu rengi</span><select class="in" data-acc style="width:auto">${['mavi', 'mor', 'pembe', 'turuncu', 'yesil', 'grafit'].map(a => `<option value="${a}" ${pref.acc === a ? 'selected' : ''}>${a === 'yesil' ? 'Yeşil' : a[0].toUpperCase() + a.slice(1)}</option>`).join('')}</select></div>${tg('hidden', 'Gizli dosyaları göster')}${tg('verify', 'Kopyaladıktan sonra içeriği doğrula (daha yavaş)')}</div>` + (me.mode === 'desktop' && me.os === 'windows' ? `<div class="card"><h2>Varsayılan dosya gezgini</h2><label class="chk"><input type="checkbox" data-def ${me.isDefault ? 'checked' : ''}><span>Klasörleri, sürücüleri ve Win+E’yi Compass ile aç<br><small class="dim">Kapatınca Windows’un önceki ayarı geri gelir</small></span></label></div>` : '') + (me.guest ? '' : `<form class="card" data-f="ix"><h2>İndeks</h2><p class="dim" style="margin-bottom:10px" data-ix></p><label class="f"><span>İndekslenen klasörler (satır başına bir)</span><textarea class="in" name="roots" rows="3" spellcheck="false">${esc(me.indexRoots.join('\n'))}</textarea></label><label class="f"><span>Hariç tutulan ad ya da yollar (satır başına bir)</span><textarea class="in" name="ex" rows="3" spellcheck="false">${esc(me.excludes.join('\n'))}</textarea></label><div class="flexw"><button class="btn pri">Kaydet ve yeniden tara</button></div></form><form class="card" data-f="dev"><h2>Cihaz</h2><label class="f"><span>Ağda görünen ad</span><input class="in" name="dev" value="${esc(me.device)}"></label><button class="btn">Kaydet</button></form>${me.mode === 'server' ? `<form class="card" data-f="pw"><h2>Parola</h2><label class="f"><span>Şu anki parola</span><input class="in" type="password" name="old" autocomplete="current-password"></label><label class="f"><span>Yeni parola (en az 8 karakter)</span><input class="in" type="password" name="nw" autocomplete="new-password"></label><div class="flexw"><button class="btn">Değiştir</button><button type="button" class="btn" data-out>Çıkış yap</button></div></form>` : ''}<p class="dim">Compass ${esc(me.version)}</p>`); ixText(); slide(w);
    $('[data-def]', w)?.addEventListener('change', e => { const c = e.target, on = c.checked; api('default', { on }).then(() => { me.isDefault = on; toast(on ? 'Compass varsayılan dosya gezgini oldu' : 'Önceki ayar geri yüklendi') }, x => { c.checked = !on; toast(x.message) }) });
    w.onclick = e => { const b = e.target.closest('[data-v]'); if (b) { pref[b.parentNode.dataset.k] = b.dataset.v; save(); paint(); pane.render() } if (e.target.matches('[data-out]')) run(async () => { await api('logout', {}); location.reload() }) };
    w.onchange = e => { if (e.target.dataset.t) { pref[e.target.dataset.t] = e.target.checked; save() } if (e.target.matches('[data-acc]')) { pref.acc = e.target.value; save(); paint() } };
    w.onsubmit = e => { e.preventDefault(); const f = e.target, L = v => v.split('\n').map(x => x.trim()).filter(Boolean); run(async () => { if (f.dataset.f === 'ix') { await api('config', { indexRoots: L(f.roots.value), excludes: L(f.ex.value) }); toast('Yeniden taranıyor') } if (f.dataset.f === 'dev') { await api('config', { device: f.dev.value }); toast('Kaydedildi') } if (f.dataset.f === 'pw') { await api('config', { old: f.old.value, password: f.nw.value }); f.reset(); toast('Parola değiştirildi') } me = await api('me') }) };
  },
};
const ixText = () => $$('[data-ix]').forEach(e => e.textContent = index.scanning ? 'Taranıyor…' : `${nf.format(index.n || 0)} öğe. Son tarama ${n1.format((index.ms || 0) / 1000)} sn sürdü.`);

// ---- Kabuk ----
let tabs = [], act, right = null;
const panes = () => right ? [tabs.cur, right] : [tabs.cur];
const nav = (p, n, i, x = '') => `<button class="nav ${act?.path === p && act.q == null ? 'on' : ''}" data-go="${esc(p)}" title="${esc(p.startsWith('tool:') ? '' : p)}">${I(i || TOOL[p][1])}<span class="el sp">${esc(n || TOOL[p][0])}</span>${x}</button>`;
const navHtml = () => `${me.places.fav.length + me.user.length ? '<h3>Favoriler</h3>' : ''}${me.places.fav.map(p => nav(p.p, p.n, p.i)).join('')}${me.user.map(p => nav(p, base(p), 'star')).join('')}${me.places.vol.length ? `<h3>Konumlar</h3>${me.places.vol.map(v => nav(v.p, v.n, v.i, v.total ? `<small>${size(v.free)}</small>` : '') + (v.total ? `<div class="meter ${v.free / v.total < .1 ? 'full' : ''}"><i style="width:${100 - 100 * v.free / v.total}%"></i></div>` : '')).join('')}` : ''}${me.guest || phone.matches ? '' : `<h3>Araçlar</h3>${['share', 'ftp', 'backup', 'usage', 'dups', 'sync', 'trash', 'settings'].map(k => nav('tool:' + k)).join('')}`}`;
const navClick = e => { const b = e.target.closest('[data-go]'); if (b) e.ctrlKey || e.metaKey ? newTab(b.dataset.go) : act.go(b.dataset.go) };
const side = () => { const a = $('aside'); if (!a) return; const h = navHtml(); if (a.h === h) return; a.h = h; const y = $('.nav.on', a)?.offsetTop, t = a.scrollTop; a.innerHTML = '<i class="hl"></i>' + h; a.scrollTop = t; const on = $('.nav.on', a), l = $('.hl', a); l.hidden = !on; if (on) { l.style.top = on.offsetTop + 'px'; if (y != null && y !== on.offsetTop) fx(l, [{ transform: `translateY(${y - on.offsetTop}px)` }, { transform: 'none' }], { duration: 300 }) } };
// Secili dilimin altindaki yuzey yeni secime kayar.
const slid = new Map(); function slide(r) { $$('.seg', r).forEach((s, i) => { const o = $('.on', s); if (!o) return; const k = s.dataset.k || 'view', t = el('<i class="th"></i>'), x = slid.get(k); t.style.cssText = `left:${o.offsetLeft}px;width:${o.offsetWidth}px`; s.prepend(t); if (x != null && x !== o.offsetLeft) fx(t, [{ transform: `translateX(${x - o.offsetLeft}px)` }, { transform: 'none' }], { duration: 300 }); slid.set(k, o.offsetLeft) }) }
const openTool = t => act.go(t);
function build() {
  $('#app').innerHTML = `<div class="shell"><aside aria-label="Kenar çubuğu"></aside><main><div class="bar"></div><div class="mhead mob" style="flex-direction:column"></div><div class="tabs" role="tablist"></div><div class="panes"></div><footer class="foot"></footer><nav class="selbar" hidden></nav><nav class="dock" aria-label="Bölümler"></nav></main></div>`;
  const a = $('aside'); a.onclick = navClick; a.oncontextmenu = e => { const b = e.target.closest('[data-go]'); e.preventDefault(); const g = b?.dataset.go; if (g) menu(e.clientX, e.clientY, [{ t: 'Yeni sekmede aç', i: 'plus', f: () => newTab(g) }, !g.startsWith('tool:') && { t: 'Klasör yolunu kopyala', i: 'copy', f: () => copyText(g) }, { t: 'Yenile', i: 'sync', f: refreshAll, k: 'F5' }, me.user.includes(g) && { t: 'Favorilerden çıkar', i: 'star', f: () => fav(g) }]) };
  let h; a.ondragover = e => { h?.classList.remove('drop'); h = e.target.closest('[data-go]'); if (h && !h.dataset.go.startsWith('tool:')) { e.preventDefault(); h.classList.add('drop') } }; a.ondragleave = () => h?.classList.remove('drop'); a.ondrop = e => { h?.classList.remove('drop'); const b = e.target.closest('[data-go]'); if (b && !b.dataset.go.startsWith('tool:')) { e.preventDefault(); dropTo(b.dataset.go, e) } };
  $('main').addEventListener('click', e => { const b = e.target.closest('[data-c]'); if (b && !b.disabled && CMD[b.dataset.c]) CMD[b.dataset.c](b, e) });
  wireTabs($('.tabs')); a.addEventListener('auxclick', e => { const b = e.target.closest('[data-go]'); if (b && e.button === 1) newTab(b.dataset.go) });
  $('main').addEventListener('input', e => { if (e.target.matches('[data-gs]')) { pref.gs = +e.target.value; save(); document.documentElement.style.setProperty('--gs', pref.gs + 'px'); panes().forEach(p => p.vl?.layout()) } });
  $('main').addEventListener('input', e => { if (!e.target.closest('.find')) return; clearTimeout(build.t); const v = e.target.value; build.t = setTimeout(() => act.search(v), 45) });
  $('main').addEventListener('keydown', e => { if (!e.target.closest('.find')) return; e.stopPropagation(); if (e.key === 'Escape') { e.target.value = ''; act.search(''); act.vl?.box.focus() } if (e.key === 'ArrowDown' || e.key === 'Enter') { e.preventDefault(); act.vl?.box.focus(); if (act.q != null && act.ix.length) e.key === 'Enter' ? act.open(Math.max(0, act.foc)) : act.select(0) } });
}
const CMD = {
  back: () => act.step(-1), fwd: () => act.step(1), up: () => up(), side: () => { pref.side = !pref.side; save(); shell() }, list: () => act.setView('list'), grid: () => act.setView('grid'), cols: () => act.setView('cols'), split: () => { if (right) { right.el.remove(); right = null; setAct(tabs.cur) } else { right = new Pane(); right.go(act.tool ? me.home : act.path) } layout() },
  insp: () => { pref.insp = !pref.insp; save(); layout(); fx($('.panes>.insp'), [{ opacity: 0, transform: 'translateX(40px)' }, { opacity: 1, transform: 'none' }]) }, add: b => { const r = b.getBoundingClientRect(); menu(r.left, r.bottom + 4, bgMenu(act)) }, more: b => { const r = b.getBoundingClientRect(); menu(r.left, r.bottom + 4, act.sel.size ? itemMenu(act) : bgMenu(act)) }, jobs: () => { const c = $('.pop:not(.bye)'); if (c) return leave(c, [{ opacity: 1 }, { opacity: 0, transform: 'scale(.94)' }]); const p = el('<div class="pop" data-jobs="1"></div>'); $('#layer').append(p); drawJobs(); fx(p, [{ opacity: 0, transform: 'scale(.88)' }, { opacity: 1, transform: 'none' }], { duration: 340, easing: SPRING }); setTimeout(() => addEventListener('pointerdown', function f(e) { if (!p.contains(e.target)) { if (!e.target.closest('[data-c=jobs]')) leave(p, [{ opacity: 1 }, { opacity: 0, transform: 'scale(.94)' }]); removeEventListener('pointerdown', f) } })) },
  tabx: (b, e) => { closeTab(+b.dataset.n) }, tab: b => goTab(tabs[+b.dataset.n]), crumb: b => act.go(b.dataset.p), done: () => { act.mode = false; act.sel.clear(); act.vl?.update(); shell() }, all: () => { act.sel = new Set(act.ix); act.vl.update(); shell(); status() },
  dhome: () => act.go('tool:home'), dfiles: () => act.go(act.last || me.home), dtools: () => act.go('tool:tools'), djobs: () => act.go('tool:jobs'), scopy: () => setClip(act.picked(), false), scut: () => setClip(act.picked(), true), sdel: () => { const p = act.picked(); CMD.done(); del(p) }, sdl: () => download(act), smore: () => menu(0, 0, itemMenu(act)), paste: () => paste(act),
};
const up = () => { if (act.tool || act.q != null) return; const p = act.data.parent; if (p) act.go(p, { select: base(act.path) }) };
// ---- Sekmeler ----
const shut = []; // son kapatilanlar
const keepTabs = () => { if (me.guest) return; store.set('tabs', { p: tabs.map(t => t.path || t.pend).filter(Boolean), c: tabs.indexOf(tabs.cur) }) };
function newTab(p) { const t = new Pane(), i = tabs.indexOf(tabs.cur); tabs.splice(i + 1, 0, t); goTab(t, p || me.home) }
function goTab(t, p) {
  if (!t || t === tabs.cur && !p) return; const a = tabs.indexOf(tabs.cur), b = tabs.indexOf(t); tabs.cur = t; setAct(t); layout(); p ||= t.pend; t.pend = null; if (p) t.go(p); else { listen(); t.refresh() }
  fx(t.el, [{ opacity: 0, transform: `translateX(${b < a ? -34 : 34}px)` }, { opacity: 1, transform: 'none' }], { duration: 240 }); keepTabs(); t.vl?.box.focus({ preventScroll: true });
}
function closeTab(n) {
  const t = tabs[n]; if (!t) return; if (tabs.length < 2) return window.ipc ? ipc('win:close') : undefined; tabs.splice(n, 1); const p = t.path || t.pend; if (p) shut.push([p, n]); if (shut.length > 20) shut.shift(); t.el.remove(); t.vl?.ro.disconnect();
  if (tabs.cur === t) { tabs.cur = null; goTab(tabs[Math.min(n, tabs.length - 1)]) } else drawTabs(); listen(); keepTabs();
}
function reopen() { const x = shut.pop(); if (!x) return; const t = new Pane(); tabs.splice(Math.min(x[1], tabs.length), 0, t); goTab(t, x[0]) }
const cycle = d => goTab(tabs[(tabs.indexOf(tabs.cur) + d + tabs.length) % tabs.length]);
function drawTabs() {
  const b = $('.tabs'); if (!b) return; b.classList.toggle('many', tabs.length > 1); const was = new Map([...b.children].map(e => [e, e.offsetLeft])), keep = new Set();
  tabs.forEach((t, i) => {
    const e = t.tab ||= el(`<div class="tab" role="tab"><button class="x" data-c="tabx" aria-label="Sekmeyi kapat" title="Sekmeyi kapat">${I('x')}</button><button class="el" data-c="tab"></button></div>`), [x, n] = e.children, ti = t.title; keep.add(e);
    e.classList.toggle('on', t === tabs.cur); e.setAttribute('aria-selected', t === tabs.cur); x.dataset.n = n.dataset.n = i; if (e.t !== ti) { e.t = ti; n.innerHTML = I(TOOL[t.path || t.pend]?.[1] || (t.q != null ? 'search' : 'folder')) + `<span class="el">${esc(ti)}</span>`; n.title = t.path || t.pend || '' }
    if (b.children[i] !== e) b.insertBefore(e, b.children[i] || null);
  });
  let add = $('[data-c=newtab]', b); if (!add) { add = el(`<button class="tb" data-c="newtab" aria-label="Yeni sekme" title="Yeni sekme (${K(window.ipc ? 'Ctrl+T' : 'Alt+T')})">${I('plus')}</button>`); } if (b.lastElementChild !== add) b.append(add);
  for (const e of [...b.children]) { if (e !== add && !keep.has(e)) { e.remove(); continue } if (e.classList.contains('drag')) continue; const x = was.get(e); if (x == null) was.size && fx(e, [{ opacity: 0, transform: 'scale(.8)' }, { opacity: 1, transform: 'none' }], { duration: 340, easing: SPRING }); else if (x !== e.offsetLeft) fx(e, [{ transform: `translateX(${x - e.offsetLeft}px)` }, { transform: 'none' }], { duration: 280 }) }
}
function wireTabs(b) {
  const at = e => { const t = e.target.closest?.('.tab'); return t ? tabs.findIndex(x => x.tab === t) : -1 };
  b.addEventListener('auxclick', e => { const n = at(e); if (e.button === 1 && n >= 0 && tabs.length > 1) closeTab(n) }); b.addEventListener('mousedown', e => e.button === 1 && e.preventDefault());
  b.addEventListener('contextmenu', e => { e.preventDefault(); const n = at(e), t = tabs[n]; if (!t) return; menu(e.clientX, e.clientY, [{ t: 'Yeni sekme', i: 'plus', f: () => newTab(), k: 'Ctrl+T' }, { t: 'Sekmeyi çoğalt', i: 'copy', f: () => newTab(t.path || t.pend) }, !(t.path || t.pend).startsWith('tool:') && { t: 'Klasör yolunu kopyala', i: 'copy', f: () => copyText(t.path || t.pend) }, { t: 'Yenile', i: 'sync', f: refreshAll, k: 'F5' }, shut.length && { t: 'Kapatılanı geri aç', i: 'undo', f: reopen, k: 'Ctrl+Shift+T' }, tabs.length > 1 && '-', tabs.length > 1 && { t: 'Sekmeyi kapat', i: 'x', f: () => closeTab(tabs.indexOf(t)), k: 'Ctrl+W' }, tabs.length > 1 && { t: 'Diğerlerini kapat', i: 'x', f: () => { goTab(t); for (const o of tabs.filter(x => x !== t)) closeTab(tabs.indexOf(o)) } }]) });
  b.addEventListener('pointerdown', e => { // surukleyerek siralama
    let n = at(e); if (n < 0 || e.button || e.target.closest('.x') || tabs.length < 2) return; const t = tabs[n], d = t.tab, x0 = e.clientX, off = x0 - d.getBoundingClientRect().left; let on = false;
    const mv = m => {
      if (!on && Math.abs(m.clientX - x0) < 6) return; if (!on) { on = true; d.classList.add('drag'); goTab(t) } const r = b.getBoundingClientRect(), w = d.offsetWidth, x = Math.max(0, Math.min(m.clientX - r.left - off, w * (tabs.length - 1) + 4 * tabs.length)), k = Math.max(0, Math.min(tabs.length - 1, Math.round(x / (w + 4))));
      if (k !== n) { tabs.splice(k, 0, tabs.splice(n, 1)[0]); n = k; drawTabs() } d.style.transform = `translateX(${x - d.offsetLeft}px)`;
    }, up = () => { removeEventListener('pointermove', mv); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); if (!on) return; const f = d.style.transform; d.style.transform = ''; d.classList.remove('drag'); fx(d, [{ transform: f }, { transform: 'none' }]); keepTabs(); wireTabs.moved = Date.now() };
    addEventListener('pointermove', mv); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  });
  let hot, tm; const cool = () => { hot?.tab.classList.remove('drop'); hot = null; clearTimeout(tm) }; // dosyayi sekmede bekletince o sekme acilir
  b.addEventListener('dragover', e => { const t = tabs[at(e)]; if (t !== hot) { cool(); if (t) { hot = t; t.tab.classList.add('drop'); tm = setTimeout(() => goTab(t), 550) } } if (t && !(t.path || t.pend).startsWith('tool:')) e.preventDefault() }); b.addEventListener('dragleave', e => { if (!b.contains(e.relatedTarget)) cool() });
  b.addEventListener('drop', e => { const p = hot && (hot.path || hot.pend); cool(); if (p && !p.startsWith('tool:')) { e.preventDefault(); dropTo(p, e) } });
}
function setAct(p) { if (act === p) return; act = p; $$('.pane').forEach(e => e.classList.toggle('act', e === p.el)); if (act.path) shell() }
function layout() { const b = $('.panes'); b.replaceChildren(...panes().map(p => p.el)); b.classList.toggle('split', !!right); if (pref.insp && !me.guest) b.append(el('<div class="insp desk"></div>')); panes().forEach(p => { p.el.classList.toggle('act', p === act); p.vl?.layout() }); if (act.path) shell(); inspect() }
function shell() {
  if (!act.tool && act.path) act.last = act.path; const t = act.tool, s = act.q != null, b = $('.bar'), k = (c, i, l, x = '') => `<button class="tb ${x}" data-c="${c}" aria-label="${l}" title="${l}">${I(i)}</button>`;
  $('.shell').classList.toggle('noside', !pref.side); document.title = act.title + ' — Compass'; ipc('title:' + document.title);
  if (phone.matches) {
    const root = t && ['tool:home', 'tool:tools', 'tool:jobs'].includes(act.path); b.innerHTML = act.mode ? `<button class="tb" data-c="all">Tümü</button><h1>${act.sel.size} seçili</h1><button class="tb" data-c="done">Bitti</button>` : `${act.hi > 0 && !root ? k('back', 'back', 'Geri') : '<span style="width:44px"></span>'}<h1 class="el">${root || !act.hi ? '' : esc(act.title)}</h1>${t || s ? '<span style="width:44px"></span>' : (clip ? k('paste', 'paste', 'Yapıştır') : '') + k('add', 'more', 'Diğer')}`;
    const h = $('.mhead'), f = $('.find input', h); if (!(s && f)) { h.style.display = act.mode ? 'none' : ''; h.innerHTML = `<div class="big el" style="${!root && act.hi > 0 ? 'display:none' : ''}">${esc(act.title)}</div>${me.guest || t && act.path !== 'tool:home' ? '' : `<label class="find">${I('search')}<input type="search" placeholder="Ara" aria-label="Ara" enterkeyhint="search"></label>`}` }
    const bar = $('.selbar'); bar.hidden = !act.mode; bar.style.display = act.mode ? '' : 'none'; $('.dock').style.display = act.mode ? 'none' : ''; const sb = (c, i, l, x = '') => `<button data-c="${c}" class="${x}">${I(i)}${l}</button>`; if (act.mode) bar.innerHTML = (droid ? '' : sb('sdl', 'download', 'İndir')) + (me.guest ? '' : sb('scopy', 'copy', 'Kopyala') + sb('scut', 'cut', 'Taşı') + sb('sdel', 'trash', 'Sil', 'red') + sb('smore', 'more', 'Diğer'));
    const on = act.path === 'tool:home' ? 'dhome' : act.path === 'tool:jobs' ? 'djobs' : t ? 'dtools' : 'dfiles', run_ = jobs.concat(uploads).filter(j => !j.state).length; $('.dock').innerHTML = [['dhome', 'drive', 'Konumlar'], ['dfiles', 'folder', 'Dosyalar'], ...me.guest ? [] : [['dtools', 'tools', 'Araçlar']], ['djobs', 'clock', 'İşlemler']].map(([c, i, l]) => `<button data-c="${c}" class="${on === c ? 'on' : ''}">${I(i)}${l}${c === 'djobs' && run_ ? `<em>${run_}</em>` : ''}</button>`).join('');
  } else {
    if (!b.dataset.ok || !$('.find', b)) { b.dataset.ok = 1; b.innerHTML = `<span class="flexw" data-l></span><h1 class="el"></h1><span class="sp"></span><span class="flexw" data-r></span>${me.guest ? '' : `<label class="find">${I('search')}<input type="search" placeholder="Ara (${K('Ctrl+F')})" aria-label="Ara" spellcheck="false"></label>`}` }
    $('[data-l]', b).innerHTML = k('side', 'side', 'Kenar çubuğu') + k('back', 'back', 'Geri') + k('fwd', 'fwd', 'İleri'); $('[data-c=back]', b).disabled = act.hi < 1; $('[data-c=fwd]', b).disabled = act.hi >= act.hist.length - 1; $('h1', b).textContent = act.title;
    $('[data-r]', b).innerHTML = (t || s ? '' : `<span class="seg">${[['grid', 'Simgeler'], ['list', 'Liste'], ['cols', 'Sütunlar']].map(([v, l]) => `<button data-c="${v}" class="${act.view === v ? 'on' : ''}" aria-label="${l}" title="${l}">${I(v)}</button>`).join('')}</span>` + k('add', 'plus', 'Ekle')) + k('split', 'split', 'İkili panel', right ? 'on' : '') + (me.guest ? '' : k('insp', 'info', 'Bilgi paneli', pref.insp ? 'on' : '')) + `<button class="tb" data-c="jobs" aria-label="İşlemler" title="İşlemler" data-ring></button>`; ring(); side();
    slide(b);
  }
  drawTabs(); keepTabs(); $$('.phead').forEach((h, i) => h.textContent = panes()[i]?.title || ''); status();
}
CMD.newtab = () => newTab(act.tool ? me.home : act.path);
function status() {
  if (document.activeElement?.matches('[data-gs]') && status.p === act.path) return; status.p = act.path;
  const f = $('.foot'); if (!f || phone.matches) { if (act?.mode) { const h = $('.bar h1'); if (h) h.textContent = act.sel.size + ' seçili' } return }
  if (act.tool) { f.innerHTML = '<span></span>'; return inspect() } const d = act.data, s = [...act.sel], z = s.reduce((a, i) => a + Math.max(0, d.s[i]), 0);
  let cr = ''; if (act.q == null && act.path) {
    const ps = [act.path], root = rootOf(act.path);
    while (ps[0] !== root) { const u = dirOf(ps[0]); if (!u || u.length >= ps[0].replace(/[\\/]+$/, '').length) break; ps.unshift(u) }
    cr = ps.map((x, i) => `${i ? I('chev') : ''}<button class="el" data-c="crumb" data-p="${esc(x)}">${esc(base(x) || x)}</button>`).join('');
  }
  const r = act.res, info = act.q != null && r ? `${nf.format(r.total)} sonuç${r.total > r.hits.length ? ` (ilk ${r.hits.length})` : ''} · ${n1.format(r.us / 1000)} ms · ${nf.format(r.indexed)} öğe içinde` : `${nf.format(act.ix.length)} öğe`;
  f.innerHTML = `<div class="crumbs">${cr}</div><span class="num">${s.length ? `${nf.format(s.length)} seçili · ${size(z)} · ` : ''}${info}${index.scanning ? ' · indeksleniyor…' : ''}</span>${act.view === 'grid' && act.q == null ? `<input type="range" data-gs min="56" max="200" step="4" value="${pref.gs}" aria-label="Simge boyutu" title="Simge boyutu">` : ''}`; inspect();
}
function inspect() {
  const n = $('.panes>.insp'); if (!n || !n.offsetParent) return; clearTimeout(inspect.t); inspect.t = setTimeout(async () => {
    const p = act.tool ? [] : act.picked(), i = p.length === 1 ? [...act.sel][0] : -1, key = p.length === 1 ? `${p[0]}|${act.data.m[i]}|${act.data.s[i]}` : 'n' + p.length; if (n.dataset.key === key) return; n.dataset.key = key;
    const show = h => { n.innerHTML = h; fx(n.firstElementChild, [{ opacity: 0, transform: 'scale(.95)' }, { opacity: 1, transform: 'none' }], { duration: 260 }) };
    if (p.length !== 1) return show(`<div class="empty">${I('eye')}<p>${p.length ? p.length + ' öğe seçili' : 'Önizleme için bir öğe seçin'}</p></div>`);
    try { const d = await api('info?path=' + q(p[0])); if (n.dataset.key !== key) return; n.dataset.p = p[0]; n.dataset.m = d.mtime; show(infoHtml(base(p[0]), d)); wirePreview(n) } catch { }
  }, 60);
}
const pct = j => j.total ? Math.min(100, 100 * j.done / j.total) : j.items ? Math.min(100, 100 * j.itemsDone / j.items) : j.state ? 100 : 0;
function ring() { const r = $('[data-ring]'); if (!r) return; const a = jobs.concat(uploads).filter(j => !j.state); const c = a.length ? a.reduce((s, j) => s + pct(j), 0) / a.length : 0; r.innerHTML = a.length ? `<svg class="ring" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" stroke="var(--fill2)"/><circle cx="12" cy="12" r="9" stroke="var(--acc)" stroke-dasharray="${c * .5655} 57"/></svg>${a.length > 1 ? a.length : ''}` : I('clock') }
function drawJobs() {
  ring(); const l = uploads.map((j, i) => ({ ...j, u: i })).concat(jobs).reverse().sort((a, b) => !!a.state - !!b.state);
  $$('[data-jobs]').forEach(b => {
    b.innerHTML = (l.length ? '' : '<p class="dim" style="padding:14px 0;text-align:center">Henüz işlem yok</p>') + l.map(j => {
      const p = pct(j), sec = j.secs ?? (Date.now() - j.t) / 1000, sp = j.done && sec > .5 ? j.done / sec : 0, left = sp && j.total > j.done ? (j.total - j.done) / sp : 0; const a = (k, i, t) => `<button class="tb" data-j="${j.id ?? ''}" data-u="${j.u ?? ''}" data-act="${k}" aria-label="${t}">${I(i)}</button>`;
      return `<div class="job"><div class="flexw"><strong class="sp el">${esc(j.title)}</strong>${j.state ? `<span class="tag">${j.state === 1 ? j.nerr ? `${j.nerr} hata` : 'Tamam' : j.state === 2 ? 'İptal' : 'Başarısız'}</span>` : (j.up ? '' : a(j.paused ? 'resume' : 'pause', j.paused ? 'play' : 'pause', j.paused ? 'Sürdür' : 'Duraklat')) + a('cancel', 'x', 'İptal')}</div>${j.state ? '' : `<div class="prog"><i style="width:${p}%"></i></div><div class="dim el" style="font-size:12px">${esc(j.cur ? base(j.cur) : 'Hazırlanıyor')}</div>`}<div class="dim num" style="font-size:12px">${j.total ? `${size(j.done)} / ${size(j.total)}` : j.items ? `${nf.format(j.itemsDone)} / ${nf.format(j.items)}` : ''}${!j.state && sp ? ` · ${size(sp)}/sn` : ''}${left > 1 && !j.state ? ` · ${left > 90 ? Math.round(left / 60) + ' dk' : Math.ceil(left) + ' sn'} kaldı` : ''}</div>${j.errors.slice(0, 5).map(e => `<div class="err">${esc(e)}</div>`).join('')}</div>`
    }).join('') + (l.some(j => j.state) ? '<div style="text-align:right;padding:6px 0"><button class="btn" data-act="clear">Bitenleri temizle</button></div>' : '');
    b.onclick = e => { const t = e.target.closest('[data-act]'); if (!t) return; const { act: k, j, u } = t.dataset; if (k === 'clear') { uploads = uploads.filter(x => !x.state); drawJobs(); if (!me.guest) run(() => api('job', { id: 0, act: 'clear' })) } else if (u !== '') uploads[u].cancel = true; else run(() => api('job', { id: +j, act: k })) };
  });
}
const refreshAll = () => { cache.clear(); panes().forEach(p => p.path && p.refresh()) };

// ---- Canli olaylar ----
let es, wkey; const seen = new Set();
function listen() {
  if (me.guest) return; const w = [...new Set(panes().filter(p => p.path && !p.tool).map(p => p.path))], key = JSON.stringify(w); if (es && key === wkey && es.readyState !== 2) return; wkey = key; es?.close(); if (document.hidden) return es = null;
  es = new EventSource('/api/events?watch=' + q(key)); es.addEventListener('change', e => { for (const p of JSON.parse(e.data)) { cache.delete(p); panes().forEach(x => x.path === p && x.q == null && x.refresh()) } });
  es.addEventListener('state', e => {
    const s = JSON.parse(e.data), was = index.scanning; jobs = s.jobs; index = { ...index, ...s.index, n: s.index.n ?? index.n }; undoN = s.undo; let any = false;
    for (const j of jobs) if (j.state && !seen.has(j.id)) { seen.add(j.id); if (listen.ready || done.has(j.id)) { any = true; const f = done.get(j.id); done.delete(j.id); f?.(j); if (j.state === 3) toast(`${j.title}: ${j.errors.at(-1)?.replace(/^Hata: /, '') || 'başarısız'}`, { err: true }); else if (j.nerr && !f) toast(`${j.title}: ${j.nerr} öğede hata. Ayrıntılar işlemler listesinde.`, { err: true }) } }
    listen.ready = true; if (any) { cache.clear(); panes().forEach(p => p.path && (!p.tool || p.path === 'tool:trash') && p.refresh()) } if (was && !index.scanning) { cache.clear(); panes().forEach(p => !p.tool && p.path && p.refresh()) } drawJobs(); ixText(); if (was !== index.scanning) status();
  });
}
document.addEventListener('visibilitychange', () => { if (!me) return; if (document.hidden) { es?.close(); es = null } else { today = new Date().setHours(0, 0, 0, 0) / 1000; listen(); if (!me.guest || act?.path) panes().forEach(p => p.path && !p.tool && p.refresh()) } });

// ---- Klavye ----
let typed = '', typedAt = 0;
addEventListener('keydown', e => {
  if (!act || !act.path || $('.veil:not(.bye),.ql:not(.bye),.menu:not(.bye)') || e.target.closest?.('input,textarea,select')) return; const c = e.ctrlKey || e.metaKey, p = act, L = p.vl, k = e.key, stop = () => e.preventDefault();
  if (c && (k === 'f' || k === 'k')) { stop(); $('.find input')?.focus(); $('.find input')?.select(); return } if (c && k === 'Tab') { stop(); return cycle(e.shiftKey ? -1 : 1) } if ((c || e.altKey) && k.toLowerCase() === 't') { stop(); return e.shiftKey ? reopen() : CMD.newtab() } if ((c || e.altKey) && k === 'w') { stop(); return closeTab(tabs.indexOf(tabs.cur)) } if (e.altKey && !c && k >= '1' && k <= '9') { stop(); return goTab(tabs[k - 1]) } if (e.altKey && k === 'ArrowLeft') { stop(); return p.step(-1) } if (e.altKey && k === 'ArrowRight') { stop(); return p.step(1) } if (c && k === 'l') { stop(); return ask('Klasöre git', p.tool ? me.home : p.path, { ok: 'Git' }).then(v => v && p.go(v.length > 3 ? v.replace(/[\\/]+$/, '') : v)) } if (c && k === 'z') { stop(); return me.guest ? 0 : undo() } if (k === 'F6' && right) { stop(); return setAct(act === right ? tabs.cur : right) }
  if (p.tool || !L) return; const n = p.ix.length, mv = d => { stop(); if (!n) return; const far = Math.abs(d) === 1e9, v = Math.max(0, Math.min(n - 1, p.foc < 0 && !far ? d > 0 ? 0 : n - 1 : p.foc + d)); e.shiftKey && p.anchor == null && (p.anchor = p.foc); p.select(v, { shift: e.shiftKey }); L.show(v) };
  if (k === 'ArrowDown') { if (c) { stop(); return p.open(p.foc) } return mv(L.cols) } if (k === 'ArrowUp') { if (c || e.altKey) { stop(); return up() } return mv(-L.cols) } if (k === 'ArrowRight' && L.cols > 1) return mv(1); if (k === 'ArrowLeft' && L.cols > 1) return mv(-1); if (k === 'ArrowLeft' && p.view === 'cols') { stop(); return up() } if (k === 'ArrowRight' && p.view === 'cols' && p.foc >= 0 && p.isDir(p.ix[p.foc])) { stop(); return p.open(p.foc) } if (k === 'Home') return mv(-1e9); if (k === 'End') return mv(1e9); if (k === 'PageDown' || k === 'PageUp') return mv((k === 'PageUp' ? -1 : 1) * L.cols * Math.floor(L.box.clientHeight / L.rh));
  if (e.target.closest?.('button') && (k === 'Enter' || k === ' ')) return; if (k === 'Enter') { stop(); return p.open(p.foc) } if (k === 'Backspace') { stop(); return up() } if (k === ' ' && typed === '' || k === ' ' && Date.now() - typedAt > 800) { stop(); const i = p.ix[p.foc]; if (i != null) p.isDir(i) ? !me.guest && infoDlg(p.full(i)) : quick(p, i); return } if (k === 'Escape') { p.sel.clear(); L.update(); return p.q != null ? ($('.find input').value = '', p.search('')) : status() } if (k === 'F5') { stop(); return refreshAll() }
  if (c && k === 'a') { stop(); return CMD.all() } if (c && k === 'h') { stop(); return toggleHidden() } if (c && '123'.includes(k)) { stop(); return p.setView(['grid', 'list', 'cols'][k - 1]) }
  if (!me.guest) { if (k === 'F2') { stop(); return rename(p) } if (k === 'Delete') { stop(); return del(p.picked(), e.shiftKey) } if (c && e.shiftKey && k === 'c') { stop(); return p.tool || copyPaths(p) } if (c && k === 'c' && !String(getSelection())) { stop(); return setClip(p.picked(), false) } if (c && k === 'x') { stop(); return setClip(p.picked(), true) } if (c && k === 'v') { stop(); return paste(p) } } if (c && e.shiftKey && k.toLowerCase() === 'n') { stop(); return create(p) }
  if (!c && !e.altKey && k.length === 1) { const now = Date.now(); typed = now - typedAt > 800 ? k : typed + k; typedAt = now; const t = typed.toLocaleLowerCase('tr'), v = p.ix.findIndex(i => p.data.n[i].toLocaleLowerCase('tr').startsWith(t)); if (v >= 0) { p.select(v); L.show(v) } }
});
document.addEventListener('focusin', e => { if (e.target.matches('[data-sel]')) e.target.select() });
addEventListener('mouseup', e => { if (e.button === 3) act?.step(-1); if (e.button === 4) act?.step(1) });

// ---- Pencere: mac tarzi dugmeler ve tasima ----
const ipc = m => window.ipc?.postMessage(m);
if (window.ipc) {
  const R = document.documentElement; R.classList.add('app', mac ? 'macw' : 'win');
  if (!mac) {
    const L = el('<div class="lights"><button data-w="min" aria-label="Simge durumuna küçült"><svg viewBox="0 0 12 12"><path d="M2.800 6h6.400"/></svg></button><button data-w="max" aria-label="Ekranı kapla"><svg viewBox="0 0 12 12"><path d="M3.300 6.800v1.900h1.900M8.700 5.200V3.300H6.800"/></svg></button><button data-w="close" aria-label="Kapat"><svg viewBox="0 0 12 12"><path d="m3.500 3.500 5 5m0-5-5 5"/></svg></button></div>');
    L.onclick = e => { const b = e.target.closest('[data-w]'); if (b) ipc('win:' + b.dataset.w) }; document.body.append(L);
    for (const d of ['n', 's', 'e', 'w', 'ne', 'nw', 'se', 'sw']) { const h = el(`<div class="edge ${d}"></div>`); h.onpointerdown = e => { if (!e.button) { e.preventDefault(); ipc('size:' + d) } }; document.body.append(h) }
  }
  let last = 0; addEventListener('mousedown', e => { if (e.button || !e.target.closest?.('.bar,.tabs,aside,[data-drag],.login') || e.target.closest('button,input,label,.tab,.nav,.card,form') || e.target.matches('aside') && e.offsetY > 0) return; const n = Date.now(); if (n - last < 400) { last = 0; return ipc('win:max') } last = n; ipc('win:drag') });
}

// ---- Acilis ----
async function login() {
  if ($('.login')) return; es?.close(); $('#layer').innerHTML = ''; const h = await fetch('/api/hello').then(r => r.json()).catch(() => ({}));
  $('#app').innerHTML = `<div class="login"><form><img src="/icon.svg" alt=""><h1>Compass</h1><p class="dim">${h.share ? 'Karşı cihazda görünen PIN’i girin' : 'Devam etmek için parolanızı girin'}</p><input class="in" name="p" type="${h.share ? 'text' : 'password'}" ${h.share ? 'inputmode="numeric" autocomplete="off"' : 'autocomplete="current-password"'} aria-label="${h.share ? 'PIN' : 'Parola'}" required autofocus><button class="btn pri">Giriş</button><p data-e role="alert" style="color:var(--red);margin-top:10px;min-height:1.4em"></p></form></div>`; const f = $('.login form'); f.p.focus();
  f.onsubmit = async e => { e.preventDefault(); const b = $('.btn', f); b.disabled = true; try { await api('login', { password: h.share ? f.p.value.replace(/\s/g, '') : f.p.value }); start() } catch (x) { $('[data-e]', f).textContent = x.message; b.disabled = false; f.p.select() } };
}
async function start() {
  try { me = await api('me') } catch (e) { if (e.status !== 401) { $('#app').innerHTML = `<div class="login"><div style="text-align:center"><h1>Bağlanılamadı</h1><p class="dim">${esc(e.message)}</p><button class="btn pri" style="margin-top:16px">Yeniden dene</button></div></div>`; $('.btn').onclick = () => location.reload() } ipc('ready'); return }
  sep = me.sep; tabs = []; right = null; act = null; build(); const sv = !me.guest && store.get('tabs', null), ps = sv?.p?.length ? sv.p.slice(0, 30) : [me.home], op = window.COMPASS_OPEN; if (op) { window.COMPASS_OPEN = null; if (!ps.includes(op)) ps.push(op) } for (const p of ps) { const t = new Pane(); t.pend = p; tabs.push(t) } const t = op && tabs[ps.indexOf(op)] || tabs[sv?.c] || tabs[0], first = t.pend; t.pend = null; tabs.cur = t; act = t; t.el.classList.add('act'); layout(); await t.go(first); t.vl?.box.focus({ preventScroll: true });
  requestAnimationFrame(() => requestAnimationFrame(() => performance.mark('hazir'))); ipc('ready');
}
let wasPhone = phone.matches; phone.addEventListener('change', () => { if (!me || !act) return; wasPhone = phone.matches; const b = $('.bar'); b.innerHTML = ''; delete b.dataset.ok; $('.mhead').innerHTML = ''; if (!wasPhone && act.path === 'tool:home') act.go(me.home); panes().forEach(p => p.path && p.render()); shell() });
start();
// Android geri tusu: true donerse uygulama kapanmaz.
window.compassOpen = p => { if (!me || !tabs.length) return void (window.COMPASS_OPEN = p); const t = tabs.find(t => (t.pend || t.path) === p); t ? goTab(t) : newTab(p) };
window.compassBack = () => { if (menu.open) { closeMenu(); return true } const v = $$('#layer>:not(.bye)').at(-1); if (v?.matches('.ql')) { $('[data-x]', v).click(); return true } if (v?.end) { v.end(null); return true } if (act?.mode) { CMD.done(); return true } if (act?.hi > 0) { act.step(-1); return true } return false };
