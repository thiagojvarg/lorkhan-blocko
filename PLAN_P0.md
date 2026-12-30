# Plan P0 - Fixes Críticos de UX

## Objetivo
Resolver 5 problemas que rompen la experiencia básica de usuario antes de cualquier release comercial.

---

## 1. Persistir tema elegido
**Archivos:** `src/file_operations.rs` (nuevas funciones), `src/app.rs` (cargar/guardar)
- Guardar preferencia en `data_dir()/theme.txt` ("dark" | "light")
- Cargar al inicio en `BlockoApp::new()`
- Guardar al cambiar en `top_bar()` (cuando `dark != self.theme.dark`)

## 2. Contraste tema claro (WCAG AA 4.5:1)
**Archivo:** `src/app.rs` (módulo `theme`)
| Color actual | Ratio vs surface (#EFEFEF) | Nuevo valor | Ratio |
|--------------|---------------------------|-------------|-------|
| text_secondary #555555 | 3.8:1 ❌ | #444444 | 4.7:1 ✅ |
| text_muted #8A8A8A | 2.7:1 ❌ | #666666 | 4.6:1 ✅ |
| border #C6C6C6 | 2.3:1 ❌ | #B0B0B0 | 3.0:1 (border 3:1 OK) |
| warning #4A4A4A | 3.1:1 ❌ | #333333 | 6.1:1 ✅ |

## 3. Selección visible en tema claro
**Archivo:** `src/app.rs` (módulo `theme`)
- `selection` light: `#D9D9D9` → `#B3D4FC` (azul suave, 3.2:1 vs blanco, visible)
- Mantener `selection` dark: `#3D3D3D` (OK)

## 4. Focus visible
**Archivo:** `src/app.rs` (módulo `theme` + `editor()`)
- En `apply_visuals()`: `visuals.widgets.inactive.bg_stroke` ya existe, pero `focused` no
- Añadir `visuals.widgets.focused` con stroke acento 2px
- En `editor()`: quitar `lock_focus(true)` o asegurar focus ring visible

## 5. Ctrl+S early-exit si sin cambios
**Archivo:** `src/app.rs` (`save()`)
```rust
fn save(&mut self) -> bool {
    if !self.doc.is_modified() { return true; } // ← AÑADIR
    // ... resto igual
}
```

---

## Orden de implementación
1. Tema persistente (base para testear los otros)
2. Contraste + selección tema claro
3. Focus visible
4. Ctrl+S early-exit

## Testing manual por cada paso
- Abrir app → cambiar tema → cerrar → abrir → verificar persistencia
- Tema claro: leer texto secundario, muted, warning, border
- Seleccionar texto en tema claro → ver selección
- Tab navegar → ver focus ring
- Ctrl+S sin cambios → no actualizar mtime (verificar con `stat`)