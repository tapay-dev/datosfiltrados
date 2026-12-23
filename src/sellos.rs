//! Sellos de iniciales para organismos y organizaciones, y la función de un organismo en un caso.
//!
//! Se usan cuando no hay logo en el manifiesto (src/logos.rs). Son propios: no deben parecer oficiales ni sugerir
//! respaldo, ni relación con las organizaciones afectadas. Cada una se
//! identifica con un sello propio de iniciales.

/// Palabras que no aportan iniciales.
const VACIAS: &[&str] = &[
    "de", "del", "la", "las", "los", "el", "y", "e", "en", "para", "u.", "s.a.", "spa", "ltda.",
];

/// Iniciales del sello: la sigla entre paréntesis si la hay, la sigla que
/// abre el nombre («PDI, Cibercrimen») o las iniciales de las palabras con
/// contenido, hasta tres.
pub fn sello(nombre: &str) -> String {
    if let (Some(a), Some(b)) = (nombre.rfind('('), nombre.rfind(')'))
        && a < b
    {
        let sigla = nombre[a + 1..b].trim();
        if es_sigla(sigla) {
            return sigla.to_string();
        }
    }
    let cabeza = nombre.split([',', '(']).next().unwrap_or(nombre).trim();
    let palabras: Vec<&str> = cabeza
        .split_whitespace()
        .filter(|p| !VACIAS.contains(&p.to_lowercase().as_str()))
        .filter(|p| p.chars().next().is_some_and(char::is_alphabetic))
        .collect();
    match palabras.as_slice() {
        [] => "·".to_string(),
        // «KFC Chile», «BCI»: la sigla que abre el nombre.
        [una, ..] if es_sigla(una) => una.to_string(),
        // Sernac, Servel, Fonasa: nombres cortos que ya funcionan como sigla.
        [una] if una.chars().count() <= 6 => una.to_uppercase(),
        [una] => una.chars().take(3).collect::<String>().to_uppercase(),
        varias => varias
            .iter()
            .take(3)
            .filter_map(|p| p.chars().next())
            .collect::<String>()
            .to_uppercase(),
    }
}

fn es_sigla(s: &str) -> bool {
    let letras = s.chars().filter(|c| c.is_alphabetic()).count();
    (2..=6).contains(&letras) && s.chars().all(|c| c.is_uppercase() || !c.is_alphabetic())
}

/// Función que cumple un organismo en el caso, deducida de su rol.
/// Devuelve el id del ícono y la etiqueta, o nada si el rol no encaja.
pub fn funcion(rol: &str) -> Option<(&'static str, &'static str)> {
    let r = rol.to_lowercase();
    let tiene = |claves: &[&str]| claves.iter().any(|c| r.contains(c));
    if tiene(&["apoy", "trabaja con", "conten", "recuper", "asesor"]) {
        Some(("apoya", "Apoya la respuesta"))
    } else if tiene(&["investig", "formaliz", "querell", "detuv", "acus", "imput", "causa"]) {
        Some(("investiga", "Investiga"))
    } else if tiene(&["oficio", "fiscaliz", "sanci", "multa", "requer", "sumario"]) {
        Some(("fiscaliza", "Fiscaliza"))
    } else if tiene(&["recib", "report", "hecho esencial", "notific", "alert", "avis", "denunci"]) {
        Some(("reporta", "Recibe o da aviso"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siglas() {
        assert_eq!(sello("Agencia Nacional de Ciberseguridad (ANCI)"), "ANCI");
        assert_eq!(sello("PDI, Brigada del Cibercrimen"), "PDI");
        assert_eq!(sello("SERNAC"), "SERNAC");
        assert_eq!(sello("Sernac"), "SERNAC");
        assert_eq!(sello("Servel"), "SERVEL");
        assert_eq!(sello("Ministerio Público"), "MP");
        assert_eq!(sello("4° Juzgado de Garantía de Santiago"), "JGS");
        assert_eq!(sello("Vicerrectoría de Tecnologías de la Información, U. de Chile"), "VTI");
        assert_eq!(sello("Instructure (Canvas)"), "INS");
        assert_eq!(sello("KFC Chile"), "KFC");
        assert_eq!(sello("Forus S.A."), "FORUS");
        assert_eq!(sello("BCI (Banco de Crédito e Inversiones)"), "BCI");
    }

    #[test]
    fn funciones() {
        assert_eq!(funcion("Investiga la vulneración").map(|f| f.0), Some("investiga"));
        assert_eq!(funcion("Oficios de fiscalización").map(|f| f.0), Some("fiscaliza"));
        assert_eq!(funcion("Recibió el hecho esencial de la empresa").map(|f| f.0), Some("reporta"));
        assert_eq!(funcion("Trabaja con el hospital").map(|f| f.0), Some("apoya"));
        assert_eq!(funcion("Dio apoyo técnico a la investigación").map(|f| f.0), Some("apoya"));
        assert_eq!(funcion("Habría visitado la Cancillería"), None);
    }
}
