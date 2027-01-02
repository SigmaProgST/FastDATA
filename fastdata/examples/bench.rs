//! Comparación con Django. Ejecutar: cargo run --release --example bench
use fastdata::prelude::*;
use std::{fs, hint::black_box, time::Instant};

#[derive(Debug, Default, Model)]
struct Persona {
    #[pk]
    #[autoincrement]
    id: i64,
    nombre: String,
    email: String,
}

/// Mejor de 7 rondas, en microsegundos por operación.
fn medir(nombre: &str, n: u32, mut f: impl FnMut() -> fastdata::Result<()>) -> fastdata::Result<()> {
    let mut mejor = f64::MAX;
    for _ in 0..7 {
        let t = Instant::now();
        for _ in 0..n {
            f()?;
        }
        mejor = mejor.min(t.elapsed().as_secs_f64() * 1e6 / f64::from(n));
    }
    println!("{nombre:<24}{mejor:>12.2} us");
    Ok(())
}

fn main() -> fastdata::Result<()> {
    // Carpeta temporal propia: no toca tu base de datos.
    let dir = std::env::temp_dir().join(format!("fd_bench_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    std::env::set_current_dir(&dir)?;
    fs::write("fastdata.toml", "[database]\npath_database = \"./bench.db\"\n")?;
    make_migrations!(Persona)?;
    let mut db = Database::connect()?;
    migrate!(db)?;
    db.transaction(|tx| {
        for i in 0..10_000 {
            tx.insert::<Persona>(set! { "nombre" => format!("n{i}"), "email" => "a@b.co" })?;
        }
        Ok(())
    })?;
    drop(db);

    medir("consulta por id", 2000, || {
        black_box(Persona::id(500_i64).first()?);
        Ok(())
    })?;
    medir("leer 10000 filas", 20, || {
        black_box(Persona::all()?);
        Ok(())
    })?;
    medir("insertar 1 fila", 200, || {
        Persona::insert(set! { "nombre" => "z", "email" => "z" })?;
        Ok(())
    })?;
    fs::remove_dir_all(dir)?;
    Ok(())
}
