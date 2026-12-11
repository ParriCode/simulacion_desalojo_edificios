#!/usr/bin/env python3
"""Genera experiments/e2/<escalera>/edificio.toml (NIST TN 1839, ver README.md)."""
import math, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
# nombre: (edificio, personas, plantas ocupadas, pasos/planta, ancho m, huella m, puerta salida m, Weibull (forma, escala))
STAIRS = {
    "4A": (257, 20, 20, 1.120, 0.280, 0.91, (1.1742, 155.89)),
    "4B": (364, 21, 20, 1.120, 0.280, 0.91, (1.7281, 126.17)),
    "5A": (436, 9, 22, 1.270, 0.280, 0.91, (1.5229, 191.99)),
    "5B": (371, 9, 22, 1.270, 0.280, 0.91, (1.5940, 168.41)),
    "8N": (685, 28, 18, 1.380, 0.270, 0.91, (1.5135, 231.33)),
    "8S": (533, 28, 18, 1.380, 0.270, 0.91, (1.8857, 166.88)),
}
RISER = 0.18
# Planta tipo supuesta (NIST no da planos): 2 escaleras, pasillo 24 x 2 m, 6 despachos.
PLAN = """
[[sala]]
nombre = "Escalera principal"
tipo = "escalera_principal"
x = 0.0
y = 5.0
ancho = 4.0
fondo = 4.0

[[sala]]
nombre = "Escalera de emergencia"
tipo = "escalera_emergencia"
x = 28.0
y = 5.0
ancho = 4.0
fondo = 4.0

[[sala]]
nombre = "Pasillo"
tipo = "pasillo"
x = 4.0
y = 6.0
ancho = 24.0
fondo = 2.0
"""
for i, (x, y, w) in enumerate([(4, 0, 6), (10, 0, 6), (16, 0, 6), (22, 0, 6),
                               (4, 8, 8), (12, 8, 8), (20, 8, 8)], 1):
    PLAN += f'\n[[sala]]\nnombre = "Despacho {i}"\ntipo = "habitacion"\nx = {x}.0\ny = {y}.0\nancho = {w}.0\nfondo = 6.0\n'


def split(total, floors):
    base, rem = divmod(total, floors)
    return [0] + [base + (1 if i < rem else 0) for i in range(floors)]


def main():
    for name, (pop, floors, steps, w, tread, door, (k, beta)) in STAIRS.items():
        mean = beta * math.gamma(1 + 1 / k)
        doc = f"""# NIST TN 1839, escalera {name}: edificio de un solo uso de escalera (supuestos en README.md).
# Planta 0 = planta de salida; las {floors} plantas siguientes están ocupadas ({pop} personas).
# Retardo: media de la Weibull de la tabla 18 (forma {k}, escala {beta}) = {mean:.2f} s, k = 2,3.
[edificio]
plantas = {floors + 1}
personas_por_planta = {split(pop, floors)}
semilla = 2026
replicas = 40

[escalera]
altura_planta = {steps * RISER:.2f}   # {steps} pasos por planta x 0,18 m
contrahuella = 0.18
huella = {tread}
ancho = {w}

[parametros]
retardo_media = {mean:.2f}
retardo_k = 2.3
probabilidad_principal = 1.0
ancho_principal = {door}
ancho_emergencia = {door}
ancho_resto = 0.8
{PLAN}"""
        for dest in ("Escalera principal", "Escalera de emergencia"):
            doc += f'\n[[conexion]]\ndesde = "Pasillo"\nhasta = "{dest}"\ntipo = "puerta"\nancho = {w}\n'
        for i in range(1, 8):
            doc += f'\n[[conexion]]\ndesde = "Despacho {i}"\nhasta = "Pasillo"\ntipo = "puerta"\n'
        os.makedirs(os.path.join(HERE, name), exist_ok=True)
        with open(os.path.join(HERE, name, "edificio.toml"), "w") as f:
            f.write(doc)
        print(name, f"retardo medio {mean:.2f}")


main()
