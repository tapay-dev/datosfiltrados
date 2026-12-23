//! Formato de fechas y cifras en español de Chile.

const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// `2026-12-22` → `22 de diciembre de 2026`. Si no es una fecha, la devuelve tal cual.
pub fn fecha_larga(iso: &str) -> String {
    let partes: Vec<&str> = iso.split('-').collect();
    if let [a, m, d] = partes[..]
        && let (Ok(m), Ok(d)) = (m.parse::<usize>(), d.parse::<u32>())
        && (1..=12).contains(&m)
    {
        return format!("{d} de {} de {a}", MESES[m - 1]);
    }
    iso.to_string()
}

/// `2026-12-22` → `22 dic 2026`, para las listas.
pub fn fecha_corta(iso: &str) -> String {
    let partes: Vec<&str> = iso.split('-').collect();
    if let [a, m, d] = partes[..]
        && let (Ok(m), Ok(d)) = (m.parse::<usize>(), d.parse::<u32>())
        && (1..=12).contains(&m)
    {
        let mes: String = MESES[m - 1].chars().take(3).collect();
        return format!("{d} {mes} {a}");
    }
    iso.to_string()
}

/// `1234567` → `1.234.567`.
pub fn miles(n: i64) -> String {
    let digitos = n.unsigned_abs().to_string();
    let mut salida = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            salida.push('.');
        }
        salida.push(c);
    }
    if n < 0 { format!("-{salida}") } else { salida }
}

/// Divide un texto en párrafos separados por líneas en blanco.
pub fn parrafos(texto: &str) -> Vec<&str> {
    texto
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect()
}

/// Minúsculas y sin tildes, para que «clinica» encuentre «Clínica».
pub fn plegar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn fechas() {
        assert_eq!(fecha_larga("2026-12-22"), "22 de diciembre de 2026");
        assert_eq!(fecha_larga("2026-01-05"), "5 de enero de 2026");
        assert_eq!(fecha_larga("x"), "x");
        assert_eq!(fecha_corta("2026-09-05"), "5 sep 2026");
    }

    #[test]
    fn cifras() {
        assert_eq!(miles(7), "7");
        assert_eq!(miles(1000), "1.000");
        assert_eq!(miles(1234567), "1.234.567");
    }

    #[test]
    fn division_en_parrafos() {
        assert_eq!(parrafos("a\n\n\nb\n\n"), vec!["a", "b"]);
    }
}
