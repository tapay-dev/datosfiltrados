//! Lo que leen los buscadores y las redes al compartir un enlace: título,
//! descripción, URL canónica, Open Graph, datos estructurados (JSON-LD),
//! robots.txt y sitemap.xml.

use std::sync::OnceLock;

use serde_json::{Value, json};

use crate::datos::{Fuente, Noticia};

/// Nombre del sitio en títulos y datos estructurados.
pub const NOMBRE: &str = "datosfiltrados.cl";

/// Imagen para compartir (1200×630).
pub const IMAGEN: &str = "/static/marca/compartir.png";

/// Dirección pública del sitio, sin barra final. Se cambia con SITIO_URL
/// (por ejemplo, para probar en otro dominio).
pub fn sitio() -> &'static str {
    static SITIO: OnceLock<String> = OnceLock::new();
    SITIO.get_or_init(|| {
        std::env::var("SITIO_URL")
            .map(|u| u.trim_end_matches('/').to_string())
            .unwrap_or_else(|_| "https://datosfiltrados.cl".into())
    })
}

/// Lo que cada página aporta a su cabecera. La plantilla base lo usa en
/// `<title>`, la descripción, la canónica y Open Graph.
pub trait Seo {
    fn titulo(&self) -> String;
    fn descripcion(&self) -> String;
    /// Ruta canónica, con la barra inicial.
    fn ruta(&self) -> String;
    /// Las búsquedas y combinaciones de filtros no se indexan: son infinitas
    /// y repiten lo que ya está en la portada y en cada caso.
    fn indexar(&self) -> bool {
        true
    }
    fn tipo_og(&self) -> &'static str {
        "website"
    }
    /// Datos estructurados de la página, ya serializados.
    fn json_ld(&self) -> Option<String> {
        None
    }

    fn canonica(&self) -> String {
        format!("{}{}", sitio(), self.ruta())
    }
    fn imagen(&self) -> String {
        format!("{}{IMAGEN}", sitio())
    }
    /// La descripción recortada al largo que muestran los buscadores.
    fn descripcion_corta(&self) -> String {
        recortar(&self.descripcion(), 160)
    }
}

/// Recorta en un límite de palabra y agrega «…» si hizo falta.
pub fn recortar(texto: &str, maximo: usize) -> String {
    let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if limpio.chars().count() <= maximo {
        return limpio;
    }
    let corte: String = limpio.chars().take(maximo - 1).collect();
    let corte = match corte.rfind(' ') {
        Some(i) if i > maximo / 2 => &corte[..i],
        _ => corte.as_str(),
    };
    format!("{}…", corte.trim_end_matches([',', ';', ':', '.', ' ']))
}

/// Serializa JSON-LD para un `<script>`: sin `</` que pueda cerrarlo antes de tiempo.
fn serializar(valor: &Value) -> String {
    valor.to_string().replace("</", "<\\/")
}

fn editor() -> Value {
    json!({
        "@type": "Organization",
        "name": NOMBRE,
        "url": format!("{}/", sitio()),
        "logo": format!("{}/static/marca/logo.svg", sitio()),
    })
}

/// La portada: el sitio y su buscador.
pub fn json_ld_portada() -> String {
    serializar(&json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": NOMBRE,
        "url": format!("{}/", sitio()),
        "inLanguage": "es-CL",
        "description": "Registro público de filtraciones de datos y ciberataques en Chile, con fuentes.",
        "publisher": editor(),
        "potentialAction": {
            "@type": "SearchAction",
            "target": { "@type": "EntryPoint", "urlTemplate": format!("{}/?q={{q}}", sitio()) },
            "query-input": "required name=q",
        },
    }))
}

/// Un caso: el artículo, con sus fuentes como citas, y la miga de pan.
pub fn json_ld_caso(n: &Noticia, fuentes: &[Fuente]) -> String {
    let url = format!("{}/noticia/{}", sitio(), n.slug);
    let citas: Vec<Value> = fuentes
        .iter()
        .filter_map(|f| {
            f.url.as_ref().map(|u| {
                json!({ "@type": "CreativeWork", "name": f.titulo, "url": u, "publisher": { "@type": "Organization", "name": f.medio } })
            })
        })
        .collect();
    let articulo = json!({
        "@type": "Article",
        "headline": recortar(&n.titulo, 110),
        "description": recortar(&n.resumen, 300),
        "datePublished": n.fecha,
        "dateModified": n.revisado,
        "inLanguage": "es-CL",
        "url": url,
        "mainEntityOfPage": url,
        "image": format!("{}{IMAGEN}", sitio()),
        "author": editor(),
        "publisher": editor(),
        "about": { "@type": "Organization", "name": n.organizacion },
        "citation": citas,
    });
    let miga = json!({
        "@type": "BreadcrumbList",
        "itemListElement": [
            { "@type": "ListItem", "position": 1, "name": "Casos", "item": format!("{}/", sitio()) },
            { "@type": "ListItem", "position": 2, "name": n.organizacion, "item": url },
        ],
    });
    serializar(&json!({ "@context": "https://schema.org", "@graph": [articulo, miga] }))
}

/// Páginas fijas del sitio, para el sitemap.
pub const PAGINAS: &[&str] = &["/", "/que-hacer", "/leyes-y-normas", "/estadisticas", "/criterios", "/reportar"];

pub fn robots() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n", sitio())
}

/// El sitemap: páginas fijas, cada caso y el listado de cada organización con
/// más de un caso (las de un caso ya están en su caso).
pub fn sitemap(noticias: &[Noticia], organizaciones: &[(String, String)]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let reciente = noticias.iter().map(|n| n.revisado.as_str()).max().unwrap_or_default();
    for ruta in PAGINAS {
        let lastmod = if *ruta == "/" || *ruta == "/estadisticas" { reciente } else { "" };
        entrada(&mut xml, &format!("{}{ruta}", sitio()), lastmod);
    }
    for n in noticias {
        entrada(&mut xml, &format!("{}/noticia/{}", sitio(), n.slug), &n.revisado);
    }
    for (ruta, lastmod) in organizaciones {
        entrada(&mut xml, &format!("{}{ruta}", sitio()), lastmod);
    }
    xml.push_str("</urlset>\n");
    xml
}

fn entrada(xml: &mut String, url: &str, lastmod: &str) {
    xml.push_str("  <url><loc>");
    xml.push_str(&escapar_xml(url));
    xml.push_str("</loc>");
    if !lastmod.is_empty() {
        xml.push_str("<lastmod>");
        xml.push_str(&escapar_xml(lastmod));
        xml.push_str("</lastmod>");
    }
    xml.push_str("</url>\n");
}

fn escapar_xml(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn recorta_en_palabra() {
        assert_eq!(recortar("corto", 160), "corto");
        let largo = "palabra ".repeat(40);
        let r = recortar(&largo, 60);
        assert!(r.chars().count() <= 60, "{r}");
        assert!(r.ends_with("palabra…"), "{r}");
    }

    #[test]
    fn json_ld_no_cierra_el_script() {
        assert_eq!(serializar(&json!({ "a": "</script>" })), r#"{"a":"<\/script>"}"#);
    }

    #[test]
    fn sitemap_escapa_urls() {
        let xml = sitemap(&[], &[("/?org=A&B".into(), String::new())]);
        assert!(xml.contains("/?org=A&amp;B"));
        assert!(xml.contains("/que-hacer"));
    }
}
