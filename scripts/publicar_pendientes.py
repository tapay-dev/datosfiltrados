#!/usr/bin/env python3
"""Aprueba sin revisión humana lo que dejó la búsqueda en datos/pendientes/.

Uso: python3 -I scripts/publicar_pendientes.py

Para cada AAAA-MM.json (o AAAA.json) con casos:
- Arregla lo que el agente suele escribir mal y no cambia el contenido: un `riesgo` fuera de la
  lista, una `riesgo_nota` sin `riesgo` (el sitio calcula el riesgo solo) o una `sigla` de más de
  6 letras (el sitio arma las iniciales).
- Valida cada caso por separado con las reglas de json_a_migracion.py. Los válidos pasan a una
  migración con aprobar.py; los que no, quedan en datos/pendientes/AAAA-MM.json para revisarlos.

Escribe en la salida estándar un resumen de lo publicado y sale con código 0 aunque no haya nada.
Con código 3 avisa que no hubo nada que publicar, para que quien lo llame no haga commit.
"""

import importlib.util
import json
import re
import subprocess
import sys
from datetime import date
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
PENDIENTES = RAIZ / "datos" / "pendientes"


def cargar_validador():
    spec = importlib.util.spec_from_file_location("json_a_migracion", RAIZ / "scripts" / "json_a_migracion.py")
    modulo = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(modulo)
    return modulo


def arreglar(n, riesgos):
    arreglos = []
    if n.get("riesgo") and n["riesgo"] not in riesgos:
        arreglos.append(f"riesgo {n['riesgo']!r} quitado")
        n["riesgo"] = ""
    if n.get("riesgo_nota") and not n.get("riesgo") and not n.get("actualiza"):
        arreglos.append("riesgo_nota sin riesgo quitada")
        n["riesgo_nota"] = ""
    if n.get("sigla") and not 1 <= len(n["sigla"]) <= 6:
        arreglos.append(f"sigla {n['sigla']!r} quitada")
        n["sigla"] = ""
    return arreglos


def main():
    v = cargar_validador()
    hoy = date.today().isoformat()
    publicados = 0
    for archivo in sorted(PENDIENTES.glob("*.json")):
        if not re.fullmatch(r"\d{4}(-\d{2})?", archivo.stem):
            continue
        casos = json.loads(archivo.read_text(encoding="utf-8"))
        if not casos:
            continue
        registrados = v.slugs_registrados()
        validos, rechazados = [], []
        for n in casos:
            arreglos = arreglar(n, v.RIESGOS)
            try:
                v.validar(json.loads(json.dumps(n)), hoy, registrados, False)
            except SystemExit as error:
                rechazados.append(n)
                print(f"  PENDIENTE {n.get('slug')}: {error}")
                continue
            validos.append(n)
            que = "actualiza" if n.get("actualiza") else "nuevo"
            titulo = n.get("titulo") or (n.get("novedad") or "")[:90]
            extra = f" ({'; '.join(arreglos)})" if arreglos else ""
            print(f"  {que}: {n['slug']}: {titulo}{extra}")
        if not validos:
            continue
        archivo.write_text(json.dumps(validos, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        subprocess.run([sys.executable, "-I", str(RAIZ / "scripts" / "aprobar.py"), archivo.stem], check=True)
        publicados += len(validos)
        if rechazados:
            # aprobar.py movió el archivo a aprobados/: lo que no validó vuelve a quedar pendiente.
            archivo.write_text(json.dumps(rechazados, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{publicados} casos y actualizaciones aprobados")
    sys.exit(0 if publicados else 3)


if __name__ == "__main__":
    main()
