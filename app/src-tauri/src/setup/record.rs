//! Every file Loner-Strike writes into a game folder, so it can all be undone.
//! Same format the old Python installer used, so its installs can still be undone.
//!
//! The record lives in <game>/addons/loner-strike/record.json. Before a file that
//! was already there (and not ours) is changed, a copy goes to
//! <game>/addons/loner-strike/backup/, and uninstalling puts it back.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

pub const RECORD_DIR: &str = "addons/loner-strike";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileInfo {
    #[serde(default)]
    pub backup: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<String>>,
    /// Records written by early versions name a single owner
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
}

impl FileInfo {
    pub fn owners(&self) -> Vec<String> {
        match (&self.components, &self.component) {
            (Some(c), _) if !c.is_empty() => c.clone(),
            (_, Some(c)) => vec![c.clone()],
            (Some(c), None) => c.clone(),
            (None, None) => vec![],
        }
    }
    fn set_owners(&mut self, owners: Vec<String>) {
        self.components = Some(owners);
        self.component = None;
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Data {
    #[serde(default)]
    pub files: BTreeMap<String, FileInfo>,
    #[serde(default)]
    pub components: Map<String, Value>,
    /// component id -> GameBanana mod ids its maps came from
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub maps: Map<String, Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

pub struct Record {
    pub game: PathBuf,
    pub dir: PathBuf,
    path: PathBuf,
    pub data: Data,
    /// record.json exists but couldn't be read: nothing may be installed or removed
    pub broken: bool,
    component: Option<String>,
    unsaved: usize,
    /// note_owned's count when this was opened (or last merged)
    notes_seen: u64,
}

/// A path inside the game folder from a '/'-separated relative path, or None if it
/// would leave the folder.
pub fn inside(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.replace('\\', "/");
    if rel.is_empty() || rel.starts_with('/') {
        return None;
    }
    let mut out = root.to_path_buf();
    for part in Path::new(&rel).components() {
        match part {
            // never a name Windows treats specially (CON, NUL, COM1...), an NTFS stream
            // ("x.bsp:s") or a name ending in a dot or space (Windows drops them)
            Component::Normal(p) if windows_unsafe(&p.to_string_lossy()) => return None,
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (out != root).then_some(out)
}

/// A path part Windows can't hold as given: reserved device names, ':' and a trailing dot or space.
pub fn windows_unsafe(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit() && stem.as_bytes()[3] != b'0');
    device || part.contains(':') || part.ends_with('.') || part.ends_with(' ')
}

/// The components installed in a game folder, for lists polled every few seconds:
/// record.json is only read again when it changes (it can be large).
pub fn component_ids_cached(game_dir: &Path) -> Vec<String> {
    use std::collections::HashMap;
    use std::sync::Mutex;
    type Seen = (Option<std::time::SystemTime>, u64, Vec<String>);
    static CACHE: Mutex<Option<HashMap<PathBuf, Seen>>> = Mutex::new(None);
    let path = game_dir.join(RECORD_DIR).join("record.json");
    let meta = std::fs::metadata(&path).ok();
    let stamp = (meta.as_ref().and_then(|m| m.modified().ok()), meta.as_ref().map(|m| m.len()).unwrap_or(0));
    if let Some((t, len, ids)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|c| c.get(&path)) {
        if (*t, *len) == stamp {
            return ids.clone();
        }
    }
    let ids = Record::open(game_dir).component_ids();
    CACHE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(path, (stamp.0, stamp.1, ids.clone()));
    ids
}

impl Record {
    /// Where a game folder's record is kept
    pub fn path_in(game_dir: &Path) -> PathBuf {
        game_dir.join(RECORD_DIR).join("record.json")
    }

    pub fn open(game_dir: &Path) -> Record {
        let dir = game_dir.join(RECORD_DIR);
        let path = dir.join("record.json");
        let (data, broken) = match std::fs::read_to_string(&path) {
            Err(_) => (Data::default(), false),
            Ok(t) => match serde_json::from_str::<Data>(&t) {
                Ok(d) => (d, false),
                Err(_) => (Data::default(), true),
            },
        };
        Record { game: game_dir.to_path_buf(), dir, path, data, broken, component: None, unsaved: 0, notes_seen: OWNED_NOTES.load(std::sync::atomic::Ordering::SeqCst) }
    }

    /// Every component installed here ("foundation", "core", "mode-zp5"...).
    pub fn component_ids(&self) -> Vec<String> {
        self.data.components.keys().cloned().collect()
    }

    /// GameBanana mod ids of the maps that came with a component.
    pub fn map_mods(&self, component: &str) -> Vec<i64> {
        self.data.maps.get(component).and_then(|v| v.as_array()).into_iter().flatten().filter_map(|v| v.as_i64()).collect()
    }

    pub fn all_map_mods(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.data.maps.keys().flat_map(|c| self.map_mods(c)).collect();
        v.dedup();
        v
    }

    /// Whether this file is one we wrote.
    pub fn ours(&self, rel: &str) -> bool {
        self.data.files.contains_key(&rel.replace('\\', "/"))
    }

    pub fn full(&self, rel: &str) -> Result<PathBuf, String> {
        inside(&self.game, rel).ok_or_else(|| crate::i18n::Msg::new("setup.record.refusedWriteOutsideGame", "Refused to write outside the game folder ({{path}}).").arg("path", &rel).en())
    }

    // ---- writing files --------------------------------------------------
    /// Backs up a file we're about to change, the first time we touch it.
    pub fn prepare(&mut self, rel: &str) -> Result<PathBuf, String> {
        let rel = rel.replace('\\', "/");
        let full = self.full(&rel)?;
        let me = self.component.clone().unwrap_or_default();
        match self.data.files.get_mut(&rel) {
            None => {
                let mut backup = None;
                if full.exists() {
                    let b = format!("backup/{rel}");
                    let dst = self.dir.join(&b);
                    if let Some(d) = dst.parent() {
                        std::fs::create_dir_all(d).map_err(|e| couldnt("back up", &rel, e))?;
                    }
                    // a backup without a record entry is from a run that was cut short:
                    // it holds the original, so it's kept
                    if !dst.exists() {
                        copy2(&full, &dst).map_err(|e| couldnt("back up", &rel, e))?;
                    }
                    backup = Some(b);
                }
                self.data.files.insert(rel.clone(), FileInfo { backup, components: Some(vec![me]), component: None });
                // save now and then, so a crash halfway leaves little untracked
                self.unsaved += 1;
                if self.unsaved >= 200 {
                    self.save()?;
                }
            }
            Some(info) => {
                // several components can ship the same file (ZP 4.3 and ZP 5 share sounds)
                let mut owners = info.owners();
                if !owners.contains(&me) {
                    owners.push(me);
                    info.set_owners(owners);
                }
            }
        }
        if let Some(d) = full.parent() {
            std::fs::create_dir_all(d).map_err(|e| couldnt("write", &rel, e))?;
        }
        // in the copy a server's update is prepared in, big files are the server's own (links):
        // it gets a file of its own before anything is written to it
        if full.is_file() && self.game.components().any(|c| c.as_os_str() == crate::updateswap::STAGE) {
            let tmp = full.with_extension("lsown.tmp");
            copy2(&full, &tmp).and_then(|_| crate::sys::rename_over(&tmp, &full)).map_err(|e| couldnt("write", &rel, e))?;
        }
        Ok(full)
    }

    pub fn copy(&mut self, src: &Path, rel: &str) -> Result<(), String> {
        // Loner-Strike's fixed Ham Sandwich is never replaced by another build (an AMX Mod X
        // package, an add-on's modules): the official one crashes on map changes (hamguard.rs)
        if crate::hamguard::is_ham(rel) {
            if let Some(dst) = inside(&self.game, rel) {
                if crate::hamguard::keep_ours(&dst, src) {
                    return Ok(());
                }
            }
        }
        let full = self.prepare(rel)?;
        // (the same already: not written, so a program that has it open doesn't matter)
        let len = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
        if len(src).is_some() && len(src) == len(&full) && matches!((std::fs::read(src), std::fs::read(&full)), (Ok(a), Ok(b)) if a == b) {
            return Ok(());
        }
        copy2(src, &full).map_err(|e| couldnt("write", rel, e))
    }

    /// Writes text as Latin-1, exactly as given (no line ending changes).
    pub fn write(&mut self, rel: &str, text: &str) -> Result<(), String> {
        let full = self.prepare(rel)?;
        crate::sys::retry_in_use(|| crate::sys::write_latin1(&full, text)).map_err(|e| couldnt("write", rel, e))
    }

    /// `write`, for a file with names in any alphabet (sys::read_game_text).
    pub fn write_game_text(&mut self, rel: &str, text: &str) -> Result<(), String> {
        let full = self.prepare(rel)?;
        crate::sys::retry_in_use(|| std::fs::write(&full, crate::sys::game_bytes(text))).map_err(|e| couldnt("write", rel, e))
    }

    pub fn read(&self, rel: &str) -> Option<String> {
        crate::sys::read_latin1(&inside(&self.game, rel)?).ok()
    }

    pub fn exists(&self, rel: &str) -> bool {
        inside(&self.game, rel).map(|p| p.exists()).unwrap_or(false)
    }

    // ---- components -----------------------------------------------------
    pub fn begin(&mut self, component: &str) {
        self.component = Some(component.to_string());
    }

    pub fn done(&mut self, component: &str, version: Value) -> Result<(), String> {
        let mut m = Map::new();
        m.insert("version".into(), version);
        m.insert("date".into(), Value::from(crate::sys::now() as i64));
        self.data.components.insert(component.into(), Value::Object(m));
        self.component = None;
        self.save()
    }

    pub fn installed(&self, component: &str) -> bool {
        self.data.components.contains_key(component)
    }

    pub fn save(&mut self) -> Result<(), String> {
        self.unsaved = 0;
        // (the first save of a new record: the game's own navs from before, U3)
        if !self.path.exists() && !self.data.extra.contains_key(NAVS_BEFORE) {
            let before = navs_before(&self.game, &self.data.files);
            self.data.extra.insert(NAVS_BEFORE.into(), Value::from(before));
        }
        // (and whether AMX Mod X's folder had anything of its own then: Record::amxx_ours)
        if !self.path.exists() && !self.data.extra.contains_key(AMXX_BEFORE) {
            let existed = amxx_existed(&self.game, &self.data.files);
            self.data.extra.insert(AMXX_BEFORE.into(), Value::from(existed));
        }
        // (paths written into the game while this record was open, by another writer: note_owned)
        self.merge_owned_on_disk();
        std::fs::create_dir_all(&self.dir).map_err(|e| couldnt("save", "the install record", e))?;
        let tmp = self.path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(&self.data).unwrap_or_default();
        std::fs::write(&tmp, text).map_err(|e| couldnt("save", "the install record", e))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| couldnt("save", "the install record", e))
    }

    // ---- undoing --------------------------------------------------------
    /// Puts one file back the way it was (restores the backup, or removes it).
    fn undo_file(&self, rel: &str, info: &FileInfo) -> Result<(), String> {
        let full = self.full(rel)?;
        if let Some(b) = &info.backup {
            if let Some(d) = full.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            copy2(&self.dir.join(b), &full).map_err(|e| couldnt("restore", rel, e))?;
            // restored: gone, so a later install backs up the file as it is then
            let _ = std::fs::remove_file(self.dir.join(b));
        } else if full.exists() {
            std::fs::remove_file(&full).map_err(|e| couldnt("remove", rel, e))?;
            if let Some(d) = full.parent() {
                prune(d, &self.game);
            }
        }
        Ok(())
    }

    /// The current component stops owning `rel`; the file is put back if nothing
    /// else needs it. Used when a mode's settings no longer belong in the game.
    pub fn release(&mut self, rel: &str) -> Result<(), String> {
        let me = self.component.clone().unwrap_or_default();
        let Some(info) = self.data.files.get(rel).cloned() else { return Ok(()) };
        let left: Vec<String> = info.owners().into_iter().filter(|c| *c != me).collect();
        if !left.is_empty() {
            self.data.files.get_mut(rel).unwrap().set_owners(left);
            return Ok(());
        }
        self.undo_file(rel, &info)?;
        self.data.files.remove(rel);
        Ok(())
    }

    /// Removes our files (all, or only those of the given components) and restores
    /// backups. A file that couldn't be put back stays in the record (with its
    /// backup) so trying again can finish the job.
    pub fn uninstall(&mut self, components: Option<&[String]>) -> Result<(), String> {
        let mut keep = BTreeMap::new();
        let mut failed = Vec::new();
        let mut files: Vec<(String, FileInfo)> = std::mem::take(&mut self.data.files).into_iter().collect();
        files.sort_by_key(|(rel, _)| std::cmp::Reverse(rel.len()));
        for (rel, mut info) in files {
            if let Some(comps) = components {
                let left: Vec<String> = info.owners().into_iter().filter(|c| !comps.contains(c)).collect();
                if !left.is_empty() {
                    // another component still needs it
                    info.set_owners(left);
                    keep.insert(rel, info);
                    continue;
                }
            }
            if let Err(e) = self.undo_file(&rel, &info) {
                failed.push(e);
                keep.insert(rel, info);
            }
        }
        self.data.files = keep;
        let ids: Vec<String> = self.data.components.keys().cloned().collect();
        for c in ids {
            if components.map(|cs| cs.contains(&c)).unwrap_or(true) {
                self.data.components.remove(&c);
            }
        }
        if components.is_none() {
            // what Loner-Strike put in the game outside this record (U3, c13 Arch bench): the nav
            // pack's files (and the player's own put back), navs and map knowledge its bots learned,
            // and its lines in userconfig.cfg.
            // The record goes to disk without its components first: a nav pack run checks it (under
            // the pack's lock) just before it writes, so one waiting on undo's lock, or one starting
            // before the record folder is gone, finds the game no longer set up and writes nothing
            // (S-012). (A game with no record on disk was never set up: nothing to save.)
            if self.path.exists() {
                self.save()?;
            }
            failed.extend(crate::navpack::undo(&self.game));
            // (and the pack files 1.1.0 laid before the pack kept its ledger: by their sha256)
            failed.extend(crate::navpack::remove_unnoted(&self.game));
            // (the game's files Loner-Strike wrote over outside a setup, kept first: note_original)
            failed.extend(self.put_back_originals());
            failed.extend(self.remove_owned());
            if failed.is_empty() {
                failed.extend(remove_learned(&self.game, self.data.extra.get(NAVS_BEFORE)));
                if let Err(e) = clean_userconfig(&self.game) {
                    failed.push(e);
                }
            }
        }
        if components.is_none() && failed.is_empty() {
            let _ = std::fs::remove_dir_all(&self.dir);
            remove_empty(&self.game.join("addons"));
        } else {
            self.save()?;
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(crate::i18n::Msg::plural("setup.record.filesCouldntPutBack", "{{count}} file couldn't be put back (is the game running?): {{files}}", "{{count}} files couldn't be put back (is the game running?): {{files}}").count(failed.len()).arg("files", &failed.iter().take(3).cloned().collect::<Vec<_>>().join("; ")).en())
        }
    }
}

fn couldnt(what: &str, rel: &str, e: std::io::Error) -> String {
    use crate::i18n::Msg;
    // (Windows: in use by another program, usually the game itself)
    let in_use = matches!(e.raw_os_error(), Some(32 | 33 | 1224)) && cfg!(windows);
    // (each verb a whole message)
    let m = match (what, in_use) {
        ("back up", true) => Msg::new("setup.record.inUse.backUp", "Couldn't back up {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("back up", false) => Msg::new("setup.record.failed.backUp", "Couldn't back up {{file}} ({{reason}})."),
        ("put back", true) => Msg::new("setup.record.inUse.putBack", "Couldn't put back {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("put back", false) => Msg::new("setup.record.failed.putBack", "Couldn't put back {{file}} ({{reason}})."),
        ("read", true) => Msg::new("setup.record.inUse.read", "Couldn't read {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("read", false) => Msg::new("setup.record.failed.read", "Couldn't read {{file}} ({{reason}})."),
        ("remove", true) => Msg::new("setup.record.inUse.remove", "Couldn't remove {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("remove", false) => Msg::new("setup.record.failed.remove", "Couldn't remove {{file}} ({{reason}})."),
        ("restore", true) => Msg::new("setup.record.inUse.restore", "Couldn't restore {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("restore", false) => Msg::new("setup.record.failed.restore", "Couldn't restore {{file}} ({{reason}})."),
        ("save", true) => Msg::new("setup.record.inUse.save", "Couldn't save {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("save", false) => Msg::new("setup.record.failed.save", "Couldn't save {{file}} ({{reason}})."),
        ("write", true) => Msg::new("setup.record.inUse.write", "Couldn't write {{file}}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        ("write", false) => Msg::new("setup.record.failed.write", "Couldn't write {{file}} ({{reason}})."),
        (_, true) => return format!("Couldn't {what} {rel}: another program has it open. Close Counter-Strike (and any server using this folder), then try again."),
        (_, false) => return format!("Couldn't {what} {rel} ({e})."),
    };
    m.arg("file", rel).arg("reason", &e).en()
}

/// shutil.copy2: copies the contents and keeps the modification time.
pub fn copy2(src: &Path, dst: &Path) -> std::io::Result<()> {
    // (Windows: a read-only target can't be copied over, and the copy takes the source's
    // read-only flag, which would block the next update)
    crate::sys::make_writable(dst);
    crate::sys::retry_in_use(|| std::fs::copy(src, dst))?;
    crate::sys::make_writable(dst);
    if let Ok(t) = std::fs::metadata(src).and_then(|m| m.modified()) {
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open(dst) {
            let _ = f.set_modified(t);
        }
    }
    Ok(())
}

// ---- what AMX Mod X and the plugins write as they run (linuxfix2-120) ----------------------------
//
// The owner's rule: a removal takes only what Loner-Strike put in the game. AMX Mod X and every
// plugin in it write as the game runs (csstats.dat, vaults, each plugin's data, logs, cmdaccess.ini)
// where nothing can note each file. A game's Remove (Library › Mods, Settings › Setup) keeps them on
// purpose ("your settings, admins and stats are kept, in case you set it up again"); Remove everything
// and the Windows uninstaller take them (app_api::clear_game_leftovers, uninstall.rs leftovers) when
// Loner-Strike put AMX Mod X in fresh, so the folder is its own (remove_runtime). When AMX Mod X (or
// its folder) was there before, or that can't be told, they're left in place and named in the
// summary as possibly the player's (maybe_yours).

/// AMX Mod X's module as each game has it (the Windows game's, also under CrossOver on a Mac, and
/// the Linux game's).
pub const AMXX_MODULES: [&str; 2] = ["addons/amxmodx/dlls/amxmodx_mm.dll", "addons/amxmodx/dlls/amxmodx_mm_i386.so"];

/// The record's note, taken at its first save (as NAVS_BEFORE), of whether addons/amxmodx had
/// anything of its own then: a file there that isn't one the record put there new.
pub const AMXX_BEFORE: &str = "amxx_before";

/// What AMX Mod X and its plugins write while the game runs: its data folder (csstats.dat, the
/// plugins' vaults, each plugin's own data folder), its logs, the cmdaccess.ini it makes and Zombie
/// Plague's settings it fills in. Taken whole only from an AMX Mod X Loner-Strike put in fresh
/// (Record::amxx_ours). The player's own plugins and their sources (plugins/, scripting/) stay.
pub const AMXX_RUNTIME: &[&str] = &["addons/amxmodx/data", "addons/amxmodx/logs", "addons/amxmodx/configs/cmdaccess.ini", "addons/amxmodx/configs/zp50"];

/// The nvault files Loner-Strike's own plugins and mods keep (data/vault/<name>.vault, .journal):
/// in an AMX Mod X that was there before they're left in place and named as possibly the player's.
/// Every nvault_open in the plugins' and mods' sources is here (uninstall.rs every_writer_...).
pub const OUR_VAULTS: &[&str] = &["gm_botmemory", "gm_people", "gm_trail", "roundmusic", "superhero"];

/// Whether addons/amxmodx has a file now that isn't one the record put there new (no backup): the
/// player's own AMX Mod X, or anything of theirs in its folder.
fn amxx_existed(game: &Path, files: &BTreeMap<String, FileInfo>) -> bool {
    crate::archive::walk(&game.join("addons/amxmodx")).iter().any(|p| {
        let rel = p.strip_prefix(game).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        files.get(&rel).is_none_or(|f| f.backup.is_some())
    })
}

impl Record {
    /// Whether Loner-Strike put AMX Mod X in this game fresh, so its folder is Loner-Strike's: the
    /// module recorded with nothing kept from before, and addons/amxmodx empty of anything else then
    /// (AMXX_BEFORE). A record from before that note: no file it lists under addons/amxmodx had one
    /// kept (an AMX Mod X that was there has its own module and files, which setup kept first).
    pub fn amxx_ours(&self) -> bool {
        let module_new = AMXX_MODULES.iter().any(|m| self.data.files.get(*m).is_some_and(|f| f.backup.is_none()));
        let backed_up = self.data.files.iter().any(|(rel, f)| rel.starts_with("addons/amxmodx/") && f.backup.is_some());
        module_new
            && !backed_up
            && match self.data.extra.get(AMXX_BEFORE).and_then(Value::as_bool) {
                Some(existed) => !existed,
                None => true,
            }
    }
}

/// hamguard.rs's copy of a Ham Sandwich module it set aside (<module>.replaced-<date>[-n]): a name
/// only it gives.
fn ham_kept_aside(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("hamsandwich_amxx") && n.split_once(".replaced-").is_some_and(|(_, d)| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit() || c == '-'))
}

fn ham_copies(game: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(game.join("addons/amxmodx/modules"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && ham_kept_aside(&e.file_name().to_string_lossy()))
        .map(|e| format!("addons/amxmodx/modules/{}", e.file_name().to_string_lossy()))
        .collect();
    out.sort();
    out
}

/// Remove everything's and the uninstaller's part, for an AMX Mod X Loner-Strike put in fresh: what it
/// and its plugins wrote as they ran (AMXX_RUNTIME), and the Ham Sandwich copies hamguard kept aside
/// before the record noted them. Nothing for one that was there before. The errors.
pub fn remove_runtime(game: &Path, amxx_ours: bool) -> Vec<String> {
    if !amxx_ours {
        return vec![];
    }
    let mut failed = vec![];
    for rel in AMXX_RUNTIME.iter().map(|r| r.to_string()).chain(ham_copies(game)) {
        let Some(p) = inside(game, &rel) else { continue };
        let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
        let r = if meta.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
        match r {
            Ok(()) => {
                if let Some(d) = p.parent() {
                    prune(d, game);
                }
            }
            Err(e) => failed.push(couldnt("remove", &rel, e)),
        }
    }
    failed
}

/// Whether Loner-Strike had put AMX Mod X in fresh, by game folder, as each full removal found it in
/// the record before taking the record away: Remove everything asks after the games' removals (and a
/// game removed in an earlier run of the app is remembered too). In the app's own folder.
const AMXX_AT_REMOVAL: &str = "amxx-at-removal.json";

fn removals_path() -> PathBuf {
    crate::sys::app_dir().join(AMXX_AT_REMOVAL)
}

/// Keeps what Record::amxx_ours said for this game folder, before a full removal takes the record.
pub fn note_amxx_at_removal(game: &Path, amxx_ours: bool) {
    let p = removals_path();
    let mut m: BTreeMap<String, bool> = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    m.insert(game.to_string_lossy().to_string(), amxx_ours);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&p, serde_json::to_string_pretty(&m).unwrap_or_default());
}

/// What note_amxx_at_removal kept for this game folder; None when it was never noted (then it can't be
/// told, and the run-time files stay: maybe_yours).
pub fn amxx_at_removal(game: &Path) -> Option<bool> {
    let m: BTreeMap<String, bool> = std::fs::read_to_string(removals_path()).ok().and_then(|t| serde_json::from_str(&t).ok())?;
    m.get(&game.to_string_lossy().to_string()).copied()
}

/// After a full removal: what Loner-Strike (or its plugins) may have written but that can't be told
/// apart from the player's own, left in place, for the removal's summary ("left in place: may be
/// yours"): its plugins' vaults in an AMX Mod X that was there before, Ham Sandwich copies kept aside
/// there, and maps' .res files whose last lines name a radar the auto radar made before it kept
/// the file (autoradar::res_with_its_lines). Paths in the game folder.
pub fn maybe_yours(game: &Path, amxx_ours: bool) -> Vec<String> {
    let mut out = vec![];
    if !amxx_ours {
        // (an AMX Mod X that was there before, or one that can't be told: its run-time files stay)
        for rel in ["addons/amxmodx/data/csstats.dat", "addons/amxmodx/configs/cmdaccess.ini"] {
            if game.join(rel).is_file() {
                out.push(rel.to_string());
            }
        }
        for v in OUR_VAULTS {
            for ext in ["vault", "journal"] {
                let rel = format!("addons/amxmodx/data/vault/{v}.{ext}");
                if game.join(&rel).is_file() {
                    out.push(rel);
                }
            }
        }
        out.extend(ham_copies(game));
    }
    out.extend(maybe_yours_res(game));
    out
}

/// maybe_yours's .res part (a game's own Remove keeps the run-time files on purpose, so it names only these)
pub fn maybe_yours_res(game: &Path) -> Vec<String> {
    crate::tools::autoradar::res_with_its_lines(game)
}

// ---- what Loner-Strike writes into a game while it's used (r63 Windows bench) ---------------------

/// The record's list of paths Loner-Strike wrote into the game while it was used, outside any
/// component's install ("loner_start.cfg", "addons/amxmodx/data/gm_botvoice"): a file, or a folder
/// whose contents its plugins also write as they run. A full uninstall removes each (Record::uninstall);
/// before the list, uninstall.rs's leftovers pass did it from a list of its own (r63 Windows bench:
/// 25,617 such files stayed after the record's own were gone).
pub const OWNED: &str = "owned";

static OWNED_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Counts note_owned's writes, so a record open meanwhile merges the list on disk when it saves
/// (and only then: a setup saves its record often)
static OWNED_NOTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Notes that Loner-Strike wrote `rel` (a file or a folder) into this game, when Loner-Strike is set up
/// there (its record is on disk and readable); otherwise nothing: a game folder without Loner-Strike's
/// record isn't one it set up (a hidden server's, an imported folder), and none is made for it.
pub fn note_owned(game_dir: &Path, rel: &str) {
    let _g = OWNED_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if inside(game_dir, rel).is_none() {
        return;
    }
    // (noted already, the usual case before each game: no need to read the whole record)
    match std::fs::read_to_string(Record::path_in(game_dir)) {
        Err(_) => return,
        Ok(t) if t.contains(&format!("\"{OWNED}\"")) && t.contains(&serde_json::to_string(rel).unwrap_or_default()) => {
            if Record::open(game_dir).owned().iter().any(|o| o == rel) {
                return;
            }
        }
        Ok(_) => {}
    }
    let mut rec = Record::open(game_dir);
    if rec.broken || rec.owned().iter().any(|o| o == rel) {
        return;
    }
    rec.own(rel);
    if rec.save().is_ok() {
        OWNED_NOTES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The record's list of the game's files Loner-Strike wrote over outside a setup (a nav the bots
/// learned over Valve's own, the map rotation the Rotation page wrote), each kept first in
/// backup-originals/: a full removal puts them back (r63d Windows bench: 1.1.0 wrote over 7 of
/// Condition Zero's own navs with nothing kept).
pub const ORIGINALS: &str = "originals";
const ORIGINALS_DIR: &str = "backup-originals";

/// Keeps the file at `rel` as it is now, before Loner-Strike writes over it outside a setup: a full
/// removal puts it back. Once per file (the first original is the one kept), and only in a game
/// Loner-Strike set up (as note_owned); nothing for a file the record already has (its own, or
/// one a setup kept) or one that isn't there (then it's new: note_owned, or note_write).
pub fn note_original(game_dir: &Path, rel: &str) {
    let _g = OWNED_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(full) = inside(game_dir, rel) else { return };
    if !full.is_file() || !Record::path_in(game_dir).is_file() {
        return;
    }
    let mut rec = Record::open(game_dir);
    let mut list = originals_in(&rec.data.extra);
    if rec.broken || rec.ours(rel) || list.iter().any(|o| o == rel) {
        return;
    }
    let to = rec.dir.join(ORIGINALS_DIR).join(rel);
    if to.parent().is_some_and(|d| std::fs::create_dir_all(d).is_err()) || copy2(&full, &to).is_err() {
        return;
    }
    list.push(rel.to_string());
    list.sort();
    rec.data.extra.insert(ORIGINALS.into(), Value::from(list));
    if rec.save().is_ok() {
        OWNED_NOTES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Before Loner-Strike writes `rel` outside a setup: the file there kept (note_original), or, when
/// there's none, the new one noted as Loner-Strike's (note_owned).
pub fn note_write(game_dir: &Path, rel: &str) {
    if inside(game_dir, rel).is_some_and(|p| p.is_file()) {
        note_original(game_dir, rel);
    } else {
        note_owned(game_dir, rel);
    }
}

fn originals_in(extra: &serde_json::Map<String, Value>) -> Vec<String> {
    extra.get(ORIGINALS).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// Takes `rel` off the list (note_owned): the player made the file there their own since (the Radar
/// maker's radar over one the auto radar made), so a removal leaves it.
pub fn forget_owned(game_dir: &Path, rel: &str) {
    let _g = OWNED_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    match std::fs::read_to_string(Record::path_in(game_dir)) {
        Ok(t) if t.contains(&serde_json::to_string(rel).unwrap_or_default()) => {}
        _ => return,
    }
    let mut rec = Record::open(game_dir);
    let list = rec.owned();
    if rec.broken || !list.iter().any(|o| o == rel) {
        return;
    }
    rec.data.extra.insert(OWNED.into(), Value::from(list.into_iter().filter(|o| o != rel).collect::<Vec<_>>()));
    let _ = rec.save();
}

impl Record {
    /// The paths Loner-Strike wrote into the game outside the record's files (OWNED)
    pub fn owned(&self) -> Vec<String> {
        owned_in(&self.data.extra)
    }

    /// Notes `rel` as Loner-Strike's in this record (saved with it)
    pub fn own(&mut self, rel: &str) {
        let mut list = self.owned();
        if !list.iter().any(|o| o == rel) {
            list.push(rel.to_string());
            list.sort();
            self.data.extra.insert(OWNED.into(), Value::from(list));
        }
    }

    /// The list on disk joined with this one's: a writer noted a path (note_owned) after this record
    /// was opened, and this save mustn't drop it.
    fn merge_owned_on_disk(&mut self) {
        let now = OWNED_NOTES.load(std::sync::atomic::Ordering::SeqCst);
        if now == self.notes_seen {
            return;
        }
        self.notes_seen = now;
        let Ok(t) = std::fs::read_to_string(&self.path) else { return };
        let Ok(disk) = serde_json::from_str::<Data>(&t) else { return };
        for rel in owned_in(&disk.extra) {
            self.own(&rel);
        }
        let mut kept = originals_in(&self.data.extra);
        for rel in originals_in(&disk.extra) {
            if !kept.contains(&rel) {
                kept.push(rel);
            }
        }
        if !kept.is_empty() {
            kept.sort();
            self.data.extra.insert(ORIGINALS.into(), Value::from(kept));
        }
    }

    /// Puts back what the ORIGINALS list kept (note_original), over what Loner-Strike wrote there.
    /// The errors, for the files that couldn't be put back (they stay on the list).
    fn put_back_originals(&mut self) -> Vec<String> {
        let mut failed = vec![];
        let mut left = vec![];
        for rel in originals_in(&self.data.extra) {
            let src = self.dir.join(ORIGINALS_DIR).join(&rel);
            let Some(dst) = inside(&self.game, &rel) else { continue };
            if !src.is_file() {
                continue;
            }
            if dst.exists() {
                crate::sys::make_writable(&dst);
            }
            if let Err(e) = copy2(&src, &dst) {
                failed.push(couldnt("put back", &rel, e));
                left.push(rel);
            }
        }
        if left.is_empty() {
            self.data.extra.remove(ORIGINALS);
            let _ = std::fs::remove_dir_all(self.dir.join(ORIGINALS_DIR));
        } else {
            self.data.extra.insert(ORIGINALS.into(), Value::from(left));
        }
        failed
    }

    /// Removes what the OWNED list names: only paths inside the game, and a link as a link (never
    /// what it points to). The errors, for the files that couldn't go.
    fn remove_owned(&mut self) -> Vec<String> {
        let mut failed = vec![];
        let mut left = vec![];
        for rel in self.owned() {
            let Some(p) = inside(&self.game, &rel) else { continue };
            let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
            let r = if meta.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
            match r {
                Ok(()) => {
                    if let Some(d) = p.parent() {
                        prune(d, &self.game);
                    }
                }
                Err(e) => {
                    failed.push(couldnt("remove", &rel, e));
                    left.push(rel);
                }
            }
        }
        if left.is_empty() {
            self.data.extra.remove(OWNED);
        } else {
            self.data.extra.insert(OWNED.into(), Value::from(left));
        }
        failed
    }
}

fn owned_in(extra: &serde_json::Map<String, Value>) -> Vec<String> {
    extra.get(OWNED).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

// ---- files Loner-Strike makes in a game outside the record (U3) ---------------------------------

/// The record's list of the navs and map knowledge files the game had before Loner-Strike
/// ("maps/de_dust2.nav"), taken the first time a game's record is saved.
pub const NAVS_BEFORE: &str = "navs_before";

fn is_nav_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".nav") || n.ends_with(".lsv")
}

/// The navs and map knowledge in the game's maps folder now that aren't Loner-Strike's own (a file
/// the record lists without a backup is one it put there; with one, it replaced the player's).
fn navs_before(game: &Path, files: &BTreeMap<String, FileInfo>) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(game.join("maps"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| format!("maps/{}", e.file_name().to_string_lossy()))
        .filter(|rel| is_nav_file(rel) && files.get(rel).is_none_or(|f| f.backup.is_some()))
        .collect();
    out.sort();
    out
}

/// Whether the game had `rel` (a nav or map knowledge file) before Loner-Strike was set up in it.
/// A record from before the list was kept can't tell: then a file that's there counts as the player's.
pub fn was_there_before(game: &Path, rel: &str) -> bool {
    let rec = Record::open(game);
    match rec.data.extra.get(NAVS_BEFORE).and_then(|v| v.as_array()) {
        Some(list) => list.iter().filter_map(|v| v.as_str()).any(|b| b.eq_ignore_ascii_case(rel)),
        None => inside(game, rel).is_some_and(|p| p.exists()),
    }
}

/// Navs and map knowledge Loner-Strike's bots made in the game (not there before it) for a stock
/// map, or for a map that's gone: removed with Loner-Strike. A downloaded map that stays keeps its
/// own (the download's files are the map store's: gamebanana.rs). Nothing without the list from
/// before (a record from before it was kept): those can't be told apart from the player's.
fn remove_learned(game: &Path, before: Option<&Value>) -> Vec<String> {
    let Some(before) = before.and_then(|v| v.as_array()) else { return vec![] };
    let before: Vec<String> = before.iter().filter_map(|v| v.as_str()).map(|b| b.to_ascii_lowercase()).collect();
    let maps = game.join("maps");
    let mut failed = vec![];
    for e in std::fs::read_dir(&maps).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let rel = format!("maps/{name}");
        if !is_nav_file(&name) || before.contains(&rel.to_ascii_lowercase()) {
            continue;
        }
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name).to_ascii_lowercase();
        let has_map = std::fs::read_dir(&maps).into_iter().flatten().flatten().any(|m| m.file_name().to_string_lossy().eq_ignore_ascii_case(&format!("{stem}.bsp")));
        if has_map && !crate::maps::STOCK_CS.contains(&stem.as_str()) {
            continue;
        }
        if let Err(err) = std::fs::remove_file(e.path()) {
            failed.push(format!("{rel} ({err})"));
        }
    }
    failed
}

/// userconfig.cfg without Loner-Strike's blocks (the overlay key, Play voice, the config builder:
/// every "// >>> Loner-Strike: ... (start)" to its "(end)"); the player's own lines stay. The file
/// goes only if nothing else is left in it.
pub fn clean_userconfig(game: &Path) -> Result<(), String> {
    let path = game.join("userconfig.cfg");
    // (read byte for byte, so a config in any encoding keeps its other lines; one that can't be
    // read is reported, so the removal can be tried again, and never taken as empty)
    let text = match crate::sys::read_latin1(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(couldnt("read", "userconfig.cfg", e)),
    };
    let left = without_our_blocks(&text);
    if left == text {
        return Ok(());
    }
    crate::sys::make_writable(&path);
    let r = if left.trim().is_empty() { std::fs::remove_file(&path) } else { crate::sys::write_latin1_atomic(&path, &left) };
    r.map_err(|e| couldnt("put back", "userconfig.cfg", e))
}

/// `text` with every Loner-Strike block taken out (and the jump throw block's older markers,
/// which didn't follow the shared format).
pub fn without_our_blocks(text: &str) -> String {
    let mut out = text.to_string();
    loop {
        let (next, had) = crate::playvoice::strip_block_of(&out, crate::practice::JT_LEGACY_START, crate::practice::JT_LEGACY_END);
        out = next;
        if !had {
            break;
        }
    }
    loop {
        let Some(start) = out.lines().map(str::trim).find(|l| l.starts_with("// >>> Loner-Strike:") && l.ends_with("(start)")).map(String::from) else { break };
        let end = format!("// <<< Loner-Strike:{}(end)", &start["// >>> Loner-Strike:".len()..start.len() - "(start)".len()]);
        let (next, _) = crate::playvoice::strip_block_of(&out, &start, &end);
        if next == out {
            break;
        }
        out = next;
    }
    out
}

/// Removes empty folders under root (bottom up), and root itself if empty.
pub fn remove_empty(root: &Path) {
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let p = e.path();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                remove_empty(&p);
            }
        }
    }
    let _ = std::fs::remove_dir(root);
}

/// Removes folders we emptied, up to the game folder.
fn prune(d: &Path, stop: &Path) {
    let mut d = d.to_path_buf();
    while d != stop && d.starts_with(stop) {
        if std::fs::remove_dir(&d).is_err() {
            return;
        }
        match d.parent() {
            Some(p) => d = p.to_path_buf(),
            None => return,
        }
    }
}
