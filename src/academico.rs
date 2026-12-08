use leptos::prelude::*;
use serde::{Deserialize, Serialize};

// ==========================================
// ESTRUCTURAS DE DATOS ACADÉMICOS Y ALUMNOS
// ==========================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct UsuarioVista {
    pub id: i64,
    pub nombre_completo: String,
    pub correo: String,
    pub rol: String,
    pub activo: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct AsignacionVista {
    pub id: i64,
    pub docente_id: i64,
    pub docente_nombre: String,
    pub materia_id: i64,
    pub materia_clave: String,
    pub materia_nombre: String,
    pub grupo_id: i64,
    pub grupo_nombre: String,
    pub carrera_clave: String,
    pub periodo_id: i64,
    pub periodo_texto: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct AlumnoCompleto {
    pub id: i64,
    pub matricula: String,
    pub nombre: String,
    pub apellido_paterno: String,
    pub apellido_materno: Option<String>,
    pub fecha_nacimiento: Option<String>,
    pub carrera_id: Option<i64>,
    pub carrera_clave: Option<String>,
    pub grupo_id: Option<i64>,
    pub grupo_nombre: Option<String>,
    pub semestre: i16,
    pub turno: String,
    pub modalidad: String,
    pub activo: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlumnosPagina {
    pub items: Vec<AlumnoCompleto>,
    pub total: i64,
    pub pagina: i64,
    pub por_pagina: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResultadoImportacionCsv {
    pub procesados: usize,
    pub omitidos: usize,
    pub errores: Vec<String>,
}

// ==========================================
// SERVER FUNCTIONS: DOCENTES
// ==========================================

#[server]
pub async fn obtener_docentes() -> Result<Vec<UsuarioVista>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let lista = sqlx::query_as::<_, UsuarioVista>(
        r#"
        SELECT
            id,
            nombre AS nombre_completo,
            COALESCE(correo, '') AS correo,
            rol::text AS rol,
            activo
        FROM usuarios
        WHERE rol::text = 'DOCENTE'
        ORDER BY nombre ASC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(lista)
}

#[server]
pub async fn crear_docente(
    nombre_completo: String,
    correo: String,
    password: String,
) -> Result<UsuarioVista, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let nombre = nombre_completo.trim().to_string();
    let correo_clean = correo.trim().to_lowercase();
    let pass_clean = if password.trim().is_empty() {
        "123456".to_string()
    } else {
        password.trim().to_string()
    };

    if nombre.is_empty() || correo_clean.is_empty() {
        return Err(ServerFnError::new(
            "El nombre completo y el correo son obligatorios.",
        ));
    }

    let nuevo = sqlx::query_as::<_, UsuarioVista>(
        r#"
        INSERT INTO usuarios (nombre, correo, rol, password_hash, activo)
        VALUES ($1, $2, 'DOCENTE', $3, TRUE)
        RETURNING
            id,
            nombre AS nombre_completo,
            COALESCE(correo, '') AS correo,
            rol::text AS rol,
            activo
        "#,
    )
    .bind(&nombre)
    .bind(&correo_clean)
    .bind(&pass_clean)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(nuevo)
}

// ==========================================
// SERVER FUNCTIONS: ASIGNACIONES
// ==========================================

#[server]
pub async fn obtener_asignaciones() -> Result<Vec<AsignacionVista>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let lista = sqlx::query_as::<_, AsignacionVista>(
        r#"
        SELECT
            a.id,
            a.docente_id,
            u.nombre AS docente_nombre,
            a.materia_id,
            m.clave AS materia_clave,
            m.nombre AS materia_nombre,
            a.grupo_id,
            g.nombre AS grupo_nombre,
            c.clave AS carrera_clave,
            a.periodo_id,
            (p.tipo || ' ' || p.anio::text) AS periodo_texto
        FROM asignaciones a
        JOIN usuarios u ON u.id = a.docente_id
        JOIN materias m ON m.id = a.materia_id
        JOIN grupos g ON g.id = a.grupo_id
        JOIN carreras c ON c.id = g.carrera_id
        JOIN periodos p ON p.id = a.periodo_id
        ORDER BY p.activo DESC, u.nombre ASC, m.nombre ASC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(lista)
}

#[server]
pub async fn crear_asignacion(
    docente_id: i64,
    materia_id: i64,
    grupo_id: i64,
) -> Result<(), ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    if docente_id <= 0 || materia_id <= 0 || grupo_id <= 0 {
        return Err(ServerFnError::new(
            "Selecciona un docente, una materia y un grupo válidos.",
        ));
    }

    let periodo_id: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM periodos WHERE activo = TRUE ORDER BY id DESC LIMIT 1",
    )
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let periodo_id = periodo_id.ok_or_else(|| {
        ServerFnError::new("No hay ningún periodo escolar activo. Activa uno en Catálogos y Periodos.")
    })?;

    sqlx::query(
        r#"
        INSERT INTO asignaciones (docente_id, materia_id, grupo_id, periodo_id)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(docente_id)
    .bind(materia_id)
    .bind(grupo_id)
    .bind(periodo_id)
    .execute(&pool)
    .await
    .map_err(|e| ServerFnError::new(format!("No se pudo asignar la clase: {}", e)))?;

    Ok(())
}

#[server]
pub async fn eliminar_asignacion(id: i64) -> Result<(), ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    sqlx::query("DELETE FROM asignaciones WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

// ==========================================
// SERVER FUNCTIONS: ALUMNOS COMPLETO, PAGINACIÓN Y CARGA MASIVA
// ==========================================

#[server]
pub async fn obtener_alumnos_completos() -> Result<Vec<AlumnoCompleto>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let lista = sqlx::query_as::<_, AlumnoCompleto>(
        r#"
        SELECT
            al.id,
            al.matricula,
            al.nombre,
            al.apellido_paterno,
            al.apellido_materno,
            al.fecha_nacimiento::text AS fecha_nacimiento,
            al.carrera_id,
            c.clave AS carrera_clave,
            al.grupo_id,
            g.nombre AS grupo_nombre,
            COALESCE(al.semestre, 1)::smallint AS semestre,
            COALESCE(al.turno::text, 'MATUTINO') AS turno,
            COALESCE(al.modalidad::text, 'ESCOLARIZADA') AS modalidad,
            al.activo
        FROM alumnos al
        LEFT JOIN carreras c ON c.id = al.carrera_id
        LEFT JOIN grupos g ON g.id = al.grupo_id
        ORDER BY al.id DESC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(lista)
}

#[server]
pub async fn obtener_alumnos_paginados(
    busqueda: String,
    carrera_id: i64,
    grupo_id: i64,
    pagina: i64,
    por_pagina: i64,
) -> Result<AlumnosPagina, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let busqueda_clean = busqueda.trim().to_string();
    let por_pagina_clean = por_pagina.clamp(10, 100);
    let pagina_clean = pagina.max(1);
    let offset = (pagina_clean - 1) * por_pagina_clean;

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM alumnos al
        WHERE
            ($1 = '' OR UPPER(TRIM(al.matricula)) LIKE '%' || UPPER($1) || '%'
             OR UPPER(al.nombre || ' ' || al.apellido_paterno || ' ' || COALESCE(al.apellido_materno, '')) LIKE '%' || UPPER($1) || '%')
            AND ($2 <= 0 OR al.carrera_id = $2)
            AND ($3 <= 0 OR al.grupo_id = $3)
        "#,
    )
    .bind(&busqueda_clean)
    .bind(carrera_id)
    .bind(grupo_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let items = sqlx::query_as::<_, AlumnoCompleto>(
        r#"
        SELECT
            al.id,
            al.matricula,
            al.nombre,
            al.apellido_paterno,
            al.apellido_materno,
            al.fecha_nacimiento::text AS fecha_nacimiento,
            al.carrera_id,
            c.clave AS carrera_clave,
            al.grupo_id,
            g.nombre AS grupo_nombre,
            COALESCE(al.semestre, 1)::smallint AS semestre,
            COALESCE(al.turno::text, 'MATUTINO') AS turno,
            COALESCE(al.modalidad::text, 'ESCOLARIZADA') AS modalidad,
            al.activo
        FROM alumnos al
        LEFT JOIN carreras c ON c.id = al.carrera_id
        LEFT JOIN grupos g ON g.id = al.grupo_id
        WHERE
            ($1 = '' OR UPPER(TRIM(al.matricula)) LIKE '%' || UPPER($1) || '%'
             OR UPPER(al.nombre || ' ' || al.apellido_paterno || ' ' || COALESCE(al.apellido_materno, '')) LIKE '%' || UPPER($1) || '%')
            AND ($2 <= 0 OR al.carrera_id = $2)
            AND ($3 <= 0 OR al.grupo_id = $3)
        ORDER BY al.matricula ASC, al.id DESC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(&busqueda_clean)
    .bind(carrera_id)
    .bind(grupo_id)
    .bind(por_pagina_clean)
    .bind(offset)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AlumnosPagina {
        items,
        total,
        pagina: pagina_clean,
        por_pagina: por_pagina_clean,
    })
}

#[server]
pub async fn guardar_alumno_completo(
    id: Option<i64>,
    matricula: String,
    nombre: String,
    apellido_paterno: String,
    apellido_materno: String,
    fecha_nacimiento: String,
    carrera_id: i64,
    grupo_id: i64,
    semestre: i16,
    turno: String,
    modalidad: String,
) -> Result<(), ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let matricula = matricula.trim().to_uppercase();
    let nombre = nombre.trim().to_string();
    let apellido_paterno = apellido_paterno.trim().to_string();
    let apellido_materno = if apellido_materno.trim().is_empty() {
        None
    } else {
        Some(apellido_materno.trim().to_string())
    };
    let fecha_nac_opt = if fecha_nacimiento.trim().is_empty() {
        None
    } else {
        Some(fecha_nacimiento.trim().to_string())
    };
    let carrera_opt = if carrera_id > 0 { Some(carrera_id) } else { None };
    let grupo_opt = if grupo_id > 0 { Some(grupo_id) } else { None };
    let semestre_clean = semestre.clamp(1, 12);

    if matricula.is_empty() || nombre.is_empty() || apellido_paterno.is_empty() {
        return Err(ServerFnError::new(
            "Matrícula, nombre y apellido paterno son obligatorios.",
        ));
    }

    if let Some(alumno_id) = id {
        sqlx::query(
            r#"
            UPDATE alumnos
            SET matricula = $1,
                nombre = $2,
                apellido_paterno = $3,
                apellido_materno = $4,
                fecha_nacimiento = $5::date,
                carrera_id = $6,
                grupo_id = $7,
                semestre = $8,
                turno = $9,
                modalidad = $10,
                activo = TRUE
            WHERE id = $11
            "#,
        )
        .bind(&matricula)
        .bind(&nombre)
        .bind(&apellido_paterno)
        .bind(&apellido_materno)
        .bind(&fecha_nac_opt)
        .bind(carrera_opt)
        .bind(grupo_opt)
        .bind(semestre_clean)
        .bind(&turno)
        .bind(&modalidad)
        .bind(alumno_id)
        .execute(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    } else {
        sqlx::query(
            r#"
            INSERT INTO alumnos (
                matricula, nombre, apellido_paterno, apellido_materno,
                fecha_nacimiento, carrera_id, grupo_id, semestre,
                turno, modalidad, activo
            )
            VALUES (
                $1, $2, $3, $4,
                $5::date, $6, $7, $8,
                $9, $10, TRUE
            )
            "#,
        )
        .bind(&matricula)
        .bind(&nombre)
        .bind(&apellido_paterno)
        .bind(&apellido_materno)
        .bind(&fecha_nac_opt)
        .bind(carrera_opt)
        .bind(grupo_opt)
        .bind(semestre_clean)
        .bind(&turno)
        .bind(&modalidad)
        .execute(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    Ok(())
}

/// Formato esperado por línea (sin encabezado o con encabezado):
/// matricula,nombre,apellido_paterno,apellido_materno,carrera_clave,grupo_nombre,semestre,turno,modalidad
#[server]
pub async fn importar_alumnos_csv(
    contenido_csv: String,
) -> Result<ResultadoImportacionCsv, ServerFnError> {
    use sqlx::PgPool;
    use std::collections::HashMap;

    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let carreras_rows: Vec<(i64, String)> = sqlx::query_as("SELECT id, UPPER(TRIM(clave)) FROM carreras")
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut mapa_carreras: HashMap<String, i64> = HashMap::new();
    for (id, clave) in carreras_rows {
        mapa_carreras.insert(clave, id);
    }

    let grupos_rows: Vec<(i64, String, i64)> =
        sqlx::query_as("SELECT id, UPPER(TRIM(nombre)), carrera_id FROM grupos")
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut mapa_grupos: HashMap<(String, Option<i64>), i64> = HashMap::new();
    for (id, nombre_g, cid) in grupos_rows {
        mapa_grupos.insert((nombre_g.clone(), Some(cid)), id);
        mapa_grupos.entry((nombre_g, None)).or_insert(id);
    }

    let mut procesados = 0_usize;
    let mut omitidos = 0_usize;
    let mut errores: Vec<String> = Vec::new();

    for (idx, linea_raw) in contenido_csv.lines().enumerate() {
        let linea = linea_raw.trim();
        if linea.is_empty() {
            continue;
        }

        let separador = if linea.contains(';') && !linea.contains(',') {
            ';'
        } else {
            ','
        };
        let cols: Vec<String> = linea
            .split(separador)
            .map(|c| c.trim().trim_matches('"').to_string())
            .collect();

        // Saltar fila de encabezado si existe
        if idx == 0 && cols.first().map(|s| s.to_uppercase()) == Some("MATRICULA".to_string()) {
            continue;
        }

        if cols.len() < 3 {
            omitidos += 1;
            if errores.len() < 15 {
                errores.push(format!("Línea {}: columnas insuficientes.", idx + 1));
            }
            continue;
        }

        let matricula = cols[0].trim().to_uppercase();
        let nombre = cols[1].trim().to_string();
        let apellido_paterno = cols[2].trim().to_string();
        let apellido_materno = cols
            .get(3)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        if matricula.is_empty() || nombre.is_empty() || apellido_paterno.is_empty() {
            omitidos += 1;
            if errores.len() < 15 {
                errores.push(format!(
                    "Línea {}: faltan matrícula, nombre o apellido paterno.",
                    idx + 1
                ));
            }
            continue;
        }

        let carrera_clave = cols
            .get(4)
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_default();
        let grupo_nombre = cols
            .get(5)
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_default();

        let carrera_opt = if carrera_clave.is_empty() {
            None
        } else {
            mapa_carreras.get(&carrera_clave).copied()
        };

        let grupo_opt = if grupo_nombre.is_empty() {
            None
        } else {
            mapa_grupos
                .get(&(grupo_nombre.clone(), carrera_opt))
                .copied()
                .or_else(|| mapa_grupos.get(&(grupo_nombre, None)).copied())
        };

        let semestre: i16 = cols
            .get(6)
            .and_then(|s| s.trim().trim_end_matches('°').parse::<i16>().ok())
            .unwrap_or(1)
            .clamp(1, 12);

        let turno = match cols
            .get(7)
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_else(|| "MATUTINO".to_string())
            .as_str()
        {
            "VESPERTINO" | "VESPERTINA" => "VESPERTINO".to_string(),
            "SABATINO" | "SABATINA" => "SABATINO".to_string(),
            _ => "MATUTINO".to_string(),
        };

        let modalidad = match cols
            .get(8)
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_else(|| "ESCOLARIZADA".to_string())
            .as_str()
        {
            "MIXTA" | "MIXTO" => "MIXTA".to_string(),
            "SABATINA" | "SABATINO" => "SABATINA".to_string(),
            _ => "ESCOLARIZADA".to_string(),
        };

        let res = sqlx::query(
            r#"
            INSERT INTO alumnos (
                matricula, nombre, apellido_paterno, apellido_materno,
                carrera_id, grupo_id, semestre, turno, modalidad, activo
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, TRUE)
            ON CONFLICT (matricula) DO UPDATE SET
                nombre = EXCLUDED.nombre,
                apellido_paterno = EXCLUDED.apellido_paterno,
                apellido_materno = EXCLUDED.apellido_materno,
                carrera_id = COALESCE(EXCLUDED.carrera_id, alumnos.carrera_id),
                grupo_id = COALESCE(EXCLUDED.grupo_id, alumnos.grupo_id),
                semestre = EXCLUDED.semestre,
                turno = EXCLUDED.turno,
                modalidad = EXCLUDED.modalidad,
                activo = TRUE
            "#,
        )
        .bind(&matricula)
        .bind(&nombre)
        .bind(&apellido_paterno)
        .bind(&apellido_materno)
        .bind(carrera_opt)
        .bind(grupo_opt)
        .bind(semestre)
        .bind(&turno)
        .bind(&modalidad)
        .execute(&mut *tx)
        .await;

        match res {
            Ok(_) => procesados += 1,
            Err(e) => {
                omitidos += 1;
                if errores.len() < 15 {
                    errores.push(format!("Línea {} ({}): {}", idx + 1, matricula, e));
                }
            }
        }
    }

    tx.commit()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(ResultadoImportacionCsv {
        procesados,
        omitidos,
        errores,
    })
}