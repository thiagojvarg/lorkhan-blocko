# Lorkhan Blocko
### Plan de desarrollo y especificaciones técnicas

**Proyecto:** Lorkhan Blocko  
**Categoría:** Productividad / Bloc de notas  
**Versión inicial:** 1.0.0  
**Estado:** Planificación  
**Desarrollador:** Thiago Joel Velozo  
**Ecosistema:** Lorkhan

---

# 1. Concepto general

Lorkhan Blocko será un editor de texto plano, pequeño, rápido y eficiente, diseñado para crear, modificar y guardar documentos de texto.

Su propósito es ofrecer una herramienta sencilla para tomar notas, escribir ideas, redactar textos breves y almacenar información sin distracciones ni funciones innecesarias.

Blocko no pretende competir con procesadores de texto ni editores especializados. Su filosofía es reducir la herramienta a lo verdaderamente esencial.

**Principio fundamental: abrir, escribir, guardar y continuar.**

La aplicación deberá priorizar el rendimiento, la simplicidad, la confiabilidad y la privacidad.

# 2. Objetivos del proyecto

- Desarrollar una aplicación de escritorio ligera.
- Conseguir un inicio rápido y un consumo reducido de recursos.
- Incorporar una interfaz moderna y coherente con la identidad de Lorkhan.
- Garantizar compatibilidad con Linux y Windows.
- Permitir trabajar completamente sin conexión a Internet.
- Evitar cuentas, sincronización obligatoria y servicios externos.
- Facilitar la distribución mediante ejecutables y paquetes independientes.
- Mantener una arquitectura sencilla y fácil de mantener.

# 3. Tecnologías seleccionadas

Se utilizará Rust como lenguaje principal.

| Componente | Tecnología |
|---|---|
| Lenguaje | Rust |
| Interfaz gráfica | egui |
| Aplicación de escritorio | eframe |
| Diálogos de archivos | rfd |
| Lectura y escritura | std::fs |
| Codificación | UTF-8 |
| Gestión de dependencias | Cargo |
| Compilación | Rust/Cargo |

### 3.1. Justificación tecnológica

Rust se selecciona por su rendimiento, seguridad de memoria y posibilidad de generar ejecutables nativos.

egui proporciona una solución gráfica multiplataforma sin necesidad de incorporar un navegador integrado.

eframe permitirá gestionar la aplicación de escritorio, mientras que rfd se utilizará para los diálogos de selección de archivos.

Se evitarán dependencias innecesarias y frameworks de gran tamaño que no aporten beneficios concretos al proyecto.

### 3.2. Plataformas objetivo

- Linux.
- Windows.

La aplicación deberá poder compilarse y ejecutarse en ambos sistemas operativos.

# 4. Funcionalidades de la versión 1.0.0

## 4.1. Edición de texto

El editor deberá permitir:

- Crear documentos nuevos.
- Escribir y editar texto libremente.
- Trabajar con múltiples líneas.
- Seleccionar texto.
- Copiar, cortar y pegar.
- Deshacer y rehacer modificaciones.
- Desplazarse cómodamente por documentos extensos.

El área de escritura deberá constituir el elemento central de la aplicación.

## 4.2. Gestión de archivos

La aplicación deberá incorporar:

- Abrir archivos `.txt`.
- Guardar documentos.
- Guardar como, permitiendo seleccionar nombre y ubicación.
- Crear documentos nuevos.
- Detectar modificaciones no guardadas.
- Advertir antes de cerrar un documento que tenga cambios pendientes.
- Gestionar correctamente errores de lectura y escritura.

Los documentos se almacenarán como archivos de texto plano, sin formatos propietarios.

La aplicación no deberá sobrescribir documentos silenciosamente cuando exista riesgo de pérdida de información.

## 4.3. Contador de palabras

Se incorporará un contador automático y discreto.

Características:

- Mostrar la cantidad de palabras del documento.
- Actualizarse mientras se escribe.
- Contabilizar correctamente palabras separadas por espacios en blanco y saltos de línea.
- Mantener un comportamiento consistente con textos en español.

El contador deberá ser ligero y no interferir con la escritura.

## 4.4. Atajos de teclado

Se contemplan los siguientes atajos:

| Atajo | Acción |
|---|---|
| Ctrl + N | Nuevo documento |
| Ctrl + O | Abrir documento |
| Ctrl + S | Guardar |
| Ctrl + Shift + S | Guardar como |
| Ctrl + Z | Deshacer |
| Ctrl + Y | Rehacer |

Se deberá respetar el comportamiento habitual de los atajos en ambos sistemas operativos.

# 5. Interfaz y diseño visual

Esta sección contiene una instrucción obligatoria para el agente de desarrollo.

## 5.1. Uso obligatorio de la skill de diseño

El diseño de Lorkhan Blocko deberá desarrollarse siguiendo estrictamente la skill de diseño que estará disponible dentro de la carpeta del proyecto.

Antes de implementar cualquier componente visual, el agente deberá:

1. Localizar la skill de diseño dentro del directorio del proyecto.
2. Leer y comprender sus instrucciones completas.
3. Identificar sus directrices de identidad visual, composición, tipografía, colores, espaciado y componentes.
4. Aplicar sus criterios durante todo el desarrollo de la interfaz.
5. Mantener coherencia con la identidad visual general del ecosistema Lorkhan.

**La skill será la fuente de autoridad para todas las decisiones de diseño de la interfaz.**

No se deberá sustituir por criterios visuales genéricos, plantillas predeterminadas ni decisiones de diseño improvisadas.

En caso de que la skill no esté disponible o no pueda leerse, el agente deberá informar el inconveniente antes de desarrollar una interfaz alternativa.

No deberá inventar una identidad visual provisional.

## 5.2. Distribución funcional

Independientemente de las decisiones estéticas establecidas por la skill, la aplicación deberá disponer de:

- Una barra superior para la gestión del documento.
- Un área central amplia destinada a la escritura.
- Una barra inferior con el contador de palabras y el estado del documento.

La interfaz deberá facilitar el acceso a las funciones esenciales sin saturar el espacio de trabajo.

## 5.3. Experiencia de usuario

Se priorizarán:

- Rapidez de acceso a las funciones.
- Legibilidad del contenido.
- Ausencia de elementos distractores.
- Facilidad de uso.
- Consistencia visual.
- Comportamiento predecible.

Se contemplarán temas claro y oscuro, siguiendo los lineamientos de la skill de diseño.

No se agregarán elementos visuales o funcionales que no tengan una utilidad concreta.

# 6. Arquitectura del proyecto

Se propone una estructura modular y reducida.

```text
lorkhan-blocko/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── document.rs
│   ├── file_operations.rs
│   └── word_counter.rs
│
├── assets/
│   └── (recursos gráficos necesarios)
│
└── ...
```

### Responsabilidades

**main.rs**
- Inicialización de la aplicación.
- Configuración de la ventana.
- Lanzamiento del entorno gráfico.

**app.rs**
- Gestión general de la aplicación.
- Construcción de la interfaz.
- Gestión de las interacciones y atajos.

**document.rs**
- Estado del documento.
- Contenido del texto.
- Detección de modificaciones.
- Gestión del historial de edición cuando corresponda.

**file_operations.rs**
- Apertura de archivos.
- Lectura y escritura.
- Guardado y guardado como.
- Gestión de errores.

**word_counter.rs**
- Cálculo del número de palabras.
- Actualización del contador.

La arquitectura deberá mantenerse simple. No se incorporarán capas, abstracciones o módulos innecesarios para una aplicación de estas dimensiones.

# 7. Seguridad, privacidad y confiabilidad

Blocko deberá funcionar de manera completamente local.

Se establecen los siguientes requisitos:

- No recopilar información del usuario.
- No establecer conexiones de red.
- No incorporar telemetría.
- No requerir cuentas.
- No modificar archivos sin autorización.
- No sobrescribir documentos sin las advertencias correspondientes.
- Manejar los errores de lectura y escritura explícitamente.
- Evitar la pérdida silenciosa de contenido.
- No incorporar dependencias de procedencia desconocida.
- Mantener un comportamiento predecible ante archivos inválidos o inaccesibles.

La aplicación no deberá requerir permisos innecesarios.

# 8. Compatibilidad y distribución

## 8.1. Linux

Se contemplan:

- Ejecutable nativo.
- Paquete `.deb`.

## 8.2. Windows

Se contempla:

- Ejecutable portátil `.exe`.
- Distribución sin necesidad de instalar Python ni entornos de desarrollo.

## 8.3. Consideraciones

Los artefactos deberán generarse para cada plataforma mediante compilaciones correspondientes.

Se deberá verificar que las distribuciones funcionen en sistemas limpios, sin depender de herramientas de desarrollo instaladas.

# 9. Funcionalidades expresamente excluidas

Para preservar la sencillez del producto, la versión 1.0.0 no incorporará:

- Edición Markdown.
- Formato enriquecido.
- Imágenes.
- Tablas.
- Gestión de proyectos.
- Pestañas múltiples.
- Sincronización en la nube.
- Inteligencia artificial.
- Colaboración en línea.
- Exportación a PDF.
- Sistemas de publicación.
- Funciones avanzadas de procesamiento de texto.

Estas exclusiones buscan evitar duplicar las funciones de otras aplicaciones del ecosistema, especialmente Lorkhan Mado y Lorkhan Lexor.

Cualquier ampliación futura deberá justificarse por una necesidad concreta y no por la mera posibilidad técnica de implementarla.

# 10. Etapas de desarrollo

## Etapa 0 — Preparación

- Crear el repositorio.
- Establecer la estructura inicial.
- Configurar Cargo.
- Incorporar y verificar las dependencias.
- Localizar y leer obligatoriamente la skill de diseño.
- Identificar los requisitos visuales antes de implementar la interfaz.

**Resultado esperado:** proyecto preparado y criterios técnicos y visuales comprendidos.

## Etapa 1 — Núcleo funcional

- Implementar el modelo del documento.
- Implementar la creación de documentos.
- Implementar apertura y lectura.
- Implementar guardado y guardado como.
- Incorporar detección de modificaciones.
- Implementar el contador de palabras.
- Incorporar deshacer y rehacer.

**Resultado esperado:** núcleo funcional capaz de gestionar documentos de texto.

## Etapa 2 — Interfaz gráfica

- Implementar la ventana principal.
- Diseñar la interfaz utilizando obligatoriamente la skill del proyecto.
- Integrar el área de escritura.
- Incorporar los menús y atajos.
- Implementar el contador.
- Integrar los diálogos de archivos.
- Incorporar los temas visuales previstos.

**Resultado esperado:** aplicación funcional con identidad visual coherente con Lorkhan.

## Etapa 3 — Pruebas y optimización

- Verificar lectura y escritura.
- Comprobar el conteo de palabras.
- Probar documentos vacíos.
- Probar documentos extensos.
- Comprobar el comportamiento de deshacer y rehacer.
- Verificar la protección ante cambios sin guardar.
- Comprobar errores de acceso y permisos.
- Evaluar consumo de RAM y CPU.
- Probar el funcionamiento en Linux y Windows.

**Resultado esperado:** aplicación estable y confiable.

## Etapa 4 — Distribución y publicación

- Preparar el ejecutable de Linux.
- Generar el paquete `.deb`.
- Generar el ejecutable portátil de Windows.
- Verificar los artefactos de distribución.
- Preparar documentación.
- Publicar la versión 1.0.0.

**Resultado esperado:** primera versión estable de Lorkhan Blocko disponible para ambas plataformas.

# 11. Criterios de finalización

Lorkhan Blocko 1.0.0 se considerará terminado cuando cumpla todos los siguientes requisitos:

1. Permita crear, abrir, editar y guardar archivos `.txt`.
2. Gestione correctamente las modificaciones pendientes.
3. No pierda contenido silenciosamente por errores de gestión del documento.
4. Muestre correctamente el número de palabras.
5. Disponga de atajos de teclado funcionales.
6. Cumpla las directrices de la skill de diseño del proyecto.
7. Funcione correctamente en Linux y Windows.
8. Disponga de sus respectivos artefactos de distribución.
9. Mantenga un consumo reducido de recursos.
10. Cumpla con los requisitos de seguridad y privacidad establecidos.

# 12. Filosofía del proyecto

Lorkhan Blocko no busca hacer más cosas. Busca hacer correctamente una cosa.

Una herramienta pequeña, confiable y eficiente, que cumpla su función sin convertirse en una distracción.

Su valor estará en la sencillez, la velocidad y la confiabilidad.

**Lorkhan Blocko: escribir, guardar y continuar.**