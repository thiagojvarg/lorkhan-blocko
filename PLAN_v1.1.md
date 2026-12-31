# Plan v1.1 - Mejoras de UX y funcionalidad

## Objetivo
Pulir la app para uso diario real, corrigiendo fricciones detectadas y añadiendo features esperadas en un editor 2024.

---

## P0 - Fixes críticos (breaking UX)

| # | Feature | Archivos | Esfuerzo |
|---|---------|----------|----------|
| 1 | **Quitar botón "Guardar" duplicado** (top-bar suelto, dejar solo en menú Archivo) | `app.rs` | 5 min |
| 2 | **Buscar (Ctrl+F) / Reemplazar (Ctrl+H)** | `app.rs`, nuevo `search.rs` | Medio |
| 3 | **Ir a línea (Ctrl+G)** | `app.rs`, `editor()` | Bajo |
| 4 | **Zoom texto (Ctrl+Wheel / Ctrl++ / Ctrl+-)** | `app.rs`, `theme.rs` | Bajo |
| 5 | **Drag & drop archivo .txt a ventana** | `app.rs` (handle `dropped_files`) | Bajo |
| 6 | **Normalizar line endings (`\r\n` → `\n` al cargar/pegar)** | `file_operations.rs`, `document.rs` | Bajo |

---

## P1 - Calidad de vida

| # | Feature | Archivos | Esfuerzo |
|---|---------|----------|----------|
| 7 | **Límite tamaño archivo (ej. 10MB) + aviso** | `file_operations.rs`, `app.rs` | Bajo |
| 8 | **Atajo toggle tema (Ctrl+Shift+T)** | `app.rs` | 5 min |
| 9 | **Scrollbar custom (visible, contraste)** | `app.rs` (`Visuals::scroll`) | Bajo |
| 10 | **Focus ring visible (ya parcialmente en P0, verificar)** | `app.rs` | - |
| 11 | **Título ventana: mostrar línea/columna en bottom-bar** | `app.rs`, `document.rs` | Bajo |

---

## P2 - Robustez

| # | Feature | Archivos | Esfuerzo |
|---|---------|----------|----------|
| 12 | **Fix undo tras "Guardar como" (limpiar undo_stack o checkpoint)** | `document.rs` | Medio |
| 13 | **Detección modificación externa (mtime changed → confirmar)** | `app.rs`, `document.rs` | Medio |
| 14 | **Soporte BOM UTF-8 al leer** | `file_operations.rs` | Bajo |
| 15 | **Mensaje "Disco lleno" específico (ErrorKind::WriteZero)** | `file_operations.rs` | 5 min |
| 16 | **Multi-instancia warning (lock file simple)** | `file_operations.rs`, `app.rs` | Medio |

---

## P3 - Arquitectura (tech debt)

| # | Feature | Archivos | Esfuerzo |
|---|---------|----------|----------|
| 17 | **Split `app.rs` (1093 líneas) → módulos:** `theme.rs`, `ui_components.rs`, `welcome.rs`, `dialogs.rs`, `shortcuts.rs`, `window.rs` | Nuevo estructura `src/` | Alto |
| 18 | **`theme::install` no aplicar visuals de ambos temas al inicio** | `theme.rs` | Bajo |

---

## Orden sugerido de implementación

### Sprint 1 (1-2 días)
1. Quitar botón Guardar duplicado
2. Atajo toggle tema (Ctrl+Shift+T)
3. Drag & drop
4. Normalizar `\r\n`
5. Mensaje "Disco lleno"
6. Límite 10MB + aviso

### Sprint 2 (2-3 días)
7. Buscar/Reemplazar (Ctrl+F / Ctrl+H)
8. Ir a línea (Ctrl+G)
9. Zoom texto (Ctrl+Wheel / Ctrl++ / Ctrl+-)
10. Scrollbar custom

### Sprint 3 (1-2 días)
11. Fix undo tras "Guardar como"
12. Detección modificación externa
13. Soporte BOM UTF-8
14. Línea/columna en bottom-bar

### Sprint 4 (opcional, prep v1.2)
15. Split `app.rs` en módulos
16. Multi-instancia warning

---

## Notas de diseño

- **Buscar/Reemplazar**: Modal no-intrusiva, navega con Enter/Shift+Enter, resalta matches en editor.
- **Zoom**: Guardar preferencia en `theme.txt` o archivo separado (`zoom.txt`).
- **Ir a línea**: Input numérico, valida rango, scroll + cursor.
- **Drag & drop**: `ctx.input().raw.dropped_files` → tomar primer `.txt`, cargar.

---

## Criterios de done v1.1

- [ ] Sin botones duplicados
- [ ] Buscar/Reemplazar funcional
- [ ] Ir a línea funcional
- [ ] Zoom funcional + persistente
- [ ] Drag & drop funcional
- [ ] Line endings normalizados
- [ ] Límite tamaño + aviso
- [ ] Atajo toggle tema
- [ ] Scrollbar visible
- [ ] Mensajes de error específicos
- [ ] Tests nuevos pasan
- [ ] Build release OK
- [ ] Release v1.1 taggeada