//! Bellek ici dosya indeksi: sutun duzeni, paralel tarama, kalici anlik goruntu.
//! Degismez kural: bir kaydin id'si her zaman ebeveyninin id'sinden buyuktur.
use crate::fold::{fold_into, natural_cmp};
use parking_lot::{Mutex, RwLock};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};

pub const DIR: u8 = 1;
pub const DEL: u8 = 2;
pub const HIDDEN: u8 = 4;
pub const LINK: u8 = 8;
pub const NONE: u32 = u32::MAX;
const MAGIC: &[u8; 8] = b"COMPAS01";

#[derive(Default)]
pub struct Store {
    pub parent: Vec<u32>,
    pub noff: Vec<u32>,
    pub foff: Vec<u32>,
    pub size: Vec<u64>,
    pub mtime: Vec<i64>,
    pub flags: Vec<u8>,
    pub names: Vec<u8>,
    pub folds: Vec<u8>, // her ad 0 ile biter; arama iki ada yayilamaz
    dirs: HashMap<u64, u32>,
    pub deleted: usize,
}

/// Tek klasorun okunmus icerigi. Kilit disinda hazirlanir, kilit altinda kopyalanir.
#[derive(Default)]
pub struct Batch {
    pub names: Vec<u8>,
    nend: Vec<u32>,
    folds: Vec<u8>,
    fend: Vec<u32>,
    pub size: Vec<u64>,
    pub mtime: Vec<i64>,
    pub flags: Vec<u8>,
}

impl Batch {
    pub fn push(&mut self, name: &str, size: u64, mtime: i64, flags: u8) {
        self.names.extend_from_slice(name.as_bytes());
        self.nend.push(self.names.len() as u32);
        fold_into(name, &mut self.folds);
        self.folds.push(0);
        self.fend.push(self.folds.len() as u32);
        self.size.push(size);
        self.mtime.push(mtime);
        self.flags.push(flags);
    }
    pub fn len(&self) -> usize { self.flags.len() }
    pub fn is_empty(&self) -> bool { self.flags.is_empty() }
    pub fn name(&self, i: usize) -> &str {
        let s = if i == 0 { 0 } else { self.nend[i - 1] as usize };
        std::str::from_utf8(&self.names[s..self.nend[i] as usize]).unwrap_or("")
    }
    pub fn fold(&self, i: usize) -> &[u8] {
        let s = if i == 0 { 0 } else { self.fend[i - 1] as usize };
        &self.folds[s..self.fend[i] as usize - 1]
    }
    /// Klasorler once, sonra dogal ad sirasi.
    pub fn sorted(&self) -> Vec<u32> {
        let mut ix: Vec<u32> = (0..self.len() as u32).collect();
        ix.par_sort_unstable_by(|&a, &b| {
            let (a, b) = (a as usize, b as usize);
            (self.flags[b] & DIR).cmp(&(self.flags[a] & DIR))
                .then_with(|| natural_cmp(self.fold(a), self.fold(b)))
                .then_with(|| a.cmp(&b))
        });
        ix
    }
}

pub fn secs(md: &fs::Metadata) -> i64 {
    md.modified().ok().map_or(0, |t| match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    })
}

#[cfg(windows)]
fn hidden(name: &str, md: &fs::Metadata) -> bool {
    if name.starts_with('.') { return true; }
    use std::os::windows::fs::MetadataExt;
    md.file_attributes() & 0x2 != 0
}
#[cfg(not(windows))]
fn hidden(name: &str, _: &fs::Metadata) -> bool { name.starts_with('.') }

/// Klasoru okur. Metadata Windows'ta dizin okumasindan bedava gelir.
pub fn read_batch(path: &Path, skip: &dyn Fn(&str) -> bool) -> io::Result<Batch> {
    let mut b = Batch::default();
    for e in fs::read_dir(path)? {
        let Ok(e) = e else { continue };
        let name = e.file_name();
        let name = name.to_string_lossy();
        if skip(&name) { continue; }
        let Ok(md) = e.metadata() else { continue };
        let ft = md.file_type();
        let mut f = if hidden(&name, &md) { HIDDEN } else { 0 };
        if ft.is_symlink() { f |= LINK; }
        if ft.is_dir() { f |= DIR; }
        b.push(&name, if ft.is_file() { md.len() } else { 0 }, secs(&md), f);
    }
    Ok(b)
}

fn dkey(parent: u32, name: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64 ^ (parent as u64).wrapping_mul(0x9E3779B97F4A7C15);
    for &b in name { h = (h ^ b as u64).wrapping_mul(0x100000001b3); }
    h
}

impl Store {
    pub fn len(&self) -> usize { self.parent.len() }
    pub fn is_empty(&self) -> bool { self.parent.is_empty() }
    pub fn live(&self) -> usize { self.len() - self.deleted }
    pub fn name(&self, i: u32) -> &str {
        let i = i as usize;
        let e = self.noff.get(i + 1).map_or(self.names.len(), |&x| x as usize);
        std::str::from_utf8(&self.names[self.noff[i] as usize..e]).unwrap_or("")
    }
    pub fn fold(&self, i: u32) -> &[u8] {
        let i = i as usize;
        let e = self.foff.get(i + 1).map_or(self.folds.len(), |&x| x as usize);
        &self.folds[self.foff[i] as usize..e - 1]
    }
    pub fn is_dir(&self, i: u32) -> bool { self.flags[i as usize] & DIR != 0 }

    pub fn path(&self, mut i: u32) -> String {
        let mut chain = Vec::with_capacity(16);
        while i != NONE { chain.push(i); i = self.parent[i as usize]; }
        let mut s = String::with_capacity(96);
        for &i in chain.iter().rev() {
            if !s.is_empty() && !s.ends_with(['/', '\\']) { s.push(std::path::MAIN_SEPARATOR); }
            s.push_str(self.name(i));
        }
        s
    }

    fn push(&mut self, parent: u32, name: &str, size: u64, mtime: i64, flags: u8) -> u32 {
        let mut b = Batch::default();
        b.push(name, size, mtime, flags);
        self.append(parent, &b).unwrap_or(NONE)
    }

    /// Partiyi ekler, ilk id'yi dondurur. u32 siniri asilirsa None.
    pub fn append(&mut self, parent: u32, b: &Batch) -> Option<u32> {
        let base = self.len() as u32;
        let (n0, f0) = (self.names.len(), self.folds.len());
        if self.len() + b.len() >= NONE as usize || f0 + b.folds.len() > u32::MAX as usize || n0 + b.names.len() > u32::MAX as usize {
            return None;
        }
        let mut s = 0u32;
        self.noff.extend(b.nend.iter().map(|&e| { let r = n0 as u32 + s; s = e; r }));
        s = 0;
        self.foff.extend(b.fend.iter().map(|&e| { let r = f0 as u32 + s; s = e; r }));
        self.names.extend_from_slice(&b.names);
        self.folds.extend_from_slice(&b.folds);
        self.size.extend_from_slice(&b.size);
        self.mtime.extend_from_slice(&b.mtime);
        self.flags.extend_from_slice(&b.flags);
        self.parent.resize(self.parent.len() + b.len(), parent);
        for i in 0..b.len() {
            if b.flags[i] & DIR != 0 {
                self.dirs.insert(dkey(parent, b.name(i).as_bytes()), base + i as u32);
            }
        }
        Some(base)
    }

    pub fn dir_child(&self, parent: u32, name: &str) -> Option<u32> {
        let &i = self.dirs.get(&dkey(parent, name.as_bytes()))?;
        (self.parent[i as usize] == parent && self.name(i) == name && self.flags[i as usize] & DEL == 0).then_some(i)
    }

    /// Yolun kendisini ya da bilinen en yakin ustunu bulur: (id, tam mi).
    pub fn lookup(&self, path: &Path) -> Option<(u32, bool)> {
        let mut best: Option<(u32, PathBuf)> = None;
        for i in 0..self.len() as u32 {
            // Kokler her zaman basta durur.
            if self.parent[i as usize] != NONE { break; }
            let r = PathBuf::from(self.name(i));
            if path.starts_with(&r) && best.as_ref().map_or(true, |(_, b)| r.as_os_str().len() > b.as_os_str().len()) {
                best = Some((i, r));
            }
        }
        let (mut id, root) = best?;
        for c in path.strip_prefix(&root).ok()?.components() {
            let Component::Normal(n) = c else { return None };
            match self.dir_child(id, &n.to_string_lossy()) {
                Some(x) => id = x,
                None => return Some((id, false)),
            }
        }
        Some((id, true))
    }

    /// Ebeveyni silinen her seyi tek ileri gecisle siler.
    fn propagate_deletes(&mut self) {
        let mut n = 0;
        for i in 0..self.len() {
            let p = self.parent[i];
            if p != NONE && self.flags[p as usize] & DEL != 0 { self.flags[i] |= DEL; }
            n += (self.flags[i] & DEL != 0) as usize;
        }
        self.deleted = n;
    }

    pub fn compact(&self) -> Store {
        let mut out = Store::default();
        let mut map = vec![NONE; self.len()];
        for i in 0..self.len() {
            if self.flags[i] & DEL != 0 { continue; }
            let p = self.parent[i];
            let np = if p == NONE { NONE } else { map[p as usize] };
            map[i] = out.push(np, self.name(i as u32), self.size[i], self.mtime[i], self.flags[i]);
        }
        out
    }

    /// Tum klasorlerin toplam boyut ve oge sayisi: tek ters gecis.
    pub fn totals(&self) -> Totals {
        let mut size = self.size.clone();
        let mut count = vec![0u32; self.len()];
        for i in (0..self.len()).rev() {
            if self.flags[i] & DEL != 0 { continue; }
            let p = self.parent[i];
            if p != NONE {
                size[p as usize] += size[i];
                count[p as usize] += count[i] + 1;
            }
        }
        Totals { size, count }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let tmp = path.with_extension("tmp");
        {
            let mut w = Crc { w: BufWriter::with_capacity(1 << 20, File::create(&tmp)?), h: crc32fast::Hasher::new() };
            w.write_all(MAGIC)?;
            for n in [self.len(), self.names.len(), self.folds.len()] { w.write_all(&(n as u64).to_le_bytes())?; }
            w.write_all(bytemuck::cast_slice(&self.size))?;
            w.write_all(bytemuck::cast_slice(&self.mtime))?;
            w.write_all(bytemuck::cast_slice(&self.parent))?;
            w.write_all(bytemuck::cast_slice(&self.noff))?;
            w.write_all(bytemuck::cast_slice(&self.foff))?;
            w.write_all(&self.flags)?;
            w.write_all(&self.names)?;
            w.write_all(&self.folds)?;
            let crc = w.h.clone().finalize();
            w.w.write_all(&crc.to_le_bytes())?;
            w.w.flush()?;
            w.w.get_ref().sync_all()?;
        }
        fs::rename(&tmp, path)
    }

    pub fn load(path: &Path) -> io::Result<Store> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        let f = File::open(path)?;
        let flen = f.metadata()?.len();
        let mut r = Crc { w: BufReader::with_capacity(1 << 20, f), h: crc32fast::Hasher::new() };
        let mut m = [0u8; 8];
        r.read_exact(&mut m)?;
        if &m != MAGIC { return Err(bad("surum")); }
        let mut n = [0u64; 3];
        for x in &mut n { let mut b = [0u8; 8]; r.read_exact(&mut b)?; *x = u64::from_le_bytes(b); }
        let [n, nl, fl] = n;
        if n >= NONE as u64 || nl > u32::MAX as u64 || fl > u32::MAX as u64 || 32 + n * 29 + nl + fl + 4 != flen { return Err(bad("boyut")); }
        fn arr<T: bytemuck::Pod>(r: &mut impl Read, n: u64) -> io::Result<Vec<T>> {
            let mut v = vec![T::zeroed(); n as usize];
            r.read_exact(bytemuck::cast_slice_mut(&mut v))?;
            Ok(v)
        }
        let mut s = Store {
            size: arr(&mut r, n)?, mtime: arr(&mut r, n)?, parent: arr(&mut r, n)?,
            noff: arr(&mut r, n)?, foff: arr(&mut r, n)?, flags: arr(&mut r, n)?,
            names: arr(&mut r, nl)?, folds: arr(&mut r, fl)?, ..Default::default()
        };
        let crc = r.h.clone().finalize();
        let mut c = [0u8; 4];
        r.w.read_exact(&mut c)?;
        if u32::from_le_bytes(c) != crc { return Err(bad("saglama")); }
        for i in 0..s.len() {
            if s.parent[i] != NONE && s.parent[i] as usize >= i { return Err(bad("ebeveyn")); }
        }
        for i in 0..s.len() as u32 {
            if s.is_dir(i) { let k = dkey(s.parent[i as usize], s.name(i).as_bytes()); s.dirs.insert(k, i); }
        }
        Ok(s)
    }
}

struct Crc<W> { w: W, h: crc32fast::Hasher }
impl<W: Write> Write for Crc<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { let n = self.w.write(b)?; self.h.update(&b[..n]); Ok(n) }
    fn flush(&mut self) -> io::Result<()> { self.w.flush() }
}
impl<R: Read> Read for Crc<R> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { let n = self.w.read(b)?; self.h.update(&b[..n]); Ok(n) }
}

pub struct Totals { pub size: Vec<u64>, pub count: Vec<u32> }

#[derive(Clone, Default)]
pub struct Excludes { pub names: HashSet<String>, pub paths: HashSet<PathBuf> }

impl Excludes {
    pub fn new(user: &[String]) -> Self {
        let mut e = Excludes::default();
        for n in ["$RECYCLE.BIN", "System Volume Information", ".compass-trash", "$WinREAgent"] { e.names.insert(n.into()); }
        for p in ["/proc", "/sys", "/dev", "/run", "/snap"] { e.paths.insert(p.into()); }
        for u in user.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if Path::new(u).is_absolute() { e.paths.insert(u.into()); } else { e.names.insert(u.into()); }
        }
        e
    }
}

/// Bir klasoru ve altini paralel tarayip depoya ekler.
fn walk<'s>(s: &rayon::Scope<'s>, st: &'s RwLock<Store>, path: PathBuf, id: u32, ex: &'s Excludes, stop: &'s AtomicBool) {
    if stop.load(Relaxed) { return; }
    let Ok(b) = read_batch(&path, &|n| ex.names.contains(n)) else { return };
    if b.is_empty() { return; }
    let Some(base) = st.write().append(id, &b) else { return };
    for i in 0..b.len() {
        if b.flags[i] & (DIR | LINK) == DIR {
            let p = path.join(b.name(i));
            if ex.paths.contains(&p) { continue; }
            let cid = base + i as u32;
            s.spawn(move |s| walk(s, st, p, cid, ex, stop));
        }
    }
}

/// Tarama havuzu. `quiet`: arka plandaki tazeleme, arayuzden daha dusuk oncelikle ve az is parcacigiyla.
fn pool(quiet: bool) -> &'static rayon::ThreadPool {
    static P: [std::sync::OnceLock<rayon::ThreadPool>; 2] = [const { std::sync::OnceLock::new() }; 2];
    P[quiet as usize].get_or_init(|| {
        let n = std::thread::available_parallelism().map_or(4, |n| n.get());
        rayon::ThreadPoolBuilder::new().num_threads(if quiet { (n / 2).clamp(2, 8) } else { (n * 2).clamp(4, 24) }).thread_name(|i| format!("tara-{i}"))
            .start_handler(move |_| if quiet { calm() }).build().unwrap()
    })
}
#[cfg(windows)]
fn calm() { use windows::Win32::System::Threading::*; unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); } }
#[cfg(not(windows))]
fn calm() {}

pub fn scan(roots: &[PathBuf], st: &RwLock<Store>, ex: &Excludes, stop: &AtomicBool, quiet: bool) {
    // Kokler once ve bitisik eklenir; lookup buna guvenir.
    let ids: Vec<(PathBuf, u32)> = {
        let mut w = st.write();
        roots.iter().filter_map(|r| {
            let md = fs::metadata(r).ok()?;
            Some((r.clone(), w.push(NONE, &r.to_string_lossy(), 0, secs(&md), DIR)))
        }).collect()
    };
    pool(quiet).scope(|s| for (r, id) in ids { s.spawn(move |s| walk(s, st, r, id, ex, stop)); });
}

pub struct Index {
    pub store: RwLock<Store>,
    pub scanning: AtomicBool,
    /// Ilk tarama surerken klasor boyutlari henuz eksiktir.
    pub partial: AtomicBool,
    pub gen: AtomicU64,
    pub last_ms: AtomicU64,
    stop: AtomicBool,
    scan_lock: Mutex<()>,
    file: PathBuf,
    conf: RwLock<(Vec<PathBuf>, Excludes)>,
    totals: Mutex<Option<(u64, Instant, Arc<Totals>)>>,
    watcher: Mutex<Option<notify::RecommendedWatcher>>,
}

impl Index {
    pub fn new(file: PathBuf) -> Arc<Self> {
        Arc::new(Index {
            store: Default::default(), scanning: false.into(), partial: true.into(), gen: 1.into(), last_ms: 0.into(), stop: false.into(),
            scan_lock: Mutex::new(()), file, conf: Default::default(), totals: Mutex::new(None), watcher: Mutex::new(None),
        })
    }

    /// Kayitli indeksi hemen acar, sonra arka planda tazeler ve izlemeye baslar.
    pub fn start(self: &Arc<Self>, roots: Vec<PathBuf>, excludes: &[String]) {
        self.configure(roots, excludes);
        self.scanning.store(true, Relaxed);
        let me = self.clone();
        // Kayitli indeks arka planda okunur; pencere onu beklemez.
        std::thread::spawn(move || {
            if let Ok(s) = Store::load(&me.file) {
                let want: Vec<String> = me.conf.read().0.iter().map(|r| r.to_string_lossy().into_owned()).collect();
                let have: Vec<String> = (0..s.len() as u32).take_while(|&i| s.parent[i as usize] == NONE).map(|i| s.name(i).to_string()).collect();
                let mut cur = me.store.write();
                if cur.is_empty() && have.iter().all(|h| want.contains(h)) { *cur = s; me.gen.fetch_add(1, Relaxed); me.partial.store(false, Relaxed); }
                drop(cur);
                // Kayitli indeks varsa tazeleme acele degil: once pencere ve ilk gezinme.
                if !me.partial.load(Relaxed) { std::thread::sleep(Duration::from_millis(2500)); }
            }
            me.rebuild();
        });
        let me = Arc::downgrade(self);
        std::thread::spawn(move || {
            let mut saved = 0;
            loop {
                std::thread::sleep(Duration::from_secs(600));
                let Some(me) = me.upgrade() else { return };
                let g = me.gen.load(Relaxed);
                if g != saved { me.persist(); saved = me.gen.load(Relaxed); }
            }
        });
    }

    pub fn configure(&self, mut roots: Vec<PathBuf>, excludes: &[String]) {
        // Ic ice kokler ayni dosyayi iki kez saydirir; ustteki kalir.
        roots.sort();
        roots.dedup();
        let all = roots.clone();
        roots.retain(|r| !all.iter().any(|o| o != r && r.starts_with(o)));
        *self.conf.write() = (roots, Excludes::new(excludes));
    }

    pub fn rebuild(self: &Arc<Self>) {
        self.stop.store(true, Relaxed); // suren tarama varsa birak
        let _g = self.scan_lock.lock();
        self.stop.store(false, Relaxed);
        self.scanning.store(true, Relaxed);
        let t = Instant::now();
        let (roots, ex) = self.conf.read().clone();
        self.watch(&roots); // once izle, sonra tara: arada kacan olay kalmasin
        let first = self.store.read().is_empty();
        if first {
            self.partial.store(true, Relaxed);
            scan(&roots, &self.store, &ex, &self.stop, false);
        } else {
            let fresh = RwLock::new(Store::default());
            scan(&roots, &fresh, &ex, &self.stop, true);
            if !self.stop.load(Relaxed) { *self.store.write() = fresh.into_inner(); }
        }
        self.last_ms.store(t.elapsed().as_millis() as u64, Relaxed);
        if !self.stop.load(Relaxed) { self.partial.store(false, Relaxed); }
        self.scanning.store(false, Relaxed);
        self.gen.fetch_add(1, Relaxed);
        if !self.stop.load(Relaxed) { self.persist(); }
    }

    pub fn persist(&self) {
        // Yarim indeks, diskteki tam olanin ustune yazilmaz.
        if self.scanning.load(Relaxed) || self.store.read().is_empty() { return; }
        {
            let mut s = self.store.write();
            if s.deleted > 20_000 && s.deleted * 4 > s.len() {
                let c = s.compact();
                *s = c;
                self.gen.fetch_add(1, Relaxed);
            }
        }
        let s = self.store.read();
        if s.deleted > 0 { let _ = s.compact().save(&self.file); } else { let _ = s.save(&self.file); }
    }

    fn watch(self: &Arc<Self>, roots: &[PathBuf]) {
        use notify::Watcher;
        let (tx, rx) = std::sync::mpsc::channel::<notify::Result<notify::Event>>();
        let Ok(mut w) = notify::recommended_watcher(tx) else { return };
        for r in roots { let _ = w.watch(r, notify::RecursiveMode::Recursive); }
        *self.watcher.lock() = Some(w); // eskisi dusunce kanali kapanir, is parcacigi biter
        let me = Arc::downgrade(self);
        std::thread::spawn(move || {
            while let Ok(first) = rx.recv() {
                let mut dirty = HashSet::new();
                let mut full = false;
                let mut take = |e: notify::Result<notify::Event>| match e {
                    Ok(e) if e.need_rescan() => full = true,
                    Ok(e) if e.kind.is_access() => {}
                    Ok(e) => for p in e.paths { if let Some(d) = p.parent() { dirty.insert(d.to_path_buf()); } },
                    Err(_) => {}
                };
                take(first);
                // Olay firtinasini birlestir: 300 ms sessizlik ya da en cok 2 sn.
                let end = Instant::now() + Duration::from_secs(2);
                while Instant::now() < end {
                    match rx.recv_timeout(Duration::from_millis(300)) { Ok(e) => take(e), Err(_) => break }
                }
                let Some(me) = me.upgrade() else { return };
                if full || dirty.len() > 5000 { let m = me.clone(); std::thread::spawn(move || m.rebuild()); }
                else if !dirty.is_empty() { me.refresh(dirty.into_iter().collect()); }
            }
        });
    }

    /// Yalnizca degisen klasorleri yeniden okuyup farki uygular.
    pub fn refresh(&self, paths: Vec<PathBuf>) {
        let _g = self.scan_lock.lock();
        let ex = self.conf.read().1.clone();
        let mut todo: HashMap<u32, PathBuf> = HashMap::new();
        {
            let s = self.store.read();
            for p in &paths {
                if p.components().any(|c| ex.names.contains(&*c.as_os_str().to_string_lossy())) { continue; }
                if ex.paths.iter().any(|x| p.starts_with(x)) { continue; }
                if let Some((id, _)) = s.lookup(p) { todo.entry(id).or_insert_with(|| PathBuf::from(s.path(id))); }
            }
        }
        if todo.is_empty() { return; }
        let read: HashMap<u32, Batch> = todo.par_iter()
            .map(|(&id, p)| (id, read_batch(p, &|n| ex.names.contains(n)).unwrap_or_default())).collect();
        let mut fresh_dirs = Vec::new();
        {
            let mut s = self.store.write();
            let mut have: HashMap<u32, HashMap<String, u32>> = HashMap::new();
            for i in 0..s.len() {
                if s.flags[i] & DEL == 0 && read.contains_key(&s.parent[i]) {
                    have.entry(s.parent[i]).or_default().insert(s.name(i as u32).to_string(), i as u32);
                }
            }
            let mut gone = false;
            for (id, b) in &read {
                let mut old = have.remove(id).unwrap_or_default();
                let mut add = Batch::default();
                for i in 0..b.len() {
                    match old.get(b.name(i)) {
                        Some(&o) if (s.flags[o as usize] ^ b.flags[i]) & (DIR | LINK) == 0 => {
                            let o = o as usize;
                            s.size[o] = b.size[i]; s.mtime[o] = b.mtime[i]; s.flags[o] = b.flags[i];
                            old.remove(b.name(i));
                        }
                        _ => add.push(b.name(i), b.size[i], b.mtime[i], b.flags[i]),
                    }
                }
                for (_, o) in old { s.flags[o as usize] |= DEL; gone = true; }
                if !add.is_empty() {
                    if let Some(base) = s.append(*id, &add) {
                        for i in 0..add.len() {
                            if add.flags[i] & (DIR | LINK) == DIR { fresh_dirs.push((todo[id].join(add.name(i)), base + i as u32)); }
                        }
                    }
                }
            }
            if gone { s.propagate_deletes(); }
        }
        let (st, stop) = (&self.store, &self.stop);
        pool(false).scope(|sc| for (p, id) in fresh_dirs {
            if !ex.paths.contains(&p) { let ex = &ex; sc.spawn(move |sc| walk(sc, st, p, id, ex, stop)); }
        });
        self.gen.fetch_add(1, Relaxed);
    }

    /// Klasor toplamlari; en fazla 2 sn eski olabilir.
    pub fn totals(&self, s: &Store) -> Arc<Totals> {
        let g = self.gen.load(Relaxed);
        let mut c = self.totals.lock();
        if let Some((cg, at, t)) = &*c {
            if t.size.len() == s.len() && (*cg == g || at.elapsed() < Duration::from_secs(2)) { return t.clone(); }
        }
        let t = Arc::new(s.totals());
        *c = Some((g, Instant::now(), t.clone()));
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tree() -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir_all(t.path().join("a/b/c")).unwrap();
        fs::write(t.path().join("a/b/c/derin.txt"), [0; 100]).unwrap();
        fs::write(t.path().join("a/üst.txt"), [0; 50]).unwrap();
        t
    }
    fn index(t: &Path) -> Arc<Index> {
        let ix = Index::new(t.join("..").join(format!("{}.idx", t.file_name().unwrap().to_string_lossy())));
        ix.configure(vec![t.to_path_buf()], &[]);
        let (r, ex) = ix.conf.read().clone();
        scan(&r, &ix.store, &ex, &ix.stop, false);
        ix
    }
    #[test]
    fn tarama_ve_toplam() {
        let t = tree();
        let ix = index(t.path());
        let s = ix.store.read();
        assert_eq!(s.len(), 6);
        assert!((0..s.len()).all(|i| s.parent[i] == NONE || (s.parent[i] as usize) < i));
        let tot = s.totals();
        assert_eq!(tot.size[0], 150);
        let (b, ok) = s.lookup(&t.path().join("a").join("b")).unwrap();
        assert!(ok);
        assert_eq!((tot.size[b as usize], tot.count[b as usize]), (100, 2));
    }
    #[test]
    fn artimli_guncelleme() {
        let t = tree();
        let ix = index(t.path());
        fs::remove_dir_all(t.path().join("a/b")).unwrap();
        fs::create_dir_all(t.path().join("yeni/ic")).unwrap();
        fs::write(t.path().join("yeni/ic/x.bin"), [0; 7]).unwrap();
        ix.refresh(vec![t.path().join("a"), t.path().join("yeni").join("ic")]);
        let s = ix.store.read();
        let live: Vec<String> = (0..s.len()).filter(|&i| s.flags[i] & DEL == 0).map(|i| s.name(i as u32).to_string()).collect();
        assert!(live.contains(&"x.bin".to_string()) && !live.contains(&"derin.txt".to_string()));
        assert_eq!(s.totals().size[0], 57);
        assert_eq!(s.compact().totals().size[0], 57);
    }
    #[test]
    fn kaydet_yukle_ve_bozulma() {
        let t = tree();
        let ix = index(t.path());
        let f = t.path().join("i.idx");
        let s = ix.store.read();
        s.save(&f).unwrap();
        let l = Store::load(&f).unwrap();
        assert_eq!((l.len(), l.path(5)), (s.len(), s.path(5)));
        let mut raw = fs::read(&f).unwrap();
        let k = raw.len() / 2;
        raw[k] ^= 0xff;
        fs::write(&f, raw).unwrap();
        assert!(Store::load(&f).is_err());
    }
}
