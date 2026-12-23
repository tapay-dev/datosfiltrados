<p align="center">
  <a href="https://datosfiltrados.cl"><img src="static/marca/logo.svg" alt="datosfiltrados.cl" width="420"></a>
</p>

<p align="center">
  <strong>Registro público de filtraciones de datos y ciberataques en Chile.</strong><br>
  Cada caso con sus fuentes, los organismos involucrados, qué datos se expusieron y el riesgo estimado para las personas.<br>
  <strong>No publicamos datos filtrados.</strong>
</p>

<p align="center">
  <a href="https://datosfiltrados.cl">datosfiltrados.cl</a> ·
  <a href="https://datosfiltrados.cl/reportar">Reporta un caso</a> ·
  <a href="https://datosfiltrados.cl/criterios">Criterios</a> ·
  <a href="LICENSE">Licencia MIT</a>
</p>

![Portada de datosfiltrados.cl: tabla de casos con fecha, organización, datos expuestos y riesgo](docs/captura.png)

## Qué es

Cuando una empresa o un organismo público en Chile sufre una filtración, la información queda repartida entre comunicados, prensa y redes. datosfiltrados.cl la ordena en un solo lugar:

- **Casos con fuentes.** Cada caso enlaza al comunicado oficial, si existe, y a la prensa que lo informó. No se publican rumores sin fuente.
- **Estado del caso.** Confirmado, por confirmar o desmentido, según lo que diga la propia organización.
- **Datos expuestos y riesgo.** Qué datos se mencionan y una estimación del daño posible: muy alto, alto, medio o bajo. [Así se estima](https://datosfiltrados.cl/criterios#riesgo).
- **Qué hacer.** Pasos concretos según los datos expuestos, y dónde reclamar o denunciar.
- **Leyes y normas.** Quién fiscaliza, quién multa, cuánto son las multas y qué plazos tienen las organizaciones para reportar.
- **Reportes anónimos.** Cualquiera puede avisar de un caso. No se guarda la IP ni se usan cookies.

No es un registro oficial ni tiene relación con ninguna institución pública. Que una organización aparezca aquí no significa que haya infringido la ley.

## Contribuir

- **¿Conoces un caso que falta?** [Repórtalo en el sitio](https://datosfiltrados.cl/reportar) de forma anónima, o abre un *issue* con las fuentes públicas.
- **¿Un dato está mal?** Abre un *issue* con la fuente que lo corrige.
- **¿Código o diseño?** Los *pull requests* son bienvenidos. Antes de enviarlo, corre `cargo test` y `cargo clippy --all-targets`.

Nunca adjuntes datos filtrados ni enlaces a sitios de filtración, ni en *issues* ni en *pull requests*.

## Levantarlo en local

Hace falta [Rust](https://rustup.rs) estable y reciente (1.85 o más nuevo). Con `rustup update` quedas en la última versión.

```bash
cargo run
# http://127.0.0.1:8787
```

Al arrancar se crea `datos/datosfiltrados.db` y se aplican las migraciones de `migrations/`, que traen el esquema y todos los casos.

| Variable | Por defecto | Para qué |
| --- | --- | --- |
| `DATABASE_URL` | `sqlite://datos/datosfiltrados.db` | La base de datos |
| `DIRECCION` | `127.0.0.1:8787` | Dónde escucha el servidor |
| `SITIO_URL` | `https://datosfiltrados.cl` | Dirección pública para canónicas, Open Graph y sitemap |
| `RUST_LOG` | `datosfiltrados=info,tower_http=info` | Nivel de los registros |

## Producción con Docker

```bash
docker compose up -d --build
```

La imagen trae el binario, con las plantillas y las migraciones incluidas, y la carpeta `static/`.

- **Datos:** la base vive en el volumen `datos`, montado en `/app/datos`.
- **Actualizar:** al arrancar se aplican las migraciones nuevas, así que basta con `git pull` y volver a correr el mismo comando.
- **HTTPS:** el contenedor escucha en `127.0.0.1:8787`. Pon delante el proxy del servidor (nginx, Caddy…) con HTTPS.

Sin Compose:

```bash
docker build -t datosfiltrados .
docker run -d --name datosfiltrados -p 127.0.0.1:8787:8787 -v datosfiltrados:/app/datos datosfiltrados
```

La imagen no trae `sqlite3`. Para revisar la base, cópiala afuera:

```bash
docker compose cp web:/app/datos/datosfiltrados.db .
```

> **Privacidad de los reportes:** la aplicación no guarda IP, hora exacta ni datos del navegador en `/reportar`. Para que eso también sea cierto en producción, el proxy tampoco debe registrar IP en esa ruta. En nginx, por ejemplo, pon `access_log off;` en un `location = /reportar`.

## Cómo está hecho

Rust con [Axum](https://github.com/tokio-rs/axum), plantillas [Askama](https://github.com/askama-rs/askama) y SQLite con [sqlx](https://github.com/launchbadge/sqlx). El HTML se arma en el servidor y todo funciona sin JavaScript: la búsqueda, los filtros y las pestañas son enlaces y formularios. Lo único con JavaScript es `static/buscar.js`, que busca mientras se escribe en la portada y, si no corre, deja la búsqueda con Enter.

| Ruta | Qué hay |
| --- | --- |
| `src/main.rs` | Arranque, base de datos y servidor |
| `src/web.rs` | Las rutas: la tabla de casos con búsqueda y filtros (`/`, y `?org=` para los casos de una organización), cada caso (`/noticia/{slug}`), las páginas fijas, `/reportar`, `/robots.txt` y `/sitemap.xml` |
| `src/datos.rs` | Consultas |
| `src/riesgo.rs` | Riesgo estimado de cada caso según los datos expuestos |
| `src/seo.rs` | Títulos, descripciones, canónicas, Open Graph, JSON-LD y sitemap |
| `src/estadisticas.rs` | Casos por año y mes, organizaciones repetidas y más afectadas |
| `src/logos.rs`, `static/logos/` | Logos de organizaciones y organismos. `logos.tsv` anota la fuente y la licencia de cada uno |
| `src/sellos.rs` | Sellos con iniciales para las organizaciones sin logo |
| `src/formato.rs` | Fechas y cifras en español de Chile |
| `templates/` | HTML |
| `static/estilo.css` | El diseño, a dos tintas (negro y magenta). Las animaciones respetan `prefers-reduced-motion` |
| `static/fuentes/` | League Gothic, Literata y Public Sans, servidas desde el propio sitio (sin Google Fonts) |
| `static/marca/` | Isotipo, logotipo e imagen para compartir |
| `migrations/` | Esquema y casos |
| `DESIGN.md`, `PRODUCT.md` | Decisiones de diseño y de producto |

## Agregar un caso

Crea una migración nueva en `migrations/` con el número siguiente. Debe tener un `INSERT` en `noticias` y al menos uno en `fuentes`. No modifiques una migración ya aplicada: corrige con otra.

- Solo casos ya públicos y con una fuente que nombre a la organización.
- Si solo lo dice la prensa o un grupo criminal, pon `estado = 'por_confirmar'`. Si la organización lo niega, pon `'desmentido'`.
- Pon primero el comunicado oficial (`tipo = 'oficial'`, `orden = 0`), si existe.
- No publiques datos filtrados ni enlaces a sitios de filtración.

### Búsqueda periódica de casos

`scripts/buscar_mes.py` busca los casos del mes con un agente de IA que tenga búsqueda web.

- **Qué le pasa:** el prompt de [jobs/buscar-mes.md](jobs/buscar-mes.md), junto con los casos ya registrados para que no los repita.
- **Qué agente:** cualquier comando que lea el prompt por la entrada estándar y responda por la salida estándar. Se configura en la variable `BUSCADOR` o en `jobs/buscador.local` (una línea, fuera de git).
- **Permisos:** dale solo búsqueda y lectura web.

```bash
python3 scripts/buscar_mes.py                       # mes actual (y el anterior los primeros 7 días)
python3 scripts/buscar_mes.py 2026-11               # un mes concreto
python3 scripts/buscar_mes.py --solo-prompt 2026-11 # ver el prompt sin ejecutar
```

Para publicar lo que encuentre:

1. Revisa el resultado, que queda en `datos/pendientes/AAAA-MM.json` junto con un borrador `AAAA-MM.sql`.
   - Cada ejecución se combina con la anterior.
   - Las novedades de un caso ya registrado vienen marcadas con `"actualiza": true`. Agregan un párrafo al final del detalle y suman fuentes, organismos y datos sin borrar los que ya tiene.
2. **Abre cada fuente**, corrige y borra lo que no se sostenga. Nada se publica solo.
3. Corre `python3 scripts/aprobar.py AAAA-MM`: crea la migración siguiente en `migrations/` y archiva los pendientes.
4. Vuelve a desplegar, o reinicia el servidor en local, para aplicarla.

Sin revisión humana: `python3 scripts/publicar_pendientes.py` aprueba de una vez todos los pendientes que pasan la validación. Antes arregla lo que no cambia el contenido (un riesgo fuera de la lista, una sigla larga), y lo que no valida queda pendiente. En datosfiltrados.cl corre todos los días después de la búsqueda.

En `jobs/` están las unidades de systemd para ejecutar la búsqueda todos los días a las 15:00. Antes de instalarlas, ajusta `WorkingDirectory` en el `.service`.

```bash
cp jobs/datosfiltrados-buscar.service jobs/datosfiltrados-buscar.timer ~/.config/systemd/user/
systemctl --user daemon-reload && systemctl --user enable --now datosfiltrados-buscar.timer
```

### Reportes de lectores

Los reportes de `/reportar` llegan a la tabla `reportes`. Cada uno guarda solo el texto, un contacto opcional y el día en que llegó.

```bash
sqlite3 datos/datosfiltrados.db "SELECT id, recibido, que_paso, contacto FROM reportes WHERE estado = 'pendiente'"
sqlite3 datos/datosfiltrados.db "UPDATE reportes SET estado = 'descartado' WHERE id = 1"
```

Un reporte nunca se publica tal cual. Si se encuentran fuentes que nombran a la organización, se crea el caso con esas fuentes y el reporte pasa a `publicado`.

## Créditos

La idea viene de [brechas.es](https://brechas.es), creado por [midudev](https://midu.dev). ¡Gracias por abrir el camino! El código, los textos y el diseño de este proyecto son propios. Hay más detalle en [docs/REFERENCIA.md](docs/REFERENCIA.md).

## Licencia

El código es [MIT](LICENSE). La licencia no cubre:

- los logos, que son marcas de sus dueños y se usan solo para identificar a cada organización;
- las fuentes tipográficas, que tienen su propia licencia (SIL Open Font License);
- los textos de cada caso, que citan a sus fuentes.
