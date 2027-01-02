//! One function per command: calls the library and hands results to `ui`.
use crate::ui;
use fastdata::{
    Config, Database, Result, Table,
    comparator::SchemaOperation,
    discover_models,
    migrate::{latest_operations, verify},
    sqlite::backfill_value,
};
use std::fs;

const COMMANDS: [(&str, &str); 6] = [
    ("init", "crea fastdata.toml"),
    ("config", "muestra la configuración"),
    ("models", "muestra los modelos detectados"),
    (
        "migrate make",
        "detecta los modelos y crea una migración sellada",
    ),
    ("migrate up", "verifica y aplica las migraciones pendientes"),
    (
        "migrate verify",
        "comprueba que el historial no fue alterado",
    ),
];

/// Prints the command list.
pub fn help() -> Result<()> {
    ui::title("FastDATA CLI");
    for (name, description) in COMMANDS {
        ui::entry(&format!("fastdata {name:<15}"), description);
    }
    Ok(())
}

/// Creates the default `fastdata.toml`, refusing to replace an existing one.
pub fn init() -> Result<()> {
    let parent = Config::locate();
    Config::write_default()?;
    if let Some(parent) = parent {
        ui::warning(&format!(
            "ya existía {}; el nuevo archivo define un proyecto distinto en esta carpeta",
            parent.display()
        ));
    }
    ui::success("fastdata.toml creado");
    Ok(())
}

/// Prints the active configuration.
pub fn config() -> Result<()> {
    let config = Config::load()?;
    ui::entry("root         ", &config.root.display().to_string());
    ui::entry(
        "migrations   ",
        &config.path_migrations.display().to_string(),
    );
    ui::entry("driver       ", &config.driver);
    ui::entry("path_database", &config.path_database.display().to_string());
    ui::entry("language     ", &config.language);
    ui::entry("model_paths  ", &format!("{:?}", config.model_paths));
    Ok(())
}

/// Reads the models under the `[models]` paths, showing progress.
fn discover() -> Result<Vec<Table>> {
    let paths = Config::load()?.model_paths;
    ui::spinner("Detectando modelos", || discover_models(&paths))
}

/// Prints each discovered model with its columns.
pub fn models() -> Result<()> {
    for table in discover()? {
        let columns: Vec<String> = table
            .columns
            .iter()
            .map(|c| {
                let nullable = if c.is_nullable { "?" } else { "" };
                let key = if c.is_pk { " pk" } else { "" };
                format!("{}: {:?}{nullable}{key}", c.name, c.col_type)
            })
            .collect();
        ui::entry(&table.name, &columns.join(", "));
    }
    Ok(())
}

/// Generates a migration, shows its SQL and warns about risky operations.
pub fn migrate_make() -> Result<()> {
    // Nothing runs without a valid fastdata.toml.
    let models = discover()?;
    let project = Config::load()?.path_migrations;
    let created = ui::spinner("Generando migración", || {
        Database::make_migrations(&models, &project)
    })?;
    let Some(file) = created else {
        ui::success("Sin cambios de esquema");
        return Ok(());
    };
    ui::success(&format!("Migración creada: {file}"));
    ui::sql(&fs::read_to_string(&file)?);

    for operation in latest_operations(&project)? {
        match operation {
            SchemaOperation::AddColumn { table, column } => {
                if let Some(value) = backfill_value(&column) {
                    ui::warning(&format!(
                        "'{table}.{}' es obligatorio: las filas existentes recibirán {value}",
                        column.name
                    ));
                }
            }
            SchemaOperation::AlterColumn { table, old, new } if old.is_nullable => {
                if let Some(value) = backfill_value(&new) {
                    ui::warning(&format!(
                        "'{table}.{}' pasa a ser obligatorio: los NULL se reemplazarán por {value}",
                        new.name
                    ));
                }
            }
            SchemaOperation::Drop(table) => {
                ui::warning(&format!("elimina la tabla '{table}' y sus datos"));
            }
            SchemaOperation::DropColumn { table, column_name } => {
                ui::warning(&format!(
                    "elimina la columna '{table}.{column_name}' y sus datos"
                ));
            }
            SchemaOperation::RenameTable { from, to } => {
                ui::warning(&format!(
                    "'{from}' se interpreta como renombrada a '{to}'; revisa el SQL"
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Applies the pending migrations to the configured database.
pub fn migrate_up() -> Result<()> {
    let applied = ui::spinner("Aplicando migraciones", || {
        Database::connect()?.migrate_project()
    })?;
    if applied.is_empty() {
        ui::success("La base de datos ya está al día");
    }
    for file in applied {
        ui::success(&format!("Aplicada: {file}"));
    }
    Ok(())
}

/// Checks seals, chain and SQL files without opening the database.
pub fn migrate_verify() -> Result<()> {
    let project = Config::load()?.path_migrations;
    let integrity = ui::spinner("Verificando historial", || verify(&project))?;
    ui::success(&format!(
        "Historial íntegro. Migraciones selladas: {}",
        integrity.sealed
    ));
    if integrity.legacy > 0 {
        ui::warning(&format!(
            "{} migraciones antiguas sin sello no se pueden verificar",
            integrity.legacy
        ));
    }
    Ok(())
}
