use leptos::prelude::*;
use serde::{Deserialize, Serialize};

// ==========================================
// MODELOS DE CATÁLOGOS
// ==========================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct Carrera {
    pub id: i64,
    pub clave: String,
    pub nombre: String,
    pub activa: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct GrupoVista {
    pub id: i64,
    pub nombre: String,
    pub carrera_id: i64,
    pub carrera_nombre: String,
    pub activo: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct MateriaVista {
    pub id: i64,
    pub clave: String,
    pub nombre: String,
    pub carrera_id: i64,
    pub carrera_nombre: String,
    pub activa: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct Periodo {
    pub id: i64,
    pub tipo: String,
    pub anio: i32,
    pub fecha_inicio: String,
    pub fecha_fin: String,
    pub activo: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct UsuarioVista {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub rol: String,
    pub activo: bool,
}

// ==========================================
// SERVER FUNCTIONS: CARRERAS
// ==========================================

#[server]
pub async fn obtener_carreras() -> Result<Vec<Carrera>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    sqlx::query_as::<_, Carrera>(
        "SELECT id, clave, nombre, activa FROM carreras ORDER BY nombre",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn crear_carrera(clave: String, nombre: String) -> Result<Carrera, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let clave = clave.trim().to_uppercase();
    let nombre = nombre.trim().to_string();

    if clave.is_empty() || nombre.is_empty() {
        return Err(ServerFnError::new("La clave y el nombre de la carrera son obligatorios."));
    }

    sqlx::query_as::<_, Carrera>(
        "INSERT INTO carreras (clave, nombre) VALUES ($1, $2) RETURNING id, clave, nombre, activa",
    )
    .bind(&clave)
    .bind(&nombre)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Error al guardar carrera: {e}")))
}

// ==========================================
// SERVER FUNCTIONS: GRUPOS
// ==========================================

#[server]
pub async fn obtener_grupos() -> Result<Vec<GrupoVista>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    sqlx::query_as::<_, GrupoVista>(
        r#"
        SELECT g.id, g.nombre, g.carrera_id, c.nombre AS carrera_nombre, g.activo
        FROM grupos g
        JOIN carreras c ON c.id = g.carrera_id
        ORDER BY c.nombre, g.nombre
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn crear_grupo(nombre: String, carrera_id: i64) -> Result<GrupoVista, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let nombre = nombre.trim().to_uppercase();
    if nombre.is_empty() || carrera_id <= 0 {
        return Err(ServerFnError::new("El nombre del grupo y la carrera son obligatorios."));
    }

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO grupos (nombre, carrera_id) VALUES ($1, $2) RETURNING id",
    )
    .bind(&nombre)
    .bind(carrera_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Error al guardar grupo: {e}")))?;

    sqlx::query_as::<_, GrupoVista>(
        r#"
        SELECT g.id, g.nombre, g.carrera_id, c.nombre AS carrera_nombre, g.activo
        FROM grupos g
        JOIN carreras c ON c.id = g.carrera_id
        WHERE g.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

// ==========================================
// SERVER FUNCTIONS: MATERIAS
// ==========================================

#[server]
pub async fn obtener_materias() -> Result<Vec<MateriaVista>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    sqlx::query_as::<_, MateriaVista>(
        r#"
        SELECT m.id, m.clave, m.nombre, m.carrera_id, c.nombre AS carrera_nombre, m.activa
        FROM materias m
        JOIN carreras c ON c.id = m.carrera_id
        ORDER BY c.nombre, m.nombre
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn crear_materia(
    clave: String,
    nombre: String,
    carrera_id: i64,
) -> Result<MateriaVista, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let clave = clave.trim().to_uppercase();
    let nombre = nombre.trim().to_string();

    if clave.is_empty() || nombre.is_empty() || carrera_id <= 0 {
        return Err(ServerFnError::new("Clave, nombre y carrera son obligatorios."));
    }

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO materias (clave, nombre, carrera_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&clave)
    .bind(&nombre)
    .bind(carrera_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Error al guardar materia: {e}")))?;

    sqlx::query_as::<_, MateriaVista>(
        r#"
        SELECT m.id, m.clave, m.nombre, m.carrera_id, c.nombre AS carrera_nombre, m.activa
        FROM materias m
        JOIN carreras c ON c.id = m.carrera_id
        WHERE m.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

// ==========================================
// SERVER FUNCTIONS: PERIODOS ESCOLARES (RF-03)
// ==========================================

#[server]
pub async fn obtener_periodos() -> Result<Vec<Periodo>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    sqlx::query_as::<_, Periodo>(
        r#"
        SELECT id, tipo, anio, fecha_inicio::text AS fecha_inicio, fecha_fin::text AS fecha_fin, activo
        FROM periodos
        ORDER BY anio DESC, tipo DESC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn activar_periodo(periodo_id: i64) -> Result<(), ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let mut tx = pool.begin().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    // Desactiva el periodo actual y activa el seleccionado en una sola transacción
    sqlx::query("UPDATE periodos SET activo = FALSE WHERE activo = TRUE")
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    sqlx::query("UPDATE periodos SET activo = TRUE WHERE id = $1")
        .bind(periodo_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    tx.commit().await.map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}