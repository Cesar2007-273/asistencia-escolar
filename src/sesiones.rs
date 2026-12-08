use leptos::prelude::*;
use serde::{Deserialize, Serialize};

// ==========================================
// ESTRUCTURAS DE DATOS
// ==========================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct SesionActivaInfo {
    pub id: i64,
    pub asignacion_id: i64,
    pub materia_nombre: String,
    pub grupo_nombre: String,
    pub carrera_clave: String,
    pub docente_nombre: String,
    pub estado: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QrDinamicoPayload {
    pub sesion_id: i64,
    pub token: String,
    pub segundos_restantes: u64,
    pub svg_qr: String,
    pub url_escaneo: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct AsistenciaSesionVista {
    pub id: i64,
    pub matricula: String,
    pub nombre_completo: String,
    pub hora_registro: String,
    pub estatus: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct AlumnoSesionEstado {
    pub alumno_id: i64,
    pub matricula: String,
    pub nombre_completo: String,
    pub estatus_actual: String,
    pub hora_registro: String,
}

// ==========================================
// UTILIDAD INTERNA DE TOKEN DINÁMICO (SSR)
// ==========================================

#[cfg(feature = "ssr")]
const INTERVALO_QR_SEGUNDOS: u64 = 120; // 60 = 1 minuto, 120 = 2 minutos

#[cfg(feature = "ssr")]
fn calcular_token(sesion_id: i64, secreto: &str, ventana: u64) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(format!("TECNM-CHICONTEPEC:{}:{}:{}", sesion_id, secreto, ventana));
    let resultado = hasher.finalize();
    resultado
        .iter()
        .take(8)
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
}

#[cfg(feature = "ssr")]
fn generar_svg_qr(contenido: &str) -> Result<String, ServerFnError> {
    use qrcode::render::svg;
    use qrcode::QrCode;

    let code = QrCode::new(contenido.as_bytes())
        .map_err(|e| ServerFnError::new(format!("Error generando QR: {}", e)))?;

    let svg_xml = code
        .render::<svg::Color>()
        .min_dimensions(280, 280)
        .dark_color(svg::Color("#0f172a"))
        .light_color(svg::Color("#ffffff"))
        .build();

    Ok(svg_xml)
}

// ==========================================
// SERVER FUNCTIONS: SESIONES Y QR DINÁMICO
// ==========================================

#[server]
pub async fn abrir_sesion_clase(asignacion_id: i64) -> Result<SesionActivaInfo, ServerFnError> {
    use sqlx::PgPool;
    use std::time::{SystemTime, UNIX_EPOCH};

    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    if asignacion_id <= 0 {
        return Err(ServerFnError::new("Selecciona una asignación válida."));
    }

    // Cierra automáticamente cualquier sesión que haya quedado abierta de días anteriores
    sqlx::query(
        r#"
        UPDATE sesiones_clase
        SET estado = 'CERRADA',
            hora_cierre = NOW()
        WHERE asignacion_id = $1
          AND estado::text = 'ABIERTA'
          AND fecha < (CURRENT_TIMESTAMP AT TIME ZONE 'America/Mexico_City')::DATE
        "#,
    )
    .bind(asignacion_id)
    .execute(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let existente = sqlx::query_as::<_, SesionActivaInfo>(
        r#"
        SELECT
            s.id,
            s.asignacion_id,
            m.nombre AS materia_nombre,
            g.nombre AS grupo_nombre,
            c.clave AS carrera_clave,
            u.nombre AS docente_nombre,
            s.estado::text AS estado
        FROM sesiones_clase s
        JOIN asignaciones a ON a.id = s.asignacion_id
        JOIN materias m ON m.id = a.materia_id
        JOIN grupos g ON g.id = a.grupo_id
        JOIN carreras c ON c.id = g.carrera_id
        JOIN usuarios u ON u.id = a.docente_id
        WHERE s.asignacion_id = $1 AND s.estado::text = 'ABIERTA'
        ORDER BY s.id DESC
        LIMIT 1
        "#,
    )
    .bind(asignacion_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    if let Some(sesion) = existente {
        return Ok(sesion);
    }

    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let secreto = format!("SEC-{}-{}", asignacion_id, ahora);
    let codigo_corto = format!("{:06X}", (ahora % 0xFFFFFF) as u32);

    let nueva_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO sesiones_clase (asignacion_id, secreto_sesion, codigo_corto, estado)
        VALUES ($1, $2, $3, 'ABIERTA')
        RETURNING id
        "#,
    )
    .bind(asignacion_id)
    .bind(&secreto)
    .bind(&codigo_corto)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let info = sqlx::query_as::<_, SesionActivaInfo>(
        r#"
        SELECT
            s.id,
            s.asignacion_id,
            m.nombre AS materia_nombre,
            g.nombre AS grupo_nombre,
            c.clave AS carrera_clave,
            u.nombre AS docente_nombre,
            s.estado::text AS estado
        FROM sesiones_clase s
        JOIN asignaciones a ON a.id = s.asignacion_id
        JOIN materias m ON m.id = a.materia_id
        JOIN grupos g ON g.id = a.grupo_id
        JOIN carreras c ON c.id = g.carrera_id
        JOIN usuarios u ON u.id = a.docente_id
        WHERE s.id = $1
        "#,
    )
    .bind(nueva_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(info)
}

#[server]
pub async fn obtener_qr_dinamico(
    sesion_id: i64,
    host_base: String,
) -> Result<QrDinamicoPayload, ServerFnError> {
    use sqlx::PgPool;
    use std::time::{SystemTime, UNIX_EPOCH};

    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let secreto: Option<String> = sqlx::query_scalar(
        r#"
        SELECT secreto_sesion
        FROM sesiones_clase
        WHERE id = $1 AND estado::text = 'ABIERTA'
        "#,
    )
    .bind(sesion_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let secreto = secreto
        .ok_or_else(|| ServerFnError::new("La sesión ya fue cerrada o no existe."))?;

    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // Ventana configurada por INTERVALO_QR_SEGUNDOS
    let intervalo = INTERVALO_QR_SEGUNDOS;
    let ventana = unix_secs / intervalo;
    let segundos_restantes = intervalo - (unix_secs % intervalo);

    let token = calcular_token(sesion_id, &secreto, ventana);
    let base = host_base.trim_end_matches('/');
    let url_escaneo = format!("{}/asistencia?sesion={}&token={}", base, sesion_id, token);
    let svg_qr = generar_svg_qr(&url_escaneo)?;

    Ok(QrDinamicoPayload {
        sesion_id,
        token,
        segundos_restantes,
        svg_qr,
        url_escaneo,
    })
}

#[server]
pub async fn cerrar_sesion_clase(sesion_id: i64) -> Result<(), ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    sqlx::query(
        r#"
        UPDATE sesiones_clase
        SET estado = 'CERRADA',
            hora_cierre = NOW()
        WHERE id = $1
        "#,
    )
    .bind(sesion_id)
    .execute(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

#[server]
pub async fn obtener_asistencias_sesion(
    sesion_id: i64,
) -> Result<Vec<AsistenciaSesionVista>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let lista = sqlx::query_as::<_, AsistenciaSesionVista>(
        r#"
        SELECT
            asi.id,
            asi.numero_control AS matricula,
            (al.nombre || ' ' || al.apellido_paterno || COALESCE(' ' || al.apellido_materno, '')) AS nombre_completo,
            TO_CHAR(asi.hora_registro AT TIME ZONE 'America/Mexico_City', 'HH24:MI:SS') AS hora_registro,
            asi.tipo::text AS estatus
        FROM asistencias asi
        JOIN alumnos al ON al.id = asi.alumno_id
        WHERE asi.sesion_id = $1
        ORDER BY asi.id DESC
        "#,
    )
    .bind(sesion_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(lista)
}

#[server]
pub async fn obtener_alumnos_sesion(
    sesion_id: i64,
) -> Result<Vec<AlumnoSesionEstado>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let lista = sqlx::query_as::<_, AlumnoSesionEstado>(
        r#"
        SELECT
            al.id AS alumno_id,
            al.matricula,
            (al.nombre || ' ' || al.apellido_paterno || COALESCE(' ' || al.apellido_materno, '')) AS nombre_completo,
            COALESCE(asi.tipo::text, '') AS estatus_actual,
            COALESCE(TO_CHAR(asi.hora_registro AT TIME ZONE 'America/Mexico_City', 'HH24:MI:SS'), '') AS hora_registro
        FROM sesiones_clase s
        JOIN asignaciones a ON a.id = s.asignacion_id
        JOIN alumnos al ON al.grupo_id = a.grupo_id AND al.activo = TRUE
        LEFT JOIN asistencias asi ON asi.sesion_id = s.id AND asi.alumno_id = al.id
        WHERE s.id = $1
        ORDER BY al.apellido_paterno ASC, al.apellido_materno ASC NULLS LAST, al.nombre ASC
        "#,
    )
    .bind(sesion_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(lista)
}

#[server]
pub async fn registrar_asistencia_qr(
    sesion_id: i64,
    token: String,
    matricula: String,
) -> Result<String, ServerFnError> {
    use sqlx::PgPool;
    use std::time::{SystemTime, UNIX_EPOCH};

    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let matricula = matricula.trim().to_uppercase();
    let token = token.trim().to_lowercase();

    if matricula.is_empty() || token.is_empty() || sesion_id <= 0 {
        return Err(ServerFnError::new(
            "Faltan datos del código QR o la matrícula del alumno.",
        ));
    }

    let sesion_row: Option<(String, i64, String)> = sqlx::query_as(
        r#"
        SELECT secreto_sesion, asignacion_id, fecha::text
        FROM sesiones_clase
        WHERE id = $1 AND estado::text = 'ABIERTA'
        "#,
    )
    .bind(sesion_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (secreto, asignacion_id, sesion_fecha) = sesion_row.ok_or_else(|| {
        ServerFnError::new("La sesión de clase está cerrada o no es válida.")
    })?;

    // Validar token dinámico (ventana actual o anterior como tolerancia de transición)
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let ventana_actual = unix_secs / INTERVALO_QR_SEGUNDOS;

    let token_actual = calcular_token(sesion_id, &secreto, ventana_actual);
    let token_anterior = calcular_token(sesion_id, &secreto, ventana_actual.saturating_sub(1));

    if token != token_actual && token != token_anterior {
        return Err(ServerFnError::new(
            "El código QR ya expiró. Escanea nuevamente el QR proyectado en el aula.",
        ));
    }

    let alumno: Option<(
        i64,
        String,
        String,
        Option<String>,
        Option<i64>,
        i16,
        String,
        String,
    )> = sqlx::query_as(
        r#"
        SELECT
            al.id,
            al.nombre,
            al.apellido_paterno,
            c.nombre AS carrera_nombre,
            al.grupo_id,
            COALESCE(al.semestre, 1)::smallint AS semestre,
            COALESCE(al.turno::text, 'MATUTINO') AS turno,
            COALESCE(al.modalidad::text, 'ESCOLARIZADA') AS modalidad
        FROM alumnos al
        LEFT JOIN carreras c ON c.id = al.carrera_id
        WHERE UPPER(TRIM(al.matricula)) = $1 AND al.activo = TRUE
        "#,
    )
    .bind(&matricula)
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (
        alumno_id,
        nombre,
        apellido_paterno,
        alumno_carrera_nombre,
        grupo_id,
        semestre,
        turno,
        modalidad,
    ) = alumno.ok_or_else(|| {
        ServerFnError::new(format!(
            "No se encontró ningún alumno activo con matrícula '{}'.",
            matricula
        ))
    })?;

    let asignacion_info: (i64, String, String, String, String, String) = sqlx::query_as(
        r#"
        SELECT
            a.grupo_id,
            g.nombre AS grupo_nombre,
            c.nombre AS carrera_nombre,
            m.nombre AS materia_nombre,
            u.nombre AS docente_nombre,
            (p.tipo || ' ' || p.anio::text) AS periodo_etiqueta
        FROM asignaciones a
        JOIN grupos g ON g.id = a.grupo_id
        JOIN carreras c ON c.id = g.carrera_id
        JOIN materias m ON m.id = a.materia_id
        JOIN usuarios u ON u.id = a.docente_id
        JOIN periodos p ON p.id = a.periodo_id
        WHERE a.id = $1
        "#,
    )
    .bind(asignacion_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (
        asig_grupo_id,
        asig_grupo_nombre,
        asig_carrera_nombre,
        materia_nombre,
        docente_nombre,
        periodo_etiqueta,
    ) = asignacion_info;

    if grupo_id != Some(asig_grupo_id) {
        return Err(ServerFnError::new(
            "Tu matrícula no corresponde al grupo de esta clase.",
        ));
    }

    let carrera_congelada = alumno_carrera_nombre.unwrap_or(asig_carrera_nombre);

    let res = sqlx::query(
        r#"
        INSERT INTO asistencias (
            sesion_id,
            alumno_id,
            numero_control,
            fecha,
            tipo,
            carrera_nombre,
            grupo_nombre,
            semestre,
            turno,
            modalidad,
            materia_nombre,
            docente_nombre,
            periodo_etiqueta
        )
        VALUES (
            $1,
            $2,
            $3,
            $4::date,
            'QR',
            $5,
            $6,
            $7,
            $8,
            $9,
            $10,
            $11,
            $12
        )
        "#,
    )
    .bind(sesion_id)
    .bind(alumno_id)
    .bind(&matricula)
    .bind(&sesion_fecha)
    .bind(&carrera_congelada)
    .bind(&asig_grupo_nombre)
    .bind(semestre)
    .bind(&turno)
    .bind(&modalidad)
    .bind(&materia_nombre)
    .bind(&docente_nombre)
    .bind(&periodo_etiqueta)
    .execute(&pool)
    .await;

    match res {
        Ok(_) => Ok(format!(
            "Asistencia registrada correctamente para {} {} ({}).",
            nombre, apellido_paterno, matricula
        )),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            Err(ServerFnError::new(
                "Ya habías registrado tu asistencia en esta sesión.",
            ))
        }
        Err(e) => Err(ServerFnError::new(e.to_string())),
    }
}

#[server]
pub async fn registrar_asistencia_manual(
    sesion_id: i64,
    alumno_id: i64,
    tipo: String,
) -> Result<String, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let tipo_limpio = match tipo.trim().to_uppercase().as_str() {
        "RETARDO" => "RETARDO",
        _ => "MANUAL",
    };

    if sesion_id <= 0 || alumno_id <= 0 {
        return Err(ServerFnError::new("Selecciona una sesión y un alumno válidos."));
    }

    let sesion_row: Option<(i64, String)> = sqlx::query_as(
        r#"
        SELECT asignacion_id, fecha::text
        FROM sesiones_clase
        WHERE id = $1 AND estado::text = 'ABIERTA'
        "#,
    )
    .bind(sesion_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (asignacion_id, sesion_fecha) = sesion_row
        .ok_or_else(|| ServerFnError::new("La sesión de clase está cerrada o no existe."))?;

    let alumno: Option<(
        String,
        String,
        String,
        Option<String>,
        Option<i64>,
        i16,
        String,
        String,
    )> = sqlx::query_as(
        r#"
        SELECT
            al.matricula,
            al.nombre,
            al.apellido_paterno,
            c.nombre AS carrera_nombre,
            al.grupo_id,
            COALESCE(al.semestre, 1)::smallint AS semestre,
            COALESCE(al.turno::text, 'MATUTINO') AS turno,
            COALESCE(al.modalidad::text, 'ESCOLARIZADA') AS modalidad
        FROM alumnos al
        LEFT JOIN carreras c ON c.id = al.carrera_id
        WHERE al.id = $1 AND al.activo = TRUE
        "#,
    )
    .bind(alumno_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (
        matricula,
        nombre,
        apellido_paterno,
        alumno_carrera_nombre,
        grupo_id,
        semestre,
        turno,
        modalidad,
    ) = alumno.ok_or_else(|| ServerFnError::new("Alumno no encontrado o inactivo."))?;

    let asignacion_info: (i64, String, String, String, String, String) = sqlx::query_as(
        r#"
        SELECT
            a.grupo_id,
            g.nombre AS grupo_nombre,
            c.nombre AS carrera_nombre,
            m.nombre AS materia_nombre,
            u.nombre AS docente_nombre,
            (p.tipo || ' ' || p.anio::text) AS periodo_etiqueta
        FROM asignaciones a
        JOIN grupos g ON g.id = a.grupo_id
        JOIN carreras c ON c.id = g.carrera_id
        JOIN materias m ON m.id = a.materia_id
        JOIN usuarios u ON u.id = a.docente_id
        JOIN periodos p ON p.id = a.periodo_id
        WHERE a.id = $1
        "#,
    )
    .bind(asignacion_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let (
        asig_grupo_id,
        asig_grupo_nombre,
        asig_carrera_nombre,
        materia_nombre,
        docente_nombre,
        periodo_etiqueta,
    ) = asignacion_info;

    if grupo_id != Some(asig_grupo_id) {
        return Err(ServerFnError::new(
            "El alumno no pertenece al grupo asignado a esta sesión.",
        ));
    }

    let carrera_congelada = alumno_carrera_nombre.unwrap_or(asig_carrera_nombre);

    sqlx::query(
        r#"
        INSERT INTO asistencias (
            sesion_id,
            alumno_id,
            numero_control,
            fecha,
            tipo,
            carrera_nombre,
            grupo_nombre,
            semestre,
            turno,
            modalidad,
            materia_nombre,
            docente_nombre,
            periodo_etiqueta
        )
        VALUES (
            $1,
            $2,
            $3,
            $4::date,
            $5,
            $6,
            $7,
            $8,
            $9,
            $10,
            $11,
            $12,
            $13
        )
        ON CONFLICT (sesion_id, numero_control) DO UPDATE SET
            tipo = EXCLUDED.tipo,
            hora_registro = NOW()
        "#,
    )
    .bind(sesion_id)
    .bind(alumno_id)
    .bind(&matricula)
    .bind(&sesion_fecha)
    .bind(tipo_limpio)
    .bind(&carrera_congelada)
    .bind(&asig_grupo_nombre)
    .bind(semestre)
    .bind(&turno)
    .bind(&modalidad)
    .bind(&materia_nombre)
    .bind(&docente_nombre)
    .bind(&periodo_etiqueta)
    .execute(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(format!(
        "Registrado como {} para {} {} ({}).",
        tipo_limpio, nombre, apellido_paterno, matricula
    ))
}