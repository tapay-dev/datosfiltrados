#!/usr/bin/env python3
"""Pasa a migrations/ el borrador revisado de un mes y lo archiva.

Uso: python3 scripts/aprobar.py 2026-11   (o un año buscado entero: 2021)

Antes de aprobar, revisa y corrige datos/pendientes/AAAA-MM.json: abre cada fuente y borra
los casos que no se sostengan. El borrador .sql se vuelve a generar desde ese JSON.
"""

import re
import shutil
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
PENDIENTES = RAIZ / "datos" / "pendientes"
MIGRACIONES = RAIZ / "migrations"


def main():
    if len(sys.argv) != 2 or not re.fullmatch(r"\d{4}(-\d{2})?", sys.argv[1]):
        raise SystemExit(__doc__)
    mes = sys.argv[1]
    archivo = PENDIENTES / f"{mes}.json"
    if not archivo.exists():
        raise SystemExit(f"No existe {archivo.relative_to(RAIZ)}")

    numeros = [int(p.name[:4]) for p in MIGRACIONES.glob("[0-9][0-9][0-9][0-9]_*.sql")]
    destino = MIGRACIONES / f"{max(numeros, default=0) + 1:04d}_casos_{mes.replace('-', '_')}.sql"
    subprocess.run(
        [sys.executable, "-I", str(RAIZ / "scripts" / "json_a_migracion.py"), str(archivo), str(destino)],
        check=True,
    )

    archivo_aprobado = PENDIENTES / "aprobados"
    archivo_aprobado.mkdir(exist_ok=True)
    for sufijo in (".json", ".sql", ".respuesta.txt"):
        origen = PENDIENTES / f"{mes}{sufijo}"
        if origen.exists():
            shutil.move(origen, archivo_aprobado / origen.name)
    print(f"Migración creada: {destino.relative_to(RAIZ)}. Reinicia el servidor para aplicarla.")


if __name__ == "__main__":
    main()
