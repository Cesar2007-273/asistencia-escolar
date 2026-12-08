use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::time::Duration;

const REGISTROS_POR_PAGINA: i64 = 50;

// ==========================================
// ESTRUCTURAS DE DATOS
// ==========================================

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct HistorialAsistenciaItem {
    pub id: i64,
    pub sesion_id: i64,
    pub fecha: String,
    pub hora_registro: String,
    pub matricula: String,
    pub nombre_completo: String,
    pub carrera_nombre: String,
    pub grupo_nombre: String,
    pub semestre: i16,
    pub turno: String,
    pub modalidad: String,
    pub materia_nombre: String,
    pub docente_nombre: String,
    pub periodo_etiqueta: String,
    pub tipo: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HistorialPagina {
    pub items: Vec<HistorialAsistenciaItem>,
    pub total: i64,
    pub pagina: i64,
    pub por_pagina: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct SesionFiltroOpcion {
    pub id: i64,
    pub etiqueta: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FiltrosHistorial {
    pub periodos: Vec<String>,
    pub materias: Vec<String>,
    pub grupos: Vec<String>,
    pub sesiones: Vec<SesionFiltroOpcion>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct ResumenAsistenciaAlumno {
    pub alumno_id: i64,
    pub matricula: String,
    pub nombre_completo: String,
    pub grupo_nombre: String,
    pub materia_nombre: String,
    pub periodo_etiqueta: String,
    pub total_sesiones: i64,
    pub asistencias_count: i64,
    pub retardos_count: i64,
    pub faltas_count: i64,
    pub porcentaje: f64,
    pub en_riesgo: bool,
}

// ==========================================
// SERVER FUNCTIONS: CONSULTA, FILTROS Y REGLA 80%
// ==========================================

#[server]
pub async fn obtener_filtros_historial() -> Result<FiltrosHistorial, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let periodos: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT DISTINCT periodo_etiqueta
        FROM asistencias
        WHERE periodo_etiqueta IS NOT NULL AND TRIM(periodo_etiqueta) <> ''
        ORDER BY periodo_etiqueta DESC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let materias: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT DISTINCT materia_nombre
        FROM asistencias
        WHERE materia_nombre IS NOT NULL AND TRIM(materia_nombre) <> ''
        ORDER BY materia_nombre ASC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let grupos: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT DISTINCT grupo_nombre
        FROM asistencias
        WHERE grupo_nombre IS NOT NULL AND TRIM(grupo_nombre) <> ''
        ORDER BY grupo_nombre ASC
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let sesiones = sqlx::query_as::<_, SesionFiltroOpcion>(
        r#"
        SELECT
            s.id,
            (
                'Sesión #' || s.id::text || ' — ' || s.fecha::text ||
                COALESCE(' (' || TO_CHAR(MIN(asi.hora_registro) AT TIME ZONE 'America/Mexico_City', 'HH24:MI') || ')', '') ||
                ' | ' || m.nombre || ' (' || g.nombre || ')'
            ) AS etiqueta
        FROM sesiones_clase s
        JOIN asignaciones a ON a.id = s.asignacion_id
        JOIN materias m ON m.id = a.materia_id
        JOIN grupos g ON g.id = a.grupo_id
        LEFT JOIN asistencias asi ON asi.sesion_id = s.id
        GROUP BY s.id, s.fecha, m.nombre, g.nombre
        ORDER BY s.id DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(FiltrosHistorial {
        periodos,
        materias,
        grupos,
        sesiones,
    })
}

#[server]
pub async fn consultar_historial_paginado(
    busqueda: String,
    periodo: String,
    materia: String,
    grupo: String,
    sesion_id: i64,
    fecha_inicio: String,
    fecha_fin: String,
    pagina: i64,
    por_pagina: i64,
) -> Result<HistorialPagina, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let busqueda_clean = busqueda.trim().to_string();
    let periodo_clean = periodo.trim().to_string();
    let materia_clean = materia.trim().to_string();
    let grupo_clean = grupo.trim().to_string();
    let fi_clean = fecha_inicio.trim().to_string();
    let ff_clean = fecha_fin.trim().to_string();

    let por_pagina_clean = por_pagina.clamp(10, 200);
    let pagina_clean = pagina.max(1);
    let offset = (pagina_clean - 1) * por_pagina_clean;

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM asistencias asi
        JOIN alumnos al ON al.id = asi.alumno_id
        WHERE
            ($1 = '' OR UPPER(asi.numero_control) LIKE '%' || UPPER($1) || '%'
             OR UPPER(al.nombre || ' ' || al.apellido_paterno || ' ' || COALESCE(al.apellido_materno, '')) LIKE '%' || UPPER($1) || '%')
            AND ($2 = '' OR asi.periodo_etiqueta = $2)
            AND ($3 = '' OR asi.materia_nombre = $3)
            AND ($4 = '' OR asi.grupo_nombre = $4)
            AND ($5 <= 0 OR asi.sesion_id = $5)
            AND ($6 = '' OR asi.fecha >= NULLIF($6, '')::date)
            AND ($7 = '' OR asi.fecha <= NULLIF($7, '')::date)
        "#,
    )
    .bind(&busqueda_clean)
    .bind(&periodo_clean)
    .bind(&materia_clean)
    .bind(&grupo_clean)
    .bind(sesion_id)
    .bind(&fi_clean)
    .bind(&ff_clean)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let items = sqlx::query_as::<_, HistorialAsistenciaItem>(
        r#"
        SELECT
            asi.id,
            COALESCE(asi.sesion_id, 0) AS sesion_id,
            asi.fecha::text AS fecha,
            TO_CHAR(asi.hora_registro AT TIME ZONE 'America/Mexico_City', 'HH24:MI:SS') AS hora_registro,
            asi.numero_control AS matricula,
            (al.nombre || ' ' || al.apellido_paterno || COALESCE(' ' || al.apellido_materno, '')) AS nombre_completo,
            COALESCE(asi.carrera_nombre, '') AS carrera_nombre,
            COALESCE(asi.grupo_nombre, '') AS grupo_nombre,
            COALESCE(asi.semestre, 1)::smallint AS semestre,
            COALESCE(asi.turno::text, '') AS turno,
            COALESCE(asi.modalidad::text, '') AS modalidad,
            COALESCE(asi.materia_nombre, '') AS materia_nombre,
            COALESCE(asi.docente_nombre, '') AS docente_nombre,
            COALESCE(asi.periodo_etiqueta, '') AS periodo_etiqueta,
            COALESCE(asi.tipo::text, 'QR') AS tipo
        FROM asistencias asi
        JOIN alumnos al ON al.id = asi.alumno_id
        WHERE
            ($1 = '' OR UPPER(asi.numero_control) LIKE '%' || UPPER($1) || '%'
             OR UPPER(al.nombre || ' ' || al.apellido_paterno || ' ' || COALESCE(al.apellido_materno, '')) LIKE '%' || UPPER($1) || '%')
            AND ($2 = '' OR asi.periodo_etiqueta = $2)
            AND ($3 = '' OR asi.materia_nombre = $3)
            AND ($4 = '' OR asi.grupo_nombre = $4)
            AND ($5 <= 0 OR asi.sesion_id = $5)
            AND ($6 = '' OR asi.fecha >= NULLIF($6, '')::date)
            AND ($7 = '' OR asi.fecha <= NULLIF($7, '')::date)
        ORDER BY asi.fecha DESC, asi.hora_registro DESC, asi.id DESC
        LIMIT $8 OFFSET $9
        "#,
    )
    .bind(&busqueda_clean)
    .bind(&periodo_clean)
    .bind(&materia_clean)
    .bind(&grupo_clean)
    .bind(sesion_id)
    .bind(&fi_clean)
    .bind(&ff_clean)
    .bind(por_pagina_clean)
    .bind(offset)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(HistorialPagina {
        items,
        total,
        pagina: pagina_clean,
        por_pagina: por_pagina_clean,
    })
}

#[server]
pub async fn calcular_porcentajes_asistencia(
    periodo: String,
    materia: String,
    grupo: String,
    solo_riesgo: bool,
) -> Result<Vec<ResumenAsistenciaAlumno>, ServerFnError> {
    use sqlx::PgPool;
    let pool = use_context::<PgPool>()
        .ok_or_else(|| ServerFnError::new("Sin conexión a PostgreSQL"))?;

    let periodo_clean = periodo.trim().to_string();
    let materia_clean = materia.trim().to_string();
    let grupo_clean = grupo.trim().to_string();

    if materia_clean.is_empty() || grupo_clean.is_empty() {
        return Err(ServerFnError::new(
            "Selecciona una Materia y un Grupo para calcular el porcentaje de asistencia (regla del 80%).",
        ));
    }

    let filas_raw: Vec<(
        i64,
        String,
        String,
        String,
        String,
        String,
        i64,
        i64,
        i64,
    )> = sqlx::query_as(
        r#"
        WITH asignacion_obj AS (
            SELECT
                a.id AS asignacion_id,
                a.grupo_id,
                g.nombre AS grupo_nombre,
                m.nombre AS materia_nombre,
                (p.tipo || ' ' || p.anio::text) AS periodo_etiqueta
            FROM asignaciones a
            JOIN grupos g ON g.id = a.grupo_id
            JOIN materias m ON m.id = a.materia_id
            JOIN periodos p ON p.id = a.periodo_id
            WHERE UPPER(TRIM(m.nombre)) = UPPER(TRIM($1))
              AND UPPER(TRIM(g.nombre)) = UPPER(TRIM($2))
              AND ($3 = '' OR (p.tipo || ' ' || p.anio::text) = $3)
            ORDER BY p.activo DESC, a.id DESC
            LIMIT 1
        ),
        sesiones_obj AS (
            SELECT s.id AS sesion_id
            FROM sesiones_clase s
            JOIN asignacion_obj ao ON ao.asignacion_id = s.asignacion_id
        ),
        total_ses AS (
            SELECT COUNT(*)::bigint AS total
            FROM sesiones_obj
        )
        SELECT
            al.id AS alumno_id,
            al.matricula,
            (al.nombre || ' ' || al.apellido_paterno || COALESCE(' ' || al.apellido_materno, '')) AS nombre_completo,
            ao.grupo_nombre,
            ao.materia_nombre,
            ao.periodo_etiqueta,
            ts.total AS total_sesiones,
            COUNT(asi.id) FILTER (WHERE asi.id IS NOT NULL)::bigint AS asistencias_count,
            COUNT(asi.id) FILTER (WHERE UPPER(COALESCE(asi.tipo::text, '')) = 'RETARDO')::bigint AS retardos_count
        FROM asignacion_obj ao
        CROSS JOIN total_ses ts
        JOIN alumnos al ON al.grupo_id = ao.grupo_id AND al.activo = TRUE
        LEFT JOIN asistencias asi
               ON asi.alumno_id = al.id
              AND asi.sesion_id IN (SELECT sesion_id FROM sesiones_obj)
        GROUP BY
            al.id,
            al.matricula,
            al.nombre,
            al.apellido_paterno,
            al.apellido_materno,
            ao.grupo_nombre,
            ao.materia_nombre,
            ao.periodo_etiqueta,
            ts.total
        ORDER BY al.apellido_paterno ASC, al.apellido_materno ASC NULLS LAST, al.nombre ASC
        "#,
    )
    .bind(&materia_clean)
    .bind(&grupo_clean)
    .bind(&periodo_clean)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut resultado = Vec::new();
    for (
        alumno_id,
        matricula,
        nombre_completo,
        grupo_nombre,
        materia_nombre,
        periodo_etiqueta,
        total_sesiones,
        asistencias_count,
        retardos_count,
    ) in filas_raw
    {
        let faltas_count = total_sesiones.saturating_sub(asistencias_count);
        let porcentaje = if total_sesiones > 0 {
            let pct = ((asistencias_count as f64) * 100.0) / (total_sesiones as f64);
            (pct * 10.0).round() / 10.0
        } else {
            100.0
        };
        let en_riesgo = total_sesiones > 0 && porcentaje < 80.0;

        if solo_riesgo && !en_riesgo {
            continue;
        }

        resultado.push(ResumenAsistenciaAlumno {
            alumno_id,
            matricula,
            nombre_completo,
            grupo_nombre,
            materia_nombre,
            periodo_etiqueta,
            total_sesiones,
            asistencias_count,
            retardos_count,
            faltas_count,
            porcentaje,
            en_riesgo,
        });
    }

    Ok(resultado)
}

// ==========================================
// UTILIDAD DE EXPORTACIÓN CSV (EXCEL)
// ==========================================

fn escapar_csv(valor: &str) -> String {
    let limpio = valor.replace('"', "\"\"");
    format!("\"{}\"", limpio)
}

fn construir_data_uri_csv(registros: &[HistorialAsistenciaItem]) -> String {
    let mut csv = String::from(
        "Sesion,Fecha,Hora,Matricula,Alumno,Carrera,Grupo,Semestre,Turno,Modalidad,Materia,Docente,Periodo,Tipo\n",
    );

    for r in registros {
        let fila = [
            escapar_csv(&format!("#{}", r.sesion_id)),
            escapar_csv(&r.fecha),
            escapar_csv(&r.hora_registro),
            escapar_csv(&r.matricula),
            escapar_csv(&r.nombre_completo),
            escapar_csv(&r.carrera_nombre),
            escapar_csv(&r.grupo_nombre),
            escapar_csv(&format!("{}°", r.semestre)),
            escapar_csv(&r.turno),
            escapar_csv(&r.modalidad),
            escapar_csv(&r.materia_nombre),
            escapar_csv(&r.docente_nombre),
            escapar_csv(&r.periodo_etiqueta),
            escapar_csv(&r.tipo),
        ]
        .join(",");
        csv.push_str(&fila);
        csv.push('\n');
    }

    let mut encoded = String::from("data:text/csv;charset=utf-8,%EF%BB%BF");
    for &b in csv.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            encoded.push(b as char);
        } else {
            encoded.push_str(&format!("%{:02X}", b));
        }
    }
    encoded
}

// ==========================================
// COMPONENTE DE INTERFAZ
// ==========================================

#[component]
pub fn HistorialPage() -> impl IntoView {
    let pagina_datos = RwSignal::<HistorialPagina>::new(HistorialPagina {
        items: Vec::new(),
        total: 0,
        pagina: 1,
        por_pagina: REGISTROS_POR_PAGINA,
    });
    let opciones_filtro = RwSignal::<FiltrosHistorial>::new(FiltrosHistorial::default());

    let busqueda = RwSignal::new(String::new());
    let filtro_periodo = RwSignal::new(String::new());
    let filtro_materia = RwSignal::new(String::new());
    let filtro_grupo = RwSignal::new(String::new());
    let filtro_sesion = RwSignal::new(0_i64);
    let fecha_inicio = RwSignal::new(String::new());
    let fecha_fin = RwSignal::new(String::new());
    let pagina_actual = RwSignal::new(1_i64);

    let resumen_80 = RwSignal::<Vec<ResumenAsistenciaAlumno>>::new(Vec::new());
    let solo_riesgo_80 = RwSignal::new(false);
    let calculando_80 = RwSignal::new(false);
    let error_80 = RwSignal::new(String::new());

    let mensaje_error = RwSignal::new(String::new());
    let cargando = RwSignal::new(false);

    Effect::new(move |_| {
        if !mensaje_error.get().is_empty() {
            set_timeout(
                move || {
                    mensaje_error.set(String::new());
                },
                Duration::from_secs(3),
            );
        }
    });

    let cargar_pagina = move |pag: i64| {
        let b = busqueda.get_untracked();
        let p = filtro_periodo.get_untracked();
        let m = filtro_materia.get_untracked();
        let g = filtro_grupo.get_untracked();
        let s = filtro_sesion.get_untracked();
        let fi = fecha_inicio.get_untracked();
        let ff = fecha_fin.get_untracked();
        let pag_segura = pag.max(1);

        cargando.set(true);
        mensaje_error.set(String::new());

        leptos::task::spawn_local(async move {
            match consultar_historial_paginado(
                b,
                p,
                m,
                g,
                s,
                fi,
                ff,
                pag_segura,
                REGISTROS_POR_PAGINA,
            )
            .await
            {
                Ok(res) => {
                    pagina_actual.set(res.pagina);
                    pagina_datos.set(res);
                }
                Err(e) => {
                    mensaje_error.set(format!("Error al consultar historial: {e}"));
                }
            }
            cargando.set(false);
        });
    };

    let ejecutar_calculo_80 = move || {
        let p = filtro_periodo.get_untracked();
        let m = filtro_materia.get_untracked();
        let g = filtro_grupo.get_untracked();
        let riesgo = solo_riesgo_80.get_untracked();

        calculando_80.set(true);
        error_80.set(String::new());

        leptos::task::spawn_local(async move {
            match calcular_porcentajes_asistencia(p, m, g, riesgo).await {
                Ok(lista) => {
                    resumen_80.set(lista);
                }
                Err(e) => {
                    resumen_80.set(Vec::new());
                    error_80.set(e.to_string());
                }
            }
            calculando_80.set(false);
        });
    };

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(filtros) = obtener_filtros_historial().await {
                opciones_filtro.set(filtros);
            }
        });
        cargar_pagina(1);
    });

    let limpiar_filtros = move |_| {
        busqueda.set(String::new());
        filtro_periodo.set(String::new());
        filtro_materia.set(String::new());
        filtro_grupo.set(String::new());
        filtro_sesion.set(0);
        fecha_inicio.set(String::new());
        fecha_fin.set(String::new());
        resumen_80.set(Vec::new());
        error_80.set(String::new());
        cargar_pagina(1);
    };

    view! {
        <div class="app-container">
            <section class="page-heading">
                <div>
                    <h2>"Historial y Reportes de Asistencia"</h2>
                    <p>"Consulta los registros históricos congelados por sesión, periodo, materia, grupo o alumno y revisa alertas de asistencia mínima (80%)."</p>
                </div>
            </section>

            {move || {
                let err = mensaje_error.get();
                if err.is_empty() {
                    None
                } else {
                    Some(view! {
                        <div
                            class="message error"
                            style="cursor: pointer;"
                            title="Haz clic para cerrar"
                            on:click=move |_| mensaje_error.set(String::new())
                        >
                            <div>{err}</div>
                            <div style="font-size: 0.8rem; font-weight: 400; margin-top: 0.45rem; opacity: 0.9;">
                                "Cerrando automáticamente..."
                            </div>
                        </div>
                    })
                }
            }}

            <section class="form-card">
                <h3>"Filtros de Búsqueda"</h3>
                <form on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    cargar_pagina(1);
                }>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Alumno o Matrícula"</label>
                            <input
                                type="text"
                                placeholder="Ej. 2317V0105 o Andrea"
                                prop:value=busqueda
                                on:input=move |ev| busqueda.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="form-group">
                            <label>"Sesión Específica"</label>
                            <select
                                prop:value=move || filtro_sesion.get().to_string()
                                on:change=move |ev| {
                                    let val = event_target_value(&ev).parse::<i64>().unwrap_or(0);
                                    filtro_sesion.set(val);
                                    cargar_pagina(1);
                                }
                            >
                                <option value="0">"Todas las sesiones"</option>
                                <For
                                    each=move || opciones_filtro.get().sesiones
                                    key=|s| s.id
                                    children=move |s| {
                                        let val = s.id.to_string();
                                        view! {
                                            <option value=val>{s.etiqueta}</option>
                                        }
                                    }
                                />
                            </select>
                        </div>

                        <div class="form-group">
                            <label>"Periodo Escolar"</label>
                            <select
                                prop:value=filtro_periodo
                                on:change=move |ev| filtro_periodo.set(event_target_value(&ev))
                            >
                                <option value="">"Todos los periodos"</option>
                                <For
                                    each=move || opciones_filtro.get().periodos
                                    key=|p| p.clone()
                                    children=move |p| {
                                        let val = p.clone();
                                        view! {
                                            <option value=val>{p}</option>
                                        }
                                    }
                                />
                            </select>
                        </div>

                        <div class="form-group">
                            <label>"Materia"</label>
                            <select
                                prop:value=filtro_materia
                                on:change=move |ev| filtro_materia.set(event_target_value(&ev))
                            >
                                <option value="">"Todas las materias"</option>
                                <For
                                    each=move || opciones_filtro.get().materias
                                    key=|m| m.clone()
                                    children=move |m| {
                                        let val = m.clone();
                                        view! {
                                            <option value=val>{m}</option>
                                        }
                                    }
                                />
                            </select>
                        </div>

                        <div class="form-group">
                            <label>"Grupo"</label>
                            <select
                                prop:value=filtro_grupo
                                on:change=move |ev| filtro_grupo.set(event_target_value(&ev))
                            >
                                <option value="">"Todos los grupos"</option>
                                <For
                                    each=move || opciones_filtro.get().grupos
                                    key=|g| g.clone()
                                    children=move |g| {
                                        let val = g.clone();
                                        view! {
                                            <option value=val>{g}</option>
                                        }
                                    }
                                />
                            </select>
                        </div>

                        <div class="form-group">
                            <label>"Desde la fecha"</label>
                            <input
                                type="date"
                                prop:value=fecha_inicio
                                on:input=move |ev| fecha_inicio.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="form-group">
                            <label>"Hasta la fecha"</label>
                            <input
                                type="date"
                                prop:value=fecha_fin
                                on:input=move |ev| fecha_fin.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <div class="form-actions" style="display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center;">
                        <button type="submit">
                            {move || if cargando.get() { "Buscando..." } else { "Filtrar registros" }}
                        </button>
                        <button type="button" class="secondary-button" on:click=limpiar_filtros>
                            "Limpiar filtros"
                        </button>
                        {move || {
                            let lista = pagina_datos.get().items;
                            if lista.is_empty() {
                                None
                            } else {
                                let href_csv = construir_data_uri_csv(&lista);
                                let sid = filtro_sesion.get();
                                let nombre_archivo = if sid > 0 {
                                    format!("historial_sesion_{}.csv", sid)
                                } else {
                                    "historial_asistencias_pagina.csv".to_string()
                                };
                                Some(view! {
                                    <a
                                        href=href_csv
                                        download=nombre_archivo
                                        style="background: #15803d; color: white; padding: 0.65rem 1.1rem; border-radius: 0.5rem; text-decoration: none; font-weight: 600; display: inline-block;"
                                    >
                                        "📥 Descargar CSV Página (Excel)"
                                    </a>
                                })
                            }
                        }}
                    </div>
                </form>
            </section>

            <section class="form-card" style="border-left: 5px solid #dc2626;">
                <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem;">
                    <div>
                        <h3>"⚠️ Porcentaje de Asistencia y Alerta del 80%"</h3>
                        <p class="section-description">
                            "Selecciona Materia y Grupo en los filtros de arriba y calcula quiénes están por debajo del 80% de asistencia en las sesiones registradas."
                        </p>
                    </div>
                    <div style="display: flex; gap: 0.75rem; align-items: center; flex-wrap: wrap;">
                        <label style="display: flex; align-items: center; gap: 0.4rem; font-weight: 600; cursor: pointer;">
                            <input
                                type="checkbox"
                                prop:checked=solo_riesgo_80
                                on:change=move |ev| {
                                    solo_riesgo_80.set(event_target_checked(&ev));
                                    if !filtro_materia.get_untracked().is_empty() && !filtro_grupo.get_untracked().is_empty() {
                                        ejecutar_calculo_80();
                                    }
                                }
                            />
                            "Solo en riesgo (< 80%)"
                        </label>
                        <button
                            type="button"
                            disabled=move || calculando_80.get()
                            on:click=move |_| ejecutar_calculo_80()
                        >
                            {move || if calculando_80.get() { "Calculando..." } else { "Calcular % Asistencia" }}
                        </button>
                    </div>
                </div>

                {move || {
                    let err = error_80.get();
                    if err.is_empty() {
                        None
                    } else {
                        Some(view! {
                            <div style="margin-top: 1rem; padding: 13px 16px; border-radius: 8px; border: 1px solid #fecaca; background: #fef2f2; color: #b91c1c; font-size: 14px; font-weight: 600;">
                                {err}
                            </div>
                        })
                    }
                }}

                {move || {
                    let filas = resumen_80.get();
                    if filas.is_empty() {
                        None
                    } else {
                        let en_riesgo_total = filas.iter().filter(|f| f.en_riesgo).count();
                        let estilo_resumen = if en_riesgo_total > 0 {
                            "margin-bottom: 1rem; padding: 13px 16px; border-radius: 8px; border: 1px solid #fecaca; background: #fef2f2; color: #b91c1c; font-size: 14px; font-weight: 600;"
                        } else {
                            "margin-bottom: 1rem; padding: 13px 16px; border-radius: 8px; border: 1px solid #bbf7d0; background: #f0fdf4; color: #166534; font-size: 14px; font-weight: 600;"
                        };
                        Some(view! {
                            <div style="margin-top: 1rem;">
                                <div style=estilo_resumen>
                                    {format!(
                                        "Alumnos evaluados: {} | En alerta (< 80%): {}",
                                        filas.len(),
                                        en_riesgo_total
                                    )}
                                </div>

                                <div class="table-wrapper">
                                    <table>
                                        <thead>
                                            <tr>
                                                <th>"Matrícula"</th>
                                                <th>"Alumno"</th>
                                                <th>"Grupo / Materia"</th>
                                                <th>"Sesiones"</th>
                                                <th>"Asist."</th>
                                                <th>"Retardos"</th>
                                                <th>"Faltas"</th>
                                                <th>"% Asistencia"</th>
                                                <th>"Estatus 80%"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            <For
                                                each=move || resumen_80.get()
                                                key=|f| (f.alumno_id, f.asistencias_count, f.total_sesiones)
                                                children=move |f| {
                                                    let pct_txt = format!("{:.1}%", f.porcentaje);
                                                    let badge_style = if f.en_riesgo {
                                                        "background: #fee2e2; color: #991b1b; padding: 0.2rem 0.6rem; border-radius: 999px; font-size: 0.78rem; font-weight: 700;"
                                                    } else {
                                                        "background: #dcfce7; color: #166534; padding: 0.2rem 0.6rem; border-radius: 999px; font-size: 0.78rem; font-weight: 700;"
                                                    };
                                                    let estado_txt = if f.en_riesgo {
                                                        "ALERTA (< 80%)"
                                                    } else {
                                                        "CUMPLE (>= 80%)"
                                                    };

                                                    view! {
                                                        <tr>
                                                            <td><strong>{f.matricula}</strong></td>
                                                            <td>{f.nombre_completo}</td>
                                                            <td>
                                                                <strong>{f.grupo_nombre}</strong>
                                                                <div style="font-size: 0.8rem; color: #64748b;">{f.materia_nombre}</div>
                                                            </td>
                                                            <td>{f.total_sesiones}</td>
                                                            <td>{f.asistencias_count}</td>
                                                            <td>{f.retardos_count}</td>
                                                            <td>{f.faltas_count}</td>
                                                            <td><strong>{pct_txt}</strong></td>
                                                            <td>
                                                                <span style=badge_style>{estado_txt}</span>
                                                            </td>
                                                        </tr>
                                                    }
                                                }
                                            />
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        })
                    }
                }}
            </section>

            <section style="display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 1rem; margin-bottom: 1.5rem;">
                {move || {
                    let datos = pagina_datos.get();
                    let lista = datos.items;
                    let en_pagina = lista.len();
                    let por_qr = lista.iter().filter(|r| r.tipo == "QR").count();
                    let otros = en_pagina.saturating_sub(por_qr);
                    let unicos: HashSet<String> = lista.iter().map(|r| r.matricula.clone()).collect();

                    view! {
                        <div class="form-card" style="margin-bottom: 0; padding: 1rem 1.25rem;">
                            <div style="font-size: 0.85rem; color: #64748b; font-weight: 600;">"Total Coincidencias"</div>
                            <div style="font-size: 1.75rem; font-weight: 700; color: #0f172a;">{datos.total}</div>
                        </div>
                        <div class="form-card" style="margin-bottom: 0; padding: 1rem 1.25rem;">
                            <div style="font-size: 0.85rem; color: #64748b; font-weight: 600;">"Alumnos en Página"</div>
                            <div style="font-size: 1.75rem; font-weight: 700; color: #0369a1;">{unicos.len()}</div>
                        </div>
                        <div class="form-card" style="margin-bottom: 0; padding: 1rem 1.25rem;">
                            <div style="font-size: 0.85rem; color: #64748b; font-weight: 600;">"QR / Manual (Página)"</div>
                            <div style="font-size: 1.75rem; font-weight: 700; color: #15803d;">
                                {format!("{} / {}", por_qr, otros)}
                            </div>
                        </div>
                    }
                }}
            </section>

            <section class="table-card">
                <div class="table-heading" style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem;">
                    <div>
                        <h3>{move || format!("Registros Encontrados ({} en total)", pagina_datos.get().total)}</h3>
                        <p class="section-description">"Mostrando hasta 50 registros por página. Los datos de carrera, grupo, semestre y modalidad corresponden al momento en que se tomó la lista."</p>
                    </div>

                    {move || {
                        let datos = pagina_datos.get();
                        let total_paginas = ((datos.total as f64) / (datos.por_pagina as f64)).ceil().max(1.0) as i64;
                        let pag = datos.pagina;
                        view! {
                            <div style="display: flex; gap: 0.5rem; align-items: center;">
                                <button
                                    type="button"
                                    class="secondary-button"
                                    disabled=move || pag <= 1
                                    on:click=move |_| cargar_pagina(pag - 1)
                                >
                                    "← Anterior"
                                </button>
                                <span style="font-weight: 600; padding: 0 0.5rem;">
                                    {format!("Página {} de {}", pag, total_paginas)}
                                </span>
                                <button
                                    type="button"
                                    class="secondary-button"
                                    disabled=move || pag >= total_paginas
                                    on:click=move |_| cargar_pagina(pag + 1)
                                >
                                    "Siguiente →"
                                </button>
                            </div>
                        }
                    }}
                </div>
                <div class="table-wrapper">
                    <table>
                        <thead>
                            <tr>
                                <th>"Sesión"</th>
                                <th>"Fecha / Hora"</th>
                                <th>"Matrícula"</th>
                                <th>"Alumno"</th>
                                <th>"Grupo / Sem."</th>
                                <th>"Materia"</th>
                                <th>"Docente"</th>
                                <th>"Periodo"</th>
                                <th>"Tipo"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || pagina_datos.get().items
                                key=|r| r.id
                                children=move |r| view! {
                                    <tr>
                                        <td>
                                            <span style="background: #e0f2fe; color: #0369a1; padding: 0.2rem 0.55rem; border-radius: 999px; font-size: 0.78rem; font-weight: 700;">
                                                {format!("#{}", r.sesion_id)}
                                            </span>
                                        </td>
                                        <td>
                                            <strong>{r.fecha}</strong>
                                            <div style="font-size: 0.8rem; color: #64748b;">{r.hora_registro}</div>
                                        </td>
                                        <td><strong>{r.matricula}</strong></td>
                                        <td>{r.nombre_completo}</td>
                                        <td>
                                            <strong>{r.grupo_nombre}</strong>
                                            <div style="font-size: 0.8rem; color: #64748b;">
                                                {format!("{}° ({})", r.semestre, r.modalidad)}
                                            </div>
                                        </td>
                                        <td>{r.materia_nombre}</td>
                                        <td>{r.docente_nombre}</td>
                                        <td>{r.periodo_etiqueta}</td>
                                        <td>
                                            <span style="background: #dcfce7; color: #166534; padding: 0.2rem 0.55rem; border-radius: 999px; font-size: 0.78rem; font-weight: 700;">
                                                {r.tipo}
                                            </span>
                                        </td>
                                    </tr>
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>
        </div>
    }
}