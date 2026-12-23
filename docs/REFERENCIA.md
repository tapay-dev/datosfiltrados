# Referencia: brechas.es

datosfiltrados.cl toma la **idea** de brechas.es: un registro público de brechas de datos donde cada caso cita sus fuentes. El código, los textos y el diseño de datosfiltrados.cl son propios. No se copió nada del proyecto original. El pie de página de datosfiltrados.cl reconoce la idea a midudev.

- Sitio: https://brechas.es
- Código: https://github.com/midudev/brechas.es (licencia MIT; los logos tienen licencia propia)
- Autor: midudev
- Versión revisada: commit `f64d5ddd492d7163c550af28ec57f9bf324abdea` (22-dic-2026)
- Stack del original: Astro sobre Cloudflare Workers, con D1 (SQLite), KV y Durable Objects.

## Qué tiene brechas.es y qué tomamos

| En brechas.es | En datosfiltrados.cl |
|---|---|
| Lista de brechas y ficha de cada una con fuentes | **Sí**: es el MVP |
| Buscador | **Sí**, básico, en el servidor |
| Aviso legal: no es un registro oficial | **Sí**, en el pie de página |
| Sanciones (resoluciones de la AEPD con monto y monto pagado) | No por ahora. En Chile no hay un equivalente público hasta que opere la Agencia de Protección de Datos (Ley 21.719, postergada al 15-oct-2027 según la Ley 21.855) |
| Estadísticas de los informes mensuales de la AEPD | No. La ANCI no publica una serie equivalente |
| Fichas de empresas y proveedores, plazos | No |
| Riesgo estimado por ficha | No por ahora |
| Guías por tipo de dato filtrado | No por ahora |
| "Mis empresas" (en el navegador), RSS, CSV/JSON, servidor MCP | No por ahora |
| Formulario de avisos cifrado | No |

## Fuentes en Chile

- **ANCI / CSIRT**: su API pública (`https://csirt.gob.cl/api/v1/`, licencia CC BY-SA 4.0) solo trae noticias, eventos, documentos y alertas. En las alertas, `affected_entities` es la marca suplantada en un phishing, no una víctima. Las investigaciones anonimizan a los afectados. **No sirve para saber qué organizaciones sufrieron brechas.**
- Lo que sirve: comunicados de las organizaciones, prensa, SERNAC (procedimientos colectivos y demandas) y CMF (incidentes operacionales en bancos).
