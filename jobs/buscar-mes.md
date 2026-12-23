Hoy es {{HOY}}. Mantengo datosfiltrados.cl, un registro de noticias de brechas de datos y ciberataques a organizaciones en Chile.

Busca los casos que se hicieron públicos entre el {{DESDE}} y el {{HASTA}} ({{PERIODO}}) y que no estén ya en el registro.

## Ya registrados (no los repitas)

{{EXISTENTES}}

De cada caso ves su resumen, sus fuentes y sus organismos. Si encuentras una novedad importante que no esté ahí (la organización confirmó o desmintió, cifra de afectados, demanda, sanción), inclúyela como **actualización** (formato más abajo), no como un caso nuevo. Si lo que encuentras ya aparece en el resumen o en las fuentes, no es novedad: no lo incluyas.

## Cómo buscar

- Busca en la web en español, empezando por búsquedas como: "ciberataque" Chile, "filtración de datos" Chile, "ransomware" Chile, "incidente de ciberseguridad" "hecho esencial", "acceso ilícito" querella, SERNAC filtración, ANCI alerta, junto al mes y el año.
- Medios que conviene revisar: BioBioChile, Emol, La Tercera, Diario Financiero, 24horas, T13, CNN Chile, El Mostrador, Ex-Ante, Cooperativa, La Segunda. Fuentes oficiales: comunicados de la propia organización, hechos esenciales en cmfchile.cl, sernac.cl, anci.gob.cl, fiscalía y PDI.
- Busca también pistas en Reddit con el buscador, por ejemplo: site:reddit.com filtración Chile, site:reddit.com ciberataque, en subreddits como r/chile, r/RepublicadeChile y r/ciberseguridad, junto al mes y el año. Ahí suelen aparecer avisos antes que en la prensa ("me llegó un correo de X sobre una filtración", "la app de Y lleva días caída"). Basta con el resultado del buscador: no hace falta abrir el hilo.
- Lee los artículos antes de usar un dato. No te bases solo en el titular ni en el extracto del buscador.

## Reglas

- Solo casos donde una fuente creíble nombra a la organización.
- Reddit y otros foros o redes sociales son solo pistas, nunca fuentes. Un caso visto ahí se incluye solo si un medio serio o la propia organización lo publicó, y en `fuentes` van ellos, no el post. Si no encuentras esa confirmación, no lo incluyas, aunque sí puedes mencionarlo en `notas` de un caso relacionado. No sigas enlaces de esos hilos a archivos o datos filtrados.
- Si la única fuente es un grupo criminal o un sitio de filtraciones, no lo incluyas. Si un medio serio lo publicó, inclúyelo con estado "por_confirmar".
- Si la organización lo niega, inclúyelo con estado "desmentido".
- No visites sitios de filtraciones ni canales de Telegram, y no descargues datos filtrados.
- Redacta con tus palabras, neutral y atribuyendo cada afirmación ("según X"). Nada de copiar párrafos. Citas textuales solo si son breves y las leíste.
- No incluyas datos personales de víctimas ni de informantes.

## Formato de la respuesta

Responde SOLO con un arreglo JSON válido, sin texto antes ni después y sin bloque de código. Si no hay casos, responde `[]`. Cada caso nuevo:

- slug: nombre corto de la organización en minúsculas con guiones, más "-" y la fecha, por ejemplo "santander-2024-05-14".
- organizacion
- sector: Banca, Salud, Retail, Telecomunicaciones, Sector público, Educación, Energía, Minería, Seguros, Transporte, Previsión u otro similar.
- fecha: AAAA-MM-DD en que el caso se hizo público.
- fecha_incidente: AAAA-MM-DD o null, solo si una fuente indica el día exacto.
- tipo: ransomware, filtracion, acceso_no_autorizado, credenciales, proveedor u otro.
- estado: confirmado, por_confirmar o desmentido.
- titulo: neutral, de 90 caracteres como máximo.
- resumen: una o dos oraciones.
- detalle: párrafos separados por "\n\n".
- datos_expuestos: una o dos oraciones.
- afectados: número entero o null.
- respuesta: lo que dijo o hizo la organización.
- fuentes: lista de objetos {tipo: oficial|regulador|prensa|otro, titulo: el titular real, medio, url, fecha: AAAA-MM-DD o null}, con la fuente oficial primero.
- organismos: lista de {nombre, rol, confirmado} con las instituciones que intervienen (ANCI, CMF, SERNAC, Fiscalía, PDI, tribunales, Cámara de Diputados, proveedores…). `rol` dice qué hizo: alertó, investiga, recibió el hecho esencial, ofició, etc.
- datos: lista de {dato, confirmado, nota}, un dato expuesto por elemento (RUT, correo, resultados de exámenes…). `nota` dice quién lo afirma.
- riesgo y riesgo_nota: déjalos vacíos; el sitio estima el riesgo con la lista de datos (src/riesgo.rs, criterios en /criterios). Llénalos solo si el cálculo no refleja el caso (por ejemplo, el RUT de empresas proveedoras no es un dato de personas), con una oración en riesgo_nota que explique por qué.
- sigla: solo si las iniciales automáticas del nombre no identifican a la organización (máximo 6 caracteres).
- Logos: si la organización no tiene logo en `static/logos/logos.tsv`, déjalo anotado para revisión. No bajes logos sin anotar fuente, licencia y autor.
- En organismos y datos, `confirmado` es true solo si lo afirma la propia institución u organización o consta en un documento oficial (comunicado, querella, hecho esencial, resolución). Si solo lo dicen la prensa o terceros, es false.
- notas: discrepancias y lo que no se sabe. Va solo para la revisión: no se publica.

### Actualización de un caso ya registrado

Un elemento con `"actualiza": true` agrega información a la ficha sin borrar la que ya tiene. Lleva:

- actualiza: true
- slug: el del caso registrado, sin cambiarlo.
- novedad: uno o dos párrafos, separados por "\n\n", que se agregan al final del detalle. Cuenta solo lo nuevo y fecha cada hecho ("El 19 de febrero de 2026, el SERNAC presentó…").
- fuentes: solo las nuevas que respaldan la novedad. Las ya registradas se conservan solas.
- organismos y datos: solo los nuevos o los que cambian. Para cambiar uno existente, usa el mismo nombre que figura en la lista.
- Cualquier otro campo (estado, afectados, respuesta, titulo, resumen, datos_expuestos, tipo, fecha) solo si cambia, con su valor nuevo. El resumen nuevo debe seguir describiendo el caso completo. No incluyas `detalle`.
- notas: igual que en un caso nuevo.

Un mismo caso va una sola vez en la respuesta: junta todas sus novedades del período en un solo elemento.
