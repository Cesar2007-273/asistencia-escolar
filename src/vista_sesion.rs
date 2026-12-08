use crate::academico::{obtener_asignaciones, AsignacionVista};
use crate::sesiones::{
    abrir_sesion_clase, cerrar_sesion_clase, obtener_alumnos_sesion, obtener_asistencias_sesion,
    obtener_qr_dinamico, registrar_asistencia_manual, registrar_asistencia_qr,
    AlumnoSesionEstado, AsistenciaSesionVista, QrDinamicoPayload, SesionActivaInfo,
};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use std::time::Duration;

fn obtener_host_actual() -> String {
    #[cfg(feature = "hydrate")]
    {
        if let Some(origin) = web_sys::window().and_then(|w| w.location().origin().ok()) {
            return origin;
        }
    }
    "http://127.0.0.1:3000".to_string()
}

// ==========================================
// VISTA DEL DOCENTE: SESIÓN EN VIVO Y QR DINÁMICO
// ==========================================

#[component]
pub fn SesionEnVivoPage() -> impl IntoView {
    let asignaciones = RwSignal::<Vec<AsignacionVista>>::new(Vec::new());
    let sel_asignacion_id = RwSignal::new(0_i64);

    let sesion_activa = RwSignal::<Option<SesionActivaInfo>>::new(None);
    let qr_payload = RwSignal::<Option<QrDinamicoPayload>>::new(None);
    let asistencias = RwSignal::<Vec<AsistenciaSesionVista>>::new(Vec::new());
    let alumnos_grupo = RwSignal::<Vec<AlumnoSesionEstado>>::new(Vec::new());
    let filtro_alumno_manual = RwSignal::new(String::new());
    let guardando_manual = RwSignal::new(false);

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

    let refrescar_datos_sesion = move |sid: i64, incluir_qr: bool| {
        let host = obtener_host_actual();
        leptos::task::spawn_local(async move {
            if incluir_qr {
                if let Ok(qr) = obtener_qr_dinamico(sid, host).await {
                    qr_payload.set(Some(qr));
                }
            }
            if let Ok(lista) = obtener_asistencias_sesion(sid).await {
                asistencias.set(lista);
            }
            if let Ok(alumnos) = obtener_alumnos_sesion(sid).await {
                alumnos_grupo.set(alumnos);
            }
        });
    };

    // Cargar asignaciones disponibles
    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(lista) = obtener_asignaciones().await {
                if let Some(primera) = lista.first() {
                    if sel_asignacion_id.get_untracked() == 0 {
                        sel_asignacion_id.set(primera.id);
                    }
                }
                asignaciones.set(lista);
            }
        });
    });

    // Polling automático cada 1 segundo mientras haya una sesión abierta
    Effect::new(move |_| {
        let handle = set_interval_with_handle(
            move || {
                if let Some(sesion) = sesion_activa.get_untracked() {
                    refrescar_datos_sesion(sesion.id, true);
                }
            },
            Duration::from_secs(1),
        );

        on_cleanup(move || {
            if let Ok(h) = handle {
                h.clear();
            }
        });
    });

    let iniciar_clase = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let aid = sel_asignacion_id.get();

        leptos::task::spawn_local(async move {
            match abrir_sesion_clase(aid).await {
                Ok(info) => {
                    let sid = info.id;
                    sesion_activa.set(Some(info));
                    filtro_alumno_manual.set(String::new());
                    mensaje.set("Sesión abierta. Proyecta el código QR en el aula.".to_string());
                    es_error.set(false);
                    refrescar_datos_sesion(sid, true);
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
        });
    };

    let finalizar_clase = move |_| {
        if let Some(sesion) = sesion_activa.get() {
            let sid = sesion.id;
            leptos::task::spawn_local(async move {
                match cerrar_sesion_clase(sid).await {
                    Ok(_) => {
                        sesion_activa.set(None);
                        qr_payload.set(None);
                        alumnos_grupo.set(Vec::new());
                        mensaje.set(
                            "Sesión cerrada correctamente. El código QR quedó invalidado."
                                .to_string(),
                        );
                        es_error.set(false);
                    }
                    Err(e) => {
                        mensaje.set(e.to_string());
                        es_error.set(true);
                    }
                }
            });
        }
    };

    let marcar_manual = move |alumno_id: i64, tipo: &'static str| {
        if let Some(sesion) = sesion_activa.get_untracked() {
            let sid = sesion.id;
            guardando_manual.set(true);
            leptos::task::spawn_local(async move {
                match registrar_asistencia_manual(sid, alumno_id, tipo.to_string()).await {
                    Ok(ok_msg) => {
                        mensaje.set(ok_msg);
                        es_error.set(false);
                        refrescar_datos_sesion(sid, false);
                    }
                    Err(e) => {
                        mensaje.set(e.to_string());
                        es_error.set(true);
                    }
                }
                guardando_manual.set(false);
            });
        }
    };

    view! {
        <div class="app-container">
            <section class="page-heading">
                <div>
                    <h2>"Pase de Lista con QR Dinámico"</h2>
                    <p>"Abre tu sesión de clase para proyectar un código QR dinámico o registrar asistencias manuales y retardos."</p>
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

            {move || match sesion_activa.get() {
                None => view! {
                    <section class="form-card">
                        <h3>"1. Selecciona la Clase a Impartir"</h3>
                        <form on:submit=iniciar_clase>
                            <div class="form-grid">
                                <div class="form-group">
                                    <label>"Asignación (Docente / Materia / Grupo) *"</label>
                                    <select
                                        on:change=move |ev| {
                                            if let Ok(id) = event_target_value(&ev).parse::<i64>() {
                                                sel_asignacion_id.set(id);
                                            }
                                        }
                                    >
                                        <For
                                            each=move || asignaciones.get()
                                            key=|a| a.id
                                            children=move |a| view! {
                                                <option value=a.id.to_string()>
                                                    {format!("{} — {} ({} - Grupo {})", a.docente_nombre, a.materia_nombre, a.carrera_clave, a.grupo_nombre)}
                                                </option>
                                            }
                                        />
                                    </select>
                                </div>
                            </div>
                            <div class="form-actions">
                                <button type="submit">"🚀 Abrir sesión y proyectar QR"</button>
                            </div>
                        </form>
                    </section>
                }.into_any(),

                Some(sesion) => view! {
                    <section class="form-card" style="border-left: 5px solid #16a34a;">
                        <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem;">
                            <div>
                                <span class="status-active">"● SESIÓN EN VIVO"</span>
                                <h3 style="margin-top: 0.5rem;">{format!("{} — Grupo {} ({})", sesion.materia_nombre, sesion.grupo_nombre, sesion.carrera_clave)}</h3>
                                <p class="section-description">{format!("Docente: {} | Sesión #{}", sesion.docente_nombre, sesion.id)}</p>
                            </div>
                            <button
                                type="button"
                                class="delete-button"
                                on:click=finalizar_clase
                            >
                                "⏹ Cerrar sesión"
                            </button>
                        </div>

                        <hr style="margin: 1.5rem 0; border: none; border-top: 1px solid #e2e8f0;" />

                        {move || match qr_payload.get() {
                            None => view! { <p>"Generando código QR dinámico..."</p> }.into_any(),
                            Some(qr) => {
                                let url_href = qr.url_escaneo.clone();
                                let url_texto = qr.url_escaneo.clone();
                                view! {
                                    <div style="display: flex; flex-direction: column; align-items: center; text-align: center; gap: 1rem; padding: 1rem; background: #f8fafc; border-radius: 12px;">
                                        <div style="font-size: 1.1rem; font-weight: 700; color: #0f172a;">
                                            {format!("Nuevo código en: {} segundos", qr.segundos_restantes)}
                                        </div>

                                        <div
                                            style="background: white; padding: 1rem; border-radius: 12px; box-shadow: 0 4px 12px rgba(0,0,0,0.08);"
                                            inner_html=qr.svg_qr
                                        />

                                        <div style="font-size: 0.85rem; color: #475569; max-width: 520px; word-break: break-all;">
                                            <strong>"Enlace directo para prueba en navegador: "</strong>
                                            <a href=url_href target="_blank" style="color: #2563eb;">
                                                {url_texto}
                                            </a>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                        }}
                    </section>

                    // ==========================================
                    // PASE DE LISTA MANUAL Y RETARDOS DEL GRUPO
                    // ==========================================
                    <section class="form-card">
                        <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 1rem; margin-bottom: 1rem;">
                            <div>
                                <h3>"Pase de Lista Manual / Retardos"</h3>
                                <p class="section-description">"Usa estos botones si un alumno no tiene celular, presenta falla de red o llega con retardo."</p>
                            </div>
                            <div class="form-group" style="min-width: 260px; margin-bottom: 0;">
                                <input
                                    type="text"
                                    placeholder="Buscar alumno por matrícula o nombre..."
                                    prop:value=filtro_alumno_manual
                                    on:input=move |ev| filtro_alumno_manual.set(event_target_value(&ev))
                                />
                            </div>
                        </div>

                        <div class="table-wrapper">
                            <table>
                                <thead>
                                    <tr>
                                        <th>"Matrícula"</th>
                                        <th>"Alumno"</th>
                                        <th>"Estado actual"</th>
                                        <th>"Registrar / Actualizar"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || {
                                            let q = filtro_alumno_manual.get().trim().to_uppercase();
                                            alumnos_grupo
                                                .get()
                                                .into_iter()
                                                .filter(|al| {
                                                    q.is_empty()
                                                        || al.matricula.to_uppercase().contains(&q)
                                                        || al.nombre_completo.to_uppercase().contains(&q)
                                                })
                                                .collect::<Vec<_>>()
                                        }
                                        key=|al| (al.alumno_id, al.estatus_actual.clone(), al.hora_registro.clone())
                                        children=move |al| {
                                            let aid = al.alumno_id;
                                            let estado_txt = if al.estatus_actual.is_empty() {
                                                "Sin registro".to_string()
                                            } else if al.hora_registro.is_empty() {
                                                al.estatus_actual.clone()
                                            } else {
                                                format!("{} ({})", al.estatus_actual, al.hora_registro)
                                            };

                                            view! {
                                                <tr>
                                                    <td><strong>{al.matricula}</strong></td>
                                                    <td>{al.nombre_completo}</td>
                                                    <td>
                                                        {if al.estatus_actual.is_empty() {
                                                            view! {
                                                                <span style="color: #64748b; font-size: 0.85rem;">{estado_txt}</span>
                                                            }.into_any()
                                                        } else {
                                                            view! {
                                                                <span class="status-active">{estado_txt}</span>
                                                            }.into_any()
                                                        }}
                                                    </td>
                                                    <td>
                                                        <div style="display: flex; gap: 0.5rem; flex-wrap: wrap;">
                                                            <button
                                                                type="button"
                                                                disabled=move || guardando_manual.get()
                                                                on:click=move |_| marcar_manual(aid, "MANUAL")
                                                            >
                                                                "Manual"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="secondary-button"
                                                                disabled=move || guardando_manual.get()
                                                                on:click=move |_| marcar_manual(aid, "RETARDO")
                                                            >
                                                                "Retardo"
                                                            </button>
                                                        </div>
                                                    </td>
                                                </tr>
                                            }
                                        }
                                    />
                                </tbody>
                            </table>
                        </div>
                    </section>

                    <section class="table-card">
                        <div class="table-heading">
                            <div>
                                <h3>{move || format!("Asistencias registradas en esta sesión ({})", asistencias.get().len())}</h3>
                                <p class="section-description">"Se actualiza automáticamente en tiempo real conforme los alumnos escanean o se registran manualmente."</p>
                            </div>
                        </div>
                        <div class="table-wrapper">
                            <table>
                                <thead>
                                    <tr>
                                        <th>"Matrícula"</th>
                                        <th>"Alumno"</th>
                                        <th>"Hora"</th>
                                        <th>"Estatus"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || asistencias.get()
                                        key=|a| (a.id, a.estatus.clone(), a.hora_registro.clone())
                                        children=move |a| view! {
                                            <tr>
                                                <td><strong>{a.matricula}</strong></td>
                                                <td>{a.nombre_completo}</td>
                                                <td>{a.hora_registro}</td>
                                                <td><span class="status-active">{a.estatus}</span></td>
                                            </tr>
                                        }
                                    />
                                </tbody>
                            </table>
                        </div>
                    </section>
                }.into_any()
            }}
        </div>
    }
}

// ==========================================
// VISTA DEL ALUMNO: ESCANEO / REGISTRO RÁPIDO
// ==========================================

#[component]
pub fn AsistenciaAlumnoPage() -> impl IntoView {
    let query = use_query_map();

    let sesion_id_input = RwSignal::new(String::new());
    let token_input = RwSignal::new(String::new());
    let matricula_input = RwSignal::new(String::new());

    let mensaje = RwSignal::new(String::new());
    let es_error = RwSignal::new(false);
    let enviando = RwSignal::new(false);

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

    Effect::new(move |_| {
        let q = query.get();
        if let Some(s) = q.get("sesion") {
            sesion_id_input.set(s);
        }
        if let Some(t) = q.get("token") {
            token_input.set(t);
        }
    });

    let enviar_asistencia = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let sid = sesion_id_input.get().trim().parse::<i64>().unwrap_or(0);
        let tok = token_input.get();
        let mat = matricula_input.get();

        enviando.set(true);
        leptos::task::spawn_local(async move {
            match registrar_asistencia_qr(sid, tok, mat).await {
                Ok(ok_msg) => {
                    mensaje.set(ok_msg);
                    es_error.set(false);
                    matricula_input.set(String::new());
                }
                Err(e) => {
                    mensaje.set(e.to_string());
                    es_error.set(true);
                }
            }
            enviando.set(false);
        });
    };

    view! {
        <div class="app-container" style="max-width: 520px; margin: 0 auto;">
            <section class="page-heading">
                <div>
                    <h2>"Registro de Asistencia"</h2>
                    <p>"Ingresa tu matrícula para confirmar tu asistencia en el aula."</p>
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
                            title="Toca para cerrar"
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
                <form on:submit=enviar_asistencia>
                    <div class="form-grid" style="grid-template-columns: 1fr;">
                        <div class="form-group">
                            <label>"Tu Matrícula *"</label>
                            <input
                                type="text"
                                placeholder="Ej. 221T0123"
                                style="font-size: 1.2rem; padding: 0.75rem; text-transform: uppercase;"
                                prop:value=matricula_input
                                on:input=move |ev| matricula_input.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="form-group">
                            <label>"ID de Sesión (automático al escanear QR)"</label>
                            <input
                                type="text"
                                prop:value=sesion_id_input
                                on:input=move |ev| sesion_id_input.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="form-group">
                            <label>"Token Dinámico QR (válido por 30 segundos)"</label>
                            <input
                                type="text"
                                prop:value=token_input
                                on:input=move |ev| token_input.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <div class="form-actions">
                        <button type="submit" disabled=move || enviando.get() style="width: 100%; padding: 0.9rem; font-size: 1.05rem;">
                            {move || if enviando.get() { "Validando QR..." } else { "✅ Confirmar mi asistencia" }}
                        </button>
                    </div>
                </form>
            </section>
        </div>
    }
}