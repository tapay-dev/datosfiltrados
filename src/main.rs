//! datosfiltrados.cl: noticias de brechas de datos en Chile, cada una con su detalle y sus fuentes.

mod datos;
mod estadisticas;
mod formato;
mod logos;
mod riesgo;
mod sellos;
mod seo;
mod web;

use std::str::FromStr;

use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "datosfiltrados=info,tower_http=info".into()),
        )
        .init();

    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://datos/datosfiltrados.db".into());
    let opciones = SqliteConnectOptions::from_str(&url)
        .with_context(|| format!("DATABASE_URL no válida: {url}"))?
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(opciones)
        .await
        .context("no se pudo abrir la base de datos")?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .context("no se pudieron aplicar las migraciones")?;

    logos::cargar();

    let direccion = std::env::var("DIRECCION").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let escucha = tokio::net::TcpListener::bind(&direccion)
        .await
        .with_context(|| format!("no se pudo escuchar en {direccion}"))?;
    tracing::info!("datosfiltrados.cl en http://{direccion}");
    axum::serve(escucha, web::rutas(pool))
        .with_graceful_shutdown(apagado())
        .await?;
    Ok(())
}

/// Espera Ctrl-C o SIGTERM, la señal con que `docker stop` y systemd piden
/// terminar: así las respuestas en curso alcanzan a salir.
async fn apagado() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminar = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut senal) => {
                senal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminar = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminar => {}
    }
    tracing::info!("apagando");
}
