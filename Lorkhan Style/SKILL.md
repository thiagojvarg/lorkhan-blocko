---
name: lorkhan-editorial-tech
version: 1.0.0
description: Aplica una identidad visual editorial-tecnológica, minimalista y profesional a interfaces de aplicaciones existentes o nuevas, manteniendo su framework, funciones y arquitectura salvo autorización expresa.
---

# Lorkhan Editorial Tech — Skill de diseño de interfaces

## 1. Propósito

Aplicá un lenguaje visual común a las aplicaciones del ecosistema Lorkhan y a otros proyectos que lo soliciten. El resultado debe sentirse como software de escritorio o producto digital cuidadosamente diseñado: editorial, tecnológico, sobrio, moderno, profesional y reconocible.

Esta skill define **identidad visual y criterios de experiencia**, no una plantilla rígida. Adaptá la composición a la finalidad de cada producto. No conviertas todas las aplicaciones en el mismo dashboard ni copies la distribución de Lorkhan Mado en herramientas que tengan otras necesidades.

## 2. Cuándo utilizarla

Activá esta skill cuando el usuario solicite:

- Diseñar la interfaz de una aplicación nueva.
- Rediseñar o modernizar una interfaz existente.
- Unificar visualmente varias aplicaciones.
- Aplicar el estilo editorial-tecnológico de Lorkhan.
- Mejorar jerarquía, espaciado, tipografía, paleta, controles o composición visual.

Si el usuario pide únicamente una corrección puntual, limitá el alcance a esa corrección y no rediseñes toda la aplicación.

## 3. Principios visuales

La identidad combina cuatro pilares:

1. **Editorial:** lectura cómoda, jerarquía tipográfica clara, composición intencional, ritmo y márgenes bien resueltos.
2. **Tecnológica:** precisión, controles consistentes, alineación cuidada y detalles contemporáneos.
3. **Minimalista:** quitar ruido, no contenido útil. La interfaz debe ser calmada, pero no vacía ni difícil de descubrir.
4. **Profesional:** transmitir solidez y calidad sin parecer una plantilla corporativa genérica.

La interfaz debe ser acogedora y fácil de entender, sin perder sobriedad.

### Evitar

- Apariencia genérica de dashboard, IDE o panel administrativo cuando no corresponda al producto.
- Grandes espacios vacíos sin propósito.
- Saturar cada sección con tarjetas, bordes y contenedores.
- Gradientes decorativos, neón, brillos y transparencias sin función.
- Sombras fuertes, bordes muy contrastados o esquinas excesivamente redondeadas.
- Botones enormes, iconos inconsistentes o demasiados colores de acento.
- Decoración que compita con la tarea principal.
- Reproducir literalmente la interfaz de otra aplicación.

## 4. Identidad cromática

Usá una paleta contenida, con superficies diferenciadas por pequeños cambios de luminosidad y un único acento dominante. Los siguientes valores son el punto de partida; ajustalos con criterio si el producto ya posee una identidad de marca aprobada.

### Tema oscuro — predeterminado

| Token | Valor inicial | Uso |
|---|---|---|
| `bg` | `#151816` | Fondo general |
| `surface` | `#1D221F` | Paneles principales |
| `surface-raised` | `#252B27` | Menús, popovers y superficies elevadas |
| `surface-subtle` | `#202622` | Áreas secundarias |
| `border` | `#343C36` | Separadores y bordes discretos |
| `text-primary` | `#E8ECE8` | Texto principal |
| `text-secondary` | `#A5AEA7` | Texto secundario |
| `text-muted` | `#78837B` | Metadatos y ayudas |
| `accent` | `#789681` | Acción principal y selección |
| `accent-hover` | `#8BA995` | Estado hover del acento |
| `accent-pressed` | `#607D69` | Estado presionado |
| `selection` | `#34473A` | Selección de texto o elementos |
| `danger` | `#C87979` | Errores y acciones destructivas |
| `success` | `#83A98A` | Confirmaciones |
| `warning` | `#C6A36D` | Advertencias |

### Tema claro

| Token | Valor inicial | Uso |
|---|---|---|
| `bg` | `#F1F2ED` | Fondo general |
| `surface` | `#FAFAF7` | Paneles principales |
| `surface-raised` | `#FFFFFF` | Menús, popovers y superficies elevadas |
| `surface-subtle` | `#E9ECE6` | Áreas secundarias |
| `border` | `#D8DED6` | Separadores y bordes discretos |
| `text-primary` | `#222923` | Texto principal |
| `text-secondary` | `#667168` | Texto secundario |
| `text-muted` | `#818B83` | Metadatos y ayudas |
| `accent` | `#52745C` | Acción principal y selección |
| `accent-hover` | `#42634D` | Estado hover del acento |
| `accent-pressed` | `#365440` | Estado presionado |
| `selection` | `#DCE8DD` | Selección de texto o elementos |
| `danger` | `#A95050` | Errores y acciones destructivas |
| `success` | `#477D55` | Confirmaciones |
| `warning` | `#946E35` | Advertencias |

### Reglas de color

- El acento debe ser selectivo; no pintes todos los botones y enlaces con él.
- Diferenciá jerarquía mediante superficie, tipografía y espaciado antes de agregar más colores.
- Los estados de error, éxito y advertencia deben ser semánticos y consistentes.
- Verificá contraste suficiente en texto, controles y estados. Como referencia, apuntá a WCAG AA: 4.5:1 para texto normal y 3:1 para texto grande y elementos gráficos relevantes.
- Si el usuario ya definió colores de marca, preservalos y adaptá la paleta alrededor de ellos. No impongas el verde de referencia por encima de una identidad aprobada.

## 5. Tipografía

Utilizá como máximo tres roles tipográficos:

- **Interfaz:** sans serif moderna, legible y neutral. Preferí Inter si está disponible; contemplá Noto Sans o la fuente de sistema como alternativa.
- **Lectura/editorial:** serif sobria opcional para áreas cuyo propósito principal sea leer contenido largo. No la fuerces en herramientas técnicas o de datos.
- **Código/datos técnicos:** monoespaciada, por ejemplo JetBrains Mono o Cascadia Mono si está disponible; usá una alternativa de sistema si no lo está.

Jerarquía orientativa para escritorio:

| Rol | Tamaño inicial |
|---|---:|
| Texto auxiliar | 11–12 px |
| Texto secundario | 12–13 px |
| Texto habitual | 13–14 px |
| Texto destacado | 16 px |
| Subtítulo | 20 px |
| Título de sección | 24 px |
| Título principal | 28–32 px |

No uses todos los tamaños en una sola pantalla. Definí una escala coherente y mantené pesos tipográficos moderados. Evitá usar negrita en todos los elementos.

No dependas de una fuente instalada externamente sin definir una alternativa. No incluyas fuentes con licencias dudosas.

## 6. Espaciado, formas y profundidad

Usá una escala basada en múltiplos de 4 px:

- 4 px: separación mínima entre elementos relacionados.
- 8 px: separación compacta.
- 12 px: separación entre controles.
- 16 px: padding habitual.
- 24 px: separación entre grupos.
- 32 px: separación entre secciones.
- 40–48 px: márgenes amplios cuando el contenido lo justifique.

Radios orientativos:

- 4–6 px para controles compactos.
- 7–9 px para botones y campos habituales.
- 10–12 px para paneles o superficies mayores.

Usá bordes finos y discretos. Reservá sombras para elementos realmente flotantes, como menús, diálogos y popovers. No conviertas cada grupo de controles en una tarjeta.

## 7. Composición y jerarquía

Primero identificá la tarea principal de la aplicación. La composición debe facilitar esa tarea y no obedecer a una plantilla predeterminada.

### Estructura orientativa de escritorio

Cuando corresponda, organizá la ventana con:

- Una cabecera compacta para identidad, contexto y acciones globales.
- Navegación secundaria solo cuando la aplicación tenga varias áreas o secciones reales.
- Área de trabajo como protagonista.
- Panel lateral contextual solo cuando aporte valor.
- Barra inferior para estado o metadatos que deban permanecer visibles.

No agregues sidebar, barra inferior, paneles o pestañas si el producto no los necesita.

### Densidad

Buscá una densidad media: suficiente aire para leer y distinguir grupos, sin desperdiciar espacio de pantalla. Aprovechá resoluciones pequeñas y grandes. Los controles importantes deben permanecer visibles y no desbordarse al redimensionar.

### Alineación

- Alineá títulos, campos, tablas y acciones con una retícula consistente.
- Agrupá acciones relacionadas.
- Separá acciones principales de acciones destructivas o secundarias.
- Mantené anchos de lectura razonables para contenido textual.
- No centres todo por defecto: usá alineación según la función del contenido.

## 8. Componentes y estados

Construí componentes reutilizables y consistentes con el framework del proyecto.

### Botones

- Primario: una acción principal por contexto, con acento contenido.
- Secundario: acciones frecuentes de menor jerarquía, con superficie discreta.
- Terciario: acciones menores, preferentemente sin contenedor permanente.
- Destructivo: apariencia semántica de peligro; no lo confundas con el botón primario habitual.

### Campos e inputs

- Etiquetas claras y persistentes cuando sean necesarias.
- Estados normal, hover, foco, error, deshabilitado y solo lectura.
- El placeholder no debe ser la única etiqueta.
- Foco visible y navegación por teclado.

### Paneles y tarjetas

Usá superficies diferenciadas solo para separar áreas con significado propio. Preferí divisores, espacios y jerarquía tipográfica antes que anidar tarjetas.

### Listas y tablas

- Encabezados legibles y alineación consistente.
- Separadores sutiles.
- Hover discreto cuando una fila sea interactiva.
- Estados vacíos claros y útiles.
- Evitá encerrar cada fila en una tarjeta.

### Iconografía

- Utilizá una única familia de iconos o un conjunto coherente.
- Preferí iconos lineales y simples.
- Mantené tamaños consistentes, normalmente 16, 18 o 20 px.
- No mezcles emojis, pictogramas 3D y símbolos de distintas familias como iconografía de interfaz.
- Los iconos sin etiqueta deben ser reconocibles y tener nombre accesible o tooltip.

### Estados interactivos

Diseñá y probá:

- Normal.
- Hover.
- Focus.
- Active/pressed.
- Selected.
- Disabled.
- Loading, cuando exista.
- Error, success y warning, cuando corresponda.

Las animaciones deben ser breves y funcionales. Respetá preferencias de movimiento reducido si el framework o plataforma las ofrece.

## 9. Adaptación según el tipo de aplicación

La identidad visual es común, pero la arquitectura de interfaz depende del producto.

### Aplicación de escritorio

- Respetá el comportamiento esperado de ventanas, menús, diálogos y atajos.
- Permití redimensionamiento sin romper layouts.
- Mantené accesibles las acciones habituales.
- Considerá escalado DPI y diferentes densidades de pantalla.

### Aplicación web

- Usá estructura semántica y diseño responsive.
- Conservá navegación por teclado, foco visible y etiquetas accesibles.
- Adaptá la densidad para móvil sin reducir controles hasta hacerlos incómodos.
- No confundas una estética de escritorio con una web que debe desplazarse horizontalmente.

### Aplicación móvil

- Priorizá uso táctil, navegación clara y controles con áreas de toque cómodas.
- Conservá tipografía y jerarquía, pero adaptá la composición a pantallas estrechas.
- No traslades literalmente barras y paneles de escritorio.

### Herramientas de escritura, lectura o edición

- Priorizá el contenido por encima de la decoración.
- Usá anchos de lectura razonables.
- Distinguí claramente edición y visualización si existen ambos modos.
- La tipografía de lectura puede diferir de la tipografía de interfaz.

### Herramientas de datos o administración

- Priorizá búsqueda, filtros, tablas, estados y acciones frecuentes.
- No sacrifiques densidad informativa por minimalismo.
- Mantené visibles las relaciones entre datos y sus acciones.

## 10. Adaptación tecnológica

**No cambies el lenguaje, framework ni arquitectura solo para aplicar esta skill.** Primero trabajá con las capacidades que el proyecto ya utiliza. Una migración requiere autorización expresa o una necesidad técnica demostrable.

- **Rust + egui/eframe:** centralizá `Visuals`, espaciados y estilos; creá widgets propios solo donde los controles estándar no alcancen.
- **Python + PySide6/Qt Widgets:** centralizá paleta y estilos; usá layouts, widgets reutilizables, delegates y QSS para iteración. Si el proyecto necesita un estilo de producción más profundo, evaluá `QProxyStyle`, widgets personalizados o pintura con `QPainter`.
- **Python + Tkinter/CustomTkinter:** aprovechá temas, estilos y componentes propios; reconocé las limitaciones del toolkit y evitá simular capacidades que no ofrece bien.
- **Web:** centralizá tokens en variables CSS y componentes del sistema actual; no agregues otro framework visual sin necesidad.
- **Otros frameworks:** trasladá los mismos tokens, jerarquías y estados mediante sus mecanismos nativos.

No añadas dependencias pesadas para resolver detalles cosméticos. No uses una WebView o un motor web para una aplicación nativa solo para reproducir este estilo.

## 11. Proceso obligatorio de trabajo

### Paso 1 — Inspección

Antes de editar, identificá:

- Lenguaje y framework.
- Plataformas objetivo.
- Pantallas, flujos y funciones existentes.
- Componentes reutilizables.
- Sistema de temas actual.
- Restricciones de rendimiento y dependencias.

No asumas funcionalidades por el nombre de los controles. Revisá el código.

### Paso 2 — Diagnóstico

Detectá problemas de:

- Jerarquía visual.
- Distribución y proporciones.
- Espaciado y alineación.
- Contraste y legibilidad.
- Consistencia de componentes.
- Densidad y uso del espacio.
- Estados interactivos.

### Paso 3 — Sistema visual

Definí tokens centralizados para:

- Colores semánticos.
- Tipografía y escala.
- Espaciado.
- Radios.
- Bordes y elevación.
- Tamaños de controles.

No disperses valores arbitrarios por diferentes archivos.

### Paso 4 — Rediseño

Reorganizá la interfaz de acuerdo con las tareas reales del producto. Aplicá los tokens y componentes compartidos. Eliminá ruido visual, pero no elimines información o controles útiles.

### Paso 5 — Ejecución y revisión

Siempre que el entorno lo permita:

1. Compilá o ejecutá la aplicación.
2. Revisá una captura real de cada pantalla importante.
3. Probá resoluciones pequeñas y grandes.
4. Revisá tema oscuro y claro si ambos existen.
5. Comprobá desbordamientos, alineación, contraste y legibilidad.
6. Corregí los problemas visuales encontrados.

No des por terminado un rediseño porque el código compila o porque la interfaz se ve bien en una maqueta estática.

### Paso 6 — Regresión funcional

Comprobá que sigan funcionando:

- Navegación.
- Botones y menús.
- Formularios e inputs.
- Atajos de teclado.
- Apertura, guardado y exportación, si existen.
- Estados de carga y errores.
- Accesibilidad y navegación por teclado.

No simules acciones que todavía no existan. No declares completado aquello que no probaste.

## 12. Límites de alcance

Al aplicar esta skill:

- Preservá las funciones existentes.
- No inventes nuevas características.
- No elimines controles funcionales por razones estéticas.
- No cambies formatos de datos, persistencia ni lógica de negocio.
- No reescribas módulos ajenos a la interfaz sin necesidad.
- No agregues dependencias sin justificar su impacto.
- No conviertas un cambio puntual en una reescritura completa.

Si una limitación del framework impide lograr un detalle visual, elegí la alternativa más cercana y estable. Informá la limitación en lugar de introducir una solución desproporcionada.

## 13. Criterios de aceptación

La aplicación rediseñada debe cumplir lo siguiente:

- Tiene una identidad editorial-tecnológica reconocible.
- Mantiene una apariencia sobria, moderna y profesional.
- La pantalla prioriza la tarea principal de la aplicación.
- La densidad está equilibrada: no se ve vacía ni saturada.
- La paleta, tipografía, espaciado e iconografía son consistentes.
- Los estados interactivos son visibles y coherentes.
- La interfaz responde correctamente al redimensionamiento y al escalado.
- El contenido es legible y los controles son accesibles.
- Las funcionalidades originales siguen operativas.
- El resultado fue ejecutado y revisado visualmente cuando el entorno lo permitió.

## 14. Informe de entrega

Al terminar, informá brevemente:

1. Qué partes de la interfaz se rediseñaron.
2. Qué tokens y componentes visuales se centralizaron.
3. Qué funciones existentes se conservaron y verificaron.
4. Qué pruebas visuales y funcionales se realizaron.
5. Qué limitaciones o tareas pendientes quedan.

**Principio final:** aplicá una identidad común, no una plantilla idéntica. Cada aplicación debe conservar su personalidad funcional y adoptar el mismo criterio de diseño: editorial, tecnológico, minimalista, profesional y cuidadosamente ejecutado.
