//! Riesgo estimado de cada caso para las personas cuyos datos quedaron expuestos.
//!
//! Es una estimación editorial, no una valoración oficial. El nivel lo fija el
//! dato más sensible que se menciona en el caso, esté confirmado o no; cuando
//! el cálculo no refleja el caso, la ficha lo fija a mano con una nota
//! (columnas `riesgo` y `riesgo_nota`). Los criterios se publican en /criterios.

use crate::datos::{DatoExpuesto, Noticia};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    /// La organización desmintió el incidente.
    NoAplica,
    /// No se ha informado qué datos quedaron expuestos.
    SinDetalle,
    Bajo,
    Medio,
    Alto,
    MuyAlto,
}

impl Nivel {
    /// Los niveles por los que se puede filtrar la portada, de mayor a menor.
    pub const FILTRABLES: [Nivel; 5] = [
        Nivel::MuyAlto,
        Nivel::Alto,
        Nivel::Medio,
        Nivel::Bajo,
        Nivel::SinDetalle,
    ];

    /// Clave para la URL y las clases de CSS.
    pub fn clave(self) -> &'static str {
        match self {
            Nivel::MuyAlto => "muy-alto",
            Nivel::Alto => "alto",
            Nivel::Medio => "medio",
            Nivel::Bajo => "bajo",
            Nivel::SinDetalle => "sin-detalle",
            Nivel::NoAplica => "no-aplica",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Nivel> {
        Nivel::FILTRABLES
            .into_iter()
            .chain([Nivel::NoAplica])
            .find(|n| n.clave() == clave)
    }

    fn desde_columna(valor: &str) -> Option<Nivel> {
        Nivel::desde_clave(&valor.replace('_', "-"))
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            Nivel::MuyAlto => "Muy alto",
            Nivel::Alto => "Alto",
            Nivel::Medio => "Medio",
            Nivel::Bajo => "Bajo",
            Nivel::SinDetalle => "Sin detalle",
            Nivel::NoAplica => "No aplica",
        }
    }

    /// Cuadros llenos del medidor, de cuatro.
    pub fn puntos(self) -> usize {
        match self {
            Nivel::MuyAlto => 4,
            Nivel::Alto => 3,
            Nivel::Medio => 2,
            Nivel::Bajo => 1,
            Nivel::SinDetalle | Nivel::NoAplica => 0,
        }
    }
}

/// Qué clase de información es un dato expuesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Clase {
    Salud,
    Tarjeta,
    /// Identidad, claves, credenciales y datos bancarios o tributarios.
    Identidad,
    /// Contacto o perfil: nombre, teléfono, dirección, fecha de nacimiento.
    Contacto,
    Correo,
    /// Información de la organización, sin datos de personas.
    Interna,
    /// El dato no dice qué contiene («21,4 MB del sistema…»).
    Indeterminada,
}

impl Clase {
    fn nivel(self) -> Nivel {
        match self {
            Clase::Salud | Clase::Tarjeta => Nivel::MuyAlto,
            Clase::Identidad => Nivel::Alto,
            Clase::Contacto | Clase::Indeterminada => Nivel::Medio,
            Clase::Correo | Clase::Interna => Nivel::Bajo,
        }
    }

    fn motivo(self) -> &'static str {
        match self {
            Clase::Salud => "Incluye datos de salud, que pueden exponer a una persona a discriminación o extorsión",
            Clase::Tarjeta => "Incluye datos de tarjetas con los que se podría pagar a nombre de otra persona",
            Clase::Identidad => "Incluye datos con los que se puede suplantar a una persona o entrar a sus cuentas",
            Clase::Contacto => "Incluye datos de contacto o de perfil, útiles para estafas dirigidas",
            Clase::Correo => "Solo se mencionan direcciones de correo",
            Clase::Interna => "Solo se menciona información interna de la organización, sin datos de personas",
            Clase::Indeterminada => "No se sabe con detalle qué datos se expusieron: queda en medio mientras no se aclare",
        }
    }
}

/// Raíces que identifican cada clase, de la más sensible a la menos. Una raíz
/// con `=` debe coincidir con la palabra completa («RUT», no «ruta»).
const CLAVES: &[(Clase, &[&str])] = &[
    (
        Clase::Salud,
        &[
            "salud", "clínic", "clinic", "diagnóst", "diagnost", "examen", "exámen", "médic",
            "medic", "paciente", "=vih", "enfermedad", "receta",
        ],
    ),
    (Clase::Tarjeta, &["tarjeta"]),
    (
        Clase::Identidad,
        &[
            "=rut", "cédula", "cedula", "pasaporte", "visa", "clave", "contraseña", "contrasena",
            "credencial", "hash", "bancari", "monto", "firma", "registral", "tributari",
        ],
    ),
    (
        Clase::Contacto,
        &[
            "nombre", "teléfono", "telefono", "direcci", "domicilio", "nacimiento", "=ip", "=mac",
            "personal", "usuario", "cliente", "identificaci", "mensaje", "contacto", "=edad",
            "=sexo", "historial", "=cargo", "estudiant", "trabajador",
        ],
    ),
    (Clase::Correo, &["correo", "email", "=mail"]),
    (
        Clase::Interna,
        &[
            "documento", "contrato", "información", "informacion", "plano", "proceso",
            "presupuesto", "secreto", "captura", "archivo", "corporativ",
        ],
    ),
];

fn clasificar(dato: &str) -> Clase {
    let texto = dato.to_lowercase();
    let palabras: Vec<&str> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let aparece = |raiz: &str| match raiz.strip_prefix('=') {
        Some(exacta) => palabras.contains(&exacta),
        None => palabras.iter().any(|p| p.starts_with(raiz)),
    };
    for (clase, raices) in CLAVES {
        if raices.iter().any(|r| aparece(r)) {
            // Los datos parciales de una tarjeta no bastan para pagar.
            if *clase == Clase::Tarjeta && aparece("parcial") {
                return Clase::Identidad;
            }
            return *clase;
        }
    }
    Clase::Indeterminada
}

/// Nivel que aporta un dato por sí solo, para ordenar los datos del más sensible al menos.
pub fn nivel_dato(dato: &str) -> Nivel {
    clasificar(dato).nivel()
}

#[derive(Clone, Debug)]
pub struct Riesgo {
    pub nivel: Nivel,
    /// Por qué tiene ese nivel, en una oración.
    pub motivo: String,
    /// El dato que lo determina, si lo hay.
    pub dato: Option<String>,
    /// Ese dato no está confirmado.
    pub supuesto: bool,
    /// Medio a falta de detalle.
    pub provisional: bool,
    /// Fijado a mano en la ficha.
    pub manual: bool,
}

impl Riesgo {
    fn simple(nivel: Nivel, motivo: &str) -> Riesgo {
        Riesgo {
            nivel,
            motivo: motivo.to_string(),
            dato: None,
            supuesto: false,
            provisional: false,
            manual: false,
        }
    }

    pub fn clave(&self) -> &'static str {
        self.nivel.clave()
    }

    pub fn etiqueta(&self) -> &'static str {
        self.nivel.etiqueta()
    }

    /// Los cuatro cuadros del medidor: true si va lleno.
    pub fn cuadros(&self) -> [bool; 4] {
        let p = self.nivel.puntos();
        [p >= 1, p >= 2, p >= 3, p >= 4]
    }
}

/// Estima el riesgo de un caso a partir de sus datos expuestos.
pub fn estimar(n: &Noticia, datos: &[DatoExpuesto]) -> Riesgo {
    if n.estado == "desmentido" {
        return Riesgo::simple(
            Nivel::NoAplica,
            "La organización desmintió el incidente; no estimamos riesgo para casos desmentidos",
        );
    }
    if let Some(nivel) = n.riesgo.as_deref().and_then(Nivel::desde_columna) {
        let mut r = Riesgo::simple(
            nivel,
            n.riesgo_nota
                .as_deref()
                .unwrap_or("Nivel fijado a mano al revisar el caso"),
        );
        r.manual = true;
        return r;
    }
    let mas_sensible = datos
        .iter()
        .map(|d| (clasificar(&d.dato), d))
        // Ante un empate, gana el primero que menciona la ficha.
        .rev()
        .max_by_key(|(clase, _)| clase.nivel());
    match mas_sensible {
        None => Riesgo::simple(
            Nivel::SinDetalle,
            "No se ha informado qué datos quedaron expuestos",
        ),
        Some((clase, d)) => Riesgo {
            nivel: clase.nivel(),
            motivo: clase.motivo().to_string(),
            dato: (clase != Clase::Indeterminada).then(|| d.dato.clone()),
            supuesto: !d.confirmado,
            provisional: clase == Clase::Indeterminada,
            manual: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dato(texto: &str) -> DatoExpuesto {
        DatoExpuesto {
            dato: texto.to_string(),
            confirmado: true,
            nota: None,
        }
    }

    fn noticia(estado: &str) -> Noticia {
        Noticia {
            id: 1,
            slug: "caso".into(),
            organizacion: "Org".into(),
            sector: "Retail".into(),
            fecha: "2026-01-01".into(),
            fecha_incidente: None,
            tipo: "filtracion".into(),
            estado: estado.into(),
            titulo: String::new(),
            resumen: String::new(),
            detalle: String::new(),
            datos_expuestos: String::new(),
            afectados: None,
            respuesta: String::new(),
            revisado: "2026-01-01".into(),
            riesgo: None,
            riesgo_nota: None,
            sigla: None,
        }
    }

    fn nivel(datos: &[&str]) -> Nivel {
        let datos: Vec<_> = datos.iter().map(|d| dato(d)).collect();
        estimar(&noticia("confirmado"), &datos).nivel
    }

    #[test]
    fn clases() {
        assert_eq!(clasificar("Exámenes sensibles, incluido VIH"), Clase::Salud);
        assert_eq!(clasificar("Fichas clínicas y diagnósticos"), Clase::Salud);
        assert_eq!(clasificar("Números de tarjeta"), Clase::Tarjeta);
        assert_eq!(clasificar("Datos parciales de tarjetas"), Clase::Identidad);
        assert_eq!(clasificar("RUT"), Clase::Identidad);
        assert_eq!(clasificar("ClaveÚnica del alcalde"), Clase::Identidad);
        assert_eq!(clasificar("Hashes de contraseñas"), Clase::Identidad);
        assert_eq!(clasificar("Direcciones IP y MAC"), Clase::Contacto);
        assert_eq!(clasificar("Nombres y correos"), Clase::Contacto);
        assert_eq!(clasificar("Correos electrónicos"), Clase::Correo);
        assert_eq!(clasificar("Planos y fotos de sucursales"), Clase::Interna);
        assert_eq!(clasificar("21,4 MB del sistema de Oficina de Partes"), Clase::Indeterminada);
        // «ruta» no es RUT.
        assert_eq!(clasificar("Rutas de reparto"), Clase::Indeterminada);
    }

    #[test]
    fn niveles() {
        assert_eq!(nivel(&["RUT", "Fichas clínicas"]), Nivel::MuyAlto);
        assert_eq!(nivel(&["Nombres", "Copias de cédulas de identidad"]), Nivel::Alto);
        assert_eq!(nivel(&["Correos electrónicos"]), Nivel::Bajo);
        assert_eq!(nivel(&["Documentos corporativos confidenciales"]), Nivel::Bajo);
        assert_eq!(nivel(&["Documentos internos", "Más de 25 mil registros"]), Nivel::Medio);
        assert_eq!(nivel(&[]), Nivel::SinDetalle);
        assert_eq!(
            estimar(&noticia("desmentido"), &[dato("RUT")]).nivel,
            Nivel::NoAplica
        );
    }

    #[test]
    fn manual_y_supuesto() {
        let mut n = noticia("confirmado");
        n.riesgo = Some("bajo".into());
        let r = estimar(&n, &[dato("Credenciales de la empresa")]);
        assert_eq!((r.nivel, r.manual), (Nivel::Bajo, true));

        let mut supuesto = dato("Fichas clínicas");
        supuesto.confirmado = false;
        let r = estimar(&noticia("por_confirmar"), &[dato("Nombres"), supuesto]);
        assert_eq!(r.nivel, Nivel::MuyAlto);
        assert!(r.supuesto);
        assert_eq!(r.dato.as_deref(), Some("Fichas clínicas"));
    }
}
