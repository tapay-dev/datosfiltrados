#!/usr/bin/env python3
"""Busca con un agente de IA los casos de un mes y los deja en datos/pendientes/ para revisar.

Uso:
  python3 scripts/buscar_mes.py              # mes actual (y el anterior durante los primeros 7 días)
  python3 scripts/buscar_mes.py 2026-11      # un mes concreto
  python3 scripts/buscar_mes.py 2021         # un año entero (para llenar años pasados)
  python3 scripts/buscar_mes.py --solo-prompt 2026-11   # muestra el prompt sin ejecutar nada

El agente es un comando que lee el prompt por la entrada estándar, puede buscar y leer
en la web, y responde por la salida estándar. Se configura en la variable BUSCADOR o en
jobs/buscador.local (una línea, fuera de git), por ejemplo:  mi-agente --solo-web

Resultado (AAAA-MM, o AAAA si se buscó un año):
  datos/pendientes/AAAA-MM.json  casos encontrados (se combinan con los de ejecuciones anteriores)
  datos/pendientes/AAAA-MM.sql   borrador de migración validado, listo para revisar

Nada se publica solo: tras revisar, `python3 scripts/aprobar.py AAAA-MM` (o AAAA) lo pasa a migrations/.
"""

import calendar
import json
import os
import shlex
import sqlite3
import subprocess
import sys
from datetime import date, timedelta
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
PENDIENTES = RAIZ / "datos" / "pendientes"
MIGRACIONES = RAIZ / "migrations"
PROMPT = RAIZ / "jobs" / "buscar-mes.md"
BUSCADOR_LOCAL = RAIZ / "jobs" / "buscador.local"


def meses_a_buscar(argumentos):
    if argumentos:
        return [argumentos[0]]
    hoy = date.today()
    meses = [hoy.strftime("%Y-%m")]
    if hoy.day <= 7:
        meses.insert(0, (hoy.replace(day=1) - timedelta(days=1)).strftime("%Y-%m"))
    return meses


def registro():
    """El registro tal como queda tras todas las migraciones, aunque el servidor aún no las aplique."""
    con = sqlite3.connect(":memory:")
    for archivo in sorted(MIGRACIONES.glob("*.sql")):
        con.executescript(archivo.read_text(encoding="utf-8"))
    return con


def existentes(mes):
    """Ficha breve de cada caso registrado y pendiente, para no repetirlos y para saber qué es novedad."""
    lineas = []
    con = registro()
    casos = con.execute(
        "SELECT id, slug, organizacion, fecha, estado, afectados, titulo, resumen FROM noticias ORDER BY fecha DESC"
    ).fetchall()
    for id_, slug, org, fecha, estado, afectados, titulo, resumen in casos:
        cifra = f"{afectados} afectados" if afectados else "sin cifra de afectados"
        lineas.append(f"- {slug} | {org} | {fecha} | {estado} | {cifra} | {titulo}")
        lineas.append(f"  Resumen: {resumen}")
        urls = [u or f"{t} ({m})" for t, m, u in con.execute(
            "SELECT titulo, medio, url FROM fuentes WHERE noticia = ? ORDER BY orden", (id_,))]
        lineas.append("  Fuentes: " + ", ".join(urls))
        organismos = [f"{n} ({r})" for n, r in con.execute(
            "SELECT nombre, rol FROM organismos WHERE noticia = ? ORDER BY orden", (id_,))]
        if organismos:
            lineas.append("  Organismos: " + "; ".join(organismos))
    con.close()
    pendiente = PENDIENTES / f"{mes}.json"
    if pendiente.exists():
        for n in json.loads(pendiente.read_text(encoding="utf-8")):
            if n.get("actualiza"):
                # Las actualizaciones solo traen lo que cambia: ni organización ni fecha, salvo que cambien.
                lineas.append(f"- {n['slug']} (actualización pendiente de revisión): {n.get('novedad', '')[:300]}")
            else:
                lineas.append(f"- {n['slug']} | {n['organizacion']} | {n['fecha']} | {n['titulo']} (pendiente de revisión)")
    return "\n".join(lineas) or "(ninguno)"


def prompt(mes):
    if len(mes) == 4:
        anio = int(mes)
        desde, hasta = date(anio, 1, 1), min(date(anio, 12, 31), date.today())
        periodo = (f"año {mes}. Es un año entero: recórrelo mes a mes, con una búsqueda por mes, "
                   "para no quedarte solo con los casos más sonados")
    else:
        anio, m = map(int, mes.split("-"))
        desde = date(anio, m, 1)
        hasta = min(date(anio, m, calendar.monthrange(anio, m)[1]), date.today())
        periodo = f"mes {mes}"
    texto = PROMPT.read_text(encoding="utf-8")
    for clave, valor in {
        "HOY": date.today().isoformat(),
        "PERIODO": periodo,
        "DESDE": desde.isoformat(),
        "HASTA": hasta.isoformat(),
        "EXISTENTES": existentes(mes),
    }.items():
        texto = texto.replace("{{" + clave + "}}", valor)
    return texto


def extraer_json(salida):
    """Toma el primer arreglo JSON de la respuesta, aunque venga dentro de un bloque de código
    o seguido de texto con corchetes (por ejemplo, la lista de fuentes en Markdown)."""
    decodificador = json.JSONDecoder()
    inicio = salida.find("[")
    while inicio >= 0:
        try:
            valor, _ = decodificador.raw_decode(salida, inicio)
        except json.JSONDecodeError:
            valor = None
        if isinstance(valor, list) and all(isinstance(n, dict) for n in valor):
            return valor
        inicio = salida.find("[", inicio + 1)
    raise ValueError("la respuesta no contiene un arreglo JSON")


def buscador():
    """El comando del agente: la variable BUSCADOR o, si falta, jobs/buscador.local."""
    comando = os.environ.get("BUSCADOR", "").strip()
    if not comando and BUSCADOR_LOCAL.exists():
        comando = BUSCADOR_LOCAL.read_text(encoding="utf-8").strip()
    if not comando:
        raise SystemExit("falta el agente: define BUSCADOR o escribe el comando en jobs/buscador.local")
    return shlex.split(comando)


def buscar(mes):
    comando = buscador()
    print(f"== {mes}: buscando con {Path(comando[0]).name}…", flush=True)
    resultado = subprocess.run(
        comando,
        input=prompt(mes),
        cwd=RAIZ,
        capture_output=True,
        text=True,
        timeout=60 * 60 * (3 if len(mes) == 4 else 1),
    )
    PENDIENTES.mkdir(parents=True, exist_ok=True)
    (PENDIENTES / f"{mes}.respuesta.txt").write_text(resultado.stdout + resultado.stderr, encoding="utf-8")
    if resultado.returncode != 0:
        raise SystemExit(f"el agente terminó con código {resultado.returncode}; ver datos/pendientes/{mes}.respuesta.txt")
    nuevos = extraer_json(resultado.stdout)

    archivo = PENDIENTES / f"{mes}.json"
    previos = json.loads(archivo.read_text(encoding="utf-8")) if archivo.exists() else []
    por_slug = {n["slug"]: n for n in previos}
    for n in nuevos:
        por_slug[n["slug"]] = n
    # Las actualizaciones no traen `fecha` (solo si cambia): van después de los casos nuevos.
    combinados = sorted(por_slug.values(), key=lambda n: n.get("fecha") or "", reverse=True)
    archivo.write_text(json.dumps(combinados, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"   {len(nuevos)} encontrados, {len(combinados)} pendientes en {archivo.relative_to(RAIZ)}")

    if combinados:
        borrador = subprocess.run(
            [sys.executable, "-I", str(RAIZ / "scripts" / "json_a_migracion.py"), str(archivo), str(PENDIENTES / f"{mes}.sql")],
            capture_output=True,
            text=True,
        )
        if borrador.returncode != 0:
            # El JSON queda guardado: se corrige en la revisión y aprobar.py vuelve a validarlo.
            print(f"   AVISO: el borrador no pasó la validación: {(borrador.stderr or borrador.stdout).strip()}")


def main():
    argumentos = sys.argv[1:]
    solo_prompt = "--solo-prompt" in argumentos
    argumentos = [a for a in argumentos if a != "--solo-prompt"]
    for mes in meses_a_buscar(argumentos):
        if solo_prompt:
            print(prompt(mes))
        else:
            buscar(mes)


if __name__ == "__main__":
    main()
