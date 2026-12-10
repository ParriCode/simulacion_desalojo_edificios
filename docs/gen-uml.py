#!/usr/bin/env python3
"""Genera esqueletos de los .rs (sin comentarios, tests ni cuerpos de función)
para sourcecraft, que no soporta fuentes grandes (límite de iteraciones de Typst).
Uso: python3 docs/gen-uml.py   (desde la raíz del repositorio)"""
import re, pathlib

SRC = pathlib.Path("code/src")
OUT = pathlib.Path("docs/uml")

def strip_comments(s):
    out, i, n = [], 0, len(s)
    while i < n:
        if s.startswith("//", i):
            while i < n and s[i] != "\n": i += 1
        elif s.startswith("/*", i):
            j = s.find("*/", i + 2); i = n if j < 0 else j + 2
        elif s[i] == '"':
            j = i + 1
            while j < n and s[j] != '"': j += 2 if s[j] == "\\" else 1
            out.append(s[i:j + 1]); i = j + 1
        else:
            out.append(s[i]); i += 1
    return "".join(out)

def match(s, i):
    """índice de la llave que cierra la abierta en i"""
    d = 0
    while i < len(s):
        c = s[i]
        if c == '"':
            i += 1
            while s[i] != '"': i += 2 if s[i] == "\\" else 1
        elif c == "'" and re.match(r"'(\\.|[^\\'])'", s[i:i+4]):
            i += 3 if s[i+1] != "\\" else 4
        elif c == "{": d += 1
        elif c == "}":
            d -= 1
            if d == 0: return i
        i += 1
    raise ValueError

# (nivel, orden) de cada tipo en el diagrama; el resto sigue el orden automático
LAYOUT = {
    "BuildingConfig": (0, 1), "BuildingSection": (1, 0), "Parameters": (1, 1),
    "RoomSpec": (1, 2), "ConnectionSpec": (1, 3), "NodeKind": (2, 0),
    "FloorPlan": (2, 1), "ConnectionKind": (2, 2), "NodeTemplate": (3, 0),
    "ConnectionTemplate": (3, 2),
    "Building": (0, 1), "Person": (1, 0), "Door": (1, 1), "EventQueue": (1, 2),
    "StairStats": (1, 3), "Location": (2, 0), "DoorStats": (2, 1), "Event": (2, 2),
    "Scheduled": (2, 3), "ExitKind": (3, 0), "Decision": (3, 1), "QueueWait": (3, 2),
    "DoorKind": (3, 3),
    "Simulation": (0, 1), "SimulationFrame": (1, 0), "SimulationResult": (1, 2),
    "PersonState": (2, 0), "ExitResult": (2, 1), "StairResult": (2, 2),
    "ViewState": (0, 1), "Playback": (1, 0), "Scene": (1, 1), "View": (1, 2),
    "Hits": (2, 0), "Target": (2, 1), "Card": (2, 2), "Line": (3, 1), "Shape": (3, 2),
    "CameraAnimation": (0, 0), "CameraPose": (0, 1), "Shaft": (1, 0), "Geometry": (1, 1),
    "Placed": (1, 2), "PlanLayout": (2, 0), "StreetDoor": (2, 1),
}

def add_layout(s):
    def rep(m):
        lv = LAYOUT.get(m.group(3))
        return m.group(0) if not lv else f"#[layout(level = {lv[0]}, order = {lv[1]})]\n{m.group(0)}"
    return re.sub(r"^((?:pub(?:\([a-z]+\))? )?(struct|enum) (\w+))", rep, s, flags=re.M)

def skeleton(s):
    s = strip_comments(s)
    s = re.sub(r"#\[cfg\(test\)\]\s*mod \w+\s*", "@@TEST@@", s)
    while "@@TEST@@" in s:
        a = s.index("@@TEST@@"); b = s.index("{", a); e = match(s, b)
        s = s[:a] + s[e + 1:]
    out, i = [], 0
    # recorre el nivel superior y los bloques impl/mod; vacía los cuerpos de fn
    def walk(t):
        res, p = [], 0
        for m in re.finditer(r"\b(fn)\b[^;{]*?(\{|;)", t):
            pass
        return t
    # vaciar cuerpos de fn (de dentro hacia fuera no hace falta: se salta el cuerpo entero)
    res, p = [], 0
    pat = re.compile(r"\bfn\s+\w+[^;{]*?(?=\{|;)", re.S)
    while True:
        m = pat.search(s, p)
        if not m: res.append(s[p:]); break
        res.append(s[p:m.end()])
        if s[m.end()] == "{":
            e = match(s, m.end()); res.append("{}"); p = e + 1
        else: p = m.end()
    s = "".join(res)
    s = re.sub(r"^\s*(use [^\n]*|#\[[^\n]*\])\n", "", s, flags=re.M)
    s = re.sub(r"^impl (PartialEq|Eq|Ord|PartialOrd|Default)\b[^\n]*\{(\}|\n(.*\n)*?\})\n", "", s, flags=re.M)
    s = re.sub(r"\n\s*\n+", "\n", s)
    s = re.sub(r"[ \t]+\n", "\n", s)
    return add_layout(s).strip() + "\n"

for f in SRC.rglob("*.rs"):
    if f.name == "mod.rs": continue
    o = OUT / f.relative_to(SRC).with_suffix(".rs").name
    o.write_text(skeleton(f.read_text()))
    print(o, len(o.read_text()))
