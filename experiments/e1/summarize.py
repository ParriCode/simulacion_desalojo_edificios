#!/usr/bin/env python3
"""Resume los resultados.csv de cada escenario en resumen.csv y resumen.md."""
import csv, math, os, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
ORDER = ["e1a_retardo101", "e1b_retardo30", "e3_principal1", "e4_retardo141",
         "e4_k1.5", "e4_k4", "e4_escalera_us", "e4_hp3.0", "e4_hp4.5",
         "e4_ancho0.8", "e4_ancho1.2", "e4_cruce0.93"]
# Referencias del artículo (Gasparetto et al., 2018): salida 1 = Principal, 2 = Emergencia.
DRILL = {"t100": 173.0, "primera_Principal": 19.0, "primera_Emergencia": 33.0,
         "ultima_Principal": 173.0, "ultima_Emergencia": 127.0,
         "pct_Principal": 78.1, "pct_Emergencia": 21.9}
PATHFINDER = {"t100": 146.2, "pct_Principal": 59.9, "pct_Emergencia": 40.1}


def t_quantile(df, p=0.975):
    """Cuantil de la t de Student por bisección sobre su función de distribución."""
    c = math.exp(math.lgamma((df + 1) / 2) - math.lgamma(df / 2)) / math.sqrt(df * math.pi)
    pdf = lambda x: c * (1 + x * x / df) ** (-(df + 1) / 2)

    def cdf(x, steps=4000):
        h = x / steps
        s = pdf(0) + pdf(x) + sum((4 if i % 2 else 2) * pdf(i * h) for i in range(1, steps))
        return 0.5 + s * h / 3
    lo, hi = 0.0, 100.0
    for _ in range(60):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if cdf(mid) < p else (lo, mid)
    return (lo + hi) / 2


def stats(values):
    n = len(values)
    mean = statistics.fmean(values)
    ci = t_quantile(n - 1) * statistics.stdev(values) / math.sqrt(n) if n > 1 else float("nan")
    return mean, ci


def load(name):
    per = {}
    with open(os.path.join(HERE, name, "resultados.csv"), newline="") as f:
        for row in csv.DictReader(f):
            if not row["replica"].isdigit() or row["valor"] == "":
                continue
            key = (row["metrica"], row["elemento"])
            per.setdefault(key, []).append(float(row["valor"]))
    out = {}
    names = {"t95_s": "t95", "t100_s": "t100"}
    for (metric, elem), values in per.items():
        if metric in names:
            out[names[metric]] = values
        elif elem in ("Principal", "Emergencia"):
            short = {"primera_salida_s": "primera", "ultima_salida_s": "ultima",
                     "porcentaje_puerta": "pct", "t95_puerta_s": "t95p"}.get(metric)
            if short:
                out[f"{short}_{elem}"] = values
    return {k: stats(v) for k, v in out.items()}


def fmt(m, digits=1):
    return f"{m[0]:.{digits}f} ± {m[1]:.{digits}f}"


def main():
    data = {n: load(n) for n in ORDER if os.path.exists(os.path.join(HERE, n, "resultados.csv"))}
    rows = []
    for name, d in data.items():
        for metric, (mean, ci) in sorted(d.items()):
            for label, ref in (("simulacro", DRILL), ("pathfinder", PATHFINDER)):
                if metric in ref:
                    r = ref[metric]
                    rows.append([name, metric, f"{mean:.3f}", f"{ci:.3f}", label, r,
                                 f"{mean - r:.3f}", f"{100 * (mean - r) / r:.2f}"])
            if not any(metric in ref for ref in (DRILL, PATHFINDER)):
                rows.append([name, metric, f"{mean:.3f}", f"{ci:.3f}", "", "", "", ""])
    with open(os.path.join(HERE, "resumen.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["escenario", "metrica", "media", "ic95", "referencia", "valor_referencia",
                    "error_abs", "error_pct"])
        w.writerows(rows)

    md = ["# Resumen E1, E3 y E4 (Bloco A, 40 réplicas, IC 95 % con t de Student)", "",
          "## Resultados por escenario", "",
          "| Escenario | T95 (s) | T100 (s) | % Princ. | % Emerg. | 1.ª Princ. | 1.ª Emerg. | Últ. Princ. | Últ. Emerg. | T95 Princ. | T95 Emerg. |",
          "|---|---|---|---|---|---|---|---|---|---|---|"]
    for name, d in data.items():
        g = lambda k, dg=1: fmt(d[k], dg) if k in d else "-"
        md.append(f"| {name} | {g('t95')} | {g('t100')} | {g('pct_Principal')} | {g('pct_Emergencia')} | "
                  f"{g('primera_Principal')} | {g('primera_Emergencia')} | {g('ultima_Principal')} | "
                  f"{g('ultima_Emergencia')} | {g('t95p_Principal')} | {g('t95p_Emergencia')} |")
    md += ["", "## E1: comparación con el artículo", "",
           "Error = modelo − referencia (absoluto, en las unidades de la métrica, y %).", "",
           "| Escenario | Métrica | Modelo | Referencia | Error abs. | Error % |", "|---|---|---|---|---|---|"]
    for name in ("e1a_retardo101", "e1b_retardo30"):
        if name not in data:
            continue
        for label, ref in (("simulacro", DRILL), ("Pathfinder", PATHFINDER)):
            for metric, r in ref.items():
                if metric in data[name]:
                    m = data[name][metric][0]
                    md.append(f"| {name} | {metric} ({label}) | {m:.1f} | {r} | {m - r:+.1f} | {100 * (m - r) / r:+.1f} % |")
    base = data.get("e1a_retardo101")
    if base:
        md += ["", "## E3 y E4: cambio de T95 respecto a la base (e1a_retardo101)", "",
               "| Escenario | T95 (s) | Cambio abs. (s) | Cambio % |", "|---|---|---|---|"]
        for name, d in data.items():
            if name.startswith(("e3", "e4")):
                dt = d["t95"][0] - base["t95"][0]
                md.append(f"| {name} | {fmt(d['t95'])} | {dt:+.1f} | {100 * dt / base['t95'][0]:+.1f} % |")
    with open(os.path.join(HERE, "resumen.md"), "w") as f:
        f.write("\n".join(md) + "\n")


if __name__ == "__main__":
    main()
