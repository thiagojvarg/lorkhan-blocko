# Lorkhan Blocko

Editor de texto plano, pequeño, rápido y eficiente, del ecosistema Lorkhan.

Su propósito es ofrecer una herramienta sencilla para tomar notas, escribir ideas, redactar textos breves y almacenar información sin distracciones ni funciones innecesarias.

**Lorkhan Blocko: escribir, guardar y continuar.**

## Características

- Crear, abrir y guardar documentos de texto plano (`.txt`, UTF-8).
- Guardar como, con selección de nombre y ubicación.
- Edición libre con selección, copiar, cortar y pegar.
- Deshacer y rehacer.
- Contador de palabras actualizado mientras se escribe.
- Detección de cambios sin guardar y avisos antes de cerrar o reemplazar un documento.
- Gestión explícita de errores de lectura y escritura.
- Temas claro y oscuro.
- Funciona sin conexión a Internet, sin cuentas y sin telemetría.

## Atajos de teclado

| Atajo | Acción |
|---|---|
| Ctrl + N | Nuevo documento |
| Ctrl + O | Abrir documento |
| Ctrl + S | Guardar |
| Ctrl + Shift + S | Guardar como |
| Ctrl + Z | Deshacer |
| Ctrl + Y | Rehacer |

## Compilación

Requisitos: [Rust](https://rustup.rs/) (edition 2024, Rust 1.85 o superior).

```sh
cargo build --release
```

El ejecutable queda en `target/release/lorkhan-blocko`.

### Windows

Con el toolchain `x86_64-pc-windows-gnu` y MinGW-w64 instalados:

```sh
cargo build --release --target x86_64-pc-windows-gnu
```

El ejecutable portátil queda en `target/x86_64-pc-windows-gnu/release/lorkhan-blocko.exe`.

## Distribución

- **Linux:** ejecutable nativo y paquete `.deb` (generable con [`cargo-deb`](https://crates.io/crates/cargo-deb) mediante `cargo deb`).
- **Windows:** ejecutable portátil `.exe`, sin necesidad de instalar entornos de desarrollo.

## Estructura del proyecto

```text
lorkhan-blocko/
├── Cargo.toml
├── src/
│   ├── main.rs            # Inicialización y configuración de la ventana
│   ├── app.rs             # Interfaz, atajos, diálogos y temas
│   ├── document.rs        # Estado del documento y deshacer/rehacer
│   ├── file_operations.rs # Apertura, guardado y diálogos de archivo
│   └── word_counter.rs    # Contador de palabras
└── assets/                # Recursos gráficos
```

El diseño de la interfaz sigue la skill `Lorkhan Style/` incluida en este repositorio, y las especificaciones del producto están en `writing-block.md`.

## Privacidad

- Funciona completamente en local.
- No establece conexiones de red ni incorpora telemetría.
- No requiere cuentas ni servicios externos.
- No modifica archivos sin autorización explícita del usuario.

## Tecnologías

- [Rust](https://www.rust-lang.org/)
- [egui](https://github.com/emilk/egui) / [eframe](https://crates.io/crates/eframe) (interfaz gráfica)
- [rfd](https://crates.io/crates/rfd) (diálogos de archivos)

---

**Lorkhan Blocko** — parte del ecosistema Lorkhan. Desarrollado por Thiago Joel Velozo.
