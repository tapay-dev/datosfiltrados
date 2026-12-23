#!/usr/bin/env python3
"""Convierte un JSON de noticias en una migración SQL para datosfiltrados.cl.

Uso: python3 scripts/json_a_migracion.py [--reemplazar] casos.json migrations/0003_nombre.sql

El JSON es una lista de objetos de dos clases:

- Caso nuevo: las columnas de `noticias`, una lista `fuentes` y, opcionalmente, `organismos`
  ({nombre, rol, confirmado}) y `datos` ({dato, confirmado, nota}).
- Actualización de un caso ya registrado: `"actualiza": true`, el `slug`, una `novedad` (uno o más
  párrafos que se agregan al final de `detalle`), las `fuentes` que la respaldan y, solo si cambian,
  otras columnas (estado, afectados, respuesta, titulo, resumen…). Las fuentes, organismos y datos
  se suman a los que ya tiene el caso: no se borra nada. Un organismo o dato con el mismo nombre se
  actualiza en su lugar.

Un caso nuevo cuyo slug ya está en migrations/ es un error, para no pisar una ficha por accidente.
Con --reemplazar se acepta y la ficha se reescribe entera (sus fuentes se reemplazan; organismos y
datos también, si el JSON los trae). Úsalo solo para correcciones revisadas a mano.
"""

import json
import re
import sys
from datetime import date
from pathlib import Path

MIGRACIONES = Path(__file__).resolve().parent.parent / "migrations"

TIPOS = {"ransomware", "filtracion", "acceso_no_autorizado", "credenciales", "proveedor", "otro"}
ESTADOS = {"confirmado", "por_confirmar", "desmentido"}
TIPOS_FUENTE = {"oficial", "regulador", "prensa", "otro"}
COLUMNAS = [
    "slug", "organizacion", "sector", "fecha", "fecha_incidente", "tipo", "estado", "titulo",
    "resumen", "detalle", "datos_expuestos", "afectados", "respuesta", "revisado",
    "riesgo", "riesgo_nota", "sigla",
]
RIESGOS = {"muy_alto", "alto", "medio", "bajo"}
# Columnas que una actualización puede cambiar. `detalle` no: la novedad se agrega al final.
ACTUALIZABLES = [c for c in COLUMNAS if c not in ("slug", "detalle", "revisado")]


def sql(valor):
    if valor is None or valor == "":
        return "NULL"
    if isinstance(valor, bool):
        return "1" if valor else "0"
    if isinstance(valor, int):
        return str(valor)
    return "'" + str(valor).replace("'", "''") + "'"


def fecha_valida(valor, campo, slug, opcional=True):
    if valor in (None, "") and opcional:
        return None
    try:
        date.fromisoformat(valor)
    except (TypeError, ValueError):
        raise SystemExit(f"{slug}: {campo} no es una fecha AAAA-MM-DD: {valor!r}")
    return valor


def slugs_registrados():
    """Slugs que alguna migración ya insertó en `noticias`."""
    slugs = set()
    for archivo in MIGRACIONES.glob("*.sql"):
        texto = archivo.read_text(encoding="utf-8")
        for bloque in re.findall(r"INSERT INTO noticias \([^)]*\) VALUES(.*?);\s*$", texto, re.S | re.M):
            slugs.update(re.findall(r"(?:^|\)\s*,)\s*\(\s*'([a-z0-9-]+)'", bloque.strip(), re.M))
    return slugs


def validar_columnas(n, slug, parcial):
    """Valida las columnas presentes; si no es parcial, exige todas."""
    for campo in ("organizacion", "sector", "titulo", "resumen", "detalle", "datos_expuestos", "respuesta"):
        if (not parcial or campo in n) and not str(n.get(campo) or "").strip():
            raise SystemExit(f"{slug}: falta {campo}")
    if (not parcial or "tipo" in n) and n.get("tipo") not in TIPOS:
        raise SystemExit(f"{slug}: tipo no válido: {n.get('tipo')!r}")
    if (not parcial or "estado" in n) and n.get("estado") not in ESTADOS:
        raise SystemExit(f"{slug}: estado no válido: {n.get('estado')!r}")
    if not parcial or "fecha" in n:
        fecha_valida(n.get("fecha"), "fecha", slug, opcional=False)
    fecha_valida(n.get("fecha_incidente"), "fecha_incidente", slug)
    afectados = n.get("afectados")
    if afectados is not None and (not isinstance(afectados, int) or afectados <= 0):
        raise SystemExit(f"{slug}: afectados debe ser un entero positivo o null")
    if n.get("riesgo") and n["riesgo"] not in RIESGOS:
        raise SystemExit(f"{slug}: riesgo no válido: {n['riesgo']!r}")
    if n.get("riesgo_nota") and not n.get("riesgo") and not parcial:
        raise SystemExit(f"{slug}: riesgo_nota necesita riesgo")
    if n.get("sigla") and not 1 <= len(n["sigla"]) <= 6:
        raise SystemExit(f"{slug}: sigla de 1 a 6 caracteres: {n['sigla']!r}")


def validar(n, revisado, registrados, reemplazar):
    slug = n.get("slug", "")
    if not re.fullmatch(r"[a-z0-9-]+", slug):
        raise SystemExit(f"slug no válido: {slug!r}")
    if n.get("actualiza"):
        if slug not in registrados:
            raise SystemExit(f"{slug}: es una actualización, pero ninguna migración registra ese slug")
        if "detalle" in n:
            raise SystemExit(f"{slug}: una actualización no reemplaza `detalle`: pon lo nuevo en `novedad`")
        if not str(n.get("novedad") or "").strip():
            raise SystemExit(f"{slug}: una actualización necesita `novedad`")
        desconocidas = set(n) - set(ACTUALIZABLES) - {"slug", "actualiza", "novedad", "fuentes", "organismos", "datos", "notas"}
        if desconocidas:
            raise SystemExit(f"{slug}: campos que una actualización no admite: {', '.join(sorted(desconocidas))}")
        validar_columnas(n, slug, parcial=True)
    else:
        if slug in registrados and not reemplazar:
            raise SystemExit(
                f"{slug}: ese slug ya está registrado. Para agregar novedades usa \"actualiza\": true y "
                "`novedad`; para reescribir la ficha entera, --reemplazar."
            )
        validar_columnas(n, slug, parcial=False)
    if not n.get("fuentes"):
        raise SystemExit(f"{slug}: necesita al menos una fuente")
    for f in n["fuentes"]:
        if f.get("tipo") not in TIPOS_FUENTE:
            raise SystemExit(f"{slug}: tipo de fuente no válido: {f.get('tipo')!r}")
        if not str(f.get("titulo") or "").strip() or not str(f.get("medio") or "").strip():
            raise SystemExit(f"{slug}: cada fuente necesita titulo y medio")
        url = f.get("url")
        if url and not re.match(r"https?://", url):
            raise SystemExit(f"{slug}: url de fuente no válida: {url!r}")
        fecha_valida(f.get("fecha"), "fecha de fuente", slug)
    for o in n.get("organismos") or []:
        if not str(o.get("nombre") or "").strip() or not str(o.get("rol") or "").strip():
            raise SystemExit(f"{slug}: cada organismo necesita nombre y rol")
        if not isinstance(o.get("confirmado"), bool):
            raise SystemExit(f"{slug}: organismo {o.get('nombre')!r}: confirmado debe ser true o false")
    for d in n.get("datos") or []:
        if not str(d.get("dato") or "").strip():
            raise SystemExit(f"{slug}: cada dato necesita el campo dato")
        if not isinstance(d.get("confirmado"), bool):
            raise SystemExit(f"{slug}: dato {d.get('dato')!r}: confirmado debe ser true o false")
    if not n.get("actualiza"):
        n["revisado"] = max(revisado, n["fecha"])


def id_de(slug):
    return f"(SELECT id FROM noticias WHERE slug = {sql(slug)})"


def sql_caso_nuevo(n):
    """INSERT de la ficha completa; si el slug existe (solo con --reemplazar), la reescribe."""
    lineas = []
    valores = ", ".join(sql(n.get(c)) for c in COLUMNAS)
    actualizar = ", ".join(f"{c} = excluded.{c}" for c in COLUMNAS if c != "slug")
    lineas.append(f"INSERT INTO noticias ({', '.join(COLUMNAS)}) VALUES ({valores})")
    lineas.append(f"ON CONFLICT (slug) DO UPDATE SET {actualizar};")
    id_noticia = id_de(n["slug"])
    lineas.append(f"DELETE FROM fuentes WHERE noticia = {id_noticia};")
    for orden, f in enumerate(n["fuentes"]):
        lineas.append(
            "INSERT INTO fuentes (noticia, tipo, titulo, medio, url, fecha, orden) VALUES ("
            + ", ".join([id_noticia, sql(f["tipo"]), sql(f["titulo"]), sql(f["medio"]),
                         sql(f.get("url")), sql(f.get("fecha")), str(orden)])
            + ");"
        )
    if "organismos" in n:
        lineas.append(f"DELETE FROM organismos WHERE noticia = {id_noticia};")
        for orden, o in enumerate(n["organismos"] or []):
            lineas.append(
                "INSERT INTO organismos (noticia, nombre, rol, confirmado, orden) VALUES ("
                + ", ".join([id_noticia, sql(o["nombre"]), sql(o["rol"]), sql(o["confirmado"]), str(orden)])
                + ");"
            )
    if "datos" in n:
        lineas.append(f"DELETE FROM datos_expuestos WHERE noticia = {id_noticia};")
        for orden, d in enumerate(n["datos"] or []):
            lineas.append(
                "INSERT INTO datos_expuestos (noticia, dato, confirmado, nota, orden) VALUES ("
                + ", ".join([id_noticia, sql(d["dato"]), sql(d["confirmado"]), sql(d.get("nota")), str(orden)])
                + ");"
            )
    return lineas


def sql_actualizacion(n, revisado):
    """Cambia solo las columnas que trae, agrega la novedad a `detalle` y suma fuentes, organismos y datos."""
    slug = n["slug"]
    id_noticia = id_de(slug)
    cambios = [f"{c} = {sql(n[c])}" for c in ACTUALIZABLES if c in n]
    cambios.append(f"detalle = detalle || char(10) || char(10) || {sql(n['novedad'].strip())}")
    cambios.append(f"revisado = max(revisado, {sql(revisado)})")
    lineas = [f"UPDATE noticias SET {', '.join(cambios)} WHERE slug = {sql(slug)};"]

    def siguiente(tabla):
        return f"(SELECT coalesce(max(orden), -1) + 1 FROM {tabla} WHERE noticia = {id_noticia})"

    for f in n["fuentes"]:
        # Una fuente ya presente (misma URL o, sin URL, mismo título y medio) no se repite.
        if f.get("url"):
            repetida = f"url = {sql(f['url'])}"
        else:
            repetida = f"url IS NULL AND titulo = {sql(f['titulo'])} AND medio = {sql(f['medio'])}"
        lineas.append(
            "INSERT INTO fuentes (noticia, tipo, titulo, medio, url, fecha, orden) SELECT "
            + ", ".join([id_noticia, sql(f["tipo"]), sql(f["titulo"]), sql(f["medio"]),
                         sql(f.get("url")), sql(f.get("fecha")), siguiente("fuentes")])
            + f" WHERE NOT EXISTS (SELECT 1 FROM fuentes WHERE noticia = {id_noticia} AND {repetida});"
        )
    # Reordena: oficiales primero, luego reguladores, prensa y otras, cada grupo en su orden previo.
    # UPDATE … FROM calcula el orden nuevo completo antes de escribir (SQLite 3.33 o posterior).
    lineas.append(
        "UPDATE fuentes SET orden = t.r FROM (SELECT id, row_number() OVER (ORDER BY CASE tipo "
        "WHEN 'oficial' THEN 0 WHEN 'regulador' THEN 1 WHEN 'prensa' THEN 2 ELSE 3 END, orden, id) - 1 AS r "
        f"FROM fuentes WHERE noticia = {id_noticia}) AS t WHERE fuentes.id = t.id;"
    )
    for o in n.get("organismos") or []:
        # «CMF» y «Comisión para el Mercado Financiero (CMF)» son el mismo organismo.
        nombre = f"lower({sql(o['nombre'])})"
        mismo = (
            f"noticia = {id_noticia} AND (lower(nombre) = {nombre}"
            f" OR lower(nombre) LIKE '%(' || {nombre} || ')' OR {nombre} LIKE '%(' || lower(nombre) || ')')"
        )
        lineas.append(
            f"UPDATE organismos SET rol = {sql(o['rol'])}, confirmado = max(confirmado, {sql(o['confirmado'])}) WHERE {mismo};"
        )
        lineas.append(
            "INSERT INTO organismos (noticia, nombre, rol, confirmado, orden) SELECT "
            + ", ".join([id_noticia, sql(o["nombre"]), sql(o["rol"]), sql(o["confirmado"]), siguiente("organismos")])
            + f" WHERE NOT EXISTS (SELECT 1 FROM organismos WHERE {mismo});"
        )
    for d in n.get("datos") or []:
        mismo = f"noticia = {id_noticia} AND lower(dato) = lower({sql(d['dato'])})"
        nota = f", nota = {sql(d['nota'])}" if d.get("nota") else ""
        lineas.append(
            f"UPDATE datos_expuestos SET confirmado = max(confirmado, {sql(d['confirmado'])}){nota} WHERE {mismo};"
        )
        lineas.append(
            "INSERT INTO datos_expuestos (noticia, dato, confirmado, nota, orden) SELECT "
            + ", ".join([id_noticia, sql(d["dato"]), sql(d["confirmado"]), sql(d.get("nota")), siguiente("datos_expuestos")])
            + f" WHERE NOT EXISTS (SELECT 1 FROM datos_expuestos WHERE {mismo});"
        )
    return lineas


def main():
    argumentos = sys.argv[1:]
    reemplazar = "--reemplazar" in argumentos
    argumentos = [a for a in argumentos if a != "--reemplazar"]
    if len(argumentos) != 2:
        raise SystemExit(__doc__)
    entrada, salida = argumentos
    noticias = json.load(open(entrada, encoding="utf-8"))
    revisado = date.today().isoformat()
    registrados = slugs_registrados()
    vistos = set()
    lineas = [f"-- Generado con scripts/json_a_migracion.py desde {entrada.split('/')[-1]} el {revisado}."]
    nuevos = actualizados = 0
    for n in noticias:
        validar(n, revisado, registrados, reemplazar)
        if n["slug"] in vistos:
            raise SystemExit(f"slug repetido: {n['slug']} (junta sus novedades en una sola entrada)")
        vistos.add(n["slug"])
        lineas.append("")
        if n.get("actualiza"):
            lineas.append(f"-- Actualización de {n['slug']}.")
            lineas.extend(sql_actualizacion(n, revisado))
            actualizados += 1
        else:
            lineas.extend(sql_caso_nuevo(n))
            nuevos += 1
    open(salida, "w", encoding="utf-8").write("\n".join(lineas) + "\n")
    print(f"{nuevos} casos nuevos y {actualizados} actualizaciones → {salida}")


if __name__ == "__main__":
    main()
