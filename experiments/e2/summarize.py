#!/usr/bin/env python3
"""Resume E2: T95 simulado (40 réplicas) frente al medido por NIST (tabla 19)."""
import csv, math, os, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
# escalera: (T95 medido s, rango T95 del modelo EvacuatioNZ de NIST)
REF = {"4A": (564, (474, 608)), "4B": (631, (561, 601)), "5A": (601, (610, 643)),
       "5B": (587, (524, 558)), "8N": (1043, (1139, 1189)), "8S": (922, (882, 920))}
LIMIT = 17.0


def t_quantile(df, p=0.975):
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


def load(stair):
    vals = {}
    with open(os.path.join(HERE, stair, "resultados.csv"), newline="") as f:
        for row in csv.DictReader(f):
            if row["replica"].isdigit() and row["valor"] != "" and (
                    row["elemento"] == "" or (row["metrica"] == "primera_salida_s" and row["elemento"] == "Principal")):
                vals.setdefault(row["metrica"], []).append(float(row["valor"]))
    return vals


def main():
    rows = []
    for stair, (measured, (lo, hi)) in REF.items():
        v = load(stair)
        t95, first = v["t95_s"], v.get("primera_salida_s", [float("nan")])
        n = len(t95)
        mean = statistics.fmean(t95)
        ci = t_quantile(n - 1) * statistics.stdev(t95) / math.sqrt(n)
        err = 100 * (mean - measured) / measured
        rows.append([stair, n, f"{mean:.1f}", f"{ci:.1f}", f"{min(t95):.1f}", f"{max(t95):.1f}",
                     measured, f"{err:.1f}", "sí" if abs(err) <= LIMIT else "no", f"{lo}-{hi}",
                     f"{statistics.fmean(first):.1f}"])
    head = ["escalera", "replicas", "t95_media_s", "ic95_s", "t95_min_s", "t95_max_s", "t95_medido_s",
            "error_pct", "dentro_17pct", "rango_nist_s", "primera_salida_media_s"]
    with open(os.path.join(HERE, "resumen.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(head)
        w.writerows(rows)
    with open(os.path.join(HERE, "resumen.md"), "w") as f:
        f.write("# Resumen E2 (NIST TN 1839, 40 réplicas, IC 95 % con t de Student)\n\n")
        f.write("| Escalera | T95 simulado (s) | Mín-máx (s) | T95 medido (s) | Error (%) | ±17 % | Rango NIST (s) | 1.ª salida (s) |\n|---|---|---|---|---|---|---|---|\n")
        for r in rows:
            f.write(f"| {r[0]} | {r[2]} ± {r[3]} | {r[4]}-{r[5]} | {r[6]} | {r[7]} | {r[8]} | {r[9]} | {r[10]} |\n")
    print(open(os.path.join(HERE, "resumen.md")).read())


main()
