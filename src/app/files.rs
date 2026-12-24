//! Files: the system's open and save dialogs, opening a drawing whatever its format, and handing
//! one to SolidWork.

use super::*;
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickMode {
    Open,
    Save,
    Folder,
}

/// What SolidDraw opens. (`draft` reads DXF and SVG itself; a DWG goes through a converter.)
pub const OPEN_EXT: &[&str] = &["dxf", "dwg", "svg"];

/// "In SolidWork öffnen" goes through macOS, which finds the program by its id.
pub const SOLIDWORK_LINK: bool = cfg!(target_os = "macos");
const SOLIDWORK_ID: &str = "io.github.dwi-inc.solidwork";

fn ext_of(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// The Documents folder, else the home folder.
pub fn default_dir() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    let docs = home.join("Documents");
    if docs.is_dir() { docs } else { home }
}

/// `p` with the first of `exts` added when it ends in none of them.
fn with_ext(p: PathBuf, exts: &[&str]) -> PathBuf {
    if exts.is_empty() || exts.contains(&ext_of(&p).as_str()) {
        return p;
    }
    let mut s = p.into_os_string();
    s.push(".");
    s.push(exts[0]);
    s.into()
}

impl App {
    /// Asks for a file or folder with the system's dialog, then runs `then` with it (nothing on
    /// Abbrechen). `exts` without dots (empty: any file); `name`: proposed file name.
    pub fn pick(&mut self, mode: PickMode, title: &str, label: &str, exts: &[&str], dir: Option<PathBuf>, name: &str, then: impl FnOnce(&mut App, PathBuf) + 'static) {
        let dir = dir.filter(|d| d.is_dir()).unwrap_or_else(default_dir);
        let mut d = rfd::FileDialog::new().set_title(title).set_directory(dir);
        if !exts.is_empty() {
            d = d.add_filter(label, exts);
        }
        if !name.is_empty() {
            d = d.set_file_name(name);
        }
        let hit = match mode {
            PickMode::Open => d.pick_file(),
            PickMode::Save => d.save_file().and_then(|p| {
                let q = with_ext(p.clone(), exts);
                // the dialog asked about replacing the name as typed, not the completed one
                let replace = q == p || !q.exists() || {
                    let text = format!("{} ist schon vorhanden. Ersetzen?", q.file_name().unwrap_or_default().to_string_lossy());
                    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title(title).set_description(text).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes
                };
                replace.then_some(q)
            }),
            PickMode::Folder => d.pick_folder(),
        };
        if let Some(p) = hit {
            then(self, p);
        }
    }

    /// Opens a drawing, after asking about unsaved changes of the one on screen.
    pub fn open_file(&mut self, p: &Path) {
        let ext = ext_of(p);
        if !p.is_file() {
            self.recent.retain(|r| r != p);
            self.say(format!("Datei nicht gefunden: {}", p.display()), MsgKind::Error);
        } else if !OPEN_EXT.contains(&ext.as_str()) {
            self.say(format!("{} kann nicht geöffnet werden: SolidDraw öffnet DXF, DWG und SVG.", p.file_name().unwrap_or_default().to_string_lossy()), MsgKind::Error);
        } else {
            let p = p.to_path_buf();
            self.d2_discard_then(move |app| app.open_now(&p));
        }
    }

    fn open_now(&mut self, p: &Path) {
        if ext_of(p) != "dwg" {
            if self.d2_load(p) {
                self.add_recent(p);
            }
            return;
        }
        match dwg_to_dxf(p) {
            Ok(dxf) => {
                if self.d2_load(&dxf) {
                    // a converted copy: saving asks for a file instead of writing into the temporary one
                    self.d2.path = None;
                    self.add_recent(p);
                }
                if let Some(d) = dxf.parent() {
                    let _ = std::fs::remove_dir_all(d);
                }
            }
            Err(e) => self.say(e, MsgKind::Error),
        }
    }
}

/// Converts a DWG file with a converter installed on this computer; the DXF is alone in a new
/// temporary folder.
fn dwg_to_dxf(path: &Path) -> Result<PathBuf, String> {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("soliddraw-dwg-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let out = tmp.join(path.with_extension("dxf").file_name().unwrap_or_default());
    // LibreDWG (brew install libredwg)
    for exe in ["dwg2dxf", "/opt/homebrew/bin/dwg2dxf", "/usr/local/bin/dwg2dxf"] {
        if Command::new(exe).arg("-y").arg("-o").arg(&out).arg(path).status().is_ok() && out.is_file() {
            return Ok(out);
        }
    }
    // ODA File Converter (free download from the Open Design Alliance)
    for exe in ["/Applications/ODAFileConverter.app/Contents/MacOS/ODAFileConverter", "ODAFileConverter"] {
        let src = path.parent().unwrap_or(Path::new("."));
        if Command::new(exe).arg(src).arg(&tmp).args(["ACAD2018", "DXF", "0", "1"]).arg(path.file_name().unwrap_or_default()).status().is_ok() && out.is_file() {
            return Ok(out);
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    Err("DWG-Dateien brauchen einen Konverter: LibreDWG (dwg2dxf) oder den kostenlosen ODA File Converter installieren – oder die Zeichnung in AutoCAD als DXF speichern.".into())
}

/// Opens `p` in SolidWork, if that is installed on this Mac.
pub fn open_in_solidwork(p: &Path) -> Result<(), String> {
    if !SOLIDWORK_LINK {
        return Err("„In SolidWork öffnen“ gibt es nur unter macOS.".into());
    }
    match Command::new("/usr/bin/open").arg("-b").arg(SOLIDWORK_ID).arg(p).output() {
        Ok(o) if o.status.success() => Ok(()),
        Ok(_) => Err("SolidWork ist auf diesem Mac nicht installiert.".into()),
        Err(e) => Err(format!("SolidWork konnte nicht gestartet werden: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_extension_is_added() {
        assert_eq!(with_ext("/a/plan".into(), &["dxf"]), PathBuf::from("/a/plan.dxf"));
        assert_eq!(with_ext("/a/plan.DXF".into(), &["dxf"]), PathBuf::from("/a/plan.DXF"));
        // a dot in the name is not an extension
        assert_eq!(with_ext("/a/plan v1.2".into(), &["dxf"]), PathBuf::from("/a/plan v1.2.dxf"));
        assert_eq!(with_ext("/a/x".into(), &[]), PathBuf::from("/a/x"));
    }
}
