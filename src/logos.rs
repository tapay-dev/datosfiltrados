//! Logos de organizaciones y organismos.
//!
//! Los archivos viven en `static/logos/` y el manifiesto `static/logos/logos.tsv`
//! dice de dónde salió cada uno, su licencia y con qué nombres se usa. Los logos
//! pertenecen a sus dueños y solo identifican a cada organización: no implican
//! relación ni respaldo. Si un nombre no tiene logo, se usa el sello de iniciales.

use std::sync::OnceLock;

use crate::formato::plegar;

const MANIFIESTO: &str = "static/logos/logos.tsv";

#[derive(Debug)]
struct Logo {
    clave: String,
    archivo: String,
    /// Nombres plegados (minúsculas, sin tildes). Uno que empieza con `~` se
    /// busca dentro del nombre en vez de compararse entero.
    nombres: Vec<String>,
}

static LOGOS: OnceLock<Vec<Logo>> = OnceLock::new();

/// Lee el manifiesto. Sin manifiesto el sitio funciona igual, solo con sellos.
pub fn cargar() {
    let texto = std::fs::read_to_string(MANIFIESTO).unwrap_or_default();
    let logos: Vec<Logo> = texto
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut campos = l.split('\t');
            let clave = campos.next()?.trim().to_string();
            let archivo = campos.next()?.trim().to_string();
            let nombres = campos
                .next()?
                .split('|')
                .map(|n| plegar(n.trim()))
                .filter(|n| !n.is_empty())
                .collect();
            let existe = std::path::Path::new("static/logos").join(&archivo).is_file();
            if !existe {
                tracing::warn!("logo sin archivo: {archivo}");
            }
            existe.then_some(Logo {
                clave,
                archivo,
                nombres,
            })
        })
        .collect();
    tracing::info!("{} logos cargados", logos.len());
    let _ = LOGOS.set(logos);
}

fn logos() -> &'static [Logo] {
    LOGOS.get().map(Vec::as_slice).unwrap_or_default()
}

/// URL del logo que corresponde a un nombre, si lo hay.
pub fn de(nombre: &str) -> Option<String> {
    let nombre = plegar(nombre.trim());
    let coincide = |n: &String| match n.strip_prefix('~') {
        Some(parte) => nombre.contains(parte),
        None => *n == nombre,
    };
    // Primero los nombres exactos, después los parciales.
    logos()
        .iter()
        .find(|l| l.nombres.iter().filter(|n| !n.starts_with('~')).any(coincide))
        .or_else(|| {
            logos()
                .iter()
                .find(|l| l.nombres.iter().filter(|n| n.starts_with('~')).any(coincide))
        })
        .map(|l| format!("/static/logos/{}", l.archivo))
}

/// URL del logo por su clave en el manifiesto (para páginas fijas, como leyes).
pub fn por_clave(clave: &str) -> Option<String> {
    logos()
        .iter()
        .find(|l| l.clave == clave)
        .map(|l| format!("/static/logos/{}", l.archivo))
}
