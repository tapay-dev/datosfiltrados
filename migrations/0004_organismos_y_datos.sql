-- Organismos que intervienen en cada caso y datos expuestos, uno por fila.
-- confirmado = 1 si lo afirma la propia institución u organización, o consta en un documento oficial
-- (comunicado, querella, hecho esencial, resolución). Si solo lo dicen la prensa o terceros, 0.

CREATE TABLE organismos (
  id INTEGER PRIMARY KEY,
  noticia INTEGER NOT NULL REFERENCES noticias (id) ON DELETE CASCADE,
  nombre TEXT NOT NULL CHECK (nombre <> ''),
  -- Qué hizo en el caso: alertó, investiga, recibió el hecho esencial, ofició, etc.
  rol TEXT NOT NULL CHECK (rol <> ''),
  confirmado INTEGER NOT NULL CHECK (confirmado IN (0, 1)),
  orden INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE INDEX organismos_noticia ON organismos (noticia, orden);

CREATE TABLE datos_expuestos (
  id INTEGER PRIMARY KEY,
  noticia INTEGER NOT NULL REFERENCES noticias (id) ON DELETE CASCADE,
  dato TEXT NOT NULL CHECK (dato <> ''),
  confirmado INTEGER NOT NULL CHECK (confirmado IN (0, 1)),
  -- Quién lo afirma, por ejemplo «Según la querella del hospital» o «Según el grupo atacante».
  nota TEXT,
  orden INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE INDEX datos_expuestos_noticia ON datos_expuestos (noticia, orden);
