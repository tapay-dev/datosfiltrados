-- Casos reportados por lectores desde /reportar. Son anónimos: no se guarda IP,
-- hora exacta ni nada del navegador, solo el día en que llegó. Nunca se publican
-- tal cual: alguien los revisa, busca fuentes y, si corresponde, crea la noticia.
CREATE TABLE reportes (
  id INTEGER PRIMARY KEY,
  recibido TEXT NOT NULL CHECK (recibido IS date(recibido)),
  organizacion TEXT NOT NULL CHECK (organizacion <> '' AND length(organizacion) <= 200),
  que_paso TEXT NOT NULL CHECK (que_paso <> '' AND length(que_paso) <= 4000),
  -- Enlace o lugar donde lo vio (noticia, foro, aviso de la empresa). Opcional.
  fuente TEXT CHECK (fuente IS NULL OR length(fuente) <= 500),
  -- Cuándo pasó, en palabras de quien reporta («la semana pasada»). Opcional.
  cuando TEXT CHECK (cuando IS NULL OR length(cuando) <= 100),
  -- Solo si quien reporta quiere que lo contacten. Opcional.
  contacto TEXT CHECK (contacto IS NULL OR length(contacto) <= 200),
  -- pendiente, publicado (se creó la noticia) o descartado.
  estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'publicado', 'descartado'))
) STRICT;

CREATE INDEX reportes_estado ON reportes (estado, recibido);
