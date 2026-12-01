use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::word_counter::count_words;

const HISTORY_LIMIT: usize = 100;
const COALESCE_WINDOW: Duration = Duration::from_millis(700);

pub struct Document {
    path: Option<PathBuf>,
    text: String,
    saved_text: String,
    word_count: usize,
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    last_edit: Option<Instant>,
    coalesce_next: bool,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    pub fn new() -> Self {
        Self {
            path: None,
            text: String::new(),
            saved_text: String::new(),
            word_count: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit: None,
            coalesce_next: false,
        }
    }

    pub fn from_file(path: PathBuf, text: String) -> Self {
        let word_count = count_words(&text);
        Self {
            path: Some(path),
            saved_text: text.clone(),
            text,
            word_count,
            ..Self::new()
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn apply_edit(&mut self, buffer: &str) {
        if buffer == self.text {
            return;
        }
        let typing = buffer.len().abs_diff(self.text.len()) == 1;
        let coalesce = self.coalesce_next
            && typing
            && self
                .last_edit
                .is_some_and(|instant| instant.elapsed() < COALESCE_WINDOW);
        if !coalesce {
            self.push_undo(self.text.clone());
        }
        self.redo_stack.clear();
        self.text.clear();
        self.text.push_str(buffer);
        self.word_count = count_words(&self.text);
        self.last_edit = Some(Instant::now());
        self.coalesce_next = true;
    }

    fn push_undo(&mut self, state: String) {
        self.undo_stack.push(state);
        if self.undo_stack.len() > HISTORY_LIMIT {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self) -> bool {
        if let Some(previous) = self.undo_stack.pop() {
            let current = std::mem::replace(&mut self.text, previous);
            self.redo_stack.push(current);
            self.word_count = count_words(&self.text);
            self.last_edit = None;
            self.coalesce_next = false;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            let current = std::mem::replace(&mut self.text, next);
            self.undo_stack.push(current);
            self.word_count = count_words(&self.text);
            self.last_edit = None;
            self.coalesce_next = false;
            true
        } else {
            false
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn is_modified(&self) -> bool {
        self.text != self.saved_text
    }

    pub fn word_count(&self) -> usize {
        self.word_count
    }

    pub fn title(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| String::from("Sin título"))
    }

    pub fn mark_saved(&mut self) {
        self.saved_text.clear();
        self.saved_text.push_str(&self.text);
    }

    pub fn set_path(&mut self, path: PathBuf) {
        self.path = Some(path);
    }

    pub fn load(&mut self, path: PathBuf, text: String) {
        *self = Self::from_file(path, text);
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::Document;

    fn document_with(text: &str) -> Document {
        let mut document = Document::new();
        document.apply_edit(text);
        document
    }

    #[test]
    fn documento_nuevo_esta_limpio() {
        let document = Document::new();
        assert!(!document.is_modified());
        assert_eq!(document.text(), "");
        assert_eq!(document.word_count(), 0);
        assert_eq!(document.title(), "Sin título");
    }

    #[test]
    fn editar_marca_como_modificado() {
        let mut document = Document::new();
        document.apply_edit("hola");
        assert!(document.is_modified());
        assert_eq!(document.word_count(), 1);
    }

    #[test]
    fn guardar_y_volver_al_estado_original_quita_la_marca() {
        let mut document = Document::new();
        document.apply_edit("hola");
        document.mark_saved();
        assert!(!document.is_modified());
        document.apply_edit("hola mundo");
        assert!(document.is_modified());
        document.undo();
        assert!(!document.is_modified());
    }

    #[test]
    fn deshacer_y_rehacer() {
        let mut document = document_with("uno dos");
        document.apply_edit("uno dos tres");
        assert!(document.undo());
        assert_eq!(document.text(), "uno dos");
        assert_eq!(document.word_count(), 2);
        assert!(document.redo());
        assert_eq!(document.text(), "uno dos tres");
        assert_eq!(document.word_count(), 3);
    }

    #[test]
    fn sin_historial_no_hay_deshacer() {
        let mut document = Document::new();
        assert!(!document.can_undo());
        assert!(!document.undo());
        assert!(!document.redo());
    }

    #[test]
    fn ediciones_rapidas_se_unifican_en_un_paso() {
        let mut document = Document::new();
        document.apply_edit("a");
        document.apply_edit("ab");
        document.apply_edit("abc");
        assert!(document.undo());
        assert_eq!(document.text(), "");
        assert!(!document.can_undo());
    }

    #[test]
    fn rehacer_se_descarta_con_una_edicion_nueva() {
        let mut document = document_with("uno");
        document.apply_edit("uno dos");
        document.undo();
        assert!(document.can_redo());
        document.apply_edit("uno tres");
        assert!(!document.can_redo());
        assert_eq!(document.text(), "uno tres");
    }

    #[test]
    fn deshacer_hasta_el_vacio_y_rehacer_completo() {
        let mut document = Document::new();
        document.apply_edit("uno");
        document.apply_edit("uno dos");
        assert!(document.undo());
        assert_eq!(document.text(), "uno");
        assert!(document.undo());
        assert_eq!(document.text(), "");
        assert!(document.redo());
        assert_eq!(document.text(), "uno");
        assert!(document.redo());
        assert_eq!(document.text(), "uno dos");
    }

    #[test]
    fn el_historial_tiene_limite() {
        let mut document = Document::new();
        for index in 0..120 {
            document.apply_edit(&format!("texto número {index} con contenido"));
        }
        let mut steps = 0;
        while document.undo() {
            steps += 1;
        }
        assert_eq!(steps, 100);
    }

    #[test]
    fn titulo_con_archivo() {
        let mut document = Document::new();
        document.set_path(std::path::PathBuf::from("/notas/mercado.txt"));
        assert_eq!(document.title(), "mercado.txt");
        assert_eq!(
            document.path(),
            Some(std::path::Path::new("/notas/mercado.txt"))
        );
    }

    #[test]
    fn cargar_archivo_no_esta_modificado() {
        let mut document = Document::new();
        document.load(std::path::PathBuf::from("a.txt"), String::from("uno dos"));
        assert!(!document.is_modified());
        assert_eq!(document.word_count(), 2);
        assert_eq!(document.title(), "a.txt");
    }

    #[test]
    fn reset_deja_el_documento_como_nuevo() {
        let mut document = document_with("uno dos");
        document.reset();
        assert_eq!(document.text(), "");
        assert!(!document.is_modified());
        assert!(!document.can_undo());
        assert_eq!(document.title(), "Sin título");
    }
}
