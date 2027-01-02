"""Comparación con FastDATA. Ejecutar: python bench_django.py (requiere: pip install django)"""
import os
import tempfile
import time

import django
from django.conf import settings

carpeta = tempfile.TemporaryDirectory()
settings.configure(
    DATABASES={"default": {"ENGINE": "django.db.backends.sqlite3",
                           "NAME": os.path.join(carpeta.name, "bench.db")}},
    INSTALLED_APPS=[],
    DEBUG=False,
)
django.setup()

from django.db import connection, models, transaction


class Persona(models.Model):
    nombre = models.TextField()
    email = models.TextField()

    class Meta:
        app_label = "bench"


# Misma durabilidad que FastDATA.
with connection.cursor() as c:
    c.execute("PRAGMA journal_mode = WAL")
    c.execute("PRAGMA synchronous = FULL")
with connection.schema_editor() as editor:
    editor.create_model(Persona)
with transaction.atomic():
    for i in range(10_000):
        Persona.objects.create(nombre=f"n{i}", email="a@b.co")


def medir(nombre, n, f):
    """Mejor de 7 rondas, en microsegundos por operación."""
    mejor = float("inf")
    for _ in range(7):
        t = time.perf_counter()
        for _ in range(n):
            f()
        mejor = min(mejor, (time.perf_counter() - t) * 1e6 / n)
    print(f"{nombre:<24}{mejor:>12.2f} us")


medir("consulta por id", 2000, lambda: Persona.objects.filter(id=500).first())
medir("leer 10000 filas", 20, lambda: list(Persona.objects.all()))
medir("insertar 1 fila", 200, lambda: Persona.objects.create(nombre="z", email="z"))
connection.close()
carpeta.cleanup()
