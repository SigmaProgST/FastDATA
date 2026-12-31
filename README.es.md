# FastDATA
### Version 0.1.0
[English](README.md) | **Español**
generar migraciones a SQLite a partir de structs in Rust, inspirado en el principio de diseño de Django 🐍.

## Principio de diseño 📐
Practicidad y seguridad referencial a la hora de escribir y mantener código Rust para el modelamiento y mantenimiento de bases de datos en SQLite 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## Qué hace ✅
* Define tablas en código Rust usando struct con la macro #[derive(Model)].
* Crea, elimina o modifica las tablas definidas con la macro #[derive(Model)].
* Modifica o elimina columnas de las tablas definidas con la macro #[derive(Model)].
* Detecta cambios y general el .sql correspondiente.
* Guarda los cambios de cada migración en una carpeta denominada snapshost dentro de su proyecto.
* Aplica las migraciones pendientes.

## Qué NO hace ❌
* Manipular datos ya creados (Cualquier modificación de sobre una tabla o columna nueva se trata de eliminar y crear puramente).
* No soporta índices ni triggers.
* La reconstrucción de tablas no conserva lo que se haya modificado a mano en la base de datos.

## Objetivos 🎯
### Corto plazo
* Adicionar soporte para valores por defécto.
* Renombre explícito sin perder datos.
* Soporte a llaves foráneas, índices y triggers.
* CLI con makemigrations y migrate.
### Mediano plazo
* Consultas, inserciones y modificaciones atómicas y seguras desde los modelos.
* Lectura de esquema de bases existentes.
### Mediano plazo
* CLI para administración de aplicaciones web e integración con APIs externas.

