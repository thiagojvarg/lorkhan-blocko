use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024; // 10 MB

pub fn open_dialog() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Texto plano", &["txt", "text", "log"])
        .add_filter("Todos los archivos", &["*"])
        .pick_file()
}

pub fn save_dialog(current_path: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new().add_filter("Texto plano", &["txt"]);
    match current_path {
        Some(path) => {
            if let Some(parent) = path.parent() {
                dialog = dialog.set_directory(parent);
            }
            if let Some(name) = path.file_name() {
                dialog = dialog.set_file_name(name.to_string_lossy().as_ref());
            }
        }
        None => {
            dialog = dialog.set_file_name("documento.txt");
        }
    }
    dialog.save_file().map(with_txt_extension)
}

fn with_txt_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() {
        path
    } else {
        path.with_extension("txt")
    }
}

pub fn read_text(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|error| {
        format!(
            "No se pudo abrir «{}»: {}.",
            path.display(),
            describe(error)
        )
    })?;
    if meta.len() > MAX_FILE_SIZE {
        return Err(format!(
            "El archivo «{}» supera el límite de 10 MB ({} MB).",
            path.display(),
            meta.len() / (1024 * 1024)
        ));
    }
    let bytes = fs::read(path).map_err(|error| {
        format!(
            "No se pudo abrir «{}»: {}.",
            path.display(),
            describe(error)
        )
    })?;
    let text = String::from_utf8(bytes).map_err(|_| {
        format!(
            "«{}» no es un archivo de texto UTF-8 válido.",
            path.display()
        )
    })?;
    Ok(text.replace("\r\n", "\n"))
}

pub fn write_text(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| {
        format!(
            "No se pudo guardar «{}»: {}.",
            path.display(),
            describe(error)
        )
    })
}

fn describe(error: std::io::Error) -> &'static str {
    match error.kind() {
        ErrorKind::NotFound => "el archivo o directorio no existe",
        ErrorKind::PermissionDenied => "permiso denegado",
        ErrorKind::AlreadyExists => "el archivo ya existe",
        ErrorKind::InvalidData => "los datos no son válidos",
        ErrorKind::WriteZero => "disco lleno",
        ErrorKind::Interrupted => "la operación fue interrumpida",
        ErrorKind::OutOfMemory => "no hay memoria disponible",
        _ => "error de entrada y salida",
    }
}

const RECENTS_LIMIT: usize = 8;

fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir).join("lorkhan-blocko"));
    }
    if let Some(dir) = std::env::var_os("APPDATA")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir).join("Lorkhan Blocko"));
    }
    let home = std::env::var_os("HOME").filter(|home| !home.is_empty())?;
    Some(PathBuf::from(home).join(".local/share/lorkhan-blocko"))
}

fn recents_file() -> Option<PathBuf> {
    Some(data_dir()?.join("recents.txt"))
}

pub fn recent_files() -> Vec<PathBuf> {
    match recents_file() {
        Some(file) => load_recents(&file),
        None => Vec::new(),
    }
}

pub fn remember_recent(path: &Path) {
    if let Some(file) = recents_file() {
        remember_recent_in(&file, path);
    }
}

fn load_recents(file: &Path) -> Vec<PathBuf> {
    fs::read_to_string(file)
        .map(|text| {
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .map(PathBuf::from)
                .filter(|path| path.exists())
                .take(RECENTS_LIMIT)
                .collect()
        })
        .unwrap_or_default()
}

fn remember_recent_in(file: &Path, path: &Path) {
    let mut list = load_recents(file);
    list.retain(|entry| entry != path);
    list.insert(0, path.to_path_buf());
    list.truncate(RECENTS_LIMIT);
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).ok();
    }
    let text = list
        .iter()
        .map(|entry| entry.to_string_lossy())
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(file, text).ok();
}

fn theme_file() -> Option<PathBuf> {
    Some(data_dir()?.join("theme.txt"))
}

pub fn load_theme() -> Option<bool> {
    let file = theme_file()?;
    fs::read_to_string(file).ok().and_then(|text| {
        let t = text.trim();
        if t == "dark" {
            Some(true)
        } else if t == "light" {
            Some(false)
        } else {
            None
        }
    })
}

pub fn save_theme(dark: bool) {
    if let Some(file) = theme_file() {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir).ok();
        }
        fs::write(file, if dark { "dark" } else { "light" }).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::{load_recents, read_text, remember_recent_in, with_txt_extension, write_text};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_dir() -> PathBuf {
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "lorkhan-blocko-test-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("crear directorio temporal");
        dir
    }

    #[test]
    fn escribir_y_leer_conserva_el_contenido() {
        let dir = temp_dir();
        let path = dir.join("nota.txt");
        write_text(&path, "El niño comió una manzana.\nSegunda línea.").unwrap();
        let read = read_text(&path).unwrap();
        assert_eq!(read, "El niño comió una manzana.\nSegunda línea.");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn leer_archivo_inexistente_da_error_claro() {
        let dir = temp_dir();
        let error = read_text(&dir.join("no-existe.txt")).unwrap_err();
        assert!(error.contains("no-existe.txt"));
        assert!(error.contains("no existe"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn leer_archivo_invalido_da_error_de_codificacion() {
        let dir = temp_dir();
        let path = dir.join("binario.txt");
        fs::write(&path, [0xFF, 0xFE, 0x00, 0x80]).unwrap();
        let error = read_text(&path).unwrap_err();
        assert!(error.contains("UTF-8"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn escribir_en_directorio_inexistente_da_error() {
        let dir = temp_dir();
        let path = dir.join("carpeta-faltante").join("nota.txt");
        let error = write_text(&path, "contenido").unwrap_err();
        assert!(error.contains("no existe"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn guardar_sin_extension_agrega_txt() {
        assert_eq!(
            with_txt_extension(PathBuf::from("/notas/mercado")),
            PathBuf::from("/notas/mercado.txt")
        );
        assert_eq!(
            with_txt_extension(PathBuf::from("/notas/mercado.md")),
            PathBuf::from("/notas/mercado.md")
        );
    }

    #[test]
    fn recientes_se_ordenan_y_deduplican() {
        let dir = temp_dir();
        let recents = dir.join("recents.txt");
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        write_text(&a, "a").unwrap();
        write_text(&b, "b").unwrap();
        remember_recent_in(&recents, &a);
        remember_recent_in(&recents, &b);
        remember_recent_in(&recents, &a);
        assert_eq!(load_recents(&recents), vec![a, b]);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn recientes_limitan_a_ocho() {
        let dir = temp_dir();
        let recents = dir.join("recents.txt");
        let mut paths = Vec::new();
        for index in 0..10 {
            let path = dir.join(format!("n{index}.txt"));
            write_text(&path, "x").unwrap();
            paths.push(path);
        }
        for path in &paths {
            remember_recent_in(&recents, path);
        }
        let list = load_recents(&recents);
        assert_eq!(list.len(), 8);
        assert_eq!(list[0], paths[9]);
        assert_eq!(list[7], paths[2]);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn recientes_faltantes_o_inexistentes_se_descartan() {
        let dir = temp_dir();
        assert!(load_recents(&dir.join("inexistente.txt")).is_empty());
        let recents = dir.join("recents.txt");
        remember_recent_in(&recents, &dir.join("borrado.txt"));
        assert!(load_recents(&recents).is_empty());
        fs::remove_dir_all(&dir).ok();
    }
}
