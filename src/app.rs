use crate::academico::{
    guardar_alumno_completo, importar_alumnos_csv, obtener_alumnos_paginados, AlumnoCompleto,
    AlumnosPagina,
};
use crate::catalogos::{obtener_carreras, obtener_grupos, Carrera, GrupoVista};
use crate::vista_catalogos::CatalogosPage;
use crate::vista_docentes::DocentesPage;
use crate::vista_historial::HistorialPage;
use crate::vista_sesion::{AsistenciaAlumnoPage, SesionEnVivoPage};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    hooks::use_location,
    StaticSegment,
};
use std::time::Duration;

const ALUMNOS_POR_PAGINA: i64 = 25;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="es">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options=options.clone()/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
fn AdminNavbar() -> impl IntoView {
    let location = use_location();
    let mostrar_nav = move || !location.pathname.get().starts_with("/asistencia");

    view! {
        <Show when=mostrar_nav>
            <nav style="background: #1e293b; padding: 0.75rem 2rem; display: flex; gap: 1.5rem; align-items: center; flex-wrap: wrap;">
                <a href="/" style="color: white; text-decoration: none; font-weight: 600;">"👨‍🎓 Alumnos"</a>
                <a href="/catalogos" style="color: #93c5fd; text-decoration: none; font-weight: 600;">"📚 Catálogos y Periodos"</a>
                <a href="/docentes" style="color: #86efac; text-decoration: none; font-weight: 600;">"🧑‍🏫 Docentes y Asignaciones"</a>
                <a href="/sesion" style="color: #fde047; text-decoration: none; font-weight: 700;">"📲 Pasar Lista (QR en Vivo)"</a>
                <a href="/historial" style="color: #f9a8d4; text-decoration: none; font-weight: 700;">"📊 Historial y Reportes"</a>
            </nav>
        </Show>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/asistencia-escolar.css"/>
        <Title text="Sistema de Asistencia Escolar - TecNM Chicontepec"/>

        <Router>
            <AdminNavbar />

            <main>
                <Routes fallback=|| "Página no encontrada.".into_view()>
                    <Route path=StaticSegment("") view=HomePage />
                    <Route path=StaticSegment("catalogos") view=CatalogosPage />
                    <Route path=StaticSegment("docentes") view=DocentesPage />
                    <Route path=StaticSegment("sesion") view=SesionEnVivoPage />
                    <Route path=StaticSegment("asistencia") view=AsistenciaAlumnoPage />
                    <Route path=StaticSegment("historial") view=HistorialPage />
                </Routes>
            </main>
        </Router>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let pagina_datos = RwSignal::<AlumnosPagina>::new(AlumnosPagina {
        items: Vec::new(),
        total: 0,
        pagina: 1,
        por_pagina: ALUMNOS_POR_PAGINA,
    });
    let carreras = RwSignal::<Vec<Carrera>>::new(Vec::new());
    let grupos = RwSignal::<Vec<GrupoVista>>::new(Vec::new());

    // Filtros y paginación de la tabla
    let filtro_busqueda = RwSignal::new(String::new());
    let filtro_carrera = RwSignal::new(0_i64);
    let filtro_grupo = RwSignal::new(0_i64);
    let pagina_actual = RwSignal::new(1_i64);

    // Formulario individual (alta / edición)
    let editando_id = RwSignal::<Option<i64>>::new(None);
    let matricula = RwSignal::new(String::new());
    let nombre = RwSignal::new(String::new());
    let apellido_paterno = RwSignal::new(String::new());
    let apellido_materno = RwSignal::new(String::new());
    let fecha_nacimiento = RwSignal::new(String::new());
    let carrera_id = RwSignal::new(0_i64);
    let grupo_id = RwSignal::new(0_i64);
    let semestre = RwSignal::new(1_i16);
    let turno = RwSignal::new("MATUTINO".to_string());
    let modalidad = RwSignal::new("ESCOLARIZADA".to_string());

    // Carga masiva por CSV
    let csv_texto = RwSignal::new(String::new());
    let importando_csv = RwSignal::new(false);
    let resumen_csv = RwSignal::<Option<String>>::new(None);
    let errores_csv = RwSignal::<Vec<String>>::new(Vec::new());

    let mensaje = RwSignal::new(String::new());
    let es_error = RwSignal::new(false);

    // Ocultar automáticamente el cuadro flotante después de 3 segundos
    Effect::new(move |_| {
        if !mensaje.get().is_empty() {
            set_timeout(
                move || {
                    mensaje.set(String::new());
                },
                Duration::from_secs(3),
            );
        }
    });

    let limpiar_formulario = move || {
        editando_id.set(None);
        matricula.set(String::new());
        nombre.set(String::new());
        apellido_paterno.set(String::new());
        apellido_materno.set(String::new());
        fecha_nacimiento.set(String::new());
        semestre.set(1);
        turno.set("MATUTINO".to_string());
        modalidad.set("ESCOLARIZADA".to_string());
    };

    let cargar_catalogos = move || {
        leptos::task::spawn_local(async move {
            if let Ok(c) = obtener_carreras().await {
                if let Some(primera) = c.first() {
                    if carrera_id.get_untracked() == 0 {
                        carrera_id.set(primera.id);
                    }
                }
                carreras.set(c);
            }
            if let Ok(g) = obtener_grupos().await {
                if let Some(primero) = g.first() {
                    if grupo_id.get_untracked() == 0 {
                        grupo_id.set(primero.id);
                    }
                }
                grupos.set(g);
            }
        });
    };

    let cargar_pagina = move |pag: i64| {
        let b = filtro_busqueda.get_untracked();
        let cid = filtro_carrera.get_untracked();
        let gid = filtro_grupo.get_untracked();
        let pag_segura = pag.max(1);

        leptos::task::spawn_local(async move {
            match obtener_alumnos_paginados(b, cid, gid, pag_segura, ALUMNOS_POR_PAGINA).await {
                Ok(res) => {
                    pagina_actual.set(res.pagina);
                    pagina_datos.set(res);
                }
                Err(e) => {
                    mensaje.set(format!("Error al cargar alumnos: {e}"));
                    es_error.set(true);
                }
            }
        });
    };

    Effect::new(move |_| {
        cargar_catalogos();
        cargar_pagina(1);
    });

    let guardar = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let id = editando_id.get();
        let mat = matricula.get();
        let nom = nombre.get();
        let pat = apellido_paterno.get();
        let mat_ap = apellido_materno.get();
        let fnac = fecha_nacimiento.get();
        let cid = carrera_id.get();
        let gid = grupo_id.get();
        let sem = semestre.get();
        let tur = turno.get();
        let mod_val = modalidad.get();
        let pag_actual = pagina_actual.get();

        leptos::task::spawn_local(async move {
            match guardar_alumno_completo(
                id, mat, nom, pat, mat_ap, fnac, cid, gid, sem, tur, mod_val,
            )
            .await
            {
                Ok(_) => {
                    mensaje.set(if id.is_some() {
                        "Datos del alumno actualizados.".to_string()
                    } else {
                        "Alumno registrado correctamente.".to_string()
                    });
                    es_error.set(false);
                    limpiar_formulario();
                    cargar_pagina(if id.is_some() { pag_actual } else { 1 });
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
        });
    };

    let ejecutar_importacion_csv = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let contenido = csv_texto.get();
        if contenido.trim().is_empty() {
            mensaje.set("Pega o carga el contenido CSV antes de importar.".to_string());
            es_error.set(true);
            return;
        }

        importando_csv.set(true);
        resumen_csv.set(None);
        errores_csv.set(Vec::new());
        mensaje.set(String::new());

        leptos::task::spawn_local(async move {
            match importar_alumnos_csv(contenido).await {
                Ok(res) => {
                    resumen_csv.set(Some(format!(
                        "Importación finalizada: {} registros procesados/actualizados, {} omitidos.",
                        res.procesados, res.omitidos
                    )));
                    errores_csv.set(res.errores);
                    mensaje.set(format!(
                        "CSV importado: {} alumnos procesados.",
                        res.procesados
                    ));
                    es_error.set(false);
                    cargar_pagina(1);
                }
                Err(e) => {
                    mensaje.set(format!("Error en importación CSV: {e}"));
                    es_error.set(true);
                }
            }
            importando_csv.set(false);
        });
    };

    view! {
        <div class="app-container">
            <section class="page-heading">
                <div>
                    <h2>"Padrón de Alumnos"</h2>
                    <p>"Registra, edita o importa por lote (CSV) a los estudiantes con su carrera, grupo, semestre y modalidad."</p>
                </div>
            </section>

            {move || {
                let txt = mensaje.get();
                if txt.is_empty() {
                    None
                } else {
                    Some(view! {
                        <div
                            class=move || if es_error.get() { "message error" } else { "message success" }
                            style="cursor: pointer;"
                            title="Haz clic para cerrar"
                            on:click=move |_| mensaje.set(String::new())
                        >
                            <div>{txt}</div>
                            <div style="font-size: 0.8rem; font-weight: 400; margin-top: 0.45rem; opacity: 0.9;">
                                "Cerrando automáticamente..."
                            </div>
                        </div>
                    })
                }
            }}

            // ==========================================
            // 1. REGISTRO / EDICIÓN INDIVIDUAL
            // ==========================================
            <section class="form-card">
                <h3>{move || if editando_id.get().is_some() { "Editar Alumno" } else { "Registrar Nuevo Alumno" }}</h3>
                <form on:submit=guardar>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Matrícula *"</label>
                            <input
                                type="text"
                                placeholder="Ej. 221T0123"
                                prop:value=matricula
                                on:input=move |ev| matricula.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Nombre(s) *"</label>
                            <input
                                type="text"
                                placeholder="Ej. María Fernanda"
                                prop:value=nombre
                                on:input=move |ev| nombre.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Apellido Paterno *"</label>
                            <input
                                type="text"
                                placeholder="Ej. Hernández"
                                prop:value=apellido_paterno
                                on:input=move |ev| apellido_paterno.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Apellido Materno"</label>
                            <input
                                type="text"
                                placeholder="Ej. Gómez"
                                prop:value=apellido_materno
                                on:input=move |ev| apellido_materno.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Fecha de Nacimiento"</label>
                            <input
                                type="date"
                                prop:value=fecha_nacimiento
                                on:input=move |ev| fecha_nacimiento.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Carrera *"</label>
                            <select
                                prop:value=move || carrera_id.get().to_string()
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        carrera_id.set(id);
                                    }
                                }
                            >
                                <For
                                    each=move || carreras.get()
                                    key=|c| c.id
                                    children=move |c| view! {
                                        <option value=c.id.to_string()>{format!("{} - {}", c.clave, c.nombre)}</option>
                                    }
                                />
                            </select>
                        </div>
                        <div class="form-group">
                            <label>"Grupo *"</label>
                            <select
                                prop:value=move || grupo_id.get().to_string()
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        grupo_id.set(id);
                                    }
                                }
                            >
                                <For
                                    each=move || grupos.get()
                                    key=|g| g.id
                                    children=move |g| view! {
                                        <option value=g.id.to_string()>{format!("{} ({})", g.nombre, g.carrera_nombre)}</option>
                                    }
                                />
                            </select>
                        </div>
                        <div class="form-group">
                            <label>"Semestre *"</label>
                            <input
                                type="number"
                                min="1"
                                max="12"
                                prop:value=move || semestre.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(s) = event_target_value(&ev).parse::<i16>() {
                                        semestre.set(s);
                                    }
                                }
                            />
                        </div>
                        <div class="form-group">
                            <label>"Turno *"</label>
                            <select
                                prop:value=turno
                                on:change=move |ev| turno.set(event_target_value(&ev))
                            >
                                <option value="MATUTINO">"Matutino"</option>
                                <option value="VESPERTINO">"Vespertino"</option>
                                <option value="SABATINO">"Sabatino"</option>
                            </select>
                        </div>
                        <div class="form-group">
                            <label>"Modalidad *"</label>
                            <select
                                prop:value=modalidad
                                on:change=move |ev| modalidad.set(event_target_value(&ev))
                            >
                                <option value="ESCOLARIZADA">"Escolarizada"</option>
                                <option value="MIXTA">"Mixta"</option>
                                <option value="SABATINA">"Sabatina"</option>
                            </select>
                        </div>
                    </div>

                    <div class="form-actions">
                        <button type="submit">
                            {move || if editando_id.get().is_some() { "Actualizar alumno" } else { "Guardar alumno" }}
                        </button>
                        {move || if editando_id.get().is_some() {
                            Some(view! {
                                <button type="button" class="secondary-button" on:click=move |_| limpiar_formulario()>
                                    "Cancelar edición"
                                </button>
                            })
                        } else {
                            None
                        }}
                    </div>
                </form>
            </section>

            // ==========================================
            // 2. CARGA MASIVA CSV (PADRÓN DE 1,200+ ALUMNOS)
            // ==========================================
            <section class="form-card">
                <h3>"Carga Masiva de Alumnos (CSV)"</h3>
                <p class="section-description">
                    "Pega líneas separadas por coma o punto y coma con el formato: "
                    <code>"matricula,nombre,apellido_paterno,apellido_materno,carrera_clave,grupo_nombre,semestre,turno,modalidad"</code>
                </p>
                <form on:submit=ejecutar_importacion_csv>
                    <div class="form-group" style="margin-bottom: 1rem;">
                        <textarea
                            rows="5"
                            style="width: 100%; font-family: monospace; padding: 0.75rem; border-radius: 0.5rem; border: 1px solid #cbd5e1;"
                            placeholder="Ejemplo:\n2317V0105,Andrea,Hernandez,Diaz,ISC,A,7,MATUTINO,ESCOLARIZADA\n2317V0154,Cesar,Hernandez,Diaz,IGE,A,7,SABATINO,SABATINA"
                            prop:value=csv_texto
                            on:input=move |ev| csv_texto.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="form-actions" style="display: flex; gap: 0.75rem; flex-wrap: wrap;">
                        <button type="submit" disabled=move || importando_csv.get()>
                            {move || if importando_csv.get() { "Importando padrón..." } else { "📥 Importar CSV" }}
                        </button>
                        <button
                            type="button"
                            class="secondary-button"
                            on:click=move |_| {
                                csv_texto.set(String::new());
                                resumen_csv.set(None);
                                errores_csv.set(Vec::new());
                            }
                        >
                            "Limpiar CSV"
                        </button>
                    </div>
                </form>

                {move || {
                    resumen_csv.get().map(|res| {
                        let errs = errores_csv.get();
                        view! {
                            <div style="margin-top: 1rem; padding: 13px 16px; border-radius: 8px; border: 1px solid #bbf7d0; background: #f0fdf4; color: #166534; font-size: 14px; line-height: 1.5;">
                                <div>{res}</div>
                                {if errs.is_empty() {
                                    None
                                } else {
                                    Some(view! {
                                        <ul style="margin-top: 0.5rem; padding-left: 1.25rem; font-size: 0.85rem;">
                                            <For
                                                each=move || errs.clone()
                                                key=|e| e.clone()
                                                children=move |e| view! { <li>{e}</li> }
                                            />
                                        </ul>
                                    })
                                }}
                            </div>
                        }
                    })
                }}
            </section>

            // ==========================================
            // 3. BUSCADOR, FILTROS Y TABLA PAGINADA
            // ==========================================
            <section class="form-card">
                <h3>"Buscar y Filtrar Padrón"</h3>
                <form on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    cargar_pagina(1);
                }>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Matrícula o Nombre"</label>
                            <input
                                type="text"
                                placeholder="Ej. 2317V0105 o Hernández"
                                prop:value=filtro_busqueda
                                on:input=move |ev| filtro_busqueda.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Filtrar por Carrera"</label>
                            <select
                                prop:value=move || filtro_carrera.get().to_string()
                                on:change=move |ev| {
                                    let val = event_target_value(&ev).parse::<i64>().unwrap_or(0);
                                    filtro_carrera.set(val);
                                    cargar_pagina(1);
                                }
                            >
                                <option value="0">"Todas las carreras"</option>
                                <For
                                    each=move || carreras.get()
                                    key=|c| c.id
                                    children=move |c| view! {
                                        <option value=c.id.to_string()>{format!("{} - {}", c.clave, c.nombre)}</option>
                                    }
                                />
                            </select>
                        </div>
                        <div class="form-group">
                            <label>"Filtrar por Grupo"</label>
                            <select
                                prop:value=move || filtro_grupo.get().to_string()
                                on:change=move |ev| {
                                    let val = event_target_value(&ev).parse::<i64>().unwrap_or(0);
                                    filtro_grupo.set(val);
                                    cargar_pagina(1);
                                }
                            >
                                <option value="0">"Todos los grupos"</option>
                                <For
                                    each=move || grupos.get()
                                    key=|g| g.id
                                    children=move |g| view! {
                                        <option value=g.id.to_string()>{format!("{} ({})", g.nombre, g.carrera_nombre)}</option>
                                    }
                                />
                            </select>
                        </div>
                    </div>
                    <div class="form-actions" style="display: flex; gap: 0.75rem; flex-wrap: wrap;">
                        <button type="submit">"Buscar"</button>
                        <button
                            type="button"
                            class="secondary-button"
                            on:click=move |_| {
                                filtro_busqueda.set(String::new());
                                filtro_carrera.set(0);
                                filtro_grupo.set(0);
                                cargar_pagina(1);
                            }
                        >
                            "Mostrar todos"
                        </button>
                    </div>
                </form>
            </section>

            <section class="table-card">
                <div class="table-heading" style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem;">
                    <div>
                        <h3>{move || format!("Alumnos Registrados ({} en total)", pagina_datos.get().total)}</h3>
                        <p class="section-description">"Mostrando hasta 25 registros por página para mantener fluidez con padrones grandes."</p>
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
                                <th>"Matrícula"</th>
                                <th>"Nombre Completo"</th>
                                <th>"Carrera"</th>
                                <th>"Grupo"</th>
                                <th>"Semestre"</th>
                                <th>"Modalidad"</th>
                                <th>"Acción"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || pagina_datos.get().items
                                key=|a: &AlumnoCompleto| (a.id, a.grupo_id, a.carrera_id, a.semestre)
                                children=move |a| {
                                    let alumno_clon = a.clone();
                                    let nombre_completo = format!(
                                        "{} {} {}",
                                        a.nombre,
                                        a.apellido_paterno,
                                        a.apellido_materno.clone().unwrap_or_default()
                                    );
                                    view! {
                                        <tr>
                                            <td><strong>{a.matricula}</strong></td>
                                            <td>{nombre_completo}</td>
                                            <td>{a.carrera_clave.unwrap_or_else(|| "Sin asignar".to_string())}</td>
                                            <td><strong>{a.grupo_nombre.unwrap_or_else(|| "Sin grupo".to_string())}</strong></td>
                                            <td>{format!("{}°", a.semestre)}</td>
                                            <td>{a.modalidad}</td>
                                            <td>
                                                <button
                                                    type="button"
                                                    class="edit-button"
                                                    on:click=move |_| {
                                                        editando_id.set(Some(alumno_clon.id));
                                                        matricula.set(alumno_clon.matricula.clone());
                                                        nombre.set(alumno_clon.nombre.clone());
                                                        apellido_paterno.set(alumno_clon.apellido_paterno.clone());
                                                        apellido_materno.set(alumno_clon.apellido_materno.clone().unwrap_or_default());
                                                        fecha_nacimiento.set(alumno_clon.fecha_nacimiento.clone().unwrap_or_default());
                                                        if let Some(cid) = alumno_clon.carrera_id {
                                                            carrera_id.set(cid);
                                                        }
                                                        if let Some(gid) = alumno_clon.grupo_id {
                                                            grupo_id.set(gid);
                                                        }
                                                        semestre.set(alumno_clon.semestre);
                                                        turno.set(alumno_clon.turno.clone());
                                                        modalidad.set(alumno_clon.modalidad.clone());
                                                    }
                                                >
                                                    "Editar"
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>
        </div>
    }
}