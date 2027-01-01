//! CLI de FastDATA. Trabaja sobre la carpeta desde la que se ejecuta.
use std::{env, fs, path::Path};

use fastdata::{Config, Database, Result, Table, comparator::SchemaOperation, discover_models};

const HELP: &str = "FastDATA CLI
  fastdata init          crea fastdata.toml
  fastdata config        muestra la configuración
  fastdata models        muestra los modelos detectados
  fastdata migrate make  detecta los modelos y crea una migración
  fastdata migrate up    aplica las migraciones pendientes";

fn main() {
    if let Err(error) = run() {
        eprintln!("fastdata: {error}");
        std::process::exit(1);
    }
}

/// Lee los argumentos y llama al comando correspondiente.
fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = args.first().map(String::as_str);
    let subcommand = args.get(1).map(String::as_str);

    match command {
        Some("init") => init(),
        Some("config") => show_config(),
        Some("models") => show_models(),
        Some("migrate") => {
            // Sin fastdata.toml no se ejecuta ninguna migración.
            Config::load()?;
            match subcommand {
                Some("make") => migrate_make(),
                // `fastdata migrate` a secas equivale a `migrate up`.
                Some("up") | None => migrate_up(),
                Some(other) => Err(format!("subcomando migrate desconocido: {other}").into()),
            }
        }
        Some("help") | None => {
            println!("{HELP}");
            Ok(())
        }
        Some(other) => Err(format!("comando desconocido: {other}").into()),
    }
}

fn init() -> Result<()> {
    Config::write_default()?;
    println!("fastdata.toml creado");
    Ok(())
}

fn show_config() -> Result<()> {
    let config = Config::load()?;
    println!("driver = {}", config.driver);
    println!("path_database = {}", config.path_database.display());
    println!("language = {}", config.language);
    println!("model_paths = {:?}", config.model_paths);
    Ok(())
}

/// Lee los modelos de las rutas configuradas en `[models]`.
fn models() -> Result<Vec<Table>> {
    discover_models(&Config::load()?.model_paths)
}

fn show_models() -> Result<()> {
    for table in models()? {
        let columns: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
        println!("{}: {}", table.name, columns.join(", "));
    }
    Ok(())
}

fn migrate_make() -> Result<()> {
    match Database::make_migrations(&models()?, ".")? {
        Some(file) => {
            println!("Migración creada: {file}");
            warn_data_loss(Path::new(&file))
        }
        None => {
            println!("Sin cambios de esquema");
            Ok(())
        }
    }
}

/// Avisa si la migración recién creada elimina tablas o columnas.
fn warn_data_loss(sql_file: &Path) -> Result<()> {
    let Some(stem) = sql_file.file_stem() else {
        return Ok(());
    };
    let snapshot = Path::new("snapshots").join(stem).with_extension("json");
    let operations: Vec<SchemaOperation> = serde_json::from_slice(&fs::read(snapshot)?)?;
    for operation in operations {
        match operation {
            SchemaOperation::Drop(table) => {
                println!("AVISO: elimina la tabla '{table}' y sus datos")
            }
            SchemaOperation::DropColumn { table, column_name } => {
                println!("AVISO: elimina la columna '{table}.{column_name}' y sus datos")
            }
            _ => {}
        }
    }
    Ok(())
}

fn migrate_up() -> Result<()> {
    let mut db = Database::connect()?;
    for file in db.migrate(".")? {
        println!("Aplicada: {file}");
    }
    Ok(())
}
