---
name: datosfiltrados.cl
description: Registro público de filtraciones de datos en Chile, impreso como semanario a dos tintas. No publicamos datos filtrados.
colors:
  tinta: "#111111"
  magenta: "#cf0072"
  papel: "#f4f4f1"
  tinta-media: "#595955"
  sobre-magenta: "#ffffff"
typography:
  display:
    fontFamily: "League Gothic, Arial Narrow, sans-serif"
    fontSize: "clamp(2.75rem, 6.5vw, 5.75rem)"
    fontWeight: 400
    lineHeight: 0.8
    letterSpacing: "0.005em"
  headline:
    fontFamily: "League Gothic, Arial Narrow, sans-serif"
    fontSize: "clamp(2.5rem, 6.2vw, 6rem)"
    fontWeight: 400
    lineHeight: 0.9
  headline-lead:
    fontFamily: "League Gothic, Arial Narrow, sans-serif"
    fontSize: "clamp(2.75rem, 5.4vw, 5.25rem)"
    fontWeight: 400
    lineHeight: 0.88
  title:
    fontFamily: "League Gothic, Arial Narrow, sans-serif"
    fontSize: "clamp(1.9rem, 3vw, 2.4rem)"
    fontWeight: 400
    lineHeight: 1
  title-breve:
    fontFamily: "League Gothic, Arial Narrow, sans-serif"
    fontSize: "clamp(1.6rem, 2.3vw, 2.1rem)"
    fontWeight: 400
    lineHeight: 0.98
  cifra:
    fontFamily: "League Gothic, Arial Narrow, sans-serif"
    fontSize: "clamp(1.9rem, 3.2vw, 2.75rem)"
    fontWeight: 400
    lineHeight: 1
    fontFeature: "tnum"
  body:
    fontFamily: "Literata, Georgia, serif"
    fontSize: "1.0625rem"
    fontWeight: 400
    lineHeight: 1.65
  bajada:
    fontFamily: "Literata, Georgia, serif"
    fontSize: "clamp(1.15rem, 1.8vw, 1.4rem)"
    fontWeight: 400
    lineHeight: 1.5
  ficha:
    fontFamily: "Public Sans, system-ui, sans-serif"
    fontSize: "0.92rem"
    fontWeight: 400
    lineHeight: 1.5
  ficha-fuerte:
    fontFamily: "Public Sans, system-ui, sans-serif"
    fontSize: "1.02rem"
    fontWeight: 700
    lineHeight: 1.35
  label:
    fontFamily: "Public Sans, system-ui, sans-serif"
    fontSize: "0.78rem"
    fontWeight: 700
    lineHeight: 1.4
    letterSpacing: "0.08em"
  label-marca:
    fontFamily: "Public Sans, system-ui, sans-serif"
    fontSize: "0.7rem"
    fontWeight: 700
    lineHeight: 1.3
    letterSpacing: "0.08em"
rounded:
  none: "0px"
  barra: "4px"
  sello: "50%"
spacing:
  medianil: "2.5rem"
  bloque: "1.5rem"
  seccion: "3rem"
  margen-pagina: "clamp(1.25rem, 4vw, 4rem)"
  ancho: "78rem"
  columna: "42rem"
components:
  buscador:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.ficha}"
    rounded: "{rounded.none}"
    padding: "0.75rem 0.9rem"
  buscador-boton:
    backgroundColor: "{colors.magenta}"
    textColor: "{colors.sobre-magenta}"
    rounded: "{rounded.none}"
    padding: "0 1.1rem"
    height: "2.9rem"
  marca-confirmado:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.papel}"
    typography: "{typography.label-marca}"
    rounded: "{rounded.none}"
    padding: "0.1rem 0.45rem"
  marca-supuesto:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.label-marca}"
    rounded: "{rounded.none}"
    padding: "0.1rem 0.45rem"
  marca-desmentido:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.label-marca}"
    rounded: "{rounded.none}"
    padding: "0.1rem 0.45rem"
  sello-confirmado:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.papel}"
    rounded: "{rounded.sello}"
    size: "3.4rem"
  sello-no-confirmado:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    rounded: "{rounded.sello}"
    size: "3.4rem"
  censura:
    backgroundColor: "{colors.tinta}"
    rounded: "{rounded.none}"
    height: "0.95em"
  barra:
    backgroundColor: "{colors.tinta}"
    rounded: "{rounded.barra}"
    height: "14px"
  barra-hover:
    backgroundColor: "{colors.magenta}"
---

# Design System: datosfiltrados.cl

## Overview

**Creative North Star: "El semanario a dos tintas"**

Cada filtración se lee como un reportaje de semanario chileno impreso en dos tintas sobre papel de diario: tinta negra y un solo directo magenta. El sistema toma sus materiales de la imprenta, no de la pantalla: filetes negros de grosor fijo en vez de tarjetas, titulares en gótica condensada en mayúsculas, lectura en una serif de libro y una ficha técnica en grotesca para cifras, fechas y controles. La densidad es la de una página de diario: columnas, divisores de 1px y titulares que cambian de tamaño según la gravedad del caso, no una grilla de tarjetas iguales.

El estado de cada afirmación (confirmado, supuesto, desmentido) es una marca física, no un color: tinta llena, trazo discontinuo o tachado. Los organismos se identifican con sellos de iniciales propios y los datos expuestos se representan con una barra de censura que reemplaza al dato. El sitio rechaza dos referencias de forma explícita: la portada de tarjetas iguales con acento rojo de "último minuto" y el disfraz de terminal hacker.

El movimiento es escaso y firmado: un solo momento por página, siempre partiendo de contenido ya visible, y todo dentro de `prefers-reduced-motion: no-preference`. En portada el titular entra con el registro de imprenta corrido (sombra magenta desplazada) y se asienta; en el detalle la barra de censura se imprime sobre cada dato; en leyes un reloj magenta recorre el riel de plazos y enciende cada hito; en estadísticas las barras se entintan desde la base. Con movimiento reducido se muestra directamente el estado final. Curva única de salida (`cubic-bezier(0.16, 1, 0.3, 1)`).

**Key Characteristics:**
- Dos tintas: negro y magenta sobre papel gris claro. Solo modo claro: no hay tema oscuro.
- Estado como marca (llena / discontinua / tachada), nunca solo como color.
- Filetes de imprenta en tres grosores fijos: 6px, 3px y 1px.
- Gótica condensada en mayúsculas para titulares y cifras; Literata para leer; Public Sans para ficha y controles.
- Logos reales de organizaciones y organismos, cada uno en una caja blanca del tamaño del sello. Sin logo, sello de iniciales propio: redondo para organismos, cuadrado para organizaciones afectadas.
- Isotipo propio: un bloque de documento negro con una línea de censura magenta que se escapa por el borde derecho.
- Un momento de movimiento por página, desde contenido visible.
- Sin recursos de terceros: fuentes auto-hospedadas (OFL), íconos propios en un sprite SVG. JavaScript solo como mejora: `static/buscar.js` busca al escribir en la portada; sin él, todo sigue andando.

**The One Signed Moment Rule.** Cada página tiene un solo momento de movimiento, y siempre parte de contenido visible: nada entra desde opacidad cero ni desde un recorte que lo oculte (por eso se descartó el barrido con clip-path del titular). El resto del movimiento es feedback de hover de 200 a 260ms.

## Colors

Dos tintas de imprenta sobre papel de diario: un negro casi puro y un directo magenta, con una trama del negro para lo secundario.

### Primary
- **Directo Magenta** (`magenta`): la segunda tinta. Va en la palabra "filtrados" del logotipo, el subrayado de enlaces y del menú activo, el contorno de foco (3px), los números de fuentes y de conteo, los rótulos de recuadro, el plazo de la ANCI y el reloj del riel, el "Sí" de las tablas legales y el corazón del pie. Su único uso como superficie de control es el buscador.

### Neutral
- **Tinta de Imprenta** (`tinta`): todo el texto, todos los filetes, la marca y el sello confirmados, la barra de censura y las barras de los gráficos.
- **Tinta en Trama** (`tinta-media`): la tinta negra tramada. Solo para datos secundarios: etiquetas de cifras, notas de norma, medio de la fuente, rol del organismo, placeholder, titulares de casos desmentidos y el agradecimiento del pie. Nunca para texto principal ni para filetes.
- **Papel de Diario** (`papel`): el fondo único. No hay superficies elevadas ni paneles de otro tono.
- **Sobre Magenta** (`sobre-magenta`): texto e ícono dentro del botón del buscador y de la selección de texto.

### Named Rules
**The Two Inks Rule.** Solo existen la tinta y el directo magenta. Las variaciones son tramas de esas dos tintas, no colores nuevos: la tinta en trama para lo secundario, la tinta al 18% para los divisores internos de los gráficos y el magenta al 9% para destacar la fila de la ley que rige en 2027. Nunca se agrega un tercer tono, ni un rojo de alerta, ni grises de relleno.

**The Mark-Not-Color Rule.** Ningún estado depende del color. Confirmado es tinta llena, supuesto o por confirmar es trazo discontinuo y desmentido es tachado, y cada marca lleva además su palabra escrita.

**The Single Control Rule.** El buscador es el único control en magenta (borde de 3px y botón lleno). Los demás enlaces y controles son tinta y muestran el magenta solo como subrayado o color al hover.

## Typography

**Display Font:** League Gothic (con Arial Narrow, sans-serif)
**Body Font:** Literata, con cursiva (con Georgia, serif)
**Label/Mono Font:** Public Sans (con system-ui, sans-serif)

**Character:** Una gótica condensada de cartel de diario, siempre en mayúsculas, contra una serif de libro hecha para leer en pantalla; la grotesca institucional pone la voz neutra de la ficha técnica. Public Sans reemplazó a Atkinson Hyperlegible porque su cero tachado hacía ver técnicas las fechas.

### Hierarchy
- **Display** (400, clamp(2.5rem, 5vw, 4.5rem), 0.8): solo el logotipo de la mancheta, en mayúsculas, precedido del isotipo a 0.7em; en el pie baja a 2.4rem.
- **Headline** (400, clamp(2.5rem, 6.2vw, 6rem), 0.9): titular de cada página, mayúsculas, `text-wrap: balance`. En portada el caso principal usa la variante `headline-lead` (hasta 5.25rem, 0.88); en estadísticas llega a 5rem; el titular destacado de plazos en leyes, hasta 3.6rem.
- **Title** (400, clamp(1.9rem, 3vw, 2.4rem), 1): encabezados de sección del cuerpo, siempre bajo un filete de 3px. Los titulares de casos breves y del archivo usan `title-breve` (hasta 2.1rem, 0.98); un caso mayor sube a 3rem y un desmentido baja a 1.35rem en tinta en trama.
- **Cifra** (400, clamp(1.9rem, 3.2vw, 2.75rem), 1, cifras tabulares): los números de la ficha y las cifras secundarias (2.4rem). La gótica también numera las fuentes y los conteos, en magenta.
- **Body** (400, 1.0625rem, 1.65): lectura en Literata. Columna de 42rem; resúmenes a 60-65ch. La bajada del detalle va en cursiva (`bajada`); en portada, la bajada del caso principal va en redonda a 1.2rem.
- **Ficha** (400 a 0.92rem/1.5; 700 a 1.02rem/1.35 para nombres): Public Sans para tablas, notas, nombres de organización, datos y controles.
- **Label** (700, 0.78rem, 0.08em, mayúsculas): la línea de meta (fecha, sector, tipo) y las etiquetas de cifras. Las marcas de estado usan `label-marca` (0.7rem).

### Named Rules
**The Three Voices Rule.** La gótica habla en titulares y cifras; Literata, en el texto que se lee; Public Sans, en la ficha, la meta y los controles. Ninguna voz invade el rol de otra: no hay párrafos en gótica ni titulares en grotesca.

**The Tabular Figures Rule.** Toda fecha, conteo y cifra que se compara lleva cifras tabulares (`font-variant-numeric: tabular-nums`).

## Layout

Contenedor de 78rem centrado con margen lateral `clamp(1.25rem, 4vw, 4rem)`; columna de lectura de 42rem. El medianil entre columnas es 2.5rem en todo el sitio; las secciones del cuerpo se separan por 3rem y los bloques por 1.5rem.

- **Mancheta:** grilla de tres columnas (logotipo, lema, menú) alineada a la base, cerrada por un filete de 6px; bajo 72rem el lema pasa a una segunda línea y bajo 56rem todo se apila en una columna.
- **Portada:** un registro, no una revista. Titular corto, entradilla y contadores (casos, organizaciones, actualizado); el buscador magenta y una fila de selectores (año, riesgo, sector, estado, orden, «con más de un caso») que filtran en el servidor con GET; luego la tabla Fecha · Organización · Datos expuestos · Riesgo, con la fila entera como enlace. Bajo 44rem cada fila es una ficha de tres líneas: fecha y riesgo, organización, datos.
- **Portada:** grilla 7/5. A la izquierda el caso más reciente con titular gótico grande y ficha de cuatro cifras, separado por un filete vertical de 1px; a la derecha el buscador, tres casos breves y el enlace a la guía legal. Bajo 60rem se apila y el filete pasa a ser horizontal.
- **Archivo:** filas flexibles de hasta tres casos (`flex: 1 1 18rem`) que reparten el ancho sin huecos.
- **Detalle:** columna de lectura más un índice lateral pegajoso de 12 a 16rem ("En este caso") con conteos; el índice desaparece bajo 60rem.
- **Leyes:** riel de plazos a escala logarítmica de tiempo real (máx. 62rem), con hitos alternados arriba y abajo; se oculta bajo 52rem y la línea de tiempo en lista lo reemplaza. Tablas con scroll horizontal propio.
- **Puntos de quiebre observados:** 34rem, 44rem, 52rem, 56rem y 60rem.

**The Urgency Scales Composition Rule.** La gravedad cambia la composición, no el color. Un caso confirmado masivo (1.000 afectados o más) o de tipo filtración o ransomware abre su propia fila con titular mayor, filete superior de 3px y resumen en columna 7/5. Un desmentido se reduce a una línea en tinta en trama, sin resumen.

## Elevation & Depth

El sistema es plano: no hay elevación, sombras de profundidad ni capas tonales. La jerarquía la dan los filetes de imprenta y la escala tipográfica. Las únicas sombras del código cumplen otra función: el doble anillo de foco del buscador (`0 0 0 3px papel, 0 0 0 6px magenta`), el anillo interior del sello confirmado (`inset 0 0 0 3px tinta, inset 0 0 0 4.5px papel`) y la sombra de registro corrido, que solo existe durante la animación de entrada del titular de portada y termina en cero.

**The Filete Rule.** Tres grosores, siempre en tinta: 6px para la mancheta, el pie, el archivo de portada y el destacado de plazos; 3px para la ficha de cifras, los encabezados de sección, el índice lateral, los recuadros y la cabecera de tablas; 1px para los divisores entre filas y columnas. Un filete de otro grosor es un error.

## Shapes

Esquinas rectas en todo: cajas, campos, botones, marcas y barras de censura. La forma circular está reservada para el sello de organismo y el reloj del riel; los gráficos de barras redondean solo el extremo derecho (4px). Los límites se marcan con filetes horizontales, no con cajas cerradas; las únicas cajas con borde completo son el buscador (3px magenta) y las marcas de estado. Los íconos son propios, de trazo 1.75 en un viewBox de 24 y sin relleno.

## Components

### Buscador (el único control en color)
- **Forma:** esquinas rectas, borde de 3px en magenta, fondo papel.
- **Campo:** Public Sans 1.05rem, placeholder en tinta en trama ("Organización, sector o dato"), sin contorno propio.
- **Botón:** magenta lleno con texto sobre-magenta en Public Sans 700, ícono de lupa, altura mínima de 2.9rem. Al hover sube el brillo (`brightness(1.08)`).
- **Foco:** al enfocar el campo, todo el buscador recibe el doble anillo papel y magenta (3px + 3px).

### Enlaces y titulares enlazados
- **Enlace de texto:** hereda el color, subrayado magenta de 2px con 0.2em de separación; al hover el texto pasa a magenta.
- **Titular enlazado:** sin subrayado en reposo; al hover crece de izquierda a derecha un subrayado magenta de 3px (260ms, curva de salida).
- **"Leer el caso completo":** Public Sans 700 con flecha propia que avanza 4px al hover.
- **Foco global:** contorno magenta de 3px con 3px de separación.

### Navigation
- **Mancheta:** logotipo gótico enorme "DATOS·FILTRADOS·.CL" con "filtrados" en magenta, lema "No publicamos datos filtrados." en Public Sans 700 mayúsculas con bajada en tinta en trama, y menú en Public Sans 700 a 1rem.
- **Menú:** subrayado transparente de 3px que se tiñe de magenta al hover (200ms); la página activa lo deja fijo en magenta.
- **Móvil:** la mancheta se apila y el menú se envuelve en varias líneas.

### Marcas de estado
- **Estilo:** Public Sans 700 0.7rem en mayúsculas, espaciado 0.08em, esquinas rectas.
- **Confirmado:** tinta llena con texto papel y borde de 2px.
- **Supuesto / por confirmar:** fondo papel con borde discontinuo de 2px.
- **Desmentido:** borde de 1px y texto tachado (2px).
- En listados de casos solo se muestra la marca cuando el estado no es confirmado; en la ficha del caso principal y en el detalle se muestra siempre.

### Sellos de organismo
Sello circular de iniciales en gótica (3.4rem; 2.7rem en tablas), generado por código: la sigla entre paréntesis, la sigla inicial o las iniciales de hasta tres palabras con contenido. Confirmado: tinta llena con doble anillo interior. No confirmado: anillo discontinuo sin relleno. Las siglas largas (más de cuatro letras) bajan de cuerpo. Junto al sello va la función del organismo (investiga, fiscaliza, recibe o da aviso, apoya, sanciona) con su ícono propio en Public Sans 700 mayúsculas.

### Sello de organización
Cuadrado de tinta llena (2.6rem) con la sigla en gótica papel: la columna `sigla` de la ficha si existe, si no las iniciales calculadas. Cuadrado para no confundirse con el sello redondo de organismo. Más de tres letras bajan a 0.88rem.

### Medidor de riesgo
Cuatro cuadros de 0.65rem con filete de 1.5px, separados 2px, seguidos de la palabra del nivel en Public Sans 700 mayúsculas. Muy alto: cuatro cuadros y palabra en magenta. Alto, medio, bajo: tres, dos y un cuadro llenos en tinta. Sin detalle: cuadros discontinuos en tinta en trama. No aplica (desmentido): cuadros al 30%. Nunca solo color: siempre la cantidad de cuadros y la palabra; «provisional» va debajo cuando el nivel es medio por falta de detalle.

**The Identity Box Rule** (reemplaza a The Own Seal Rule desde 2026-12-23). Cada organización u organismo se identifica con su logo real, dentro de una caja blanca de 2.6rem (3.4rem en la lista de organismos) con filete del 22%, para que logos de colores distintos no rompan el ritmo de la tabla. El logo nunca va más grande que la caja ni en la mancheta, y siempre va junto al aviso de que el sitio no es oficial. Sin logo en el manifiesto, se usa el sello de iniciales.

### Barra de censura (dato expuesto)
Cada tipo de dato expuesto se nombra en Public Sans 700 y lo sigue una barra de tinta de 0.95em de alto y largo variable que reemplaza al dato. Si el dato es solo supuesto, la barra es un tramado diagonal de tinta con contorno discontinuo de 2px, siempre acompañado de la marca "Supuesto, no confirmado". Su momento de movimiento es imprimirse de izquierda a derecha (620ms, escalonado 90ms).

**The Censorship Bar Rule.** Se nombra el tipo de información, nunca la información misma. La barra es la censura, y su tramado es codificación de estado, no decoración.

### Ficha de cifras
Lista de definición bajo un filete de 3px: etiqueta en `label` con tinta en trama y valor en gótica `cifra`. Dos columnas en móvil y cuatro de ancho propio desde 60rem. Si no hay cifra pública, el valor se escribe en Public Sans 700 ("Sin cifra pública") en vez de inventar un número.

### Recuadros, índices y tablas
- **Recuadro:** entre un filete superior de 3px y uno inferior de 1px, con un rótulo en gótica magenta ("Lo más importante", "En resumen") como título del recuadro.
- **Fuentes:** lista numerada con la cifra en gótica magenta, filetes de 1px entre filas y el medio en tinta en trama.
- **Tablas:** Public Sans 0.92rem, cabecera en mayúsculas sobre filete de 3px, filas separadas por 1px.

### Gráficos de barras
Barras de tinta de 14px con el extremo derecho redondeado (4px) y valor tabular en Public Sans 700 al lado. Al pasar sobre una fila, la barra se vuelve magenta y la etiqueta se subraya en magenta. El largo puede usar escala de raíz cuadrada, y una nota lo declara. Su momento de movimiento es entintarse desde la base (700ms, escalonado 40ms).

### Riel de plazos
Línea de tinta de 3px con hitos verticales de 3px ubicados por tiempo real en escala logarítmica, con plazo en gótica y organismo en Public Sans. El plazo de la ANCI usa hito de 5px y cifra en magenta. Un reloj magenta recorre el riel en 2.6s y cada hito se enciende al pasar.

## Do's and Don'ts

### Do:
- **Do** usar solo tinta y magenta sobre papel; para lo secundario, la tinta en trama; para matices, tramas de esas mismas tintas (18% de tinta, 9% de magenta).
- **Do** codificar cada estado con su forma (lleno, discontinuo, tachado) y su palabra, en marcas, sellos y barras de censura.
- **Do** separar con filetes de 6px, 3px o 1px, y nada más.
- **Do** poner titulares y cifras en League Gothic mayúscula, la lectura en Literata y la ficha y los controles en Public Sans, con cifras tabulares en fechas y conteos.
- **Do** dar a cada página un solo momento de movimiento, que parta de contenido visible, dentro de `prefers-reduced-motion: no-preference`, con la curva `cubic-bezier(0.16, 1, 0.3, 1)`.
- **Do** escalar la composición según la gravedad del caso en vez de usar un color de alerta.
- **Do** auto-hospedar fuentes e íconos (sprite SVG propio, trazo 1.75, sin relleno).

### Don't:
- **Don't** agregar un logo sin su fila en `static/logos/logos.tsv` (fuente, licencia, autor), ni mostrarlo fuera de su caja.
- **Don't** mostrar el dato filtrado en sí; nombra su tipo y tápalo con la barra de censura.
- **Don't** pintar en magenta otro control que no sea el buscador.
- **Don't** agregar un tercer color, un rojo de "último minuto" ni grises de relleno.
- **Don't** armar portadas de tarjetas iguales ni vestir el sitio de terminal hacker (fondos negros con verde, tipografía monoespaciada de consola).
- **Don't** usar sombras de elevación, tarjetas con esquinas redondeadas ni paneles de otro tono; las únicas sombras son los anillos de foco y de sello.
- **Don't** animar desde contenido oculto (opacidad cero, clip-path que tapa el titular) ni sumar un segundo momento de movimiento por página.
- **Don't** cargar fuentes, scripts ni imágenes de terceros.
