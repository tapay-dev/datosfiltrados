//! Lectura del registro en SQLite.

use std::collections::HashMap;

use sqlx::{FromRow, SqlitePool};

use crate::formato;

#[derive(Debug, Clone, FromRow)]
pub struct Noticia {
    pub id: i64,
    pub slug: String,
    pub organizacion: String,
    pub sector: String,
    pub fecha: String,
    pub fecha_incidente: Option<String>,
    pub tipo: String,
    pub estado: String,
    pub titulo: String,
    pub resumen: String,
    pub detalle: String,
    pub datos_expuestos: String,
    pub afectados: Option<i64>,
    pub respuesta: String,
    pub revisado: String,
    /// Riesgo fijado a mano; si falta, se estima con los datos expuestos.
    pub riesgo: Option<String>,
    pub riesgo_nota: Option<String>,
    /// Sigla del sello, cuando las iniciales automáticas no identifican a la organización.
    pub sigla: Option<String>,
}

impl Noticia {
    pub fn fecha_larga(&self) -> String {
        formato::fecha_larga(&self.fecha)
    }

    pub fn fecha_corta(&self) -> String {
        formato::fecha_corta(&self.fecha)
    }

    pub fn fecha_incidente_larga(&self) -> Option<String> {
        self.fecha_incidente.as_deref().map(formato::fecha_larga)
    }

    pub fn revisado_largo(&self) -> String {
        formato::fecha_larga(&self.revisado)
    }

    /// Sello propio de la organización: su sigla o sus iniciales, nunca su logo.
    pub fn sello(&self) -> String {
        match &self.sigla {
            Some(s) => s.clone(),
            None => crate::sellos::sello(&self.organizacion),
        }
    }

    /// Logo de la organización, si hay uno en el manifiesto.
    pub fn logo(&self) -> Option<String> {
        crate::logos::de(&self.organizacion)
    }

    pub fn anio(&self) -> &str {
        self.fecha.get(..4).unwrap_or("")
    }

    pub fn afectados_texto(&self) -> Option<String> {
        self.afectados.map(formato::miles)
    }

    pub fn tipo_texto(&self) -> &'static str {
        match self.tipo.as_str() {
            "ransomware" => "Ransomware",
            "filtracion" => "Filtración de datos",
            "acceso_no_autorizado" => "Acceso no autorizado",
            "credenciales" => "Robo de credenciales",
            "proveedor" => "Ataque a un proveedor",
            _ => "Otro incidente",
        }
    }

    pub fn estado_texto(&self) -> &'static str {
        match self.estado.as_str() {
            "confirmado" => "Confirmado",
            "por_confirmar" => "Por confirmar",
            _ => "Desmentido",
        }
    }

    pub fn parrafos(&self) -> Vec<&str> {
        formato::parrafos(&self.detalle)
    }

    pub fn parrafos_respuesta(&self) -> Vec<&str> {
        formato::parrafos(&self.respuesta)
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct Fuente {
    pub tipo: String,
    pub titulo: String,
    pub medio: String,
    pub url: Option<String>,
    pub fecha: Option<String>,
}

impl Fuente {
    pub fn tipo_texto(&self) -> &'static str {
        match self.tipo.as_str() {
            "oficial" => "Comunicado oficial",
            "regulador" => "Autoridad",
            "prensa" => "Prensa",
            _ => "Otra fuente",
        }
    }

    pub fn fecha_larga(&self) -> Option<String> {
        self.fecha.as_deref().map(formato::fecha_larga)
    }
}

macro_rules! columnas {
    () => {
        "SELECT id, slug, organizacion, sector, fecha, fecha_incidente, tipo, estado, \
         titulo, resumen, detalle, datos_expuestos, afectados, respuesta, revisado, \
         riesgo, riesgo_nota, sigla FROM noticias"
    };
}

/// Todas las noticias, de la más reciente a la más antigua.
pub async fn noticias(pool: &SqlitePool) -> sqlx::Result<Vec<Noticia>> {
    sqlx::query_as(concat!(columnas!(), " ORDER BY fecha DESC, id DESC"))
        .fetch_all(pool)
        .await
}

pub async fn noticia(pool: &SqlitePool, slug: &str) -> sqlx::Result<Option<Noticia>> {
    sqlx::query_as(concat!(columnas!(), " WHERE slug = ?"))
        .bind(slug)
        .fetch_optional(pool)
        .await
}

pub async fn fuentes(pool: &SqlitePool, noticia: i64) -> sqlx::Result<Vec<Fuente>> {
    sqlx::query_as(
        "SELECT tipo, titulo, medio, url, fecha FROM fuentes WHERE noticia = ? ORDER BY orden, id",
    )
    .bind(noticia)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, FromRow)]
pub struct Organismo {
    pub nombre: String,
    pub rol: String,
    pub confirmado: bool,
}

impl Organismo {
    pub fn sello(&self) -> String {
        crate::sellos::sello(&self.nombre)
    }

    pub fn logo(&self) -> Option<String> {
        crate::logos::de(&self.nombre)
    }

    pub fn funcion(&self) -> Option<(&'static str, &'static str)> {
        crate::sellos::funcion(&self.rol)
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct DatoExpuesto {
    pub dato: String,
    pub confirmado: bool,
    pub nota: Option<String>,
}

pub async fn organismos(pool: &SqlitePool, noticia: i64) -> sqlx::Result<Vec<Organismo>> {
    sqlx::query_as(
        "SELECT nombre, rol, confirmado FROM organismos WHERE noticia = ? ORDER BY orden, id",
    )
    .bind(noticia)
    .fetch_all(pool)
    .await
}

pub async fn datos_expuestos(pool: &SqlitePool, noticia: i64) -> sqlx::Result<Vec<DatoExpuesto>> {
    sqlx::query_as(
        "SELECT dato, confirmado, nota FROM datos_expuestos WHERE noticia = ? ORDER BY orden, id",
    )
    .bind(noticia)
    .fetch_all(pool)
    .await
}

/// Los datos expuestos de todas las noticias, agrupados por noticia.
pub async fn todos_los_datos(pool: &SqlitePool) -> sqlx::Result<HashMap<i64, Vec<DatoExpuesto>>> {
    let filas: Vec<(i64, String, bool, Option<String>)> = sqlx::query_as(
        "SELECT noticia, dato, confirmado, nota FROM datos_expuestos ORDER BY noticia, orden, id",
    )
    .fetch_all(pool)
    .await?;
    let mut por_noticia: HashMap<i64, Vec<DatoExpuesto>> = HashMap::new();
    for (noticia, dato, confirmado, nota) in filas {
        por_noticia.entry(noticia).or_default().push(DatoExpuesto {
            dato,
            confirmado,
            nota,
        });
    }
    Ok(por_noticia)
}
