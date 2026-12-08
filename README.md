# Sistema de Asistencia Escolar

Aplicación web full-stack para la gestión y control de asistencia escolar, alumnos, docentes y sesiones académicas.

## Tecnologías utilizadas
- **Lenguaje y Framework:** Rust (Leptos + Axum)
- **Base de datos:** PostgreSQL con migraciones SQL
- **Pruebas:** Playwright (End-to-End)

## Estructura del proyecto
- `src/`: Lógica del servidor, modelos y vistas de la aplicación.
- `migrations/`: Scripts SQL de creación de tablas, turnos e índices.
- `end2end/`: Pruebas automatizadas.