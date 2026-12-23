-- El formulario de /reportar queda en dos campos: qué pasó y un contacto opcional.
-- La tabla de 0010 estaba vacía, así que se rehace sin las columnas que sobran.
DROP TABLE reportes;

CREATE TABLE reportes (
  id INTEGER PRIMARY KEY,
  -- Solo el día: no se guarda IP, hora exacta ni nada del navegador.
  recibido TEXT NOT NULL CHECK (recibido IS date(recibido)),
  -- Qué pasó, en palabras de quien reporta: organización, qué vio y dónde.
  que_paso TEXT NOT NULL CHECK (que_paso <> '' AND length(que_paso) <= 4000),
  -- Solo si quien reporta quiere que lo contacten.
  contacto TEXT CHECK (contacto IS NULL OR length(contacto) <= 200),
  -- pendiente, publicado (se creó la noticia) o descartado.
  estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'publicado', 'descartado'))
) STRICT;

CREATE INDEX reportes_estado ON reportes (estado, recibido);
