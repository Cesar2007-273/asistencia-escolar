
use axum::{
    extract::{Extension, Path},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Alumno {
    pub id: i64,
    pub matricula: String,
    pub nombre: String,
    pub apellido_paterno: String,
    pub apellido_materno: Option<String>,
    pub fecha_nacimiento: Option<String>,
    pub activo: bool,
}

#[derive(Debug, Deserialize)]
pub struct NuevoAlumno {
    pub matricula: String,
    pub nombre: String,
    pub apellido_paterno: String,
    pub apellido_materno: Option<String>,
    pub fecha_nacimiento: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ActualizarAlumno {
    pub matricula: String,
    pub nombre: String,
    pub apellido_paterno: String,
    pub apellido_materno: Option<String>,
    pub fecha_nacimiento: Option<String>,
}

// ==========================================
// LISTAR ALUMNOS
// ==========================================
pub async fn listar(
    Extension(pool): Extension<PgPool>,
) -> Result<Json<Vec<Alumno>>, StatusCode> {
    let alumnos = sqlx::query_as::<_, Alumno>(
        r#"
        SELECT
            id,
            matricula,
            nombre,
            apellido_paterno,
            apellido_materno,
            fecha_nacimiento::text AS fecha_nacimiento,
            activo
        FROM alumnos
        ORDER BY apellido_paterno, apellido_materno, nombre
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(alumnos))
}

// ==========================================
// REGISTRAR ALUMNO
// ==========================================
pub async fn crear(
    Extension(pool): Extension<PgPool>,
    Json(nuevo): Json<NuevoAlumno>,
) -> Result<(StatusCode, Json<Alumno>), StatusCode> {
    let matricula = nuevo.matricula.trim();
    let nombre = nuevo.nombre.trim();
    let apellido_paterno = nuevo.apellido_paterno.trim();

    if matricula.is_empty() || nombre.is_empty() || apellido_paterno.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let alumno = sqlx::query_as::<_, Alumno>(
        r#"
        INSERT INTO alumnos (
            matricula,
            nombre,
            apellido_paterno,
            apellido_materno,
            fecha_nacimiento
        )
        VALUES ($1, $2, $3, $4, $5::date)
        RETURNING
            id,
            matricula,
            nombre,
            apellido_paterno,
            apellido_materno,
            fecha_nacimiento::text AS fecha_nacimiento,
            activo
        "#,
    )
    .bind(matricula)
    .bind(nombre)
    .bind(apellido_paterno)
    .bind(nuevo.apellido_materno.as_deref())
    .bind(nuevo.fecha_nacimiento.as_deref())
    .fetch_one(&pool)
    .await
    .map_err(|error| {
        if let sqlx::Error::Database(db_error) = &error {
            if db_error.code().as_deref() == Some("23505") {
                return StatusCode::CONFLICT;
            }
        }
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok((StatusCode::CREATED, Json(alumno)))
}

// ==========================================
// EDITAR ALUMNO
// ==========================================
pub async fn actualizar(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Json(datos): Json<ActualizarAlumno>,
) -> Result<Json<Alumno>, StatusCode> {
    let matricula = datos.matricula.trim();
    let nombre = datos.nombre.trim();
    let apellido_paterno = datos.apellido_paterno.trim();

    if matricula.is_empty() || nombre.is_empty() || apellido_paterno.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let resultado = sqlx::query_as::<_, Alumno>(
        r#"
        UPDATE alumnos
        SET
            matricula = $1,
            nombre = $2,
            apellido_paterno = $3,
            apellido_materno = $4,
            fecha_nacimiento = $5::date
        WHERE id = $6
        RETURNING
            id,
            matricula,
            nombre,
            apellido_paterno,
            apellido_materno,
            fecha_nacimiento::text AS fecha_nacimiento,
            activo
        "#,
    )
    .bind(matricula)
    .bind(nombre)
    .bind(apellido_paterno)
    .bind(datos.apellido_materno.as_deref())
    .bind(datos.fecha_nacimiento.as_deref())
    .bind(id)
    .fetch_one(&pool)
    .await;

    match resultado {
        Ok(alumno) => Ok(Json(alumno)),
        Err(sqlx::Error::RowNotFound) => Err(StatusCode::NOT_FOUND),
        Err(sqlx::Error::Database(db_error))
            if db_error.code().as_deref() == Some("23505") =>
        {
            Err(StatusCode::CONFLICT)
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// ==========================================
// DAR DE BAJA ALUMNO
// ==========================================
pub async fn dar_de_baja(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Alumno>, StatusCode> {
    let resultado = sqlx::query_as::<_, Alumno>(
        r#"
        UPDATE alumnos
        SET activo = FALSE
        WHERE id = $1
        RETURNING
            id,
            matricula,
            nombre,
            apellido_paterno,
            apellido_materno,
            fecha_nacimiento::text AS fecha_nacimiento,
            activo
        "#,
    )
    .bind(id)
    .fetch_one(&pool)
    .await;

    match resultado {
        Ok(alumno) => Ok(Json(alumno)),
        Err(sqlx::Error::RowNotFound) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

