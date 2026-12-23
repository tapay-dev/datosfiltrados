-- Riesgo estimado y sello de cada organización.
--
-- El riesgo lo calcula el sitio a partir de los datos expuestos (src/riesgo.rs).
-- `riesgo` solo se llena cuando el cálculo no refleja el caso, y `riesgo_nota`
-- explica en una oración por qué se fijó a mano. Es una estimación editorial,
-- no una valoración oficial: los criterios están en /criterios.
ALTER TABLE noticias ADD COLUMN riesgo TEXT CHECK (riesgo IS NULL OR riesgo IN ('muy_alto', 'alto', 'medio', 'bajo'));
ALTER TABLE noticias ADD COLUMN riesgo_nota TEXT CHECK (riesgo_nota IS NULL OR riesgo IS NOT NULL);

-- Sigla del sello de la organización, solo cuando las iniciales automáticas no la identifican.
-- No usamos logos: el sello es propio y no sugiere relación con la organización.
ALTER TABLE noticias ADD COLUMN sigla TEXT CHECK (sigla IS NULL OR length(sigla) BETWEEN 1 AND 6);

UPDATE noticias SET riesgo = 'bajo',
  riesgo_nota = 'Se usaron credenciales de la empresa para alterar pagos; no se informa exposición de datos de personas.'
WHERE slug = 'kfc-chile-2026-11-23';

UPDATE noticias SET riesgo = 'bajo',
  riesgo_nota = 'Lo expuesto es información interna del banco y RUT de proveedores; el banco dice que no se afectaron datos de clientes.'
WHERE slug = 'bci-2026-04-21';

UPDATE noticias SET riesgo = 'medio',
  riesgo_nota = 'Un estudio de abogados guarda información de sus clientes, aunque no se ha detallado qué datos personales incluía lo sustraído.'
WHERE slug = 'grupo-defensa-2026-05-14';

UPDATE noticias SET sigla = 'AA' WHERE slug = 'anglo-american-los-bronces-2026-12-22';
UPDATE noticias SET sigla = 'MINREL' WHERE slug = 'cancilleria-2026-11-10';
UPDATE noticias SET sigla = 'HCUCH' WHERE slug IN ('hospital-clinico-uchile-2026-11-14', 'hospital-clinico-uchile-2026-09-30');
UPDATE noticias SET sigla = 'VAR' WHERE slug = 'operacion-rutify-2026-09-02';
UPDATE noticias SET sigla = 'SERMIG' WHERE slug = 'sermig-2026-08-18';
UPDATE noticias SET sigla = 'TEL' WHERE slug = 'telecomunicaciones-2026-08-08';
UPDATE noticias SET sigla = 'PJUD' WHERE slug = 'poder-judicial-2026-05-28';
UPDATE noticias SET sigla = 'GD' WHERE slug = 'grupo-defensa-2026-05-14';
UPDATE noticias SET sigla = 'SSAS' WHERE slug = 'ss-araucania-sur-2026-05-05';
UPDATE noticias SET sigla = 'BE' WHERE slug IN ('bancoestado-2026-05-02', 'bancoestado-2024-09-04');
UPDATE noticias SET sigla = 'SGD' WHERE slug = 'claveunica-gobierno-digital-2026-05-01';
UPDATE noticias SET sigla = 'GORE' WHERE slug = 'gore-araucania-2026-03-17';
UPDATE noticias SET sigla = 'SRCEI' WHERE slug = 'registro-civil-2025-12-19';
UPDATE noticias SET sigla = 'SPD' WHERE slug = 'spd-ministerio-seguridad-2025-09-25';
UPDATE noticias SET sigla = 'MC' WHERE slug = 'municipalidad-concepcion-2025-05-08';
UPDATE noticias SET sigla = 'UCC' WHERE slug = 'uc-christus-2025-03-06';
UPDATE noticias SET sigla = 'DPP' WHERE slug = 'defensoria-penal-publica-2024-11-28';
