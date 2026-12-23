-- Casos iniciales recopilados el 22-dic-2026 a partir de prensa y comunicados.
-- PENDIENTE: antes de publicar, abrir cada fuente y confirmar fechas, cifras y redacción.

INSERT INTO noticias (slug, organizacion, sector, fecha, fecha_incidente, tipo, estado, titulo, resumen, detalle, datos_expuestos, afectados, respuesta, revisado) VALUES
('anglo-american-los-bronces-2026-12-22', 'Anglo American Chile (División Los Bronces)', 'Minería', '2026-12-22', NULL, 'filtracion', 'por_confirmar',
 'Anglo American investiga una posible filtración de documentos de Los Bronces',
 'La ANCI alertó a la minera de un evento de ciberseguridad tras la publicación de supuestos documentos internos. La empresa mantiene una investigación en curso.',
 'Un servicio de monitoreo de amenazas informó de la presunta publicación de documentos internos de la División Los Bronces, atribuida a un actor que se hace llamar «Korruptex». El mismo servicio indicó que no pudo verificar la intrusión ni la extracción.

La Agencia Nacional de Ciberseguridad (ANCI) alertó a la compañía sobre el evento.',
 'Según lo publicado, podrían incluir documentos de seguridad y contratos, listas de contratistas, RUT, teléfonos, correos electrónicos y firmas. No está confirmado.',
 NULL,
 'La empresa confirmó que la ANCI le alertó de un evento de ciberseguridad y que hay una investigación en curso.',
 '2026-12-22'),

('cancilleria-2026-11-10', 'Ministerio de Relaciones Exteriores', 'Sector público', '2026-11-10', NULL, 'acceso_no_autorizado', 'confirmado',
 'Ciberataque al sistema consular de la Cancillería',
 'El sistema de registro y entrega de visas estuvo afectado cerca de dos semanas. El ministerio reconoció un episodio que, según dijo, fue detectado y neutralizado.',
 'Un medio de investigación reveló el ataque al Sistema de Atención Consular, que gestiona el registro y la entrega de visas. Según la prensa, el sistema estuvo afectado unas dos semanas. Una empresa de ciberseguridad sostuvo que el ataque comenzó a fines de octubre mediante phishing, sin confirmación oficial.

La ANCI examina el caso, la Cámara de Diputados envió oficios de fiscalización y, según la prensa, Inteligencia Naval también indaga.

Hay versiones en conflicto: el 22 de noviembre la prensa informó que el ataque seguía sin contenerse; tres días después el ministerio lo dio por neutralizado.',
 'Datos de trámites migratorios. Es un riesgo en investigación: no hay una filtración confirmada.',
 NULL,
 'El 25 de noviembre el ministerio reconoció un episodio ocurrido semanas antes, dijo que fue detectado y neutralizado y que sus sistemas funcionan con normalidad.',
 '2026-12-22'),

('hospital-clinico-uchile-2026-11-14', 'Hospital Clínico Universidad de Chile', 'Salud', '2026-11-14', '2026-11-14', 'otro', 'confirmado',
 'Ciberataque deja sin agenda web al Hospital Clínico de la Universidad de Chile',
 'Un incidente dejó fuera de servicio la agenda web y el centro de contactos del hospital. La atención clínica continuó y el hospital trabaja con la ANCI.',
 'El sábado 14 de noviembre un incidente de ciberseguridad dejó caídos la agenda web y el centro de contactos del hospital. No se ha confirmado que se trate de ransomware.

Una diputada envió oficios a la ANCI, a la Superintendencia de Salud, a la Rectoría de la Universidad de Chile, a la Subsecretaría de Redes Asistenciales y a un servicio de salud.

Es un incidente distinto del acceso a la plataforma de imágenes informado en septiembre.',
 'No hay una filtración de datos confirmada.',
 NULL,
 'El hospital informó que mantuvo la continuidad de la atención clínica y que activó sus protocolos para proteger los datos de sus pacientes. Trabaja con la ANCI.',
 '2026-12-22'),

('hospital-clinico-uchile-2026-09-30', 'Hospital Clínico Universidad de Chile', 'Salud', '2026-09-30', NULL, 'filtracion', 'confirmado',
 'Filtración de datos de exámenes de imagenología del Hospital Clínico de la Universidad de Chile',
 'Terceros accedieron a la plataforma de imágenes médicas del hospital y publicaron los datos en un foro. El hospital presentó una querella.',
 'La ANCI avisó a la universidad el 20 de septiembre de un acceso de terceros a la plataforma RIS PACS del Servicio de Imagenología. Los datos se publicaron en un foro.

El 30 de septiembre el director del hospital presentó una querella por acceso ilícito y receptación de datos informáticos ante el 3er Juzgado de Garantía de Santiago y pidió que investigue la Brigada de Cibercrimen de la PDI.

Una empresa de ciberseguridad afirma que un grupo de ransomware había publicado al hospital en un sitio de filtraciones a fines de agosto. Ninguna fuente oficial vincula ambos hechos.',
 'RUT, nombre, sexo, edad, fecha de nacimiento, fecha y hora de los exámenes, tipo de examen (incluida medicina nuclear), médico solicitante y resultados.',
 NULL,
 'El hospital presentó una querella y dijo que aún no conoce el alcance de la filtración.',
 '2026-12-22'),

('forus-2026-09-17', 'Forus S.A.', 'Retail', '2026-09-17', '2026-09-15', 'acceso_no_autorizado', 'confirmado',
 'Forus informa a la CMF un incidente de ciberseguridad',
 'Un agente externo afectó algunos sistemas de la empresa. Forus dijo que el incidente está contenido y que no hubo afectación de datos personales.',
 'La empresa detectó el incidente el martes 15 de septiembre y lo informó como hecho esencial a la Comisión para el Mercado Financiero (CMF).

Las tiendas siguieron operando con normalidad y los demás canales de venta tuvieron intermitencias.',
 'Según la empresa, ninguno: el incidente no afectó datos personales de clientes, colaboradores ni otras personas.',
 NULL,
 'Forus informó que el incidente está contenido y que comunicará a la CMF los efectos financieros, si los hay.',
 '2026-12-22'),

('operacion-rutify-2026-09-02', 'Varios organismos públicos (Operación Rutify)', 'Sector público', '2026-09-02', NULL, 'filtracion', 'confirmado',
 'Formalizan a un joven por la extracción masiva de bases de datos públicas',
 'La fiscalía y la PDI formalizaron a un joven de 18 años por extraer bases de datos de organismos como Sernac, Tesorería, IPS y Fonasa.',
 'Según la fiscalía, en los meses previos se extrajeron bases de datos de organismos públicos y de empresas privadas mediante programas maliciosos. La prensa nombra al Sernac, la Tesorería General de la República, el IPS, Fonasa, la Secretaría de Gobierno Digital y la Municipalidad de Las Condes.

La Fiscalía Supraterritorial y la PDI formalizaron a un joven de 18 años por acceso ilícito y receptación de datos, con medidas cautelares menores.

En mayo, ante la difusión de la plataforma «Rutify», la ANCI había dicho que casi todo lo publicado eran datos antiguos recombinados.',
 'No se detallan por institución.',
 NULL,
 'No hay declaraciones propias de los organismos afectados. La información proviene de la fiscalía y la PDI.',
 '2026-12-22'),

('huatacondo-2026-10-29', 'Planta solar y baterías Huatacondo', 'Energía', '2026-10-29', '2026-08-27', 'otro', 'por_confirmar',
 'Planta solar Huatacondo lleva meses desconectada tras un ciberataque',
 'Los registros del Coordinador Eléctrico Nacional indican una desconexión forzada por ciberataque de la planta solar y las baterías Huatacondo, en Tarapacá.',
 'Según los registros del Coordinador Eléctrico Nacional, el 27 de agosto la planta solar Huatacondo (103 MW) y su sistema de baterías se desconectaron por un ciberataque. A mediados de noviembre seguían fuera de servicio.

Según la prensa especializada, la planta pertenece a un consorcio de Sojitz, Shikoku Electric y Eiffage.

Es un incidente operacional: no se informan datos personales.',
 'No aplica: es un incidente operacional.',
 NULL,
 'No hay declaraciones de los propietarios. El Coordinador Eléctrico activó sus protocolos.',
 '2026-12-22'),

('sermig-2026-08-18', 'Servicio Nacional de Migraciones', 'Sector público', '2026-08-18', '2026-08-18', 'acceso_no_autorizado', 'confirmado',
 'Intervienen el sitio del Servicio Nacional de Migraciones',
 'El sitio web fue alterado y se enviaron correos masivos desde cuentas oficiales. Los trámites estuvieron caídos unas cuatro horas.',
 'En la madrugada del 18 de agosto el sitio del servicio fue intervenido con una imagen y se enviaron correos masivos desde cuentas oficiales. Los trámites en línea estuvieron fuera de servicio unas cuatro horas.',
 'No se informan datos expuestos.',
 NULL,
 'El servicio lo calificó como un ataque informático en investigación y dijo que restableció el servicio.',
 '2026-12-22'),

('telecomunicaciones-2026-08-08', 'Entel, Movistar y Telmex', 'Telecomunicaciones', '2026-08-08', NULL, 'acceso_no_autorizado', 'por_confirmar',
 'Investigan presunto espionaje a empresas de telecomunicaciones',
 'Estados Unidos habría alertado al Gobierno de ataques de un grupo vinculado a China contra Entel, Movistar y Telmex. La fiscalía investiga.',
 'Según la prensa, un grupo vinculado a China habría usado un troyano para espiar a empresas de telecomunicaciones chilenas. En el caso de Movistar, la actividad se remontaría a septiembre de 2024. Estados Unidos habría alertado al Gobierno en febrero.

La PDI presentó una acción ante la Fiscalía Centro Norte, que investiga un posible sabotaje informático. Diputados enviaron oficios.',
 'No se ha confirmado acceso a datos de usuarios.',
 NULL,
 'No hay declaraciones públicas de las empresas.',
 '2026-12-22'),

('poder-judicial-2026-05-28', 'Poder Judicial', 'Sector público', '2026-05-28', NULL, 'credenciales', 'por_confirmar',
 'ANCI verifica un presunto hackeo al Poder Judicial',
 'Un grupo publicó en Telegram que había vulnerado al Poder Judicial. La ANCI notificó a la institución y verifica la información.',
 'Un grupo que se hace llamar «System_Rippers» afirmó en Telegram haber vulnerado al Poder Judicial, y un servicio de monitoreo de amenazas difundió la alerta.

La ANCI informó que notificó a la institución y que verifica la información.',
 'Según lo publicado por los atacantes, correos @pjud.cl con lo que parecen hashes de contraseñas, nombres, direcciones y registros de sesión. No está confirmado.',
 NULL,
 'No hay una respuesta pública del Poder Judicial.',
 '2026-12-22');

INSERT INTO fuentes (noticia, tipo, titulo, medio, url, fecha, orden) VALUES
((SELECT id FROM noticias WHERE slug = 'anglo-american-los-bronces-2026-12-22'), 'prensa', 'Posible filtración de datos en Anglo American', '24horas', 'https://www.24horas.cl/actualidad/nacional/posible-filtracion-datos-anglo-american', '2026-12-22', 0),

((SELECT id FROM noticias WHERE slug = 'cancilleria-2026-11-10'), 'prensa', 'Cancillería dice que el ciberataque fue detectado y neutralizado', 'Emol', 'https://emol.com/noticias/Nacional/2026/11/25/1218206/cancilleria-ciberataque-sistemas-detectado-neutralizado.html', '2026-11-25', 0),
((SELECT id FROM noticias WHERE slug = 'cancilleria-2026-11-10'), 'prensa', 'Hackeo a la Cancillería: Inteligencia Naval comienza a indagar', 'El Mostrador', 'https://elmostrador.cl/unidad-de-investigacion/2026/11/22/hackeo-a-la-cancilleria-inteligencia-naval-comienza-a-indagar/', '2026-11-22', 1),

((SELECT id FROM noticias WHERE slug = 'hospital-clinico-uchile-2026-11-14'), 'prensa', 'Ciberataque al Hospital Clínico de la Universidad de Chile', 'Emol', 'https://www.emol.com/noticias/Nacional/2026/11/18/1217412/ciberataque-hospital-clinico-universidad-chile.html', '2026-11-18', 0),
((SELECT id FROM noticias WHERE slug = 'hospital-clinico-uchile-2026-11-14'), 'prensa', 'Ciberataque al Hospital Clínico activa a parlamentarios', 'BioBioChile', 'https://www.biobiochile.cl/noticias/nacional/region-metropolitana/2026/11/17/ciberataque-a-hospital-clinico-de-la-u-de-chile-activa-a-parlamentarios-por-efectos-del-hackeo.shtml', '2026-11-17', 1),

((SELECT id FROM noticias WHERE slug = 'hospital-clinico-uchile-2026-09-30'), 'prensa', 'Hospital Clínico presenta querella tras filtración de información', 'T13', 'https://www.t13.cl/noticia/nacional/hospital-clinico-chile-querella-tras-ciberataque-filtracion-informacion-confidencial-30-9-2026', '2026-09-30', 0),
((SELECT id FROM noticias WHERE slug = 'hospital-clinico-uchile-2026-09-30'), 'otro', 'Chile bajo ataque: agosto de 2026 en ransomware', 'CronUp', 'https://www.cronup.com/chile-bajo-ataque-agosto-2026-rompe-todos-los-records-de-ransomware-en-la-historia-del-pais/', NULL, 1),

((SELECT id FROM noticias WHERE slug = 'forus-2026-09-17'), 'prensa', 'Forus afectado por incidente de ciberseguridad', 'Diario Estrategia', 'https://www.diarioestrategia.cl/texto-diario/mostrar/6018570/forus-afectado-incidente-ciberseguridad', '2026-09-17', 0),

((SELECT id FROM noticias WHERE slug = 'operacion-rutify-2026-09-02'), 'prensa', 'Operación Rutify: desarticulan red por robo masivo de datos', 'BioBioChile', 'https://www.biobiochile.cl/noticias/nacional/chile/2026/09/02/operacion-rutify-desarticulan-red-hacker-liderada-por-joven-de-18-anos-por-robo-masivo-de-datos.shtml', '2026-09-02', 0),

((SELECT id FROM noticias WHERE slug = 'huatacondo-2026-10-29'), 'prensa', 'Chilean solar plant offline for two months following cyberattack', 'pv magazine', 'https://www.pv-magazine.com/2026/10/29/chilean-solar-plant-offline-for-two-months-following-cyberattack/', '2026-10-29', 0),
((SELECT id FROM noticias WHERE slug = 'huatacondo-2026-10-29'), 'prensa', 'Ciberataques en Chile: vulnerabilidad de hospitales e infraestructuras', 'Emol', 'https://www.emol.com/noticias/Nacional/2026/11/18/1217463/ciberataque-chile-vulnerabilidad-hospitales-infraestructuras.html', '2026-11-18', 1),

((SELECT id FROM noticias WHERE slug = 'sermig-2026-08-18'), 'prensa', 'Hackeo al sitio del Servicio Nacional de Migraciones', '24horas', 'https://www.24horas.cl/actualidad/nacional/foto-pinochet-servicio-nacional-migraciones-hackeo', '2026-08-18', 0),

((SELECT id FROM noticias WHERE slug = 'telecomunicaciones-2026-08-08'), 'prensa', 'EE.UU. alertó de ciberataques a telecomunicaciones chilenas', 'BioBioChile', 'https://www.biobiochile.cl/noticias/nacional/chile/2026/08/10/eeuu-alerto-ciberataques-a-empresas-chilenas-de-telecomunicaciones-ligados-a-hackers-chinos.shtml', '2026-08-10', 0),
((SELECT id FROM noticias WHERE slug = 'telecomunicaciones-2026-08-08'), 'prensa', 'Diputados piden información por espionaje a telecomunicaciones', 'Emol', 'https://www.emol.com/noticias/Nacional/2026/08/09/1208011/diputados-espionaje-telecomunicaciones-chile.html', '2026-08-09', 1),

((SELECT id FROM noticias WHERE slug = 'poder-judicial-2026-05-28'), 'prensa', 'ANCI en alerta por presunto hackeo al Poder Judicial', 'BioBioChile', 'https://www.biobiochile.cl/noticias/nacional/chile/2026/05/28/anci-en-alerta-por-presunto-hackeo-al-poder-judicial-advertido-por-compania-internacional.shtml', '2026-05-28', 0);
