use crate::catalogos::{
    activar_periodo, crear_carrera, crear_grupo, crear_materia, obtener_carreras,
    obtener_grupos, obtener_materias, obtener_periodos, Carrera, GrupoVista, MateriaVista,
    Periodo,
};
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn CatalogosPage() -> impl IntoView {
    let carreras = RwSignal::<Vec<Carrera>>::new(Vec::new());
    let grupos = RwSignal::<Vec<GrupoVista>>::new(Vec::new());
    let materias = RwSignal::<Vec<MateriaVista>>::new(Vec::new());
    let periodos = RwSignal::<Vec<Periodo>>::new(Vec::new());

    let carrera_clave = RwSignal::new(String::new());
    let carrera_nombre = RwSignal::new(String::new());

    let grupo_nombre = RwSignal::new(String::new());
    let grupo_carrera_id = RwSignal::new(0_i64);

    let materia_clave = RwSignal::new(String::new());
    let materia_nombre = RwSignal::new(String::new());
    let materia_carrera_id = RwSignal::new(0_i64);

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

    let recargar_todo = move || {
        leptos::task::spawn_local(async move {
            if let Ok(c) = obtener_carreras().await {
                if let Some(primera) = c.first() {
                    if grupo_carrera_id.get_untracked() == 0 {
                        grupo_carrera_id.set(primera.id);
                    }
                    if materia_carrera_id.get_untracked() == 0 {
                        materia_carrera_id.set(primera.id);
                    }
                }
                carreras.set(c);
            }
            if let Ok(g) = obtener_grupos().await {
                grupos.set(g);
            }
            if let Ok(m) = obtener_materias().await {
                materias.set(m);
            }
            if let Ok(p) = obtener_periodos().await {
                periodos.set(p);
            }
        });
    };

    Effect::new(move |_| {
        recargar_todo();
    });

    let guardar_carrera = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let clave = carrera_clave.get();
        let nombre = carrera_nombre.get();

        leptos::task::spawn_local(async move {
            match crear_carrera(clave, nombre).await {
                Ok(nueva) => {
                    mensaje.set(format!("Carrera '{}' registrada.", nueva.nombre));
                    es_error.set(false);
                    carrera_clave.set(String::new());
                    carrera_nombre.set(String::new());
                    recargar_todo();
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
        });
    };

    let guardar_grupo = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let nombre = grupo_nombre.get();
        let cid = grupo_carrera_id.get();

        leptos::task::spawn_local(async move {
            match crear_grupo(nombre, cid).await {
                Ok(nuevo) => {
                    mensaje.set(format!("Grupo '{}' registrado.", nuevo.nombre));
                    es_error.set(false);
                    grupo_nombre.set(String::new());
                    recargar_todo();
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
        });
    };

    let guardar_materia = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let clave = materia_clave.get();
        let nombre = materia_nombre.get();
        let cid = materia_carrera_id.get();

        leptos::task::spawn_local(async move {
            match crear_materia(clave, nombre, cid).await {
                Ok(nueva) => {
                    mensaje.set(format!("Materia '{}' registrada.", nueva.nombre));
                    es_error.set(false);
                    materia_clave.set(String::new());
                    materia_nombre.set(String::new());
                    recargar_todo();
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
        });
    };

    view! {
        <div class="app-container">
            <section class="page-heading">
                <div>
                    <h2>"Catálogos Académicos y Periodos"</h2>
                    <p>"Administra carreras, grupos, materias y el periodo escolar activo."</p>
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

            <section class="table-card">
                <div class="table-heading">
                    <div>
                        <h3>"Periodos Escolares (2024 - 2027)"</h3>
                        <p class="section-description">"Solo un periodo puede estar activo a la vez."</p>
                    </div>
                </div>
                <div class="table-wrapper">
                    <table>
                        <thead>
                            <tr>
                                <th>"Periodo"</th>
                                <th>"Año"</th>
                                <th>"Inicio"</th>
                                <th>"Fin"</th>
                                <th>"Estado"</th>
                                <th>"Acción"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || periodos.get()
                                key=|p| (p.id, p.activo)
                                children=move |p| {
                                    let pid = p.id;
                                    let activo = p.activo;
                                    view! {
                                        <tr>
                                            <td><strong>{p.tipo}</strong></td>
                                            <td>{p.anio}</td>
                                            <td>{p.fecha_inicio}</td>
                                            <td>{p.fecha_fin}</td>
                                            <td>
                                                <span class=if activo { "status-active" } else { "status-inactive" }>
                                                    {if activo { "Activo" } else { "Inactivo" }}
                                                </span>
                                            </td>
                                            <td>
                                                {if activo {
                                                    view! { <span>"Periodo en curso"</span> }.into_any()
                                                } else {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="edit-button"
                                                            on:click=move |_| {
                                                                leptos::task::spawn_local(async move {
                                                                    match activar_periodo(pid).await {
                                                                        Ok(_) => {
                                                                            mensaje.set("Periodo activo actualizado.".to_string());
                                                                            es_error.set(false);
                                                                            recargar_todo();
                                                                        }
                                                                        Err(e) => {
                                                                            mensaje.set(e.to_string());
                                                                            es_error.set(true);
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                        >
                                                            "Activar"
                                                        </button>
                                                    }.into_any()
                                                }}
                                            </td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>

            <section class="form-card">
                <h3>"1. Catálogo de Carreras"</h3>
                <form on:submit=guardar_carrera>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Clave *"</label>
                            <input
                                type="text"
                                placeholder="Ej. ISC"
                                prop:value=carrera_clave
                                on:input=move |ev| carrera_clave.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Nombre de la carrera *"</label>
                            <input
                                type="text"
                                placeholder="Ej. Ingeniería en Sistemas Computacionales"
                                prop:value=carrera_nombre
                                on:input=move |ev| carrera_nombre.set(event_target_value(&ev))
                            />
                        </div>
                    </div>
                    <div class="form-actions">
                        <button type="submit">"Agregar carrera"</button>
                    </div>
                </form>

                <div class="table-wrapper" style="margin-top: 1rem;">
                    <table>
                        <thead>
                            <tr>
                                <th>"Clave"</th>
                                <th>"Nombre"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || carreras.get()
                                key=|c| c.id
                                children=move |c| view! {
                                    <tr>
                                        <td><strong>{c.clave}</strong></td>
                                        <td>{c.nombre}</td>
                                    </tr>
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>

            <section class="form-card">
                <h3>"2. Catálogo de Grupos"</h3>
                <form on:submit=guardar_grupo>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Grupo *"</label>
                            <input
                                type="text"
                                placeholder="Ej. 5A"
                                prop:value=grupo_nombre
                                on:input=move |ev| grupo_nombre.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Carrera *"</label>
                            <select
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        grupo_carrera_id.set(id);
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
                    </div>
                    <div class="form-actions">
                        <button type="submit">"Agregar grupo"</button>
                    </div>
                </form>

                <div class="table-wrapper" style="margin-top: 1rem;">
                    <table>
                        <thead>
                            <tr>
                                <th>"Grupo"</th>
                                <th>"Carrera"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || grupos.get()
                                key=|g| g.id
                                children=move |g| view! {
                                    <tr>
                                        <td><strong>{g.nombre}</strong></td>
                                        <td>{g.carrera_nombre}</td>
                                    </tr>
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>

            <section class="form-card">
                <h3>"3. Catálogo de Materias"</h3>
                <form on:submit=guardar_materia>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Clave de materia *"</label>
                            <input
                                type="text"
                                placeholder="Ej. AEB-1055"
                                prop:value=materia_clave
                                on:input=move |ev| materia_clave.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Nombre de la materia *"</label>
                            <input
                                type="text"
                                placeholder="Ej. Programación Web"
                                prop:value=materia_nombre
                                on:input=move |ev| materia_nombre.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Carrera *"</label>
                            <select
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        materia_carrera_id.set(id);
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
                    </div>
                    <div class="form-actions">
                        <button type="submit">"Agregar materia"</button>
                    </div>
                </form>

                <div class="table-wrapper" style="margin-top: 1rem;">
                    <table>
                        <thead>
                            <tr>
                                <th>"Clave"</th>
                                <th>"Materia"</th>
                                <th>"Carrera"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || materias.get()
                                key=|m| m.id
                                children=move |m| view! {
                                    <tr>
                                        <td><strong>{m.clave}</strong></td>
                                        <td>{m.nombre}</td>
                                        <td>{m.carrera_nombre}</td>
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