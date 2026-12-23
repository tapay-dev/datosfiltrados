//! Cifras del registro para la página de estadísticas. Se calculan en memoria: el registro es pequeño.

use std::collections::{BTreeMap, HashMap};

use crate::datos::Noticia;
use crate::formato;
use crate::riesgo::Nivel;

const MESES_CORTOS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

/// Una fila de un gráfico de barras: etiqueta, valor y ancho de la barra en % del máximo.
pub struct Barra {
    pub etiqueta: String,
    pub valor: i64,
    pub ancho: u32,
}

pub struct Repetida {
    pub organizacion: String,
    pub casos: Vec<(String, String, String)>, // (slug, fecha larga, título)
}

pub struct Perjudicada {
    pub organizacion: String,
    pub slug: String,
    pub afectados: String,
    pub estado: &'static str,
    pub confirmado: bool,
    pub ancho: u32,
}

pub struct Estadisticas {
    pub total: usize,
    pub organizaciones: usize,
    pub confirmados: usize,
    pub por_confirmar: usize,
    pub desmentidos: usize,
    pub desde: String,
    pub por_anio: Vec<Barra>,
    pub por_mes: Vec<Barra>,
    pub por_sector: Vec<Barra>,
    pub por_tipo: Vec<Barra>,
    pub por_estado: Vec<Barra>,
    pub por_riesgo: Vec<Barra>,
    pub repetidas: Vec<Repetida>,
    pub perjudicadas: Vec<Perjudicada>,
    pub sin_cifra: usize,
}

fn barras(pares: Vec<(String, i64)>) -> Vec<Barra> {
    let maximo = pares.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
    pares
        .into_iter()
        .map(|(etiqueta, valor)| Barra {
            ancho: ((valor * 100) as f64 / maximo as f64).round() as u32,
            etiqueta,
            valor,
        })
        .collect()
}

fn ordenar_desc(mapa: BTreeMap<String, i64>) -> Vec<(String, i64)> {
    let mut pares: Vec<_> = mapa.into_iter().collect();
    pares.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pares
}

/// Los últimos 12 meses terminando en `hoy` (AAAA-MM-DD), en orden cronológico.
fn ultimos_meses(hoy: &str) -> Vec<String> {
    let anio: i32 = hoy.get(0..4).and_then(|a| a.parse().ok()).unwrap_or(2026);
    let mes: i32 = hoy.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(12);
    let total = anio * 12 + (mes - 1);
    (0..12)
        .rev()
        .map(|i| {
            let t = total - i;
            format!("{:04}-{:02}", t / 12, t % 12 + 1)
        })
        .collect()
}

fn mes_corto(clave: &str) -> String {
    let m: usize = clave.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(1);
    format!("{} {}", MESES_CORTOS[(m - 1).min(11)], &clave[..4])
}

/// `hoy` en AAAA-MM-DD, para fijar la ventana de los últimos 12 meses.
/// `riesgos` es el nivel estimado de cada noticia, por id.
pub fn calcular(noticias: &[Noticia], riesgos: &HashMap<i64, Nivel>, hoy: &str) -> Estadisticas {
    // Los desmentidos se cuentan aparte: no suman en los gráficos de casos.
    let casos: Vec<&Noticia> = noticias
        .iter()
        .filter(|n| n.estado != "desmentido")
        .collect();

    let mut por_anio = BTreeMap::new();
    let mut por_mes = BTreeMap::new();
    let mut por_sector = BTreeMap::new();
    let mut por_tipo = BTreeMap::new();
    for n in &casos {
        *por_anio.entry(n.fecha[..4].to_string()).or_insert(0) += 1;
        *por_mes.entry(n.fecha[..7].to_string()).or_insert(0) += 1;
        *por_sector.entry(n.sector.clone()).or_insert(0) += 1;
        *por_tipo.entry(n.tipo_texto().to_string()).or_insert(0) += 1;
    }

    let meses: Vec<(String, i64)> = ultimos_meses(hoy)
        .into_iter()
        .map(|m| {
            let v = por_mes.get(&m).copied().unwrap_or(0);
            (m, v)
        })
        .collect();
    let por_mes = barras(meses)
        .into_iter()
        .map(|mut b| {
            b.etiqueta = mes_corto(&b.etiqueta);
            b
        })
        .collect();

    let contar = |estado: &str| noticias.iter().filter(|n| n.estado == estado).count();
    let por_estado = barras(vec![
        ("Confirmado".into(), contar("confirmado") as i64),
        ("Por confirmar".into(), contar("por_confirmar") as i64),
        ("Desmentido".into(), contar("desmentido") as i64),
    ]);

    // Riesgo en orden de gravedad, no de cantidad: es una escala.
    let por_riesgo = barras(
        Nivel::FILTRABLES
            .iter()
            .map(|nivel| {
                let cuantos = casos
                    .iter()
                    .filter(|n| riesgos.get(&n.id) == Some(nivel))
                    .count();
                (nivel.etiqueta().to_string(), cuantos as i64)
            })
            .collect(),
    );

    // Organizaciones con más de un caso registrado (incluye desmentidos, se marcan en el título).
    let mut por_org: BTreeMap<&str, Vec<&Noticia>> = BTreeMap::new();
    for n in noticias {
        por_org.entry(n.organizacion.as_str()).or_default().push(n);
    }
    let organizaciones = por_org.len();
    let mut repetidas: Vec<Repetida> = por_org
        .iter()
        .filter(|(_, ns)| ns.len() > 1)
        .map(|(org, ns)| Repetida {
            organizacion: org.to_string(),
            casos: ns
                .iter()
                .map(|n| {
                    let titulo = if n.estado == "confirmado" {
                        n.titulo.clone()
                    } else {
                        format!("{} ({})", n.titulo, n.estado_texto().to_lowercase())
                    };
                    (n.slug.clone(), n.fecha_larga(), titulo)
                })
                .collect(),
        })
        .collect();
    repetidas.sort_by(|a, b| {
        b.casos
            .len()
            .cmp(&a.casos.len())
            .then(a.organizacion.cmp(&b.organizacion))
    });

    // Más perjudicadas: solo los casos con una cifra pública de afectados.
    let mut con_cifra: Vec<&Noticia> = noticias.iter().filter(|n| n.afectados.is_some()).collect();
    con_cifra.sort_by_key(|a| std::cmp::Reverse(a.afectados));
    let maximo = con_cifra
        .first()
        .and_then(|n| n.afectados)
        .unwrap_or(1)
        .max(1);
    let perjudicadas = con_cifra
        .iter()
        .take(10)
        .map(|n| {
            let a = n.afectados.unwrap_or(0);
            Perjudicada {
                organizacion: n.organizacion.clone(),
                slug: n.slug.clone(),
                afectados: formato::miles(a),
                estado: n.estado_texto(),
                confirmado: n.estado == "confirmado",
                // Raíz cuadrada para que las cifras pequeñas no desaparezcan junto a millones.
                ancho: (((a as f64).sqrt() / (maximo as f64).sqrt()) * 100.0)
                    .round()
                    .max(1.0) as u32,
            }
        })
        .collect();

    Estadisticas {
        total: casos.len(),
        organizaciones,
        confirmados: contar("confirmado"),
        por_confirmar: contar("por_confirmar"),
        desmentidos: contar("desmentido"),
        desde: noticias
            .iter()
            .map(|n| n.fecha.as_str())
            .min()
            .map(formato::fecha_larga)
            .unwrap_or_default(),
        por_anio: barras(por_anio.into_iter().collect()),
        por_mes,
        por_sector: barras(ordenar_desc(por_sector)),
        por_tipo: barras(ordenar_desc(por_tipo)),
        por_estado,
        por_riesgo,
        repetidas,
        sin_cifra: noticias.len() - con_cifra.len(),
        perjudicadas,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn meses_cruzan_el_anio() {
        let m = ultimos_meses("2026-03-15");
        assert_eq!(m.first().unwrap(), "2025-04");
        assert_eq!(m.last().unwrap(), "2026-03");
        assert_eq!(m.len(), 12);
        assert_eq!(mes_corto("2026-12"), "dic 2026");
    }
}
