# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Público general informado en Chile, sin un grupo dominante: personas que se enteraron de una filtración y quieren saber si les afecta y qué hacer, periodistas e investigadores que necesitan fechas, cifras y fuentes para citar, y profesionales de TI, seguridad o legal que siguen incidentes y normativa.

## Product Purpose
datosfiltrados.cl es un registro público de filtraciones de datos y ciberataques que afectan a organizaciones en Chile. Cada caso reúne qué pasó, qué datos pudieron quedar expuestos, qué organismos intervinieron, qué dijo la organización y las fuentes. Además explica quién fiscaliza, quién multa, los plazos de reporte y los montos de las sanciones (/leyes-y-normas), y resume los casos por año, mes, sector y organización (/estadisticas). Tiene éxito cuando alguien entiende un caso y sus consecuencias en pocos minutos, con fuentes que puede verificar.

## Positioning
Es un registro chileno en español con un criterio de confirmación explícito. Un dato o un organismo cuenta como "confirmado" solo si lo afirma la propia institución o un documento oficial (comunicado, querella, hecho esencial, resolución). Lo que viene solo de prensa o de terceros se marca como "no confirmado" o "supuesto". **No publica datos filtrados.** La idea está inspirada en brechas.es de midudev, y el footer lo reconoce.

## Operating Context
- Se lee sobre todo desde buscadores y enlaces compartidos, después de que una noticia se hace pública.
- Hay un job mensual que busca casos nuevos, y una persona los revisa y los aprueba como migración SQL.
- El proyecto es de código abierto en un repo público de GitHub.

## Capabilities and Constraints
- Stack: Rust (Axum, Askama, SQLite). El HTML se renderiza en el servidor, con CSS en static/estilo.css. Todo funciona sin JavaScript; el único script, static/buscar.js, busca mientras se escribe en la portada (mejora progresiva).
- Rutas: `/`, `/noticia/{slug}`, `/leyes-y-normas`, `/estadisticas`.
- Los datos llegan por migraciones SQL.
- Organizaciones y organismos se muestran con su logo real (decisión del dueño, 2026-12-23), solo para identificarlos: el sitio no es oficial ni tiene relación con ellos, y lo dice en el pie y en /criterios. Cada logo es una copia local con su fuente, licencia y autor en `static/logos/logos.tsv`. Sin logo, se usa un sello de iniciales propio.
- Sin rastreadores ni recursos de terceros (fuentes, CDNs) que filtren visitas.
- Abierto: el dominio datosfiltrados.cl está elegido pero no confirmado como registrado. La licencia del repo está por decidir.

## Brand Commitments
- Nombre: datosfiltrados.cl.
- Frase: "No publicamos datos filtrados".
- Tono: un medio digital con carácter, editorial y con presencia, sin sensacionalismo y sin estética de "hacker".
- Crédito a midudev en el footer.

## Evidence on Hand
40 casos (2024–2026) con fuentes verificadas, en migrations/0002–0006. Contenido legal verificado en templates/leyes_y_normas.html. No hay testimonios, métricas de audiencia ni prensa sobre el sitio, y no se deben inventar.

## Product Principles
1. Verificable antes que llamativo: cada afirmación lleva su fuente y su estado de confirmación.
2. Distinguir siempre lo confirmado de lo supuesto.
3. Útil para quien fue afectado: qué pasó, qué datos y qué hacer.
4. No amplificar el daño: nada de datos filtrados ni de morbo.
5. Independiente y transparente: no se presenta como un sitio oficial.

## Accessibility & Inclusion
Público general, incluidas personas mayores. El texto debe ser legible y con buen contraste, en modo claro y oscuro. Las animaciones deben respetar prefers-reduced-motion. Ninguna información puede depender solo del color.
