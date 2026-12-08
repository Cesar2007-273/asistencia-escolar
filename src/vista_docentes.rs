use crate::academico::{
    crear_asignacion, crear_docente, obtener_asignaciones, obtener_docentes, AsignacionVista,
    UsuarioVista,
};
use crate::catalogos::{obtener_grupos, obtener_materias, GrupoVista, MateriaVista};
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn DocentesPage() -> impl IntoView {
    let docentes = RwSignal::<Vec<UsuarioVista>>::new(Vec::new());
    let asignaciones = RwSignal::<Vec<AsignacionVista>>::new(Vec::new());
    let materias = RwSignal::<Vec<MateriaVista>>::new(Vec::new());
    let grupos = RwSignal::<Vec<GrupoVista>>::new(Vec::new());

    // Formulario Docente
    let doc_nombre = RwSignal::new(String::new());
    let doc_correo = RwSignal::new(String::new());
    let doc_pass = RwSignal::new(String::new());

    // Formulario Asignación
    let sel_docente_id = RwSignal::new(0_i64);
    let sel_materia_id = RwSignal::new(0_i64);
    let sel_grupo_id = RwSignal::new(0_i64);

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

    let recargar = move || {
        leptos::task::spawn_local(async move {
            if let Ok(d) = obtener_docentes().await {
                if let Some(primero) = d.first() {
                    if sel_docente_id.get_untracked() == 0 {
                        sel_docente_id.set(primero.id);
                    }
                }
                docentes.set(d);
            }
            if let Ok(m) = obtener_materias().await {
                if let Some(primera) = m.first() {
                    if sel_materia_id.get_untracked() == 0 {
                        sel_materia_id.set(primera.id);
                    }
                }
                materias.set(m);
            }
            if let Ok(g) = obtener_grupos().await {
                if let Some(primero) = g.first() {
                    if sel_grupo_id.get_untracked() == 0 {
                        sel_grupo_id.set(primero.id);
                    }
                }
                grupos.set(g);
            }
            if let Ok(a) = obtener_asignaciones().await {
                asignaciones.set(a);
            }
        });
    };

    Effect::new(move |_| {
        recargar();
    });

    let guardar_docente = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let nom = doc_nombre.get();
        let cor = doc_correo.get();
        let pas = doc_pass.get();

        leptos::task::spawn_local(async move {
            match crear_docente(nom, cor, pas).await {
                Ok(nuevo) => {
                    mensaje.set(format!("Docente '{}' registrado.", nuevo.nombre_completo));
                    es_error.set(false);
                    doc_nombre.set(String::new());
                    doc_correo.set(String::new());
                    doc_pass.set(String::new());
                    recargar();
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
        });
    };

    let guardar_asignacion = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let did = sel_docente_id.get();
        let mid = sel_materia_id.get();
        let gid = sel_grupo_id.get();

        leptos::task::spawn_local(async move {
            match crear_asignacion(did, mid, gid).await {
                Ok(_) => {
                    mensaje.set("Asignación académica registrada en el periodo activo.".to_string());
                    es_error.set(false);
                    recargar();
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
                    <h2>"Docentes y Carga Académica"</h2>
                    <p>"Registra profesores y asígnales las materias y grupos que imparten en el periodo activo."</p>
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

            <section class="form-card">
                <h3>"1. Registrar Docente"</h3>
                <form on:submit=guardar_docente>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Nombre completo *"</label>
                            <input
                                type="text"
                                placeholder="Ej. Ing. Juan Pérez López"
                                prop:value=doc_nombre
                                on:input=move |ev| doc_nombre.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Correo institucional *"</label>
                            <input
                                type="email"
                                placeholder="juan.perez@chicontepec.tecnm.mx"
                                prop:value=doc_correo
                                on:input=move |ev| doc_correo.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-group">
                            <label>"Contraseña de acceso *"</label>
                            <input
                                type="password"
                                placeholder="Contraseña"
                                prop:value=doc_pass
                                on:input=move |ev| doc_pass.set(event_target_value(&ev))
                            />
                        </div>
                    </div>
                    <div class="form-actions">
                        <button type="submit">"Guardar docente"</button>
                    </div>
                </form>

                <div class="table-wrapper" style="margin-top: 1rem;">
                    <table>
                        <thead>
                            <tr>
                                <th>"Nombre"</th>
                                <th>"Correo"</th>
                                <th>"Rol"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || docentes.get()
                                key=|d| d.id
                                children=move |d| view! {
                                    <tr>
                                        <td><strong>{d.nombre_completo}</strong></td>
                                        <td>{d.correo}</td>
                                        <td>{d.rol}</td>
                                    </tr>
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>

            <section class="form-card">
                <h3>"2. Asignar Materia y Grupo (Periodo Activo)"</h3>
                <p class="section-description">"Asegúrate de tener un periodo activo en 'Catálogos y Periodos'."</p>
                <form on:submit=guardar_asignacion>
                    <div class="form-grid">
                        <div class="form-group">
                            <label>"Docente *"</label>
                            <select
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        sel_docente_id.set(id);
                                    }
                                }
                            >
                                <For
                                    each=move || docentes.get()
                                    key=|d| d.id
                                    children=move |d| view! {
                                        <option value=d.id.to_string()>{d.nombre_completo}</option>
                                    }
                                />
                            </select>
                        </div>

                        <div class="form-group">
                            <label>"Materia *"</label>
                            <select
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        sel_materia_id.set(id);
                                    }
                                }
                            >
                                <For
                                    each=move || materias.get()
                                    key=|m| m.id
                                    children=move |m| view! {
                                        <option value=m.id.to_string()>{format!("{} - {}", m.clave, m.nombre)}</option>
                                    }
                                />
                            </select>
                        </div>

                        <div class="form-group">
                            <label>"Grupo *"</label>
                            <select
                                on:change=move |ev| {
                                    if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                        sel_grupo_id.set(id);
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
                    </div>
                    <div class="form-actions">
                        <button type="submit">"Crear asignación"</button>
                    </div>
                </form>

                <div class="table-wrapper" style="margin-top: 1rem;">
                    <table>
                        <thead>
                            <tr>
                                <th>"Periodo"</th>
                                <th>"Docente"</th>
                                <th>"Materia"</th>
                                <th>"Grupo"</th>
                                <th>"Carrera"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || asignaciones.get()
                                key=|a| a.id
                                children=move |a| view! {
                                    <tr>
                                        <td><strong>{a.periodo_texto}</strong></td>
                                        <td>{a.docente_nombre}</td>
                                        <td>{format!("{} - {}", a.materia_clave, a.materia_nombre)}</td>
                                        <td><strong>{a.grupo_nombre}</strong></td>
                                        <td>{a.carrera_clave}</td>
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