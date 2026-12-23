-- Esquema de datosfiltrados.cl: noticias de brechas de datos en Chile y sus fuentes.
-- Fechas en ISO 8601 (AAAA-MM-DD).

CREATE TABLE noticias (
  id INTEGER PRIMARY KEY,
  slug TEXT NOT NULL UNIQUE CHECK (slug <> '' AND slug NOT GLOB '*[^a-z0-9-]*'),
  organizacion TEXT NOT NULL,
  sector TEXT NOT NULL,
  -- Día en que el caso se hizo público (comunicado, aviso a clientes o primera nota de prensa).
  fecha TEXT NOT NULL CHECK (fecha IS date(fecha)),
  -- Día en que ocurrió, solo si una fuente lo indica.
  fecha_incidente TEXT CHECK (fecha_incidente IS NULL OR fecha_incidente IS date(fecha_incidente)),
  tipo TEXT NOT NULL CHECK (tipo IN ('ransomware', 'filtracion', 'acceso_no_autorizado', 'credenciales', 'proveedor', 'otro')),
  -- confirmado: la organización o una autoridad lo reconoce. por_confirmar: solo prensa o terceros.
  -- desmentido: la organización lo niega; se conserva para dejar constancia.
  estado TEXT NOT NULL CHECK (estado IN ('confirmado', 'por_confirmar', 'desmentido')),
  titulo TEXT NOT NULL,
  resumen TEXT NOT NULL,
  -- Párrafos separados por una línea en blanco.
  detalle TEXT NOT NULL,
  datos_expuestos TEXT NOT NULL,
  afectados INTEGER CHECK (afectados IS NULL OR afectados > 0),
  respuesta TEXT NOT NULL,
  -- Última revisión de la ficha.
  revisado TEXT NOT NULL CHECK (revisado IS date(revisado) AND revisado >= fecha)
) STRICT;

CREATE INDEX noticias_fecha ON noticias (fecha DESC, id DESC);

CREATE TABLE fuentes (
  id INTEGER PRIMARY KEY,
  noticia INTEGER NOT NULL REFERENCES noticias (id) ON DELETE CASCADE,
  tipo TEXT NOT NULL CHECK (tipo IN ('oficial', 'regulador', 'prensa', 'otro')),
  titulo TEXT NOT NULL,
  medio TEXT NOT NULL,
  url TEXT,
  fecha TEXT CHECK (fecha IS NULL OR fecha IS date(fecha)),
  orden INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE INDEX fuentes_noticia ON fuentes (noticia, orden);
