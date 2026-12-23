//! Rutas: la tabla de casos con sus filtros, el detalle de cada uno, estadísticas,
//! leyes y normas, y los criterios del registro.

use askama::Template;
use axum::{
    Router,
    extract::{Form, Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use sqlx::SqlitePool;
use tower_http::{services::ServeDir, trace::TraceLayer};

use std::collections::HashMap;

use crate::datos::{self, DatoExpuesto, Fuente, Noticia, Organismo};
use crate::riesgo::{self, Nivel, Riesgo};
use crate::seo::{self, Seo};

pub fn rutas(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(portada))
        .route("/noticia/{slug}", get(detalle))
        .route("/leyes-y-normas", get(leyes_y_normas))
        .route("/estadisticas", get(estadisticas))
        .route("/criterios", get(criterios))
        .route("/que-hacer", get(que_hacer))
        .route("/reportar", get(reportar).post(recibir_reporte))
        .route("/robots.txt", get(robots))
        .route("/sitemap.xml", get(sitemap))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(no_encontrada)
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}

#[derive(Template)]
#[template(path = "portada.html")]
struct Portada {
    filas: Vec<Fila>,
    /// Coincidencias antes de recortar la lista a los primeros casos.
    coincidencias: usize,
    coincidencias_orgs: usize,
    orgs: Vec<FilaOrg>,
    /// Casos y organizaciones en todo el registro, sin filtros.
    total: usize,
    organizaciones: usize,
    actualizado: String,
    f: Filtros,
    anios: Vec<String>,
    sectores: Vec<String>,
}

/// Una fila de la tabla de la portada.
struct Fila {
    n: Noticia,
    riesgo: Riesgo,
    /// Los primeros datos expuestos y cuántos quedan fuera.
    datos: Vec<String>,
    mas: usize,
}

/// Casos que muestra la portada antes de «ver todos».
const CASOS_EN_PORTADA: usize = 10;

/// Codifica un valor para una URL (application/x-www-form-urlencoded).
fn codificar(valor: &str) -> String {
    let mut salida = String::new();
    for b in valor.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => salida.push(b as char),
            b' ' => salida.push('+'),
            _ => salida.push_str(&format!("%{b:02X}")),
        }
    }
    salida
}

/// Una fila de la pestaña de organizaciones.
struct FilaOrg {
    nombre: String,
    /// Caso más reciente: de él salen el logo o el sello, la fecha y el enlace.
    ultimo: Noticia,
    casos: usize,
    riesgo: Riesgo,
}

impl FilaOrg {
    /// El listado de casos de la organización, aunque tenga uno solo.
    fn enlace(&self) -> String {
        format!("/?org={}", codificar(&self.nombre))
    }
}

/// Datos que muestra cada fila antes de resumir el resto en «y N más».
const DATOS_POR_FILA: usize = 3;

#[derive(Deserialize)]
struct Busqueda {
    q: Option<String>,
    org: Option<String>,
    anio: Option<String>,
    riesgo: Option<String>,
    sector: Option<String>,
    estado: Option<String>,
    orden: Option<String>,
    repetidas: Option<String>,
    vista: Option<String>,
    todos: Option<String>,
}

/// Los filtros de la portada, ya limpios: un texto vacío es «todos».
#[derive(Clone)]
struct Filtros {
    q: String,
    /// Nombre exacto de una organización: el listado de sus casos.
    org: String,
    anio: String,
    riesgo: String,
    sector: String,
    estado: String,
    orden: String,
    repetidas: bool,
    /// «casos» u «organizaciones»: la pestaña abierta.
    vista: String,
    /// Mostrar la lista completa en vez de los primeros casos.
    todos: bool,
}

impl Filtros {
    fn desde(b: Busqueda) -> Filtros {
        let limpio = |v: Option<String>| v.map(|v| v.trim().to_string()).unwrap_or_default();
        let orden = limpio(b.orden);
        Filtros {
            q: limpio(b.q),
            org: limpio(b.org),
            anio: limpio(b.anio),
            riesgo: limpio(b.riesgo),
            sector: limpio(b.sector),
            estado: limpio(b.estado),
            orden: if matches!(orden.as_str(), "antiguas" | "mayor-riesgo") { orden } else { "recientes".into() },
            repetidas: b.repetidas.is_some_and(|v| !v.is_empty()),
            vista: if b.vista.as_deref() == Some("organizaciones") { "organizaciones".into() } else { "casos".into() },
            todos: b.todos.is_some_and(|v| !v.is_empty()),
        }
    }

    /// La misma búsqueda como enlace, cambiando solo lo indicado. Así las
    /// pestañas, el orden de las columnas y «ver todos» conservan los filtros.
    fn enlace(&self, vista: Option<&str>, orden: Option<&str>, todos: Option<bool>) -> String {
        let vista = vista.unwrap_or(&self.vista);
        let orden = orden.unwrap_or(&self.orden);
        let todos = todos.unwrap_or(self.todos);
        let mut partes: Vec<String> = Vec::new();
        for (clave, valor) in [
            ("q", self.q.as_str()),
            ("org", self.org.as_str()),
            ("anio", self.anio.as_str()),
            ("riesgo", self.riesgo.as_str()),
            ("sector", self.sector.as_str()),
            ("estado", self.estado.as_str()),
        ] {
            if !valor.is_empty() {
                partes.push(format!("{clave}={}", codificar(valor)));
            }
        }
        if self.repetidas {
            partes.push("repetidas=1".into());
        }
        if orden != "recientes" {
            partes.push(format!("orden={orden}"));
        }
        if vista != "casos" {
            partes.push(format!("vista={vista}"));
        }
        if todos {
            partes.push("todos=1".into());
        }
        if partes.is_empty() { "/".into() } else { format!("/?{}", partes.join("&")) }
    }

    fn a_vista(&self, vista: &str) -> String {
        self.enlace(Some(vista), None, Some(false))
    }

    fn a_orden(&self, orden: &str) -> String {
        self.enlace(None, Some(orden), None)
    }

    fn ver_todos(&self) -> String {
        self.enlace(None, None, Some(true))
    }

    fn activos(&self) -> bool {
        !(self.q.is_empty()
            && self.org.is_empty()
            && self.anio.is_empty()
            && self.riesgo.is_empty()
            && self.sector.is_empty()
            && self.estado.is_empty()
            && !self.repetidas)
    }

    /// Filtros del panel en uso (sin contar la búsqueda), para abrirlo y mostrarlo.
    fn cuantos(&self) -> usize {
        [
            !self.anio.is_empty(),
            !self.riesgo.is_empty(),
            !self.sector.is_empty(),
            !self.estado.is_empty(),
            self.repetidas,
            self.orden != "recientes",
        ]
        .iter()
        .filter(|activo| **activo)
        .count()
    }

    /// Niveles de riesgo para el selector: (clave, etiqueta).
    fn niveles(&self) -> Vec<(&'static str, &'static str)> {
        Nivel::FILTRABLES.iter().map(|n| (n.clave(), n.etiqueta())).collect()
    }
}

#[derive(Template)]
#[template(path = "detalle.html")]
struct Detalle {
    n: Noticia,
    fuentes: Vec<Fuente>,
    organismos: Vec<Organismo>,
    datos: Vec<DatoExpuesto>,
    riesgo: Riesgo,
}

#[derive(Template)]
#[template(path = "no_encontrada.html")]
struct NoEncontrada;

#[derive(Template)]
#[template(path = "estadisticas.html")]
struct PaginaEstadisticas {
    e: crate::estadisticas::Estadisticas,
}

#[derive(Template)]
#[template(path = "leyes_y_normas.html")]
struct LeyesYNormas;

impl LeyesYNormas {
    fn logo(&self, clave: &str) -> Option<String> {
        crate::logos::por_clave(clave)
    }
}

#[derive(Template)]
#[template(path = "criterios.html")]
struct Criterios;

async fn portada(
    State(pool): State<SqlitePool>,
    Query(busqueda): Query<Busqueda>,
) -> Result<Response, Fallo> {
    let f = Filtros::desde(busqueda);
    let noticias = datos::noticias(&pool).await?;
    let mut datos = datos::todos_los_datos(&pool).await?;

    let mut casos_por_org: HashMap<&str, usize> = HashMap::new();
    for n in &noticias {
        *casos_por_org.entry(n.organizacion.as_str()).or_default() += 1;
    }
    let total = noticias.len();
    let organizaciones = casos_por_org.len();
    let repetidas: Vec<String> = casos_por_org
        .iter()
        .filter(|(_, c)| **c > 1)
        .map(|(o, _)| o.to_string())
        .collect();
    let actualizado = noticias
        .iter()
        .map(|n| n.revisado.as_str())
        .max()
        .map(crate::formato::fecha_larga)
        .unwrap_or_default();
    let mut anios: Vec<String> = noticias.iter().map(|n| n.anio().to_string()).collect();
    anios.dedup();
    let mut sectores: Vec<String> = noticias.iter().map(|n| n.sector.clone()).collect();
    sectores.sort();
    sectores.dedup();

    let palabras: Vec<String> = crate::formato::plegar(&f.q).split_whitespace().map(String::from).collect();
    let mut filas: Vec<Fila> = Vec::new();
    for n in noticias {
        let mut expuestos = datos.remove(&n.id).unwrap_or_default();
        if !palabras.is_empty() {
            let texto = crate::formato::plegar(&format!(
                "{} {} {} {} {} {} {}",
                n.organizacion,
                n.sello(),
                n.sector,
                n.titulo,
                n.resumen,
                n.datos_expuestos,
                expuestos.iter().map(|d| d.dato.as_str()).collect::<Vec<_>>().join(" ")
            ));
            if !palabras.iter().all(|p| texto.contains(p.as_str())) {
                continue;
            }
        }
        let riesgo = riesgo::estimar(&n, &expuestos);
        if (!f.org.is_empty() && n.organizacion != f.org)
            || (!f.anio.is_empty() && n.anio() != f.anio)
            || (!f.sector.is_empty() && n.sector != f.sector)
            || (!f.estado.is_empty() && n.estado != f.estado)
            || (!f.riesgo.is_empty() && riesgo.clave() != f.riesgo)
            || (f.repetidas && !repetidas.contains(&n.organizacion))
        {
            continue;
        }
        // La fila muestra primero los datos más sensibles; el orden es estable.
        expuestos.sort_by_key(|d| std::cmp::Reverse(riesgo::nivel_dato(&d.dato)));
        let mas = expuestos.len().saturating_sub(DATOS_POR_FILA);
        filas.push(Fila {
            datos: expuestos.into_iter().take(DATOS_POR_FILA).map(|d| d.dato).collect(),
            mas,
            riesgo,
            n,
        });
    }
    match f.orden.as_str() {
        "antiguas" => filas.reverse(),
        // El orden es estable: a igual riesgo, siguen de la más reciente a la más antigua.
        "mayor-riesgo" => filas.sort_by_key(|fila| std::cmp::Reverse(fila.riesgo.nivel)),
        _ => {}
    }

    // Organizaciones de los casos que pasaron los filtros, en el orden de la lista:
    // cada una con su caso más reciente y el mayor riesgo de sus casos.
    let mut orgs: Vec<FilaOrg> = Vec::new();
    for fila in &filas {
        match orgs.iter_mut().find(|o| o.nombre == fila.n.organizacion) {
            Some(o) => {
                o.casos += 1;
                if fila.n.fecha > o.ultimo.fecha {
                    o.ultimo = fila.n.clone();
                }
                if fila.riesgo.nivel > o.riesgo.nivel {
                    o.riesgo = fila.riesgo.clone();
                }
            }
            None => orgs.push(FilaOrg {
                nombre: fila.n.organizacion.clone(),
                ultimo: fila.n.clone(),
                casos: 1,
                riesgo: fila.riesgo.clone(),
            }),
        }
    }
    if f.orden == "mayor-riesgo" {
        orgs.sort_by_key(|o| std::cmp::Reverse(o.riesgo.nivel));
    }

    // Sin búsqueda ni filtros, la portada muestra los primeros casos y un enlace a todos.
    let coincidencias = filas.len();
    let coincidencias_orgs = orgs.len();
    if !f.todos && !f.activos() {
        filas.truncate(CASOS_EN_PORTADA);
        orgs.truncate(CASOS_EN_PORTADA);
    }

    pagina(Portada {
        filas,
        coincidencias,
        coincidencias_orgs,
        orgs,
        total,
        organizaciones,
        actualizado,
        f,
        anios,
        sectores,
    })
}

async fn detalle(
    State(pool): State<SqlitePool>,
    Path(slug): Path<String>,
) -> Result<Response, Fallo> {
    let Some(n) = datos::noticia(&pool, &slug).await? else {
        return Ok(no_encontrada().await);
    };
    let fuentes = datos::fuentes(&pool, n.id).await?;
    let organismos = datos::organismos(&pool, n.id).await?;
    let datos = datos::datos_expuestos(&pool, n.id).await?;
    let riesgo = riesgo::estimar(&n, &datos);
    pagina(Detalle {
        n,
        fuentes,
        organismos,
        datos,
        riesgo,
    })
}

async fn estadisticas(State(pool): State<SqlitePool>) -> Result<Response, Fallo> {
    let noticias = datos::noticias(&pool).await?;
    let datos = datos::todos_los_datos(&pool).await?;
    let riesgos: HashMap<i64, Nivel> = noticias
        .iter()
        .map(|n| {
            let expuestos = datos.get(&n.id).map(Vec::as_slice).unwrap_or_default();
            (n.id, riesgo::estimar(n, expuestos).nivel)
        })
        .collect();
    let hoy: (String,) = sqlx::query_as("SELECT date('now', 'localtime')")
        .fetch_one(&pool)
        .await?;
    pagina(PaginaEstadisticas {
        e: crate::estadisticas::calcular(&noticias, &riesgos, &hoy.0),
    })
}

async fn leyes_y_normas() -> Result<Response, Fallo> {
    pagina(LeyesYNormas)
}

async fn criterios() -> Result<Response, Fallo> {
    pagina(Criterios)
}

#[derive(Template)]
#[template(path = "que_hacer.html")]
struct QueHacer;

async fn que_hacer() -> Result<Response, Fallo> {
    pagina(QueHacer)
}

#[derive(Template)]
#[template(path = "reportar.html")]
struct Reportar {
    /// Lo que escribió la persona, para no perderlo si hay que corregir algo.
    r: Reporte,
    error: Option<&'static str>,
    enviado: bool,
}

#[derive(Deserialize, Default)]
struct Reporte {
    #[serde(default)]
    que_paso: String,
    #[serde(default)]
    contacto: String,
    /// Campo trampa: invisible para personas; si viene lleno, es un robot.
    #[serde(default)]
    sitio: String,
}

/// Reportes aceptados por hora en todo el sitio. Sin IP no hay límite por
/// persona: este tope global frena una avalancha de spam.
const REPORTES_POR_HORA: u32 = 30;
static VENTANA: std::sync::Mutex<Option<(std::time::Instant, u32)>> = std::sync::Mutex::new(None);

fn hay_cupo() -> bool {
    let mut ventana = VENTANA.lock().unwrap_or_else(|e| e.into_inner());
    let ahora = std::time::Instant::now();
    match ventana.as_mut() {
        Some((inicio, cuenta)) if ahora.duration_since(*inicio).as_secs() < 3600 => {
            *cuenta += 1;
            *cuenta <= REPORTES_POR_HORA
        }
        _ => {
            *ventana = Some((ahora, 1));
            true
        }
    }
}

async fn reportar() -> Result<Response, Fallo> {
    pagina(Reportar {
        r: Reporte::default(),
        error: None,
        enviado: false,
    })
}

async fn recibir_reporte(
    State(pool): State<SqlitePool>,
    Form(r): Form<Reporte>,
) -> Result<Response, Fallo> {
    let opcional = |v: &str| Some(v.trim()).filter(|v| !v.is_empty()).map(str::to_string);
    let largo = |v: &str| v.trim().chars().count();
    let error = if r.que_paso.trim().is_empty() {
        Some("Cuéntanos qué pasó.")
    } else if largo(&r.que_paso) > 4000 || largo(&r.contacto) > 200 {
        Some("Algún campo es demasiado largo. Resume un poco y vuelve a enviarlo.")
    } else {
        None
    };
    if let Some(error) = error {
        let html = Reportar { r, error: Some(error), enviado: false }.render()?;
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, Html(html)).into_response());
    }
    // Al robot se le responde igual que a una persona, sin guardar nada.
    if r.sitio.trim().is_empty() {
        if !hay_cupo() {
            let html = Reportar {
                r,
                error: Some("Recibimos muchos reportes en la última hora. Intenta de nuevo más tarde."),
                enviado: false,
            }
            .render()?;
            return Ok((StatusCode::TOO_MANY_REQUESTS, Html(html)).into_response());
        }
        sqlx::query(
            "INSERT INTO reportes (recibido, que_paso, contacto) VALUES (date('now', 'localtime'), ?, ?)",
        )
        .bind(r.que_paso.trim())
        .bind(opcional(&r.contacto))
        .execute(&pool)
        .await?;
        tracing::info!("reporte nuevo recibido");
    }
    pagina(Reportar {
        r: Reporte::default(),
        error: None,
        enviado: true,
    })
}

/// Una página fija: su título, su descripción y su ruta.
macro_rules! seo_fijo {
    ($tipo:ty, $ruta:expr, $titulo:expr, $descripcion:expr) => {
        impl Seo for $tipo {
            fn titulo(&self) -> String {
                format!("{} · {}", $titulo, seo::NOMBRE)
            }
            fn descripcion(&self) -> String {
                $descripcion.into()
            }
            fn ruta(&self) -> String {
                $ruta.into()
            }
        }
    };
}

seo_fijo!(
    LeyesYNormas,
    "/leyes-y-normas",
    "Leyes y normas sobre brechas de datos en Chile",
    "Quién fiscaliza, quién sanciona, cuánto son las multas, qué plazos hay para reportar y qué puedes hacer cuando una organización en Chile sufre una brecha de datos."
);
seo_fijo!(
    PaginaEstadisticas,
    "/estadisticas",
    "Estadísticas de brechas de datos en Chile",
    "Cuántos casos de brechas de datos y ciberataques hay en Chile por año y por mes, qué organizaciones se repiten y cuáles tienen más afectados."
);
seo_fijo!(
    Criterios,
    "/criterios",
    "Criterios del registro",
    "Cómo estimamos el riesgo de cada filtración, qué significa que un caso o un dato esté confirmado y qué publicamos y qué no."
);
seo_fijo!(
    QueHacer,
    "/que-hacer",
    "Qué hacer si se filtraron tus datos",
    "Pasos concretos si tus datos aparecen en una filtración en Chile: según qué datos fueron, cómo protegerte, dónde reclamar y dónde denunciar."
);
seo_fijo!(
    Reportar,
    "/reportar",
    "Reporta un caso de forma anónima",
    "Cuéntanos de una filtración de datos o un ciberataque en Chile que no esté en el registro. Es anónimo: no guardamos tu IP ni usamos cookies."
);

impl Seo for NoEncontrada {
    fn titulo(&self) -> String {
        format!("Página no encontrada · {}", seo::NOMBRE)
    }
    fn descripcion(&self) -> String {
        "Esta página no existe en datosfiltrados.cl.".into()
    }
    fn ruta(&self) -> String {
        "/".into()
    }
    fn indexar(&self) -> bool {
        false
    }
}

impl Seo for Portada {
    fn titulo(&self) -> String {
        if self.f.org.is_empty() {
            format!("Filtraciones de datos en Chile: registro de brechas y ciberataques · {}", seo::NOMBRE)
        } else {
            format!("Filtraciones de datos de {} · {}", self.f.org, seo::NOMBRE)
        }
    }
    fn descripcion(&self) -> String {
        if self.f.org.is_empty() {
            format!(
                "Registro público de {} filtraciones de datos y ciberataques en Chile, con sus fuentes y el riesgo estimado para las personas. No publicamos datos filtrados.",
                self.total
            )
        } else {
            let casos = if self.coincidencias == 1 { "Un caso".to_string() } else { format!("{} casos", self.coincidencias) };
            let ultimo = self.filas.first().map(|fila| format!(" El más reciente: {}", fila.n.titulo)).unwrap_or_default();
            format!(
                "{casos} de filtración de datos o ciberataque de {} en el registro, con fuentes y riesgo estimado.{ultimo}",
                self.f.org
            )
        }
    }
    fn ruta(&self) -> String {
        if self.f.org.is_empty() { "/".into() } else { format!("/?org={}", codificar(&self.f.org)) }
    }
    /// Se indexan la portada y el listado de cada organización, sin más filtros.
    fn indexar(&self) -> bool {
        let solo_org = Filtros { org: String::new(), ..self.f.clone() };
        !solo_org.activos() && self.f.orden == "recientes" && self.f.vista == "casos" && !self.f.todos
            && !(!self.f.org.is_empty() && self.coincidencias == 0)
    }
    fn json_ld(&self) -> Option<String> {
        (self.f.org.is_empty() && self.indexar()).then(seo::json_ld_portada)
    }
}

impl Seo for Detalle {
    fn titulo(&self) -> String {
        format!("{} · {}", self.n.titulo, seo::NOMBRE)
    }
    fn descripcion(&self) -> String {
        self.n.resumen.clone()
    }
    fn ruta(&self) -> String {
        format!("/noticia/{}", self.n.slug)
    }
    fn tipo_og(&self) -> &'static str {
        "article"
    }
    fn json_ld(&self) -> Option<String> {
        Some(seo::json_ld_caso(&self.n, &self.fuentes))
    }
}

async fn robots() -> Response {
    ([(axum::http::header::CONTENT_TYPE, "text/plain; charset=utf-8")], seo::robots()).into_response()
}

async fn sitemap(State(pool): State<SqlitePool>) -> Result<Response, Fallo> {
    let noticias = datos::noticias(&pool).await?;
    // Organizaciones con más de un caso: su listado, con la revisión más reciente.
    let mut por_org: Vec<(String, usize, String)> = Vec::new();
    for n in &noticias {
        match por_org.iter_mut().find(|(o, _, _)| *o == n.organizacion) {
            Some((_, casos, revisado)) => {
                *casos += 1;
                if n.revisado > *revisado {
                    revisado.clone_from(&n.revisado);
                }
            }
            None => por_org.push((n.organizacion.clone(), 1, n.revisado.clone())),
        }
    }
    let orgs: Vec<(String, String)> = por_org
        .into_iter()
        .filter(|(_, casos, _)| *casos > 1)
        .map(|(o, _, revisado)| (format!("/?org={}", codificar(&o)), revisado))
        .collect();
    Ok((
        [(axum::http::header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        seo::sitemap(&noticias, &orgs),
    )
        .into_response())
}

async fn no_encontrada() -> Response {
    match NoEncontrada.render() {
        Ok(html) => (StatusCode::NOT_FOUND, Html(html)).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn pagina(plantilla: impl Template) -> Result<Response, Fallo> {
    Ok(Html(plantilla.render()?).into_response())
}

/// Error interno: se registra y se responde 500 sin detalles.
struct Fallo(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for Fallo {
    fn from(error: E) -> Self {
        Fallo(error.into())
    }
}

impl IntoResponse for Fallo {
    fn into_response(self) -> Response {
        tracing::error!("{:#}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Error interno").into_response()
    }
}
