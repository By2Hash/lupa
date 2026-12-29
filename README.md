# LUPA

Buscador rápido e insensible a mayúsculas/minúsculas de archivos y carpetas en el disco local, con interfaz interactiva en terminal para Linux y WSL2.

## ¿Qué hace?

LUPA recorre recursivamente un directorio y encuentra archivos o carpetas cuyo nombre contenga el texto indicado, sin distinguir mayúsculas/minúsculas. Presenta un menú en consola y muestra los resultados con su ruta completa.

## Características

- Menú interactivo en bucle hasta elegir salir.
- Tres modos de búsqueda: solo carpetas, solo archivos o ambos.
- Búsqueda recursiva con `walkdir`.
- Comparación insensible a mayúsculas (`to_lowercase().contains`).
- Ignora silenciosamente errores de permisos o acceso (por ejemplo `/root`, `/proc`, `/sys`).
- Límite configurable de resultados: 1, 5, 10, 20, 50, todos o cantidad personalizada. Al alcanzar el límite detiene la búsqueda.
- Indicador de progreso con elementos revisados y coincidencias en tiempo real.
- Cancelación limpia con `Ctrl+C`.
- Colores, banner ASCII y resumen con tiempo de búsqueda.
- Expansión de `~` y `~/...` usando `$HOME`; ruta vacía o `.` usa el directorio actual.

## Requisitos

- Rust (edición 2024; se recomienda la versión estable actual de Rust y Cargo).
- Terminal Linux o WSL2.
- Dependencias declaradas en `Cargo.toml`: `walkdir`, `colored`, `indicatif`, `ctrlc`.

## Instalación

Por el momento la forma de usarlo es clonar el repositorio y compilarlo:

```bash
git clone <URL-DEL-REPO>
cd lupa
cargo build --release
./target/release/lupa
```

También podés ejecutarlo directamente en desarrollo:

```bash
cargo run --release
```

> Próximamente se documentarán otras vías de instalación, como `cargo install lupa` o Linuxbrew.

## Uso

Al ejecutar LUPA verás un menú:

```text
1. Buscar solo carpetas/directorios
2. Buscar solo archivos
3. Buscar ambos (archivos y carpetas)
4. Salir
```

1. Elegí una opción (`1`, `2`, `3` o `4`).
2. Escribí el nombre o fragmento a buscar (por ejemplo `main` o `cargo`).
3. Indicá la ruta base:
   - Vacío o `.` → directorio actual.
   - `~` → carpeta personal del usuario.
   - `~/Documentos` → subcarpeta del home.
   - `/` → todo el disco (puede tardar).
4. Elegí cuántos resultados mostrar: `1`, `5`, `10`, `20`, `50`, todos o una cantidad personalizada.
5. Observá los resultados numerados con etiqueta `[DIR]` o `[FILE]`.
6. Pulsá `Ctrl+C` durante una búsqueda si querés cancelarla.

### Ejemplo

```text
¿Qué quieres buscar?
  [1]  Solo carpetas / directorios
  [2]  Solo archivos
  [3]  Ambos (archivos y carpetas)
  [4]  Salir
Elige una opción: 2
Nombre o fragmento a buscar: main
Ruta base (vacío o '.' = actual, '~' = home, '/' = todo el disco):
Ruta: .

¿Cuántos resultados quieres mostrar?
  [1]  1    [2]  5    [3]  10
  [4]  20   [5]  50   [6]  Todos
  [7]  Cantidad personalizada
Elige una opción (vacío = Todos): 1

    1. [FILE] ./src/main.rs

Límite alcanzado: 1 resultado(s) mostrado(s) ✔
Elementos revisados: 120
Tiempo: 0.01s
```

## Qué cubre

- Búsquedas locales por coincidencia parcial de nombre.
- Archivos y directorios normales.
- Rutas relativas, absolutas y con `~`.
- Ejecución sin privilegios; los directorios inaccesibles se omiten sin detener la búsqueda.

## Limitaciones y alcance

- No busca por contenido dentro de archivos, solo por nombre.
- No usa expresiones regulares ni comodines: la coincidencia es por subcadena.
- No sigue enlaces simbólicos (comportamiento por defecto de `walkdir`).
- Los nombres de archivo que no son UTF-8 válido se ignoran.
- La búsqueda es secuencial y de un solo hilo; en discos completos (`/`) puede tardar.
- Al elegir un límite, la búsqueda se detiene al alcanzar esa cantidad, por lo que el total mostrado no representa necesariamente todas las coincidencias existentes.
- No incluye índice persistente ni caché de resultados.
- Pensado únicamente para Linux/WSL2; no hay soporte probado en Windows nativo ni macOS.

## Estructura del proyecto

```text
lupa/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── README.md
└── src/
    └── main.rs
```

`src/main.rs` contiene el menú, la lectura de entrada, la resolución de rutas, el motor de búsqueda, el límite de resultados y la presentación visual.

## Cómo colaborar

Se aceptan contribuciones mediante un fork:

1. Hacé un fork del repositorio en GitHub/GitLab.
2. Cloná tu fork:
   ```bash
   git clone <URL-DE-TU-FORK>
   cd lupa
   ```
3. Creá una rama para tu cambio:
   ```bash
   git checkout -b mi-mejora
   ```
4. Implementá el cambio y verificá que compile y funcione:
   ```bash
   cargo build
   cargo run
   ```
5. Hacé commit y push a tu fork:
   ```bash
   git add .
   git commit -m "Descripción breve del cambio"
   git push origin mi-mejora
   ```
6. Abrí un Pull Request desde tu rama hacia el repositorio original, explicando qué problema resuelve o qué mejora aporta.

### Ideas para contribuir

- Más filtros (extensión, tamaño, fecha de modificación).
- Búsqueda por contenido.
- Paginación o exportación de resultados.
- Instalación mediante `cargo install` y paquetes para Linuxbrew.
- Mejoras de pruebas y manejo de errores.
- Documentación y traducción.

## Licencia

> Completar con la licencia que elijas para el proyecto (por ejemplo MIT o Apache-2.0) antes de publicarlo.
