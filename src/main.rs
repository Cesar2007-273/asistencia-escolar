#[cfg(feature = "ssr")]
mod database;

#[cfg(feature = "ssr")]
mod alumnos;

#[cfg(feature = "ssr")]
use axum::{
    extract::Extension,
    http::StatusCode,
    routing::{get, patch, put},
    Json,
};

#[cfg(feature = "ssr")]
use serde::Serialize;

#[cfg(feature = "ssr")]
use sqlx::PgPool;

#[cfg(feature = "ssr")]
#[derive(Serialize)]
struct HealthResponse {
    status: String,
    database: String,
}

#[cfg(feature = "ssr")]
async fn health(
    Extension(pool): Extension<PgPool>,
) -> Result<Json<HealthResponse>, StatusCode> {
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        database: "connected".to_string(),
    }))
}

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use std::env;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    use asistencia_escolar::app::*;

    dotenvy::dotenv().ok();

    // Configuración de Leptos
    let conf = get_configuration(None).unwrap();
    let mut addr: SocketAddr = conf.leptos_options.site_addr;

    if let Ok(site_addr) = env::var("LEPTOS_SITE_ADDR") {
        if let Ok(parsed) = site_addr.parse::<SocketAddr>() {
            addr = parsed;
        }
    } else {
        addr.set_ip(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    }

    let leptos_options = conf.leptos_options;

    // Conexión con PostgreSQL
    let database_url = env::var("DATABASE_URL")
        .expect("La variable DATABASE_URL no está configurada");

    let pool = database::connect(&database_url)
        .await
        .expect("No se pudo conectar con PostgreSQL");

    println!("Conexión con PostgreSQL establecida correctamente");

    // Ejecutar migraciones
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Error al ejecutar las migraciones");

    println!("Migraciones ejecutadas correctamente");

    // Generar rutas de Leptos
    let routes = generate_route_list(App);

    // Configurar rutas de Axum
    let app = Router::new()
        // Verificar conexión con PostgreSQL
        .route("/api/health", get(health))

        // Consultar y registrar alumnos
        .route(
            "/api/alumnos",
            get(alumnos::listar).post(alumnos::crear),
        )

        // Actualizar alumno
        .route(
            "/api/alumnos/{id}",
            put(alumnos::actualizar),
        )

        // Dar de baja alumno
        .route(
            "/api/alumnos/{id}/baja",
            patch(alumnos::dar_de_baja),
        )

        // Rutas de Leptos
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            {
                let pool = pool.clone();

                move || {
                    provide_context(pool.clone());
                }
            },
            {
                let leptos_options = leptos_options.clone();

                move || shell(leptos_options.clone())
            },
        )

        // Archivos estáticos y errores
        .fallback(leptos_axum::file_and_error_handler(shell))

        // Compartir conexión PostgreSQL con Axum
        .layer(Extension(pool))

        // Estado de Leptos
        .with_state(leptos_options);

    // Iniciar servidor
    log!("Iniciando servidor en http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap();

    axum::serve(
        listener,
        app.into_make_service(),
    )
    .with_graceful_shutdown(async {
        tokio::signal::ctrl_c()
            .await
            .expect("Error al escuchar Ctrl+C");
    })
    .await
    .unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    leptos::mount::mount_to_body(asistencia_escolar::app::App);
}