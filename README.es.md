# FastDATA
### VERSION 0.1.3
[English](README.md) | **Español**

FastDATA es un ORM ligero para Rust sobre SQLite. Define tus tablas mediante `struct` y `#[derive(Model)]`; después puedes insertar, consultar, actualizar y eliminar registros con una API tipada y filtros componibles, sin escribir SQL para las operaciones habituales.

## Índice

- [Requisitos](#requisitos)
- [Instalación del CLI](#instalación-del-cli)
- [Inicio rápido](#inicio-rápido)
- [Configuración](#configuración-fastdatatoml)
- [Modelos y tipos de datos](#modelos-y-tipos-de-datos)
- [Consultas y operadores](#consultas-y-operadores)
- [CRUD](#crud)
- [Migraciones](#migraciones)
- [Integridad y seguridad](#integridad-y-seguridad)
- [CLI: comandos](#cli-comandos)
- [API de bajo nivel y transacciones](#api-de-bajo-nivel-y-transacciones)
- [Estructura recomendada](#estructura-recomendada-del-proyecto)
- [Limitaciones y advertencias](#limitaciones-y-advertencias)

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/57dc4d52-e323-4948-a6fd-eaea42b6c0fb" />

## Requisitos

- Rust **1.85 o posterior** (el workspace usa Rust edition 2024).
- Cargo, incluido con Rust.
- Un compilador C compatible con tu plataforma. `rusqlite` se compila con la característica `bundled`, que incluye SQLite.
- Sistema de archivos con permisos de lectura/escritura en el proyecto y en la ruta configurada para la base de datos.

FastDATA usa SQLite; actualmente `driver = "sqlite"` es el único driver admitido.

## Instalación del CLI

Clona o descarga este repositorio. Desde la carpeta raíz del repositorio (la que contiene `Cargo.toml` y `fastdata_cli/`), instala el ejecutable:

```bash
cargo install --path ./fastdata_cli
```

Comprueba que está disponible:

```bash
fastdata help
```

Si prefieres no instalarlo globalmente, ejecútalo desde el repositorio:

```bash
cargo run -p fastdata_cli -- help
cargo run -p fastdata_cli -- init
```

> Los comandos `fastdata ...` se ejecutan desde la raíz de **tu aplicación**, no desde la carpeta del repositorio FastDATA, salvo cuando instalas o compilas el CLI.

### Añadir la biblioteca a una aplicación

En el `Cargo.toml` de tu aplicación, agrega la dependencia. Ajusta la ruta a la ubicación real del repositorio:

```toml
[dependencies]
fastdata = { path = "../FastDATA/fastdata" }
```

El CLI y la biblioteca son componentes separados: instalar el CLI no agrega automáticamente la dependencia a tu aplicación.

## Inicio rápido

### 1. Crea una aplicación Rust

```bash
cargo new tienda
cd tienda
```

Agrega la dependencia `fastdata` a `Cargo.toml` como se indicó arriba.

### 2. Inicializa FastDATA

```bash
fastdata init
```

Esto crea `fastdata.toml` en el directorio de trabajo actual. Si el archivo ya existe, `init` falla sin tocarlo.

### 3. Define modelos

En `src/main.rs`:

```rust
use fastdata::prelude::*;

#[derive(Debug, Default, Model)]
#[table_name = "users"]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    email: String,
    name: String,
    role: Option<String>,
    age: i32,
    active: bool,
    phone: Option<String>,
}

fn main() -> fastdata::Result<()> {
    Ok(())
}
```

`#[derive(Model)]` implementa el mapeo y genera métodos de consulta por campo. `#[table_name]` es opcional; sin él, el nombre de la tabla es el nombre del `struct` en minúsculas.

### 4. Comprueba qué modelos detecta el CLI

```bash
fastdata models
```

El CLI analiza los archivos `.rs` indicados en `[models].paths`; no compila el proyecto para descubrir los modelos. Si no aparece un modelo, revisa las rutas y las restricciones de descubrimiento descritas en [Configuración](#configuración-fastdatatoml).

### 5. Genera y aplica la primera migración

```bash
fastdata migrate make
fastdata migrate up
```

`make` crea el SQL y un snapshot del cambio de esquema. `up` aplica las migraciones pendientes a la base configurada.

### 6. Inserta y consulta datos

Añade dentro de `main`:

```rust
fn main() -> fastdata::Result<()> {
    let user = User::insert((
        ("email", "ana@example.com"),
        ("name", "Ana"),
        ("age", 28_i32),
        ("active", true),
    ))?;

    println!("Creado: {user:?}");

    let active_adults = User::active(true)
        .AND(User::age__gte(18))
        .order_by_asc("name")
        .all()?;

    for user in active_adults {
        println!("{}", user.name);
    }
    Ok(())
}
```

Ejecuta la aplicación con `cargo run` desde la raíz de `tienda`.

## Configuración: `fastdata.toml`

El archivo se busca en el directorio de trabajo y en sus carpetas superiores. La plantilla creada por `fastdata init` es:

```toml
[database]
path_database = "./database/app.db"
driver = "sqlite"

[project]
language = "es"

[migrations]
path = "."

[models]
paths = ["src"]
```

| Clave | Obligatoria | Descripción |
|---|---:|---|
| `[database].path_database` | No | Ruta de SQLite. Por defecto `./database/app.db`; relativa a la raíz del proyecto. |
| `[database].driver` | No | Debe ser `sqlite`. Es el único driver soportado. |
| `[project].language` | No | Metadato reservado; actualmente no cambia el comportamiento. |
| `[models].paths` | No | Lista de archivos `.rs` y/o carpetas que el CLI inspecciona. Por defecto `src`. |

Puedes configurar más de una ruta:

```toml
[models]
paths = ["src/models", "src/audit.rs"]
```

Las carpetas se recorren recursivamente. Para seleccionar otro archivo de configuración, define `FASTDATA_CONFIG` con su ruta:

```bash
# Linux/macOS
FASTDATA_CONFIG=./config/fastdata.toml fastdata config

# PowerShell
$env:FASTDATA_CONFIG = ".\config\fastdata.toml"
fastdata config
```

El archivo de configuración debe estar presente para `config`, `models` y las operaciones de migración, así como para las operaciones de base de datos de la API. Ejecuta `fastdata init` primero.

### Rutas del proyecto

La **raíz del proyecto** es la carpeta que contiene `fastdata.toml`. FastDATA lo busca en la carpeta actual y en las superiores, y resuelve contra esa raíz todas las rutas relativas (base de datos, migraciones y modelos). El CLI, la API y las macros usan las mismas carpetas desde cualquier subdirectorio. No se guardan rutas absolutas, así que puedes mover o renombrar el proyecto.

| Clave | Por defecto | Descripción |
|---|---|---|
| `[migrations].path` | `.` | Carpeta que contiene `migrations/` y `snapshots/`. |
| `[project].root` | `.` | Raíz, relativa a la carpeta del archivo. Útil si `FASTDATA_CONFIG` apunta a una subcarpeta (`root = ".."`). |

Si ejecutas un binario desde fuera del proyecto, define `FASTDATA_CONFIG`.

Al añadir un campo obligatorio a una tabla con filas, estas reciben `0`, `0.0`, `''` o un blob vacío. Los `insert` posteriores deben seguir enviando el campo. Si el campo es `#[unique]` y hay más de una fila, la migración falla y no cambia nada.

## Modelos y tipos de datos

### Atributos admitidos

```rust
#[derive(Debug, Default, Model)]
#[table_name = "products"]
struct Product {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    sku: String,
    name: String,
    price: f64,
    stock: u32,
    image: Option<Vec<u8>>,
}
```

| Atributo | Efecto / regla |
|---|---|
| `#[derive(Model)]` | Implementa `fastdata::Model` y genera los métodos estáticos del modelo. |
| `#[table_name = "..."]` | Define el nombre SQL de la tabla. Por defecto se usa el `struct` en minúsculas. |
| `#[pk]` | Marca la clave primaria. Solo se admite una por modelo; no se admiten claves compuestas. No puede ser `Option<T>`. |
| `#[unique]` | Crea una restricción de unicidad para la columna. |
| `#[autoincrement]` | Autogenera un entero; requiere `#[pk]` y un tipo entero. |

### Tipos de campos

| Tipo Rust | Tipo de columna FastDATA |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `usize` | `Int` |
| `String` | `Text` |
| `bool` | `Bool` |
| `f32`, `f64` | `Float` |
| `Vec<u8>` | `Blob` |
| `fastdata::Value` (o `Value` importado) | `Any` |
| `Option<T>` de cualquiera de los tipos anteriores | Columna nullable del tipo interior |

Los campos `Option<T>` pueden contener `None`, que se almacena como `NULL`. Los campos no opcionales son obligatorios al insertar, salvo los campos autoincrementales omitidos para que SQLite los genere.

No uses estos nombres como campos del modelo porque colisionan con métodos generados: `all`, `create`, `insert`, `delete`, `query`, `order_by_asc`, `order_by_desc`, `limit`, `schema`, `to_values`, `from_row`.

## Consultas y operadores

FastDATA ofrece dos niveles de consulta:

1. **API fluida tipada**: métodos generados a partir de los nombres de campo (`User::age__gte(18)`). Es la opción más cómoda para consultas habituales.
2. **Expresiones `Q`**: útil para construir filtros reutilizables o dinámicos (`Q::gte("age", 18)`).

Una consulta se construye primero y se ejecuta al llamar `.all()`, `.first()`, `.update()` o `.delete()`.

### Comparadores disponibles

Para un campo `age`:

| Método | Significado |
|---|---|
| `User::age(value)` / `age__eq(value)` | Igualdad. `age(value)` es el atajo. |
| `age__ne(value)` | Distinto. |
| `age__gt(value)`, `age__gte(value)` | Mayor / mayor o igual. |
| `age__lt(value)`, `age__lte(value)` | Menor / menor o igual. |
| `age__between(min, max)` | Rango inclusivo. |
| `age__is_in(iter)` / `age__not_in(iter)` | Está / no está en una colección. |
| `age__is_null()` / `age__is_not_null()` | Es `NULL` / no es `NULL`. |
| `name__contains(text)` | Contiene el texto; `%` y `_` se tratan literalmente. |
| `name__like(pattern)` | Patrón SQL `LIKE`; `%` y `_` son comodines. |

`contains` y `like` usan la comparación `LIKE` de SQLite. No prometen normalización Unicode ni eliminación de tildes.

### AND / OR y anidamiento

Puedes encadenar condiciones de forma legible. Las combinaciones se agrupan de izquierda a derecha; usa paréntesis mediante una consulta anidada para expresar precedencia explícita:

```rust
// active AND age >= 18
let adults = User::active(true)
    .AND(User::age__gte(18))
    .all()?;

// active AND (adult OR admin)
let allowed = User::active(true)
    .AND(
        User::age__gte(18)
            .OR(User::role("admin"))
    )
    .all()?;

// (active OR admin) AND age >= 18
let other = User::active(true)
    .OR(User::role("admin"))
    .AND(User::age__gte(18))
    .all()?;
```

La última expresión se interpreta como `(active OR admin) AND age >= 18`, no como `active OR (admin AND age >= 18)`. `AND` y `OR` aceptan otra consulta del mismo modelo o una expresión `Q`/`Filter`. No anides dentro de `AND`/`OR` consultas que ya tengan `order_by` o `limit`; el motor rechaza esa combinación para evitar perder esos modificadores.

### API `Q` para filtros dinámicos

```rust
use fastdata::prelude::*;

let condition = Q::eq("active", true)
    .AND(
        Q::gte("age", 18)
            .OR(Q::eq("role", "admin"))
    );

let users = User::query(condition)
    .order_by_asc("name")
    .limit(50)
    .all()?;
```

También se pueden combinar expresiones con `.and(...)` / `.or(...)` o con los operadores `&` / `|` de `Filter`.

### Filtros opcionales

```rust
let min_age: Option<i32> = Some(18);
let role: Option<&str> = None;

let mut query = User::active(true);
if let Some(age) = min_age {
    query = query.AND(User::age__gte(age));
}
if let Some(role) = role {
    query = query.AND(User::role(role));
}
let result = query.all()?;
```

### Orden, límite y lectura

```rust
let sorted = User::order_by_asc("name").all()?;
let newest = User::order_by_desc("id").limit(20).all()?;
let first = User::email("ana@example.com").first()?; // Result<Option<User>>
let all = User::all()?;                              // Result<Vec<User>>
```

`first()` limita a una fila y, si no definiste orden, usa la clave primaria ascendente cuando existe. Los nombres de columna de `order_by_*` se validan contra el esquema.

## CRUD

Los ejemplos siguientes suponen el modelo `User` definido antes y se ejecutan dentro de una función que devuelve `fastdata::Result<()>`.

### Crear

Con un `struct` completo:

```rust
let created = User::create(User {
    email: "ana@example.com".into(),
    name: "Ana".into(),
    age: 28,
    active: true,
    ..Default::default()
})?;
```

Con pares campo/valor (tuplas o `set!`):

```rust
let created = User::insert(set! {
    "email" => "luis@example.com",
    "name" => "Luis",
    "age" => 17_i32,
    "active" => true,
})?;

// También se acepta una tupla de pares:
let another = User::insert((("email", "eva@example.com"), ("name", "Eva"), ("age", 22_i32), ("active", true)))?;
```

Ambas formas devuelven el registro persistido (`User`), incluyendo la clave autogenerada. Los campos opcionales omitidos se guardan como `NULL`; los demás campos requeridos deben proporcionarse.

### Leer

```rust
let users = User::all()?;
let one = User::id(1_i64).first()?;
let team = User::role__is_in(["admin", "editor"]).all()?;
let no_phone = User::phone__is_null().all()?;
let names = User::name__contains("an").order_by_asc("name").limit(25).all()?;
```

### Actualizar

```rust
// Un registro
let changed = User::id(created.id)
    .update(set! { "name" => "Ana María", "age" => 29_i32 })?;

// Todos los que cumplan la condición; devuelve filas modificadas
let disabled = User::age__lt(18)
    .update(set! { "active" => false })?;

// Asignar y limpiar un campo nullable
User::id(created.id).update(set! { "phone" => "3001234567" })?;
User::id(created.id).update(set! { "phone" => None::<String> })?;
```

### Eliminar

```rust
let deleted = User::id(created.id).delete()?;
let inactive_deleted = User::active(false).delete()?;
```

`update` y `delete` devuelven el número de filas afectadas. **Afectan todas las filas coincidentes**; no admiten `.order_by_*()` ni `.limit()`. Comprueba el filtro antes de ejecutar una operación masiva.

## Migraciones

FastDATA mantiene dos carpetas en la raíz del proyecto:

- `migrations/`: archivos SQL numerados, por ejemplo `0001.sql`.
- `snapshots/`: operaciones/cambios de esquema en JSON asociados a cada migración.

Flujo normal:

```bash
# Después de crear o modificar #[derive(Model)]
fastdata models       # inspecciona el esquema detectado
fastdata migrate make # genera una migración si hay cambios
# Revisa el SQL y respalda la base antes de continuar
fastdata migrate up   # aplica las migraciones pendientes
```

Si no hay cambios, `migrate make` informa que el esquema está actualizado y no crea otra migración. No edites los snapshots manualmente.

### Cambios que requieren atención

| Cambio del modelo | Consideración |
|---|---|
| Añadir una columna nullable (`Option<T>`) | Normalmente puede agregarse a una tabla existente. Revisa siempre el SQL generado. |
| Añadir una columna obligatoria a una tabla que ya contiene filas | Las filas existentes se rellenan con el valor vacío del tipo (ver Rutas del proyecto). |
| Eliminar una columna | La migración elimina esa columna y sus datos. |
| Eliminar un modelo del conjunto detectado | Puede generar `DROP TABLE`; los datos de esa tabla se pierden. |
| Cambiar nombre de campo/tabla | No asumas que se detectará como renombrado; inspecciona el SQL. Un cambio de nombre interpretado como eliminación/creación puede perder datos. |

Haz una copia de `database/app.db` (o de la ruta configurada) antes de aplicar cambios destructivos. El CLI muestra advertencias para operaciones `Drop` y `DropColumn` detectadas en la migración recién creada.

## Integridad y seguridad

Cada migración nueva se guarda con un snapshot **sellado**: contiene el SHA-256 de su archivo `.sql`, el del snapshot anterior y un sello sobre su propio contenido.

| Situación | Resultado |
|---|---|
| Se edita un `.sql` o un snapshot sellado | `verify`, `make` y `up` fallan. |
| Falta un eslabón o hay huecos en la numeración | `verify`, `make` y `up` fallan. |
| Cambia un archivo que ya se aplicó a una base | `up` falla; `_migrations` guarda su checksum. |
| Dos procesos generan a la vez | El segundo falla por `snapshots/.lock`. |
| Git convierte los saltos de línea a CRLF | No se considera alteración. |

Los archivos nunca se sobrescriben y se publican de forma atómica. Los proyectos creados con versiones anteriores siguen funcionando: sus snapshots sin sello se aceptan solo **antes** del primero sellado, y no se pueden verificar hasta que exista uno.

El sello detecta cambios accidentales o no revisados, **no es una firma digital**: quien pueda reescribir toda la cadena puede volver a sellarla. Mantén `migrations/` y `snapshots/` en Git.

## CLI: comandos

Todos los comandos se ejecutan en el directorio del proyecto que contiene `fastdata.toml`, excepto la instalación/compilación del CLI.

| Comando | Función | Requiere configuración |
|---|---|---:|
| `fastdata help` | Muestra la ayuda breve. | No |
| `fastdata init` | Crea `fastdata.toml` con valores predeterminados; nunca sobrescribe. | No |
| `fastdata config` | Carga y muestra driver, ruta de base, idioma y rutas de modelos. | Sí |
| `fastdata models` | Detecta modelos y muestra tabla y columnas. | Sí |
| `fastdata migrate make` | Detecta modelos y genera SQL/snapshot si el esquema cambió. | Sí |
| `fastdata migrate up` | Verifica el historial y aplica las migraciones pendientes. | Sí |
| `fastdata migrate verify` | Comprueba sellos, cadena y archivos SQL sin abrir la base. | Sí |
| `fastdata migrate` | Alias de `fastdata migrate up`. | Sí |

Ejemplos de uso en un proyecto:

```bash
cd /ruta/a/tienda
fastdata init
fastdata config
fastdata models
fastdata migrate make
fastdata migrate up
```

En una terminal interactiva el CLI resalta el SQL generado y muestra un indicador de progreso. La salida redirigida es texto plano; `NO_COLOR=1` desactiva los colores. En la consola clásica de Windows (sin Windows Terminal) se muestra sin color.

Los errores se imprimen en stderr y el proceso termina con código distinto de cero. Actualmente los mensajes del CLI están principalmente en español.

## API de bajo nivel y transacciones

Para escenarios donde necesitas controlar una conexión, la biblioteca expone `Database`, `Filter`/`Q` y `Objects`:

```rust
use fastdata::{Database, Filter, Model};

let mut db = Database::connect()?;
let rows = db.select::<User>(Filter::eq("active", true))?;
let id = db.insert::<User>((("email", "db@example.com"), ("name", "DB"), ("age", 20_i32), ("active", true)))?;
let changed = db.update::<User>((("active", false),), Filter::eq("id", id))?;
let removed = db.delete::<User>(Filter::eq("id", id))?;
```

La API `Database` trabaja con filtros y filas de bajo nivel (`Vec<Value>`/`Row`) en operaciones como `select`; para recibir modelos tipados puedes usar los métodos estáticos del modelo o `db.model::<User>()` (`Objects`):

```rust
let mut users = db.model::<User>();
let typed: Vec<User> = users.all_typed()?;
let first: Option<User> = users.filter(Filter::eq("active", true)).first_typed()?;
```

Transacción explícita:

```rust
let mut db = Database::connect()?;
db.transaction(|tx| {
    tx.insert::<User>((("email", "tx@example.com"), ("name", "Tx"), ("age", 30_i32), ("active", true)))?;
    Ok(())
})?;
```

Si el closure devuelve `Err`, la transacción se revierte. Nota: los métodos estáticos generados (`User::insert`, `User::update` vía consulta, etc.) usan su propia conexión y no se ejecutan dentro de la transacción `tx`; usa los métodos de `tx`/`Database` para mantener las operaciones en la misma transacción.

## Estructura recomendada del proyecto

```text
tienda/
├── Cargo.toml
├── Cargo.lock
├── fastdata.toml
├── migrations/
│   ├── 0001.sql
│   └── ...
├── snapshots/
│   ├── 0001.json
│   └── ...
├── database/
│   └── app.db          # datos locales; normalmente ignorar en Git
└── src/
    ├── main.rs
    └── models/
        └── user.rs     # si configuras paths = ["src"]
```

Versiona `Cargo.toml`, `Cargo.lock`, `fastdata.toml`, `migrations/` y `snapshots/`. Normalmente añade `database/` al `.gitignore` para no versionar datos locales. Mantén las migraciones y snapshots en Git para que otros entornos puedan reproducir el esquema.

## Limitaciones y advertencias

- La API estática reutiliza una conexión por hilo en modo WAL. Cada escritura queda confirmada en disco al instante; el volcado al archivo `.db` se hace en segundo plano cuando las escrituras hacen una pausa de 50 ms (como máximo cada segundo) y al salir normalmente. Para respaldar una base en uso, copia también el archivo `-wal` o usa `.backup` de SQLite.
- Solo SQLite; no hay relaciones ORM, claves foráneas automáticas ni índices personalizados expuestos por los atributos del modelo.
- No hay paginación `offset` ni método de conteo dedicado en la API fluida.
- `update` y `delete` masivos no aceptan orden ni límite.
- Las consultas estáticas del modelo usan su propia conexión; no participan automáticamente en una transacción `Database` existente.
- El descubrimiento del CLI analiza código fuente Rust, no el resultado de la compilación. No detecta modelos generados por otras macros y no trata los bloques `#[cfg(test)]` como modelos de aplicación.
- Revisa siempre las migraciones generadas, especialmente si eliminan o cambian columnas/tablas.

## Licencia

Consulta [LICENSE](LICENSE).
