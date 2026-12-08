pub mod academico;
pub mod app;
pub mod catalogos;
pub mod sesiones;
pub mod vista_catalogos;
pub mod vista_docentes;
pub mod vista_sesion;
pub mod vista_historial;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
