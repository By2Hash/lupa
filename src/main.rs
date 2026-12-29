use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use walkdir::WalkDir;

/// Bandera global que se activa al pulsar Ctrl+C para cancelar una búsqueda.
static CANCELADO: AtomicBool = AtomicBool::new(false);

/// Modo de búsqueda seleccionado por el usuario en el menú.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ModoBusqueda {
    SoloCarpetas,
    SoloArchivos,
    Ambos,
}

/// Límite de resultados a mostrar.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Limite {
    Cantidad(usize),
    Todos,
}

/// Resultado final de una búsqueda en disco.
struct ResultadoBusqueda {
    mostrados: usize,
    revisados: usize,
    limite_alcanzado: bool,
    cancelado: bool,
}

/// Imprime el logo ASCII de LUPA y el subtítulo.
fn mostrar_banner() {
    let logo = r"
 _     _   _ ____   _
| |   | | | |  _ \ / \
| |   | | | | |_) / _ \
| |___| |_| |  __/ ___ \
|_____|\___/|_| /_/   \_\
";
    println!("{}", logo.bright_cyan().bold());
    println!(
        "  {}",
        "Buscador rápido de archivos y carpetas en tu disco"
            .bright_white()
            .italic()
    );
    println!("{}", "─".repeat(56).bright_black());
}

/// Muestra el menú principal en consola.
fn mostrar_menu() {
    // Mostramos el directorio actual para orientar al usuario.
    let actual = match env::current_dir() {
        Ok(ruta) => ruta.display().to_string(),
        Err(_) => "desconocido".to_string(),
    };

    println!();
    println!(
        "{} {}",
        "Directorio actual:".bright_black(),
        actual.bright_white()
    );
    println!();
    println!("{}", "¿Qué quieres buscar?".bright_white().bold());
    println!(
        "  {}  {}",
        "[1]".bright_yellow().bold(),
        "Solo carpetas / directorios".cyan()
    );
    println!(
        "  {}  {}",
        "[2]".bright_yellow().bold(),
        "Solo archivos".cyan()
    );
    println!(
        "  {}  {}",
        "[3]".bright_yellow().bold(),
        "Ambos (archivos y carpetas)".cyan()
    );
    println!("  {}  {}", "[4]".bright_yellow().bold(), "Salir".red());
    println!();
    print!("{} ", "Elige una opción:".bright_white().bold());
    // Vaciamos el buffer para que el prompt aparezca antes de leer la entrada.
    let _ = io::stdout().flush();
}

/// Lee una línea de la entrada estándar y la devuelve recortada.
/// Devuelve `None` si la entrada no se pudo leer (por ejemplo, EOF).
fn leer_entrada() -> Option<String> {
    let mut linea = String::new();
    match io::stdin().read_line(&mut linea) {
        Ok(0) => None, // EOF: no hay más entrada
        Ok(_) => Some(linea.trim().to_string()),
        Err(_) => None,
    }
}

/// Comprueba si `texto` contiene a `palabra` sin distinguir mayúsculas/minúsculas.
/// Recibe préstamos `&str` para evitar copias innecesarias de los nombres.
fn coincide(texto: &str, palabra: &str) -> bool {
    let texto_min = texto.to_lowercase();
    let palabra_min = palabra.to_lowercase();
    texto_min.contains(palabra_min.as_str())
}

/// Expande una ruta base: sustituye `~` por el directorio home del usuario,
/// y si la ruta está vacía usa el directorio actual `.`.
fn resolver_ruta_base(entrada: &str) -> PathBuf {
    let ruta = entrada.trim();
    if ruta.is_empty() || ruta == "." {
        return PathBuf::from(".");
    }
    if ruta == "~" {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home);
        }
    }
    if let Some(resto) = ruta.strip_prefix("~/") {
        if let Some(home) = env::var_os("HOME") {
            let mut base = PathBuf::from(home);
            base.push(resto);
            return base;
        }
    }
    PathBuf::from(ruta)
}

/// Comprueba si la entrada del recorrido encaja con el modo de búsqueda elegido.
fn cumple_modo(es_directorio: bool, es_archivo: bool, modo: ModoBusqueda) -> bool {
    match modo {
        ModoBusqueda::SoloCarpetas => es_directorio,
        ModoBusqueda::SoloArchivos => es_archivo,
        ModoBusqueda::Ambos => es_directorio || es_archivo,
    }
}

/// Pregunta cuántos resultados mostrar y devuelve el límite elegido.
fn pedir_limite() -> Limite {
    println!();
    println!(
        "{}",
        "¿Cuántos resultados quieres mostrar?".bright_white().bold()
    );
    println!(
        "  {}  {}    {}  {}    {}  {}",
        "[1]".bright_yellow().bold(),
        "1".cyan(),
        "[2]".bright_yellow().bold(),
        "5".cyan(),
        "[3]".bright_yellow().bold(),
        "10".cyan()
    );
    println!(
        "  {}  {}   {}  {}   {}  {}",
        "[4]".bright_yellow().bold(),
        "20".cyan(),
        "[5]".bright_yellow().bold(),
        "50".cyan(),
        "[6]".bright_yellow().bold(),
        "Todos".cyan()
    );
    println!(
        "  {}  {}",
        "[7]".bright_yellow().bold(),
        "Cantidad personalizada".cyan()
    );
    print!("{} ", "Elige una opción (vacío = Todos):".bright_white().bold());
    let _ = io::stdout().flush();

    let opcion = leer_entrada().unwrap_or_default();
    // Evaluamos la opción con `match`; el comodín `_` atrapa opciones inválidas.
    match opcion.as_str() {
        "1" => Limite::Cantidad(1),
        "2" => Limite::Cantidad(5),
        "3" => Limite::Cantidad(10),
        "4" => Limite::Cantidad(20),
        "5" => Limite::Cantidad(50),
        "6" | "" => Limite::Todos,
        "7" => {
            print!(
                "{} ",
                "Escribe la cantidad máxima de resultados:".bright_white().bold()
            );
            let _ = io::stdout().flush();
            match leer_entrada() {
                Some(texto) => match texto.parse::<usize>() {
                    Ok(n) if n > 0 => Limite::Cantidad(n),
                    _ => {
                        println!(
                            "{}",
                            "Cantidad inválida. Se mostrarán todos los resultados.".yellow()
                        );
                        Limite::Todos
                    }
                },
                None => Limite::Todos,
            }
        }
        _ => {
            println!(
                "{}",
                format!("Opción inválida '{}'. Se mostrarán todos los resultados.", opcion).yellow()
            );
            Limite::Todos
        }
    }
}

/// Crea el spinner que muestra el avance durante la búsqueda.
fn crear_spinner() -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    if let Ok(estilo) = ProgressStyle::with_template("{spinner:.cyan} {msg}") {
        pb.set_style(estilo.tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ "));
    }
    pb.enable_steady_tick(std::time::Duration::from_millis(100));
    pb
}

/// Recorre recursivamente la ruta base buscando entradas cuyo nombre coincida
/// con `patron`. Ignora silenciosamente los errores de permisos o de lectura.
/// Se detiene al alcanzar el límite o si el usuario pulsa Ctrl+C.
fn buscar_en_disco(
    patron: &str,
    ruta_base: &Path,
    modo: ModoBusqueda,
    limite: Limite,
) -> ResultadoBusqueda {
    let mut mostrados: usize = 0;
    let mut revisados: usize = 0;
    let mut limite_alcanzado = false;
    let mut cancelado = false;

    // Reiniciamos la bandera de cancelación para esta búsqueda.
    CANCELADO.store(false, Ordering::SeqCst);

    let pb = crear_spinner();
    pb.set_message("Explorando el disco... 0 elementos revisados · 0 coincidencias");

    // `WalkDir` recorre el árbol de directorios de forma recursiva.
    for entrada in WalkDir::new(ruta_base).into_iter() {
        // Si el usuario pulsó Ctrl+C, salimos del recorrido.
        if CANCELADO.load(Ordering::SeqCst) {
            cancelado = true;
            break;
        }

        // Ignoramos silenciosamente cualquier error de acceso (permisos, /proc, etc.).
        let entrada = match entrada {
            Ok(e) => e,
            Err(_) => {
                revisados += 1;
                continue;
            }
        };

        revisados += 1;

        // Actualizamos el spinner cada cierto número de elementos para no ralentizar.
        if revisados % 256 == 0 {
            pb.set_message(format!(
                "Explorando el disco... {} elementos revisados · {} coincidencias",
                revisados, mostrados
            ));
        }

        // Solo miramos el nombre del archivo/carpeta, no la ruta completa.
        let nombre = match entrada.file_name().to_str() {
            Some(n) => n,
            None => continue, // nombres no UTF-8: los ignoramos sin romper la ejecución
        };

        if !coincide(nombre, patron) {
            continue;
        }

        let es_directorio = entrada.file_type().is_dir();
        let es_archivo = entrada.file_type().is_file();

        if !cumple_modo(es_directorio, es_archivo, modo) {
            continue;
        }

        // Si ya llegamos al límite elegido, detenemos la búsqueda.
        if let Limite::Cantidad(max) = limite {
            if mostrados >= max {
                limite_alcanzado = true;
                break;
            }
        }

        mostrados += 1;

        // Imprimimos la coincidencia sin romper el spinner, numerada y coloreada.
        let linea = if es_directorio {
            format!(
                "  {:>3}. {} {}",
                mostrados.to_string().bright_black(),
                "[DIR]".bright_blue().bold(),
                entrada.path().display().to_string().blue()
            )
        } else {
            format!(
                "  {:>3}. {} {}",
                mostrados.to_string().bright_black(),
                "[FILE]".bright_green().bold(),
                entrada.path().display().to_string().green()
            )
        };
        pb.suspend(|| println!("{}", linea));

        // Si alcanzamos justo el límite, la próxima coincidencia lo marcaría,
        // pero si no hay más, no hay problema en seguir hasta el final del árbol.
    }

    pb.finish_and_clear();

    ResultadoBusqueda {
        mostrados,
        revisados,
        limite_alcanzado,
        cancelado,
    }
}

/// Pide los parámetros de búsqueda y ejecuta la búsqueda en disco.
fn ejecutar_busqueda(modo: ModoBusqueda, etiqueta: &str) {
    println!();
    println!(
        "{} {}",
        "Modo seleccionado:".bright_black(),
        etiqueta.bright_white().bold()
    );

    print!("{} ", "Nombre o fragmento a buscar:".bright_white().bold());
    let _ = io::stdout().flush();
    let patron = match leer_entrada() {
        Some(texto) if !texto.is_empty() => texto,
        _ => {
            println!(
                "{}",
                "No se ingresó ningún nombre. Volviendo al menú.".red()
            );
            return;
        }
    };

    println!(
        "{}",
        "Ruta base (vacío o '.' = actual, '~' = home, '/' = todo el disco):"
            .bright_black()
    );
    print!("{} ", "Ruta:".bright_white().bold());
    let _ = io::stdout().flush();
    let ruta_entrada = leer_entrada().unwrap_or_default();
    let ruta_base = resolver_ruta_base(&ruta_entrada);

    if !ruta_base.exists() {
        println!(
            "{}",
            format!(
                "La ruta '{}' no existe. Volviendo al menú.",
                ruta_base.display()
            )
            .red()
        );
        return;
    }

    let limite = pedir_limite();

    println!();
    println!("{}", "─".repeat(56).bright_black());
    println!(
        "{} {}  {} {}",
        "Buscando:".bright_black(),
        patron.bright_yellow().bold(),
        "en:".bright_black(),
        ruta_base.display().to_string().bright_yellow()
    );
    match limite {
        Limite::Cantidad(n) => println!(
            "{} {}  {} {}",
            "Límite:".bright_black(),
            format!("{} resultado(s)", n).bright_white(),
            "Cancelar:".bright_black(),
            "Ctrl+C".bright_white()
        ),
        Limite::Todos => println!(
            "{} {}  {} {}",
            "Límite:".bright_black(),
            "todos".bright_white(),
            "Cancelar:".bright_black(),
            "Ctrl+C".bright_white()
        ),
    }
    println!("{}", "─".repeat(56).bright_black());
    println!();

    let inicio = Instant::now();
    let resultado = buscar_en_disco(&patron, &ruta_base, modo, limite);
    let duracion = inicio.elapsed();

    println!();
    println!("{}", "─".repeat(56).bright_black());
    if resultado.cancelado {
        println!(
            "{} {}",
            "Búsqueda cancelada por el usuario.".yellow().bold(),
            format!("({:.2}s)", duracion.as_secs_f64()).bright_black()
        );
    } else if resultado.mostrados == 0 {
        println!(
            "{} {}",
            "Sin coincidencias.".yellow().bold(),
            format!("({:.2}s)", duracion.as_secs_f64()).bright_black()
        );
    } else if resultado.limite_alcanzado {
        println!(
            "{} {} {}",
            "Límite alcanzado:".yellow().bold(),
            format!("{} resultado(s) mostrado(s)", resultado.mostrados)
                .bright_green()
                .bold(),
            "✔".bright_green()
        );
    } else {
        println!(
            "{} {} {}",
            "Total de coincidencias:".bright_white().bold(),
            resultado.mostrados.to_string().bright_green().bold(),
            "✔".bright_green()
        );
    }
    println!(
        "{} {}",
        "Elementos revisados:".bright_black(),
        resultado.revisados.to_string().bright_white()
    );
    println!(
        "{} {}",
        "Tiempo:".bright_black(),
        format!("{:.2}s", duracion.as_secs_f64()).bright_white()
    );
    println!("{}", "─".repeat(56).bright_black());
}

fn main() {
    // Instalamos el manejador de Ctrl+C una sola vez.
    // Si falla, el programa sigue funcionando (simplemente no cancela limpiamente).
    if let Err(error) = ctrlc::set_handler(|| {
        CANCELADO.store(true, Ordering::SeqCst);
    }) {
        println!(
            "{}",
            format!("No se pudo instalar el manejador de Ctrl+C: {}", error)
                .bright_black()
        );
    }

    mostrar_banner();

    // Bucle principal del menú interactivo.
    loop {
        mostrar_menu();

        let opcion = match leer_entrada() {
            Some(opcion) => opcion,
            None => {
                println!("\n{}", "Entrada cerrada. Saliendo de LUPA.".bright_black());
                break;
            }
        };

        // Evaluamos la opción con `match`; el comodín `_` atrapa opciones inválidas.
        match opcion.as_str() {
            "1" => ejecutar_busqueda(ModoBusqueda::SoloCarpetas, "[DIR]  Carpetas / Directorios"),
            "2" => ejecutar_busqueda(ModoBusqueda::SoloArchivos, "[FILE] Archivos"),
            "3" => ejecutar_busqueda(ModoBusqueda::Ambos, "[ALL]  Archivos y carpetas"),
            "4" => {
                println!("{}", "¡Hasta luego!".bright_cyan().bold());
                break;
            }
            _ => println!(
                "{}",
                format!("Opción inválida '{}'. Elige 1, 2, 3 o 4.", opcion)
                    .red()
                    .bold()
            ),
        }
    }
}
