use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
    let bytes = fs::read(path).map_err(|error| {
        format!(
            "No se pudo abrir «{}»: {}.",
            path.display(),
            describe(error)
        )
    })?;
    String::from_utf8(bytes).map_err(|_| {
        format!(
            "«{}» no es un archivo de texto UTF-8 válido.",
            path.display()
        )
    })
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
        ErrorKind::WriteZero => "no se pudo escribir el contenido",
        ErrorKind::Interrupted => "la operación fue interrumpida",
        ErrorKind::OutOfMemory => "no hay memoria disponible",
        _ => "error de entrada y salida",
    }
}

#[cfg(test)]
mod tests {
    use super::{read_text, with_txt_extension, write_text};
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
}
